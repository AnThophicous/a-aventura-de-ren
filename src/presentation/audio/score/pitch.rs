const MAJOR_SCALE: [i16; 7] = [0, 2, 4, 5, 7, 9, 11];
const DEGREES_PER_OCTAVE: i16 = 7;
const SEMITONES_PER_OCTAVE: i16 = 12;

#[derive(Clone, Copy)]
pub struct Key {
    tonic: u8,
}

impl Key {
    pub const fn new(tonic: u8) -> Key {
        Key { tonic }
    }

    pub fn tonic_class(self) -> u8 {
        self.tonic % SEMITONES_PER_OCTAVE as u8
    }

    pub fn pitch_of(self, pitch: Pitch) -> f32 {
        let degree = i16::from(pitch.degree);
        let octave = degree.div_euclid(DEGREES_PER_OCTAVE);
        let position = degree.rem_euclid(DEGREES_PER_OCTAVE) as usize;
        let semitones =
            octave * SEMITONES_PER_OCTAVE + MAJOR_SCALE[position] + i16::from(pitch.alteration);
        f32::from(i16::from(self.tonic) + semitones)
    }
}

#[derive(Clone, Copy)]
pub struct Pitch {
    degree: i8,
    alteration: i8,
}

impl Pitch {
    pub fn above(self) -> Pitch {
        Pitch {
            degree: self.degree + 1,
            alteration: 0,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Step {
    Note { pitch: Pitch, ticks: u16 },
    Rest { ticks: u16 },
}

pub const fn note(degree: i8, ticks: u16) -> Step {
    Step::Note {
        pitch: Pitch {
            degree,
            alteration: 0,
        },
        ticks,
    }
}

pub const fn flat(degree: i8, ticks: u16) -> Step {
    Step::Note {
        pitch: Pitch {
            degree,
            alteration: -1,
        },
        ticks,
    }
}

pub const fn rest(ticks: u16) -> Step {
    Step::Rest { ticks }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pitch(step: Step) -> Pitch {
        match step {
            Step::Note { pitch, .. } => pitch,
            Step::Rest { .. } => Pitch {
                degree: 0,
                alteration: 0,
            },
        }
    }

    #[test]
    fn the_first_degree_is_the_tonic_itself() {
        let key = Key::new(67);
        assert_eq!(key.pitch_of(pitch(note(0, 12))), 67.0);
    }

    #[test]
    fn degrees_follow_the_major_scale_upward() {
        let key = Key::new(67);
        let ascending: Vec<f32> = (0..8)
            .map(|degree| key.pitch_of(pitch(note(degree, 12))))
            .collect();
        assert_eq!(
            ascending,
            vec![67.0, 69.0, 71.0, 72.0, 74.0, 76.0, 78.0, 79.0]
        );
    }

    #[test]
    fn degrees_below_the_tonic_wrap_into_the_octave_underneath() {
        let key = Key::new(67);
        assert_eq!(key.pitch_of(pitch(note(-1, 12))), 66.0);
        assert_eq!(key.pitch_of(pitch(note(-7, 12))), 55.0);
        assert_eq!(key.pitch_of(pitch(note(-3, 12))), 62.0);
    }

    #[test]
    fn the_neighbour_above_is_the_next_degree_of_the_scale() {
        let key = Key::new(67);
        let neighbour = pitch(note(5, 12)).above();
        assert_eq!(key.pitch_of(neighbour), 78.0);
    }

    #[test]
    fn the_tonic_class_ignores_the_octave() {
        assert_eq!(Key::new(67).tonic_class(), 7);
        assert_eq!(Key::new(62).tonic_class(), 2);
    }
}
