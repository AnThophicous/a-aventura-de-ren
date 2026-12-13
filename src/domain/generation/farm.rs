use crate::domain::animals::{Pen, Pens};
use crate::domain::geometry::TilePos;
use crate::domain::world::{
    Feature, Ground, Landmark, LandmarkKind, Treasure, TreasureKind, WORLD_SIZE,
};

use super::terrain::Terrain;

pub const HOMESTEAD_CENTER: TilePos = TilePos::new(WORLD_SIZE / 2, WORLD_SIZE / 2);

const ORIGIN: TilePos = HOMESTEAD_CENTER.offset(-28, -22);
const WIDTH: i32 = 56;
const HEIGHT: i32 = 44;
const WILD_BORDER: i32 = 3;
const EXIT_ROW: i32 = 20;

const YARD: Area = Area::new(17, 11, 21, 9);
const BARN_FRONT: Area = Area::new(34, 8, 11, 2);
const FIELD_TRAIL: Area = Area::new(27, 20, 2, 4);
const MAIN_ROAD: Area = Area::new(30, 20, 26, 2);
const WHEAT_FIELD: Area = Area::new(6, 24, 40, 15);
const GARDEN: Area = Area::new(6, 9, 11, 8);
const CHICKEN_RUN: Area = Area::new(38, 11, 9, 9);
const PASTURE: Area = Area::new(46, 1, 10, 11);

const GARDEN_GATE: (i32, i32) = (16, 12);
const CHICKEN_GATE: (i32, i32) = (38, 15);
const PASTURE_GATE: (i32, i32) = (46, 5);
const WHEAT_GATE: (i32, i32) = (27, 24);
const GARDEN_PATH_ROWS: [i32; 2] = [12, 15];

const ORANGE_TREES: [(i32, i32); 7] = [(5, 2), (9, 2), (13, 2), (17, 2), (7, 5), (11, 5), (15, 5)];
const SHADE_TREES: [(i32, i32); 14] = [
    (1, 11),
    (2, 18),
    (1, 26),
    (3, 34),
    (2, 41),
    (14, 41),
    (31, 41),
    (47, 40),
    (52, 30),
    (53, 25),
    (50, 36),
    (34, 2),
    (29, 1),
    (23, 2),
];
const BUSHES: [(i32, i32); 6] = [(5, 10), (5, 13), (5, 16), (19, 6), (36, 5), (47, 24)];
const FLOWERS: [(i32, i32); 10] = [
    (20, 11),
    (21, 11),
    (30, 11),
    (31, 11),
    (21, 5),
    (27, 4),
    (30, 7),
    (4, 22),
    (47, 27),
    (17, 22),
];
const MANGO_TREE: (i32, i32) = (18, 16);
const MANGO_SHADE: Area = Area::new(16, 14, 7, 5);
const FIRST_MARBLE: (i32, i32) = (21, 18);

#[derive(Clone, Copy)]
struct Area {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}

impl Area {
    const fn new(x: i32, y: i32, width: i32, height: i32) -> Area {
        Area {
            x,
            y,
            width,
            height,
        }
    }

    const fn inner(self) -> Area {
        Area::new(self.x + 1, self.y + 1, self.width - 2, self.height - 2)
    }

    fn cells(self) -> impl Iterator<Item = (i32, i32)> {
        (self.y..self.y + self.height)
            .flat_map(move |y| (self.x..self.x + self.width).map(move |x| (x, y)))
    }

    fn is_edge(self, (x, y): (i32, i32)) -> bool {
        x == self.x || y == self.y || x == self.x + self.width - 1 || y == self.y + self.height - 1
    }

    fn contains(self, (x, y): (i32, i32)) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.width && y < self.y + self.height
    }

    fn is_corner(self, (x, y): (i32, i32)) -> bool {
        (x == self.x || x == self.x + self.width - 1)
            && (y == self.y || y == self.y + self.height - 1)
    }
}

pub fn build(terrain: &mut Terrain) -> Vec<Landmark> {
    paint(terrain, Area::new(0, 0, WIDTH, HEIGHT), Ground::Grass);
    paint_rounded(terrain, YARD, Ground::Dirt);
    paint_rounded(terrain, MANGO_SHADE, Ground::Grass);
    paint(terrain, BARN_FRONT, Ground::Dirt);
    paint(terrain, FIELD_TRAIL, Ground::Dirt);
    paint(terrain, MAIN_ROAD, Ground::Road);
    paint(terrain, WHEAT_FIELD.inner(), Ground::Wheat);
    plant_garden(terrain);
    paint(terrain, CHICKEN_RUN.inner(), Ground::Dirt);
    fence(terrain, GARDEN, GARDEN_GATE);
    fence(terrain, CHICKEN_RUN, CHICKEN_GATE);
    fence(terrain, PASTURE, PASTURE_GATE);
    fence(terrain, WHEAT_FIELD, WHEAT_GATE);
    place_all(terrain, &ORANGE_TREES, Feature::OrangeTree);
    place_all(terrain, &SHADE_TREES, Feature::Tree);
    place_all(terrain, &BUSHES, Feature::Bush);
    place_all(terrain, &FLOWERS, Feature::Flowers);
    place_all(terrain, &[MANGO_TREE], Feature::MangoTree);
    let landmarks = landmarks();
    claim(terrain, &landmarks);
    landmarks
}

