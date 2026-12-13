use std::f32::consts::FRAC_PI_4;

use crate::domain::random::Rng;

use super::score::arrangement::{Ambience, Band, Guitar, Lead, Levels};
use super::sequencer::Cue;
use super::synth::birds::Birds;
use super::synth::crickets::Crickets;
use super::synth::flute::{Flute, FluteNote, FluteStyle};
use super::synth::music_box::{BoxNote, MusicBox, MusicBoxStyle};
use super::synth::pad::{Pad, PadStyle};
use super::synth::shaker::Shaker;
use super::synth::strings::{StringNote, StringSection, StringStyle};
use super::synth::tuning::hertz;

const NYLON: StringStyle = StringStyle {
    brightness: 0.45,
    sustain: 3.2,
    pick_position: 0.18,
    loudness: 0.55,
    paired_courses: false,
};
const VIOLA: StringStyle = StringStyle {
    brightness: 0.78,
    sustain: 2.4,
    pick_position: 0.12,
    loudness: 0.5,
    paired_courses: true,
};
const FLUTE: FluteStyle = FluteStyle {
    loudness: 0.3,
    brightness: 0.55,
    breath: 0.012,
    attack: 0.07,
    release: 0.14,
    vibrato_depth: 0.006,
    vibrato_rate: 5.2,
    vibrato_delay: 0.28,
};
const WHISTLE: FluteStyle = FluteStyle {
    loudness: 0.26,
    brightness: 0.12,
    breath: 0.02,
    attack: 0.05,
    release: 0.12,
    vibrato_depth: 0.011,
    vibrato_rate: 5.6,
    vibrato_delay: 0.2,
};
const PAD: PadStyle = PadStyle {
    loudness: 0.07,
    cutoff: 1_100.0,
    attack: 1.0,
    release: 1.5,
};
const MUSIC_BOX: MusicBoxStyle = MusicBoxStyle {
    loudness: 0.22,
    ring: 2.8,
};

const GUITAR_SEND: f32 = 0.22;
const LEAD_SEND: f32 = 0.38;
const PAD_SEND: f32 = 0.3;
const SHAKER_SEND: f32 = 0.08;
const AMBIENCE_SEND: f32 = 0.5;
const LEAD_PAN: f32 = 0.12;
const SHAKER_PAN: f32 = 0.45;

pub struct Frame {
    pub left: f32,
    pub right: f32,
    pub send: f32,
}

enum LeadInstrument {
    Flute(Box<Flute>),
    MusicBox(Box<MusicBox>),
}

enum AmbienceBed {
    Birds(Birds),
    Crickets(Crickets),
}

impl AmbienceBed {
    fn next(&mut self) -> (f32, f32) {
        match self {
            AmbienceBed::Birds(birds) => birds.next(),
            AmbienceBed::Crickets(crickets) => crickets.next(),
        }
    }
}

struct Bus {
    left: f32,
    right: f32,
    send: f32,
}

impl Bus {
    fn add(&mut self, (left, right): (f32, f32), level: f32, send_share: f32) {
        self.left += left * level;
        self.right += right * level;
        self.send += 0.5 * (left + right) * level * send_share;
    }
}

pub struct Orchestra {
    guitar: StringSection,
    lead: LeadInstrument,
    pad: Pad,
    shaker: Shaker,
    ambience: Option<AmbienceBed>,
    levels: Levels,
    space: f32,
    lead_gains: [f32; 2],
    shaker_gains: [f32; 2],
    rng: Rng,
}

impl Orchestra {
    pub fn new(band: &Band, sample_rate: f32, seed: u64) -> Orchestra {
        let guitar_style = match band.guitar {
            Guitar::Nylon => NYLON,
            Guitar::Viola => VIOLA,
        };
        let lead = match band.lead {
            Lead::Flute => LeadInstrument::Flute(Box::new(Flute::new(FLUTE, sample_rate, seed))),
            Lead::Whistle => {
                LeadInstrument::Flute(Box::new(Flute::new(WHISTLE, sample_rate, seed)))
            }
            Lead::MusicBox => {
                LeadInstrument::MusicBox(Box::new(MusicBox::new(MUSIC_BOX, sample_rate)))
            }
        };
        let ambience = band.ambience.map(|ambience| match ambience {
            Ambience::Birds => AmbienceBed::Birds(Birds::new(sample_rate, seed)),
            Ambience::Crickets => AmbienceBed::Crickets(Crickets::new(sample_rate)),
        });
        Orchestra {
            guitar: StringSection::new(guitar_style, sample_rate),
            lead,
            pad: Pad::new(&PAD, sample_rate),
            shaker: Shaker::new(sample_rate, seed),
            ambience,
            levels: band.levels,
            space: band.space,
            lead_gains: pan_gains(LEAD_PAN),
            shaker_gains: pan_gains(SHAKER_PAN),
            rng: Rng::new(seed),
        }
    }

    pub fn play(&mut self, cue: Cue) {
        match cue {
            Cue::Chord { pad } => self.pad.change(&pad.map(hertz)),
            Cue::Pluck {
                pitch,
                velocity,
                delay,
            } => {
                let note = StringNote {
                    frequency: hertz(pitch),
                    velocity,
                    delay,
                };
                self.guitar.pluck(&note, &mut self.rng);
            }
            Cue::Lead {
                pitch,
                velocity,
                length,
                delay,
                scoop,
            } => self.sing(hertz(pitch), velocity, length, delay, scoop),
            Cue::Shake { velocity } => self.shaker.shake(velocity),
        }
    }

    pub fn next_frame(&mut self) -> Frame {
        let mut bus = Bus {
            left: 0.0,
            right: 0.0,
            send: 0.0,
        };
        bus.add(self.guitar.next(), self.levels.guitar, GUITAR_SEND);
        let lead = match &mut self.lead {
            LeadInstrument::Flute(flute) => flute.next(),
            LeadInstrument::MusicBox(music_box) => music_box.next(),
        };
        bus.add(
            (lead * self.lead_gains[0], lead * self.lead_gains[1]),
            self.levels.lead,
            LEAD_SEND,
        );
        bus.add(self.pad.next(), self.levels.pad, PAD_SEND);
        let shaker = self.shaker.next();
        bus.add(
            (shaker * self.shaker_gains[0], shaker * self.shaker_gains[1]),
            self.levels.shaker,
            SHAKER_SEND,
        );
        if let Some(ambience) = &mut self.ambience {
            bus.add(ambience.next(), self.levels.ambience, AMBIENCE_SEND);
        }
        Frame {
            left: bus.left,
            right: bus.right,
            send: bus.send * self.space,
        }
    }

    pub fn silence(&mut self) {
        self.guitar.silence();
        self.pad.silence();
        self.shaker.silence();
        match &mut self.lead {
            LeadInstrument::Flute(flute) => flute.silence(),
            LeadInstrument::MusicBox(music_box) => music_box.silence(),
        }
        if let Some(AmbienceBed::Birds(birds)) = &mut self.ambience {
            birds.silence();
        }
    }

    fn sing(&mut self, frequency: f32, velocity: f32, length: usize, delay: usize, scoop: bool) {
        match &mut self.lead {
            LeadInstrument::Flute(flute) => flute.play(&FluteNote {
                frequency,
                velocity,
                length,
                delay,
                scoop,
            }),
            LeadInstrument::MusicBox(music_box) => music_box.strike(&BoxNote {
                frequency,
                velocity,
                delay,
            }),
        }
    }
}

fn pan_gains(pan: f32) -> [f32; 2] {
    let angle = (pan + 1.0) * FRAC_PI_4;
    [angle.cos(), angle.sin()]
}
