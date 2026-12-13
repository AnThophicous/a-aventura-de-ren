use crate::domain::geometry::TilePos;
use crate::domain::grid::Grid;
use crate::domain::random::Rng;
use crate::domain::seed::Seed;
use crate::domain::song::Song;
use crate::domain::world::{Feature, Ground, Landmark, LandmarkKind, Treasure, TreasureKind};

use super::farm::{self, HOMESTEAD_CENTER};
use super::terrain::Terrain;

const ATTEMPTS_PER_TREASURE: usize = 1500;
const SAME_KIND_SPACING: f32 = 30.0;
const ANY_KIND_SPACING: f32 = 3.0;
const NEARBY_ATTEMPTS: usize = 8000;

#[derive(Clone, Copy)]
enum Habitat {
    NearFeature(&'static [Feature], i32),
    OnGround(&'static [Ground]),
    Shore,
    Bank,
    ForestEdge,
    Roadside,
}

struct Rule {
    kind: TreasureKind,
    count: usize,
    habitat: Habitat,
    nearest_to_home: f32,
}

const fn rule(kind: TreasureKind, count: usize, habitat: Habitat, nearest_to_home: f32) -> Rule {
    Rule {
        kind,
        count,
        habitat,
        nearest_to_home,
    }
}

const IPES: &[Feature] = &[Feature::YellowIpe, Feature::PinkIpe, Feature::PurpleIpe];
const ANY_TREE: &[Feature] = &[Feature::Tree, Feature::ForestTree, Feature::CerradoTree];

const RULES: [Rule; 19] = [
    rule(
        TreasureKind::BemTeViFeather,
        40,
        Habitat::NearFeature(&[Feature::Tree], 2),
        30.0,
    ),
    rule(
        TreasureKind::JayFeather,
        20,
        Habitat::NearFeature(&[Feature::Araucaria], 2),
        60.0,
    ),
    rule(
        TreasureKind::HeronFeather,
        20,
        Habitat::OnGround(&[Ground::Marsh]),
        60.0,
    ),
    rule(
        TreasureKind::MacawFeather,
        8,
        Habitat::OnGround(&[Ground::ForestFloor]),
        400.0,
    ),
    rule(TreasureKind::PinkShell, 30, Habitat::Shore, 0.0),
    rule(TreasureKind::SpiralShell, 12, Habitat::Shore, 0.0),
    rule(TreasureKind::RiverPebble, 30, Habitat::Bank, 40.0),
    rule(
        TreasureKind::RoseQuartz,
        12,
        Habitat::OnGround(&[Ground::Stone]),
        100.0,
    ),
    rule(
        TreasureKind::PineNut,
        25,
        Habitat::NearFeature(&[Feature::Araucaria], 1),
        60.0,
    ),
    rule(
        TreasureKind::FourLeafClover,
        5,
        Habitat::OnGround(&[Ground::Grass]),
        200.0,
    ),
    rule(TreasureKind::Marble, 10, Habitat::Roadside, 40.0),
    rule(TreasureKind::PassionFlower, 20, Habitat::ForestEdge, 60.0),
    rule(
        TreasureKind::FieldLily,
        30,
        Habitat::NearFeature(&[Feature::Flowers], 2),
        40.0,
    ),
    rule(
        TreasureKind::Mango,
        14,
        Habitat::NearFeature(&[Feature::MangoTree], 2),
        40.0,
    ),
    rule(
        TreasureKind::Jabuticabas,
        10,
        Habitat::NearFeature(&[Feature::JabuticabaTree], 2),
        40.0,
    ),
    rule(
        TreasureKind::CicadaShell,
        25,
        Habitat::NearFeature(ANY_TREE, 1),
        40.0,
    ),
    rule(
        TreasureKind::IpeSeed,
        25,
        Habitat::NearFeature(IPES, 2),
        40.0,
    ),
    rule(
        TreasureKind::SnailShell,
        20,
        Habitat::OnGround(&[Ground::Marsh, Ground::ForestFloor]),
        60.0,
    ),
    rule(TreasureKind::SpinningTop, 2, Habitat::Roadside, 150.0),
];

const HYMN_PAGE_PLACES: [(Song, &[LandmarkKind]); 6] = [
    (Song::SilentNight, &[LandmarkKind::Church]),
    (Song::OdeToJoy, &[LandmarkKind::WindyField]),
    (Song::Doxology, &[LandmarkKind::HillCross]),
    (Song::JoyToTheWorld, &[LandmarkKind::GrandmaHome]),
    (
        Song::AmazingGrace,
        &[LandmarkKind::Waterfall, LandmarkKind::Lake],
    ),
    (Song::WheatLullaby, &[LandmarkKind::SunflowerField]),
];
const FALLBACK_PAGE_SPOT: TilePos = HOMESTEAD_CENTER.offset(0, 120);

pub fn scatter(seed: Seed, terrain: &Terrain, landmarks: &[Landmark]) -> Vec<Treasure> {
    let mut scatterer = Scatterer {
        rng: Rng::new(seed.stream("tesouros")),
        terrain,
        reachable: terrain.reachable_from(farm::exit()),
        landmarks,
        placed: farm::keepsakes(),
    };
    RULES.iter().for_each(|rule| scatterer.scatter(rule));
    scatterer.hymn_pages();
    scatterer.kite();
    scatterer.lost_lamb();
    scatterer.wooden_cross();
    scatterer.placed
}

struct Scatterer<'a> {
    rng: Rng,
    terrain: &'a Terrain,
    reachable: Grid<bool>,
    landmarks: &'a [Landmark],
    placed: Vec<Treasure>,
}

impl Scatterer<'_> {
    fn scatter(&mut self, rule: &Rule) {
        let size = self.terrain.size() as usize;
        let mut placed = 0;
        for _ in 0..rule.count * ATTEMPTS_PER_TREASURE {
            if placed == rule.count {
                return;
            }
            let at = TilePos::new(self.rng.below(size) as i32, self.rng.below(size) as i32);
            let is_far_enough = at.distance_to(HOMESTEAD_CENTER) >= rule.nearest_to_home;
            if is_far_enough && self.fits(rule.habitat, at) && self.accepts(rule.kind, at) {
                self.placed.push(Treasure {
                    kind: rule.kind,
                    tile: at,
                });
                placed += 1;
            }
        }
    }

