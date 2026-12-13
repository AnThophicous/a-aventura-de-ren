use super::arrangement::{Band, Guitar, Harmony, Lead, Levels, Section, Song, harmony};
use super::chord::{
    DOMINANT, FLAT_SEVENTH, LEADING_TONE, MEDIANT, Quality, SUBDOMINANT, SUBMEDIANT, SUPERTONIC,
    TONIC, chord,
};
use super::pattern::{Groove, Pattern, Voice, hit, shake};
use super::pitch::{Key, Step, flat, note, rest};
use super::time::{DOTTED_QUARTER, EIGHTH, HALF, QUARTER};

const ROLLING: Pattern = &[
    hit(0, Voice::Bass, 0.9),
    hit(6, Voice::Upper(0), 0.5),
    hit(12, Voice::Upper(1), 0.58),
    hit(18, Voice::Upper(2), 0.5),
    hit(24, Voice::Alternate, 0.65),
    hit(30, Voice::Upper(2), 0.5),
    hit(36, Voice::Upper(1), 0.55),
    hit(42, Voice::Upper(0), 0.45),
];

const LIFTING: Pattern = &[
    hit(0, Voice::Bass, 0.9),
    hit(6, Voice::Upper(1), 0.5),
    hit(12, Voice::Upper(2), 0.55),
    hit(18, Voice::Upper(3), 0.5),
    hit(24, Voice::Alternate, 0.6),
    hit(30, Voice::Upper(1), 0.5),
    hit(36, Voice::Upper(2), 0.52),
    hit(42, Voice::Upper(1), 0.45),
];

const SLOW: Pattern = &[
    hit(0, Voice::Bass, 0.8),
    hit(12, Voice::Upper(0), 0.5),
    hit(24, Voice::Upper(1), 0.5),
    hit(36, Voice::Upper(2), 0.45),
];

const CAXIXI: Groove = &[
    shake(12, 0.22),
    shake(18, 0.12),
    shake(36, 0.22),
    shake(42, 0.12),
];

const WARM_OPENING: &[Harmony] = &[
    harmony(chord(TONIC, Quality::Major9), 48),
    harmony(chord(DOMINANT, Quality::Add9).over(LEADING_TONE), 48),
    harmony(chord(SUBMEDIANT, Quality::Minor7), 48),
    harmony(chord(TONIC, Quality::Major7).over(DOMINANT), 48),
];

const DESCENDING_BASS: &[Harmony] = &[
    harmony(chord(TONIC, Quality::Major9), 48),
    harmony(chord(DOMINANT, Quality::Add9).over(LEADING_TONE), 48),
    harmony(chord(SUBMEDIANT, Quality::Minor7), 48),
    harmony(chord(TONIC, Quality::Major7).over(DOMINANT), 48),
    harmony(chord(SUBDOMINANT, Quality::Major9), 48),
    harmony(chord(TONIC, Quality::Major7).over(MEDIANT), 48),
    harmony(chord(SUPERTONIC, Quality::Minor7), 48),
    harmony(chord(DOMINANT, Quality::Suspended), 24),
    harmony(chord(DOMINANT, Quality::Dominant7), 24),
];

const WANDERING: &[Harmony] = &[
    harmony(chord(SUBDOMINANT, Quality::Major9), 48),
    harmony(chord(MEDIANT, Quality::Minor7), 48),
    harmony(chord(SUBMEDIANT, Quality::Minor9), 48),
    harmony(chord(SUPERTONIC, Quality::Minor7), 24),
    harmony(chord(DOMINANT, Quality::Suspended), 24),
    harmony(chord(TONIC, Quality::Major9), 48),
    harmony(chord(FLAT_SEVENTH, Quality::Major7), 48),
    harmony(chord(SUBDOMINANT, Quality::Major9), 48),
    harmony(chord(DOMINANT, Quality::Suspended), 24),
    harmony(chord(DOMINANT, Quality::Dominant7), 24),
];

