use super::garden::CropKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Item {
    Axe,
    Hoe,
    WateringCan,
    Shovel,
    Bread,
    WheatSeeds,
    CornSeeds,
    CarrotSeeds,
    PumpkinSeeds,
    Wheat,
    Corn,
    Carrot,
    Pumpkin,
    Wood,
    Stone,
    Clay,
    Worm,
    Potato,
    OldCoin,
    Crystal,
    Milk,
    Egg,
}

const TOOL_STACK: u16 = 1;
const GOODS_STACK: u16 = 64;

impl Item {
    pub const ALL: [Item; 22] = [
        Self::Axe,
        Self::Hoe,
        Self::WateringCan,
        Self::Shovel,
        Self::Bread,
        Self::WheatSeeds,
        Self::CornSeeds,
        Self::CarrotSeeds,
        Self::PumpkinSeeds,
        Self::Wheat,
        Self::Corn,
        Self::Carrot,
        Self::Pumpkin,
        Self::Wood,
        Self::Stone,
        Self::Clay,
        Self::Worm,
        Self::Potato,
        Self::OldCoin,
        Self::Crystal,
        Self::Milk,
        Self::Egg,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Axe => "Machado",
            Self::Hoe => "Enxada",
            Self::WateringCan => "Regador",
            Self::Shovel => "Pá",
            Self::Bread => "Pão",
            Self::WheatSeeds => "Sementes de trigo",
            Self::CornSeeds => "Sementes de milho",
            Self::CarrotSeeds => "Sementes de cenoura",
            Self::PumpkinSeeds => "Sementes de abóbora",
            Self::Wheat => "Trigo",
            Self::Corn => "Milho",
            Self::Carrot => "Cenoura",
            Self::Pumpkin => "Abóbora",
            Self::Wood => "Madeira",
            Self::Stone => "Pedra",
            Self::Clay => "Argila",
            Self::Worm => "Minhoca",
            Self::Potato => "Batata",
            Self::OldCoin => "Moeda antiga",
            Self::Crystal => "Cristal",
            Self::Milk => "Leite",
            Self::Egg => "Ovo",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Axe => "machado",
            Self::Hoe => "enxada",
            Self::WateringCan => "regador",
            Self::Shovel => "pa",
            Self::Bread => "pao",
            Self::WheatSeeds => "sementes-de-trigo",
            Self::CornSeeds => "sementes-de-milho",
            Self::CarrotSeeds => "sementes-de-cenoura",
            Self::PumpkinSeeds => "sementes-de-abobora",
            Self::Wheat => "trigo",
            Self::Corn => "milho",
            Self::Carrot => "cenoura",
            Self::Pumpkin => "abobora",
            Self::Wood => "madeira",
            Self::Stone => "pedra",
            Self::Clay => "argila",
            Self::Worm => "minhoca",
            Self::Potato => "batata",
            Self::OldCoin => "moeda-antiga",
            Self::Crystal => "cristal",
            Self::Milk => "leite",
            Self::Egg => "ovo",
        }
    }

    pub fn from_key(key: &str) -> Option<Item> {
        Self::ALL.into_iter().find(|item| item.key() == key)
    }

    pub fn is_tool(self) -> bool {
        matches!(
            self,
            Self::Axe | Self::Hoe | Self::WateringCan | Self::Shovel
        )
    }

    pub fn stack_limit(self) -> u16 {
        if self.is_tool() {
            TOOL_STACK
        } else {
            GOODS_STACK
        }
    }

    pub fn crop(self) -> Option<CropKind> {
        match self {
            Self::WheatSeeds => Some(CropKind::Wheat),
            Self::CornSeeds => Some(CropKind::Corn),
            Self::CarrotSeeds => Some(CropKind::Carrot),
            Self::PumpkinSeeds => Some(CropKind::Pumpkin),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_comes_back_from_its_key() {
        for item in Item::ALL {
            assert_eq!(Item::from_key(item.key()), Some(item));
        }
    }

    #[test]
    fn tools_never_stack_and_goods_do() {
        assert_eq!(Item::Axe.stack_limit(), 1);
        assert!(Item::Wood.stack_limit() > 1);
    }

    #[test]
    fn every_seed_grows_its_own_crop_and_nothing_else_is_planted() {
        let planted: Vec<Item> = Item::ALL
            .into_iter()
            .filter(|item| item.crop().is_some())
            .collect();
        assert_eq!(
            planted,
            [
                Item::WheatSeeds,
                Item::CornSeeds,
                Item::CarrotSeeds,
                Item::PumpkinSeeds
            ]
        );
    }
}
