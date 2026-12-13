mod parser;
mod writer;

pub use parser::parse;
pub use writer::write_progress;

const MAGIC: &str = "AADRP";
const VERSION: &str = "1";
const NOTE_MARK: char = '#';
const DAY_KEY: &str = "dia";
const TIME_KEY: &str = "hora";
const REN_KEY: &str = "ren";
const WATER_KEY: &str = "regador";
const HAND_KEY: &str = "mao";
const EGGS_KEY: &str = "ovos";
const ANIMALS_SECTION: &str = "bichos";
const MISSIONS_SECTION: &str = "missoes";
const PETTED: &str = "carinho";
const FED: &str = "comida";
const MILKED: &str = "leite";
const BAG_SECTION: &str = "bolsa";
const CHANGES_SECTION: &str = "mudancas";
const GARDEN_SECTION: &str = "horta";
const FINDINGS_SECTION: &str = "achados";
const HOLES_SECTION: &str = "buracos";
const EMPTY_PLOT: &str = "vazia";
const WET: &str = "regada";
const DRY: &str = "seca";
const FACINGS: [(&str, crate::domain::ren::Facing); 4] = [
    ("baixo", crate::domain::ren::Facing::Down),
    ("cima", crate::domain::ren::Facing::Up),
    ("esquerda", crate::domain::ren::Facing::Left),
    ("direita", crate::domain::ren::Facing::Right),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::animals::Care;
    use crate::domain::garden::{CropKind, Plant, Plot};
    use crate::domain::geometry::{Point, TilePos};
    use crate::domain::inventory::{SLOTS, Stack};
    use crate::domain::items::Item;
    use crate::domain::progress::Progress;
    use crate::domain::ren::Facing;
    use crate::domain::world::{Feature, Ground, Tile, TreasureKind};

    fn sample() -> Progress {
        let mut slots = [None; SLOTS];
        slots[0] = Some(Stack {
            item: Item::Axe,
            count: 1,
        });
        slots[6] = Some(Stack {
            item: Item::Wood,
            count: 12,
        });
        Progress {
            day: 4,
            minute: 14 * 60 + 25,
            feet: Point::new(16360.5, 16216.0),
            facing: Facing::Left,
            water: 7,
            selected: 0,
            slots,
            alterations: vec![(
                TilePos::new(1013, 1004),
                Tile::compose(Ground::Grass, Feature::Stump).unwrap(),
            )],
            plots: vec![
                (
                    TilePos::new(1013, 1005),
                    Plot {
                        plant: Some(Plant {
                            kind: CropKind::Wheat,
                            age: 2,
                        }),
                        watered: true,
                    },
                ),
                (
                    TilePos::new(1014, 1005),
                    Plot {
                        plant: None,
                        watered: true,
                    },
                ),
            ],
            findings: vec![(TilePos::new(1001, 1020), TreasureKind::Marble)],
            holes: vec![TilePos::new(1010, 1010)],
            eggs: 3,
            cares: vec![
                Care {
                    petted: true,
                    fed: true,
                    milked: false,
                },
                Care::default(),
                Care {
                    petted: false,
                    fed: false,
                    milked: true,
                },
            ],
            tallies: vec![2, 0, 1],
        }
    }

    #[test]
    fn progress_survives_the_round_trip_through_text() {
        let text = write_progress(&sample());
        assert_eq!(parse(&text), Ok(sample()));
    }

    #[test]
    fn the_file_reads_like_a_diary() {
        let text = write_progress(&sample());
        assert!(text.starts_with("AADRP 1\n"));
        assert!(text.contains("dia: 4\nhora: 14:25\n"));
        assert!(text.contains("\n7 madeira 12\n"));
        assert!(text.contains("\n1013 1005 trigo 2 regada\n"));
    }

    #[test]
    fn mistakes_point_to_their_line() {
        let text = write_progress(&sample()).replace("7 madeira 12", "7 madeira doze");
        let error = parse(&text).unwrap_err();
        assert!(error.reason.contains("doze"));
        assert_eq!(text.lines().nth(error.line - 1), Some("7 madeira doze"));
    }

    #[test]
    fn an_unknown_item_is_reported_by_name() {
        let text = write_progress(&sample()).replace("machado", "espada");
        assert!(parse(&text).unwrap_err().reason.contains("espada"));
    }
}
