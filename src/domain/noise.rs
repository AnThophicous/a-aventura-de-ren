use super::grid::Grid;
use super::random::unit_at;

const OCTAVE_SEED_STEP: u64 = 0x632B_E59B_D9B4_E019;
const COARSE_STEP: i32 = 2;

#[derive(Clone, Copy, Debug)]
pub struct Fractal {
    seed: u64,
    frequency: f32,
    octaves: u32,
}

impl Fractal {
    pub const fn new(seed: u64, wavelength: f32, octaves: u32) -> Self {
        Self {
            seed,
            frequency: 1.0 / wavelength,
            octaves,
        }
    }

    pub fn sample(&self, x: f32, y: f32) -> f32 {
        let mut total = 0.0;
        let mut amplitude = 1.0;
        let mut weight = 0.0;
        let mut frequency = self.frequency;
        let mut seed = self.seed;
        for _ in 0..self.octaves {
            total += value_noise(seed, x * frequency, y * frequency) * amplitude;
            weight += amplitude;
            amplitude *= 0.5;
            frequency *= 2.0;
            seed = seed.wrapping_add(OCTAVE_SEED_STEP);
        }
        total / weight
    }
}

pub struct CoarseField {
    samples: Grid<f32>,
}

impl CoarseField {
    pub fn sample(size: i32, field: impl Fn(f32, f32) -> f32 + Sync) -> CoarseField {
        let coarse_size = size / COARSE_STEP + 2;
        let mut samples = Grid::filled(coarse_size, coarse_size, 0.0);
        samples.fill_parallel(|x, y| field((x * COARSE_STEP) as f32, (y * COARSE_STEP) as f32));
        CoarseField { samples }
    }

    pub fn at(&self, x: i32, y: i32) -> f32 {
        let (left, top) = (x / COARSE_STEP, y / COARSE_STEP);
        let across = (x % COARSE_STEP) as f32 / COARSE_STEP as f32;
        let down = (y % COARSE_STEP) as f32 / COARSE_STEP as f32;
        let upper = lerp(
            self.samples.get(left, top),
            self.samples.get(left + 1, top),
            across,
        );
        let lower = lerp(
            self.samples.get(left, top + 1),
            self.samples.get(left + 1, top + 1),
            across,
        );
        lerp(upper, lower, down)
    }
}

pub fn value_noise(seed: u64, x: f32, y: f32) -> f32 {
    let cell_x = x.floor();
    let cell_y = y.floor();
    let blend_x = quintic(x - cell_x);
    let blend_y = quintic(y - cell_y);
    let (ix, iy) = (cell_x as i32, cell_y as i32);
    let top = lerp(unit_at(seed, ix, iy), unit_at(seed, ix + 1, iy), blend_x);
    let bottom = lerp(
        unit_at(seed, ix, iy + 1),
        unit_at(seed, ix + 1, iy + 1),
        blend_x,
    );
    lerp(top, bottom, blend_y)
}

pub fn lerp(from: f32, to: f32, amount: f32) -> f32 {
    from + (to - from) * amount
}

pub fn smoothstep(edge_low: f32, edge_high: f32, value: f32) -> f32 {
    let t = ((value - edge_low) / (edge_high - edge_low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn quintic(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractal_is_deterministic_and_normalized() {
        let field = Fractal::new(99, 64.0, 5);
        for step in 0..500 {
            let (x, y) = (step as f32 * 3.7, step as f32 * 1.3);
            let value = field.sample(x, y);
            assert_eq!(value, field.sample(x, y));
            assert!((0.0..=1.0).contains(&value));
        }
    }

    #[test]
    fn value_noise_is_continuous_across_cells() {
        let left = value_noise(5, 0.9999, 0.5);
        let right = value_noise(5, 1.0001, 0.5);
        assert!((left - right).abs() < 1e-3);
    }
}
