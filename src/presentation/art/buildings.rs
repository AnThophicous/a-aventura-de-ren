use crate::domain::geometry::TILE_SIZE;
use crate::domain::random::Rng;
use crate::domain::world::LandmarkKind;
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

use super::brush::{self, Grain};
use super::scenery::Sprite;

const GROUND_MARGIN: i32 = 4;
const TERRACOTTA: [Ink; 4] = [Ink::Roof0, Ink::Roof1, Ink::Roof2, Ink::Roof3];
const PLASTER: [Ink; 3] = [Ink::Wall0, Ink::Wall1, Ink::Wall2];
const PLANKS: [Ink; 3] = [Ink::Bark2, Ink::Bark3, Ink::Bark4];
const ADOBE: [Ink; 3] = [Ink::Soil2, Ink::Soil3, Ink::Soil4];
const STONE: [Ink; 4] = [Ink::Stone1, Ink::Stone2, Ink::Stone3, Ink::Stone4];
const MANGO_LEAVES: [Ink; 4] = [Ink::Leaf0, Ink::Leaf1, Ink::Leaf2, Ink::Leaf3];
const SWING_ROPES: [i32; 2] = [35, 45];

#[derive(Clone, Copy)]
struct House {
    width: i32,
    wall_height: i32,
    roof_height: i32,
    eaves: i32,
    walls: [Ink; 3],
    planked: bool,
    roof: [Ink; 4],
    door: (i32, i32, i32),
    door_ink: [Ink; 2],
    windows: &'static [i32],
    chimney: Option<i32>,
    band: Option<Ink>,
}

const FARMHOUSE: House = House {
    width: 8 * TILE_SIZE,
    wall_height: 38,
    roof_height: 34,
    eaves: 5,
    walls: PLASTER,
    planked: false,
    roof: TERRACOTTA,
    door: (72, 14, 26),
    door_ink: [Ink::Trim0, Ink::Trim1],
    windows: &[22, 46, 98, 118],
    chimney: Some(100),
    band: Some(Ink::Trim1),
};

const NEIGHBOR_HOUSE: House = House {
    width: 5 * TILE_SIZE,
    wall_height: 34,
    roof_height: 28,
    windows: &[18, 62],
    door: (40, 12, 24),
    chimney: Some(60),
    ..FARMHOUSE
};

const BARN: House = House {
    width: 6 * TILE_SIZE,
    wall_height: 36,
    roof_height: 30,
    walls: PLANKS,
    planked: true,
    roof: [Ink::Roof0, Ink::Roof0, Ink::Roof1, Ink::Roof2],
    door: (48, 28, 30),
    door_ink: [Ink::Bark1, Ink::Bark2],
    windows: &[],
    chimney: None,
    band: None,
    ..FARMHOUSE
};

const COOP: House = House {
    width: 3 * TILE_SIZE,
    wall_height: 18,
    roof_height: 14,
    eaves: 3,
    walls: PLANKS,
    planked: true,
    door: (14, 8, 10),
    door_ink: [Ink::Bark0, Ink::Bark1],
    windows: &[],
    chimney: None,
    band: None,
    ..FARMHOUSE
};

const DOG_HOUSE: House = House {
    width: TILE_SIZE,
    wall_height: 10,
    roof_height: 9,
    eaves: 2,
    walls: [Ink::Coral0, Ink::Coral1, Ink::Coral2],
    planked: true,
    door: (8, 6, 7),
    door_ink: [Ink::Night, Ink::Outline],
    windows: &[],
    chimney: None,
    band: None,
    ..FARMHOUSE
};

const MILL_HOUSE: House = House {
    width: 3 * TILE_SIZE,
    wall_height: 30,
    roof_height: 22,
    eaves: 4,
    walls: PLANKS,
    planked: true,
    door: (24, 12, 20),
    door_ink: [Ink::Bark1, Ink::Bark2],
    windows: &[],
    chimney: None,
    band: None,
    ..FARMHOUSE
};

pub struct Buildings {
    sprites: Vec<Option<Sprite>>,
}

impl Buildings {
    pub fn paint() -> Buildings {
        Buildings {
            sprites: LandmarkKind::ALL.into_iter().map(paint).collect(),
        }
    }

