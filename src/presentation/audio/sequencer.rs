use crate::domain::random::Rng;

use super::score::arrangement::{Harmony, Section, Song};
use super::score::chord::{PAD_NOTES, UPPER_VOICES, Voicing};
use super::score::pattern::{Hit, Pattern, Shake, Voice};
use super::score::pitch::{Pitch, Step};
use super::score::time::{QUARTER, TICKS_PER_QUARTER};

const LEAD_DELAY_SECONDS: f32 = 0.010;
const UPPER_DELAY_SECONDS: f32 = 0.012;
const BASS_DELAY_SECONDS: f32 = 0.004;
const STRUM_SPREAD_SECONDS: (f32, f32) = (0.011, 0.02);
const STRUM_FALLOFF: f32 = 0.9;
const VELOCITY_WOBBLE: f32 = 0.08;
const LEAD_VELOCITY: f32 = 0.8;
const DOWNBEAT_ACCENT: f32 = 0.08;
const ARTICULATION: f32 = 0.93;
const GRACE_SECONDS: f32 = 0.07;
const SCOOP_SHARE: f32 = 0.5;
const DOUBLING_SHARE: f32 = 0.5;
const LOWEST_VELOCITY: f32 = 0.1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Chord {
        pad: [f32; PAD_NOTES],
    },
    Pluck {
        pitch: f32,
        velocity: f32,
        delay: usize,
    },
    Lead {
        pitch: f32,
        velocity: f32,
        length: usize,
        delay: usize,
        scoop: bool,
    },
    Shake {
        velocity: f32,
    },
}

#[derive(Clone, Copy)]
enum Ornament {
    Plain,
    Scoop,
    Grace,
}

struct Metronome {
    samples_per_tick: f64,
    elapsed: f64,
}

impl Metronome {
    fn new(sample_rate: f32, tempo: u16) -> Metronome {
        let samples_per_tick =
            f64::from(sample_rate) * 60.0 / (f64::from(tempo) * f64::from(TICKS_PER_QUARTER));
        Metronome {
            samples_per_tick,
            elapsed: samples_per_tick,
        }
    }

    fn restart(&mut self) {
        self.elapsed = self.samples_per_tick;
    }

    fn is_beat(&mut self) -> bool {
        let is_due = self.elapsed >= self.samples_per_tick;
        if is_due {
            self.elapsed -= self.samples_per_tick;
        }
        self.elapsed += 1.0;
        is_due
    }

    fn samples(&self, ticks: u16) -> usize {
        (f64::from(ticks) * self.samples_per_tick) as usize
    }
}

trait Timed {
    fn ticks(&self) -> u16;
}

impl Timed for Harmony {
    fn ticks(&self) -> u16 {
        self.ticks
    }
}

impl Timed for Step {
    fn ticks(&self) -> u16 {
        match self {
            Step::Note { ticks, .. } | Step::Rest { ticks } => *ticks,
        }
    }
}

struct Track<T: 'static> {
    items: &'static [T],
    index: usize,
    remaining: u16,
}

impl<T: Timed> Track<T> {
    fn new(items: &'static [T]) -> Track<T> {
        Track {
            items,
            index: 0,
            remaining: 0,
        }
    }

    fn step(&mut self) -> Option<&'static T> {
        let started = if self.remaining == 0 {
            let item = self.items.get(self.index)?;
            self.index += 1;
            self.remaining = item.ticks();
            Some(item)
        } else {
            None
        };
        self.remaining = self.remaining.saturating_sub(1);
        started
    }
}

struct Course {
    song: &'static Song,
    rng: Rng,
    opening_pending: bool,
    next_slot: usize,
}

impl Course {
    fn new(song: &'static Song, seed: u64) -> Course {
        Course {
            song,
            rng: Rng::new(seed),
            opening_pending: song.opening.is_some(),
            next_slot: 0,
        }
    }

    fn next_section(&mut self) -> &'static Section {
        if self.opening_pending
            && let Some(opening) = self.song.opening
        {
            self.opening_pending = false;
            return opening;
        }
        let slot = self.song.form[self.next_slot];
        self.next_slot = (self.next_slot + 1) % self.song.form.len();
        slot[self.rng.below(slot.len())]
    }
}

