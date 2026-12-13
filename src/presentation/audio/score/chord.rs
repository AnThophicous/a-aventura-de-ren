use super::pitch::Key;

pub const UPPER_VOICES: usize = 4;
pub const PAD_NOTES: usize = 4;

pub const TONIC: u8 = 0;
pub const SUPERTONIC: u8 = 2;
pub const MEDIANT: u8 = 4;
pub const SUBDOMINANT: u8 = 5;
pub const DOMINANT: u8 = 7;
pub const SUBMEDIANT: u8 = 9;
pub const FLAT_SEVENTH: u8 = 10;
pub const LEADING_TONE: u8 = 11;

const SEMITONES_PER_OCTAVE: u8 = 12;
const BASS_FLOOR: u8 = 40;
const PAD_FLOOR: u8 = 48;
const UPPER_START_ABOVE_BASS: u8 = 5;
const UPPER_MIN_SPACING: u8 = 2;
const FIFTH: u8 = 7;

#[derive(Clone, Copy)]
pub enum Quality {
    Major6,
    Major7,
    Major9,
    Add9,
    Minor7,
    Minor9,
    Dominant7,
    Suspended,
}

impl Quality {
    fn tones(self) -> &'static [u8] {
        match self {
            Quality::Major6 => &[0, 4, 7, 9],
            Quality::Major7 => &[0, 4, 7, 11],
            Quality::Major9 => &[0, 4, 7, 11, 14],
            Quality::Add9 => &[0, 4, 7, 14],
            Quality::Minor7 => &[0, 3, 7, 10],
            Quality::Minor9 => &[0, 3, 7, 10, 14],
            Quality::Dominant7 => &[0, 4, 7, 10],
            Quality::Suspended => &[0, 5, 7, 10],
        }
    }
}

#[derive(Clone, Copy)]
pub struct Chord {
    root: u8,
    quality: Quality,
    bass: u8,
}

pub const fn chord(root: u8, quality: Quality) -> Chord {
    Chord {
        root,
        quality,
        bass: root,
    }
}

impl Chord {
    pub const fn over(self, bass: u8) -> Chord {
        Chord { bass, ..self }
    }

    pub fn voicing(self, key: Key) -> Voicing {
        let root_class = (key.tonic_class() + self.root) % SEMITONES_PER_OCTAVE;
        let bass_class = (key.tonic_class() + self.bass) % SEMITONES_PER_OCTAVE;
        let tones = self.quality.tones();
        let classes: Vec<u8> = tones
            .iter()
            .map(|tone| (root_class + tone) % SEMITONES_PER_OCTAVE)
            .collect();
        let bass = lowest_with_class(BASS_FLOOR, bass_class);
        let mut upper = [0.0; UPPER_VOICES];
        let mut search_from = bass + UPPER_START_ABOVE_BASS;
        for slot in &mut upper {
            let found = (search_from..).find(|pitch| {
                let class = pitch % SEMITONES_PER_OCTAVE;
                class != bass_class && classes.contains(&class)
            });
            let pitch = found.unwrap_or(search_from);
            *slot = f32::from(pitch);
            search_from = pitch + UPPER_MIN_SPACING;
        }
        let pad_root = lowest_with_class(PAD_FLOOR, root_class);
        let pad = std::array::from_fn(|index| f32::from(pad_root + tones[index]));
        Voicing {
            bass: f32::from(bass),
            alternate: f32::from(if self.bass == self.root {
                bass + FIFTH
            } else {
                bass
            }),
            upper,
            pad,
        }
    }
}

fn lowest_with_class(floor: u8, class: u8) -> u8 {
    let offset =
        (class + SEMITONES_PER_OCTAVE - floor % SEMITONES_PER_OCTAVE) % SEMITONES_PER_OCTAVE;
    floor + offset
}

