const TIME_CONSTANTS_TO_SETTLE: f32 = 3.0;
const SNAP_TO_SILENCE: f32 = 1.0e-4;

#[derive(Clone, Copy)]
pub struct Fader {
    level: f32,
    target: f32,
    rise: f32,
    fall: f32,
}

impl Fader {
    pub fn new(rise_seconds: f32, fall_seconds: f32, sample_rate: f32) -> Fader {
        Fader {
            level: 0.0,
            target: 0.0,
            rise: smoothing(rise_seconds, sample_rate),
            fall: smoothing(fall_seconds, sample_rate),
        }
    }

    pub fn open(&mut self) {
        self.target = 1.0;
    }

    pub fn close(&mut self) {
        self.target = 0.0;
    }

    pub fn clear(&mut self) {
        self.level = 0.0;
        self.target = 0.0;
    }

    pub fn level(&self) -> f32 {
        self.level
    }

    pub fn is_open(&self) -> bool {
        self.target > 0.0
    }

    pub fn is_silent(&self) -> bool {
        self.level == 0.0 && self.target == 0.0
    }

    pub fn next(&mut self) -> f32 {
        let rate = if self.target > self.level {
            self.rise
        } else {
            self.fall
        };
        self.level += (self.target - self.level) * rate;
        if self.target == 0.0 && self.level < SNAP_TO_SILENCE {
            self.level = 0.0;
        }
        self.level
    }
}

fn smoothing(seconds: f32, sample_rate: f32) -> f32 {
    1.0 - (-TIME_CONSTANTS_TO_SETTLE / (seconds * sample_rate)).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    #[test]
    fn opened_fader_settles_close_to_one_in_the_rise_time() {
        let mut fader = Fader::new(0.5, 0.5, RATE);
        fader.open();
        let level = (0..(RATE * 0.5) as usize).map(|_| fader.next()).last();
        let level = level.unwrap_or(0.0);
        assert!((0.94..0.96).contains(&level), "level {level}");
    }

    #[test]
    fn closed_fader_ends_in_exact_silence() {
        let mut fader = Fader::new(0.01, 0.2, RATE);
        fader.open();
        (0..4800).for_each(|_| {
            fader.next();
        });
        assert!(!fader.is_silent());
        fader.close();
        (0..48_000).for_each(|_| {
            fader.next();
        });
        assert!(fader.is_silent());
    }

    #[test]
    fn cleared_fader_is_silent_at_once() {
        let mut fader = Fader::new(0.01, 0.2, RATE);
        fader.open();
        fader.next();
        fader.clear();
        assert!(fader.is_silent());
        assert_eq!(fader.next(), 0.0);
    }
}