    fn fits(&self, habitat: Habitat, at: TilePos) -> bool {
        match habitat {
            Habitat::NearFeature(features, radius) => self.has_nearby(at, radius, features),
            Habitat::OnGround(grounds) => grounds.contains(&self.terrain.ground(at)),
            Habitat::Shore => {
                self.terrain.ground(at) == Ground::Sand && self.touches(at, Ground::ShallowWater)
            }
            Habitat::Bank => {
                matches!(
                    self.terrain.ground(at),
                    Ground::Grass | Ground::ShallowWater
                ) && self.touches(at, Ground::ShallowWater)
            }
            Habitat::ForestEdge => {
                self.terrain.ground(at) == Ground::ForestFloor && self.touches(at, Ground::Grass)
            }
            Habitat::Roadside => {
                self.terrain.ground(at) != Ground::Road && self.touches(at, Ground::Road)
            }
        }
    }

    fn accepts(&self, kind: TreasureKind, at: TilePos) -> bool {
        let is_reachable = self.terrain.contains(at)
            && self.reachable.get(at.x, at.y)
            && self.terrain.ground(at) != Ground::Bridge
            && self.terrain.feature(at) != Feature::SteppingStones
            && !farm::contains(at);
        is_reachable
            && self.placed.iter().all(|other| {
                let spacing = if other.kind == kind {
                    SAME_KIND_SPACING
                } else {
                    ANY_KIND_SPACING
                };
                other.tile.distance_to(at) >= spacing
            })
    }

    fn has_nearby(&self, at: TilePos, radius: i32, features: &[Feature]) -> bool {
        (-radius..=radius)
            .flat_map(|dy| (-radius..=radius).map(move |dx| at.offset(dx, dy)))
            .any(|tile| features.contains(&self.terrain.feature(tile)))
    }

    fn touches(&self, at: TilePos, ground: Ground) -> bool {
        [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .into_iter()
            .any(|(dx, dy)| self.terrain.ground(at.offset(dx, dy)) == ground)
    }

    fn hymn_pages(&mut self) {
        for (song, places) in HYMN_PAGE_PLACES {
            let anchor = places
                .iter()
                .find_map(|place| self.anchor(*place))
                .unwrap_or(FALLBACK_PAGE_SPOT);
            self.drop_near(
                TreasureKind::HymnPage(song),
                anchor,
                3.0,
                9.0,
                |scatterer, at| !scatterer.terrain.ground(at).is_water(),
            );
        }
    }

    fn kite(&mut self) {
        self.drop_near(
            TreasureKind::Kite,
            HOMESTEAD_CENTER,
            90.0,
            260.0,
            |scatterer, at| scatterer.terrain.feature(at.offset(0, -1)) == Feature::Tree,
        );
    }

    fn lost_lamb(&mut self) {
        let shepherd = self
            .anchor(LandmarkKind::ShepherdHome)
            .unwrap_or(HOMESTEAD_CENTER);
        self.drop_near(
            TreasureKind::LostLamb,
            shepherd,
            140.0,
            320.0,
            |scatterer, at| {
                matches!(
                    scatterer.terrain.ground(at),
                    Ground::Grass | Ground::GoldenGrass | Ground::Stone
                )
            },
        );
    }

    fn wooden_cross(&mut self) {
        let hill = self
            .anchor(LandmarkKind::HillCross)
            .unwrap_or(HOMESTEAD_CENTER.offset(0, -150));
        self.drop_near(TreasureKind::WoodenCross, hill, 2.0, 5.0, |_, _| true);
    }

    fn anchor(&self, kind: LandmarkKind) -> Option<TilePos> {
        self.landmarks
            .iter()
            .find(|landmark| landmark.kind == kind)
            .map(|landmark| landmark.origin)
    }

    fn drop_near(
        &mut self,
        kind: TreasureKind,
        anchor: TilePos,
        nearest: f32,
        farthest: f32,
        suits: impl Fn(&Self, TilePos) -> bool,
    ) {
        for _ in 0..NEARBY_ATTEMPTS {
            let (dx, dy) = self.rng.point_in_ring(nearest, farthest);
            let at = anchor.offset(dx as i32, dy as i32);
            if suits(self, at) && self.accepts(kind, at) {
                self.placed.push(Treasure { kind, tile: at });
                return;
            }
        }
    }
}
