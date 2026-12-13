use crate::domain::geometry::TilePos;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LandmarkKind {
    Farmhouse,
    Barn,
    ChickenCoop,
    Well,
    DogHouse,
    Swing,
    Clothesline,
    Scarecrow,
    FarmGate,
    Church,
    HillCross,
    Waterfall,
    Lake,
    AncientTree,
    WindyField,
    WaterMill,
    ShepherdHome,
    GrandmaHome,
    Shrine,
    SunflowerField,
    IpeGrove,
    BambooGrove,
    Lookout,
    Beach,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Footprint {
    pub width: i32,
    pub height: i32,
}

const fn footprint(width: i32, height: i32) -> Footprint {
    Footprint { width, height }
}

impl LandmarkKind {
    pub const ALL: [LandmarkKind; 24] = [
        Self::Farmhouse,
        Self::Barn,
        Self::ChickenCoop,
        Self::Well,
        Self::DogHouse,
        Self::Swing,
        Self::Clothesline,
        Self::Scarecrow,
        Self::FarmGate,
        Self::Church,
        Self::HillCross,
        Self::Waterfall,
        Self::Lake,
        Self::AncientTree,
        Self::WindyField,
        Self::WaterMill,
        Self::ShepherdHome,
        Self::GrandmaHome,
        Self::Shrine,
        Self::SunflowerField,
        Self::IpeGrove,
        Self::BambooGrove,
        Self::Lookout,
        Self::Beach,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Farmhouse => "casa-dos-tios",
            Self::Barn => "paiol",
            Self::ChickenCoop => "galinheiro",
            Self::Well => "poco",
            Self::DogHouse => "casinha-do-pipoca",
            Self::Swing => "balanco",
            Self::Clothesline => "varal",
            Self::Scarecrow => "espantalho",
            Self::FarmGate => "porteira",
            Self::Church => "igrejinha",
            Self::HillCross => "cruzeiro",
            Self::Waterfall => "cachoeira",
            Self::Lake => "lagoa",
            Self::AncientTree => "jequitiba",
            Self::WindyField => "campo-dos-ventos",
            Self::WaterMill => "moinho",
            Self::ShepherdHome => "sitio-do-pastor",
            Self::GrandmaHome => "casa-da-vo",
            Self::Shrine => "oratorio",
            Self::SunflowerField => "girassois",
            Self::IpeGrove => "bosque-dos-ipes",
            Self::BambooGrove => "bambuzal",
            Self::Lookout => "pedra-grande",
            Self::Beach => "praia",
        }
    }

    pub fn from_key(key: &str) -> Option<LandmarkKind> {
        Self::ALL.into_iter().find(|kind| kind.key() == key)
    }

    pub fn footprint(self) -> Footprint {
        match self {
            Self::Farmhouse => footprint(8, 2),
            Self::Barn => footprint(6, 2),
            Self::ChickenCoop => footprint(3, 1),
            Self::Well => footprint(2, 1),
            Self::Church | Self::ShepherdHome | Self::GrandmaHome => footprint(5, 2),
            Self::WaterMill | Self::Lookout => footprint(3, 2),
            Self::DogHouse
            | Self::Scarecrow
            | Self::HillCross
            | Self::WindyField
            | Self::Shrine => footprint(1, 1),
            Self::Swing
            | Self::Clothesline
            | Self::FarmGate
            | Self::Waterfall
            | Self::Lake
            | Self::AncientTree
            | Self::SunflowerField
            | Self::IpeGrove
            | Self::BambooGrove
            | Self::Beach => footprint(0, 0),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Landmark {
    pub kind: LandmarkKind,
    pub origin: TilePos,
    pub name: String,
}

impl Landmark {
    pub fn new(kind: LandmarkKind, origin: TilePos, name: impl Into<String>) -> Self {
        Self {
            kind,
            origin,
            name: name.into(),
        }
    }

    pub fn entrance(&self) -> TilePos {
        let area = self.kind.footprint();
        self.origin.offset(area.width / 2, area.height)
    }

    pub fn occupies(&self, at: TilePos) -> bool {
        let area = self.kind.footprint();
        (self.origin.x..self.origin.x + area.width).contains(&at.x)
            && (self.origin.y..self.origin.y + area.height).contains(&at.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_round_trip() {
        for kind in LandmarkKind::ALL {
            assert_eq!(LandmarkKind::from_key(kind.key()), Some(kind));
        }
    }

    #[test]
    fn entrance_sits_just_below_the_middle_of_the_building() {
        let church = Landmark::new(LandmarkKind::Church, TilePos::new(10, 20), "Igrejinha");
        assert_eq!(church.entrance(), TilePos::new(12, 22));
        assert!(!church.occupies(church.entrance()));
    }

    #[test]
    fn buildings_occupy_exactly_their_footprint() {
        let well = Landmark::new(LandmarkKind::Well, TilePos::new(4, 7), "Poço");
        let covered: Vec<TilePos> = (0..10)
            .flat_map(|y| (0..10).map(move |x| TilePos::new(x, y)))
            .filter(|tile| well.occupies(*tile))
            .collect();
        assert_eq!(covered, [TilePos::new(4, 7), TilePos::new(5, 7)]);
    }
}
