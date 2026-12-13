use crate::domain::ren::{Facing, Gait};
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

use super::brush;
use super::scenery::Sprite;

const SIZE: (i32, i32) = (18, 28);
const FEET: (i32, i32) = (9, 25);
const STRIDE_CYCLE: [usize; 4] = [0, 1, 0, 2];
const STEPS_PER_SECOND_WALKING: f32 = 7.0;
const STEPS_PER_SECOND_TROTTING: f32 = 10.5;

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Front,
    Back,
    Side,
}

pub struct RenSprites {
    poses: Vec<[Sprite; 3]>,
}

impl RenSprites {
    pub fn paint() -> RenSprites {
        RenSprites {
            poses: [View::Front, View::Back, View::Side]
                .into_iter()
                .map(|view| [0, 1, 2].map(|stride| pose(view, stride)))
                .collect(),
        }
    }

    pub fn frame(&self, facing: Facing, gait: Gait, seconds_walking: f32) -> (&Sprite, bool) {
        let view = match facing {
            Facing::Down => View::Front,
            Facing::Up => View::Back,
            Facing::Left | Facing::Right => View::Side,
        };
        let pace = match gait {
            Gait::Standing => 0.0,
            Gait::Walking => STEPS_PER_SECOND_WALKING,
            Gait::Trotting => STEPS_PER_SECOND_TROTTING,
        };
        let stride = STRIDE_CYCLE[(seconds_walking * pace) as usize % STRIDE_CYCLE.len()];
        (&self.poses[view as usize][stride], facing == Facing::Left)
    }
}

fn pose(view: View, stride: usize) -> Sprite {
    let mut sprite = Sprite {
        image: Image::blank(SIZE.0, SIZE.1),
        anchor: FEET,
    };
    let image = &mut sprite.image;
    let bob = if stride == 0 { 0 } else { -1 };
    brush::shadow(image, (9.5, 25.5), (5.5, 1.8));
    legs(image, view, stride);
    torso(image, view, bob);
    head(image, view, bob);
    brush::outline(image);
    sprite
}

fn legs(image: &mut Image, view: View, stride: usize) {
    let lift = |leg: usize| if stride == leg + 1 { 1 } else { 0 };
    let columns = if view == View::Side { [7, 9] } else { [6, 10] };
    for (leg, x) in columns.into_iter().enumerate() {
        let reach = if view == View::Side && stride != 0 {
            if leg + 1 == stride { 2 } else { -2 }
        } else {
            0
        };
        let bottom = 25 - lift(leg);
        image.fill_rect(x + reach, 20, 2, bottom - 21, Ink::Denim1);
        image.fill_rect(x + reach, bottom - 2, 2, 2, Ink::Bark1);
        image.paint(x + reach, bottom - 2, Ink::Bark2);
    }
}

fn torso(image: &mut Image, view: View, bob: i32) {
    let top = 13 + bob;
    image.fill_rect(5, top, 8, 8, Ink::Coral1);
    image.fill_rect(5, top, 2, 6, Ink::Coral2);
    image.fill_rect(5, top + 3, 8, 5, Ink::Denim2);
    image.fill_rect(10, top + 3, 3, 5, Ink::Denim1);
    match view {
        View::Front => {
            image.fill_rect(6, top, 1, 3, Ink::Denim2);
            image.fill_rect(11, top, 1, 3, Ink::Denim2);
            image.paint(6, top + 3, Ink::Sun1);
            image.paint(11, top + 3, Ink::Sun1);
            image.fill_rect(3, top + 1, 2, 5, Ink::Coral1);
            image.fill_rect(13, top + 1, 2, 5, Ink::Coral0);
            image.fill_rect(3, top + 6, 2, 2, Ink::Skin2);
            image.fill_rect(13, top + 6, 2, 2, Ink::Skin1);
            image.paint(8, top + 1, Ink::Cream1);
            image.paint(9, top + 2, Ink::Cream1);
        }
        View::Back => {
            image.fill_rect(6, top, 2, 3, Ink::Denim2);
            image.fill_rect(10, top, 2, 3, Ink::Denim2);
            image.fill_rect(3, top + 1, 2, 5, Ink::Coral1);
            image.fill_rect(13, top + 1, 2, 5, Ink::Coral0);
            image.fill_rect(3, top + 6, 2, 2, Ink::Skin2);
            image.fill_rect(13, top + 6, 2, 2, Ink::Skin1);
        }
        View::Side => {
            image.fill_rect(8, top + 1, 3, 5, Ink::Coral0);
            image.fill_rect(8, top + 6, 3, 2, Ink::Skin2);
            image.fill_rect(4, top + 4, 2, 3, Ink::Cream1);
            image.paint(4, top + 6, Ink::Cream0);
            image.paint(7, top, Ink::Cream1);
            image.paint(6, top + 1, Ink::Cream1);
        }
    }
}

fn head(image: &mut Image, view: View, bob: i32) {
    let rows = match view {
        View::Front => &FRONT_HEAD,
        View::Back => &BACK_HEAD,
        View::Side => &SIDE_HEAD,
    };
    let drawing = brush::drawing(rows, &HEAD_LEGEND);
    image.stamp(&drawing, HEAD_CORNER.0, HEAD_CORNER.1 + bob, false);
}

const HEAD_CORNER: (i32, i32) = (3, 2);
const HEAD_LEGEND: [(char, Ink); 9] = [
    ('H', Ink::Hair1),
    ('h', Ink::Hair2),
    ('D', Ink::Hair0),
    ('S', Ink::Skin2),
    ('s', Ink::Skin3),
    ('k', Ink::Skin1),
    ('e', Ink::Outline),
    ('c', Ink::Coral2),
    ('w', Ink::Snow),
];

const FRONT_HEAD: [&str; 11] = [
    "....hHH.....",
    "..HHhhHHH...",
    ".HhhhhHHHHH.",
    "HhhhHHHHHHHD",
    "HhHHHHHHHHHD",
    "HHsHHssHHsHD",
    "kSsssssssSSk",
    "kSsesssseSSk",
    "kScsssssscSk",
    ".SSsskksSSS.",
    "..kSSSSSSk..",
];

const SIDE_HEAD: [&str; 11] = [
    "......hH....",
    "...HHhhHH...",
    "..HhhhhHHH..",
    ".HhhHHHHHHH.",
    ".HHHHHHHHHHH",
    "DHHHHHHsHHs.",
    "DHHHkSssssS.",
    "DHHkSSsseSs.",
    ".DHHSSsssss.",
    "..DHSSsscSS.",
    "...kSSSSS...",
];

const BACK_HEAD: [&str; 11] = [
    "....HhH.....",
    "..HHhhHHH...",
    ".HhhhHHHHHH.",
    "HhhhhHHHHHHD",
    "HhhHHHhHHHHD",
    "HHHHHHHHHHHD",
    "kHHHHHHHHHDk",
    "kHHHHHHHHHDk",
    ".HHHDHHDHHD.",
    "..DHSSSSHD..",
    "...kSSSSk...",
];
