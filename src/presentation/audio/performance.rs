use super::orchestra::{Frame, Orchestra};
use super::score::arrangement::Song;
use super::sequencer::Sequencer;

pub struct Performance {
    sequencer: Sequencer,
    orchestra: Orchestra,
    seed: u64,
    runs: u64,
}

impl Performance {
    pub fn new(song: &'static Song, sample_rate: f32, seed: u64) -> Performance {
        Performance {
            sequencer: Sequencer::new(song, sample_rate, seed),
            orchestra: Orchestra::new(&song.band, sample_rate, seed),
            seed,
            runs: 0,
        }
    }

    pub fn restart(&mut self) {
        self.runs += 1;
        self.sequencer.restart(self.seed.wrapping_add(self.runs));
        self.orchestra.silence();
    }

    pub fn next_frame(&mut self) -> Frame {
        let orchestra = &mut self.orchestra;
        self.sequencer.advance(&mut |cue| orchestra.play(cue));
        orchestra.next_frame()
    }
}