struct Position {
    section: &'static Section,
    length: u32,
    tick: u32,
    harmony: Track<Harmony>,
    melody: Track<Step>,
    pattern: Pattern,
    voicing: Voicing,
}

impl Position {
    fn enter(section: &'static Section) -> Position {
        Position {
            section,
            length: section.ticks(),
            tick: 0,
            harmony: Track::new(section.harmony),
            melody: Track::new(section.melody),
            pattern: &[],
            voicing: Voicing::default(),
        }
    }

    fn is_finished(&self) -> bool {
        self.tick >= self.length
    }
}

pub struct Sequencer {
    course: Course,
    metronome: Metronome,
    position: Position,
    sample_rate: f32,
}

impl Sequencer {
    pub fn new(song: &'static Song, sample_rate: f32, seed: u64) -> Sequencer {
        let mut course = Course::new(song, seed);
        let position = Position::enter(course.next_section());
        Sequencer {
            course,
            metronome: Metronome::new(sample_rate, song.tempo),
            position,
            sample_rate,
        }
    }

    pub fn restart(&mut self, seed: u64) {
        self.course = Course::new(self.course.song, seed);
        self.position = Position::enter(self.course.next_section());
        self.metronome.restart();
    }

    pub fn advance(&mut self, play: &mut impl FnMut(Cue)) {
        if self.metronome.is_beat() {
            self.tick(play);
        }
    }

    fn tick(&mut self, play: &mut impl FnMut(Cue)) {
        if self.position.is_finished() {
            self.position = Position::enter(self.course.next_section());
        }
        self.start_chord(play);
        self.start_note(play);
        self.strike_pattern(play);
        self.shake_groove(play);
        self.position.tick += 1;
    }

    fn bar_tick(&self) -> u32 {
        self.position.tick % u32::from(self.course.song.bar_ticks)
    }

    fn start_chord(&mut self, play: &mut impl FnMut(Cue)) {
        if let Some(harmony) = self.position.harmony.step() {
            self.position.voicing = harmony.chord.voicing(self.course.song.key);
            play(Cue::Chord {
                pad: self.position.voicing.pad,
            });
        }
    }

    fn start_note(&mut self, play: &mut impl FnMut(Cue)) {
        if let Some(Step::Note { pitch, ticks }) = self.position.melody.step() {
            self.sing(*pitch, *ticks, play);
        }
    }

    fn sing(&mut self, pitch: Pitch, ticks: u16, play: &mut impl FnMut(Cue)) {
        let key = self.course.song.key;
        let delay = self.delay_up_to(LEAD_DELAY_SECONDS);
        let velocity = self.lead_velocity();
        let length = (self.metronome.samples(ticks) as f32 * ARTICULATION) as usize;
        let sung = key.pitch_of(pitch);
        match self.pick_ornament(ticks) {
            Ornament::Plain => play(lead(sung, velocity, length, delay, false)),
            Ornament::Scoop => play(lead(sung, velocity, length, delay, true)),
            Ornament::Grace => {
                let grace = self.seconds(GRACE_SECONDS);
                let neighbour = key.pitch_of(pitch.above());
                play(lead(
                    neighbour,
                    velocity * DOUBLING_SHARE,
                    grace,
                    delay,
                    false,
                ));
                let remaining = length.saturating_sub(grace);
                play(lead(sung, velocity, remaining, delay + grace, false));
            }
        }
        if self.position.section.doubled_melody {
            play(Cue::Pluck {
                pitch: sung,
                velocity: velocity * DOUBLING_SHARE,
                delay,
            });
        }
    }

    fn pick_ornament(&mut self, ticks: u16) -> Ornament {
        let chance = self.course.song.band.ornaments;
        if ticks < QUARTER || !self.course.rng.chance(chance) {
            Ornament::Plain
        } else if self.course.rng.chance(SCOOP_SHARE) {
            Ornament::Scoop
        } else {
            Ornament::Grace
        }
    }

