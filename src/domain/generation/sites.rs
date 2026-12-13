use std::cmp::Reverse;

use crate::domain::geometry::{TilePos, length};
use crate::domain::random::Rng;
use crate::domain::seed::Seed;
use crate::domain::world::{Feature, Ground, Landmark, LandmarkKind};

use super::farm::HOMESTEAD_CENTER;
use super::hydrology::Waters;
use super::names::{BEACHES, LAKES, NameBook, WATERFALLS};
use super::relief::Relief;
use super::terrain::Terrain;

const SEARCH_ATTEMPTS: usize = 900;
const NAMED_LAKES: usize = 6;
const BEACH_SEARCH_REACH: i32 = 1100;
const BEACH_SPACING: f32 = 220.0;
const BEACH_HEADING_SPREAD: f32 = 0.36;
const COMPASS: [(f32, f32); 4] = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
const IPE_GROVE_TREES: usize = 13;
const PLANTING_TRIES: usize = 20;
const MILL_RIVER_RADII: (f32, f32) = (1.2, 2.5);

#[derive(Clone, Copy)]
struct Ring {
    nearest: f32,
    farthest: f32,
}

const fn ring(nearest: f32, farthest: f32) -> Ring {
    Ring { nearest, farthest }
}

impl Ring {
    fn sample(self, rng: &mut Rng, anchor: TilePos) -> TilePos {
        let (dx, dy) = rng.point_in_ring(self.nearest, self.farthest);
        anchor.offset(dx as i32, dy as i32)
    }

    fn holds(self, anchor: TilePos, at: TilePos) -> bool {
        (self.nearest..=self.farthest).contains(&anchor.distance_to(at))
    }
}

struct Survey<'a> {
    relief: &'a Relief,
    waters: &'a Waters,
    terrain: &'a Terrain,
}

impl Survey<'_> {
    fn elevation(&self, at: TilePos) -> f32 {
        self.relief.elevation.get(at.x, at.y)
    }

    fn moisture(&self, at: TilePos) -> f32 {
        self.relief.moisture.get(at.x, at.y)
    }

    fn water_distance(&self, at: TilePos) -> u8 {
        self.waters.distance.get(at.x, at.y)
    }

    fn is_clear(&self, center: TilePos, radius: i32) -> bool {
        disk(center, radius).all(|at| {
            self.terrain.is_dry_land(at)
                && !self.terrain.is_reserved(at)
                && !matches!(
                    self.terrain.ground(at),
                    Ground::Marsh | Ground::Sand | Ground::Stone
                )
        })
    }

    fn share(&self, center: TilePos, radius: i32, ground: Ground) -> f32 {
        let (matching, total) = disk(center, radius).fold((0, 0), |(matching, total), at| {
            (
                matching + usize::from(self.terrain.ground(at) == ground),
                total + 1,
            )
        });
        matching as f32 / total as f32
    }

    fn untouched(&self, center: TilePos, radius: i32) -> bool {
        disk(center, radius).all(|at| self.terrain.contains(at) && !self.terrain.is_reserved(at))
    }
}

pub fn place(seed: Seed, relief: &Relief, waters: &Waters, terrain: &mut Terrain) -> Vec<Landmark> {
    let mut planner = Planner {
        rng: Rng::new(seed.stream("lugares")),
        names: NameBook::new(seed.stream("nomes-dos-lugares")),
        relief,
        waters,
        terrain,
        landmarks: Vec::new(),
    };
    planner.church();
    planner.hill_cross();
    planner.ancient_tree();
    planner.windy_field();
    planner.water_mill();
    planner.shepherd_home();
    planner.grandma_home();
    planner.sunflower_field();
    planner.ipe_grove();
    planner.bamboo_grove();
    planner.lookout();
    planner.lakes();
    planner.waterfalls();
    planner.beaches();
    planner.landmarks
}

struct Planner<'a> {
    rng: Rng,
    names: NameBook,
    relief: &'a Relief,
    waters: &'a Waters,
    terrain: &'a mut Terrain,
    landmarks: Vec<Landmark>,
}

