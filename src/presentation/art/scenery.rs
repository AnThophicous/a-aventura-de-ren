use std::f32::consts::{FRAC_PI_2, PI};

use crate::domain::geometry::TilePos;
use crate::domain::random::{Rng, hash_point, mix};
use crate::domain::world::{Feature, Ground, TILE_KINDS};
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

use super::brush::{self, Grain};

const VARIANTS: u64 = 3;
const PLACEMENT_SALT: u64 = 0x5CE7_E41A;
const LEAFY_GRAIN: f32 = 0.9;

const BARK: [Ink; 3] = [Ink::Bark1, Ink::Bark2, Ink::Bark3];
const PALE_BARK: [Ink; 3] = [Ink::Bark2, Ink::Bark3, Ink::Bark4];
const GREEN: [Ink; 4] = [Ink::Leaf1, Ink::Leaf2, Ink::Leaf3, Ink::Leaf4];
const DEEP_GREEN: [Ink; 4] = [Ink::Leaf0, Ink::Leaf1, Ink::Leaf2, Ink::Leaf3];
const FOREST_GREEN: [Ink; 4] = [Ink::Moss1, Ink::Leaf1, Ink::Leaf2, Ink::Leaf3];
const OLIVE: [Ink; 4] = [Ink::Moss2, Ink::Moss3, Ink::Leaf3, Ink::Straw3];
const STONE: [Ink; 4] = [Ink::Stone1, Ink::Stone2, Ink::Stone3, Ink::Stone4];
const MEADOW_BLOSSOMS: [Ink; 5] = [Ink::Snow, Ink::Sun1, Ink::Rose1, Ink::Lilac1, Ink::Cherry];
const CERRADO_BLOSSOMS: [Ink; 4] = [Ink::Lilac1, Ink::Sun1, Ink::Snow, Ink::Rose2];
const HIGHLAND_BLOSSOMS: [Ink; 4] = [Ink::Snow, Ink::Lilac2, Ink::Sun2, Ink::Rose1];
const SAGE: [Ink; 4] = [Ink::Sage0, Ink::Sage1, Ink::Sage2, Ink::Sage3];
const TERMITE_EARTH: [Ink; 4] = [Ink::Bark1, Ink::Soil1, Ink::Roof1, Ink::Soil2];

pub struct Sprite {
    pub image: Image,
    pub anchor: (i32, i32),
}

impl Sprite {
    fn blank(size: (i32, i32), anchor: (i32, i32)) -> Sprite {
        Sprite {
            image: Image::blank(size.0, size.1),
            anchor,
        }
    }

    pub fn corner_for(&self, foot: (i32, i32), mirrored: bool) -> (i32, i32) {
        let anchor_x = if mirrored {
            self.image.width() - 1 - self.anchor.0
        } else {
            self.anchor.0
        };
        (foot.0 - anchor_x, foot.1 - self.anchor.1)
    }
}

pub struct Placement<'a> {
    pub sprite: &'a Sprite,
    pub mirrored: bool,
    pub nudge: (i32, i32),
}

#[derive(Clone, Copy)]
enum Posture {
    Standing,
    Lying,
}

#[derive(Clone, Copy)]
struct TreeShape {
    size: (i32, i32),
    trunk: (i32, i32),
    crown_rise: f32,
    clump_radius: f32,
    clumps: usize,
    spread: (f32, f32),
    leaves: [Ink; 4],
    fruit: Option<(Ink, f32)>,
    bark: [Ink; 3],
}

