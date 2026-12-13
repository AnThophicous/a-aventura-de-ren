use crate::domain::random::Rng;

use super::filter::{HighPass, LowPass};

const HIGH_PASS_CUTOFF: f32 = 3_800.0;
const LOW_PASS_CUTOFF: f32 = 9_500.0;
const ATTACK_SECONDS: f32 = 0.008;
const DECAY_SECONDS: f32 = 0.075;
const SETTLE_TIME_CONSTANTS: f32 = 3.0;
const GONE: f32 = 1.0e-4;

pub struct Shaker {
    noise: Rng,
    high_pass: HighPass,
    low_pass: LowPass,
    energy: f32,
    swell: f32,
    swell_rate: f32,
    decay: f32,
}

impl Shaker {
    pub fn new(sample_rate: f32, seed: u64) -> Shaker {
        Shaker {
            noise: Rng::new(seed),
            high_pass: HighPass::at_cutoff(HIGH_PASS_CUTOFF, sample_rate),
            low_pass: LowPass::at_cutoff(LOW_PASS_CUTOFF, sample_rate),
            energy: 0.0,
            swell: 0.0,
            swell_rate: 1.0 - (-SETTLE_TIME_CONSTANTS / (ATTACK_SECONDS * sample_rate)).exp(),
            decay: 10f32.powf(-SETTLE_TIME_CONSTANTS / (DECAY_SECONDS * sample_rate)),
        }
    }

    pub fn shake(&mut self, velocity: f32) {
        self.energy = velocity;
    }

    pub fn next(&mut self) -> f32 {
        if self.energy == 0.0 && self.swell == 0.0 {
            return 0.0;
        }
        self.swell += (self.energy - self.swell) * self.swell_rate;
        self.energy *= self.decay;
        if self.energy < GONE {
            self.energy = 0.0;
        }
        if self.energy == 0.0 && self.swell < GONE {
            self.swell = 0.0;
        }
        let grain = self.noise.unit() * 2.0 - 1.0;
        self.low_pass.process(self.high_pass.process(grain)) * self.swell
    }

    pub fn silence(&mut self) {
        self.energy = 0.0;
        self.swell = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn render(shaker: &mut Shaker, samples: usize) -> Vec<f32> {
        (0..samples).map(|_| shaker.next()).collect()
    }

    fn energy(block: &[f32]) -> f32 {
        block.iter().map(|sample| sample * sample).sum::<f32>() / block.len() as f32
    }

    #[test]
    fn an_unshaken_shaker_is_perfectly_silent() {
        let mut shaker = Shaker::new(RATE, 1);
        assert!(
            render(&mut shaker, 1_000)
                .iter()
                .all(|sample| *sample == 0.0)
        );
    }

    #[test]
    fn a_shake_swells_for_a_few_milliseconds_then_dies_out() {
        let mut shaker = Shaker::new(RATE, 1);
        shaker.shake(0.8);
        let heard = render(&mut shaker, 24_000);
        let first_millisecond = energy(&heard[..48]);
        let around_the_peak = energy(&heard[240..720]);
        let tail = energy(&heard[heard.len() - 2_400..]);
        assert!(first_millisecond < around_the_peak);
        assert!(tail < around_the_peak * 0.001, "tail {tail}");
        assert!(
            heard
                .iter()
                .all(|sample| sample.is_finite() && sample.abs() < 1.0)
        );
    }

    #[test]
    fn a_harder_shake_is_louder() {
        let loudness_of = |velocity: f32| {
            let mut shaker = Shaker::new(RATE, 1);
            shaker.shake(velocity);
            energy(&render(&mut shaker, 4_800))
        };
        assert!(loudness_of(1.0) > loudness_of(0.4) * 4.0);
    }

    #[test]
    fn silence_stops_a_shake_immediately() {
        let mut shaker = Shaker::new(RATE, 1);
        shaker.shake(1.0);
        render(&mut shaker, 100);
        shaker.silence();
        assert!(render(&mut shaker, 100).iter().all(|sample| *sample == 0.0));
    }
}
