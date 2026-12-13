use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::domain::geometry::{TilePos, length};
use crate::domain::grid::Grid;
use crate::domain::random::unit_at;
use crate::domain::seed::Seed;
use crate::domain::world::{Ground, Landmark, LandmarkKind};

use super::farm::{self, HOMESTEAD_CENTER};
use super::names::{NameBook, SHRINES};
use super::relief::Relief;
use super::sites::disk;
use super::terrain::Terrain;

const CELL: i32 = 8;
const CELL_AREA: f32 = (CELL * CELL) as f32;
const LAKE_WATER_SHARE: f32 = 0.55;
const RIVER_COST: f32 = 12.0;
const FOREST_COST: f32 = 2.2;
const ROUGH_COST: f32 = 2.8;
const SLOPE_COST: f32 = 90.0;
const DIAGONAL: f32 = std::f32::consts::SQRT_2;
const ROAD_HALF_WIDTH: f32 = 1.05;
const CLEARANCE: i32 = 2;
const JITTER: f32 = 1.8;
const SMOOTHING_PASSES: usize = 2;
const SHRINE_SPACING: f32 = 230.0;
const SHRINE_OFFSET: f32 = 3.5;
const ROADSIDE: [LandmarkKind; 8] = [
    LandmarkKind::Church,
    LandmarkKind::HillCross,
    LandmarkKind::WaterMill,
    LandmarkKind::ShepherdHome,
    LandmarkKind::GrandmaHome,
    LandmarkKind::WindyField,
    LandmarkKind::SunflowerField,
    LandmarkKind::IpeGrove,
];

type Point = (f32, f32);

pub fn lay(
    seed: Seed,
    relief: &Relief,
    terrain: &mut Terrain,
    landmarks: &[Landmark],
) -> Vec<Landmark> {
    let costs = CostMap::survey(relief, terrain);
    let wobble = seed.stream("curvas-das-estradas");
    let mut network: Vec<Vec<Point>> = Vec::new();
    for (from, to) in spanning_tree(farm::exit(), &destinations(landmarks)) {
        if let Some(cells) = costs.route(from, to) {
            let path = smooth(trace(wobble, &cells, from, to));
            pave(terrain, &path);
            network.push(path);
        }
    }
    let mut names = NameBook::new(seed.stream("nomes-dos-oratorios"));
    place_shrines(terrain, &network, &mut names)
}

fn destinations(landmarks: &[Landmark]) -> Vec<TilePos> {
    let mut points: Vec<TilePos> = landmarks
        .iter()
        .filter(|landmark| ROADSIDE.contains(&landmark.kind))
        .map(Landmark::entrance)
        .collect();
    let nearest_beach = landmarks
        .iter()
        .filter(|landmark| landmark.kind == LandmarkKind::Beach)
        .min_by(|first, second| {
            let first_distance = first.origin.distance_to(HOMESTEAD_CENTER);
            first_distance.total_cmp(&second.origin.distance_to(HOMESTEAD_CENTER))
        });
    points.extend(nearest_beach.map(|beach| beach.origin));
    points
}

fn spanning_tree(root: TilePos, points: &[TilePos]) -> Vec<(TilePos, TilePos)> {
    let mut joined = vec![root];
    let mut waiting: Vec<TilePos> = points.to_vec();
    let mut edges = Vec::new();
    while !waiting.is_empty() {
        let (waiting_index, joined_point) = waiting
            .iter()
            .enumerate()
            .flat_map(|(index, candidate)| {
                joined
                    .iter()
                    .map(move |anchor| (index, *anchor, anchor.distance_to(*candidate)))
            })
            .min_by(|first, second| first.2.total_cmp(&second.2))
            .map(|(index, anchor, _)| (index, anchor))
            .expect("ainda há destinos esperando");
        let point = waiting.swap_remove(waiting_index);
        edges.push((joined_point, point));
        joined.push(point);
    }
    edges
}

struct CostMap {
    costs: Grid<Option<f32>>,
    heights: Grid<f32>,
}

impl CostMap {
    fn survey(relief: &Relief, terrain: &Terrain) -> CostMap {
        let size = terrain.size() / CELL;
        let mut costs = Grid::filled(size, size, None);
        costs.fill_parallel(|x, y| cell_cost(terrain, x, y));
        let mut heights = Grid::filled(size, size, 0.0);
        heights.fill_parallel(|x, y| {
            relief
                .elevation
                .get(x * CELL + CELL / 2, y * CELL + CELL / 2)
        });
        CostMap { costs, heights }
    }

