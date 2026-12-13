use crate::domain::geometry::TilePos;
use crate::domain::noise::{Fractal, smoothstep};
use crate::domain::random::{hash_point, unit_at};
use crate::domain::seed::Seed;
use crate::domain::world::{Feature, Ground};

use super::hydrology::Waters;
use super::relief::Relief;
use super::terrain::Terrain;

const IPE_ZONE: f32 = 0.76;
const DENSE_FOREST_CHANCE: f32 = 0.88;
const OPEN_FOREST_CHANCE: f32 = 0.45;
const PICK_SALT: u64 = 0xA11C_E5ED;
const UNDERGROWTH_SALT: u64 = 0x00DD_BA11;

pub fn grow(seed: Seed, relief: &Relief, waters: &Waters, terrain: &mut Terrain) {
    let garden = Garden::new(seed);
    let mut features = terrain.features().clone();
    let survey: &Terrain = terrain;
    features.fill_parallel(|x, y| garden.choose(TilePos::new(x, y), relief, waters, survey));
    terrain.replace_features(features);
}

struct Garden {
    seed: u64,
    groves: Fractal,
    blossoms: Fractal,
    tufts: Fractal,
    ipe_zones: Fractal,
    bamboo_patches: Fractal,
}

struct Rolls {
    growth: f32,
    pick: f32,
    undergrowth: f32,
}

impl Garden {
    fn new(seed: Seed) -> Garden {
        Garden {
            seed: seed.stream("flora"),
            groves: Fractal::new(seed.stream("bosques"), 75.0, 3),
            blossoms: Fractal::new(seed.stream("floradas"), 36.0, 3),
            tufts: Fractal::new(seed.stream("capinzais"), 28.0, 2),
            ipe_zones: Fractal::new(seed.stream("ipes"), 150.0, 2),
            bamboo_patches: Fractal::new(seed.stream("bambus"), 40.0, 2),
        }
    }

    fn choose(&self, at: TilePos, relief: &Relief, waters: &Waters, terrain: &Terrain) -> Feature {
        let existing = terrain.feature(at);
        if terrain.is_reserved(at) || existing != Feature::Empty {
            return existing;
        }
        let rolls = self.rolls(at);
        match terrain.ground(at) {
            Ground::Grass => self.meadow(at, &rolls),
            Ground::Highland => self.highland(at, &rolls),
            Ground::GoldenGrass => self.savanna(at, &rolls),
            Ground::ForestFloor => self.woods(at, relief.moisture.get(at.x, at.y), waters, &rolls),
            Ground::Stone => rocks(&rolls),
            Ground::Sand => self.shore(at, waters, &rolls),
            Ground::Marsh => marsh(&rolls),
            Ground::ShallowWater => shallows(at, waters, &rolls),
            _ => Feature::Empty,
        }
    }

    fn rolls(&self, at: TilePos) -> Rolls {
        Rolls {
            growth: unit_at(self.seed, at.x, at.y),
            pick: unit_at(self.seed ^ PICK_SALT, at.x, at.y),
            undergrowth: unit_at(self.seed ^ UNDERGROWTH_SALT, at.x, at.y),
        }
    }

    fn is_tree_slot(&self, at: TilePos) -> bool {
        let (block_x, block_y) = (at.x.div_euclid(2), at.y.div_euclid(2));
        let slot = (hash_point(self.seed, block_x, block_y) % 4) as i32;
        at.x == block_x * 2 + slot % 2 && at.y == block_y * 2 + slot / 2
    }

    fn meadow(&self, at: TilePos, rolls: &Rolls) -> Feature {
        let (x, y) = (at.x as f32, at.y as f32);
        let tree_chance = 0.01 + 0.26 * smoothstep(0.58, 0.82, self.groves.sample(x, y));
        if self.is_tree_slot(at) && rolls.growth < tree_chance {
            return self.meadow_tree(x, y, rolls.pick);
        }
        if rolls.undergrowth < 0.01 {
            return if rolls.pick < 0.25 {
                Feature::PitangaBush
            } else {
                Feature::Bush
            };
        }
        if rolls.undergrowth > 0.9993 {
            return Feature::Boulder;
        }
        if rolls.undergrowth > 0.9965 {
            return if rolls.pick < 0.4 {
                Feature::Stump
            } else {
                Feature::Rock
            };
        }
        let blossom = self.blossoms.sample(x, y);
        if blossom > 0.64 && rolls.undergrowth < 0.05 + (blossom - 0.64) * 1.6 {
            return Feature::Flowers;
        }
        if self.tufts.sample(x, y) > 0.6 && rolls.undergrowth < 0.38 {
            return Feature::TallGrass;
        }
        Feature::Empty
    }