#[derive(Clone, Copy)]
enum Look {
    Leafy(TreeShape),
    Araucaria,
    Palm,
    Bamboo,
    Shrub([Ink; 4], Option<Ink>),
    Pebble,
    Boulder(bool),
    Stump,
    Sunflower,
    Cattail,
    Tuft(Ink, Ink),
    Blossoms(&'static [Ink]),
    Mushrooms,
    Fern,
    LilyPad,
    SteppingStones,
    TermiteMound,
}

const MEADOW_TREE: TreeShape = TreeShape {
    size: (32, 42),
    trunk: (4, 14),
    crown_rise: 22.0,
    clump_radius: 6.5,
    clumps: 7,
    spread: (8.0, 6.0),
    leaves: GREEN,
    fruit: None,
    bark: BARK,
};

const FOREST_TREE: TreeShape = TreeShape {
    size: (38, 50),
    trunk: (4, 16),
    crown_rise: 28.0,
    clump_radius: 7.5,
    clumps: 9,
    spread: (10.0, 8.0),
    leaves: FOREST_GREEN,
    ..MEADOW_TREE
};

const IPE: TreeShape = TreeShape {
    size: (36, 46),
    trunk: (3, 16),
    crown_rise: 27.0,
    clump_radius: 6.0,
    clumps: 8,
    spread: (11.0, 6.0),
    leaves: [Ink::Sun0, Ink::Sun1, Ink::Sun1, Ink::Sun2],
    ..MEADOW_TREE
};

const MANGO_TREE: TreeShape = TreeShape {
    size: (48, 52),
    trunk: (6, 14),
    crown_rise: 30.0,
    clump_radius: 8.5,
    clumps: 11,
    spread: (13.0, 8.0),
    leaves: DEEP_GREEN,
    fruit: Some((Ink::Orange, 0.012)),
    bark: BARK,
};

const JABUTICABA_TREE: TreeShape = TreeShape {
    size: (34, 40),
    trunk: (5, 13),
    crown_rise: 23.0,
    clump_radius: 6.0,
    clumps: 8,
    spread: (9.0, 5.0),
    leaves: DEEP_GREEN,
    fruit: Some((Ink::Plum, 0.02)),
    bark: PALE_BARK,
};

const ORANGE_TREE: TreeShape = TreeShape {
    size: (28, 36),
    trunk: (3, 11),
    crown_rise: 18.0,
    clump_radius: 5.5,
    clumps: 6,
    spread: (6.0, 5.0),
    leaves: GREEN,
    fruit: Some((Ink::Orange, 0.05)),
    bark: BARK,
};

const CERRADO_TREE: TreeShape = TreeShape {
    size: (34, 38),
    trunk: (3, 15),
    crown_rise: 22.0,
    clump_radius: 4.8,
    clumps: 5,
    spread: (11.0, 3.5),
    leaves: OLIVE,
    fruit: None,
    bark: PALE_BARK,
};

const ANCIENT_TREE: TreeShape = TreeShape {
    size: (96, 112),
    trunk: (12, 30),
    crown_rise: 66.0,
    clump_radius: 13.0,
    clumps: 24,
    spread: (31.0, 21.0),
    leaves: FOREST_GREEN,
    fruit: None,
    bark: BARK,
};

pub struct Scenery {
    families: Vec<Vec<Sprite>>,
    standing: [[Option<usize>; Ground::COUNT]; Feature::COUNT],
    lying: [[Option<usize>; Ground::COUNT]; Feature::COUNT],
    fences: Vec<Sprite>,
}

impl Scenery {
    pub fn paint() -> Scenery {
        let mut scenery = Scenery {
            families: Vec::new(),
            standing: [[None; Ground::COUNT]; Feature::COUNT],
            lying: [[None; Ground::COUNT]; Feature::COUNT],
            fences: (0..16).map(fence).collect(),
        };
        for kind in &TILE_KINDS {
            let Some((posture, look)) = look_of(kind.feature, kind.ground) else {
                continue;
            };
            let family = (0..VARIANTS)
                .map(|variant| paint(look, &mut Rng::new(mix(kind.symbol as u64 * 97 + variant))))
                .collect();
            scenery.families.push(family);
            let table = match posture {
                Posture::Standing => &mut scenery.standing,
                Posture::Lying => &mut scenery.lying,
            };
            table[kind.feature as usize][kind.ground as usize] = Some(scenery.families.len() - 1);
        }
        scenery
    }

    pub fn standing(
        &self,
        feature: Feature,
        ground: Ground,
        tile: TilePos,
    ) -> Option<Placement<'_>> {
        self.standing[feature as usize][ground as usize].map(|family| self.place(family, tile))
    }

    pub fn lying(&self, feature: Feature, ground: Ground, tile: TilePos) -> Option<Placement<'_>> {
        self.lying[feature as usize][ground as usize].map(|family| self.place(family, tile))
    }

    pub fn fence(&self, links: usize) -> &Sprite {
        &self.fences[links]
    }

    fn place(&self, family: usize, tile: TilePos) -> Placement<'_> {
        let roll = hash_point(PLACEMENT_SALT, tile.x, tile.y);
        let variants = &self.families[family];
        Placement {
            sprite: &variants[(roll % variants.len() as u64) as usize],
            mirrored: roll & 0x100 != 0,
            nudge: (((roll >> 12) % 5) as i32 - 2, ((roll >> 20) % 3) as i32 - 1),
        }
    }
}