    fn route(&self, from: TilePos, to: TilePos) -> Option<Vec<(i32, i32)>> {
        let start = (from.x / CELL, from.y / CELL);
        let goal = (to.x / CELL, to.y / CELL);
        let size = self.costs.width();
        let mut spent = Grid::filled(size, size, f32::INFINITY);
        let mut settled = Grid::filled(size, size, false);
        let mut came_from: Grid<Option<(i32, i32)>> = Grid::filled(size, size, None);
        let mut frontier = BinaryHeap::new();
        spent.set(start.0, start.1, 0.0);
        frontier.push(Reverse((0u32, start)));
        while let Some(Reverse((_, current))) = frontier.pop() {
            if current == goal {
                return Some(unwind(&came_from, start, goal));
            }
            if settled.get(current.0, current.1) {
                continue;
            }
            settled.set(current.0, current.1, true);
            for (step, stride) in steps() {
                let next = (current.0 + step.0, current.1 + step.1);
                let Some(cost) = self.step_cost(current, next, stride, goal) else {
                    continue;
                };
                let total = spent.get(current.0, current.1) + cost;
                if total < spent.get(next.0, next.1) {
                    spent.set(next.0, next.1, total);
                    came_from.set(next.0, next.1, Some(current));
                    let estimate =
                        total + length((next.0 - goal.0) as f32, (next.1 - goal.1) as f32);
                    frontier.push(Reverse((estimate.to_bits(), next)));
                }
            }
        }
        None
    }

    fn step_cost(
        &self,
        from: (i32, i32),
        to: (i32, i32),
        stride: f32,
        goal: (i32, i32),
    ) -> Option<f32> {
        if !self.costs.contains(to.0, to.1) {
            return None;
        }
        let entry = if to == goal {
            1.0
        } else {
            self.costs.get(to.0, to.1)?
        };
        let leave = self.costs.get(from.0, from.1).unwrap_or(1.0);
        let climb = (self.heights.get(to.0, to.1) - self.heights.get(from.0, from.1)).abs();
        Some((entry + leave) / 2.0 * stride + climb * SLOPE_COST)
    }
}

fn cell_cost(terrain: &Terrain, cell_x: i32, cell_y: i32) -> Option<f32> {
    let center = TilePos::new(cell_x * CELL + CELL / 2, cell_y * CELL + CELL / 2);
    if farm::contains(center) {
        return None;
    }
    let mut counts = CellCounts::default();
    for dy in 0..CELL {
        for dx in 0..CELL {
            counts.add(
                terrain,
                TilePos::new(cell_x * CELL + dx, cell_y * CELL + dy),
            );
        }
    }
    counts.cost()
}

#[derive(Default)]
struct CellCounts {
    water: f32,
    forest: f32,
    rough: f32,
    built: f32,
}

impl CellCounts {
    fn add(&mut self, terrain: &Terrain, at: TilePos) {
        match terrain.ground(at) {
            Ground::DeepWater | Ground::ShallowWater => self.water += 1.0,
            Ground::ForestFloor => self.forest += 1.0,
            Ground::Stone | Ground::Marsh => self.rough += 1.0,
            _ => {}
        }
        if terrain.is_built(at) {
            self.built += 1.0;
        }
    }

    fn cost(&self) -> Option<f32> {
        if self.built > 0.0 || self.water / CELL_AREA > LAKE_WATER_SHARE {
            return None;
        }
        let river = if self.water > 0.0 { RIVER_COST } else { 0.0 };
        Some(
            1.0 + self.forest / CELL_AREA * FOREST_COST
                + self.rough / CELL_AREA * ROUGH_COST
                + river,
        )
    }
}

fn steps() -> [((i32, i32), f32); 8] {
    [
        ((1, 0), 1.0),
        ((-1, 0), 1.0),
        ((0, 1), 1.0),
        ((0, -1), 1.0),
        ((1, 1), DIAGONAL),
        ((-1, 1), DIAGONAL),
        ((1, -1), DIAGONAL),
        ((-1, -1), DIAGONAL),
    ]
}

fn unwind(
    came_from: &Grid<Option<(i32, i32)>>,
    start: (i32, i32),
    goal: (i32, i32),
) -> Vec<(i32, i32)> {
    let mut cells = vec![goal];
    let mut current = goal;
    while current != start {
        current = came_from
            .get(current.0, current.1)
            .expect("o caminho volta até a origem");
        cells.push(current);
    }
    cells.reverse();
    cells
}

