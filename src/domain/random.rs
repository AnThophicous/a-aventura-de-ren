use super::geometry::length;

const GOLDEN_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;
const UNIT_SCALE: f32 = 1.0 / (1u32 << 24) as f32;

pub fn mix(mut value: u64) -> u64 {
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}

pub fn hash_point(seed: u64, x: i32, y: i32) -> u64 {
    let packed = (u64::from(x as u32) << 32) | u64::from(y as u32);
    mix(seed ^ mix(packed.wrapping_add(GOLDEN_GAMMA)))
}

pub fn unit_at(seed: u64, x: i32, y: i32) -> f32 {
    to_unit(hash_point(seed, x, y))
}

fn to_unit(bits: u64) -> f32 {
    (bits >> 40) as f32 * UNIT_SCALE
}

#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(GOLDEN_GAMMA);
        mix(self.state)
    }

    pub fn unit(&mut self) -> f32 {
        to_unit(self.next_u64())
    }

    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }

    pub fn below(&mut self, bound: usize) -> usize {
        (((self.next_u64() >> 32) * bound as u64) >> 32) as usize
    }

    pub fn chance(&mut self, probability: f32) -> bool {
        self.unit() < probability
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }

    pub fn point_in_ring(&mut self, nearest: f32, farthest: f32) -> (f32, f32) {
        loop {
            let (dx, dy) = (
                self.between(-farthest, farthest),
                self.between(-farthest, farthest),
            );
            if (nearest..=farthest).contains(&length(dx, dy)) {
                return (dx, dy);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_draws_the_same_sequence() {
        let mut first = Rng::new(42);
        let mut second = Rng::new(42);
        let first_draws: Vec<u64> = (0..8).map(|_| first.next_u64()).collect();
        let second_draws: Vec<u64> = (0..8).map(|_| second.next_u64()).collect();
        assert_eq!(first_draws, second_draws);
    }

    #[test]
    fn unit_draws_stay_inside_zero_and_one() {
        let mut rng = Rng::new(7);
        assert!(
            (0..10_000)
                .map(|_| rng.unit())
                .all(|value| (0.0..1.0).contains(&value))
        );
    }

    #[test]
    fn bounded_draws_reach_every_value_below_the_bound() {
        let mut rng = Rng::new(3);
        let draws: Vec<usize> = (0..2_000).map(|_| rng.below(5)).collect();
        assert!((0..5).all(|value| draws.contains(&value)));
        assert!(draws.iter().all(|value| *value < 5));
    }

    #[test]
    fn ring_points_stay_between_both_radii() {
        let mut rng = Rng::new(11);
        for _ in 0..2_000 {
            let (dx, dy) = rng.point_in_ring(3.0, 9.0);
            assert!((3.0..=9.0).contains(&length(dx, dy)));
        }
    }

    #[test]
    fn point_hash_depends_on_every_coordinate() {
        assert_ne!(hash_point(1, 10, 20), hash_point(1, 20, 10));
        assert_ne!(hash_point(1, 10, 20), hash_point(2, 10, 20));
    }
}
