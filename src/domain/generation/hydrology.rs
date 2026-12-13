use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::domain::geometry::{TilePos, length};
use crate::domain::grid::Grid;
use crate::domain::noise::Fractal;
use crate::domain::random::{hash_point, unit_at};
use crate::domain::seed::Seed;

use super::farm::HOMESTEAD_CENTER;
use super::relief::{Relief, SEA_LEVEL};

pub const CELL: i32 = 8;

const NO_CELL: u32 = u32::MAX;
const FLOOD_STEP: f32 = 1e-5;
const FLAT_WANDER: f32 = 0.004;
const WANDER_WAVELENGTH: f32 = 5.0;
const RIVER_CATCHMENT: u32 = 150;
const LAKE_MIN_DEPTH: f32 = 0.006;
const LAKE_DEEP_DEPTH: f32 = 0.018;
const LAKE_MIN_CELLS: usize = 5;
const LAKE_MAX_CELLS: usize = 160;
const LAKE_FREE_CELLS: f32 = 22.0;
const SEA_SHALLOW_BAND: f32 = 0.012;
const HOMESTEAD_DRY_CELLS: f32 = 8.5;
const NODE_JITTER: f32 = 2.6;
const MEANDER: f32 = 3.0;
const DEEP_RIVER_RADIUS: f32 = 1.9;
const RIVER_SOURCE_RADIUS: f32 = 0.85;
const RIVER_MOUTH_RADIUS: f32 = 3.4;
const DEEP_CORE_MARGIN: f32 = 1.2;
const FORD_EVERY: u64 = 5;
const FORD_OVERHANG: f32 = 2.5;
const FORD_STEP: f32 = 0.3;
const FORD_DEPTH: f32 = 0.9;
const WATERFALL_DROP: f32 = 0.028;
const WATERFALL_MIN_RADIUS: f32 = 1.2;
const WATERFALL_LIMIT: usize = 3;
const WATERFALL_SPACING: f32 = 220.0;
const DISTANCE_CAP: u16 = 60;
const STRAIGHT_STEP: u16 = 3;
const DIAGONAL_STEP: u16 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Water {
    Dry,
    Shallow,
    Deep,
}

pub struct LakeSite {
    pub center: TilePos,
    pub cells: usize,
}

pub struct RiverSpot {
    pub tile: TilePos,
    pub radius: f32,
}

pub struct Waters {
    pub water: Grid<Water>,
    pub calm: Grid<bool>,
    pub fords: Vec<TilePos>,
    pub distance: Grid<u8>,
    pub lakes: Vec<LakeSite>,
    pub rivers: Vec<RiverSpot>,
    pub waterfalls: Vec<TilePos>,
}

impl Waters {
    pub fn carve(seed: Seed, relief: &Relief) -> Waters {
        let basin = Basin::survey(seed, &relief.elevation);
        let sea = sea_and_coast(&relief.elevation);
        let mut water = sea.clone();
        let lakes = basin.fill_lakes(&relief.elevation, &mut water);
        let calm = still_water(&water, &sea);
        let channels = basin.channels(seed);
        channels
            .iter()
            .for_each(|channel| channel.carve(&mut water));
        let fords = channels
            .iter()
            .filter(|channel| channel.is_ford)
            .filter_map(|channel| channel.crossing(&water))
            .flatten()
            .collect();
        let waterfalls = choose_waterfalls(&channels);
        let rivers = channels.iter().map(Channel::spot).collect();
        let distance = distance_to_water(&water);
        Waters {
            water,
            calm,
            fords,
            distance,
            lakes,
            rivers,
            waterfalls,
        }
    }
}

struct Basin {
    width: i32,
    elevation: Vec<f32>,
    filled: Vec<f32>,
    downstream: Vec<u32>,
    accumulation: Vec<u32>,
}

