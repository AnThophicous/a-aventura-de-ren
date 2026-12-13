use std::f32::consts::FRAC_PI_4;

use crate::domain::random::Rng;

use super::filter::{LowPass, Resonance};
use super::karplus::{KarplusString, Pluck};

const VOICES: usize = 10;
const RELEASE_SECONDS: f32 = 0.05;
const RING_MARGIN: f32 = 1.15;
const OCTAVE_PAIRING_CEILING: f32 = 200.0;
const OCTAVE_RATIO: f32 = 2.0;
const UNISON_DETUNE_RATIO: f32 = 1.003;
const OCTAVE_STRING_LOUDNESS: f32 = 0.55;
const UNISON_STRING_LOUDNESS: f32 = 0.8;
const SINGLE_PAN: f32 = -0.15;
const COURSE_PANS: [f32; 2] = [-0.4, 0.4];
const BODY_LOW: (f32, f32, f32) = (105.0, 2.5, 4.0);
const BODY_HIGH: (f32, f32, f32) = (215.0, 3.0, 3.0);
const SOFTENING_CUTOFF: f32 = 7_000.0;

pub struct StringStyle {
    pub brightness: f32,
    pub sustain: f32,
    pub pick_position: f32,
    pub loudness: f32,
    pub paired_courses: bool,
}

pub struct StringNote {
    pub frequency: f32,
    pub velocity: f32,
    pub delay: usize,
}

struct Voice {
    strings: [KarplusString; 2],
    gains: [[f32; 2]; 2],
    uses_both_strings: bool,
    delay: usize,
    remaining: usize,
}

impl Voice {
    fn new(sample_rate: f32) -> Voice {
        Voice {
            strings: [
                KarplusString::new(sample_rate),
                KarplusString::new(sample_rate),
            ],
            gains: [[0.0; 2]; 2],
            uses_both_strings: false,
            delay: 0,
            remaining: 0,
        }
    }

    fn next(&mut self, release_samples: f32) -> (f32, f32) {
        if self.delay > 0 {
            self.delay -= 1;
            return (0.0, 0.0);
        }
        self.remaining -= 1;
        let fade = (self.remaining as f32 / release_samples).min(1.0);
        let first = self.strings[0].next();
        let second = if self.uses_both_strings {
            self.strings[1].next()
        } else {
            0.0
        };
        (
            fade * (first * self.gains[0][0] + second * self.gains[1][0]),
            fade * (first * self.gains[0][1] + second * self.gains[1][1]),
        )
    }
}

pub struct StringSection {
    voices: Vec<Voice>,
    style: StringStyle,
    body_left: [Resonance; 2],
    body_right: [Resonance; 2],
    softening: [LowPass; 2],
    sample_rate: f32,
}

impl StringSection {
    pub fn new(style: StringStyle, sample_rate: f32) -> StringSection {
        let body = [
            Resonance::peaking(BODY_LOW.0, BODY_LOW.1, BODY_LOW.2, sample_rate),
            Resonance::peaking(BODY_HIGH.0, BODY_HIGH.1, BODY_HIGH.2, sample_rate),
        ];
        StringSection {
            voices: (0..VOICES).map(|_| Voice::new(sample_rate)).collect(),
            style,
            body_left: body,
            body_right: body,
            softening: [LowPass::at_cutoff(SOFTENING_CUTOFF, sample_rate); 2],
            sample_rate,
        }
    }

    pub fn pluck(&mut self, note: &StringNote, rng: &mut Rng) {
        let index = self.freest_voice();
        let ring = self.style.sustain * RING_MARGIN * self.sample_rate;
        let loudness = self.style.loudness * note.velocity;
        let first = pluck_of(&self.style, note.frequency, loudness);
        let voice = &mut self.voices[index];
        voice.delay = note.delay;
        voice.remaining = ring as usize;
        voice.uses_both_strings = self.style.paired_courses;
        voice.strings[0].pluck(&first, rng);
        if self.style.paired_courses {
            let (frequency, share) = second_string(note.frequency);
            let second = pluck_of(&self.style, frequency, loudness * share);
            voice.strings[1].pluck(&second, rng);
            voice.gains = [pan_gains(COURSE_PANS[0]), pan_gains(COURSE_PANS[1])];
        } else {
            voice.gains = [pan_gains(SINGLE_PAN), [0.0; 2]];
        }
    }

    pub fn next(&mut self) -> (f32, f32) {
        let release_samples = RELEASE_SECONDS * self.sample_rate;
        let (mut left, mut right) = (0.0, 0.0);
        for voice in self.voices.iter_mut().filter(|voice| voice.remaining > 0) {
            let (voice_left, voice_right) = voice.next(release_samples);
            left += voice_left;
            right += voice_right;
        }
        let warm_left = self
            .body_left
            .iter_mut()
            .fold(left, |sample, filter| filter.process(sample));
        let warm_right = self
            .body_right
            .iter_mut()
            .fold(right, |sample, filter| filter.process(sample));
        (
            self.softening[0].process(warm_left),
            self.softening[1].process(warm_right),
        )
    }

