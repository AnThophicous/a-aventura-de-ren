use std::f32::consts::PI;

const CUBIC_TERM: f32 = -1.0 / 6.0;
const QUINTIC_TERM: f32 = 1.0 / 120.0;
const SEPTIC_TERM: f32 = -1.0 / 5040.0;
const NONIC_TERM: f32 = 1.0 / 362_880.0;
const UNDECIC_TERM: f32 = -1.0 / 39_916_800.0;

pub fn sine(turns: f32) -> f32 {
    let doubled = fraction(turns) * 2.0;
    let in_lower_half = doubled >= 1.0;
    let hump = if in_lower_half {
        doubled - 1.0
    } else {
        doubled
    };
    let angle = (0.5 - (hump - 0.5).abs()) * PI;
    let squared = angle * angle;
    let value = angle
        * (1.0
            + squared
                * (CUBIC_TERM
                    + squared
                        * (QUINTIC_TERM
                            + squared
                                * (SEPTIC_TERM
                                    + squared * (NONIC_TERM + squared * UNDECIC_TERM)))));
    if in_lower_half { -value } else { value }
}

pub fn triangle(turns: f32) -> f32 {
    4.0 * (fraction(turns) - 0.5).abs() - 1.0
}

fn fraction(turns: f32) -> f32 {
    turns - (turns as i32) as f32
}

#[derive(Clone, Copy, Default)]
pub struct Phase {
    turns: f32,
    step: f32,
}

impl Phase {
    pub fn starting_at(turns: f32) -> Phase {
        Phase { turns, step: 0.0 }
    }

    pub fn set_step(&mut self, step: f32) {
        self.step = step;
    }

    pub fn advance(&mut self) -> f32 {
        let current = self.turns;
        self.turns += self.step;
        if self.turns >= 1.0 {
            self.turns -= 1.0;
        }
        current
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sine_follows_the_standard_sine_within_a_hair() {
        let worst = (0..8000)
            .map(|index| index as f32 / 997.0)
            .map(|turns| {
                (f64::from(sine(turns)) - (f64::from(turns) * std::f64::consts::TAU).sin()).abs()
                    as f32
            })
            .fold(0.0, f32::max);
        assert!(worst < 2.0e-6, "worst error {worst}");
    }

    #[test]
    fn sine_hits_its_landmarks() {
        assert!(sine(0.0).abs() < 1.0e-6);
        assert!((sine(0.25) - 1.0).abs() < 1.0e-5);
        assert!(sine(0.5).abs() < 1.0e-5);
        assert!((sine(0.75) + 1.0).abs() < 1.0e-5);
    }

    #[test]
    fn triangle_runs_from_peak_to_trough_and_back() {
        assert_eq!(triangle(0.0), 1.0);
        assert_eq!(triangle(0.25), 0.0);
        assert_eq!(triangle(0.5), -1.0);
        assert_eq!(triangle(1.25), 0.0);
    }

    #[test]
    fn phase_wraps_after_a_full_turn() {
        let mut phase = Phase::starting_at(0.0);
        phase.set_step(0.25);
        let turns: Vec<f32> = (0..5).map(|_| phase.advance()).collect();
        assert_eq!(turns, vec![0.0, 0.25, 0.5, 0.75, 0.0]);
    }
}