    pub fn sprite(&self, kind: LandmarkKind) -> Option<&Sprite> {
        self.sprites[kind as usize].as_ref()
    }
}

fn paint(kind: LandmarkKind) -> Option<Sprite> {
    let mut sprite = match kind {
        LandmarkKind::Farmhouse => house(FARMHOUSE),
        LandmarkKind::GrandmaHome => house(House {
            door_ink: [Ink::Rose0, Ink::Rose1],
            band: Some(Ink::Rose0),
            ..NEIGHBOR_HOUSE
        }),
        LandmarkKind::ShepherdHome => house(House {
            walls: ADOBE,
            band: None,
            door_ink: [Ink::Bark1, Ink::Bark2],
            ..NEIGHBOR_HOUSE
        }),
        LandmarkKind::Barn => house(BARN),
        LandmarkKind::ChickenCoop => house(COOP),
        LandmarkKind::DogHouse => house(DOG_HOUSE),
        LandmarkKind::WaterMill => water_mill(),
        LandmarkKind::Church => church(),
        LandmarkKind::Well => well(),
        LandmarkKind::Scarecrow => scarecrow(),
        LandmarkKind::HillCross => hill_cross(),
        LandmarkKind::Shrine => shrine(),
        LandmarkKind::WindyField => windsock(),
        LandmarkKind::Swing => swing(),
        LandmarkKind::Clothesline => clothesline(),
        LandmarkKind::FarmGate => gate(),
        LandmarkKind::Lookout => lookout(),
        LandmarkKind::Waterfall
        | LandmarkKind::Lake
        | LandmarkKind::AncientTree
        | LandmarkKind::SunflowerField
        | LandmarkKind::IpeGrove
        | LandmarkKind::BambooGrove
        | LandmarkKind::Beach => return None,
    };
    brush::outline(&mut sprite.image);
    tie_threads(kind, &mut sprite.image, sprite.anchor.1);
    Some(sprite)
}

fn tie_threads(kind: LandmarkKind, image: &mut Image, base: i32) {
    match kind {
        LandmarkKind::Swing => {
            for x in SWING_ROPES {
                for y in base - 40..base - 9 {
                    let strand = if (y / 2) % 2 == 0 {
                        Ink::Cream1
                    } else {
                        Ink::Cream0
                    };
                    image.paint(x, y, strand);
                }
            }
        }
        LandmarkKind::Clothesline => {
            for x in 6..54 {
                image.paint(x, base - 22 - clothesline_sag(x), Ink::Cream0);
            }
        }
        _ => {}
    }
}

fn clothesline_sag(x: i32) -> i32 {
    ((x - 30) * (x - 30)) / 120
}

fn canvas_for(width: i32, height: i32, left_margin: i32) -> Sprite {
    Sprite {
        image: Image::blank(width, height),
        anchor: (left_margin, height - GROUND_MARGIN),
    }
}

fn house(shape: House) -> Sprite {
    let full_width = shape.width + 2 * shape.eaves;
    let chimney_room = if shape.chimney.is_some() { 10 } else { 0 };
    let height = chimney_room + shape.roof_height + shape.wall_height + GROUND_MARGIN;
    let mut sprite = canvas_for(full_width, height, shape.eaves);
    let base = sprite.anchor.1;
    let wall_top = base - shape.wall_height;
    let left = shape.eaves;
    brush::shadow(
        &mut sprite.image,
        (left as f32 + shape.width as f32 / 2.0 + 2.0, base as f32),
        (shape.width as f32 / 2.0 + 3.0, 3.0),
    );
    walls(
        &mut sprite.image,
        (left, wall_top),
        (shape.width, shape.wall_height),
        shape,
    );
    if let Some(band) = shape.band {
        sprite.image.fill_rect(left, base - 6, shape.width, 6, band);
    }
    for window_center in shape.windows {
        window(&mut sprite.image, (left + window_center, wall_top + 9));
    }
    let (door_center, door_width, door_height) = shape.door;
    let door_left = left + door_center - door_width / 2;
    sprite.image.fill_rect(
        door_left - 1,
        base - door_height - 1,
        door_width + 2,
        door_height + 1,
        shape.door_ink[0],
    );
    sprite.image.fill_rect(
        door_left + 1,
        base - door_height + 1,
        door_width - 2,
        door_height - 1,
        shape.door_ink[1],
    );
    if door_width >= 10 {
        sprite.image.paint(
            door_left + door_width - 4,
            base - door_height / 2,
            Ink::Sun1,
        );
    }
    roof(
        &mut sprite.image,
        (0, wall_top - shape.roof_height),
        (full_width, shape.roof_height),
        shape.roof,
    );
    if let Some(chimney_center) = shape.chimney {
        let chimney_left = left + chimney_center - 4;
        let roof_top = wall_top - shape.roof_height;
        brush::column(
            &mut sprite.image,
            chimney_left,
            (roof_top - 8, roof_top + 8),
            &[
                Ink::Wall2,
                Ink::Wall1,
                Ink::Wall1,
                Ink::Wall1,
                Ink::Wall1,
                Ink::Wall1,
                Ink::Wall0,
                Ink::Wall0,
            ],
        );
        sprite
            .image
            .fill_rect(chimney_left - 1, roof_top - 9, 10, 2, Ink::Stone1);
    }
    sprite
}