impl Basin {
    fn survey(seed: Seed, elevation: &Grid<f32>) -> Basin {
        let width = elevation.width() / CELL;
        let coarse: Vec<f32> = (0..width * width)
            .map(|index| {
                let (cell_x, cell_y) = (index % width, index / width);
                elevation.get(cell_x * CELL + CELL / 2, cell_y * CELL + CELL / 2)
            })
            .collect();
        let blocked = homestead_cells(width);
        let meanders = Fractal::new(seed.stream("meandros"), WANDER_WAVELENGTH, 2);
        let wander: Vec<f32> = (0..width * width)
            .map(|index| {
                meanders.sample((index % width) as f32, (index / width) as f32) * FLAT_WANDER
            })
            .collect();
        let flood = priority_flood(width, &coarse, &blocked, &wander);
        let accumulation = accumulate(&flood.downstream, &flood.order);
        Basin {
            width,
            elevation: coarse,
            filled: flood.filled,
            downstream: flood.downstream,
            accumulation,
        }
    }

    fn fill_lakes(&self, elevation: &Grid<f32>, water: &mut Grid<Water>) -> Vec<LakeSite> {
        let hollows: Vec<bool> = (0..self.elevation.len())
            .map(|index| self.is_hollow(index))
            .collect();
        let mut lakes = Vec::new();
        for basin in regions(self.width, &hollows) {
            let level = self.water_level(&basin);
            let mut deep_enough = vec![false; self.elevation.len()];
            for &index in &basin {
                deep_enough[index] = self.elevation[index] < level - LAKE_MIN_DEPTH;
            }
            let ponds: Vec<Vec<usize>> = regions(self.width, &deep_enough)
                .into_iter()
                .filter(|pond| pond.len() >= LAKE_MIN_CELLS)
                .collect();
            if ponds.is_empty() {
                continue;
            }
            self.flood_basin(&basin, level, elevation, water);
            lakes.extend(ponds.iter().map(|pond| LakeSite {
                center: self.centroid(pond),
                cells: pond.len(),
            }));
        }
        lakes
    }

    fn is_hollow(&self, index: usize) -> bool {
        self.filled[index] > self.elevation[index] && self.elevation[index] >= SEA_LEVEL
    }

    fn water_level(&self, basin: &[usize]) -> f32 {
        let natural = basin
            .iter()
            .map(|&index| self.filled[index])
            .fold(0.0, f32::max);
        let mut heights: Vec<f32> = basin.iter().map(|&index| self.elevation[index]).collect();
        heights.sort_by(f32::total_cmp);
        let sized = heights
            .get(LAKE_MAX_CELLS)
            .copied()
            .unwrap_or(f32::INFINITY);
        let clear_of_home = basin
            .iter()
            .filter(|&&index| distance_to_homestead(self.width, index) <= LAKE_FREE_CELLS)
            .map(|&index| self.elevation[index])
            .fold(f32::INFINITY, f32::min);
        natural.min(sized).min(clear_of_home)
    }

    fn flood_basin(
        &self,
        basin: &[usize],
        level: f32,
        elevation: &Grid<f32>,
        water: &mut Grid<Water>,
    ) {
        let mut reach = vec![false; self.elevation.len()];
        for &cell in basin {
            for neighbor in neighbors(self.width, cell).chain(std::iter::once(cell)) {
                reach[neighbor] = true;
            }
        }
        let (left, top, right, bottom) = self.bounds(basin);
        for y in (top - 1) * CELL..(bottom + 2) * CELL {
            for x in (left - 1) * CELL..(right + 2) * CELL {
                let cell = ((y / CELL) * self.width + x / CELL) as usize;
                if !elevation.contains(x, y) || !reach[cell] {
                    continue;
                }
                let depth = level - elevation.get(x, y);
                if depth > 0.0 {
                    let kind = if depth > LAKE_DEEP_DEPTH {
                        Water::Deep
                    } else {
                        Water::Shallow
                    };
                    deepen(water, x, y, kind);
                }
            }
        }
    }

