use std::sync::atomic::{AtomicU8, Ordering};

use super::theme::Theme;

const NOTHING: u8 = 0;

#[derive(Default)]
pub struct Request {
    code: AtomicU8,
}

impl Request {
    pub fn set(&self, theme: Option<Theme>) {
        let code = theme.map_or(NOTHING, |theme| theme.index() as u8 + 1);
        self.code.store(code, Ordering::Relaxed);
    }

    pub fn get(&self) -> Option<Theme> {
        let code = self.code.load(Ordering::Relaxed);
        Theme::ALL.get(usize::from(code.checked_sub(1)?)).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_requested_until_someone_asks() {
        assert_eq!(Request::default().get(), None);
    }

    #[test]
    fn every_theme_and_silence_survive_the_trip_through_the_atomic() {
        let request = Request::default();
        for theme in Theme::ALL {
            request.set(Some(theme));
            assert_eq!(request.get(), Some(theme));
        }
        request.set(None);
        assert_eq!(request.get(), None);
    }

    #[test]
    fn a_garbled_code_reads_as_silence_instead_of_panicking() {
        let request = Request::default();
        request.code.store(200, Ordering::Relaxed);
        assert_eq!(request.get(), None);
    }
}