fn walls(image: &mut Image, top_left: (i32, i32), size: (i32, i32), shape: House) {
    let (left, top) = top_left;
    let (width, height) = size;
    image.fill_rect(left, top, width, height, shape.walls[2]);
    image.fill_rect(
        left + width * 2 / 3,
        top,
        width - width * 2 / 3,
        height,
        shape.walls[1],
    );
    if shape.planked {
        for x in (left + 3..left + width).step_by(4) {
            image.fill_rect(x, top, 1, height, shape.walls[0]);
        }
    }
    image.fill_rect(left, top, width, 3, shape.walls[0]);
}

fn window(image: &mut Image, center_top: (i32, i32)) {
    let (center, top) = center_top;
    image.fill_rect(center - 5, top, 10, 12, Ink::Trim0);
    image.fill_rect(center - 4, top + 1, 8, 10, Ink::Night);
    image.fill_rect(center - 4, top + 1, 3, 4, Ink::Trim1);
    image.fill_rect(center, top + 1, 1, 10, Ink::Wall2);
    image.fill_rect(center - 4, top + 6, 8, 1, Ink::Wall2);
    image.fill_rect(center - 9, top, 4, 12, Ink::Trim1);
    image.fill_rect(center + 5, top, 4, 12, Ink::Trim1);
    image.fill_rect(center - 5, top + 12, 10, 1, Ink::Wall0);
}

fn roof(image: &mut Image, top_left: (i32, i32), size: (i32, i32), tiles: [Ink; 4]) {
    let (left, top) = top_left;
    let (width, height) = size;
    let middle = left + width / 2;
    for row in 0..height {
        let inset = (height - row) * 2 / 3;
        let y = top + row;
        for x in left + inset..left + width - inset {
            let course = (height - row) % 5;
            let joint = (x + (row / 5) * 3) % 7 == 0;
            let ink = if row == 0 {
                tiles[3]
            } else if course == 0 {
                tiles[0]
            } else if joint {
                tiles[1]
            } else if x < middle {
                tiles[2]
            } else {
                tiles[1]
            };
            image.paint(x, y, ink);
        }
    }
    image.fill_rect(left + 1, top + height, width - 2, 2, tiles[0]);
}

