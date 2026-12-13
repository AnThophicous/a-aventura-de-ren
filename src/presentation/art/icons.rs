use crate::domain::items::Item;
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

use super::brush::{self, Grain};

pub const ICON_SIZE: i32 = 12;

const WOOD: [Ink; 3] = [Ink::Bark1, Ink::Bark2, Ink::Bark3];
const METAL: [Ink; 3] = [Ink::Stone2, Ink::Stone3, Ink::Stone4];
const STONE: [Ink; 4] = [Ink::Stone1, Ink::Stone2, Ink::Stone3, Ink::Stone4];
const BREAD: [Ink; 4] = [Ink::Bark2, Ink::Bark3, Ink::Bark4, Ink::Sand2];
const POUCH: [Ink; 3] = [Ink::Cream0, Ink::Cream1, Ink::Paper];
const GOLD: [Ink; 3] = [Ink::Sun0, Ink::Sun1, Ink::Sun2];
const PUMPKIN: [Ink; 3] = [Ink::Roof2, Ink::Orange, Ink::Sun1];
const CLAY: [Ink; 3] = [Ink::Soil0, Ink::Roof1, Ink::Roof2];
const POTATO: [Ink; 3] = [Ink::Soil1, Ink::Soil2, Ink::Soil3];
const CRYSTAL: [Ink; 3] = [Ink::Water4, Ink::Water5, Ink::Foam];
const CORN: [Ink; 3] = [Ink::Sun0, Ink::Sun1, Ink::Sun2];

pub struct Icons {
    items: Vec<[Image; 4]>,
    heart: Image,
    sparkle: Image,
}

impl Icons {
    pub fn paint() -> Icons {
        Icons {
            items: Item::ALL
                .into_iter()
                .map(|item| {
                    let upright = paint_item(item);
                    [0, 1, 2, 3].map(|turns| upright.turned(turns))
                })
                .collect(),
            heart: heart(),
            sparkle: sparkle(),
        }
    }

    pub fn of(&self, item: Item) -> &Image {
        &self.items[item as usize][0]
    }

    pub fn turned(&self, item: Item, quarter_turns: i32) -> &Image {
        &self.items[item as usize][quarter_turns.rem_euclid(4) as usize]
    }

    pub fn heart(&self) -> &Image {
        &self.heart
    }

    pub fn sparkle(&self) -> &Image {
        &self.sparkle
    }
}

