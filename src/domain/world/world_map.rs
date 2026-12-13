use std::collections::BTreeSet;

use crate::domain::geometry::TilePos;
use crate::domain::grid::Grid;
use crate::domain::seed::Seed;

use super::landmark::{Landmark, LandmarkKind};
use super::tile::{Tile, can_walk_on};
use super::treasure::{Treasure, TreasureKind};

pub const WORLD_SIZE: i32 = 2048;

#[derive(Clone, Debug)]
pub struct WorldMap {
    seed: Seed,
    tiles: Grid<Tile>,
    landmarks: Vec<Landmark>,
    treasures: Vec<Treasure>,
    altered: BTreeSet<TilePos>,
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
            altered: BTreeSet::new(),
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

    pub fn doorstep(&self) -> TilePos {
        self.landmarks
            .iter()
            .find(|landmark| landmark.kind == LandmarkKind::Farmhouse)
            .map_or(
                TilePos::new(self.width() / 2, self.height() / 2),
                Landmark::entrance,
            )
    }

    pub fn is_walkable(&self, at: TilePos) -> bool {
        let tile = self.tile(at);
        can_walk_on(tile.ground(), tile.feature()) && self.building_at(at).is_none()
    }

    pub fn treasures(&self) -> &[Treasure] {
        &self.treasures
    }

    pub fn treasure_at(&self, at: TilePos) -> Option<TreasureKind> {
        self.treasures
            .iter()
            .find(|treasure| treasure.tile == at)
            .map(|treasure| treasure.kind)
    }

    pub fn take_treasure(&mut self, at: TilePos) -> Option<TreasureKind> {
        let index = self
            .treasures
            .iter()
            .position(|treasure| treasure.tile == at)?;
        Some(self.treasures.swap_remove(index).kind)
    }

    pub fn building_at(&self, at: TilePos) -> Option<&Landmark> {
        self.landmarks.iter().find(|landmark| landmark.occupies(at))
    }

    pub fn alter(&mut self, at: TilePos, tile: Tile) {
        if self.tiles.contains(at.x, at.y) {
            self.tiles.set(at.x, at.y, tile);
            self.altered.insert(at);
        }
    }

    pub fn alterations(&self) -> Vec<(TilePos, Tile)> {
        self.altered
            .iter()
            .map(|at| (*at, self.tile(*at)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::world::{Feature, Ground};

    fn grass_with(landmarks: Vec<Landmark>) -> WorldMap {
        let grass = Tile::compose(Ground::Grass, Feature::Empty).unwrap();
        let mut tiles = Grid::filled(12, 12, grass);
        tiles.set(
            1,
            1,
            Tile::compose(Ground::Grass, Feature::MangoTree).unwrap(),
        );
        tiles.set(
            2,
            1,
            Tile::compose(Ground::Grass, Feature::Flowers).unwrap(),
        );
        WorldMap::new(Seed::new(5), tiles, landmarks, Vec::new())
    }

    #[test]
    fn trees_and_buildings_block_the_way_but_flowers_do_not() {
        let house = Landmark::new(LandmarkKind::Farmhouse, TilePos::new(2, 5), "Casa dos Tios");
        let world = grass_with(vec![house]);
        assert!(!world.is_walkable(TilePos::new(1, 1)));
        assert!(world.is_walkable(TilePos::new(2, 1)));
        assert!(!world.is_walkable(TilePos::new(9, 6)));
        assert!(world.is_walkable(TilePos::new(10, 6)));
        assert!(!world.is_walkable(TilePos::new(-1, 3)));
    }

    #[test]
    fn ren_wakes_up_at_the_door_of_the_farmhouse() {
        let house = Landmark::new(LandmarkKind::Farmhouse, TilePos::new(2, 5), "Casa dos Tios");
        assert_eq!(grass_with(vec![house]).doorstep(), TilePos::new(6, 7));
        assert_eq!(grass_with(Vec::new()).doorstep(), TilePos::new(6, 6));
    }
}