fn church() -> Sprite {
    let width = 5 * TILE_SIZE;
    let eaves = 4;
    let mut sprite = canvas_for(width + 2 * eaves, 124, eaves);
    let base = sprite.anchor.1;
    let image = &mut sprite.image;
    brush::shadow(image, (eaves as f32 + 42.0, base as f32), (44.0, 3.0));
    let wall_top = base - 44;
    walls(
        image,
        (eaves, wall_top),
        (width, 44),
        House {
            planked: false,
            walls: PLASTER,
            ..FARMHOUSE
        },
    );
    image.fill_rect(eaves, base - 6, width, 6, Ink::Trim1);
    let center = eaves + width / 2;
    roof(
        image,
        (0, wall_top - 22),
        (width + 2 * eaves, 22),
        TERRACOTTA,
    );
    let tower_left = center - 11;
    let tower_top = wall_top - 62;
    walls(
        image,
        (tower_left, tower_top),
        (22, 62),
        House {
            planked: false,
            walls: PLASTER,
            ..FARMHOUSE
        },
    );
    image.fill_rect(center - 5, tower_top + 10, 10, 12, Ink::Night);
    image.fill_rect(center - 3, tower_top + 14, 6, 6, Ink::Sun0);
    image.fill_rect(center - 2, tower_top + 14, 2, 3, Ink::Sun1);
    for (offset, row) in (0..10).enumerate() {
        let half = 12 - offset as i32;
        image.fill_rect(
            center - half,
            tower_top - row,
            half * 2,
            1,
            if offset < 2 { Ink::Roof0 } else { Ink::Roof2 },
        );
    }
    image.fill_rect(center - 1, tower_top - 22, 2, 13, Ink::Snow);
    image.fill_rect(center - 4, tower_top - 18, 8, 2, Ink::Snow);
    image.fill_rect(center - 7, base - 30, 14, 30, Ink::Trim0);
    image.fill_rect(center - 6, base - 31, 12, 1, Ink::Trim0);
    image.fill_rect(center - 5, base - 28, 10, 28, Ink::Bark2);
    image.fill_rect(center, base - 28, 1, 28, Ink::Bark1);
    brush::ball(
        image,
        (center as f32, tower_top as f32 + 34.0),
        4.0,
        &[Ink::Trim0, Ink::Trim1, Ink::Denim3],
        Grain::SMOOTH,
    );
    for side in [-1, 1] {
        let x = center + side * 26;
        image.fill_rect(x - 4, wall_top + 12, 8, 16, Ink::Trim0);
        image.fill_rect(x - 3, wall_top + 13, 6, 14, Ink::Trim1);
        image.fill_rect(x - 3, wall_top + 13, 2, 5, Ink::Denim3);
    }
    sprite
}

fn water_mill() -> Sprite {
    let mill = house(MILL_HOUSE);
    let mut sprite = canvas_for(mill.image.width() + 22, mill.image.height(), mill.anchor.0);
    sprite.image.stamp(&mill.image, 0, 0, false);
    let hub = (
        mill.image.width() as f32 + 8.0,
        sprite.anchor.1 as f32 - 14.0,
    );
    let image = &mut sprite.image;
    brush::ball(
        image,
        hub,
        13.0,
        &[Ink::Bark1, Ink::Bark2, Ink::Bark3],
        Grain::SMOOTH,
    );
    brush::ball(
        image,
        hub,
        10.0,
        &[Ink::Water2, Ink::Water3, Ink::Water4],
        Grain::SMOOTH,
    );
    for spoke in 0..8 {
        let angle = spoke as f32 * std::f32::consts::FRAC_PI_4;
        let tip = (hub.0 + angle.cos() * 12.0, hub.1 + angle.sin() * 12.0);
        brush::line(image, hub, tip, Ink::Bark2);
    }
    brush::ball(image, hub, 2.0, &[Ink::Bark1, Ink::Bark3], Grain::SMOOTH);
    sprite
}

fn well() -> Sprite {
    let mut sprite = canvas_for(40, 46, 4);
    let base = sprite.anchor.1;
    let image = &mut sprite.image;
    let center = 20.0;
    brush::shadow(image, (center + 1.0, base as f32), (15.0, 3.0));
    image.fill_rect(7, base - 12, 26, 12, Ink::Stone2);
    for row in [base - 9, base - 5] {
        image.fill_rect(7, row, 26, 1, Ink::Stone1);
    }
    for (x, y) in [
        (12, base - 12),
        (22, base - 12),
        (17, base - 8),
        (27, base - 8),
        (12, base - 4),
        (22, base - 4),
    ] {
        image.fill_rect(x, y, 1, 3, Ink::Stone1);
    }
    image.fill_rect(7, base - 12, 5, 12, Ink::Stone3);
    brush::blob(
        image,
        (center, base as f32 - 13.0),
        (13.0, 4.5),
        &STONE[1..],
        Grain::SMOOTH,
    );
    brush::blob(
        image,
        (center, base as f32 - 13.0),
        (9.5, 2.8),
        &[Ink::Water0],
        Grain::SMOOTH,
    );
    for x in [8, 30] {
        brush::column(image, x, (base - 38, base - 12), &[Ink::Bark3, Ink::Bark1]);
    }
    image.fill_rect(9, base - 34, 22, 2, Ink::Bark2);
    image.fill_rect(18, base - 32, 1, 12, Ink::Cream0);
    image.fill_rect(16, base - 21, 5, 4, Ink::Bark3);
    roof(image, (2, base - 46), (36, 9), TERRACOTTA);
    sprite
}