    fn meadow_tree(&self, x: f32, y: f32, pick: f32) -> Feature {
        if self.ipe_zones.sample(x, y) > IPE_ZONE {
            return match pick {
                p if p < 0.45 => Feature::YellowIpe,
                p if p < 0.8 => Feature::PinkIpe,
                _ => Feature::PurpleIpe,
            };
        }
        match pick {
            p if p < 0.025 => Feature::MangoTree,
            p if p < 0.04 => Feature::JabuticabaTree,
            _ => Feature::Tree,
        }
    }

    fn highland(&self, at: TilePos, rolls: &Rolls) -> Feature {
        let (x, y) = (at.x as f32, at.y as f32);
        let tree_chance = 0.05 + 0.32 * smoothstep(0.5, 0.8, self.groves.sample(x, y));
        if self.is_tree_slot(at) && rolls.growth < tree_chance {
            return Feature::Araucaria;
        }
        match rolls.undergrowth {
            chance if chance < 0.012 => Feature::Bush,
            chance if chance > 0.997 => Feature::Boulder,
            chance if chance > 0.99 => Feature::Rock,
            chance if chance > 0.988 => Feature::Stump,
            chance if self.blossoms.sample(x, y) > 0.62 && chance < 0.07 => Feature::Flowers,
            chance if self.tufts.sample(x, y) > 0.55 && chance < 0.3 => Feature::TallGrass,
            _ => Feature::Empty,
        }
    }

    fn savanna(&self, at: TilePos, rolls: &Rolls) -> Feature {
        let (x, y) = (at.x as f32, at.y as f32);
        if self.is_tree_slot(at) && rolls.growth < 0.05 {
            return Feature::CerradoTree;
        }
        if rolls.undergrowth > 0.994 {
            return Feature::TermiteMound;
        }
        if rolls.undergrowth < 0.016 {
            return Feature::Bush;
        }
        if self.blossoms.sample(x, y) > 0.7 && rolls.undergrowth < 0.05 {
            return Feature::Flowers;
        }
        if self.tufts.sample(x, y) > 0.55 && rolls.undergrowth < 0.3 {
            return Feature::TallGrass;
        }
        Feature::Empty
    }

    fn woods(&self, at: TilePos, moisture: f32, waters: &Waters, rolls: &Rolls) -> Feature {
        let is_bamboo_ground = waters.distance.get(at.x, at.y) <= 4
            && moisture > 0.7
            && self.bamboo_patches.sample(at.x as f32, at.y as f32) > 0.6;
        if is_bamboo_ground && rolls.growth < 0.35 {
            return Feature::Bamboo;
        }
        let density = smoothstep(0.32, 0.58, self.groves.sample(at.x as f32, at.y as f32));
        let tree_chance = OPEN_FOREST_CHANCE + (DENSE_FOREST_CHANCE - OPEN_FOREST_CHANCE) * density;
        if self.is_tree_slot(at) && rolls.growth < tree_chance {
            return Feature::ForestTree;
        }
        match rolls.undergrowth {
            u if u < 0.035 => Feature::Bush,
            u if u < 0.13 => Feature::Fern,
            u if u < 0.15 => Feature::Mushrooms,
            _ => Feature::Empty,
        }
    }

    fn shore(&self, at: TilePos, waters: &Waters, rolls: &Rolls) -> Feature {
        let is_palm_band = (2..=6).contains(&waters.distance.get(at.x, at.y));
        if is_palm_band && self.is_tree_slot(at) && rolls.growth < 0.08 {
            Feature::Palm
        } else {
            Feature::Empty
        }
    }
}

fn rocks(rolls: &Rolls) -> Feature {
    match rolls.growth {
        g if g < 0.07 => Feature::Rock,
        g if g < 0.095 => Feature::Boulder,
        _ => Feature::Empty,
    }
}

fn marsh(rolls: &Rolls) -> Feature {
    if rolls.growth < 0.3 {
        Feature::Cattail
    } else {
        Feature::Empty
    }
}

fn shallows(at: TilePos, waters: &Waters, rolls: &Rolls) -> Feature {
    if waters.calm.get(at.x, at.y) && rolls.growth < 0.05 {
        Feature::LilyPad
    } else {
        Feature::Empty
    }
}
