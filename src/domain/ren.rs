use super::geometry::{Point, TilePos, length};
use super::world::{Ground, WorldMap};

const WALK_SPEED: f32 = 54.0;
const TROT_SPEED: f32 = 90.0;
const WADING_PACE: f32 = 0.6;
const MARSH_PACE: f32 = 0.85;
const FEET_HALF_WIDTH: f32 = 4.0;
const FEET_HALF_DEPTH: f32 = 2.0;
const STILLNESS: f32 = 0.01;
const REACH_AHEAD: f32 = 11.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    Down,
    Up,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gait {
    Standing,
    Walking,
    Trotting,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Stride {
    pub x: f32,
    pub y: f32,
    pub trot: bool,
}

pub struct Ren {
    position: Point,
    facing: Facing,
    gait: Gait,
}

impl Ren {
    pub fn standing_at(position: Point) -> Ren {
        Ren {
            position,
            facing: Facing::Down,
            gait: Gait::Standing,
        }
    }

    pub fn resume(position: Point, facing: Facing) -> Ren {
        Ren {
            position,
            facing,
            gait: Gait::Standing,
        }
    }

    pub fn position(&self) -> Point {
        self.position
    }

    pub fn facing(&self) -> Facing {
        self.facing
    }

    pub fn gait(&self) -> Gait {
        self.gait
    }

    pub fn walk(&mut self, stride: Stride, world: &WorldMap, seconds: f32) {
        let magnitude = length(stride.x, stride.y);
        if magnitude < STILLNESS {
            self.gait = Gait::Standing;
            return;
        }
        let (along_x, along_y) = (stride.x / magnitude, stride.y / magnitude);
        self.facing = facing_toward(along_x, along_y, self.facing);
        self.gait = if stride.trot {
            Gait::Trotting
        } else {
            Gait::Walking
        };
        let speed = if stride.trot { TROT_SPEED } else { WALK_SPEED };
        let ground = world.tile(self.position.tile()).ground();
        let distance = speed * pace_on(ground) * seconds;
        self.slide(along_x * distance, 0.0, world);
        self.slide(0.0, along_y * distance, world);
    }

    pub fn stands_on(&self, tile: TilePos) -> bool {
        feet_corners(self.position).any(|corner| corner.tile() == tile)
    }

    pub fn facing_tile(&self) -> TilePos {
        self.facing_point().tile()
    }

    pub fn facing_point(&self) -> Point {
        let (dx, dy) = match self.facing {
            Facing::Down => (0.0, REACH_AHEAD),
            Facing::Up => (0.0, -REACH_AHEAD - FEET_HALF_DEPTH),
            Facing::Left => (-REACH_AHEAD, -FEET_HALF_DEPTH),
            Facing::Right => (REACH_AHEAD, -FEET_HALF_DEPTH),
        };
        Point::new(self.position.x + dx, self.position.y + dy)
    }

    fn slide(&mut self, dx: f32, dy: f32, world: &WorldMap) {
        let next = Point::new(self.position.x + dx, self.position.y + dy);
        if feet_fit(next, world) {
            self.position = next;
        }
    }
}

fn facing_toward(x: f32, y: f32, current: Facing) -> Facing {
    let horizontal = if x < 0.0 { Facing::Left } else { Facing::Right };
    let vertical = if y < 0.0 { Facing::Up } else { Facing::Down };
    let is_diagonal = (x.abs() - y.abs()).abs() < STILLNESS;
    if is_diagonal && (current == horizontal || current == vertical) {
        return current;
    }
    if x.abs() > y.abs() {
        horizontal
    } else {
        vertical
    }
}

fn pace_on(ground: Ground) -> f32 {
    match ground {
        Ground::ShallowWater => WADING_PACE,
        Ground::Marsh => MARSH_PACE,
        _ => 1.0,
    }
}

fn feet_fit(at: Point, world: &WorldMap) -> bool {
    feet_corners(at).all(|corner| world.is_walkable(corner.tile()))
}

fn feet_corners(at: Point) -> impl Iterator<Item = Point> {
    [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
        .into_iter()
        .map(move |(side_x, side_y)| {
            Point::new(
                at.x + side_x * FEET_HALF_WIDTH,
                at.y + side_y * FEET_HALF_DEPTH,
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::grid::Grid;
    use crate::domain::seed::Seed;
    use crate::domain::world::{Feature, Tile};

    fn meadow_with_river() -> WorldMap {
        let grass = Tile::compose(Ground::Grass, Feature::Empty).unwrap();
        let mut tiles = Grid::filled(8, 8, grass);
        for y in 0..8 {
            tiles.set(5, y, Tile::DEEP_WATER);
        }
        WorldMap::new(Seed::new(1), tiles, Vec::new(), Vec::new())
    }

    fn stride(x: f32, y: f32, trot: bool) -> Stride {
        Stride { x, y, trot }
    }

    #[test]
    fn walking_covers_the_walking_speed() {
        let world = meadow_with_river();
        let start = TilePos::new(2, 2).center();
        let mut ren = Ren::standing_at(start);
        ren.walk(stride(0.0, 1.0, false), &world, 0.5);
        assert!((ren.position().y - (start.y + 27.0)).abs() < 0.01);
        assert_eq!(ren.facing(), Facing::Down);
        assert_eq!(ren.gait(), Gait::Walking);
    }

    #[test]
    fn deep_water_stops_the_feet() {
        let world = meadow_with_river();
        let mut ren = Ren::standing_at(TilePos::new(4, 2).center());
        for _ in 0..60 {
            ren.walk(stride(1.0, 0.0, true), &world, 1.0 / 60.0);
        }
        assert!(ren.position().x + FEET_HALF_WIDTH < 80.0);
        assert_eq!(ren.facing(), Facing::Right);
    }

    #[test]
    fn ren_faces_the_tile_next_to_him_and_knows_where_he_stands() {
        let world = meadow_with_river();
        let mut ren = Ren::standing_at(TilePos::new(2, 2).center());
        assert_eq!(ren.facing_tile(), TilePos::new(2, 3));
        ren.walk(stride(1.0, 0.0, false), &world, 0.01);
        assert_eq!(ren.facing_tile(), TilePos::new(3, 2));
        assert!(ren.stands_on(TilePos::new(2, 2)));
        assert!(!ren.stands_on(TilePos::new(3, 2)));
    }

    #[test]
    fn diagonal_steps_are_not_faster() {
        let world = meadow_with_river();
        let start = TilePos::new(1, 1).center();
        let mut ren = Ren::standing_at(start);
        ren.walk(stride(1.0, 1.0, false), &world, 0.5);
        let travelled = length(ren.position().x - start.x, ren.position().y - start.y);
        assert!((travelled - 27.0).abs() < 0.01);
    }
}
