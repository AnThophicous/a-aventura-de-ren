use super::synth::wave::sine;

pub const CROSSFADE_SECONDS: f32 = 2.5;
const QUARTER_TURN: f32 = 0.25;

#[derive(Clone, Copy)]
pub struct Fade {
    level: f32,
    target: f32,
    step: f32,
}

impl Fade {
    pub fn new(sample_rate: f32) -> Fade {
        Fade {
            level: 0.0,
            target: 0.0,
            step: 1.0 / (CROSSFADE_SECONDS * sample_rate),
        }
    }

    pub fn aim(&mut self, wanted: bool) {
        self.target = if wanted { 1.0 } else { 0.0 };
    }

    pub fn is_idle(&self) -> bool {
        self.level == 0.0 && self.target == 0.0
    }

    pub fn next(&mut self) -> f32 {
        if self.level < self.target {
            self.level = (self.level + self.step).min(self.target);
        } else if self.level > self.target {
            self.level = (self.level - self.step).max(self.target);
        }
        if self.level >= 1.0 {
            1.0
        } else {
            sine(self.level * QUARTER_TURN).min(1.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;
    const FADE_SAMPLES: usize = (CROSSFADE_SECONDS * RATE) as usize;

    #[test]
    fn a_new_fade_is_idle_and_silent() {
        let mut fade = Fade::new(RATE);
        assert!(fade.is_idle());
        assert_eq!(fade.next(), 0.0);
    }

    #[test]
    fn fading_in_ends_at_exactly_full_volume_after_the_crossfade_time() {
        let mut fade = Fade::new(RATE);
        fade.aim(true);
        let gains: Vec<f32> = (0..FADE_SAMPLES * 21 / 20).map(|_| fade.next()).collect();
        assert_eq!(gains[gains.len() - 1], 1.0);
        assert!(gains[FADE_SAMPLES * 9 / 10] < 1.0);
        assert!(gains.windows(2).all(|pair| pair[1] >= pair[0] - 1.0e-6));
    }

    #[test]
    fn fading_out_ends_at_exact_silence_and_goes_idle() {
        let mut fade = Fade::new(RATE);
        fade.aim(true);
        (0..FADE_SAMPLES + 10).for_each(|_| {
            fade.next();
        });
        fade.aim(false);
        let gains: Vec<f32> = (0..FADE_SAMPLES + 10).map(|_| fade.next()).collect();
        assert_eq!(gains[gains.len() - 1], 0.0);
        assert!(fade.is_idle());
    }

    #[test]
    fn two_opposite_fades_keep_the_total_power_constant() {
        let mut incoming = Fade::new(RATE);
        let mut outgoing = Fade::new(RATE);
        incoming.aim(true);
        outgoing.aim(true);
        (0..FADE_SAMPLES + 10).for_each(|_| {
            outgoing.next();
        });
        outgoing.aim(false);
        for _ in 0..FADE_SAMPLES {
            let power = incoming.next().powi(2) + outgoing.next().powi(2);
            assert!((power - 1.0).abs() < 1.0e-3, "power {power}");
        }
    }

    #[test]
    fn turning_around_mid_fade_continues_from_the_current_level() {
        let mut fade = Fade::new(RATE);
        fade.aim(true);
        let halfway = (0..FADE_SAMPLES / 2)
            .map(|_| fade.next())
            .last()
            .unwrap_or(0.0);
        fade.aim(false);
        let next = fade.next();
        assert!(next < halfway && halfway - next < 0.01);
    }
}
