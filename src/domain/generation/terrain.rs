use std::collections::VecDeque;

use crate::domain::geometry::TilePos;
use crate::domain::grid::Grid;
use crate::domain::noise::{CoarseField, Fractal};
use crate::domain::seed::Seed;
use crate::domain::world::{Feature, Ground, Tile, can_walk_on};

use super::hydrology::{Water, Waters};
use super::relief::{Relief, SEA_LEVEL};

const BEACH_BAND: f32 = 0.012;
const BEACH_REACH: u8 = 9;
const PEAK_LEVEL: f32 = 0.985;
const CRAG_INFLUENCE: f32 = 0.13;
const LOWLAND_LEVEL: f32 = 0.56;
const HIGHLAND_LEVEL: f32 = 0.8;
const MARSH_REACH: u8 = 4;
const MARSH_WETNESS: f32 = 0.74;
const FOREST_WETNESS: f32 = 0.69;
const DRY_WETNESS: f32 = 0.22;
const PATCH_INFLUENCE: f32 = 0.42;
const WATER_WETNESS_REACH: f32 = 14.0;
const WATER_WETNESS_BONUS: f32 = 0.16;

pub struct Terrain {
    grounds: Grid<Ground>,
    features: Grid<Feature>,
    reserved: Grid<bool>,
    built: Grid<bool>,
}

impl Terrain {
    pub fn classify(seed: Seed, relief: &Relief, waters: &Waters) -> Terrain {
        let size = relief.elevation.width();
        let patch_noise = Fractal::new(seed.stream("manchas-de-mata"), 110.0, 4);
        let crag_noise = Fractal::new(seed.stream("afloramentos"), 36.0, 3);
        let patches = CoarseField::sample(size, |x, y| patch_noise.sample(x, y));
        let crags = CoarseField::sample(size, |x, y| crag_noise.sample(x, y));
        let mut grounds = Grid::filled(size, size, Ground::Grass);
        grounds.fill_parallel(|x, y| {
            Spot {
                elevation: relief.elevation.get(x, y),
                moisture: relief.moisture.get(x, y),
                water: waters.water.get(x, y),
                distance: waters.distance.get(x, y),
                patch: patches.at(x, y),
                crag: crags.at(x, y),
            }
            .ground()
        });
        let mut features = Grid::filled(size, size, Feature::Empty);
        for ford in &waters.fords {
            if grounds.get(ford.x, ford.y) == Ground::ShallowWater {
                features.set(ford.x, ford.y, Feature::SteppingStones);
            }
        }
        Terrain {
            grounds,
            features,
            reserved: Grid::filled(size, size, false),
            built: Grid::filled(size, size, false),
        }
    }

    pub fn size(&self) -> i32 {
        self.grounds.width()
    }

    pub fn contains(&self, at: TilePos) -> bool {
        self.grounds.contains(at.x, at.y)
    }

    pub fn ground(&self, at: TilePos) -> Ground {
        if self.contains(at) {
            self.grounds.get(at.x, at.y)
        } else {
            Ground::DeepWater
        }
    }

    pub fn feature(&self, at: TilePos) -> Feature {
        if self.contains(at) {
            self.features.get(at.x, at.y)
        } else {
            Feature::Empty
        }
    }

    pub fn set_ground(&mut self, at: TilePos, ground: Ground) {
        if self.contains(at) {
            self.grounds.set(at.x, at.y, ground);
            self.features.set(at.x, at.y, Feature::Empty);
        }
    }

    pub fn set_feature(&mut self, at: TilePos, feature: Feature) {
        if self.contains(at) {
            self.features.set(at.x, at.y, feature);
        }
    }

    pub fn plant(&mut self, at: TilePos, ground: Ground, feature: Feature) {
        self.set_ground(at, ground);
        self.set_feature(at, feature);
    }

    pub fn reserve(&mut self, at: TilePos) {
        if self.contains(at) {
            self.reserved.set(at.x, at.y, true);
        }
    }

