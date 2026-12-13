#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Song {
    RensMelody,
    TwinkleStar,
    SilentNight,
    OdeToJoy,
    Doxology,
    JoyToTheWorld,
    AmazingGrace,
    WheatLullaby,
}

impl Song {
    pub const ALL: [Song; 8] = [
        Self::RensMelody,
        Self::TwinkleStar,
        Self::SilentNight,
        Self::OdeToJoy,
        Self::Doxology,
        Self::JoyToTheWorld,
        Self::AmazingGrace,
        Self::WheatLullaby,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::RensMelody => "cancao-do-ren",
            Self::TwinkleStar => "brilha-brilha-estrelinha",
            Self::SilentNight => "noite-feliz",
            Self::OdeToJoy => "hino-da-alegria",
            Self::Doxology => "doxologia",
            Self::JoyToTheWorld => "alegria-ao-mundo",
            Self::AmazingGrace => "graca-sublime",
            Self::WheatLullaby => "cantiga-do-trigal",
        }
    }

    pub fn from_key(key: &str) -> Option<Song> {
        Self::ALL.into_iter().find(|song| song.key() == key)
    }
}
