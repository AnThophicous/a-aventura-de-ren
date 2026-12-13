use super::chord::Chord;
use super::pattern::{Groove, Pattern};
use super::pitch::{Key, Step};

#[derive(Clone, Copy)]
pub struct Harmony {
    pub chord: Chord,
    pub ticks: u16,
}

pub const fn harmony(chord: Chord, ticks: u16) -> Harmony {
    Harmony { chord, ticks }
}

#[derive(Clone, Copy)]
pub struct Section {
    pub harmony: &'static [Harmony],
    pub melody: &'static [Step],
    pub patterns: &'static [Pattern],
    pub groove: Option<Groove>,
    pub intensity: f32,
    pub doubled_melody: bool,
}

pub type Slot = &'static [&'static Section];

#[derive(Clone, Copy)]
pub enum Guitar {
    Nylon,
    Viola,
}

#[derive(Clone, Copy)]
pub enum Lead {
    Flute,
    Whistle,
    MusicBox,
}

#[derive(Clone, Copy)]
pub enum Ambience {
    Birds,
    Crickets,
}

#[derive(Clone, Copy)]
pub struct Levels {
    pub guitar: f32,
    pub lead: f32,
    pub pad: f32,
    pub shaker: f32,
    pub ambience: f32,
}

#[derive(Clone, Copy)]
pub struct Band {
    pub guitar: Guitar,
    pub lead: Lead,
    pub ambience: Option<Ambience>,
    pub levels: Levels,
    pub space: f32,
    pub ornaments: f32,
}

pub struct Song {
    pub key: Key,
    pub tempo: u16,
    pub bar_ticks: u16,
    pub band: Band,
    pub opening: Option<&'static Section>,
    pub form: &'static [Slot],
}

impl Section {
    pub fn ticks(&self) -> u32 {
        self.harmony
            .iter()
            .map(|harmony| u32::from(harmony.ticks))
            .sum()
    }
}
