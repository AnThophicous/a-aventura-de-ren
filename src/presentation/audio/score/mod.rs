pub mod arrangement;
pub mod chord;
pub mod day;
pub mod night;
pub mod pattern;
pub mod pitch;
pub mod time;
pub mod title;

#[cfg(test)]
mod tests {
    use super::arrangement::{Section, Song};
    use super::pitch::Step;
    use super::{day, night, title};

    fn songs() -> [&'static Song; 3] {
        [&title::SONG, &day::SONG, &night::SONG]
    }

    fn sections(song: &'static Song) -> Vec<&'static Section> {
        let opening = song.opening.into_iter();
        let slots = song.form.iter().flat_map(|slot| slot.iter().copied());
        opening.chain(slots).collect()
    }

    fn melody_ticks(section: &Section) -> u32 {
        section
            .melody
            .iter()
            .map(|step| match step {
                Step::Note { ticks, .. } | Step::Rest { ticks } => u32::from(*ticks),
            })
            .sum()
    }

    #[test]
    fn every_melody_lasts_exactly_as_long_as_its_harmony() {
        for song in songs() {
            for section in sections(song) {
                assert_eq!(melody_ticks(section), section.ticks());
            }
        }
    }

    #[test]
    fn every_section_is_a_whole_number_of_bars() {
        for song in songs() {
            for section in sections(song) {
                assert_eq!(section.ticks() % u32::from(song.bar_ticks), 0);
                assert!(section.ticks() > 0);
            }
        }
    }

    #[test]
    fn no_chord_or_note_has_zero_length() {
        for song in songs() {
            for section in sections(song) {
                assert!(section.harmony.iter().all(|harmony| harmony.ticks > 0));
                assert!(section.melody.iter().all(|step| match step {
                    Step::Note { ticks, .. } | Step::Rest { ticks } => *ticks > 0,
                }));
            }
        }
    }

    #[test]
    fn every_slot_offers_a_section_and_every_section_has_a_pattern_to_draw() {
        for song in songs() {
            assert!(!song.form.is_empty());
            assert!(song.form.iter().all(|slot| !slot.is_empty()));
            for section in sections(song) {
                assert!(!section.patterns.is_empty());
            }
        }
    }

    #[test]
    fn every_hit_and_shake_falls_inside_its_bar() {
        for song in songs() {
            for section in sections(song) {
                let hits = section
                    .patterns
                    .iter()
                    .flat_map(|pattern| pattern.iter().map(|hit| hit.tick));
                let shakes = section.groove.into_iter().flatten().map(|shake| shake.tick);
                assert!(hits.chain(shakes).all(|tick| tick < song.bar_ticks));
            }
        }
    }

    #[test]
    fn every_tempo_is_slow_and_comfortable() {
        for song in songs() {
            assert!((66..=88).contains(&song.tempo), "tempo {}", song.tempo);
        }
    }

    #[test]
    fn the_hymn_keeps_its_twelve_bars_of_six_eight() {
        let hymn = night::SONG.form[1][0];
        assert_eq!(hymn.ticks(), 12 * 36);
    }
}