#[derive(Clone, Copy, Default)]
pub struct Voicing {
    pub bass: f32,
    pub alternate: f32,
    pub upper: [f32; UPPER_VOICES],
    pub pad: [f32; PAD_NOTES],
}

#[cfg(test)]
mod tests {
    use super::*;

    const G_MAJOR: Key = Key::new(67);

    fn classes(pitches: &[f32]) -> Vec<u8> {
        pitches.iter().map(|pitch| *pitch as u8 % 12).collect()
    }

    #[test]
    fn lowest_with_class_finds_the_nearest_pitch_at_or_above_the_floor() {
        assert_eq!(lowest_with_class(40, 4), 40);
        assert_eq!(lowest_with_class(40, 7), 43);
        assert_eq!(lowest_with_class(40, 2), 50);
        assert_eq!(lowest_with_class(48, 0), 48);
    }

    #[test]
    fn g_major_nine_sits_on_g_with_chord_tones_above() {
        let voicing = chord(TONIC, Quality::Major9).voicing(G_MAJOR);
        assert_eq!(voicing.bass, 43.0);
        assert_eq!(voicing.alternate, 50.0);
        assert_eq!(voicing.upper, [50.0, 54.0, 57.0, 59.0]);
    }

    #[test]
    fn every_upper_voice_belongs_to_the_chord_and_rises() {
        let qualities = [
            Quality::Major6,
            Quality::Major7,
            Quality::Major9,
            Quality::Add9,
            Quality::Minor7,
            Quality::Minor9,
            Quality::Dominant7,
            Quality::Suspended,
        ];
        for root in [
            TONIC,
            SUPERTONIC,
            MEDIANT,
            SUBDOMINANT,
            DOMINANT,
            SUBMEDIANT,
            FLAT_SEVENTH,
        ] {
            for quality in qualities {
                let voicing = chord(root, quality).voicing(G_MAJOR);
                let root_class = (G_MAJOR.tonic_class() + root) % 12;
                let allowed: Vec<u8> = quality
                    .tones()
                    .iter()
                    .map(|tone| (root_class + tone) % 12)
                    .collect();
                assert!(
                    classes(&voicing.upper)
                        .iter()
                        .all(|class| allowed.contains(class))
                );
                assert!(
                    voicing
                        .upper
                        .windows(2)
                        .all(|pair| pair[1] - pair[0] >= 2.0)
                );
                assert!(voicing.upper[0] > voicing.bass);
                assert!(
                    classes(&voicing.upper)
                        .iter()
                        .all(|class| *class != voicing.bass as u8 % 12)
                );
            }
        }
    }

    #[test]
    fn a_slash_chord_puts_its_own_note_in_the_bass_and_keeps_the_rest() {
        let voicing = chord(DOMINANT, Quality::Add9)
            .over(LEADING_TONE)
            .voicing(G_MAJOR);
        assert_eq!(voicing.bass % 12.0, 6.0);
        assert_eq!(voicing.alternate, voicing.bass);
        let pad_classes = classes(&voicing.pad);
        assert!(pad_classes.contains(&2));
    }

    #[test]
    fn the_pad_stacks_the_chord_upward_from_its_root() {
        let voicing = chord(SUBMEDIANT, Quality::Minor7).voicing(G_MAJOR);
        assert_eq!(voicing.pad, [52.0, 55.0, 59.0, 62.0]);
    }

    #[test]
    fn every_quality_has_enough_tones_to_fill_the_pad() {
        let qualities = [
            Quality::Major6,
            Quality::Major7,
            Quality::Major9,
            Quality::Add9,
            Quality::Minor7,
            Quality::Minor9,
            Quality::Dominant7,
            Quality::Suspended,
        ];
        assert!(
            qualities
                .iter()
                .all(|quality| quality.tones().len() >= PAD_NOTES)
        );
        assert!(
            qualities
                .iter()
                .all(|quality| quality.tones().windows(2).all(|pair| pair[0] < pair[1]))
        );
    }
}
