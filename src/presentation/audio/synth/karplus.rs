use crate::domain::random::Rng;

use super::filter::LowPass;

const LOWEST_FREQUENCY: f32 = 55.0;
const SHORTEST_PERIOD: f32 = 6.0;
const LINE_GUARD: usize = 4;
const ALLPASS_FLOOR: f32 = 0.5;
const DECIBELS_TO_SILENCE: f32 = 3.0;

pub struct Pluck {
    pub frequency: f32,
    pub loudness: f32,
    pub brightness: f32,
    pub sustain: f32,
    pub position: f32,
}

#[derive(Clone, Copy)]
struct Allpass {
    coefficient: f32,
    state: f32,
}

impl Allpass {
    fn with_delay(delay: f32) -> Allpass {
        Allpass {
            coefficient: (1.0 - delay) / (1.0 + delay),
            state: 0.0,
        }
    }

    fn process(&mut self, input: f32) -> f32 {
        let output = self.coefficient * input + self.state;
        self.state = input - self.coefficient * output;
        output
    }
}

pub struct KarplusString {
    line: Vec<f32>,
    length: usize,
    cursor: usize,
    damping: LowPass,
    tuning: Allpass,
    feedback: f32,
    sample_rate: f32,
}

impl KarplusString {
    pub fn new(sample_rate: f32) -> KarplusString {
        let capacity = (sample_rate / LOWEST_FREQUENCY).ceil() as usize + LINE_GUARD;
        KarplusString {
            line: vec![0.0; capacity],
            length: 1,
            cursor: 0,
            damping: LowPass::with_coefficient(1.0),
            tuning: Allpass::with_delay(1.0),
            feedback: 0.0,
            sample_rate,
        }
    }

    pub fn pluck(&mut self, pluck: &Pluck, rng: &mut Rng) {
        self.tune(pluck);
        self.excite(pluck, rng);
    }

    pub fn next(&mut self) -> f32 {
        let output = self.line[self.cursor];
        let damped = self.damping.process(output);
        let tuned = self.tuning.process(damped);
        self.line[self.cursor] = tuned * self.feedback;
        self.cursor += 1;
        if self.cursor == self.length {
            self.cursor = 0;
        }
        output
    }

    fn tune(&mut self, pluck: &Pluck) {
        let frequency = pluck
            .frequency
            .clamp(LOWEST_FREQUENCY, self.sample_rate / SHORTEST_PERIOD);
        self.damping = LowPass::with_coefficient(pluck.brightness);
        let filter_delay = self.damping.phase_delay(frequency, self.sample_rate);
        let loop_delay = self.sample_rate / frequency - filter_delay;
        self.length = ((loop_delay - ALLPASS_FLOOR).floor() as usize).clamp(1, self.line.len());
        self.tuning = Allpass::with_delay(loop_delay - self.length as f32);
        self.feedback = 10f32.powf(-DECIBELS_TO_SILENCE / (pluck.sustain * frequency));
        self.cursor = 0;
    }

    fn excite(&mut self, pluck: &Pluck, rng: &mut Rng) {
        let burst = &mut self.line[..self.length];
        let mut softener = LowPass::with_coefficient(pluck.brightness);
        for slot in burst.iter_mut() {
            *slot = softener.process(rng.unit() * 2.0 - 1.0);
        }
        notch_at_pick_position(burst, pluck.position);
        remove_offset(burst);
        scale_to_peak(burst, pluck.loudness);
    }
}

fn notch_at_pick_position(burst: &mut [f32], position: f32) {
    let offset = (position * burst.len() as f32).round() as usize;
    if offset == 0 || offset >= burst.len() {
        return;
    }
    for index in (offset..burst.len()).rev() {
        burst[index] -= burst[index - offset];
    }
}

fn remove_offset(burst: &mut [f32]) {
    let mean = burst.iter().sum::<f32>() / burst.len() as f32;
    burst.iter_mut().for_each(|sample| *sample -= mean);
}

fn scale_to_peak(burst: &mut [f32], peak: f32) {
    let loudest = burst
        .iter()
        .fold(0.0f32, |loudest, sample| loudest.max(sample.abs()));
    if loudest > 0.0 {
        let scale = peak / loudest;
        burst.iter_mut().for_each(|sample| *sample *= scale);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;
    const ANALYSIS_START: usize = 2_000;
    const ANALYSIS_LENGTH: usize = 6_000;

    fn pluck_at(frequency: f32) -> Pluck {
        Pluck {
            frequency,
            loudness: 0.5,
            brightness: 0.6,
            sustain: 3.0,
            position: 0.15,
        }
    }

    fn render(frequency: f32, samples: usize) -> Vec<f32> {
        let mut string = KarplusString::new(RATE);
        string.pluck(&pluck_at(frequency), &mut Rng::new(5));
        (0..samples).map(|_| string.next()).collect()
    }

    fn measured_frequency(samples: &[f32], expected: f32) -> f32 {
        let period = RATE / expected;
        let correlation = |lag: usize| -> f32 {
            (0..samples.len() - lag)
                .map(|index| samples[index] * samples[index + lag])
                .sum()
        };
        let first = (period * 0.8) as usize;
        let last = (period * 1.25) as usize + 1;
        let best = (first..=last)
            .max_by(|a, b| correlation(*a).total_cmp(&correlation(*b)))
            .unwrap_or(first);
        let (before, centre, after) = (
            correlation(best - 1),
            correlation(best),
            correlation(best + 1),
        );
        let offset = 0.5 * (before - after) / (before - 2.0 * centre + after);
        RATE / (best as f32 + offset)
    }

    fn cents_between(measured: f32, expected: f32) -> f32 {
        1200.0 * (measured / expected).log2()
    }

    #[test]
    fn strings_ring_in_tune_across_the_guitar_range() {
        for expected in [82.41, 110.0, 196.0, 329.63, 659.26, 1318.5] {
            let samples = render(expected, ANALYSIS_START + ANALYSIS_LENGTH);
            let measured = measured_frequency(&samples[ANALYSIS_START..], expected);
            let error = cents_between(measured, expected);
            assert!(error.abs() < 4.0, "{expected} Hz off by {error} cents");
        }
    }

    #[test]
    fn plucked_string_starts_at_the_requested_peak() {
        let samples = render(220.0, 400);
        let peak = samples
            .iter()
            .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
        assert!((peak - 0.5).abs() < 1.0e-5, "peak {peak}");
    }

    #[test]
    fn plucked_string_dies_away_over_its_sustain() {
        let samples = render(220.0, (RATE * 4.5) as usize);
        let tail = &samples[samples.len() - 2_000..];
        let tail_peak = tail
            .iter()
            .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
        assert!(tail_peak < 0.5 * 0.01, "tail peak {tail_peak}");
        assert!(samples.iter().all(|sample| sample.is_finite()));
    }

    #[test]
    fn same_seed_gives_the_same_pluck_and_another_seed_a_different_one() {
        let draw = |seed| {
            let mut string = KarplusString::new(RATE);
            string.pluck(&pluck_at(196.0), &mut Rng::new(seed));
            (0..64).map(|_| string.next()).collect::<Vec<f32>>()
        };
        assert_eq!(draw(1), draw(1));
        assert_ne!(draw(1), draw(2));
    }

    #[test]
    fn frequencies_below_the_string_range_are_raised_instead_of_overflowing() {
        let samples = render(10.0, 4_000);
        assert!(samples.iter().all(|sample| sample.is_finite()));
    }
}
