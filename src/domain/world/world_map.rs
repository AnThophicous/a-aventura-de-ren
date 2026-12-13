use crate::domain::geometry::TilePos;
use crate::domain::grid::Grid;
use crate::domain::seed::Seed;

use super::landmark::Landmark;
use super::tile::Tile;
use super::treasure::Treasure;

pub const WORLD_SIZE: i32 = 2048;

#[derive(Clone, Debug)]
pub struct WorldMap {
    seed: Seed,
    tiles: Grid<Tile>,
    landmarks: Vec<Landmark>,
    treasures: Vec<Treasure>,
}

impl WorldMap {
    pub fn new(
        seed: Seed,
        tiles: Grid<Tile>,
        landmarks: Vec<Landmark>,
        treasures: Vec<Treasure>,
    ) -> Self {
        Self {
            seed,
            tiles,
            landmarks,
            treasures,
        }
    }

    pub fn seed(&self) -> Seed {
        self.seed
    }

    pub fn width(&self) -> i32 {
        self.tiles.width()
    }

    pub fn height(&self) -> i32 {
        self.tiles.height()
    }

    pub fn tile(&self, at: TilePos) -> Tile {
        if self.tiles.contains(at.x, at.y) {
            self.tiles.get(at.x, at.y)
        } else {
            Tile::DEEP_WATER
        }
    }

    pub fn landmarks(&self) -> &[Landmark] {
        &self.landmarks
    }

    pub fn treasures(&self) -> &[Treasure] {
        &self.treasures
    }
}
