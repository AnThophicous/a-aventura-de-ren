use crate::domain::random::Rng;

use super::envelope::Fader;
use super::filter::LowPass;
use super::wave::{Phase, sine};

const VOICES: usize = 2;
const SECOND_HARMONIC: f32 = 0.5;
const THIRD_HARMONIC: f32 = 0.2;
const AMPLITUDE_WOBBLE: f32 = 12.0;
const BREATH_CUTOFF: f32 = 3200.0;
const CHIFF_LOUDNESS: f32 = 0.5;
const CHIFF_DECAY_SECONDS: f32 = 0.04;
const SCOOP_RATIO: f32 = 0.955;
const SCOOP_SECONDS: f32 = 0.09;
const BLOOM_SECONDS: f32 = 0.3;
const SETTLE_TIME_CONSTANTS: f32 = 3.0;
const SOFTEST_SHARE: f32 = 0.45;
const DULLEST_SHARE: f32 = 0.6;

pub struct FluteStyle {
    pub loudness: f32,
    pub brightness: f32,
    pub breath: f32,
    pub attack: f32,
    pub release: f32,
    pub vibrato_depth: f32,
    pub vibrato_rate: f32,
    pub vibrato_delay: f32,
}

pub struct FluteNote {
    pub frequency: f32,
    pub velocity: f32,
    pub length: usize,
    pub delay: usize,
    pub scoop: bool,
}

struct FluteVoice {
    pitch: Phase,
    vibrato: Phase,
    envelope: Fader,
    bloom: Fader,
    breath: LowPass,
    noise: Rng,
    frequency: f32,
    target: f32,
    glide: f32,
    loudness: f32,
    harmonics: [f32; 2],
    chiff: f32,
    delay: usize,
    held: usize,
    bloom_wait: usize,
    is_sounding: bool,
}

impl FluteVoice {
    fn new(style: &FluteStyle, sample_rate: f32, seed: u64) -> FluteVoice {
        FluteVoice {
            pitch: Phase::default(),
            vibrato: Phase::default(),
            envelope: Fader::new(style.attack, style.release, sample_rate),
            bloom: Fader::new(BLOOM_SECONDS, BLOOM_SECONDS, sample_rate),
            breath: LowPass::at_cutoff(BREATH_CUTOFF, sample_rate),
            noise: Rng::new(seed),
            frequency: 0.0,
            target: 0.0,
            glide: 1.0,
            loudness: 0.0,
            harmonics: [0.0; 2],
            chiff: 0.0,
            delay: 0,
            held: 0,
            bloom_wait: 0,
            is_sounding: false,
        }
    }

    fn start(&mut self, note: &FluteNote, style: &FluteStyle, sample_rate: f32) {
        let color = style.brightness * (DULLEST_SHARE + (1.0 - DULLEST_SHARE) * note.velocity);
        self.vibrato = Phase::starting_at(self.noise.unit());
        self.vibrato.set_step(style.vibrato_rate / sample_rate);
        self.pitch = Phase::default();
        self.envelope.clear();
        self.envelope.open();
        self.bloom.clear();
        self.target = note.frequency;
        self.frequency = if note.scoop {
            note.frequency * SCOOP_RATIO
        } else {
            note.frequency
        };
        self.glide = if note.scoop {
            1.0 - (-SETTLE_TIME_CONSTANTS / (SCOOP_SECONDS * sample_rate)).exp()
        } else {
            1.0
        };
        self.loudness = style.loudness * (SOFTEST_SHARE + (1.0 - SOFTEST_SHARE) * note.velocity);
        self.harmonics = [SECOND_HARMONIC * color, THIRD_HARMONIC * color];
        self.chiff = CHIFF_LOUDNESS;
        self.delay = note.delay;
        self.held = note.length;
        self.bloom_wait = (style.vibrato_delay * sample_rate) as usize;
        self.is_sounding = true;
    }

    fn release(&mut self) {
        if self.is_sounding && self.delay == 0 {
            self.held = 0;
            self.envelope.close();
        }
    }

    fn count_down(&mut self) {
        if self.held > 0 {
            self.held -= 1;
            if self.held == 0 {
                self.envelope.close();
            }
        }
        if self.bloom_wait > 0 {
            self.bloom_wait -= 1;
            if self.bloom_wait == 0 {
                self.bloom.open();
            }
        }
    }

    fn next(&mut self, style: &FluteStyle, sample_rate: f32, chiff_decay: f32) -> f32 {
        if self.delay > 0 {
            self.delay -= 1;
            return 0.0;
        }
        self.count_down();
        let level = self.envelope.next();
        if self.envelope.is_silent() {
            self.is_sounding = false;
            return 0.0;
        }
        let wobble = sine(self.vibrato.advance()) * self.bloom.next();
        self.frequency += (self.target - self.frequency) * self.glide;
        let bent = self.frequency * (1.0 + wobble * style.vibrato_depth);
        self.pitch.set_step(bent / sample_rate);
        let turns = self.pitch.advance();
        let tone = sine(turns)
            + self.harmonics[0] * sine(turns * 2.0)
            + self.harmonics[1] * sine(turns * 3.0);
        let air = self.breath.process(self.noise.unit() * 2.0 - 1.0) * (style.breath + self.chiff);
        self.chiff *= chiff_decay;
        let swell = 1.0 + wobble * style.vibrato_depth * AMPLITUDE_WOBBLE;
        (tone * swell + air) * level * self.loudness
    }
}

