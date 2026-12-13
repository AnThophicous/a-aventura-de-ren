use crate::domain::animals::Species;
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

use super::brush::{self, Grain};
use super::scenery::Sprite;

const STEPS_PER_SECOND: f32 = 5.0;
const CARAMEL: [Ink; 3] = [Ink::Bark3, Ink::Bark4, Ink::Soil4];
const TABBY: [Ink; 3] = [Ink::Sun0, Ink::Orange, Ink::Sun1];
const HEN: [Ink; 3] = [Ink::Mist, Ink::Snow, Ink::Snow];
const HIDE: [Ink; 3] = [Ink::Mist, Ink::Snow, Ink::Snow];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pose {
    Standing,
    Stepping,
    Resting,
}

pub struct AnimalSprites {
    poses: Vec<[Sprite; 3]>,
}

impl AnimalSprites {
    pub fn paint() -> AnimalSprites {
        AnimalSprites {
            poses: [Species::Cat, Species::Dog, Species::Chicken, Species::Cow]
                .into_iter()
                .map(|species| {
                    [Pose::Standing, Pose::Stepping, Pose::Resting].map(|pose| paint(species, pose))
                })
                .collect(),
        }
    }

    pub fn frame(&self, species: Species, moving: bool, seconds: f32) -> &Sprite {
        let pose = if moving {
            if (seconds * STEPS_PER_SECOND) as i32 % 2 == 0 {
                0
            } else {
                1
            }
        } else if (seconds * 0.4).sin() > 0.6 {
            2
        } else {
            0
        };
        &self.poses[species as usize][pose]
    }
}

fn paint(species: Species, pose: Pose) -> Sprite {
    let mut sprite = match species {
        Species::Cat => cat(pose),
        Species::Dog => dog(pose),
        Species::Chicken => chicken(pose),
        Species::Cow => cow(pose),
    };
    brush::outline(&mut sprite.image);
    sprite
}

fn canvas(size: (i32, i32)) -> Sprite {
    Sprite {
        image: Image::blank(size.0, size.1),
        anchor: (size.0 / 2, size.1 - 3),
    }
}

fn legs(image: &mut Image, xs: &[i32], top: i32, length: i32, step: bool, ink: Ink) {
    for (index, x) in xs.iter().enumerate() {
        let lift = i32::from(step && index % 2 == 0);
        image.fill_rect(*x, top, 1, length - lift, ink);
    }
}

fn cat(pose: Pose) -> Sprite {
    let mut sprite = canvas((18, 15));
    let image = &mut sprite.image;
    brush::shadow(image, (9.0, 12.0), (5.0, 1.4));
    if pose == Pose::Resting {
        brush::blob(image, (8.5, 9.0), (5.0, 3.0), &TABBY, Grain::SMOOTH);
        brush::ball(image, (13.0, 6.5), 2.8, &TABBY, Grain::SMOOTH);
        brush::line(image, (3.0, 10.0), (1.0, 7.0), Ink::Orange);
    } else {
        legs(
            image,
            &[5, 7, 10, 12],
            9,
            3,
            pose == Pose::Stepping,
            Ink::Sun0,
        );
        brush::blob(image, (8.5, 7.5), (4.8, 2.6), &TABBY, Grain::SMOOTH);
        brush::ball(image, (13.5, 5.0), 2.8, &TABBY, Grain::SMOOTH);
        brush::line(image, (4.0, 7.0), (2.0, 2.0), Ink::Orange);
    }
    let head_top = if pose == Pose::Resting { 4 } else { 2 };
    image.paint(12, head_top, Ink::Orange);
    image.paint(15, head_top, Ink::Orange);
    image.paint(14, head_top + 3, Ink::Outline);
    for x in [7, 9] {
        image.fill_rect(
            x,
            if pose == Pose::Resting { 8 } else { 6 },
            1,
            2,
            Ink::Roof2,
        );
    }
    sprite
}