fn look_of(feature: Feature, ground: Ground) -> Option<(Posture, Look)> {
    let standing = |look| Some((Posture::Standing, look));
    let lying = |look| Some((Posture::Lying, look));
    match feature {
        Feature::Empty | Feature::Fence | Feature::Gate | Feature::OpenGate => None,
        Feature::Tree => standing(Look::Leafy(MEADOW_TREE)),
        Feature::ForestTree => standing(Look::Leafy(FOREST_TREE)),
        Feature::Araucaria => standing(Look::Araucaria),
        Feature::CerradoTree => standing(Look::Leafy(CERRADO_TREE)),
        Feature::Palm => standing(Look::Palm),
        Feature::YellowIpe => standing(Look::Leafy(IPE)),
        Feature::PinkIpe => standing(Look::Leafy(TreeShape {
            leaves: [Ink::Rose0, Ink::Rose1, Ink::Rose1, Ink::Rose2],
            ..IPE
        })),
        Feature::PurpleIpe => standing(Look::Leafy(TreeShape {
            leaves: [Ink::Lilac0, Ink::Lilac1, Ink::Lilac1, Ink::Lilac2],
            ..IPE
        })),
        Feature::MangoTree => standing(Look::Leafy(MANGO_TREE)),
        Feature::JabuticabaTree => standing(Look::Leafy(JABUTICABA_TREE)),
        Feature::OrangeTree => standing(Look::Leafy(ORANGE_TREE)),
        Feature::AncientTree => standing(Look::Leafy(ANCIENT_TREE)),
        Feature::Bamboo => standing(Look::Bamboo),
        Feature::Bush => standing(Look::Shrub(shrub_leaves(ground), None)),
        Feature::PitangaBush => standing(Look::Shrub(GREEN, Some(Ink::Cherry))),
        Feature::Rock => standing(Look::Pebble),
        Feature::Boulder => standing(Look::Boulder(matches!(
            ground,
            Ground::Grass | Ground::Highland
        ))),
        Feature::Stump => standing(Look::Stump),
        Feature::Sunflower => standing(Look::Sunflower),
        Feature::Cattail => standing(Look::Cattail),
        Feature::TallGrass => lying(match ground {
            Ground::GoldenGrass => Look::Tuft(Ink::Straw1, Ink::Straw3),
            Ground::Highland => Look::Tuft(Ink::Sage1, Ink::Sage3),
            _ => Look::Tuft(Ink::Leaf2, Ink::Leaf4),
        }),
        Feature::Flowers => lying(Look::Blossoms(match ground {
            Ground::GoldenGrass => &CERRADO_BLOSSOMS,
            Ground::Highland => &HIGHLAND_BLOSSOMS,
            _ => &MEADOW_BLOSSOMS,
        })),
        Feature::Mushrooms => lying(Look::Mushrooms),
        Feature::Fern => lying(Look::Fern),
        Feature::LilyPad => lying(Look::LilyPad),
        Feature::SteppingStones => lying(Look::SteppingStones),
        Feature::TermiteMound => standing(Look::TermiteMound),
    }
}

fn shrub_leaves(ground: Ground) -> [Ink; 4] {
    match ground {
        Ground::GoldenGrass => OLIVE,
        Ground::ForestFloor => FOREST_GREEN,
        Ground::Highland => SAGE,
        _ => GREEN,
    }
}

fn paint(look: Look, rng: &mut Rng) -> Sprite {
    let mut sprite = match look {
        Look::Leafy(shape) => leafy(shape, rng),
        Look::Araucaria => araucaria(rng),
        Look::Palm => palm(rng),
        Look::Bamboo => bamboo(rng),
        Look::Shrub(leaves, berries) => shrub(leaves, berries, rng),
        Look::Pebble => pebble(rng),
        Look::Boulder(mossy) => boulder(mossy, rng),
        Look::Stump => stump(),
        Look::Sunflower => sunflower(rng),
        Look::Cattail => cattail(rng),
        Look::Tuft(blade, tip) => tuft(blade, tip, rng),
        Look::Blossoms(colors) => blossoms(colors, rng),
        Look::Mushrooms => mushrooms(rng),
        Look::Fern => fern(rng),
        Look::LilyPad => lily_pad(rng),
        Look::SteppingStones => stepping_stones(rng),
        Look::TermiteMound => termite_mound(rng),
    };
    if !matches!(look, Look::Tuft(..) | Look::Blossoms(_)) {
        brush::outline(&mut sprite.image);
    }
    sprite
}

fn foot_of(size: (i32, i32), lift: i32) -> (i32, i32) {
    (size.0 / 2, size.1 - lift)
}

