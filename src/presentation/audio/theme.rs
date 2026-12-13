use super::score::arrangement::Song;
use super::score::{day, night, title};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Title,
    Day,
    Night,
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::Title, Theme::Day, Theme::Night];

    pub fn index(self) -> usize {
        match self {
            Theme::Title => 0,
            Theme::Day => 1,
            Theme::Night => 2,
        }
    }

    pub fn song(self) -> &'static Song {
        match self {
            Theme::Title => &title::SONG,
            Theme::Day => &day::SONG,
            Theme::Night => &night::SONG,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indexes_follow_the_order_of_the_list() {
        for (position, theme) in Theme::ALL.iter().enumerate() {
            assert_eq!(theme.index(), position);
        }
    }
}
