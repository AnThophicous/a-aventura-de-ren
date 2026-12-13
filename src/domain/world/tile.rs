use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ground {
    DeepWater,
    ShallowWater,
    Sand,
    Marsh,
    Dirt,
    Road,
    Stone,
    Grass,
    GoldenGrass,
    ForestFloor,
    Tilled,
    Wheat,
    Bridge,
    Highland,
}

impl Ground {
    pub const COUNT: usize = 14;

    pub fn is_water(self) -> bool {
        matches!(self, Self::DeepWater | Self::ShallowWater)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Feature {
    Empty,
    Tree,
    ForestTree,
    Araucaria,
    CerradoTree,
    Palm,
    YellowIpe,
    PinkIpe,
    PurpleIpe,
    MangoTree,
    JabuticabaTree,
    OrangeTree,
    AncientTree,
    Bamboo,
    Bush,
    PitangaBush,
    Rock,
    Boulder,
    Stump,
    TallGrass,
    Flowers,
    Sunflower,
    Cattail,
    LilyPad,
    Mushrooms,
    Fern,
    Fence,
    SteppingStones,
    TermiteMound,
    Gate,
    OpenGate,
}

impl Feature {
    pub const COUNT: usize = 31;

    pub fn is_obstacle(self) -> bool {
        !matches!(
            self,
            Self::Empty
                | Self::TallGrass
                | Self::Flowers
                | Self::Sunflower
                | Self::Cattail
                | Self::LilyPad
                | Self::Mushrooms
                | Self::Fern
                | Self::SteppingStones
                | Self::OpenGate
        )
    }
}

pub fn can_walk_on(ground: Ground, feature: Feature) -> bool {
    let is_dry = !ground.is_water() || feature == Feature::SteppingStones;
    is_dry && !feature.is_obstacle()
}

#[derive(Clone, Copy, Debug)]
pub struct TileKind {
    pub symbol: u8,
    pub name: &'static str,
    pub ground: Ground,
    pub feature: Feature,
}

const fn kind(symbol: u8, name: &'static str, ground: Ground, feature: Feature) -> TileKind {
    TileKind {
        symbol,
        name,
        ground,
        feature,
    }
}

pub static TILE_KINDS: [TileKind; 62] = [
    kind(b'~', "água funda", Ground::DeepWater, Feature::Empty),
    kind(b'-', "água rasa", Ground::ShallowWater, Feature::Empty),
    kind(b':', "areia", Ground::Sand, Feature::Empty),
    kind(b'w', "brejo", Ground::Marsh, Feature::Empty),
    kind(b'_', "terra batida", Ground::Dirt, Feature::Empty),
    kind(b'=', "estrada de terra", Ground::Road, Feature::Empty),
    kind(b'#', "pedregulho", Ground::Stone, Feature::Empty),
    kind(b'.', "grama", Ground::Grass, Feature::Empty),
    kind(b'\'', "capim dourado", Ground::GoldenGrass, Feature::Empty),
    kind(b';', "chão de mata", Ground::ForestFloor, Feature::Empty),
    kind(b'"', "horta", Ground::Tilled, Feature::Empty),
    kind(b'%', "trigal", Ground::Wheat, Feature::Empty),
    kind(b'+', "ponte", Ground::Bridge, Feature::Empty),
    kind(b'T', "árvore", Ground::Grass, Feature::Tree),
    kind(
        b'F',
        "árvore da mata",
        Ground::ForestFloor,
        Feature::ForestTree,
    ),
    kind(b'A', "araucária", Ground::Grass, Feature::Araucaria),
    kind(
        b'K',
        "árvore do cerrado",
        Ground::GoldenGrass,
        Feature::CerradoTree,
    ),
    kind(b'Y', "coqueiro", Ground::Sand, Feature::Palm),
    kind(b'I', "ipê-amarelo", Ground::Grass, Feature::YellowIpe),
    kind(b'R', "ipê-rosa", Ground::Grass, Feature::PinkIpe),
    kind(b'X', "ipê-roxo", Ground::Grass, Feature::PurpleIpe),
    kind(b'M', "mangueira", Ground::Grass, Feature::MangoTree),
    kind(
        b'J',
        "jabuticabeira",
        Ground::Grass,
        Feature::JabuticabaTree,
    ),
    kind(b'L', "laranjeira", Ground::Grass, Feature::OrangeTree),
    kind(b'@', "jequitibá", Ground::ForestFloor, Feature::AncientTree),
    kind(b'B', "bambu", Ground::ForestFloor, Feature::Bamboo),
    kind(b'b', "arbusto", Ground::Grass, Feature::Bush),
    kind(b'd', "arbusto da mata", Ground::ForestFloor, Feature::Bush),
    kind(b'p', "pitangueira", Ground::Grass, Feature::PitangaBush),
    kind(b'o', "pedra", Ground::Grass, Feature::Rock),
    kind(b'0', "pedra no pedregulho", Ground::Stone, Feature::Rock),
    kind(b'O', "rocha", Ground::Stone, Feature::Boulder),
    kind(b'Q', "rocha na grama", Ground::Grass, Feature::Boulder),
    kind(b's', "toco", Ground::Grass, Feature::Stump),
    kind(b',', "capim alto", Ground::Grass, Feature::TallGrass),
    kind(
        b'`',
        "capim alto dourado",
        Ground::GoldenGrass,
        Feature::TallGrass,
    ),
    kind(b'*', "flores", Ground::Grass, Feature::Flowers),
    kind(
        b'^',
        "flores do cerrado",
        Ground::GoldenGrass,
        Feature::Flowers,
    ),
    kind(b'g', "girassol", Ground::Grass, Feature::Sunflower),
    kind(b't', "taboa", Ground::Marsh, Feature::Cattail),
    kind(
        b'v',
        "taboa na água",
        Ground::ShallowWater,
        Feature::Cattail,
    ),
    kind(
        b'n',
        "vitória-régia",
        Ground::ShallowWater,
        Feature::LilyPad,
    ),
    kind(b'm', "cogumelos", Ground::ForestFloor, Feature::Mushrooms),
    kind(b'f', "samambaia", Ground::ForestFloor, Feature::Fern),
    kind(b'c', "cerca", Ground::Grass, Feature::Fence),
    kind(b'C', "cerca na terra", Ground::Dirt, Feature::Fence),
    kind(
        b'&',
        "arbusto no capim dourado",
        Ground::GoldenGrass,
        Feature::Bush,
    ),
    kind(b'h', "campo da serra", Ground::Highland, Feature::Empty),
    kind(
        b'a',
        "araucária da serra",
        Ground::Highland,
        Feature::Araucaria,
    ),
    kind(b'u', "arbusto da serra", Ground::Highland, Feature::Bush),
    kind(b'k', "pedra da serra", Ground::Highland, Feature::Rock),
    kind(b'G', "rocha da serra", Ground::Highland, Feature::Boulder),
    kind(b'i', "capim da serra", Ground::Highland, Feature::TallGrass),
    kind(b'l', "flores da serra", Ground::Highland, Feature::Flowers),
    kind(b'j', "toco da serra", Ground::Highland, Feature::Stump),
    kind(
        b'P',
        "pedras de travessia",
        Ground::ShallowWater,
        Feature::SteppingStones,
    ),
    kind(
        b'x',
        "cupinzeiro",
        Ground::GoldenGrass,
        Feature::TermiteMound,
    ),
    kind(b'r', "porteira fechada", Ground::Grass, Feature::Gate),
    kind(b'y', "porteira aberta", Ground::Grass, Feature::OpenGate),
    kind(b'S', "toco da mata", Ground::ForestFloor, Feature::Stump),
    kind(b'U', "toco do cerrado", Ground::GoldenGrass, Feature::Stump),
    kind(b'V', "toco na areia", Ground::Sand, Feature::Stump),
];

const NO_TILE: u8 = u8::MAX;

static COMPOSITION: LazyLock<[[u8; Feature::COUNT]; Ground::COUNT]> = LazyLock::new(|| {
    let mut table = [[NO_TILE; Feature::COUNT]; Ground::COUNT];
    for (index, kind) in TILE_KINDS.iter().enumerate() {
        table[kind.ground as usize][kind.feature as usize] = index as u8;
    }
    table
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile(u8);

impl Tile {
    pub const DEEP_WATER: Tile = Tile(0);

    pub fn from_index(index: usize) -> Tile {
        Tile(index as u8)
    }

    pub fn compose(ground: Ground, feature: Feature) -> Option<Tile> {
        let index = COMPOSITION[ground as usize][feature as usize];
        (index != NO_TILE).then_some(Tile(index))
    }

    pub fn kind(self) -> &'static TileKind {
        &TILE_KINDS[self.0 as usize]
    }

    pub fn ground(self) -> Ground {
        self.kind().ground
    }

    pub fn feature(self) -> Feature {
        self.kind().feature
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn symbols_and_names_are_unique() {
        let symbols: HashSet<u8> = TILE_KINDS.iter().map(|kind| kind.symbol).collect();
        let names: HashSet<&str> = TILE_KINDS.iter().map(|kind| kind.name).collect();
        assert_eq!(symbols.len(), TILE_KINDS.len());
        assert_eq!(names.len(), TILE_KINDS.len());
    }

    #[test]
    fn symbols_are_visible_ascii_that_never_start_a_section() {
        assert!(
            TILE_KINDS
                .iter()
                .all(|kind| kind.symbol.is_ascii_graphic() && kind.symbol != b'[')
        );
    }

    #[test]
    fn every_ground_exists_without_a_feature() {
        let grounds = [
            Ground::DeepWater,
            Ground::ShallowWater,
            Ground::Sand,
            Ground::Marsh,
            Ground::Dirt,
            Ground::Road,
            Ground::Stone,
            Ground::Grass,
            Ground::GoldenGrass,
            Ground::ForestFloor,
            Ground::Tilled,
            Ground::Wheat,
            Ground::Bridge,
            Ground::Highland,
        ];
        assert_eq!(grounds.len(), Ground::COUNT);
        assert!(
            grounds
                .iter()
                .all(|ground| Tile::compose(*ground, Feature::Empty).is_some())
        );
    }

    #[test]
    fn water_is_crossed_only_on_stepping_stones() {
        assert!(!can_walk_on(Ground::ShallowWater, Feature::Empty));
        assert!(!can_walk_on(Ground::DeepWater, Feature::Empty));
        assert!(!can_walk_on(Ground::ShallowWater, Feature::LilyPad));
        assert!(can_walk_on(Ground::ShallowWater, Feature::SteppingStones));
        assert!(can_walk_on(Ground::Bridge, Feature::Empty));
        assert!(!can_walk_on(Ground::Grass, Feature::Tree));
        assert!(can_walk_on(Ground::Marsh, Feature::Cattail));
    }

    #[test]
    fn composition_finds_the_matching_kind() {
        let tile = Tile::compose(Ground::Grass, Feature::MangoTree).unwrap();
        assert_eq!(tile.kind().symbol, b'M');
        assert_eq!(Tile::compose(Ground::DeepWater, Feature::MangoTree), None);
    }
}