fn paint_item(item: Item) -> Image {
    let mut image = Image::blank(ICON_SIZE, ICON_SIZE);
    let canvas = &mut image;
    match item {
        Item::Axe => {
            stick(canvas, (2.0, 10.0), (7.0, 3.0));
            canvas.fill_rect(6, 2, 3, 3, Ink::Stone3);
            canvas.fill_rect(9, 1, 1, 5, Ink::Stone4);
            canvas.fill_rect(10, 2, 1, 3, Ink::Stone4);
            canvas.fill_rect(6, 4, 3, 1, Ink::Stone2);
        }
        Item::Hoe => {
            stick(canvas, (2.0, 10.0), (8.0, 2.0));
            canvas.fill_rect(8, 1, 2, 1, Ink::Stone2);
            canvas.fill_rect(9, 2, 2, 5, Ink::Stone3);
            canvas.fill_rect(10, 2, 1, 5, Ink::Stone4);
        }
        Item::WateringCan => {
            canvas.fill_rect(2, 5, 6, 5, Ink::Leaf3);
            canvas.fill_rect(2, 5, 2, 5, Ink::Leaf4);
            canvas.fill_rect(6, 5, 2, 5, Ink::Leaf2);
            canvas.fill_rect(2, 4, 6, 1, Ink::Leaf4);
            brush::line(canvas, (3.0, 4.0), (4.0, 2.0), Ink::Leaf2);
            brush::line(canvas, (4.0, 2.0), (6.0, 2.0), Ink::Leaf2);
            brush::line(canvas, (6.0, 2.0), (7.0, 4.0), Ink::Leaf2);
            brush::line(canvas, (8.0, 8.0), (10.0, 5.0), Ink::Leaf2);
            canvas.fill_rect(10, 4, 1, 2, Ink::Leaf4);
        }
        Item::Shovel => {
            stick(canvas, (3.0, 1.0), (6.0, 6.0));
            canvas.fill_rect(2, 1, 3, 1, Ink::Bark3);
            brush::blob(canvas, (7.0, 8.5), (2.6, 2.8), &METAL, Grain::SMOOTH);
        }
        Item::Bread => {
            brush::blob(canvas, (6.0, 7.0), (5.0, 3.3), &BREAD, Grain::SMOOTH);
            for x in [4, 6, 8] {
                canvas.paint(x, 6, Ink::Sand2);
                canvas.paint(x + 1, 5, Ink::Sand2);
            }
        }
        Item::WheatSeeds => pouch(canvas, Ink::Straw3),
        Item::CornSeeds => pouch(canvas, Ink::Sun1),
        Item::CarrotSeeds => pouch(canvas, Ink::Orange),
        Item::PumpkinSeeds => pouch(canvas, Ink::Sand2),
        Item::Wheat => {
            for top in [3.0, 5.5, 8.5] {
                brush::line(canvas, (6.0, 10.0), (top, 3.0), Ink::Straw1);
                canvas.fill_rect(top as i32 - 1, 1, 2, 3, Ink::Straw3);
                canvas.paint(top as i32 - 1, 1, Ink::Straw4);
            }
            canvas.fill_rect(4, 7, 4, 1, Ink::Bark3);
        }
        Item::Corn => {
            brush::blob(
                canvas,
                (6.0, 6.0),
                (2.6, 4.6),
                &CORN,
                Grain::new(0xC0A, 0.6),
            );
            brush::line(canvas, (3.0, 10.0), (4.0, 4.0), Ink::Leaf3);
            brush::line(canvas, (9.0, 10.0), (8.0, 4.0), Ink::Leaf2);
            canvas.fill_rect(5, 10, 3, 1, Ink::Leaf2);
        }
        Item::Carrot => {
            brush::line(canvas, (4.0, 4.0), (9.0, 10.0), Ink::Roof2);
            brush::line(canvas, (5.0, 4.0), (9.5, 9.0), Ink::Orange);
            brush::line(canvas, (4.0, 5.0), (8.0, 10.0), Ink::Orange);
            brush::line(canvas, (3.0, 3.0), (1.0, 1.0), Ink::Leaf3);
            brush::line(canvas, (4.0, 3.0), (4.0, 1.0), Ink::Leaf2);
            brush::line(canvas, (3.0, 4.0), (1.0, 4.0), Ink::Leaf3);
        }
        Item::Pumpkin => {
            brush::blob(canvas, (6.0, 7.0), (4.6, 3.8), &PUMPKIN, Grain::SMOOTH);
            for x in [4, 8] {
                canvas.fill_rect(x, 5, 1, 4, Ink::Roof2);
            }
            canvas.fill_rect(6, 2, 1, 2, Ink::Leaf2);
            canvas.paint(7, 2, Ink::Leaf3);
        }
        Item::Wood => {
            canvas.fill_rect(3, 4, 8, 5, Ink::Bark2);
            canvas.fill_rect(3, 4, 8, 1, Ink::Bark3);
            canvas.fill_rect(3, 8, 8, 1, Ink::Bark1);
            brush::blob(canvas, (3.0, 6.5), (2.0, 2.6), &[Ink::Bark4], Grain::SMOOTH);
            canvas.paint(3, 6, Ink::Bark3);
        }
        Item::Stone => brush::blob(
            canvas,
            (6.0, 7.0),
            (4.2, 3.2),
            &STONE,
            Grain::new(0x570E, 0.5),
        ),
        Item::Clay => {
            brush::blob(
                canvas,
                (6.0, 7.0),
                (4.4, 3.2),
                &CLAY,
                Grain::new(0xC1A7, 0.4),
            );
            canvas.paint(5, 5, Ink::Roof3);
        }
        Item::Worm => {
            for (from, to) in [
                ((2.0, 8.0), (4.0, 6.0)),
                ((4.0, 6.0), (6.0, 8.0)),
                ((6.0, 8.0), (8.0, 6.0)),
                ((8.0, 6.0), (10.0, 7.0)),
            ] {
                brush::line(canvas, from, to, Ink::Rose1);
                brush::line(
                    canvas,
                    (from.0, from.1 + 1.0),
                    (to.0, to.1 + 1.0),
                    Ink::Rose0,
                );
            }
            canvas.paint(10, 6, Ink::Outline);
        }
        Item::Potato => {
            brush::blob(canvas, (6.0, 7.0), (4.4, 3.4), &POTATO, Grain::SMOOTH);
            for (x, y) in [(4, 6), (7, 8), (8, 5)] {
                canvas.paint(x, y, Ink::Soil0);
            }
        }
        Item::OldCoin => {
            brush::ball(canvas, (6.0, 6.0), 4.3, &GOLD, Grain::SMOOTH);
            canvas.fill_rect(6, 3, 1, 6, Ink::Sun0);
            canvas.fill_rect(4, 5, 5, 1, Ink::Sun0);
        }
        Item::Crystal => {
            for row in 0..9 {
                let half = if row < 3 {
                    row + 1
                } else if row > 5 {
                    9 - row
                } else {
                    3
                };
                for x in 6 - half..6 + half {
                    let ink = if x < 6 { CRYSTAL[1] } else { CRYSTAL[0] };
                    canvas.paint(x, 1 + row, ink);
                }
            }
            canvas.fill_rect(5, 2, 1, 4, Ink::Snow);
        }
        Item::Milk => {
            canvas.fill_rect(4, 4, 5, 7, Ink::Snow);
            canvas.fill_rect(7, 4, 2, 7, Ink::Mist);
            canvas.fill_rect(5, 1, 3, 3, Ink::Snow);
            canvas.fill_rect(5, 1, 3, 1, Ink::Trim1);
            canvas.fill_rect(4, 7, 5, 2, Ink::Trim1);
        }
        Item::Egg => {
            brush::blob(
                canvas,
                (6.0, 6.5),
                (3.4, 4.4),
                &[Ink::Cream0, Ink::Cream1, Ink::Paper],
                Grain::SMOOTH,
            );
            canvas.paint(5, 4, Ink::Snow);
        }
    }
    brush::outline(&mut image);
    image
}