pub fn pens() -> Pens {
    let pen = |area: Area| Pen::new(at((area.x, area.y)), (area.width, area.height));
    Pens {
        yard: pen(YARD.inner()),
        coop: pen(CHICKEN_RUN.inner()),
        pasture: pen(PASTURE.inner()),
    }
}

pub fn contains(at: TilePos) -> bool {
    let (x, y) = (at.x - ORIGIN.x, at.y - ORIGIN.y);
    x >= 0 && y >= 0 && x < WIDTH && y < HEIGHT
}

pub fn exit() -> TilePos {
    ORIGIN.offset(WIDTH, EXIT_ROW)
}

pub fn keepsakes() -> Vec<Treasure> {
    vec![Treasure {
        kind: TreasureKind::Marble,
        tile: at(FIRST_MARBLE),
    }]
}

fn landmarks() -> Vec<Landmark> {
    vec![
        Landmark::new(LandmarkKind::Farmhouse, at((22, 9)), "Casa dos Tios"),
        Landmark::new(LandmarkKind::DogHouse, at((19, 10)), "Casinha do Pipoca"),
        Landmark::new(LandmarkKind::Well, at((32, 9)), "Poço"),
        Landmark::new(LandmarkKind::Barn, at((39, 6)), "Paiol"),
        Landmark::new(LandmarkKind::ChickenCoop, at((41, 14)), "Galinheiro"),
        Landmark::new(LandmarkKind::Swing, at((20, 16)), "Balanço da Mangueira"),
        Landmark::new(LandmarkKind::Clothesline, at((10, 18)), "Varal da Tia Cida"),
        Landmark::new(LandmarkKind::Scarecrow, at((26, 31)), "Espantalho"),
        Landmark::new(LandmarkKind::FarmGate, at((50, 20)), "Porteira"),
    ]
}

fn at((x, y): (i32, i32)) -> TilePos {
    ORIGIN.offset(x, y)
}

fn paint(terrain: &mut Terrain, area: Area, ground: Ground) {
    area.cells()
        .for_each(|cell| terrain.set_ground(at(cell), ground));
}

fn paint_rounded(terrain: &mut Terrain, area: Area, ground: Ground) {
    area.cells()
        .filter(|cell| !area.is_corner(*cell))
        .for_each(|cell| terrain.set_ground(at(cell), ground));
}

fn plant_garden(terrain: &mut Terrain) {
    for (x, y) in GARDEN.inner().cells() {
        let ground = if GARDEN_PATH_ROWS.contains(&y) {
            Ground::Dirt
        } else {
            Ground::Tilled
        };
        terrain.set_ground(at((x, y)), ground);
    }
}

fn fence(terrain: &mut Terrain, area: Area, gate: (i32, i32)) {
    area.cells()
        .filter(|cell| area.is_edge(*cell) && *cell != gate)
        .for_each(|cell| terrain.set_feature(at(cell), Feature::Fence));
    terrain.plant(at(gate), Ground::Grass, Feature::Gate);
}

fn place_all(terrain: &mut Terrain, spots: &[(i32, i32)], feature: Feature) {
    spots
        .iter()
        .for_each(|spot| terrain.plant(at(*spot), Ground::Grass, feature));
}

fn claim(terrain: &mut Terrain, landmarks: &[Landmark]) {
    let interior = Area::new(
        WILD_BORDER,
        WILD_BORDER,
        WIDTH - 2 * WILD_BORDER,
        HEIGHT - 2 * WILD_BORDER,
    );
    for cell in Area::new(0, 0, WIDTH, HEIGHT).cells() {
        let tile = at(cell);
        let is_cultivated =
            terrain.ground(tile) != Ground::Grass || terrain.feature(tile) != Feature::Empty;
        if is_cultivated || interior.contains(cell) {
            terrain.reserve(tile);
        }
    }
    for landmark in landmarks {
        let area = landmark.kind.footprint();
        for (x, y) in Area::new(0, 0, area.width, area.height).cells() {
            terrain.build(landmark.origin.offset(x, y));
        }
    }
}
