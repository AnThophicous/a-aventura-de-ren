mod animals;
mod brush;
mod buildings;
mod farmwork;
mod icons;
mod ren;
mod scenery;
mod terrain;

pub use brush::bayer;
pub use icons::ICON_SIZE;
pub use scenery::Sprite;
pub use terrain::Terrain;

use animals::AnimalSprites;
use buildings::Buildings;
use farmwork::Farmwork;
use icons::Icons;
use ren::RenSprites;
use scenery::Scenery;

use super::font::Font;

pub struct Art {
    pub font: Font,
    pub scenery: Scenery,
    pub buildings: Buildings,
    pub ren: RenSprites,
    pub farmwork: Farmwork,
    pub icons: Icons,
    pub animals: AnimalSprites,
}

impl Art {
    pub fn load() -> Art {
        Art {
            font: Font::load(),
            scenery: Scenery::paint(),
            buildings: Buildings::paint(),
            ren: RenSprites::paint(),
            farmwork: Farmwork::paint(),
            icons: Icons::paint(),
            animals: AnimalSprites::paint(),
        }
    }
}