    fn bounds(&self, cells: &[usize]) -> (i32, i32, i32, i32) {
        cells.iter().fold(
            (i32::MAX, i32::MAX, i32::MIN, i32::MIN),
            |(left, top, right, bottom), &cell| {
                let (x, y) = (cell as i32 % self.width, cell as i32 / self.width);
                (left.min(x), top.min(y), right.max(x), bottom.max(y))
            },
        )
    }

    fn centroid(&self, region: &[usize]) -> TilePos {
        let (sum_x, sum_y) = region.iter().fold((0i64, 0i64), |(sum_x, sum_y), &index| {
            (
                sum_x + i64::from(index as i32 % self.width),
                sum_y + i64::from(index as i32 / self.width),
            )
        });
        let count = region.len() as i64;
        TilePos::new(
            (sum_x / count) as i32 * CELL + CELL / 2,
            (sum_y / count) as i32 * CELL + CELL / 2,
        )
    }

    fn channels(&self, seed: Seed) -> Vec<Channel> {
        let bends = seed.stream("curvas-dos-rios");
        (0..self.elevation.len())
            .filter(|&index| self.is_river(index))
            .map(|index| self.channel(index, bends))
            .collect()
    }

    fn is_river(&self, index: usize) -> bool {
        self.downstream[index] != NO_CELL
            && self.accumulation[index] >= RIVER_CATCHMENT
            && self.elevation[index] >= SEA_LEVEL
    }

    fn channel(&self, index: usize, bends: u64) -> Channel {
        let target = self.downstream[index] as usize;
        let from = self.node(index, bends);
        let to = self.node(target, bends);
        let (cell_x, cell_y) = (index as i32 % self.width, index as i32 / self.width);
        let swing = (unit_at(bends ^ 0xB5, cell_x, cell_y) - 0.5) * 2.0 * MEANDER;
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let span = length(dx, dy).max(f32::EPSILON);
        let bend = (
            (from.0 + to.0) / 2.0 - dy / span * swing,
            (from.1 + to.1) / 2.0 + dx / span * swing,
        );
        let is_ford = hash_point(bends ^ 0xF0, cell_x, cell_y).is_multiple_of(FORD_EVERY);
        Channel {
            from,
            bend,
            to,
            radius: river_radius(self.accumulation[index]),
            drop: self.elevation[index] - self.elevation[target],
            is_ford,
        }
    }

    fn node(&self, index: usize, bends: u64) -> (f32, f32) {
        let (cell_x, cell_y) = (index as i32 % self.width, index as i32 / self.width);
        let jitter_x = (unit_at(bends, cell_x, cell_y) - 0.5) * 2.0 * NODE_JITTER;
        let jitter_y = (unit_at(bends ^ 0x5A, cell_x, cell_y) - 0.5) * 2.0 * NODE_JITTER;
        (
            (cell_x * CELL + CELL / 2) as f32 + jitter_x,
            (cell_y * CELL + CELL / 2) as f32 + jitter_y,
        )
    }
}

struct Flood {
    filled: Vec<f32>,
    downstream: Vec<u32>,
    order: Vec<u32>,
}

fn priority_flood(width: i32, elevation: &[f32], blocked: &[bool], wander: &[f32]) -> Flood {
    let mut filled = elevation.to_vec();
    let mut downstream = vec![NO_CELL; elevation.len()];
    let mut visited = blocked.to_vec();
    let mut order = Vec::with_capacity(elevation.len());
    let mut frontier = BinaryHeap::new();
    for index in border_cells(width) {
        if !visited[index] {
            visited[index] = true;
            frontier.push(Reverse((filled[index].to_bits(), index as u32)));
        }
    }
    while let Some(Reverse((_, index))) = frontier.pop() {
        order.push(index);
        let level = filled[index as usize];
        for neighbor in neighbors(width, index as usize) {
            if visited[neighbor] {
                continue;
            }
            visited[neighbor] = true;
            downstream[neighbor] = index;
            filled[neighbor] = filled[neighbor].max(level + FLOOD_STEP);
            let is_flat = filled[neighbor] > elevation[neighbor];
            let order = if is_flat {
                filled[neighbor] + wander[neighbor]
            } else {
                filled[neighbor]
            };
            frontier.push(Reverse((order.to_bits(), neighbor as u32)));
        }
    }
    Flood {
        filled,
        downstream,
        order,
    }
}