fn leafy(shape: TreeShape, rng: &mut Rng) -> Sprite {
    let anchor = foot_of(shape.size, 4);
    let mut sprite = Sprite::blank(shape.size, anchor);
    let base = (anchor.0 as f32, anchor.1 as f32);
    let shade_width = shape.spread.0 * 0.85 + shape.clump_radius * 0.7;
    brush::shadow(
        &mut sprite.image,
        (base.0 + 1.0, base.1 + 0.5),
        (shade_width, 3.5),
    );
    trunk(&mut sprite.image, base, shape.trunk, shape.bark, rng);
    let center = (base.0, base.1 - shape.crown_rise);
    let mut clumps: Vec<(f32, f32, f32)> = (0..shape.clumps)
        .map(|_| {
            let (dx, dy) = rng.point_in_ring(0.0, 1.0);
            let radius = shape.clump_radius * rng.between(0.8, 1.15);
            (
                center.0 + dx * shape.spread.0,
                center.1 + dy * shape.spread.1,
                radius,
            )
        })
        .collect();
    clumps.push((
        center.0,
        center.1 - shape.spread.1 * 0.45,
        shape.clump_radius * 1.1,
    ));
    clumps.sort_by(|first, second| first.1.total_cmp(&second.1));
    let grain = Grain::new(rng.next_u64(), LEAFY_GRAIN);
    for (x, y, radius) in clumps {
        brush::ball(&mut sprite.image, (x, y), radius, &shape.leaves, grain);
    }
    if let Some((ink, density)) = shape.fruit {
        brush::sprinkle(
            &mut sprite.image,
            &shape.leaves[1..],
            ink,
            density,
            rng.next_u64(),
        );
        if shape.bark == PALE_BARK {
            brush::sprinkle(&mut sprite.image, &PALE_BARK, ink, 0.25, rng.next_u64());
        }
    }
    sprite
}

fn trunk(image: &mut Image, base: (f32, f32), size: (i32, i32), bark: [Ink; 3], rng: &mut Rng) {
    let (width, height) = size;
    let bottom = base.1 as i32;
    let flare_reach = width as f32 / 4.0 + 1.0;
    let streaks: Vec<i32> = (0..width / 3 + 1)
        .map(|_| rng.below(width.max(1) as usize) as i32)
        .collect();
    for rise in 0..height {
        let flare = (flare_reach - rise as f32).max(0.0);
        let taper = rise as f32 / height as f32 * 0.9;
        let half = width as f32 / 2.0 + flare - taper;
        let left = (base.0 - half).round() as i32;
        let right = (base.0 + half).round() as i32;
        let span = (right - left).max(1) as f32;
        for x in left..right {
            let across = (x - left) as f32 / span;
            let is_streak = streaks.contains(&(x - left)) && rise % 5 != 0;
            let ink = if across < 0.28 {
                bark[2]
            } else if across > 0.7 || is_streak {
                bark[0]
            } else {
                bark[1]
            };
            image.paint(x, bottom - rise, ink);
        }
    }
    let top = (base.0, (bottom - height) as f32 + 2.0);
    for side in [-1.0, 1.0] {
        let reach = width as f32 + 2.0;
        let tip = (base.0 + side * reach * 0.6, top.1 - reach * 1.2);
        brush::line(image, top, tip, bark[1]);
        brush::line(image, (top.0 + side, top.1), (tip.0 + side, tip.1), bark[0]);
    }
}

fn araucaria(rng: &mut Rng) -> Sprite {
    let size = (42, 62);
    let anchor = foot_of(size, 4);
    let mut sprite = Sprite::blank(size, anchor);
    let base = (anchor.0 as f32, anchor.1 as f32);
    brush::shadow(&mut sprite.image, (base.0 + 1.0, base.1 + 0.5), (13.0, 3.5));
    trunk(&mut sprite.image, base, (3, 48), BARK, rng);
    let needles = [Ink::Moss0, Ink::Moss1, Ink::Moss2, Ink::Leaf2];
    let grain = Grain::new(rng.next_u64(), 0.8);
    for side in [-1.0, 1.0] {
        let reach = rng.between(7.0, 10.0);
        let from = (base.0, base.1 - 34.0);
        let tip = (base.0 + side * reach, base.1 - 38.0);
        brush::line(&mut sprite.image, from, tip, Ink::Bark2);
        brush::ball(&mut sprite.image, tip, 3.0, &needles, grain);
    }
    for (rise, half_width, lift) in [(45.0, 16.0, 5.0), (51.0, 11.5, 4.0)] {
        let steps = 6;
        for step in -steps..=steps {
            let along = step as f32 / steps as f32;
            let x = base.0 + along * half_width;
            let y = base.1 - rise - along * along * lift + rng.between(-0.6, 0.6);
            brush::ball(
                &mut sprite.image,
                (x, y),
                rng.between(2.8, 3.6),
                &needles,
                grain,
            );
        }
    }
    sprite
}

