use crate::domain::random::unit_at;
use crate::presentation::image::Image;
use crate::presentation::palette::{CLEAR, Ink, SHADE, shadow_of};

const BAYER: [[f32; 4]; 4] = [
    [0.0, 0.5, 0.125, 0.625],
    [0.75, 0.25, 0.875, 0.375],
    [0.1875, 0.6875, 0.0625, 0.5625],
    [0.9375, 0.4375, 0.8125, 0.3125],
];
const LIGHT: (f32, f32, f32) = (-0.55, -0.66, 0.51);
const DARKEST_LIGHT: f32 = -0.45;
const LIGHT_SPAN: f32 = 1.45;

pub fn drawing(rows: &[&str], legend: &[(char, Ink)]) -> Image {
    let width = rows
        .iter()
        .map(|row| row.chars().count())
        .max()
        .unwrap_or(0) as i32;
    let mut image = Image::blank(width, rows.len() as i32);
    for (y, row) in rows.iter().enumerate() {
        for (x, mark) in row.chars().enumerate() {
            if let Some((_, ink)) = legend.iter().find(|(symbol, _)| *symbol == mark) {
                image.paint(x as i32, y as i32, *ink);
            }
        }
    }
    image
}

pub fn bayer(x: i32, y: i32) -> f32 {
    BAYER[(y & 3) as usize][(x & 3) as usize]
}

pub fn ball(image: &mut Image, center: (f32, f32), radius: f32, ramp: &[Ink], grain: Grain) {
    blob(image, center, (radius, radius), ramp, grain);
}

pub fn blob(image: &mut Image, center: (f32, f32), radii: (f32, f32), ramp: &[Ink], grain: Grain) {
    let (center_x, center_y) = center;
    let (radius_x, radius_y) = radii;
    for y in (center_y - radius_y).floor() as i32..=(center_y + radius_y).ceil() as i32 {
        for x in (center_x - radius_x).floor() as i32..=(center_x + radius_x).ceil() as i32 {
            let across = (x as f32 + 0.5 - center_x) / radius_x;
            let down = (y as f32 + 0.5 - center_y) / radius_y;
            let reach = across * across + down * down;
            if reach > 1.0 {
                continue;
            }
            let depth = (1.0 - reach).sqrt();
            let light = LIGHT.0 * across + LIGHT.1 * down + LIGHT.2 * depth;
            let lit = (light - DARKEST_LIGHT) / LIGHT_SPAN;
            let level = lit * ramp.len() as f32 + (bayer(x, y) - 0.5) * 0.7 + grain.at(x, y);
            image.paint(
                x,
                y,
                ramp[(level.floor().max(0.0) as usize).min(ramp.len() - 1)],
            );
        }
    }
}

pub fn shadow(image: &mut Image, center: (f32, f32), radii: (f32, f32)) {
    let (center_x, center_y) = center;
    let (radius_x, radius_y) = radii;
    for y in (center_y - radius_y).floor() as i32..=(center_y + radius_y).ceil() as i32 {
        for x in (center_x - radius_x).floor() as i32..=(center_x + radius_x).ceil() as i32 {
            let across = (x as f32 + 0.5 - center_x) / radius_x;
            let down = (y as f32 + 0.5 - center_y) / radius_y;
            if across * across + down * down <= 1.0 && image.get(x, y) == CLEAR {
                image.put(x, y, SHADE);
            }
        }
    }
}

pub fn column(image: &mut Image, left: i32, span: (i32, i32), shades: &[Ink]) {
    let (top, bottom) = span;
    for (offset, ink) in shades.iter().enumerate() {
        image.fill_rect(left + offset as i32, top, 1, bottom - top, *ink);
    }
}

pub fn line(image: &mut Image, from: (f32, f32), to: (f32, f32), ink: Ink) {
    let steps = (to.0 - from.0)
        .abs()
        .max((to.1 - from.1).abs())
        .ceil()
        .max(1.0) as i32;
    for step in 0..=steps {
        let progress = step as f32 / steps as f32;
        let x = from.0 + (to.0 - from.0) * progress;
        let y = from.1 + (to.1 - from.1) * progress;
        image.paint(x.floor() as i32, y.floor() as i32, ink);
    }
}

pub fn sprinkle(image: &mut Image, over: &[Ink], ink: Ink, density: f32, salt: u64) {
    for y in 0..image.height() {
        for x in 0..image.width() {
            let value = image.get(x, y);
            let is_target = over.iter().any(|target| *target as u8 == value);
            if is_target && unit_at(salt, x, y) < density {
                image.paint(x, y, ink);
            }
        }
    }
}

pub fn outline(image: &mut Image) {
    let solid = |value: u8| value != CLEAR && value != SHADE;
    let mut edges = Vec::new();
    for y in 0..image.height() {
        for x in 0..image.width() {
            if solid(image.get(x, y)) {
                continue;
            }
            let neighbor = [(0, -1), (-1, 0), (1, 0), (0, 1)]
                .into_iter()
                .map(|(dx, dy)| image.get(x + dx, y + dy))
                .find(|value| solid(*value));
            if let Some(value) = neighbor {
                edges.push((x, y, shadow_of(shadow_of(value))));
            }
        }
    }
    for (x, y, value) in edges {
        image.put(x, y, value);
    }
}

#[derive(Clone, Copy)]
pub struct Grain {
    salt: u64,
    strength: f32,
}

impl Grain {
    pub const SMOOTH: Grain = Grain {
        salt: 0,
        strength: 0.0,
    };

    pub fn new(salt: u64, strength: f32) -> Grain {
        Grain { salt, strength }
    }

    fn at(self, x: i32, y: i32) -> f32 {
        if self.strength == 0.0 {
            return 0.0;
        }
        (unit_at(self.salt, x, y) - 0.5) * self.strength
    }
}
