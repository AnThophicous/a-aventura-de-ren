use crate::domain::geometry::length;
use crate::domain::grid::Grid;
use crate::domain::noise::{CoarseField, Fractal, lerp, smoothstep};
use crate::domain::seed::Seed;

use super::farm::HOMESTEAD_CENTER;

pub const SEA_LEVEL: f32 = 0.38;

const WARP_DISTANCE: f32 = 150.0;
const RIDGE_STRENGTH: f32 = 0.5;
const OCEAN_FLOOR: f32 = -0.6;
const COAST_RAGGEDNESS: f32 = 0.34;
const COAST_START: f32 = 0.64;
const COAST_END: f32 = 0.9;
const QUANTILES: usize = 512;
const QUANTILE_STRIDE: usize = 23;
const MOISTURE_WAVELENGTH: f32 = 300.0;
const HOMESTEAD_HEIGHT: Settling = Settling {
    value: 0.6,
    flat_radius: 64.0,
    blend_radius: 130.0,
};
const HOMESTEAD_MOISTURE: Settling = Settling {
    value: 0.45,
    flat_radius: 90.0,
    blend_radius: 220.0,
};

struct Settling {
    value: f32,
    flat_radius: f32,
    blend_radius: f32,
}

pub struct Relief {
    pub elevation: Grid<f32>,
    pub moisture: Grid<f32>,
}

impl Relief {
    pub fn sculpt(seed: Seed, size: i32) -> Relief {
        let shape = Shape::new(seed, size);
        let mut elevation = sample_smoothly(size, |x, y| shape.height(x, y));
        equalize(&mut elevation);
        settle_homestead(&mut elevation, &HOMESTEAD_HEIGHT);
        let wetness = Fractal::new(seed.stream("umidade"), MOISTURE_WAVELENGTH, 5);
        let mut moisture = sample_smoothly(size, |x, y| wetness.sample(x, y));
        equalize(&mut moisture);
        settle_homestead(&mut moisture, &HOMESTEAD_MOISTURE);
        Relief {
            elevation,
            moisture,
        }
    }
}

struct Shape {
    continent: Fractal,
    warp_x: Fractal,
    warp_y: Fractal,
    ridges: Fractal,
    highlands: Fractal,
    coast: Fractal,
    half_size: f32,
}

impl Shape {
    fn new(seed: Seed, size: i32) -> Shape {
        Shape {
            continent: Fractal::new(seed.stream("continente"), 560.0, 6),
            warp_x: Fractal::new(seed.stream("deriva-leste"), 300.0, 3),
            warp_y: Fractal::new(seed.stream("deriva-sul"), 300.0, 3),
            ridges: Fractal::new(seed.stream("serras"), 210.0, 4),
            highlands: Fractal::new(seed.stream("planaltos"), 700.0, 3),
            coast: Fractal::new(seed.stream("litoral"), 260.0, 4),
            half_size: size as f32 / 2.0,
        }
    }

    fn height(&self, x: f32, y: f32) -> f32 {
        let warped_x = x + (self.warp_x.sample(x, y) - 0.5) * WARP_DISTANCE;
        let warped_y = y + (self.warp_y.sample(x, y) - 0.5) * WARP_DISTANCE;
        let ridge = 1.0 - (self.ridges.sample(warped_x, warped_y) * 2.0 - 1.0).abs();
        let highland = smoothstep(0.45, 0.7, self.highlands.sample(x, y));
        let land =
            self.continent.sample(warped_x, warped_y) + ridge * ridge * highland * RIDGE_STRENGTH;
        lerp(land, OCEAN_FLOOR, self.shore_weight(x, y))
    }

    fn shore_weight(&self, x: f32, y: f32) -> f32 {
        let from_center_x = (x - self.half_size).abs() / self.half_size;
        let from_center_y = (y - self.half_size).abs() / self.half_size;
        let (across_squared, down_squared) =
            (from_center_x * from_center_x, from_center_y * from_center_y);
        let squarish = (across_squared * across_squared + down_squared * down_squared)
            .sqrt()
            .sqrt();
        let ragged = squarish + (self.coast.sample(x, y) - 0.5) * COAST_RAGGEDNESS;
        smoothstep(COAST_START, COAST_END, ragged)
    }
}

fn sample_smoothly(size: i32, field: impl Fn(f32, f32) -> f32 + Sync) -> Grid<f32> {
    let coarse = CoarseField::sample(size, field);
    let mut fine = Grid::filled(size, size, 0.0);
    fine.fill_parallel(|x, y| coarse.at(x, y));
    fine
}

fn equalize(grid: &mut Grid<f32>) {
    let quantiles = quantiles(grid.cells());
    grid.transform_parallel(|value| rank(&quantiles, value));
}

fn quantiles(cells: &[f32]) -> Vec<f32> {
    let mut sample: Vec<f32> = cells.iter().step_by(QUANTILE_STRIDE).copied().collect();
    sample.sort_by(f32::total_cmp);
    let last = sample.len() - 1;
    (0..=QUANTILES)
        .map(|step| sample[step * last / QUANTILES])
        .collect()
}

fn rank(quantiles: &[f32], value: f32) -> f32 {
    let upper = quantiles.partition_point(|&quantile| quantile <= value);
    if upper == 0 {
        return 0.0;
    }
    if upper >= quantiles.len() {
        return 1.0;
    }
    let (low, high) = (quantiles[upper - 1], quantiles[upper]);
    let within = if high > low {
        (value - low) / (high - low)
    } else {
        0.0
    };
    ((upper - 1) as f32 + within) / (quantiles.len() - 1) as f32
}

fn settle_homestead(field: &mut Grid<f32>, settling: &Settling) {
    let reach = settling.blend_radius as i32;
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let distance = length(dx as f32, dy as f32);
            let weight = 1.0 - smoothstep(settling.flat_radius, settling.blend_radius, distance);
            if weight <= 0.0 {
                continue;
            }
            let (x, y) = (HOMESTEAD_CENTER.x + dx, HOMESTEAD_CENTER.y + dy);
            let current = field.get(x, y);
            field.set(x, y, lerp(current, settling.value, weight));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equalized_values_spread_evenly() {
        let mut grid = Grid::filled(64, 64, 0.0);
        grid.fill_parallel(|x, y| ((x * 7 + y * 13) % 97) as f32 * 0.01);
        equalize(&mut grid);
        let below_half = grid.cells().iter().filter(|value| **value < 0.5).count();
        let ratio = below_half as f32 / grid.cells().len() as f32;
        assert!((0.4..0.6).contains(&ratio));
    }
}
