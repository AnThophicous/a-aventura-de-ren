use super::envelope::Fader;
use super::filter::LowPass;
use super::wave::{Phase, sine, triangle};

const VOICES: usize = 12;
const DETUNE_RATIO: f32 = 1.0035;
const CROSSFEED: f32 = 0.35;
const SWELL_RATE: f32 = 0.07;
const SWELL_DEPTH: f32 = 0.12;

pub struct PadStyle {
    pub loudness: f32,
    pub cutoff: f32,
    pub attack: f32,
    pub release: f32,
}

#[derive(Clone, Copy)]
struct PadVoice {
    flat: Phase,
    sharp: Phase,
    fader: Fader,
}

pub struct Pad {
    voices: [PadVoice; VOICES],
    left: LowPass,
    right: LowPass,
    swell: Phase,
    loudness: f32,
    sample_rate: f32,
}

impl Pad {
    pub fn new(style: &PadStyle, sample_rate: f32) -> Pad {
        let voice = PadVoice {
            flat: Phase::default(),
            sharp: Phase::default(),
            fader: Fader::new(style.attack, style.release, sample_rate),
        };
        let mut swell = Phase::default();
        swell.set_step(SWELL_RATE / sample_rate);
        Pad {
            voices: [voice; VOICES],
            left: LowPass::at_cutoff(style.cutoff, sample_rate),
            right: LowPass::at_cutoff(style.cutoff, sample_rate),
            swell,
            loudness: style.loudness,
            sample_rate,
        }
    }

    pub fn change(&mut self, frequencies: &[f32]) {
        self.voices.iter_mut().for_each(|voice| voice.fader.close());
        for frequency in frequencies {
            let index = self.quietest_voice();
            let voice = &mut self.voices[index];
            voice
                .flat
                .set_step(frequency / DETUNE_RATIO / self.sample_rate);
            voice
                .sharp
                .set_step(frequency * DETUNE_RATIO / self.sample_rate);
            voice.fader.clear();
            voice.fader.open();
        }
    }

    pub fn next(&mut self) -> (f32, f32) {
        let (mut left, mut right) = (0.0, 0.0);
        for voice in self
            .voices
            .iter_mut()
            .filter(|voice| !voice.fader.is_silent())
        {
            let gain = voice.fader.next();
            let flat = triangle(voice.flat.advance());
            let sharp = triangle(voice.sharp.advance());
            left += gain * (flat + CROSSFEED * sharp);
            right += gain * (sharp + CROSSFEED * flat);
        }
        let swell = self.loudness * (1.0 + SWELL_DEPTH * sine(self.swell.advance()));
        (
            self.left.process(left) * swell,
            self.right.process(right) * swell,
        )
    }

    pub fn silence(&mut self) {
        self.voices.iter_mut().for_each(|voice| voice.fader.clear());
        self.left.clear();
        self.right.clear();
    }

    fn quietest_voice(&self) -> usize {
        let rank = |voice: &PadVoice| {
            let held_open = if voice.fader.is_open() { 1.0 } else { 0.0 };
            held_open + voice.fader.level()
        };
        self.voices
            .iter()
            .enumerate()
            .min_by(|(_, first), (_, second)| rank(first).total_cmp(&rank(second)))
            .map_or(0, |(index, _)| index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn style() -> PadStyle {
        PadStyle {
            loudness: 0.1,
            cutoff: 1_100.0,
            attack: 0.9,
            release: 1.4,
        }
    }

    fn render(pad: &mut Pad, samples: usize) -> Vec<(f32, f32)> {
        (0..samples).map(|_| pad.next()).collect()
    }

    fn loudness(heard: &[(f32, f32)]) -> f32 {
        let total: f32 = heard
            .iter()
            .map(|(left, right)| left * left + right * right)
            .sum();
        (total / (2.0 * heard.len() as f32)).sqrt()
    }

    #[test]
    fn a_chord_swells_in_slowly() {
        let mut pad = Pad::new(&style(), RATE);
        pad.change(&[196.0, 247.0, 294.0]);
        let heard = render(&mut pad, 96_000);
        let first = loudness(&heard[..4_800]);
        let later = loudness(&heard[60_000..64_800]);
        assert!(first < later * 0.4, "first {first} later {later}");
    }

    #[test]
    fn a_new_chord_lets_the_old_one_fade_away() {
        let mut pad = Pad::new(&style(), RATE);
        pad.change(&[196.0, 247.0, 294.0]);
        render(&mut pad, 96_000);
        pad.change(&[220.0, 262.0, 330.0]);
        let heard = render(&mut pad, 480_000);
        assert!(loudness(&heard[heard.len() - 4_800..]) > 0.005);
        let sounding = pad
            .voices
            .iter()
            .filter(|voice| !voice.fader.is_silent())
            .count();
        assert_eq!(sounding, 3);
    }

    #[test]
    fn silence_clears_every_voice() {
        let mut pad = Pad::new(&style(), RATE);
        pad.change(&[196.0, 247.0]);
        render(&mut pad, 10_000);
        pad.silence();
        let heard = render(&mut pad, 2_000);
        assert!(
            heard
                .iter()
                .all(|(left, right)| left.abs() < 1.0e-3 && right.abs() < 1.0e-3)
        );
    }

    #[test]
    fn more_notes_than_voices_never_panic_or_blow_up() {
        let mut pad = Pad::new(&style(), RATE);
        for round in 0..6 {
            pad.change(&[130.0 + round as f32, 165.0, 196.0, 247.0]);
            let heard = render(&mut pad, 4_000);
            assert!(
                heard
                    .iter()
                    .all(|(left, right)| left.is_finite() && right.is_finite())
            );
        }
    }
}
