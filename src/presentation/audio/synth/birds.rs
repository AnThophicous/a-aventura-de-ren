use std::f32::consts::FRAC_PI_4;

use crate::domain::random::Rng;

use super::wave::{Phase, sine};

const FIRST_CALL_SECONDS: (f32, f32) = (3.0, 9.0);
const PAUSE_SECONDS: (f32, f32) = (7.0, 19.0);
const GAP_SECONDS: (f32, f32) = (0.07, 0.15);
const CHIRP_SECONDS: (f32, f32) = (0.06, 0.13);
const PITCH_HERTZ: (f32, f32) = (2_400.0, 4_800.0);
const PITCH_WANDER: (f32, f32) = (0.93, 1.07);
const SLIDE_RATIO: (f32, f32) = (0.7, 1.4);
const PAN_RANGE: (f32, f32) = (-0.7, 0.7);
const LONGEST_CALL: usize = 4;
const OVERTONE: f32 = 0.2;

struct Chirp {
    phase: Phase,
    frequency: f32,
    bend: f32,
    age: usize,
    length: usize,
}

impl Chirp {
    fn finished() -> Chirp {
        Chirp {
            phase: Phase::default(),
            frequency: 0.0,
            bend: 1.0,
            age: 0,
            length: 0,
        }
    }

    fn is_over(&self) -> bool {
        self.age >= self.length
    }

    fn next(&mut self, sample_rate: f32) -> f32 {
        let envelope = sine(0.5 * self.age as f32 / self.length as f32);
        self.frequency *= self.bend;
        self.phase.set_step(self.frequency / sample_rate);
        let turns = self.phase.advance();
        self.age += 1;
        (sine(turns) + OVERTONE * sine(turns * 2.0)) / (1.0 + OVERTONE) * envelope
    }
}

pub struct Birds {
    rng: Rng,
    chirp: Chirp,
    chirps_left: usize,
    gap_left: usize,
    call_pitch: f32,
    gains: [f32; 2],
    sample_rate: f32,
}

impl Birds {
    pub fn new(sample_rate: f32, seed: u64) -> Birds {
        let mut birds = Birds {
            rng: Rng::new(seed),
            chirp: Chirp::finished(),
            chirps_left: 0,
            gap_left: 0,
            call_pitch: PITCH_HERTZ.0,
            gains: [0.0; 2],
            sample_rate,
        };
        birds.gap_left = birds.samples_between(FIRST_CALL_SECONDS);
        birds
    }

    pub fn next(&mut self) -> (f32, f32) {
        if self.chirp.is_over() {
            if self.gap_left > 0 {
                self.gap_left -= 1;
                return (0.0, 0.0);
            }
            self.begin_chirp();
        }
        let sample = self.chirp.next(self.sample_rate);
        (sample * self.gains[0], sample * self.gains[1])
    }

    pub fn silence(&mut self) {
        self.chirp = Chirp::finished();
        self.chirps_left = 0;
        self.gap_left = self.samples_between(FIRST_CALL_SECONDS);
    }

    fn begin_chirp(&mut self) {
        if self.chirps_left == 0 {
            self.chirps_left = 1 + self.rng.below(LONGEST_CALL);
            self.call_pitch = self.rng.between(PITCH_HERTZ.0, PITCH_HERTZ.1);
            let angle = (self.rng.between(PAN_RANGE.0, PAN_RANGE.1) + 1.0) * FRAC_PI_4;
            self.gains = [angle.cos(), angle.sin()];
        }
        let length = self.samples_between(CHIRP_SECONDS).max(1);
        let slide = self.rng.between(SLIDE_RATIO.0, SLIDE_RATIO.1);
        self.chirp = Chirp {
            phase: Phase::default(),
            frequency: self.call_pitch * self.rng.between(PITCH_WANDER.0, PITCH_WANDER.1),
            bend: slide.powf(1.0 / length as f32),
            age: 0,
            length,
        };
        self.chirps_left -= 1;
        self.gap_left = if self.chirps_left == 0 {
            self.samples_between(PAUSE_SECONDS)
        } else {
            self.samples_between(GAP_SECONDS)
        };
    }

    fn samples_between(&mut self, seconds: (f32, f32)) -> usize {
        (self.rng.between(seconds.0, seconds.1) * self.sample_rate) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn render(birds: &mut Birds, seconds: f32) -> Vec<(f32, f32)> {
        (0..(RATE * seconds) as usize)
            .map(|_| birds.next())
            .collect()
    }

    fn active_seconds(heard: &[(f32, f32)]) -> f32 {
        heard
            .iter()
            .filter(|(left, right)| left.abs() + right.abs() > 1.0e-4)
            .count() as f32
            / RATE
    }

    #[test]
    fn birds_call_now_and_then_and_are_mostly_quiet() {
        let mut birds = Birds::new(RATE, 11);
        let heard = render(&mut birds, 60.0);
        let sounding = active_seconds(&heard);
        assert!(sounding > 0.2, "sounding {sounding}");
        assert!(sounding < 12.0, "sounding {sounding}");
    }

    #[test]
    fn birds_never_exceed_unit_loudness_or_turn_to_nan() {
        let mut birds = Birds::new(RATE, 12);
        let heard = render(&mut birds, 40.0);
        assert!(
            heard
                .iter()
                .all(|(left, right)| left.abs() <= 1.0 && right.abs() <= 1.0)
        );
        assert!(
            heard
                .iter()
                .all(|(left, right)| left.is_finite() && right.is_finite())
        );
    }

    #[test]
    fn the_same_seed_sings_the_same_song() {
        let song = |seed| render(&mut Birds::new(RATE, seed), 20.0);
        assert_eq!(song(3), song(3));
        assert_ne!(song(3), song(4));
    }

    #[test]
    fn silencing_cuts_the_current_chirp() {
        let mut birds = Birds::new(RATE, 11);
        render(&mut birds, 8.0);
        birds.silence();
        let heard = render(&mut birds, 1.0);
        assert!(
            heard
                .iter()
                .all(|(left, right)| *left == 0.0 && *right == 0.0)
        );
    }
}