    fn lead_velocity(&mut self) -> f32 {
        let accent = if self.bar_tick() == 0 {
            DOWNBEAT_ACCENT
        } else {
            0.0
        };
        let wobble = self.wobble();
        ((LEAD_VELOCITY + accent + wobble) * self.position.section.intensity)
            .clamp(LOWEST_VELOCITY, 1.0)
    }

    fn strike_pattern(&mut self, play: &mut impl FnMut(Cue)) {
        let bar_tick = self.bar_tick();
        if bar_tick == 0 {
            self.position.pattern = *self.course.rng.pick(self.position.section.patterns);
        }
        let pattern = self.position.pattern;
        for hit in pattern.iter().filter(|hit| u32::from(hit.tick) == bar_tick) {
            self.strike(hit, play);
        }
    }

    fn strike(&mut self, hit: &Hit, play: &mut impl FnMut(Cue)) {
        let voicing = self.position.voicing;
        let velocity = self.hit_velocity(hit.velocity);
        match hit.voice {
            Voice::Bass => self.pluck(voicing.bass, velocity, BASS_DELAY_SECONDS, play),
            Voice::Alternate => self.pluck(voicing.alternate, velocity, BASS_DELAY_SECONDS, play),
            Voice::Upper(index) => {
                let pitch = voicing.upper[usize::from(index) % UPPER_VOICES];
                self.pluck(pitch, velocity, UPPER_DELAY_SECONDS, play);
            }
            Voice::Strum => self.strum(&voicing, velocity, play),
        }
    }

    fn pluck(&mut self, pitch: f32, velocity: f32, longest_delay: f32, play: &mut impl FnMut(Cue)) {
        let delay = self.delay_up_to(longest_delay);
        play(Cue::Pluck {
            pitch,
            velocity,
            delay,
        });
    }

    fn strum(&mut self, voicing: &Voicing, velocity: f32, play: &mut impl FnMut(Cue)) {
        let seconds = self
            .course
            .rng
            .between(STRUM_SPREAD_SECONDS.0, STRUM_SPREAD_SECONDS.1);
        let spread = self.seconds(seconds);
        let strings = std::iter::once(voicing.bass).chain(voicing.upper);
        for (index, pitch) in strings.enumerate() {
            play(Cue::Pluck {
                pitch,
                velocity: velocity * STRUM_FALLOFF.powi(index as i32),
                delay: spread * index,
            });
        }
    }

    fn shake_groove(&mut self, play: &mut impl FnMut(Cue)) {
        let Some(groove) = self.position.section.groove else {
            return;
        };
        let bar_tick = self.bar_tick();
        for Shake { velocity, .. } in groove
            .iter()
            .filter(|shake| u32::from(shake.tick) == bar_tick)
        {
            play(Cue::Shake {
                velocity: self.hit_velocity(*velocity),
            });
        }
    }

    fn hit_velocity(&mut self, velocity: f32) -> f32 {
        let wobble = self.wobble();
        ((velocity + wobble) * self.position.section.intensity).clamp(LOWEST_VELOCITY, 1.0)
    }

    fn wobble(&mut self) -> f32 {
        self.course.rng.between(-VELOCITY_WOBBLE, VELOCITY_WOBBLE)
    }

    fn delay_up_to(&mut self, longest_seconds: f32) -> usize {
        let seconds = self.course.rng.unit() * longest_seconds;
        self.seconds(seconds)
    }

    fn seconds(&self, seconds: f32) -> usize {
        (seconds * self.sample_rate) as usize
    }
}