fn stick(image: &mut Image, from: (f32, f32), to: (f32, f32)) {
    brush::line(image, from, to, WOOD[2]);
    brush::line(image, (from.0 + 1.0, from.1), (to.0 + 1.0, to.1), WOOD[0]);
}

fn pouch(image: &mut Image, seed: Ink) {
    brush::blob(image, (6.0, 7.5), (3.8, 3.4), &POUCH, Grain::SMOOTH);
    image.fill_rect(5, 3, 3, 2, Ink::Cream0);
    image.fill_rect(4, 4, 5, 1, Ink::Bark2);
    for (x, y) in [(5, 7), (7, 8), (6, 9), (8, 6)] {
        image.paint(x, y, seed);
    }
}

fn heart() -> Image {
    let mut image = brush::drawing(
        &[
            ".hh.hh.", "hHhhhhh", "hhhhhhh", ".hhhhh.", "..hhh..", "...h...",
        ],
        &[('h', Ink::Cherry), ('H', Ink::Rose2)],
    );
    brush::outline(&mut image);
    image
}

fn sparkle() -> Image {
    brush::drawing(
        &[
            "...s...", "...S...", ".s.S.s.", "sSSSSSs", ".s.S.s.", "...S...", "...s...",
        ],
        &[('S', Ink::Snow), ('s', Ink::Sun2)],
    )
}
