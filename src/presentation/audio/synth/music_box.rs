use super::wave::{Phase, sine};

const VOICES: usize = 10;
const PARTIALS: usize = 3;
const PARTIAL_RATIOS: [f32; PARTIALS] = [1.0, 2.0, 5.4];
const PARTIAL_LOUDNESS: [f32; PARTIALS] = [1.0, 0.16, 0.06];
const PARTIAL_RING_SHARE: [f32; PARTIALS] = [1.0, 0.4, 0.06];
const CENTRE_FREQUENCY: f32 = 262.0;
const REGISTER_SENSITIVITY: f32 = 0.35;
const SHORTEST_RING_SHARE: f32 = 0.5;
const LONGEST_RING_SHARE: f32 = 1.4;
const HIGHEST_PARTIAL_SHARE: f32 = 0.45;
const DECIBELS_TO_SILENCE: f32 = 3.0;
const AUDIBLE_FLOOR: f32 = 1.0e-4;
const PARTIAL_FLOOR: f32 = 1.0e-6;

pub struct MusicBoxStyle {
    pub loudness: f32,
    pub ring: f32,
}

pub struct BoxNote {
    pub frequency: f32,
    pub velocity: f32,
    pub delay: usize,
}

#[derive(Clone, Copy, Default)]
struct Partial {
    phase: Phase,
    amplitude: f32,
    decay: f32,
}

#[derive(Clone, Copy, Default)]
struct Tooth {
    partials: [Partial; PARTIALS],
    delay: usize,
    is_ringing: bool,
}

impl Tooth {
    fn next(&mut self) -> f32 {
        if self.delay > 0 {
            self.delay -= 1;
            return 0.0;
        }
        let mut sample = 0.0;
        for partial in &mut self.partials {
            if partial.amplitude < PARTIAL_FLOOR {
                partial.amplitude = 0.0;
                continue;
            }
            sample += sine(partial.phase.advance()) * partial.amplitude;
            partial.amplitude *= partial.decay;
        }
        if self.partials[0].amplitude < AUDIBLE_FLOOR {
            self.is_ringing = false;
        }
        sample
    }
}

pub struct MusicBox {
    teeth: [Tooth; VOICES],
    next: usize,
    style: MusicBoxStyle,
    sample_rate: f32,
}

impl MusicBox {
    pub fn new(style: MusicBoxStyle, sample_rate: f32) -> MusicBox {
        MusicBox {
            teeth: [Tooth::default(); VOICES],
            next: 0,
            style,
            sample_rate,
        }
    }

    pub fn strike(&mut self, note: &BoxNote) {
        let index = self.free_tooth();
        let register = (CENTRE_FREQUENCY / note.frequency)
            .powf(REGISTER_SENSITIVITY)
            .clamp(SHORTEST_RING_SHARE, LONGEST_RING_SHARE);
        let ring = self.style.ring * register;
        let loudness = self.style.loudness * note.velocity;
        let ceiling = self.sample_rate * HIGHEST_PARTIAL_SHARE;
        let tooth = &mut self.teeth[index];
        for (position, partial) in tooth.partials.iter_mut().enumerate() {
            let frequency = note.frequency * PARTIAL_RATIOS[position];
            let reaches_the_ear = frequency < ceiling;
            partial.phase = Phase::default();
            partial.phase.set_step(frequency / self.sample_rate);
            partial.amplitude = if reaches_the_ear {
                loudness * PARTIAL_LOUDNESS[position]
            } else {
                0.0
            };
            let seconds = ring * PARTIAL_RING_SHARE[position];
            partial.decay = 10f32.powf(-DECIBELS_TO_SILENCE / (seconds * self.sample_rate));
        }
        tooth.delay = note.delay;
        tooth.is_ringing = true;
    }

    pub fn next(&mut self) -> f32 {
        self.teeth
            .iter_mut()
            .filter(|tooth| tooth.is_ringing)
            .map(Tooth::next)
            .sum()
    }

    pub fn silence(&mut self) {
        self.teeth
            .iter_mut()
            .for_each(|tooth| tooth.is_ringing = false);
    }

    fn free_tooth(&mut self) -> usize {
        let free = self.teeth.iter().position(|tooth| !tooth.is_ringing);
        free.unwrap_or_else(|| {
            let taken = self.next;
            self.next = (self.next + 1) % VOICES;
            taken
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn style() -> MusicBoxStyle {
        MusicBoxStyle {
            loudness: 0.3,
            ring: 2.6,
        }
    }

    fn note(frequency: f32) -> BoxNote {
        BoxNote {
            frequency,
            velocity: 1.0,
            delay: 0,
        }
    }

    fn render(music_box: &mut MusicBox, samples: usize) -> Vec<f32> {
        (0..samples).map(|_| music_box.next()).collect()
    }

    #[test]
    fn a_struck_tooth_rings_and_then_goes_quiet() {
        let mut music_box = MusicBox::new(style(), RATE);
        music_box.strike(&note(784.0));
        let heard = render(&mut music_box, (RATE * 4.0) as usize);
        let peak = heard[..2_000]
            .iter()
            .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
        assert!(peak > 0.2 && peak < 0.5, "peak {peak}");
        assert!(
            heard[heard.len() - 2_000..]
                .iter()
                .all(|sample| sample.abs() < 0.01)
        );
        assert!(music_box.teeth.iter().all(|tooth| !tooth.is_ringing));
    }

    #[test]
    fn higher_notes_ring_for_less_time_than_lower_ones() {
        let ring_of = |frequency: f32| {
            let mut music_box = MusicBox::new(style(), RATE);
            music_box.strike(&note(frequency));
            let heard = render(&mut music_box, (RATE * 6.0) as usize);
            heard
                .iter()
                .rposition(|sample| sample.abs() > 0.003)
                .unwrap_or(0)
        };
        assert!(ring_of(1568.0) < ring_of(392.0));
    }

    #[test]
    fn partials_above_the_hearing_ceiling_are_left_out() {
        let mut music_box = MusicBox::new(style(), RATE);
        music_box.strike(&note(6_000.0));
        let heard = render(&mut music_box, 4_000);
        assert!(heard.iter().all(|sample| sample.is_finite()));
        assert_eq!(music_box.teeth[0].partials[2].amplitude, 0.0);
    }

    #[test]
    fn more_strikes_than_teeth_recycle_the_oldest() {
        let mut music_box = MusicBox::new(style(), RATE);
        for index in 0..(VOICES + 4) {
            music_box.strike(&note(500.0 + index as f32 * 40.0));
            render(&mut music_box, 200);
        }
        let heard = render(&mut music_box, 1_000);
        assert!(heard.iter().all(|sample| sample.is_finite()));
    }

    #[test]
    fn a_delayed_strike_waits_in_silence() {
        let mut music_box = MusicBox::new(style(), RATE);
        let mut late = note(660.0);
        late.delay = 700;
        music_box.strike(&late);
        let heard = render(&mut music_box, 1_000);
        assert!(heard[..700].iter().all(|sample| *sample == 0.0));
        assert!(heard[700..].iter().any(|sample| sample.abs() > 0.01));
    }
}