fn dog(pose: Pose) -> Sprite {
    let mut sprite = canvas((22, 17));
    let image = &mut sprite.image;
    brush::shadow(image, (11.0, 14.0), (7.0, 1.6));
    if pose == Pose::Resting {
        brush::blob(image, (10.0, 10.5), (6.5, 3.2), &CARAMEL, Grain::SMOOTH);
        brush::ball(image, (16.0, 8.0), 3.3, &CARAMEL, Grain::SMOOTH);
    } else {
        legs(
            image,
            &[6, 8, 13, 15],
            10,
            4,
            pose == Pose::Stepping,
            Ink::Bark2,
        );
        brush::blob(image, (10.5, 8.5), (6.0, 3.0), &CARAMEL, Grain::SMOOTH);
        brush::ball(image, (17.0, 5.5), 3.3, &CARAMEL, Grain::SMOOTH);
        let wag = if pose == Pose::Stepping { -1.0 } else { 1.0 };
        brush::line(image, (4.0, 7.0), (2.0 + wag, 3.0), Ink::Bark3);
    }
    let head = if pose == Pose::Resting {
        (16, 8)
    } else {
        (17, 5)
    };
    image.fill_rect(head.0 - 2, head.1 - 3, 2, 3, Ink::Bark2);
    image.paint(head.0 + 2, head.1, Ink::Outline);
    image.paint(head.0 + 3, head.1 + 2, Ink::Outline);
    image.fill_rect(head.0 - 1, head.1 + 3, 2, 1, Ink::Cherry);
    sprite
}

fn chicken(pose: Pose) -> Sprite {
    let mut sprite = canvas((14, 14));
    let image = &mut sprite.image;
    brush::shadow(image, (7.0, 11.0), (4.0, 1.2));
    legs(image, &[6, 8], 9, 2, pose == Pose::Stepping, Ink::Sun0);
    brush::blob(image, (6.5, 7.0), (3.8, 2.8), &HEN, Grain::SMOOTH);
    brush::line(image, (3.0, 6.0), (2.0, 4.0), Ink::Mist);
    let head = if pose == Pose::Resting {
        (10, 8)
    } else {
        (10, 4)
    };
    brush::ball(
        image,
        (head.0 as f32, head.1 as f32),
        1.8,
        &HEN,
        Grain::SMOOTH,
    );
    image.fill_rect(head.0 - 1, head.1 - 2, 2, 1, Ink::Cherry);
    image.paint(head.0 + 2, head.1, Ink::Sun1);
    image.paint(head.0, head.1, Ink::Outline);
    sprite
}

fn cow(pose: Pose) -> Sprite {
    let mut sprite = canvas((32, 24));
    let image = &mut sprite.image;
    brush::shadow(image, (15.0, 21.0), (11.0, 2.0));
    legs(
        image,
        &[7, 9, 20, 22],
        14,
        6,
        pose == Pose::Stepping,
        Ink::Mist,
    );
    brush::blob(image, (15.0, 11.0), (10.0, 5.0), &HIDE, Grain::SMOOTH);
    for (x, y, radius) in [(10.0, 9.0, 2.4), (18.0, 12.0, 2.8), (14.0, 8.0, 1.6)] {
        brush::ball(image, (x, y), radius, &[Ink::Outline], Grain::SMOOTH);
    }
    let head = if pose == Pose::Resting {
        (26.0, 15.0)
    } else {
        (26.0, 8.0)
    };
    brush::blob(image, head, (3.4, 3.0), &HIDE, Grain::SMOOTH);
    brush::blob(
        image,
        (head.0 + 2.0, head.1 + 1.5),
        (2.0, 1.4),
        &[Ink::Rose1],
        Grain::SMOOTH,
    );
    image.paint(head.0 as i32, head.1 as i32 - 1, Ink::Outline);
    image.fill_rect(head.0 as i32 - 3, head.1 as i32 - 4, 1, 2, Ink::Cream1);
    image.fill_rect(head.0 as i32 + 1, head.1 as i32 - 4, 1, 2, Ink::Cream1);
    image.fill_rect(8, 15, 3, 2, Ink::Rose1);
    brush::line(image, (5.0, 9.0), (3.0, 14.0), Ink::Mist);
    sprite
}