const SONG_OF_REN: &[Step] = &[
    note(4, DOTTED_QUARTER),
    note(2, EIGHTH),
    note(4, QUARTER),
    note(7, QUARTER),
    note(6, DOTTED_QUARTER),
    note(5, EIGHTH),
    note(4, HALF),
    note(2, QUARTER),
    note(4, EIGHTH),
    note(5, EIGHTH),
    note(7, HALF),
    note(6, QUARTER),
    note(5, EIGHTH),
    note(4, EIGHTH),
    note(2, HALF),
    note(5, DOTTED_QUARTER),
    note(4, EIGHTH),
    note(3, QUARTER),
    note(5, QUARTER),
    note(7, DOTTED_QUARTER),
    note(6, EIGHTH),
    note(5, QUARTER),
    note(4, QUARTER),
    note(3, EIGHTH),
    note(5, EIGHTH),
    note(7, QUARTER),
    note(8, HALF),
    note(8, DOTTED_QUARTER),
    note(7, EIGHTH),
    note(6, QUARTER),
    note(4, QUARTER),
];

const SONG_OF_REN_EMBROIDERED: &[Step] = &[
    note(4, DOTTED_QUARTER),
    note(2, EIGHTH),
    note(4, EIGHTH),
    note(5, EIGHTH),
    note(7, QUARTER),
    note(6, DOTTED_QUARTER),
    note(7, EIGHTH),
    note(6, EIGHTH),
    note(5, EIGHTH),
    note(4, QUARTER),
    note(2, QUARTER),
    note(4, EIGHTH),
    note(5, EIGHTH),
    note(7, QUARTER),
    note(9, QUARTER),
    note(8, QUARTER),
    note(7, EIGHTH),
    note(6, EIGHTH),
    note(5, QUARTER),
    note(4, QUARTER),
    note(5, DOTTED_QUARTER),
    note(6, EIGHTH),
    note(7, QUARTER),
    note(5, QUARTER),
    note(7, QUARTER),
    note(6, EIGHTH),
    note(7, EIGHTH),
    note(9, HALF),
    note(8, DOTTED_QUARTER),
    note(7, EIGHTH),
    note(5, QUARTER),
    note(3, QUARTER),
    note(7, HALF),
    note(6, QUARTER),
    note(4, QUARTER),
];

const BRIDGE: &[Step] = &[
    note(5, QUARTER),
    note(7, QUARTER),
    note(9, DOTTED_QUARTER),
    note(8, EIGHTH),
    note(7, QUARTER),
    note(6, QUARTER),
    note(4, HALF),
    note(2, QUARTER),
    note(5, QUARTER),
    note(6, QUARTER),
    note(7, QUARTER),
    note(10, QUARTER),
    note(9, QUARTER),
    note(8, HALF),
    note(9, DOTTED_QUARTER),
    note(8, EIGHTH),
    note(7, QUARTER),
    note(4, QUARTER),
    note(8, DOTTED_QUARTER),
    note(7, EIGHTH),
    flat(6, QUARTER),
    note(5, QUARTER),
    note(5, DOTTED_QUARTER),
    note(4, EIGHTH),
    note(3, QUARTER),
    note(4, QUARTER),
    note(4, QUARTER),
    note(7, QUARTER),
    note(6, HALF),
];

const OPENING: Section = Section {
    harmony: WARM_OPENING,
    melody: &[rest(192)],
    patterns: &[SLOW],
    groove: None,
    intensity: 0.85,
    doubled_melody: false,
};

const FIRST_VERSE: Section = Section {
    harmony: DESCENDING_BASS,
    melody: SONG_OF_REN,
    patterns: &[ROLLING, LIFTING],
    groove: None,
    intensity: 1.0,
    doubled_melody: false,
};

const SECOND_VERSE: Section = Section {
    melody: SONG_OF_REN_EMBROIDERED,
    groove: Some(CAXIXI),
    intensity: 1.05,
    ..FIRST_VERSE
};

const WIDE_OPEN_SKY: Section = Section {
    harmony: WANDERING,
    melody: BRIDGE,
    patterns: &[LIFTING, ROLLING],
    groove: Some(CAXIXI),
    intensity: 1.1,
    doubled_melody: true,
};

pub static SONG: Song = Song {
    key: Key::new(67),
    tempo: 72,
    bar_ticks: 48,
    band: Band {
        guitar: Guitar::Nylon,
        lead: Lead::Flute,
        ambience: None,
        levels: Levels {
            guitar: 0.9,
            lead: 0.9,
            pad: 0.9,
            shaker: 0.65,
            ambience: 0.0,
        },
        space: 1.0,
        ornaments: 0.3,
    },
    opening: Some(&OPENING),
    form: &[
        &[&FIRST_VERSE],
        &[&SECOND_VERSE],
        &[&WIDE_OPEN_SKY],
        &[&FIRST_VERSE, &SECOND_VERSE],
    ],
};