fn palm(rng: &mut Rng) -> Sprite {
    let size = (40, 56);
    let anchor = (16, size.1 - 4);
    let mut sprite = Sprite::blank(size, anchor);
    let base = (anchor.0 as f32, anchor.1 as f32);
    brush::shadow(&mut sprite.image, (base.0 + 6.0, base.1 + 0.5), (11.0, 3.0));
    let lean = rng.between(4.0, 7.5);
    let height = 40;
    for rise in 0..height {
        let along = rise as f32 / height as f32;
        let x = (base.0 + lean * along * along) as i32;
        let ring = if (rise / 3) % 2 == 0 {
            Ink::Bark4
        } else {
            Ink::Bark3
        };
        let y = base.1 as i32 - rise;
        sprite.image.paint(x - 1, y, ring);
        sprite.image.paint(x, y, Ink::Bark3);
        sprite.image.paint(x + 1, y, Ink::Bark2);
    }
    let top = (base.0 + lean, base.1 - height as f32);
    for frond in 0..8 {
        let angle = -FRAC_PI_2 + (frond as f32 - 3.5) * 0.52 + rng.between(-0.12, 0.12);
        let length = rng.between(12.0, 16.0);
        let steps = length as i32;
        for step in 0..steps {
            let along = step as f32 / length;
            let x = top.0 + angle.cos() * step as f32;
            let y = top.1 + angle.sin() * step as f32 * 0.55 + along * along * 9.0;
            sprite.image.paint(x as i32, y as i32, Ink::Leaf2);
            sprite.image.paint(x as i32, y as i32 + 1, Ink::Leaf1);
            if step % 2 == 0 && step > 1 {
                sprite.image.paint(x as i32, y as i32 - 1, Ink::Leaf3);
            }
        }
    }
    for (dx, dy) in [(-1.5, 2.5), (1.5, 2.0), (0.0, 3.5)] {
        brush::ball(
            &mut sprite.image,
            (top.0 + dx, top.1 + dy),
            1.6,
            &[Ink::Bark1, Ink::Bark2],
            Grain::SMOOTH,
        );
    }
    sprite
}

fn bamboo(rng: &mut Rng) -> Sprite {
    let size = (32, 58);
    let anchor = foot_of(size, 4);
    let mut sprite = Sprite::blank(size, anchor);
    let base = (anchor.0 as f32, anchor.1 as f32);
    brush::shadow(&mut sprite.image, (base.0 + 1.0, base.1 + 0.5), (11.0, 3.0));
    let mut stalks: Vec<(f32, f32, f32)> = (0..7)
        .map(|_| {
            (
                base.0 + rng.between(-10.0, 10.0),
                rng.between(34.0, 50.0),
                rng.between(-3.5, 3.5),
            )
        })
        .collect();
    stalks.sort_by(|first, second| first.1.total_cmp(&second.1).reverse());
    for (x, height, lean) in stalks {
        let steps = height as i32;
        for rise in 0..steps {
            let along = rise as f32 / height;
            let column = (x + lean * along) as i32;
            let y = base.1 as i32 - rise;
            let is_node = rise % 7 == 6;
            sprite
                .image
                .paint(column, y, if is_node { Ink::Leaf1 } else { Ink::Leaf4 });
            sprite
                .image
                .paint(column + 1, y, if is_node { Ink::Leaf1 } else { Ink::Leaf3 });
            if rise > 10 && rise % 7 == 0 && rng.chance(0.6) {
                let side = if rng.chance(0.5) { -1.0 } else { 1.0 };
                let from = (column as f32 + 0.5, y as f32);
                brush::line(
                    &mut sprite.image,
                    from,
                    (from.0 + side * 4.0, from.1 + 2.0),
                    Ink::Leaf3,
                );
            }
        }
        let crown = (x + lean, base.1 - height);
        for leaf in 0..4 {
            let angle = PI * (0.15 + 0.23 * leaf as f32);
            let tip = (
                crown.0 + angle.cos() * 6.0,
                crown.1 + angle.sin() * 3.0 + 1.0,
            );
            brush::line(
                &mut sprite.image,
                crown,
                tip,
                if leaf % 2 == 0 {
                    Ink::Leaf3
                } else {
                    Ink::Leaf2
                },
            );
        }
    }
    sprite
}

fn shrub(leaves: [Ink; 4], berries: Option<Ink>, rng: &mut Rng) -> Sprite {
    let size = (22, 18);
    let anchor = foot_of(size, 4);
    let mut sprite = Sprite::blank(size, anchor);
    let base = (anchor.0 as f32, anchor.1 as f32);
    brush::shadow(&mut sprite.image, (base.0 + 1.0, base.1 + 0.5), (8.5, 2.5));
    let grain = Grain::new(rng.next_u64(), LEAFY_GRAIN);
    let mut clumps: Vec<(f32, f32)> = (0..4)
        .map(|_| {
            (
                base.0 + rng.between(-4.5, 4.5),
                base.1 - 5.0 + rng.between(-2.0, 1.5),
            )
        })
        .collect();
    clumps.sort_by(|first, second| first.1.total_cmp(&second.1));
    for (x, y) in clumps {
        brush::ball(
            &mut sprite.image,
            (x, y),
            rng.between(4.0, 5.2),
            &leaves,
            grain,
        );
    }
    if let Some(ink) = berries {
        brush::sprinkle(&mut sprite.image, &leaves[1..], ink, 0.07, rng.next_u64());
    }
    sprite
}

