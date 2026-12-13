use super::theme::Theme;

const PATIENCE_SECONDS: f32 = 1.0;

pub struct Selector {
    settled: Option<Theme>,
    candidate: Option<Theme>,
    waited: usize,
    patience: usize,
}

impl Selector {
    pub fn new(sample_rate: f32) -> Selector {
        Selector {
            settled: None,
            candidate: None,
            waited: 0,
            patience: (PATIENCE_SECONDS * sample_rate) as usize,
        }
    }

    pub fn settle(&mut self, requested: Option<Theme>, frames: usize) -> Option<Theme> {
        if requested == self.settled {
            self.candidate = requested;
            self.waited = 0;
            return self.settled;
        }
        if requested != self.candidate {
            self.candidate = requested;
            self.waited = 0;
        }
        self.waited += frames;
        if self.settled.is_none() || self.waited >= self.patience {
            self.settled = requested;
            self.waited = 0;
        }
        self.settled
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;
    const SECOND: usize = RATE as usize;

    #[test]
    fn the_first_request_starts_playing_at_once() {
        let mut selector = Selector::new(RATE);
        assert_eq!(selector.settle(Some(Theme::Title), 256), Some(Theme::Title));
    }

    #[test]
    fn a_change_waits_until_the_request_has_been_steady_for_a_second() {
        let mut selector = Selector::new(RATE);
        selector.settle(Some(Theme::Title), 256);
        assert_eq!(
            selector.settle(Some(Theme::Day), SECOND / 2),
            Some(Theme::Title)
        );
        assert_eq!(
            selector.settle(Some(Theme::Day), SECOND / 4),
            Some(Theme::Title)
        );
        assert_eq!(
            selector.settle(Some(Theme::Day), SECOND / 4),
            Some(Theme::Day)
        );
    }

    #[test]
    fn a_short_spike_of_another_theme_is_ignored() {
        let mut selector = Selector::new(RATE);
        selector.settle(Some(Theme::Day), 256);
        selector.settle(Some(Theme::Night), SECOND / 2);
        selector.settle(Some(Theme::Day), 256);
        assert_eq!(
            selector.settle(Some(Theme::Night), SECOND / 2),
            Some(Theme::Day)
        );
        assert_eq!(selector.settle(Some(Theme::Day), SECOND), Some(Theme::Day));
    }

    #[test]
    fn silence_is_a_request_like_any_other_and_waits_too() {
        let mut selector = Selector::new(RATE);
        selector.settle(Some(Theme::Title), 256);
        assert_eq!(selector.settle(None, SECOND / 2), Some(Theme::Title));
        assert_eq!(selector.settle(None, SECOND / 2), None);
    }

    #[test]
    fn after_silence_the_next_theme_starts_without_waiting() {
        let mut selector = Selector::new(RATE);
        selector.settle(Some(Theme::Title), 256);
        selector.settle(None, SECOND);
        assert_eq!(selector.settle(Some(Theme::Day), 256), Some(Theme::Day));
    }
}