fn scarecrow() -> Sprite {
    let mut sprite = canvas_for(26, 36, 5);
    let base = sprite.anchor.1;
    let image = &mut sprite.image;
    brush::shadow(image, (14.0, base as f32), (6.0, 2.0));
    brush::column(image, 12, (base - 24, base), &[Ink::Bark3, Ink::Bark1]);
    image.fill_rect(3, base - 22, 20, 2, Ink::Bark2);
    image.fill_rect(7, base - 23, 12, 11, Ink::Denim2);
    image.fill_rect(15, base - 21, 3, 3, Ink::Coral1);
    image.fill_rect(9, base - 18, 2, 2, Ink::Sun1);
    for x in [3, 21] {
        image.fill_rect(x, base - 21, 2, 3, Ink::Straw3);
    }
    brush::ball(
        image,
        (13.0, base as f32 - 27.0),
        4.0,
        &[Ink::Cream0, Ink::Cream1],
        Grain::SMOOTH,
    );
    image.paint(11, base - 28, Ink::Outline);
    image.paint(15, base - 28, Ink::Outline);
    image.fill_rect(5, base - 31, 16, 2, Ink::Straw2);
    image.fill_rect(8, base - 34, 10, 3, Ink::Straw3);
    image.fill_rect(8, base - 32, 10, 1, Ink::Cherry);
    sprite
}

fn hill_cross() -> Sprite {
    let mut sprite = canvas_for(30, 60, 7);
    let base = sprite.anchor.1;
    let image = &mut sprite.image;
    brush::shadow(image, (16.0, base as f32), (11.0, 3.0));
    let mut rng = Rng::new(0xC405);
    for _ in 0..7 {
        let center = (
            15.0 + rng.between(-8.0, 8.0),
            base as f32 - rng.between(1.0, 4.0),
        );
        brush::blob(
            image,
            center,
            (rng.between(2.5, 4.0), 2.5),
            &STONE,
            Grain::SMOOTH,
        );
    }
    brush::column(
        image,
        13,
        (base - 52, base - 3),
        &[Ink::Bark3, Ink::Bark2, Ink::Bark2, Ink::Bark1],
    );
    image.fill_rect(4, base - 42, 22, 4, Ink::Bark2);
    image.fill_rect(4, base - 42, 22, 1, Ink::Bark3);
    sprite
}

fn shrine() -> Sprite {
    let mut sprite = canvas_for(20, 34, 2);
    let base = sprite.anchor.1;
    let image = &mut sprite.image;
    brush::shadow(image, (10.0, base as f32), (6.0, 2.0));
    brush::column(image, 9, (base - 14, base), &[Ink::Bark3, Ink::Bark1]);
    image.fill_rect(4, base - 26, 12, 12, Ink::Wall2);
    image.fill_rect(12, base - 26, 4, 12, Ink::Wall1);
    image.fill_rect(6, base - 23, 8, 8, Ink::Trim0);
    image.fill_rect(9, base - 22, 2, 6, Ink::Lilac1);
    image.fill_rect(9, base - 22, 2, 2, Ink::Skin3);
    image.paint(10, base - 21, Ink::Sun1);
    roof(image, (2, base - 31), (16, 5), TERRACOTTA);
    image.fill_rect(9, base - 34, 2, 4, Ink::Sun1);
    image.fill_rect(8, base - 33, 4, 1, Ink::Sun1);
    for (x, ink) in [
        (5, Ink::Sun1),
        (7, Ink::Rose1),
        (13, Ink::Snow),
        (15, Ink::Rose1),
    ] {
        image.paint(x, base - 1, ink);
        image.paint(x, base, Ink::Leaf2);
    }
    sprite
}