fn pebble(rng: &mut Rng) -> Sprite {
    let size = (14, 11);
    let anchor = foot_of(size, 3);
    let mut sprite = Sprite::blank(size, anchor);
    let center = (
        anchor.0 as f32 + rng.between(-1.0, 1.0),
        anchor.1 as f32 - 2.5,
    );
    brush::shadow(
        &mut sprite.image,
        (center.0 + 1.0, center.1 + 2.0),
        (4.8, 2.2),
    );
    brush::blob(
        &mut sprite.image,
        center,
        (rng.between(3.8, 5.0), 3.2),
        &STONE,
        Grain::new(rng.next_u64(), 0.5),
    );
    sprite
}

fn boulder(mossy: bool, rng: &mut Rng) -> Sprite {
    let size = (28, 24);
    let anchor = foot_of(size, 4);
    let mut sprite = Sprite::blank(size, anchor);
    let base = (anchor.0 as f32, anchor.1 as f32);
    brush::shadow(&mut sprite.image, (base.0 + 1.5, base.1), (11.0, 3.0));
    let grain = Grain::new(rng.next_u64(), 0.6);
    let side = rng.between(-4.0, 4.0);
    brush::blob(
        &mut sprite.image,
        (base.0 + side, base.1 - 9.0),
        (6.0, 5.0),
        &STONE,
        grain,
    );
    brush::blob(
        &mut sprite.image,
        (base.0, base.1 - 6.5),
        (9.5, 6.5),
        &STONE,
        grain,
    );
    let crack_start = (base.0 + rng.between(-3.0, 3.0), base.1 - 11.0);
    brush::line(
        &mut sprite.image,
        crack_start,
        (crack_start.0 + 2.0, crack_start.1 + 5.0),
        Ink::Stone1,
    );
    if mossy {
        brush::sprinkle(
            &mut sprite.image,
            &[Ink::Stone3, Ink::Stone4],
            Ink::Moss3,
            0.3,
            rng.next_u64(),
        );
    }
    sprite
}

fn stump() -> Sprite {
    let size = (18, 15);
    let anchor = foot_of(size, 3);
    let mut sprite = Sprite::blank(size, anchor);
    let base = (anchor.0 as f32, anchor.1 as f32);
    brush::shadow(&mut sprite.image, (base.0 + 1.0, base.1 + 0.5), (7.0, 2.5));
    let shades = [
        Ink::Bark3,
        Ink::Bark3,
        Ink::Bark2,
        Ink::Bark2,
        Ink::Bark2,
        Ink::Bark2,
        Ink::Bark1,
        Ink::Bark1,
        Ink::Bark1,
    ];
    brush::column(
        &mut sprite.image,
        anchor.0 - 4,
        (anchor.1 - 6, anchor.1 + 1),
        &shades,
    );
    let top = (base.0 + 0.5, base.1 - 6.5);
    brush::blob(
        &mut sprite.image,
        top,
        (4.8, 2.4),
        &[Ink::Bark4],
        Grain::SMOOTH,
    );
    brush::blob(
        &mut sprite.image,
        top,
        (2.6, 1.2),
        &[Ink::Bark3],
        Grain::SMOOTH,
    );
    sprite.image.paint(top.0 as i32, top.1 as i32, Ink::Bark4);
    sprite
}

fn sunflower(rng: &mut Rng) -> Sprite {
    let size = (16, 30);
    let anchor = foot_of(size, 3);
    let mut sprite = Sprite::blank(size, anchor);
    let base = (anchor.0 as f32, anchor.1 as f32);
    brush::shadow(&mut sprite.image, (base.0 + 1.0, base.1 + 0.5), (4.5, 1.6));
    let height = rng.between(15.0, 19.0);
    let lean = rng.between(-1.5, 1.5);
    let head = (base.0 + lean, base.1 - height);
    brush::line(&mut sprite.image, base, head, Ink::Leaf2);
    let leaf_y = base.1 - height * 0.45;
    brush::line(
        &mut sprite.image,
        (base.0, leaf_y),
        (base.0 - 3.5, leaf_y - 2.0),
        Ink::Leaf3,
    );
    brush::line(
        &mut sprite.image,
        (base.0, leaf_y + 3.0),
        (base.0 + 3.5, leaf_y + 1.0),
        Ink::Leaf2,
    );
    for y in -5..=5 {
        for x in -5..=5 {
            let reach = ((x * x + y * y) as f32).sqrt();
            if (2.6..4.8).contains(&reach) {
                let ink = if x + y < -1 {
                    Ink::Sun2
                } else if x + y > 3 {
                    Ink::Sun0
                } else {
                    Ink::Sun1
                };
                sprite
                    .image
                    .paint(head.0 as i32 + x, head.1 as i32 + y, ink);
            }
        }
    }
    brush::ball(
        &mut sprite.image,
        (head.0 + 0.5, head.1 + 0.5),
        2.6,
        &[Ink::Bark1, Ink::Bark2, Ink::Bark2],
        Grain::SMOOTH,
    );
    sprite
}