fn accumulate(downstream: &[u32], order: &[u32]) -> Vec<u32> {
    let mut accumulation = vec![1u32; downstream.len()];
    for &index in order.iter().rev() {
        let target = downstream[index as usize];
        if target != NO_CELL {
            accumulation[target as usize] += accumulation[index as usize];
        }
    }
    accumulation
}

fn homestead_cells(width: i32) -> Vec<bool> {
    (0..(width * width) as usize)
        .map(|index| distance_to_homestead(width, index) <= HOMESTEAD_DRY_CELLS)
        .collect()
}

fn distance_to_homestead(width: i32, index: usize) -> f32 {
    let (x, y) = (index as i32 % width, index as i32 / width);
    let (center_x, center_y) = (HOMESTEAD_CENTER.x / CELL, HOMESTEAD_CENTER.y / CELL);
    length((x - center_x) as f32, (y - center_y) as f32)
}

fn border_cells(width: i32) -> impl Iterator<Item = usize> {
    (0..width * width)
        .filter(move |index| {
            let (x, y) = (index % width, index / width);
            x == 0 || y == 0 || x == width - 1 || y == width - 1
        })
        .map(|index| index as usize)
}

fn neighbors(width: i32, index: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (index as i32 % width, index as i32 / width);
    (-1..=1)
        .flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)))
        .filter(|&(dx, dy)| dx != 0 || dy != 0)
        .map(move |(dx, dy)| (x + dx, y + dy))
        .filter(move |&(nx, ny)| nx >= 0 && ny >= 0 && nx < width && ny < width)
        .map(move |(nx, ny)| (ny * width + nx) as usize)
}

fn regions(width: i32, members: &[bool]) -> Vec<Vec<usize>> {
    let mut seen = vec![false; members.len()];
    let mut found = Vec::new();
    for start in 0..members.len() {
        if members[start] && !seen[start] {
            found.push(connected_region(width, start, members, &mut seen));
        }
    }
    found
}

fn connected_region(width: i32, start: usize, members: &[bool], seen: &mut [bool]) -> Vec<usize> {
    let mut region = Vec::new();
    let mut pending = vec![start];
    seen[start] = true;
    while let Some(index) = pending.pop() {
        region.push(index);
        for neighbor in neighbors(width, index) {
            if members[neighbor] && !seen[neighbor] {
                seen[neighbor] = true;
                pending.push(neighbor);
            }
        }
    }
    region
}

fn river_radius(accumulation: u32) -> f32 {
    let size = accumulation as f32 / RIVER_CATCHMENT as f32;
    (RIVER_SOURCE_RADIUS + size.sqrt().sqrt() - 1.0).clamp(RIVER_SOURCE_RADIUS, RIVER_MOUTH_RADIUS)
}

struct Channel {
    from: (f32, f32),
    bend: (f32, f32),
    to: (f32, f32),
    radius: f32,
    drop: f32,
    is_ford: bool,
}

impl Channel {
    fn carve(&self, water: &mut Grid<Water>) {
        self.carve_segment(water, self.from, self.bend);
        self.carve_segment(water, self.bend, self.to);
    }

