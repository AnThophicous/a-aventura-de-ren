use super::arrangement::{Ambience, Band, Guitar, Harmony, Lead, Levels, Section, Song, harmony};
use super::chord::{DOMINANT, MEDIANT, Quality, SUBDOMINANT, SUBMEDIANT, SUPERTONIC, TONIC, chord};
use super::pattern::{Pattern, Voice, hit};
use super::pitch::{Key, Step, note, rest};
use super::time::{DOTTED_EIGHTH, DOTTED_HALF, DOTTED_QUARTER, EIGHTH, QUARTER, SIXTEENTH};

const CRADLE: Pattern = &[
    hit(0, Voice::Bass, 0.7),
    hit(6, Voice::Upper(0), 0.4),
    hit(12, Voice::Upper(1), 0.45),
    hit(18, Voice::Alternate, 0.5),
    hit(24, Voice::Upper(1), 0.4),
    hit(30, Voice::Upper(0), 0.35),
];

const DROWSY: Pattern = &[hit(0, Voice::Bass, 0.65), hit(18, Voice::Upper(1), 0.4)];

const LULLABY_CHORDS: &[Harmony] = &[
    harmony(chord(TONIC, Quality::Major7), 36),
    harmony(chord(SUBMEDIANT, Quality::Minor7), 36),
    harmony(chord(SUBDOMINANT, Quality::Major7), 36),
    harmony(chord(DOMINANT, Quality::Suspended), 18),
    harmony(chord(DOMINANT, Quality::Dominant7), 18),
    harmony(chord(TONIC, Quality::Major7), 36),
    harmony(chord(MEDIANT, Quality::Minor7), 36),
    harmony(chord(SUPERTONIC, Quality::Minor7), 18),
    harmony(chord(DOMINANT, Quality::Dominant7), 18),
    harmony(chord(TONIC, Quality::Major9), 36),
];

const HYMN_CHORDS: &[Harmony] = &[
    harmony(chord(TONIC, Quality::Major6), 36),
    harmony(chord(SUBMEDIANT, Quality::Minor7).over(TONIC), 36),
    harmony(chord(DOMINANT, Quality::Dominant7), 36),
    harmony(chord(TONIC, Quality::Major7), 36),
    harmony(chord(SUBDOMINANT, Quality::Major9), 36),
    harmony(chord(TONIC, Quality::Major6), 36),
    harmony(chord(SUPERTONIC, Quality::Minor7), 36),
    harmony(chord(TONIC, Quality::Major6), 36),
    harmony(chord(DOMINANT, Quality::Dominant7), 36),
    harmony(chord(TONIC, Quality::Major7), 36),
    harmony(chord(DOMINANT, Quality::Suspended), 36),
    harmony(chord(TONIC, Quality::Major9), 36),
];

const SLEEP_SONG: &[Step] = &[
    note(2, DOTTED_QUARTER),
    note(1, QUARTER),
    note(0, EIGHTH),
    note(0, QUARTER),
    note(-1, EIGHTH),
    note(-2, DOTTED_QUARTER),
    note(-2, QUARTER),
    note(0, EIGHTH),
    note(2, DOTTED_QUARTER),
    note(1, QUARTER),
    note(0, EIGHTH),
    note(-1, DOTTED_QUARTER),
    note(0, QUARTER),
    note(1, EIGHTH),
    note(2, QUARTER),
    note(4, EIGHTH),
    note(4, DOTTED_QUARTER),
    note(2, QUARTER),
    note(1, EIGHTH),
    note(3, QUARTER),
    note(2, EIGHTH),
    note(1, DOTTED_QUARTER),
    note(0, EIGHTH),
    note(-3, EIGHTH),
    note(-5, EIGHTH),
    note(-7, DOTTED_QUARTER),
];

const SILENT_NIGHT: &[Step] = &[
    note(-3, DOTTED_EIGHTH),
    note(-2, SIXTEENTH),
    note(-3, EIGHTH),
    note(-5, DOTTED_QUARTER),
    note(-3, DOTTED_EIGHTH),
    note(-2, SIXTEENTH),
    note(-3, EIGHTH),
    note(-5, DOTTED_QUARTER),
    note(1, QUARTER),
    note(1, EIGHTH),
    note(-1, DOTTED_QUARTER),
    note(0, QUARTER),
    note(0, EIGHTH),
    note(-3, DOTTED_QUARTER),
    note(-2, QUARTER),
    note(-2, EIGHTH),
    note(0, DOTTED_EIGHTH),
    note(-1, SIXTEENTH),
    note(-2, EIGHTH),
    note(-3, DOTTED_EIGHTH),
    note(-2, SIXTEENTH),
    note(-3, EIGHTH),
    note(-5, DOTTED_QUARTER),
    note(-2, QUARTER),
    note(-2, EIGHTH),
    note(0, DOTTED_EIGHTH),
    note(-1, SIXTEENTH),
    note(-2, EIGHTH),
    note(-3, DOTTED_EIGHTH),
    note(-2, SIXTEENTH),
    note(-3, EIGHTH),
    note(-5, DOTTED_QUARTER),
    note(1, QUARTER),
    note(1, EIGHTH),
    note(3, DOTTED_EIGHTH),
    note(1, SIXTEENTH),
    note(-1, EIGHTH),
    note(0, DOTTED_QUARTER),
    note(2, DOTTED_QUARTER),
    note(0, DOTTED_EIGHTH),
    note(-3, SIXTEENTH),
    note(-5, EIGHTH),
    note(-3, DOTTED_EIGHTH),
    note(-4, SIXTEENTH),
    note(-6, EIGHTH),
    note(-7, DOTTED_HALF),
];

const OPENING: Section = Section {
    harmony: &[
        harmony(chord(TONIC, Quality::Major7), 36),
        harmony(chord(SUBMEDIANT, Quality::Minor7), 36),
    ],
    melody: &[rest(72)],
    patterns: &[DROWSY],
    groove: None,
    intensity: 0.8,
    doubled_melody: false,
};

const LULLABY: Section = Section {
    harmony: LULLABY_CHORDS,
    melody: SLEEP_SONG,
    patterns: &[CRADLE, DROWSY],
    groove: None,
    intensity: 0.9,
    doubled_melody: false,
};

const LULLABY_HUMMED: Section = Section {
    melody: &[rest(288)],
    intensity: 0.8,
    ..LULLABY
};

const HYMN: Section = Section {
    harmony: HYMN_CHORDS,
    melody: SILENT_NIGHT,
    patterns: &[CRADLE],
    groove: None,
    intensity: 0.9,
    doubled_melody: false,
};

pub static SONG: Song = Song {
    key: Key::new(79),
    tempo: 66,
    bar_ticks: 36,
    band: Band {
        guitar: Guitar::Nylon,
        lead: Lead::MusicBox,
        ambience: Some(Ambience::Crickets),
        levels: Levels {
            guitar: 0.7,
            lead: 1.3,
            pad: 1.3,
            shaker: 0.0,
            ambience: 0.3,
        },
        space: 1.3,
        ornaments: 0.0,
    },
    opening: Some(&OPENING),
    form: &[&[&LULLABY], &[&HYMN], &[&LULLABY_HUMMED, &LULLABY]],
};