pub struct Flute {
    voices: [FluteVoice; VOICES],
    style: FluteStyle,
    chiff_decay: f32,
    sample_rate: f32,
}

impl Flute {
    pub fn new(style: FluteStyle, sample_rate: f32, seed: u64) -> Flute {
        Flute {
            voices: std::array::from_fn(|index| {
                FluteVoice::new(&style, sample_rate, seed.wrapping_add(index as u64))
            }),
            chiff_decay: (-1.0 / (CHIFF_DECAY_SECONDS * sample_rate)).exp(),
            style,
            sample_rate,
        }
    }

    pub fn play(&mut self, note: &FluteNote) {
        let index = self.gentlest_voice();
        self.voices.iter_mut().for_each(FluteVoice::release);
        self.voices[index].start(note, &self.style, self.sample_rate);
    }

    pub fn next(&mut self) -> f32 {
        let (style, rate, chiff_decay) = (&self.style, self.sample_rate, self.chiff_decay);
        self.voices
            .iter_mut()
            .filter(|voice| voice.is_sounding)
            .map(|voice| voice.next(style, rate, chiff_decay))
            .sum()
    }

    pub fn silence(&mut self) {
        for voice in &mut self.voices {
            voice.is_sounding = false;
            voice.envelope.clear();
            voice.bloom.clear();
            voice.breath.clear();
        }
    }

    fn gentlest_voice(&self) -> usize {
        self.voices
            .iter()
            .enumerate()
            .min_by(|(_, first), (_, second)| {
                let rank = |voice: &FluteVoice| {
                    if voice.is_sounding {
                        1.0 + voice.envelope.level()
                    } else {
                        0.0
                    }
                };
                rank(first).total_cmp(&rank(second))
            })
            .map_or(0, |(index, _)| index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn style() -> FluteStyle {
        FluteStyle {
            loudness: 0.3,
            brightness: 0.5,
            breath: 0.02,
            attack: 0.07,
            release: 0.12,
            vibrato_depth: 0.006,
            vibrato_rate: 5.2,
            vibrato_delay: 0.25,
        }
    }

    fn note(frequency: f32, length: usize) -> FluteNote {
        FluteNote {
            frequency,
            velocity: 0.8,
            length,
            delay: 0,
            scoop: false,
        }
    }

    fn render(flute: &mut Flute, samples: usize) -> Vec<f32> {
        (0..samples).map(|_| flute.next()).collect()
    }

    fn zero_crossings(samples: &[f32]) -> usize {
        samples
            .windows(2)
            .filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0)
            .count()
    }

    #[test]
    fn a_held_note_sings_at_its_pitch_then_fades_out() {
        let mut flute = Flute::new(style(), RATE, 1);
        flute.play(&note(440.0, 24_000));
        let heard = render(&mut flute, 48_000);
        let steady = &heard[6_000..22_000];
        let cycles = zero_crossings(steady) as f32;
        let measured = cycles / (steady.len() as f32 / RATE);
        assert!((measured - 440.0).abs() < 12.0, "measured {measured}");
        let tail = &heard[heard.len() - 2_000..];
        assert!(tail.iter().all(|sample| sample.abs() < 1.0e-3));
    }

    #[test]
    fn the_note_never_gets_louder_than_its_loudness() {
        let mut flute = Flute::new(style(), RATE, 1);
        flute.play(&note(880.0, 30_000));
        let heard = render(&mut flute, 48_000);
        let peak = heard
            .iter()
            .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
        assert!(peak > 0.1 && peak < 0.5, "peak {peak}");
    }

    #[test]
    fn a_new_note_hands_over_from_the_old_one_without_a_gap() {
        let mut flute = Flute::new(style(), RATE, 1);
        flute.play(&note(440.0, 20_000));
        render(&mut flute, 10_000);
        flute.play(&note(494.0, 20_000));
        let heard = render(&mut flute, 6_000);
        for block in heard.chunks(600) {
            let energy = block.iter().map(|sample| sample * sample).sum::<f32>() / 600.0;
            assert!(energy.sqrt() > 0.02, "block energy {energy}");
        }
    }

    #[test]
    fn a_scooped_note_starts_flat_and_arrives_on_pitch() {
        let mut flute = Flute::new(style(), RATE, 1);
        let mut scooped = note(660.0, 20_000);
        scooped.scoop = true;
        flute.play(&scooped);
        let frequency = |flute: &Flute| {
            flute
                .voices
                .iter()
                .map(|voice| voice.frequency)
                .fold(0.0, f32::max)
        };
        assert!(frequency(&flute) < 660.0 * 0.97);
        render(&mut flute, 12_000);
        assert!((frequency(&flute) - 660.0).abs() < 1.0);
    }

    #[test]
    fn a_delayed_note_waits_in_silence() {
        let mut flute = Flute::new(style(), RATE, 1);
        let mut late = note(440.0, 10_000);
        late.delay = 1_000;
        flute.play(&late);
        let heard = render(&mut flute, 3_000);
        assert!(heard[..1_000].iter().all(|sample| *sample == 0.0));
        assert!(heard[1_000..].iter().any(|sample| sample.abs() > 0.01));
    }
}