    fn carve_segment(&self, water: &mut Grid<Water>, start: (f32, f32), end: (f32, f32)) {
        let reach = self.radius.ceil() as i32 + 1;
        let (min_x, max_x) = (
            start.0.min(end.0) as i32 - reach,
            start.0.max(end.0) as i32 + reach,
        );
        let (min_y, max_y) = (
            start.1.min(end.1) as i32 - reach,
            start.1.max(end.1) as i32 + reach,
        );
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if !water.contains(x, y) {
                    continue;
                }
                let distance = distance_to_segment((x as f32 + 0.5, y as f32 + 0.5), start, end);
                if distance <= self.radius {
                    deepen(water, x, y, self.water_at(distance));
                }
            }
        }
    }

    fn water_at(&self, distance: f32) -> Water {
        let has_deep_core = self.radius >= DEEP_RIVER_RADIUS && !self.is_ford;
        if has_deep_core && distance < self.radius - DEEP_CORE_MARGIN {
            Water::Deep
        } else {
            Water::Shallow
        }
    }

    fn crossing(&self, water: &Grid<Water>) -> Option<Vec<TilePos>> {
        let (dx, dy) = (self.to.0 - self.from.0, self.to.1 - self.from.1);
        let span = length(dx, dy).max(f32::EPSILON);
        let (flow_x, flow_y) = (dx / span, dy / span);
        let reach = self.radius + FORD_OVERHANG;
        let mut stones: Vec<TilePos> = Vec::new();
        let mut banks = [false, false];
        for lane in [0.0, FORD_DEPTH] {
            let (start_x, start_y) = (self.bend.0 + flow_x * lane, self.bend.1 + flow_y * lane);
            let steps = (2.0 * reach / FORD_STEP) as i32;
            for step in 0..=steps {
                let along = -reach + step as f32 * FORD_STEP;
                let x = (start_x - flow_y * along).floor() as i32;
                let y = (start_y + flow_x * along).floor() as i32;
                if !water.contains(x, y) {
                    return None;
                }
                match water.get(x, y) {
                    Water::Deep => return None,
                    Water::Dry => banks[usize::from(along > 0.0)] = true,
                    Water::Shallow => {
                        let stone = TilePos::new(x, y);
                        if !stones.contains(&stone) {
                            stones.push(stone);
                        }
                    }
                }
            }
        }
        (banks == [true, true] && !stones.is_empty()).then_some(stones)
    }

    fn flows_south(&self) -> bool {
        let (dx, dy) = (self.to.0 - self.from.0, self.to.1 - self.from.1);
        dy > 0.6 * length(dx, dy)
    }

    fn spot(&self) -> RiverSpot {
        RiverSpot {
            tile: TilePos::new(self.bend.0 as i32, self.bend.1 as i32),
            radius: self.radius,
        }
    }
}

fn distance_to_segment(point: (f32, f32), start: (f32, f32), end: (f32, f32)) -> f32 {
    let (segment_x, segment_y) = (end.0 - start.0, end.1 - start.1);
    let length_squared = segment_x * segment_x + segment_y * segment_y;
    let along = if length_squared <= f32::EPSILON {
        0.0
    } else {
        (((point.0 - start.0) * segment_x + (point.1 - start.1) * segment_y) / length_squared)
            .clamp(0.0, 1.0)
    };
    let (closest_x, closest_y) = (start.0 + segment_x * along, start.1 + segment_y * along);
    length(point.0 - closest_x, point.1 - closest_y)
}

fn deepen(water: &mut Grid<Water>, x: i32, y: i32, kind: Water) {
    let current = water.get(x, y);
    if current == Water::Dry || kind == Water::Deep {
        water.set(x, y, kind);
    }
}

fn still_water(water: &Grid<Water>, sea: &Grid<Water>) -> Grid<bool> {
    let mut calm = Grid::filled(water.width(), water.height(), false);
    calm.fill_parallel(|x, y| water.get(x, y) != Water::Dry && sea.get(x, y) == Water::Dry);
    calm
}

fn sea_and_coast(elevation: &Grid<f32>) -> Grid<Water> {
    let mut water = Grid::filled(elevation.width(), elevation.height(), Water::Dry);
    water.fill_parallel(|x, y| {
        let height = elevation.get(x, y);
        if height < SEA_LEVEL - SEA_SHALLOW_BAND {
            Water::Deep
        } else if height < SEA_LEVEL {
            Water::Shallow
        } else {
            Water::Dry
        }
    });
    water
}