fn trace(wobble: u64, cells: &[(i32, i32)], from: TilePos, to: TilePos) -> Vec<Point> {
    let middle = cells
        .iter()
        .skip(1)
        .take(cells.len().saturating_sub(2))
        .map(|&(x, y)| {
            let shift_x = (unit_at(wobble, x, y) - 0.5) * 2.0 * JITTER;
            let shift_y = (unit_at(wobble ^ 0x77, x, y) - 0.5) * 2.0 * JITTER;
            (
                (x * CELL + CELL / 2) as f32 + shift_x,
                (y * CELL + CELL / 2) as f32 + shift_y,
            )
        });
    std::iter::once(center_of(from))
        .chain(middle)
        .chain(std::iter::once(center_of(to)))
        .collect()
}

fn center_of(tile: TilePos) -> Point {
    (tile.x as f32 + 0.5, tile.y as f32 + 0.5)
}

fn smooth(mut path: Vec<Point>) -> Vec<Point> {
    for _ in 0..SMOOTHING_PASSES {
        if path.len() < 3 {
            break;
        }
        let mut rounded = vec![path[0]];
        for pair in path.windows(2) {
            let (start, end) = (pair[0], pair[1]);
            rounded.push((start.0 * 0.75 + end.0 * 0.25, start.1 * 0.75 + end.1 * 0.25));
            rounded.push((start.0 * 0.25 + end.0 * 0.75, start.1 * 0.25 + end.1 * 0.75));
        }
        rounded.push(path[path.len() - 1]);
        path = rounded;
    }
    path
}

fn pave(terrain: &mut Terrain, path: &[Point]) {
    for pair in path.windows(2) {
        let (start, end) = (pair[0], pair[1]);
        let steps = (length(end.0 - start.0, end.1 - start.1) * 2.0)
            .ceil()
            .max(1.0) as i32;
        for step in 0..=steps {
            let along = step as f32 / steps as f32;
            let point = (
                start.0 + (end.0 - start.0) * along,
                start.1 + (end.1 - start.1) * along,
            );
            pave_around(terrain, point);
        }
    }
}

fn pave_around(terrain: &mut Terrain, point: Point) {
    let center = TilePos::new(point.0.floor() as i32, point.1.floor() as i32);
    for tile in disk(center, CLEARANCE) {
        if farm::contains(tile) || terrain.is_built(tile) {
            continue;
        }
        let distance = length(tile.x as f32 + 0.5 - point.0, tile.y as f32 + 0.5 - point.1);
        if distance <= ROAD_HALF_WIDTH {
            let surface = if terrain.ground(tile).is_water() {
                Ground::Bridge
            } else {
                Ground::Road
            };
            if terrain.ground(tile) != Ground::Bridge {
                terrain.set_ground(tile, surface);
            }
        }
        terrain.reserve(tile);
    }
}

fn place_shrines(
    terrain: &mut Terrain,
    network: &[Vec<Point>],
    names: &mut NameBook,
) -> Vec<Landmark> {
    let mut shrines = Vec::new();
    for path in network {
        let mut travelled = 0.0;
        for pair in path.windows(2) {
            let (start, end) = (pair[0], pair[1]);
            let span = length(end.0 - start.0, end.1 - start.1);
            travelled += span;
            if travelled < SHRINE_SPACING {
                continue;
            }
            if let Some(spot) = roadside_spot(terrain, start, end, span) {
                terrain.build(spot);
                shrines.push(Landmark::new(
                    LandmarkKind::Shrine,
                    spot,
                    names.take(SHRINES),
                ));
                travelled = 0.0;
            }
        }
    }
    shrines
}

fn roadside_spot(terrain: &Terrain, start: Point, end: Point, span: f32) -> Option<TilePos> {
    let (normal_x, normal_y) = (-(end.1 - start.1) / span, (end.0 - start.0) / span);
    [1.0, -1.0].into_iter().find_map(|side: f32| {
        let spot = TilePos::new(
            (end.0 + normal_x * SHRINE_OFFSET * side).floor() as i32,
            (end.1 + normal_y * SHRINE_OFFSET * side).floor() as i32,
        );
        terrain.is_open_ground(spot).then_some(spot)
    })
}
