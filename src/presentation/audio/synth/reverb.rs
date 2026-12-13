use super::filter::HighPass;

const REFERENCE_RATE: f32 = 44_100.0;
const COMB_LENGTHS: [usize; 4] = [1116, 1277, 1422, 1557];
const ALLPASS_LENGTHS: [usize; 2] = [556, 441];
const STEREO_SPREAD: usize = 23;
const FEEDBACK: f32 = 0.9;
const DAMPING: f32 = 0.35;
const ALLPASS_GAIN: f32 = 0.5;
const INPUT_GAIN: f32 = 0.3;
const INPUT_HIGH_PASS: f32 = 140.0;
const SILENCE_GUARD: f32 = 1.0e-20;

struct Comb {
    line: Vec<f32>,
    cursor: usize,
    damped: f32,
}

impl Comb {
    fn new(length: usize) -> Comb {
        Comb {
            line: vec![0.0; length],
            cursor: 0,
            damped: 0.0,
        }
    }

    fn process(&mut self, input: f32) -> f32 {
        let output = self.line[self.cursor];
        self.damped = output * (1.0 - DAMPING) + self.damped * DAMPING;
        self.line[self.cursor] = input + self.damped * FEEDBACK;
        self.cursor += 1;
        if self.cursor == self.line.len() {
            self.cursor = 0;
        }
        output
    }
}

struct Allpass {
    line: Vec<f32>,
    cursor: usize,
}

impl Allpass {
    fn new(length: usize) -> Allpass {
        Allpass {
            line: vec![0.0; length],
            cursor: 0,
        }
    }

    fn process(&mut self, input: f32) -> f32 {
        let buffered = self.line[self.cursor];
        self.line[self.cursor] = input + buffered * ALLPASS_GAIN;
        self.cursor += 1;
        if self.cursor == self.line.len() {
            self.cursor = 0;
        }
        buffered - input
    }
}

struct Tank {
    combs: Vec<Comb>,
    allpasses: Vec<Allpass>,
}

impl Tank {
    fn new(sample_rate: f32, spread: usize) -> Tank {
        let scaled = |length: usize| {
            ((length + spread) as f32 * sample_rate / REFERENCE_RATE)
                .round()
                .max(1.0) as usize
        };
        Tank {
            combs: COMB_LENGTHS
                .iter()
                .map(|length| Comb::new(scaled(*length)))
                .collect(),
            allpasses: ALLPASS_LENGTHS
                .iter()
                .map(|length| Allpass::new(scaled(*length)))
                .collect(),
        }
    }

    fn process(&mut self, input: f32) -> f32 {
        let gathered: f32 = self.combs.iter_mut().map(|comb| comb.process(input)).sum();
        self.allpasses
            .iter_mut()
            .fold(gathered, |sample, allpass| allpass.process(sample))
    }
}

pub struct Reverb {
    input: HighPass,
    left: Tank,
    right: Tank,
}

impl Reverb {
    pub fn new(sample_rate: f32) -> Reverb {
        Reverb {
            input: HighPass::at_cutoff(INPUT_HIGH_PASS, sample_rate),
            left: Tank::new(sample_rate, 0),
            right: Tank::new(sample_rate, STEREO_SPREAD),
        }
    }

    pub fn process(&mut self, input: f32) -> (f32, f32) {
        let excitation = self.input.process(input) * INPUT_GAIN + SILENCE_GUARD;
        (
            self.left.process(excitation),
            self.right.process(excitation),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn impulse_response(seconds: f32) -> Vec<(f32, f32)> {
        let mut reverb = Reverb::new(RATE);
        (0..(RATE * seconds) as usize)
            .map(|index| reverb.process(if index == 0 { 1.0 } else { 0.0 }))
            .collect()
    }

    fn energy(block: &[(f32, f32)]) -> f32 {
        block
            .iter()
            .map(|(left, right)| left * left + right * right)
            .sum()
    }

    #[test]
    fn the_tail_decays_smoothly_toward_nothing() {
        let response = impulse_response(6.0);
        let second = RATE as usize;
        let early = energy(&response[second / 2..second]);
        let middle = energy(&response[2 * second..2 * second + second / 2]);
        let late = energy(&response[5 * second..]);
        assert!(early > middle * 3.0, "early {early} middle {middle}");
        assert!(middle > late * 3.0, "middle {middle} late {late}");
        assert!(
            response
                .iter()
                .all(|(left, right)| left.is_finite() && right.is_finite())
        );
    }

    #[test]
    fn the_two_ears_hear_different_tails() {
        let response = impulse_response(1.0);
        let difference: f32 = response
            .iter()
            .map(|(left, right)| (left - right).abs())
            .sum();
        assert!(difference > 0.1, "difference {difference}");
    }

    #[test]
    fn a_long_silence_never_reaches_denormal_numbers() {
        let mut reverb = Reverb::new(RATE);
        reverb.process(1.0);
        let last = (0..(RATE * 40.0) as usize)
            .map(|_| reverb.process(0.0))
            .last()
            .unwrap_or((1.0, 1.0));
        let smallest_normal = f32::MIN_POSITIVE;
        assert!(last.0 == 0.0 || last.0.abs() > smallest_normal);
        assert!(last.1 == 0.0 || last.1.abs() > smallest_normal);
    }
}