fn lead(pitch: f32, velocity: f32, length: usize, delay: usize, scoop: bool) -> Cue {
    Cue::Lead {
        pitch,
        velocity,
        length,
        delay,
        scoop,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presentation::audio::score::arrangement::{Band, Guitar, Lead, Levels, harmony};
    use crate::presentation::audio::score::chord::{Quality, TONIC, chord};
    use crate::presentation::audio::score::pattern::{hit, shake};
    use crate::presentation::audio::score::pitch::{Key, note, rest};

    const RATE: f32 = 48_000.0;
    const TICK_SAMPLES: usize = 2_000;
    const BAR_TICKS: u16 = 48;

    const BAND: Band = Band {
        guitar: Guitar::Nylon,
        lead: Lead::Flute,
        ambience: None,
        levels: Levels {
            guitar: 1.0,
            lead: 1.0,
            pad: 1.0,
            shaker: 1.0,
            ambience: 1.0,
        },
        space: 1.0,
        ornaments: 0.0,
    };

    const TWO_BARS: Section = Section {
        harmony: &[harmony(chord(TONIC, Quality::Major7), 96)],
        melody: &[note(0, 24), rest(24), note(2, 48)],
        patterns: &[&[hit(0, Voice::Bass, 1.0), hit(12, Voice::Upper(0), 0.5)]],
        groove: Some(&[shake(0, 0.5)]),
        intensity: 1.0,
        doubled_melody: false,
    };

    const OPENING: Section = Section {
        harmony: &[harmony(chord(TONIC, Quality::Add9), 48)],
        melody: &[rest(48)],
        patterns: &[&[hit(6, Voice::Bass, 1.0)]],
        groove: None,
        intensity: 1.0,
        doubled_melody: false,
    };

    static SONG: Song = Song {
        key: Key::new(67),
        tempo: 120,
        bar_ticks: BAR_TICKS,
        band: BAND,
        opening: None,
        form: &[&[&TWO_BARS]],
    };

    static SONG_WITH_OPENING: Song = Song {
        opening: Some(&OPENING),
        ..SONG
    };

    static ORNATE: Song = Song {
        band: Band {
            ornaments: 1.0,
            ..BAND
        },
        ..SONG
    };

    fn collect(song: &'static Song, seed: u64, samples: usize) -> Vec<(usize, Cue)> {
        let mut sequencer = Sequencer::new(song, RATE, seed);
        let mut cues = Vec::new();
        for sample in 0..samples {
            sequencer.advance(&mut |cue| cues.push((sample, cue)));
        }
        cues
    }

    fn at(cues: &[(usize, Cue)], sample: usize) -> Vec<Cue> {
        cues.iter()
            .filter(|(when, _)| *when == sample)
            .map(|(_, cue)| *cue)
            .collect()
    }

    #[test]
    fn the_first_tick_fires_everything_that_starts_at_the_top_of_the_song() {
        let cues = at(&collect(&SONG, 1, 10), 0);
        assert!(cues.iter().any(|cue| matches!(cue, Cue::Chord { .. })));
        assert!(
            cues.iter()
                .any(|cue| matches!(cue, Cue::Lead { pitch, .. } if *pitch == 67.0))
        );
        assert!(cues.iter().any(|cue| matches!(cue, Cue::Pluck { .. })));
        assert!(cues.iter().any(|cue| matches!(cue, Cue::Shake { .. })));
    }

    #[test]
    fn notes_fire_on_their_ticks_and_rests_stay_silent() {
        let cues = collect(&SONG, 1, 4 * 96 * TICK_SAMPLES / 2);
        let leads: Vec<(usize, f32)> = cues
            .iter()
            .filter_map(|(when, cue)| match cue {
                Cue::Lead { pitch, .. } => Some((*when, *pitch)),
                _ => None,
            })
            .collect();
        assert_eq!(leads[0], (0, 67.0));
        assert_eq!(leads[1], (48 * TICK_SAMPLES, 71.0));
        assert_eq!(leads[2], (96 * TICK_SAMPLES, 67.0));
        assert!(
            at(&cues, 24 * TICK_SAMPLES)
                .iter()
                .all(|cue| !matches!(cue, Cue::Lead { .. }))
        );
    }

    #[test]
    fn pattern_hits_land_on_the_ticks_they_name_in_every_bar() {
        let cues = collect(&SONG, 1, 100 * TICK_SAMPLES);
        let plucks: Vec<usize> = cues
            .iter()
            .filter_map(|(when, cue)| matches!(cue, Cue::Pluck { .. }).then_some(*when))
            .collect();
        assert_eq!(
            plucks,
            vec![
                0,
                12 * TICK_SAMPLES,
                48 * TICK_SAMPLES,
                60 * TICK_SAMPLES,
                96 * TICK_SAMPLES
            ]
        );
    }

    #[test]
    fn a_note_is_held_for_its_length_trimmed_by_the_articulation() {
        let cues = collect(&SONG, 1, 10);
        let length = cues.iter().find_map(|(_, cue)| match cue {
            Cue::Lead { length, .. } => Some(*length),
            _ => None,
        });
        assert_eq!(
            length,
            Some((24.0 * TICK_SAMPLES as f32 * ARTICULATION) as usize)
        );
    }

    #[test]
    fn the_form_loops_without_a_gap() {
        let cues = collect(&SONG, 1, 200 * TICK_SAMPLES);
        let chords: Vec<usize> = cues
            .iter()
            .filter_map(|(when, cue)| matches!(cue, Cue::Chord { .. }).then_some(*when))
            .collect();
        assert_eq!(chords, vec![0, 96 * TICK_SAMPLES, 192 * TICK_SAMPLES]);
    }

    #[test]
    fn the_opening_is_played_once_and_then_the_form_takes_over() {
        let cues = collect(&SONG_WITH_OPENING, 1, 300 * TICK_SAMPLES);
        let chords: Vec<usize> = cues
            .iter()
            .filter_map(|(when, cue)| matches!(cue, Cue::Chord { .. }).then_some(*when))
            .collect();
        assert_eq!(
            chords,
            vec![0, 48 * TICK_SAMPLES, 144 * TICK_SAMPLES, 240 * TICK_SAMPLES]
        );
    }

    #[test]
    fn the_same_seed_repeats_the_performance_and_another_seed_humanises_differently() {
        let first = collect(&SONG, 5, 150 * TICK_SAMPLES);
        assert_eq!(first, collect(&SONG, 5, 150 * TICK_SAMPLES));
        assert_ne!(first, collect(&SONG, 6, 150 * TICK_SAMPLES));
    }

    #[test]
    fn restarting_with_the_same_seed_replays_the_song_from_the_top() {
        let mut sequencer = Sequencer::new(&SONG_WITH_OPENING, RATE, 3);
        let mut first = Vec::new();
        for sample in 0..(60 * TICK_SAMPLES) {
            sequencer.advance(&mut |cue| first.push((sample, cue)));
        }
        sequencer.restart(3);
        let mut second = Vec::new();
        for sample in 0..(60 * TICK_SAMPLES) {
            sequencer.advance(&mut |cue| second.push((sample, cue)));
        }
        assert_eq!(first, second);
    }

    #[test]
    fn ornaments_turn_some_notes_into_scoops_or_grace_pairs() {
        let cues = collect(&ORNATE, 2, 400 * TICK_SAMPLES);
        let leads: Vec<&Cue> = cues
            .iter()
            .map(|(_, cue)| cue)
            .filter(|cue| matches!(cue, Cue::Lead { .. }))
            .collect();
        assert!(
            leads
                .iter()
                .any(|cue| matches!(cue, Cue::Lead { scoop: true, .. }))
        );
        assert!(leads.len() > 8);
    }

    #[test]
    fn every_velocity_stays_inside_the_playable_range() {
        let cues = collect(&SONG, 9, 400 * TICK_SAMPLES);
        assert!(cues.iter().all(|(_, cue)| match cue {
            Cue::Pluck { velocity, .. } | Cue::Lead { velocity, .. } | Cue::Shake { velocity } =>
                (LOWEST_VELOCITY..=1.0).contains(velocity),
            Cue::Chord { .. } => true,
        }));
    }

    #[test]
    fn the_metronome_keeps_exact_time_even_when_a_tick_is_not_a_whole_number_of_samples() {
        let mut metronome = Metronome::new(44_100.0, 72);
        let beats = (0..441_000).filter(|_| metronome.is_beat()).count();
        let expected = 441_000.0 / (44_100.0 * 60.0 / (72.0 * 12.0));
        assert!(
            (beats as f64 - expected).abs() <= 1.0,
            "beats {beats} expected {expected}"
        );
    }
}
