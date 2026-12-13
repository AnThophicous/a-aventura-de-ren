use std::fmt;

use super::random::mix;

const DIGITS: usize = 20;
const GROUP_SIZE: usize = 5;
const FNV_OFFSET: u64 = 0xCBF2_9CE4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01B3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seed(u64);

impl Seed {
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    pub fn parse(text: &str) -> Option<Seed> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        Some(Seed(parse_number(text).unwrap_or_else(|| hash_text(text))))
    }

    pub fn stream(self, purpose: &str) -> u64 {
        mix(self.0 ^ hash_text(purpose))
    }
}

fn parse_number(text: &str) -> Option<u64> {
    let mut value: u64 = 0;
    let mut digit_count = 0;
    for character in text.chars().filter(|character| !is_separator(*character)) {
        let digit = character.to_digit(10)?;
        value = value.checked_mul(10)?.checked_add(u64::from(digit))?;
        digit_count += 1;
    }
    (digit_count > 0).then_some(value)
}

fn is_separator(character: char) -> bool {
    matches!(character, ' ' | '-' | '.' | '_')
}

fn hash_text(text: &str) -> u64 {
    text.bytes().fold(FNV_OFFSET, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME)
    })
}

impl fmt::Display for Seed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let digits = format!("{:0width$}", self.0, width = DIGITS);
        for (index, digit) in digits.chars().enumerate() {
            if index > 0 && index % GROUP_SIZE == 0 {
                formatter.write_str("-")?;
            }
            write!(formatter, "{digit}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grouped_digits_are_read_as_a_number() {
        let seed = Seed::parse("12345-67890-12345-67890").unwrap();
        assert_eq!(seed, Seed::new(12_345_678_901_234_567_890));
    }

    #[test]
    fn written_seed_reads_back_identically() {
        let seed = Seed::new(4_821_093_755_122_901);
        assert_eq!(seed.to_string(), "00004-82109-37551-22901");
        assert_eq!(Seed::parse(&seed.to_string()), Some(seed));
    }

    #[test]
    fn words_become_a_stable_seed() {
        assert_eq!(Seed::parse("fazenda do ren"), Seed::parse("fazenda do ren"));
        assert_ne!(Seed::parse("fazenda do ren"), Seed::parse("fazenda da ren"));
    }

    #[test]
    fn blank_text_is_not_a_seed() {
        assert_eq!(Seed::parse("   "), None);
    }

    #[test]
    fn numbers_beyond_sixty_four_bits_are_hashed_instead_of_rejected() {
        assert!(Seed::parse("999999999999999999999999").is_some());
    }

    #[test]
    fn streams_differ_by_purpose() {
        let seed = Seed::new(1);
        assert_ne!(seed.stream("rios"), seed.stream("matas"));
    }
}