    pub fn silence(&mut self) {
        self.voices.iter_mut().for_each(|voice| voice.remaining = 0);
        self.body_left.iter_mut().for_each(Resonance::clear);
        self.body_right.iter_mut().for_each(Resonance::clear);
        self.softening.iter_mut().for_each(LowPass::clear);
    }

    fn freest_voice(&self) -> usize {
        self.voices
            .iter()
            .enumerate()
            .min_by_key(|(_, voice)| voice.remaining)
            .map_or(0, |(index, _)| index)
    }
}

fn pluck_of(style: &StringStyle, frequency: f32, loudness: f32) -> Pluck {
    Pluck {
        frequency,
        loudness,
        brightness: style.brightness,
        sustain: style.sustain,
        position: style.pick_position,
    }
}

fn second_string(frequency: f32) -> (f32, f32) {
    if frequency < OCTAVE_PAIRING_CEILING {
        (frequency * OCTAVE_RATIO, OCTAVE_STRING_LOUDNESS)
    } else {
        (frequency * UNISON_DETUNE_RATIO, UNISON_STRING_LOUDNESS)
    }
}

fn pan_gains(pan: f32) -> [f32; 2] {
    let angle = (pan + 1.0) * FRAC_PI_4;
    [angle.cos(), angle.sin()]
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn style(paired_courses: bool) -> StringStyle {
        StringStyle {
            brightness: 0.6,
            sustain: 2.0,
            pick_position: 0.15,
            loudness: 0.4,
            paired_courses,
        }
    }

    fn render(section: &mut StringSection, samples: usize) -> Vec<(f32, f32)> {
        (0..samples).map(|_| section.next()).collect()
    }

    #[test]
    fn a_pluck_rings_then_the_voice_is_freed() {
        let mut section = StringSection::new(style(false), RATE);
        let note = StringNote {
            frequency: 196.0,
            velocity: 1.0,
            delay: 0,
        };
        section.pluck(&note, &mut Rng::new(3));
        let heard = render(&mut section, 2_000);
        assert!(heard.iter().any(|(left, _)| left.abs() > 0.05));
        render(&mut section, (RATE * 3.0) as usize);
        assert!(section.voices.iter().all(|voice| voice.remaining == 0));
        assert!(section.next().0.abs() < 1.0e-6);
    }

    #[test]
    fn a_delayed_pluck_stays_silent_until_its_time() {
        let mut section = StringSection::new(style(false), RATE);
        let note = StringNote {
            frequency: 220.0,
            velocity: 1.0,
            delay: 500,
        };
        section.pluck(&note, &mut Rng::new(3));
        let heard = render(&mut section, 800);
        assert!(
            heard[..500]
                .iter()
                .all(|(left, right)| *left == 0.0 && *right == 0.0)
        );
        assert!(heard[500..].iter().any(|(left, _)| left.abs() > 0.01));
    }

    #[test]
    fn paired_courses_spread_one_note_across_both_ears() {
        let mut section = StringSection::new(style(true), RATE);
        let note = StringNote {
            frequency: 330.0,
            velocity: 1.0,
            delay: 0,
        };
        section.pluck(&note, &mut Rng::new(9));
        let heard = render(&mut section, 4_000);
        let difference: f32 = heard.iter().map(|(left, right)| (left - right).abs()).sum();
        assert!(difference > 1.0, "difference {difference}");
    }

    #[test]
    fn a_full_voice_pool_reuses_the_voice_closest_to_silence() {
        let mut section = StringSection::new(style(false), RATE);
        let mut rng = Rng::new(1);
        for index in 0..(VOICES + 3) {
            let note = StringNote {
                frequency: 110.0 + index as f32 * 10.0,
                velocity: 0.8,
                delay: 0,
            };
            section.pluck(&note, &mut rng);
            render(&mut section, 100);
        }
        let heard = render(&mut section, 2_000);
        assert!(
            heard
                .iter()
                .all(|(left, right)| left.is_finite() && right.is_finite())
        );
    }

    #[test]
    fn silence_stops_every_voice_at_once() {
        let mut section = StringSection::new(style(true), RATE);
        let note = StringNote {
            frequency: 147.0,
            velocity: 1.0,
            delay: 0,
        };
        section.pluck(&note, &mut Rng::new(2));
        render(&mut section, 100);
        section.silence();
        let heard = render(&mut section, 2_000);
        assert!(
            heard
                .iter()
                .all(|(left, right)| left.abs() < 1.0e-3 && right.abs() < 1.0e-3)
        );
    }
}
