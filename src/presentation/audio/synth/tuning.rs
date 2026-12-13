const CONCERT_A_HERTZ: f32 = 440.0;
const CONCERT_A_PITCH: f32 = 69.0;
const SEMITONES_PER_OCTAVE: f32 = 12.0;

pub fn hertz(pitch: f32) -> f32 {
    CONCERT_A_HERTZ * ((pitch - CONCERT_A_PITCH) / SEMITONES_PER_OCTAVE).exp2()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concert_a_is_four_hundred_forty() {
        assert_eq!(hertz(69.0), 440.0);
    }

    #[test]
    fn middle_c_sits_where_it_should() {
        assert!((hertz(60.0) - 261.6256).abs() < 1.0e-3);
    }

    #[test]
    fn an_octave_doubles_the_frequency() {
        assert!((hertz(81.0) / hertz(69.0) - 2.0).abs() < 1.0e-6);
    }
}