fn cattail(rng: &mut Rng) -> Sprite {
    let size = (16, 24);
    let anchor = foot_of(size, 3);
    let mut sprite = Sprite::blank(size, anchor);
    let base = (anchor.0 as f32, anchor.1 as f32);
    for blade in 0..3 {
        let x = base.0 + rng.between(-5.0, 5.0);
        let tip = (x + rng.between(-4.0, 4.0), base.1 - rng.between(8.0, 13.0));
        brush::line(
            &mut sprite.image,
            (x, base.1),
            tip,
            if blade == 0 { Ink::Leaf3 } else { Ink::Leaf2 },
        );
    }
    for _ in 0..3 {
        let x = base.0 + rng.between(-4.0, 4.0);
        let height = rng.between(12.0, 18.0);
        brush::line(
            &mut sprite.image,
            (x, base.1),
            (x, base.1 - height),
            Ink::Moss3,
        );
        let spike = (x as i32, (base.1 - height) as i32);
        sprite
            .image
            .fill_rect(spike.0, spike.1 + 1, 2, 4, Ink::Bark2);
        sprite.image.paint(spike.0, spike.1 + 1, Ink::Bark3);
        sprite.image.paint(spike.0, spike.1 - 1, Ink::Moss3);
    }
    sprite
}

fn tuft(blade: Ink, tip: Ink, rng: &mut Rng) -> Sprite {
    let size = (16, 12);
    let anchor = (8, 9);
    let mut sprite = Sprite::blank(size, anchor);
    for _ in 0..rng.below(2) + 2 {
        let root = (rng.between(4.0, 12.0), 10.0);
        for blade_index in 0..rng.below(2) + 3 {
            let lean = (blade_index as f32 - 1.5) * rng.between(0.9, 1.4);
            let height = rng.between(3.5, 6.5);
            let top = (root.0 + lean * 1.6, root.1 - height);
            brush::line(&mut sprite.image, root, top, blade);
            sprite
                .image
                .paint(top.0.floor() as i32, top.1.floor() as i32, tip);
        }
    }
    sprite
}

fn stepping_stones(rng: &mut Rng) -> Sprite {
    let size = (18, 16);
    let anchor = (9, 8);
    let mut sprite = Sprite::blank(size, anchor);
    let grain = Grain::new(rng.next_u64(), 0.4);
    for (x, y) in [(5.5, 4.5), (12.5, 11.0)] {
        let center = (x + rng.between(-0.8, 0.8), y + rng.between(-0.8, 0.8));
        let foam = [Ink::Water5, Ink::Foam];
        brush::blob(
            &mut sprite.image,
            (center.0, center.1 + 1.5),
            (6.2, 3.8),
            &foam,
            Grain::SMOOTH,
        );
        brush::blob(&mut sprite.image, center, (5.8, 3.8), &STONE, grain);
    }
    sprite
}

fn termite_mound(rng: &mut Rng) -> Sprite {
    let size = (20, 26);
    let anchor = foot_of(size, 3);
    let mut sprite = Sprite::blank(size, anchor);
    let base = (anchor.0 as f32, anchor.1 as f32);
    brush::shadow(&mut sprite.image, (base.0 + 1.5, base.1 + 0.5), (8.0, 2.4));
    let grain = Grain::new(rng.next_u64(), 0.7);
    brush::blob(
        &mut sprite.image,
        (base.0, base.1 - 4.0),
        (7.5, 4.5),
        &TERMITE_EARTH,
        grain,
    );
    brush::blob(
        &mut sprite.image,
        (base.0 - 0.5, base.1 - 10.0),
        (5.0, 7.0),
        &TERMITE_EARTH,
        grain,
    );
    let peak = (base.0 + rng.between(-1.5, 1.5), base.1 - 17.0);
    brush::blob(&mut sprite.image, peak, (2.6, 3.6), &TERMITE_EARTH, grain);
    for _ in 0..3 {
        let hole = (
            base.0 + rng.between(-4.0, 3.0),
            base.1 - rng.between(3.0, 12.0),
        );
        sprite.image.paint(hole.0 as i32, hole.1 as i32, Ink::Bark0);
    }
    sprite
}

