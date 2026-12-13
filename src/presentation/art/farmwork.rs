use crate::domain::garden::{CropKind, Stage};
use crate::domain::random::Rng;
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

use super::brush::{self, Grain};
use super::scenery::Sprite;

const SWAYS: [f32; 3] = [-1.5, 0.0, 1.5];
const STAGES: [Stage; 4] = [Stage::Sprout, Stage::Young, Stage::Grown, Stage::Ripe];
const CROPS: [CropKind; 4] = [
    CropKind::Wheat,
    CropKind::Corn,
    CropKind::Carrot,
    CropKind::Pumpkin,
];
const PUMPKIN: [Ink; 3] = [Ink::Roof2, Ink::Orange, Ink::Sun1];
const GREEN_PUMPKIN: [Ink; 3] = [Ink::Leaf1, Ink::Leaf2, Ink::Leaf3];

pub struct Farmwork {
    gates: Vec<Sprite>,
    wheat: Vec<Sprite>,
    crops: Vec<Sprite>,
    hole: Sprite,
}

impl Farmwork {
    pub fn paint() -> Farmwork {
        Farmwork {
            gates: [(false, false), (false, true), (true, false), (true, true)]
                .into_iter()
                .map(|(open, upright)| gate(open, upright))
                .collect(),
            wheat: SWAYS.iter().map(|sway| wheat(*sway, 0x7121_6011)).collect(),
            crops: CROPS
                .iter()
                .flat_map(|kind| STAGES.iter().map(move |stage| crop(*kind, *stage)))
                .collect(),
            hole: hole(),
        }
    }

    pub fn gate(&self, open: bool, upright: bool) -> &Sprite {
        &self.gates[usize::from(open) * 2 + usize::from(upright)]
    }

    pub fn wheat(&self, sway: f32) -> &Sprite {
        let index = ((sway + 1.0) * 1.5).round().clamp(0.0, 2.0) as usize;
        &self.wheat[index]
    }

    pub fn crop(&self, kind: CropKind, stage: Stage) -> &Sprite {
        let kind_index = CROPS.iter().position(|crop| *crop == kind).unwrap_or(0);
        let stage_index = STAGES.iter().position(|step| *step == stage).unwrap_or(0);
        &self.crops[kind_index * STAGES.len() + stage_index]
    }

    pub fn hole(&self) -> &Sprite {
        &self.hole
    }
}

fn sprite(size: (i32, i32), anchor: (i32, i32)) -> Sprite {
    Sprite {
        image: Image::blank(size.0, size.1),
        anchor,
    }
}

fn gate(open: bool, upright: bool) -> Sprite {
    let mut gate = sprite((16, 24), (8, 20));
    let image = &mut gate.image;
    if upright {
        brush::column(image, 7, (4, 21), &[Ink::Bark3, Ink::Bark2, Ink::Bark1]);
        if !open {
            for y in [6, 11, 16] {
                image.fill_rect(5, y, 6, 2, Ink::Bark3);
                image.fill_rect(5, y + 2, 6, 1, Ink::Bark1);
            }
            image.fill_rect(6, 9, 4, 1, Ink::Sun0);
        } else {
            for y in [9, 14] {
                image.fill_rect(10, y, 6, 2, Ink::Bark4);
                image.fill_rect(10, y + 2, 6, 1, Ink::Bark2);
            }
            brush::column(image, 14, (8, 18), &[Ink::Bark3, Ink::Bark1]);
        }
    } else {
        for x in [0, 13] {
            brush::column(image, x, (6, 21), &[Ink::Bark3, Ink::Bark2, Ink::Bark1]);
            image.fill_rect(x, 5, 3, 1, Ink::Bark4);
        }
        if open {
            brush::column(image, 3, (8, 20), &[Ink::Bark4, Ink::Bark3, Ink::Bark2]);
            image.fill_rect(3, 10, 3, 1, Ink::Bark1);
            image.fill_rect(3, 16, 3, 1, Ink::Bark1);
        } else {
            for y in [9, 14] {
                image.fill_rect(3, y, 10, 2, Ink::Bark3);
                image.fill_rect(3, y + 2, 10, 1, Ink::Bark1);
            }
            brush::line(image, (3.0, 17.0), (12.0, 9.0), Ink::Bark4);
            image.fill_rect(11, 12, 2, 2, Ink::Sun0);
        }
    }
    brush::outline(image);
    gate
}

fn wheat(sway: f32, salt: u64) -> Sprite {
    let mut field = sprite((18, 26), (9, 21));
    let mut rng = Rng::new(salt);
    let image = &mut field.image;
    for stalk in 0..7 {
        let root_x = 2.5 + stalk as f32 * 2.2 + rng.between(-0.6, 0.6);
        let root_y = 21.0 + rng.between(-3.0, 1.0);
        let height = rng.between(13.0, 18.0);
        let top = (root_x + sway, root_y - height);
        brush::line(
            image,
            (root_x, root_y),
            top,
            if stalk % 2 == 0 {
                Ink::Straw1
            } else {
                Ink::Straw2
            },
        );
        let head = (top.0.floor() as i32, top.1.floor() as i32);
        image.fill_rect(head.0, head.1, 2, 4, Ink::Straw3);
        image.paint(head.0, head.1, Ink::Straw4);
        image.paint(head.0 + 1, head.1 + 3, Ink::Straw2);
    }
    field
}

