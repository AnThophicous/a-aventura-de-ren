use std::f32::consts::TAU;

const NEGLIGIBLE: f32 = 1.0e-18;

#[derive(Clone, Copy)]
pub struct LowPass {
    coefficient: f32,
    state: f32,
}

impl LowPass {
    pub fn with_coefficient(coefficient: f32) -> LowPass {
        LowPass {
            coefficient,
            state: 0.0,
        }
    }

    pub fn at_cutoff(cutoff: f32, sample_rate: f32) -> LowPass {
        LowPass::with_coefficient(1.0 - (-TAU * cutoff / sample_rate).exp())
    }

    pub fn process(&mut self, input: f32) -> f32 {
        self.state += self.coefficient * (input - self.state);
        if self.state.abs() < NEGLIGIBLE {
            self.state = 0.0;
        }
        self.state
    }

    pub fn clear(&mut self) {
        self.state = 0.0;
    }

    pub fn phase_delay(&self, frequency: f32, sample_rate: f32) -> f32 {
        let angle = TAU * frequency / sample_rate;
        let feedback = 1.0 - self.coefficient;
        (feedback * angle.sin()).atan2(1.0 - feedback * angle.cos()) / angle
    }
}

#[derive(Clone, Copy)]
pub struct HighPass {
    low: LowPass,
}

impl HighPass {
    pub fn at_cutoff(cutoff: f32, sample_rate: f32) -> HighPass {
        HighPass {
            low: LowPass::at_cutoff(cutoff, sample_rate),
        }
    }

    pub fn process(&mut self, input: f32) -> f32 {
        input - self.low.process(input)
    }
}

#[derive(Clone, Copy)]
pub struct Resonance {
    feedforward: [f32; 3],
    feedback: [f32; 2],
    memory: [f32; 2],
}

impl Resonance {
    pub fn peaking(
        frequency: f32,
        quality: f32,
        gain_decibels: f32,
        sample_rate: f32,
    ) -> Resonance {
        let amplitude = 10f32.powf(gain_decibels / 40.0);
        let angle = TAU * frequency / sample_rate;
        let alpha = angle.sin() / (2.0 * quality);
        let normalizer = 1.0 + alpha / amplitude;
        let cosine = angle.cos();
        Resonance {
            feedforward: [
                (1.0 + alpha * amplitude) / normalizer,
                -2.0 * cosine / normalizer,
                (1.0 - alpha * amplitude) / normalizer,
            ],
            feedback: [
                -2.0 * cosine / normalizer,
                (1.0 - alpha / amplitude) / normalizer,
            ],
            memory: [0.0; 2],
        }
    }

    pub fn process(&mut self, input: f32) -> f32 {
        let output = self.feedforward[0] * input + self.memory[0];
        self.memory[0] = self.feedforward[1] * input - self.feedback[0] * output + self.memory[1];
        self.memory[1] = self.feedforward[2] * input - self.feedback[1] * output;
        for memory in &mut self.memory {
            if memory.abs() < NEGLIGIBLE {
                *memory = 0.0;
            }
        }
        output
    }

    pub fn clear(&mut self) {
        self.memory = [0.0; 2];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn settled_gain(mut run: impl FnMut(f32) -> f32, frequency: f32) -> f32 {
        let mut peak = 0.0f32;
        for index in 0..24_000 {
            let input = (TAU * frequency * index as f32 / RATE).sin();
            let output = run(input);
            if index > 12_000 {
                peak = peak.max(output.abs());
            }
        }
        peak
    }

    #[test]
    fn low_pass_lets_the_steady_level_through() {
        let mut filter = LowPass::at_cutoff(1000.0, RATE);
        let last = (0..48_000).map(|_| filter.process(1.0)).last();
        assert!((last.unwrap_or(0.0) - 1.0).abs() < 1.0e-4);
    }

    #[test]
    fn low_pass_keeps_lows_and_cuts_highs() {
        let mut low = LowPass::at_cutoff(1000.0, RATE);
        let mut high = LowPass::at_cutoff(1000.0, RATE);
        assert!(settled_gain(|x| low.process(x), 100.0) > 0.95);
        assert!(settled_gain(|x| high.process(x), 10_000.0) < 0.15);
    }

    #[test]
    fn high_pass_removes_the_steady_level() {
        let mut filter = HighPass::at_cutoff(200.0, RATE);
        let last = (0..48_000).map(|_| filter.process(1.0)).last();
        assert!(last.unwrap_or(1.0).abs() < 1.0e-3);
    }

    #[test]
    fn phase_delay_matches_a_measured_delay() {
        let frequency = 200.0;
        let period = RATE / frequency;
        let mut filter = LowPass::with_coefficient(0.5);
        let mut previous = 0.0;
        let mut measured = None;
        for index in 0..9600 {
            let output = filter.process((TAU * frequency * index as f32 / RATE).sin());
            if index > 4800 && previous < 0.0 && output >= 0.0 && measured.is_none() {
                let crossing = index as f32 - output / (output - previous);
                measured = Some(crossing - (crossing / period).round() * period);
            }
            previous = output;
        }
        let predicted = filter.phase_delay(frequency, RATE);
        assert!(
            (measured.unwrap_or(f32::NAN) - predicted).abs() < 0.05,
            "measured {measured:?} predicted {predicted}"
        );
    }

    #[test]
    fn resonance_boosts_its_centre_and_leaves_the_rest() {
        let mut centre = Resonance::peaking(200.0, 2.0, 6.0, RATE);
        let mut far = Resonance::peaking(200.0, 2.0, 6.0, RATE);
        let boosted = settled_gain(|x| centre.process(x), 200.0);
        let untouched = settled_gain(|x| far.process(x), 4000.0);
        assert!((boosted - 2.0).abs() < 0.1, "boosted {boosted}");
        assert!((untouched - 1.0).abs() < 0.05, "untouched {untouched}");
    }
}
