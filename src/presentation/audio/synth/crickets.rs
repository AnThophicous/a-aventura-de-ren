use std::f32::consts::FRAC_PI_4;

use super::wave::{Phase, sine};

const CARRIERS: [f32; 3] = [4_350.0, 4_700.0, 5_050.0];
const PULSES: [usize; 3] = [3, 4, 3];
const CYCLE_SECONDS: [f32; 3] = [0.62, 0.77, 0.91];
const PANS: [f32; 3] = [-0.6, 0.1, 0.65];
const PULSE_SECONDS: f32 = 0.02;
const GAP_SECONDS: f32 = 0.014;

struct Cricket {
    carrier: Phase,
    pulses: usize,
    pulse_samples: usize,
    slot_samples: usize,
    slots_per_cycle: usize,
    within: usize,
    slot: usize,
    gains: [f32; 2],
}

impl Cricket {
    fn new(index: usize, sample_rate: f32) -> Cricket {
        let slot_samples = ((PULSE_SECONDS + GAP_SECONDS) * sample_rate) as usize;
        let mut carrier = Phase::default();
        carrier.set_step(CARRIERS[index] / sample_rate);
        let angle = (PANS[index] + 1.0) * FRAC_PI_4;
        Cricket {
            carrier,
            pulses: PULSES[index],
            pulse_samples: (PULSE_SECONDS * sample_rate) as usize,
            slot_samples,
            slots_per_cycle: (CYCLE_SECONDS[index] * sample_rate) as usize / slot_samples,
            within: index * slot_samples / 2,
            slot: 0,
            gains: [angle.cos(), angle.sin()],
        }
    }

    fn next(&mut self) -> (f32, f32) {
        let is_pulsing = self.slot < self.pulses && self.within < self.pulse_samples;
        let sample = if is_pulsing {
            let hump = sine(0.5 * self.within as f32 / self.pulse_samples as f32);
            sine(self.carrier.advance()) * hump
        } else {
            0.0
        };
        self.within += 1;
        if self.within == self.slot_samples {
            self.within = 0;
            self.slot = (self.slot + 1) % self.slots_per_cycle;
        }
        (sample * self.gains[0], sample * self.gains[1])
    }
}

pub struct Crickets {
    crickets: [Cricket; 3],
}

impl Crickets {
    pub fn new(sample_rate: f32) -> Crickets {
        Crickets {
            crickets: std::array::from_fn(|index| Cricket::new(index, sample_rate)),
        }
    }

    pub fn next(&mut self) -> (f32, f32) {
        self.crickets
            .iter_mut()
            .fold((0.0, 0.0), |(left, right), cricket| {
                let (cricket_left, cricket_right) = cricket.next();
                (left + cricket_left, right + cricket_right)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn render(crickets: &mut Crickets, seconds: f32) -> Vec<(f32, f32)> {
        (0..(RATE * seconds) as usize)
            .map(|_| crickets.next())
            .collect()
    }

    #[test]
    fn the_chorus_chirps_in_bursts_with_pauses_between() {
        let mut crickets = Crickets::new(RATE);
        let heard = render(&mut crickets, 4.0);
        let window = 480;
        let energies: Vec<f32> = heard
            .chunks(window)
            .map(|block| {
                block
                    .iter()
                    .map(|(left, right)| left * left + right * right)
                    .sum::<f32>()
            })
            .collect();
        let loud = energies.iter().filter(|energy| **energy > 1.0e-3).count();
        let quiet = energies.iter().filter(|energy| **energy < 1.0e-6).count();
        assert!(loud > 5 && quiet > 5, "loud {loud} quiet {quiet}");
    }

    #[test]
    fn the_chorus_stays_inside_unit_loudness() {
        let mut crickets = Crickets::new(RATE);
        let heard = render(&mut crickets, 10.0);
        assert!(
            heard
                .iter()
                .all(|(left, right)| left.abs() <= 3.0 && right.abs() <= 3.0)
        );
        assert!(
            heard
                .iter()
                .all(|(left, right)| left.is_finite() && right.is_finite())
        );
    }
}