fn crop(kind: CropKind, stage: Stage) -> Sprite {
    if stage == Stage::Sprout {
        return sprout();
    }
    match (kind, stage) {
        (CropKind::Wheat, Stage::Ripe) => wheat(0.0, 0x5EED),
        (CropKind::Wheat, _) => blades(stage, Ink::Leaf3, Ink::Leaf4),
        (CropKind::Corn, _) => corn(stage),
        (CropKind::Carrot, _) => carrot(stage),
        (CropKind::Pumpkin, _) => pumpkin(stage),
    }
}

fn sprout() -> Sprite {
    let mut sprout = sprite((10, 10), (5, 7));
    let image = &mut sprout.image;
    image.fill_rect(5, 4, 1, 4, Ink::Leaf2);
    image.fill_rect(3, 3, 2, 1, Ink::Leaf4);
    image.fill_rect(6, 2, 2, 1, Ink::Leaf3);
    brush::outline(image);
    sprout
}

fn blades(stage: Stage, body: Ink, tip: Ink) -> Sprite {
    let height = if stage == Stage::Young { 7.0 } else { 12.0 };
    let mut tuft = sprite((14, 18), (7, 15));
    let mut rng = Rng::new(0xB1AD);
    for blade in 0..5 {
        let root = (3.5 + blade as f32 * 1.8, 15.0);
        let top = (
            root.0 + rng.between(-1.5, 1.5),
            root.1 - height * rng.between(0.7, 1.0),
        );
        brush::line(&mut tuft.image, root, top, body);
        tuft.image.paint(top.0 as i32, top.1 as i32, tip);
    }
    tuft
}

fn corn(stage: Stage) -> Sprite {
    let height = match stage {
        Stage::Young => 9,
        _ => 20,
    };
    let mut plant = sprite((14, 26), (7, 23));
    let image = &mut plant.image;
    brush::column(image, 6, (23 - height, 23), &[Ink::Leaf3, Ink::Leaf2]);
    for (y, side) in [(20, -1.0), (16, 1.0), (11, -1.0), (7, 1.0)] {
        if 23 - y > height {
            continue;
        }
        brush::line(
            image,
            (7.0, y as f32),
            (7.0 + side * 5.0, y as f32 + 3.0),
            Ink::Leaf3,
        );
    }
    if stage == Stage::Ripe {
        brush::blob(
            image,
            (9.5, 12.0),
            (1.6, 3.2),
            &[Ink::Sun0, Ink::Sun1, Ink::Sun2],
            Grain::SMOOTH,
        );
        image.fill_rect(9, 8, 1, 2, Ink::Straw2);
    }
    brush::outline(image);
    plant
}

fn carrot(stage: Stage) -> Sprite {
    let mut plant = sprite((14, 14), (7, 11));
    let image = &mut plant.image;
    let reach = if stage == Stage::Young { 3.0 } else { 5.0 };
    for angle in [-0.9_f32, -0.3, 0.3, 0.9] {
        let tip = (7.0 + angle * reach, 10.0 - reach * 1.3);
        brush::line(image, (7.0, 10.0), tip, Ink::Leaf3);
        image.paint(tip.0 as i32, tip.1 as i32, Ink::Leaf4);
    }
    if stage == Stage::Ripe {
        image.fill_rect(5, 10, 4, 2, Ink::Orange);
        image.fill_rect(5, 10, 4, 1, Ink::Roof3);
    }
    brush::outline(image);
    plant
}

fn pumpkin(stage: Stage) -> Sprite {
    let mut plant = sprite((18, 14), (9, 11));
    let image = &mut plant.image;
    let grain = Grain::new(0x9A3B, 0.5);
    brush::line(image, (2.0, 10.0), (15.0, 9.0), Ink::Leaf2);
    for x in [4.0, 13.0] {
        brush::ball(
            image,
            (x, 8.0),
            2.4,
            &[Ink::Leaf2, Ink::Leaf3, Ink::Leaf4],
            grain,
        );
    }
    match stage {
        Stage::Grown => brush::blob(image, (9.0, 9.0), (2.8, 2.2), &GREEN_PUMPKIN, Grain::SMOOTH),
        Stage::Ripe => {
            brush::blob(image, (9.0, 8.5), (4.4, 3.4), &PUMPKIN, Grain::SMOOTH);
            image.fill_rect(7, 7, 1, 4, Ink::Roof2);
            image.fill_rect(10, 7, 1, 4, Ink::Roof2);
            image.fill_rect(9, 4, 1, 2, Ink::Leaf1);
        }
        _ => {}
    }
    brush::outline(image);
    plant
}

fn hole() -> Sprite {
    let mut hole = sprite((16, 12), (8, 6));
    let image = &mut hole.image;
    brush::blob(image, (8.0, 6.5), (6.0, 3.6), &[Ink::Soil3], Grain::SMOOTH);
    brush::blob(image, (8.0, 6.0), (4.6, 2.6), &[Ink::Soil0], Grain::SMOOTH);
    brush::blob(image, (8.5, 6.8), (3.4, 1.6), &[Ink::Bark0], Grain::SMOOTH);
    for (x, y) in [(2, 4), (13, 5), (3, 8), (12, 9)] {
        image.paint(x, y, Ink::Soil2);
    }
    hole
}