fn windsock() -> Sprite {
    let mut sprite = canvas_for(28, 40, 6);
    let base = sprite.anchor.1;
    let image = &mut sprite.image;
    brush::shadow(image, (9.0, base as f32), (4.0, 1.5));
    brush::column(image, 7, (base - 34, base), &[Ink::Stone3, Ink::Stone1]);
    for (step, ink) in [Ink::Cherry, Ink::Snow, Ink::Cherry, Ink::Snow]
        .into_iter()
        .enumerate()
    {
        let x = 9 + step as i32 * 4;
        let shrink = step as i32 / 2;
        image.fill_rect(x, base - 34 + shrink + step as i32, 4, 7 - 2 * shrink, ink);
    }
    sprite
}

fn swing() -> Sprite {
    let mut sprite = canvas_for(58, 52, 32);
    let base = sprite.anchor.1 as f32;
    let image = &mut sprite.image;
    let seat = SWING_ROPES[0] + 5;
    brush::shadow(image, (seat as f32, base - 1.0), (8.0, 1.6));
    let branch = base - 41.0;
    brush::line(image, (4.0, branch + 5.0), (56.0, branch - 1.0), Ink::Bark2);
    brush::line(image, (4.0, branch + 6.0), (56.0, branch), Ink::Bark1);
    let grain = Grain::new(0x5A1A_6E0D, 0.9);
    for (x, y, radius) in [(7.0, 3.0, 6.5), (20.0, -1.0, 4.5), (55.0, -3.0, 4.5)] {
        brush::ball(image, (x, branch + y), radius, &MANGO_LEAVES, grain);
    }
    image.fill_rect(seat - 8, base as i32 - 9, 16, 2, Ink::Bark3);
    image.fill_rect(seat - 8, base as i32 - 7, 16, 1, Ink::Bark1);
    sprite
}

fn clothesline() -> Sprite {
    let mut sprite = canvas_for(60, 34, 4);
    let base = sprite.anchor.1;
    let image = &mut sprite.image;
    for x in [4, 54] {
        brush::shadow(image, (x as f32 + 1.0, base as f32), (3.0, 1.2));
        brush::column(image, x, (base - 26, base), &[Ink::Bark3, Ink::Bark1]);
    }
    let clothes = [
        (10, 9, 12, Ink::Coral1),
        (22, 8, 9, Ink::Snow),
        (33, 9, 14, Ink::Lilac1),
        (45, 7, 8, Ink::Denim2),
    ];
    for (x, width, height, ink) in clothes {
        let top = base - 21 - clothesline_sag(x + width / 2);
        image.fill_rect(x, top, width, height, ink);
        image.fill_rect(x + width - 2, top, 2, height, Ink::Mist);
    }
    sprite
}

fn gate() -> Sprite {
    let mut sprite = canvas_for(40, 32, 6);
    let base = sprite.anchor.1;
    let image = &mut sprite.image;
    brush::shadow(image, (22.0, base as f32 - 2.0), (16.0, 2.0));
    brush::column(
        image,
        6,
        (base - 26, base),
        &[Ink::Bark3, Ink::Bark2, Ink::Bark1],
    );
    for rail in [base - 22, base - 16, base - 10] {
        image.fill_rect(9, rail, 28, 2, Ink::Bark3);
        image.fill_rect(9, rail + 2, 28, 1, Ink::Bark1);
    }
    brush::line(
        image,
        (9.0, base as f32 - 9.0),
        (36.0, base as f32 - 22.0),
        Ink::Bark4,
    );
    brush::column(image, 35, (base - 23, base - 8), &[Ink::Bark3, Ink::Bark1]);
    sprite
}

fn lookout() -> Sprite {
    let mut sprite = canvas_for(60, 64, 6);
    let base = sprite.anchor.1;
    let image = &mut sprite.image;
    brush::shadow(image, (31.0, base as f32), (28.0, 4.0));
    let grain = Grain::new(0x0B5E_7A11, 0.6);
    brush::blob(
        image,
        (22.0, base as f32 - 22.0),
        (14.0, 18.0),
        &STONE,
        grain,
    );
    brush::blob(
        image,
        (38.0, base as f32 - 16.0),
        (16.0, 14.0),
        &STONE,
        grain,
    );
    brush::blob(image, (30.0, base as f32 - 8.0), (24.0, 8.0), &STONE, grain);
    brush::sprinkle(image, &[Ink::Stone3, Ink::Stone4], Ink::Moss3, 0.12, 0x0B5E);
    sprite
}
