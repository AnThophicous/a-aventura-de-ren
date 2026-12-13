use crate::domain::geometry::TilePos;
use crate::domain::song::Song;

const HYMN_PAGE_PREFIX: &str = "folha-do-hinario-";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TreasureKind {
    BemTeViFeather,
    JayFeather,
    HeronFeather,
    MacawFeather,
    PinkShell,
    SpiralShell,
    RiverPebble,
    RoseQuartz,
    PineNut,
    FourLeafClover,
    Marble,
    SpinningTop,
    PassionFlower,
    FieldLily,
    Mango,
    Jabuticabas,
    CicadaShell,
    IpeSeed,
    SnailShell,
    WoodenCross,
    Kite,
    LostLamb,
    HymnPage(Song),
}

impl TreasureKind {
    pub const SIMPLE: [TreasureKind; 22] = [
        Self::BemTeViFeather,
        Self::JayFeather,
        Self::HeronFeather,
        Self::MacawFeather,
        Self::PinkShell,
        Self::SpiralShell,
        Self::RiverPebble,
        Self::RoseQuartz,
        Self::PineNut,
        Self::FourLeafClover,
        Self::Marble,
        Self::SpinningTop,
        Self::PassionFlower,
        Self::FieldLily,
        Self::Mango,
        Self::Jabuticabas,
        Self::CicadaShell,
        Self::IpeSeed,
        Self::SnailShell,
        Self::WoodenCross,
        Self::Kite,
        Self::LostLamb,
    ];

    pub fn key(self) -> String {
        match self {
            Self::HymnPage(song) => format!("{HYMN_PAGE_PREFIX}{}", song.key()),
            simple => simple.simple_key().to_owned(),
        }
    }

    pub fn from_key(key: &str) -> Option<TreasureKind> {
        if let Some(song_key) = key.strip_prefix(HYMN_PAGE_PREFIX) {
            return Song::from_key(song_key).map(Self::HymnPage);
        }
        Self::SIMPLE
            .into_iter()
            .find(|kind| kind.simple_key() == key)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::BemTeViFeather => "Pena de bem-te-vi",
            Self::JayFeather => "Pena de gralha-azul",
            Self::HeronFeather => "Pena de garça",
            Self::MacawFeather => "Pena de arara",
            Self::PinkShell => "Concha rosa",
            Self::SpiralShell => "Concha em espiral",
            Self::RiverPebble => "Pedrinha do rio",
            Self::RoseQuartz => "Quartzo rosa",
            Self::PineNut => "Pinhão",
            Self::FourLeafClover => "Trevo de quatro folhas",
            Self::Marble => "Bolinha de gude",
            Self::SpinningTop => "Pião",
            Self::PassionFlower => "Flor de maracujá",
            Self::FieldLily => "Lírio do campo",
            Self::Mango => "Manga",
            Self::Jabuticabas => "Jabuticabas",
            Self::CicadaShell => "Casca de cigarra",
            Self::IpeSeed => "Semente de ipê",
            Self::SnailShell => "Casquinha de caramujo",
            Self::WoodenCross => "Cruzinha de madeira",
            Self::Kite => "Pipa",
            Self::LostLamb => "Cordeirinho",
            Self::HymnPage(_) => "Folha do hinário",
        }
    }

    fn simple_key(self) -> &'static str {
        match self {
            Self::BemTeViFeather => "pena-de-bem-te-vi",
            Self::JayFeather => "pena-de-gralha-azul",
            Self::HeronFeather => "pena-de-garca",
            Self::MacawFeather => "pena-de-arara",
            Self::PinkShell => "concha-rosa",
            Self::SpiralShell => "concha-espiral",
            Self::RiverPebble => "pedrinha-do-rio",
            Self::RoseQuartz => "quartzo-rosa",
            Self::PineNut => "pinhao",
            Self::FourLeafClover => "trevo-de-quatro-folhas",
            Self::Marble => "bolinha-de-gude",
            Self::SpinningTop => "piao",
            Self::PassionFlower => "flor-de-maracuja",
            Self::FieldLily => "lirio-do-campo",
            Self::Mango => "manga",
            Self::Jabuticabas => "jabuticabas",
            Self::CicadaShell => "casca-de-cigarra",
            Self::IpeSeed => "semente-de-ipe",
            Self::SnailShell => "casquinha-de-caramujo",
            Self::WoodenCross => "cruzinha-de-madeira",
            Self::Kite => "pipa",
            Self::LostLamb => "cordeirinho",
            Self::HymnPage(_) => HYMN_PAGE_PREFIX,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Treasure {
    pub kind: TreasureKind,
    pub tile: TilePos,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_round_trips_through_its_key() {
        let hymn_pages = Song::ALL.map(TreasureKind::HymnPage);
        for kind in TreasureKind::SIMPLE.into_iter().chain(hymn_pages) {
            assert_eq!(TreasureKind::from_key(&kind.key()), Some(kind));
        }
    }

    #[test]
    fn unknown_keys_are_rejected() {
        assert_eq!(TreasureKind::from_key("tesouro-pirata"), None);
        assert_eq!(
            TreasureKind::from_key("folha-do-hinario-desconhecida"),
            None
        );
    }
}
