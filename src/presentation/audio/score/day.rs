use super::arrangement::{Ambience, Band, Guitar, Harmony, Lead, Levels, Section, Song, harmony};
use super::chord::{
    DOMINANT, FLAT_SEVENTH, MEDIANT, Quality, SUBDOMINANT, SUBMEDIANT, SUPERTONIC, TONIC, chord,
};
use super::pattern::{Groove, Pattern, Voice, hit, shake};
use super::pitch::{Key, Step, flat, note};
use super::time::{DOTTED_QUARTER, EIGHTH, QUARTER};

const PICKING: Pattern = &[
    hit(0, Voice::Bass, 0.85),
    hit(6, Voice::Upper(0), 0.5),
    hit(12, Voice::Upper(1), 0.55),
    hit(18, Voice::Alternate, 0.7),
    hit(24, Voice::Upper(1), 0.5),
    hit(30, Voice::Upper(2), 0.55),
];

const STRUMMED: Pattern = &[
    hit(0, Voice::Bass, 0.85),
    hit(12, Voice::Strum, 0.5),
    hit(18, Voice::Alternate, 0.7),
    hit(30, Voice::Strum, 0.45),
];

const SKIPPING: Groove = &[
    shake(0, 0.3),
    shake(6, 0.15),
    shake(12, 0.2),
    shake(18, 0.3),
    shake(24, 0.15),
    shake(30, 0.2),
];

const SUNNY_FIELD: &[Harmony] = &[
    harmony(chord(TONIC, Quality::Major9), 36),
    harmony(chord(SUBDOMINANT, Quality::Major7), 36),
    harmony(chord(TONIC, Quality::Add9).over(MEDIANT), 36),
    harmony(chord(SUPERTONIC, Quality::Minor7), 18),
    harmony(chord(DOMINANT, Quality::Suspended), 18),
    harmony(chord(SUBMEDIANT, Quality::Minor7), 36),
    harmony(chord(SUBDOMINANT, Quality::Major9), 36),
    harmony(chord(TONIC, Quality::Add9).over(DOMINANT), 36),
    harmony(chord(DOMINANT, Quality::Suspended), 18),
    harmony(chord(DOMINANT, Quality::Dominant7), 18),
];

const OVER_THE_HILL: &[Harmony] = &[
    harmony(chord(SUBDOMINANT, Quality::Major9), 36),
    harmony(chord(TONIC, Quality::Add9).over(MEDIANT), 36),
    harmony(chord(SUPERTONIC, Quality::Minor7), 36),
    harmony(chord(DOMINANT, Quality::Suspended), 36),
    harmony(chord(SUBMEDIANT, Quality::Minor7), 36),
    harmony(chord(FLAT_SEVENTH, Quality::Add9), 36),
    harmony(chord(SUBDOMINANT, Quality::Major9), 36),
    harmony(chord(DOMINANT, Quality::Suspended), 18),
    harmony(chord(DOMINANT, Quality::Dominant7), 18),
];

const CANTIGA: &[Step] = &[
    note(0, EIGHTH),
    note(2, EIGHTH),
    note(4, EIGHTH),
    note(4, DOTTED_QUARTER),
    note(3, QUARTER),
    note(2, EIGHTH),
    note(1, QUARTER),
    note(0, EIGHTH),
    note(0, EIGHTH),
    note(2, EIGHTH),
    note(4, EIGHTH),
    note(2, DOTTED_QUARTER),
    note(1, EIGHTH),
    note(3, EIGHTH),
    note(5, EIGHTH),
    note(4, DOTTED_QUARTER),
    note(2, EIGHTH),
    note(5, EIGHTH),
    note(7, EIGHTH),
    note(6, DOTTED_QUARTER),
    note(5, DOTTED_QUARTER),
    note(4, QUARTER),
    note(3, EIGHTH),
    note(2, EIGHTH),
    note(4, EIGHTH),
    note(2, EIGHTH),
    note(1, DOTTED_QUARTER),
    note(1, QUARTER),
    note(0, EIGHTH),
    note(-1, DOTTED_QUARTER),
];

const CANTIGA_ANSWERED: &[Step] = &[
    note(0, EIGHTH),
    note(2, EIGHTH),
    note(4, EIGHTH),
    note(4, DOTTED_QUARTER),
    note(5, QUARTER),
    note(4, EIGHTH),
    note(3, QUARTER),
    note(2, EIGHTH),
    note(0, EIGHTH),
    note(2, EIGHTH),
    note(4, EIGHTH),
    note(2, DOTTED_QUARTER),
    note(1, EIGHTH),
    note(3, EIGHTH),
    note(5, EIGHTH),
    note(7, DOTTED_QUARTER),
    note(2, EIGHTH),
    note(5, EIGHTH),
    note(7, EIGHTH),
    note(7, DOTTED_QUARTER),
    note(5, DOTTED_QUARTER),
    note(3, QUARTER),
    note(4, EIGHTH),
    note(2, EIGHTH),
    note(4, EIGHTH),
    note(2, EIGHTH),
    note(1, DOTTED_QUARTER),
    note(1, QUARTER),
    note(0, EIGHTH),
    note(-1, DOTTED_QUARTER),
];

const BEYOND_THE_FENCE: &[Step] = &[
    note(5, QUARTER),
    note(7, EIGHTH),
    note(5, QUARTER),
    note(4, EIGHTH),
    note(4, DOTTED_QUARTER),
    note(2, QUARTER),
    note(0, EIGHTH),
    note(1, EIGHTH),
    note(3, EIGHTH),
    note(5, EIGHTH),
    note(7, DOTTED_QUARTER),
    note(4, DOTTED_QUARTER),
    note(3, QUARTER),
    note(1, EIGHTH),
    note(2, EIGHTH),
    note(5, EIGHTH),
    note(7, EIGHTH),
    note(4, DOTTED_QUARTER),
    note(3, DOTTED_QUARTER),
    note(1, QUARTER),
    flat(-1, EIGHTH),
    note(2, EIGHTH),
    note(5, EIGHTH),
    note(7, EIGHTH),
    note(5, DOTTED_QUARTER),
    note(4, QUARTER),
    note(3, EIGHTH),
    note(-1, DOTTED_QUARTER),
];

const MORNING: Section = Section {
    harmony: SUNNY_FIELD,
    melody: CANTIGA,
    patterns: &[PICKING, STRUMMED],
    groove: Some(SKIPPING),
    intensity: 1.0,
    doubled_melody: false,
};

const NOON: Section = Section {
    melody: CANTIGA_ANSWERED,
    intensity: 1.05,
    doubled_melody: true,
    ..MORNING
};

const AFTERNOON: Section = Section {
    harmony: OVER_THE_HILL,
    melody: BEYOND_THE_FENCE,
    patterns: &[STRUMMED, PICKING],
    intensity: 1.1,
    ..MORNING
};

pub static SONG: Song = Song {
    key: Key::new(74),
    tempo: 84,
    bar_ticks: 36,
    band: Band {
        guitar: Guitar::Viola,
        lead: Lead::Whistle,
        ambience: Some(Ambience::Birds),
        levels: Levels {
            guitar: 0.9,
            lead: 1.0,
            pad: 0.6,
            shaker: 0.8,
            ambience: 0.35,
        },
        space: 0.8,
        ornaments: 0.25,
    },
    opening: None,
    form: &[&[&MORNING], &[&NOON], &[&AFTERNOON], &[&MORNING, &NOON]],
};