impl Planner<'_> {
    fn search(
        &mut self,
        area: Ring,
        score: impl Fn(&Survey, TilePos) -> Option<f32>,
    ) -> Option<TilePos> {
        let survey = Survey {
            relief: self.relief,
            waters: self.waters,
            terrain: &*self.terrain,
        };
        let mut best: Option<(f32, TilePos)> = None;
        for _ in 0..SEARCH_ATTEMPTS {
            let spot = area.sample(&mut self.rng, HOMESTEAD_CENTER);
            if !survey.terrain.contains(spot) {
                continue;
            }
            if let Some(value) = score(&survey, spot)
                && best.is_none_or(|(best_value, _)| value > best_value)
            {
                best = Some((value, spot));
            }
        }
        best.map(|(_, spot)| spot)
    }

    fn church(&mut self) {
        let Some(at) = self.search(ring(70.0, 170.0), |survey, at| {
            survey.is_clear(at, 7).then(|| survey.elevation(at))
        }) else {
            return;
        };
        self.clear_meadow(at, 7);
        self.pave_yard(at.offset(-3, 1), 7, 2);
        self.erect(
            LandmarkKind::Church,
            at.offset(-2, -1),
            "Igrejinha do Morro",
        );
    }

    fn hill_cross(&mut self) {
        let Some(at) = self.search(ring(160.0, 460.0), |survey, at| {
            survey.is_clear(at, 3).then(|| survey.elevation(at))
        }) else {
            return;
        };
        self.clear_meadow(at, 3);
        self.erect(LandmarkKind::HillCross, at, "Morro do Cruzeiro");
    }

    fn ancient_tree(&mut self) {
        let found = self.search(ring(260.0, 820.0), |survey, at| {
            let is_deep_woods =
                survey.terrain.ground(at) == Ground::ForestFloor && survey.untouched(at, 6);
            is_deep_woods.then(|| survey.share(at, 14, Ground::ForestFloor))
        });
        let Some(at) = found else {
            return;
        };
        disk(at, 4).for_each(|tile| self.terrain.reserve(tile));
        self.terrain
            .plant(at, Ground::ForestFloor, Feature::AncientTree);
        self.mark(LandmarkKind::AncientTree, at, "Jequitibá Ancião");
    }

    fn windy_field(&mut self) {
        let found = self.search(ring(220.0, 700.0), |survey, at| {
            let is_open = survey.is_clear(at, 9) && survey.share(at, 9, Ground::ForestFloor) < 0.15;
            is_open.then(|| survey.elevation(at))
        });
        let Some(at) = found else {
            return;
        };
        self.clear_meadow(at, 9);
        self.sprinkle_flowers(at, 9, 0.08);
        self.erect(LandmarkKind::WindyField, at, "Campo dos Ventos");
    }

    fn water_mill(&mut self) {
        let mut candidates: Vec<TilePos> = self
            .waters
            .rivers
            .iter()
            .filter(|spot| (MILL_RIVER_RADII.0..=MILL_RIVER_RADII.1).contains(&spot.radius))
            .filter(|spot| ring(120.0, 560.0).holds(HOMESTEAD_CENTER, spot.tile))
            .map(|spot| spot.tile)
            .collect();
        shuffle(&mut self.rng, &mut candidates);
        let survey = Survey {
            relief: self.relief,
            waters: self.waters,
            terrain: &*self.terrain,
        };
        let site = candidates.iter().find_map(|river| {
            [4, -6]
                .into_iter()
                .map(|side| river.offset(side, -1))
                .find(|origin| survey.is_clear(origin.offset(1, 1), 3))
        });
        if let Some(origin) = site {
            self.clear_meadow(origin.offset(1, 1), 3);
            self.erect(LandmarkKind::WaterMill, origin, "Moinho d'Água");
        }
    }

    fn shepherd_home(&mut self) {
        let found = self.search(ring(260.0, 620.0), |survey, at| {
            survey
                .is_clear(at, 10)
                .then(|| survey.share(at, 10, Ground::Grass))
        });
        let Some(at) = found else {
            return;
        };
        self.clear_meadow(at, 10);
        self.fence_pen(at.offset(-4, 1), 9, 6);
        self.erect(
            LandmarkKind::ShepherdHome,
            at.offset(-2, -4),
            "Sítio do Seu Tonico",
        );
    }

    fn grandma_home(&mut self) {
        let found = self.search(ring(150.0, 380.0), |survey, at| {
            survey
                .is_clear(at, 7)
                .then(|| survey.share(at, 7, Ground::Grass) + survey.moisture(at) * 0.2)
        });
        let Some(at) = found else {
            return;
        };
        self.clear_meadow(at, 7);
        for offset in 0..7 {
            self.terrain
                .plant(at.offset(offset - 3, 1), Ground::Grass, Feature::Flowers);
        }
        for (dx, dy) in [(-5, 0), (5, -1), (4, 4)] {
            self.terrain
                .plant(at.offset(dx, dy), Ground::Grass, Feature::JabuticabaTree);
        }
        self.erect(
            LandmarkKind::GrandmaHome,
            at.offset(-2, -2),
            "Casinha da Vó Zefa",
        );
    }

    fn sunflower_field(&mut self) {
        let found = self.search(ring(120.0, 520.0), |survey, at| {
            survey
                .is_clear(at, 9)
                .then(|| survey.share(at, 9, Ground::Grass))
        });
        let Some(at) = found else {
            return;
        };
        self.clear_meadow(at, 9);
        for dy in (-4..=4).step_by(2) {
            for dx in -7..=7 {
                self.terrain
                    .plant(at.offset(dx, dy), Ground::Grass, Feature::Sunflower);
            }
        }
        self.mark(LandmarkKind::SunflowerField, at, "Campo de Girassóis");
    }

    fn ipe_grove(&mut self) {
        let found = self.search(ring(100.0, 650.0), |survey, at| {
            survey
                .is_clear(at, 9)
                .then(|| survey.share(at, 9, Ground::Grass))
        });
        let Some(at) = found else {
            return;
        };
        self.clear_meadow(at, 9);
        let mut planted: Vec<TilePos> = Vec::new();
        for _ in 0..IPE_GROVE_TREES * PLANTING_TRIES {
            if planted.len() == IPE_GROVE_TREES {
                break;
            }
            let spot = ring(0.0, 8.0).sample(&mut self.rng, at);
            if planted.iter().all(|other| other.distance_to(spot) >= 2.0) {
                let blossom = *self.rng.pick(&[
                    Feature::YellowIpe,
                    Feature::PinkIpe,
                    Feature::PinkIpe,
                    Feature::PurpleIpe,
                ]);
                self.terrain.plant(spot, Ground::Grass, blossom);
                planted.push(spot);
            }
        }
        self.sprinkle_flowers(at, 9, 0.12);
        self.mark(LandmarkKind::IpeGrove, at, "Bosque dos Ipês");
    }

    fn bamboo_grove(&mut self) {
        let found = self.search(ring(150.0, 700.0), |survey, at| {
            let is_riverside =
                (3..=8).contains(&survey.water_distance(at)) && survey.is_clear(at, 6);
            is_riverside.then(|| survey.moisture(at))
        });
        let Some(at) = found else {
            return;
        };
        for tile in disk(at, 6) {
            self.terrain.reserve(tile);
            let is_trail = (tile.y - at.y).abs() <= 1;
            if !is_trail && self.rng.chance(0.55) {
                self.terrain
                    .plant(tile, Ground::ForestFloor, Feature::Bamboo);
            } else {
                self.terrain.set_ground(tile, Ground::ForestFloor);
            }
        }
        self.mark(LandmarkKind::BambooGrove, at, "Bambuzal");
    }

    fn lookout(&mut self) {
        let found = self.search(ring(200.0, 900.0), |survey, at| {
            let is_peak = survey.terrain.ground(at) == Ground::Stone && survey.untouched(at, 3);
            is_peak.then(|| survey.elevation(at))
        });
        if let Some(at) = found {
            disk(at, 3).for_each(|tile| self.terrain.reserve(tile));
            self.erect(LandmarkKind::Lookout, at.offset(-1, -1), "Pedra Grande");
        }
    }

    fn lakes(&mut self) {
        let mut lakes: Vec<_> = self.waters.lakes.iter().collect();
        lakes.sort_by_key(|lake| Reverse(lake.cells));
        for lake in lakes.into_iter().take(NAMED_LAKES) {
            let name = self.names.take(LAKES);
            self.mark(LandmarkKind::Lake, lake.center, name);
        }
    }

    fn waterfalls(&mut self) {
        for &spot in &self.waters.waterfalls {
            let name = self.names.take(WATERFALLS);
            self.landmarks
                .push(Landmark::new(LandmarkKind::Waterfall, spot, name));
        }
    }

    fn beaches(&mut self) {
        for (east, south) in COMPASS {
            let sideways = self
                .rng
                .between(-BEACH_HEADING_SPREAD, BEACH_HEADING_SPREAD);
            let (heading_x, heading_y) = (east - south * sideways, south + east * sideways);
            let norm = length(heading_x, heading_y);
            let Some(shore) = self.first_shore((heading_x / norm, heading_y / norm)) else {
                continue;
            };
            let is_far_from_others = self
                .landmarks
                .iter()
                .filter(|landmark| landmark.kind == LandmarkKind::Beach)
                .all(|beach| beach.origin.distance_to(shore) > BEACH_SPACING);
            if is_far_from_others {
                let name = self.names.take(BEACHES);
                self.mark(LandmarkKind::Beach, shore, name);
            }
        }
    }

    fn first_shore(&self, (heading_x, heading_y): (f32, f32)) -> Option<TilePos> {
        (1..BEACH_SEARCH_REACH)
            .map(|distance| {
                let reach = distance as f32;
                HOMESTEAD_CENTER.offset((heading_x * reach) as i32, (heading_y * reach) as i32)
            })
            .take_while(|at| self.terrain.contains(*at))
            .find(|at| self.terrain.ground(*at) == Ground::Sand && touches_water(self.terrain, *at))
    }

    fn clear_meadow(&mut self, center: TilePos, radius: i32) {
        for tile in disk(center, radius) {
            if matches!(
                self.terrain.ground(tile),
                Ground::ForestFloor | Ground::GoldenGrass
            ) {
                self.terrain.set_ground(tile, Ground::Grass);
            }
            self.terrain.reserve(tile);
        }
    }

    fn pave_yard(&mut self, corner: TilePos, width: i32, height: i32) {
        for dy in 0..height {
            for dx in 0..width {
                self.terrain.set_ground(corner.offset(dx, dy), Ground::Dirt);
            }
        }
    }

    fn sprinkle_flowers(&mut self, center: TilePos, radius: i32, density: f32) {
        for tile in disk(center, radius) {
            let is_bare_grass = self.terrain.ground(tile) == Ground::Grass
                && self.terrain.feature(tile) == Feature::Empty;
            if is_bare_grass && !self.terrain.is_built(tile) && self.rng.chance(density) {
                self.terrain.set_feature(tile, Feature::Flowers);
            }
        }
    }

    fn fence_pen(&mut self, corner: TilePos, width: i32, height: i32) {
        let gate = corner.offset(width / 2, 0);
        for dy in 0..height {
            for dx in 0..width {
                let tile = corner.offset(dx, dy);
                let is_edge = dx == 0 || dy == 0 || dx == width - 1 || dy == height - 1;
                if is_edge && tile != gate {
                    self.terrain.plant(tile, Ground::Grass, Feature::Fence);
                }
            }
        }
    }

    fn erect(&mut self, kind: LandmarkKind, origin: TilePos, name: impl Into<String>) {
        let area = kind.footprint();
        for dy in 0..area.height {
            for dx in 0..area.width {
                let tile = origin.offset(dx, dy);
                self.terrain.set_feature(tile, Feature::Empty);
                self.terrain.build(tile);
            }
        }
        self.mark(kind, origin, name);
    }

    fn mark(&mut self, kind: LandmarkKind, origin: TilePos, name: impl Into<String>) {
        self.landmarks.push(Landmark::new(kind, origin, name));
    }
}

pub fn disk(center: TilePos, radius: i32) -> impl Iterator<Item = TilePos> {
    (-radius..=radius)
        .flat_map(move |dy| (-radius..=radius).map(move |dx| (dx, dy)))
        .filter(move |(dx, dy)| dx * dx + dy * dy <= radius * radius)
        .map(move |(dx, dy)| center.offset(dx, dy))
}

fn touches_water(terrain: &Terrain, at: TilePos) -> bool {
    [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .any(|(dx, dy)| terrain.ground(at.offset(dx, dy)).is_water())
}

fn shuffle<T>(rng: &mut Rng, items: &mut [T]) {
    for index in (1..items.len()).rev() {
        items.swap(index, rng.below(index + 1));
    }
}
