mod parser;
mod writer;

pub use parser::{ParsedWorld, parse};
pub use writer::{write_seed_only, write_world};

const MAGIC: &str = "AADRM";
const VERSION: &str = "1";
const SEED_KEY: &str = "semente";
const GENERATED_FROM_KEY: &str = "mapa gerado pela semente";
const WIDTH_KEY: &str = "largura";
const HEIGHT_KEY: &str = "altura";
const LEGEND_SECTION: &str = "legenda";
const PLACES_SECTION: &str = "lugares";
const TREASURES_SECTION: &str = "tesouros";
const MAP_SECTION: &str = "mapa";
const NOTE_MARK: char = '#';