    pub fn is_reserved(&self, at: TilePos) -> bool {
        !self.contains(at) || self.reserved.get(at.x, at.y)
    }

    pub fn build(&mut self, at: TilePos) {
        if self.contains(at) {
            self.built.set(at.x, at.y, true);
            self.reserve(at);
        }
    }

    pub fn is_built(&self, at: TilePos) -> bool {
        self.contains(at) && self.built.get(at.x, at.y)
    }

    pub fn is_dry_land(&self, at: TilePos) -> bool {
        self.contains(at) && !self.ground(at).is_water()
    }

    pub fn is_open_ground(&self, at: TilePos) -> bool {
        self.is_dry_land(at) && !self.is_reserved(at) && self.feature(at) == Feature::Empty
    }

    pub fn is_walkable(&self, at: TilePos) -> bool {
        self.contains(at) && !self.is_built(at) && can_walk_on(self.ground(at), self.feature(at))
    }

    pub fn reachable_from(&self, start: TilePos) -> Grid<bool> {
        let size = self.size();
        let mut reached = Grid::filled(size, size, false);
        let mut frontier = VecDeque::from([start]);
        reached.set(start.x, start.y, true);
        while let Some(at) = frontier.pop_front() {
            for next in [
                at.offset(1, 0),
                at.offset(-1, 0),
                at.offset(0, 1),
                at.offset(0, -1),
            ] {
                if self.contains(next) && !reached.get(next.x, next.y) && self.is_walkable(next) {
                    reached.set(next.x, next.y, true);
                    frontier.push_back(next);
                }
            }
        }
        reached
    }

    pub fn features(&self) -> &Grid<Feature> {
        &self.features
    }

    pub fn replace_features(&mut self, features: Grid<Feature>) {
        self.features = features;
    }

    pub fn into_tiles(self) -> Grid<Tile> {
        let (width, height) = (self.grounds.width(), self.grounds.height());
        let tiles = self
            .grounds
            .cells()
            .iter()
            .zip(self.features.cells())
            .map(|(ground, feature)| compose(*ground, *feature))
            .collect();
        Grid::from_cells(width, height, tiles)
    }
}

fn compose(ground: Ground, feature: Feature) -> Tile {
    Tile::compose(ground, feature)
        .or_else(|| Tile::compose(ground, Feature::Empty))
        .expect("todo chão existe sem objeto em cima")
}

struct Spot {
    elevation: f32,
    moisture: f32,
    water: Water,
    distance: u8,
    patch: f32,
    crag: f32,
}

impl Spot {
    fn ground(&self) -> Ground {
        match self.water {
            Water::Deep => return Ground::DeepWater,
            Water::Shallow => return Ground::ShallowWater,
            Water::Dry => {}
        }
        if self.is_beach() {
            return Ground::Sand;
        }
        if self.elevation + (self.crag - 0.5) * CRAG_INFLUENCE > PEAK_LEVEL {
            return Ground::Stone;
        }
        let wetness = self.wetness();
        if self.is_marsh(wetness) {
            return Ground::Marsh;
        }
        if self.elevation > HIGHLAND_LEVEL {
            return Ground::Highland;
        }
        let local_wetness = wetness + (self.patch - 0.5) * PATCH_INFLUENCE;
        if local_wetness > FOREST_WETNESS {
            return Ground::ForestFloor;
        }
        if local_wetness < DRY_WETNESS {
            return Ground::GoldenGrass;
        }
        Ground::Grass
    }

    fn is_beach(&self) -> bool {
        self.elevation < SEA_LEVEL + BEACH_BAND && self.distance <= BEACH_REACH
    }

    fn wetness(&self) -> f32 {
        let closeness = (1.0 - f32::from(self.distance) / WATER_WETNESS_REACH).max(0.0);
        self.moisture + closeness * WATER_WETNESS_BONUS
    }

    fn is_marsh(&self, wetness: f32) -> bool {
        self.distance <= MARSH_REACH && wetness > MARSH_WETNESS && self.elevation < LOWLAND_LEVEL
    }
}