fn blossoms(colors: &[Ink], rng: &mut Rng) -> Sprite {
    let size = (16, 14);
    let anchor = (8, 8);
    let mut sprite = Sprite::blank(size, anchor);
    for _ in 0..rng.below(3) + 4 {
        let (x, y) = (rng.between(2.0, 14.0) as i32, rng.between(2.0, 11.0) as i32);
        let petal = *rng.pick(colors);
        sprite.image.paint(x, y + 2, Ink::Leaf2);
        for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
            sprite.image.paint(x + dx, y + dy, petal);
        }
        let heart = if petal == Ink::Sun1 {
            Ink::Sun0
        } else {
            Ink::Sun1
        };
        sprite.image.paint(x, y, heart);
    }
    sprite
}

fn mushrooms(rng: &mut Rng) -> Sprite {
    let size = (14, 12);
    let anchor = (7, 8);
    let mut sprite = Sprite::blank(size, anchor);
    let red = rng.chance(0.5);
    for _ in 0..rng.below(2) + 2 {
        let x = rng.between(3.0, 11.0) as i32;
        let y = rng.between(6.0, 9.0) as i32;
        sprite.image.fill_rect(x, y - 1, 1, 2, Ink::Cream1);
        let (cap, spot) = if red {
            (Ink::Cherry, Ink::Snow)
        } else {
            (Ink::Bark3, Ink::Bark4)
        };
        sprite.image.fill_rect(x - 2, y - 2, 5, 1, cap);
        sprite.image.fill_rect(x - 1, y - 3, 3, 1, cap);
        sprite.image.paint(x - 1, y - 2, spot);
    }
    sprite
}

fn fern(rng: &mut Rng) -> Sprite {
    let size = (18, 14);
    let anchor = (9, 10);
    let mut sprite = Sprite::blank(size, anchor);
    let root = (9.0, 11.0);
    for frond in 0..5 {
        let angle = PI + (frond as f32 + 0.5) * PI / 5.0 + rng.between(-0.1, 0.1);
        let length = rng.between(6.0, 8.5);
        let tip = (
            root.0 + angle.cos() * length,
            root.1 + angle.sin() * length * 0.7,
        );
        brush::line(&mut sprite.image, root, tip, Ink::Leaf2);
        for step in 1..length as i32 {
            let along = step as f32 / length;
            let x = root.0 + (tip.0 - root.0) * along;
            let y = root.1 + (tip.1 - root.1) * along;
            sprite.image.paint(
                x as i32,
                y as i32 - 1,
                if step % 2 == 0 {
                    Ink::Leaf3
                } else {
                    Ink::Moss3
                },
            );
        }
    }
    sprite
}

fn lily_pad(rng: &mut Rng) -> Sprite {
    let size = (18, 12);
    let anchor = (9, 6);
    let mut sprite = Sprite::blank(size, anchor);
    let center = (9.0, 6.0);
    brush::shadow(
        &mut sprite.image,
        (center.0 + 1.0, center.1 + 1.0),
        (7.0, 4.0),
    );
    brush::blob(
        &mut sprite.image,
        center,
        (7.0, 4.2),
        &[Ink::Leaf2],
        Grain::SMOOTH,
    );
    brush::blob(
        &mut sprite.image,
        (center.0, center.1 + 0.4),
        (6.0, 3.3),
        &[Ink::Leaf3, Ink::Leaf3, Ink::Leaf4],
        Grain::new(rng.next_u64(), 0.6),
    );
    if rng.chance(0.35) {
        let bloom = (center.0 + rng.between(-3.0, 3.0), center.1 - 1.0);
        brush::ball(
            &mut sprite.image,
            bloom,
            1.7,
            &[Ink::Rose1, Ink::Rose2, Ink::Snow],
            Grain::SMOOTH,
        );
    }
    sprite
}

fn fence(links: usize) -> Sprite {
    let size = (16, 24);
    let anchor = (8, 20);
    let mut sprite = Sprite::blank(size, anchor);
    let (up, right, down, left) = (
        links & 1 != 0,
        links & 2 != 0,
        links & 4 != 0,
        links & 8 != 0,
    );
    for (is_linked, from, to) in [(left, 0, 7), (right, 10, 16)] {
        if is_linked {
            for rail in [11, 16] {
                sprite.image.fill_rect(from, rail, to - from, 1, Ink::Bark3);
                sprite
                    .image
                    .fill_rect(from, rail + 1, to - from, 1, Ink::Bark1);
            }
        }
    }
    for (is_linked, top, bottom) in [(up, 4, 8), (down, 21, 24)] {
        if is_linked {
            brush::column(
                &mut sprite.image,
                8,
                (top, bottom),
                &[Ink::Bark3, Ink::Bark1],
            );
        }
    }
    brush::column(
        &mut sprite.image,
        7,
        (8, 21),
        &[Ink::Bark3, Ink::Bark2, Ink::Bark1],
    );
    sprite.image.fill_rect(7, 7, 3, 1, Ink::Bark4);
    brush::outline(&mut sprite.image);
    sprite
}
