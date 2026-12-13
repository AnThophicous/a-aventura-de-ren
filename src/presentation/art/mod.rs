mod brush;
mod buildings;
mod ren;
mod scenery;
mod terrain;

pub use scenery::Sprite;
pub use terrain::Terrain;

use buildings::Buildings;
use ren::RenSprites;
use scenery::Scenery;

use super::font::Font;

pub struct Art {
    pub font: Font,
    pub scenery: Scenery,
    pub buildings: Buildings,
    pub ren: RenSprites,
}

impl Art {
    pub fn load() -> Art {
        Art {
            font: Font::load(),
            scenery: Scenery::paint(),
            buildings: Buildings::paint(),
            ren: RenSprites::paint(),
        }
    }
}