fn choose_waterfalls(channels: &[Channel]) -> Vec<TilePos> {
    let mut candidates: Vec<&Channel> = channels
        .iter()
        .filter(|channel| {
            channel.drop > WATERFALL_DROP
                && channel.radius >= WATERFALL_MIN_RADIUS
                && channel.flows_south()
        })
        .collect();
    candidates.sort_by(|first, second| second.drop.total_cmp(&first.drop));
    let mut chosen: Vec<TilePos> = Vec::new();
    for channel in candidates {
        let spot = channel.spot().tile;
        if chosen
            .iter()
            .all(|other| other.distance_to(spot) > WATERFALL_SPACING)
        {
            chosen.push(spot);
        }
        if chosen.len() == WATERFALL_LIMIT {
            break;
        }
    }
    chosen
}

fn distance_to_water(water: &Grid<Water>) -> Grid<u8> {
    let (width, height) = (water.width(), water.height());
    let far = u16::MAX / 2;
    let mut steps: Vec<u16> = water
        .cells()
        .iter()
        .map(|cell| if *cell == Water::Dry { far } else { 0 })
        .collect();
    let at = |x: i32, y: i32| (y * width + x) as usize;
    for y in 0..height {
        for x in 0..width {
            let mut best = steps[at(x, y)];
            if x > 0 {
                best = best.min(steps[at(x - 1, y)] + STRAIGHT_STEP);
            }
            if y > 0 {
                best = best.min(steps[at(x, y - 1)] + STRAIGHT_STEP);
                if x > 0 {
                    best = best.min(steps[at(x - 1, y - 1)] + DIAGONAL_STEP);
                }
                if x < width - 1 {
                    best = best.min(steps[at(x + 1, y - 1)] + DIAGONAL_STEP);
                }
            }
            steps[at(x, y)] = best;
        }
    }
    for y in (0..height).rev() {
        for x in (0..width).rev() {
            let mut best = steps[at(x, y)];
            if x < width - 1 {
                best = best.min(steps[at(x + 1, y)] + STRAIGHT_STEP);
            }
            if y < height - 1 {
                best = best.min(steps[at(x, y + 1)] + STRAIGHT_STEP);
                if x < width - 1 {
                    best = best.min(steps[at(x + 1, y + 1)] + DIAGONAL_STEP);
                }
                if x > 0 {
                    best = best.min(steps[at(x - 1, y + 1)] + DIAGONAL_STEP);
                }
            }
            steps[at(x, y)] = best;
        }
    }
    let tiles = steps
        .iter()
        .map(|step| (step / STRAIGHT_STEP).min(DISTANCE_CAP) as u8)
        .collect();
    Grid::from_cells(width, height, tiles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flood_drains_every_reachable_cell_to_the_border() {
        let width = 6;
        let elevation: Vec<f32> = (0..36)
            .map(|index| ((index * 7) % 11) as f32 * 0.1)
            .collect();
        let flood = priority_flood(width, &elevation, &[false; 36], &[0.0; 36]);
        for start in 0..36usize {
            let mut current = start;
            let mut hops = 0;
            while flood.downstream[current] != NO_CELL {
                current = flood.downstream[current] as usize;
                hops += 1;
                assert!(hops < 36);
            }
            let (x, y) = (current as i32 % width, current as i32 / width);
            assert!(x == 0 || y == 0 || x == width - 1 || y == width - 1);
        }
    }

    #[test]
    fn segment_distance_handles_points_beyond_the_ends() {
        assert_eq!(distance_to_segment((5.0, 0.0), (0.0, 0.0), (3.0, 0.0)), 2.0);
        assert_eq!(distance_to_segment((1.0, 2.0), (0.0, 0.0), (3.0, 0.0)), 2.0);
    }
}
