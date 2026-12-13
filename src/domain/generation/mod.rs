mod farm;
mod flora;
mod hydrology;
mod names;
mod relief;
mod roads;
mod sites;
mod terrain;
mod treasures;

use crate::domain::animals::Pens;
use crate::domain::geometry::TilePos;
use crate::domain::seed::Seed;
use crate::domain::world::{WORLD_SIZE, WorldMap};

use hydrology::Waters;
use relief::Relief;
use terrain::Terrain;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenerationStage {
    Relief,
    Waters,
    Lands,
    Farm,
    Places,
    Roads,
    Flora,
    Treasures,
}

impl GenerationStage {
    pub const COUNT: usize = 8;
}

pub fn is_on_farm(at: TilePos) -> bool {
    farm::contains(at)
}

pub fn farm_pens() -> Pens {
    farm::pens()
}

pub fn generate_world(seed: Seed, report: &mut dyn FnMut(GenerationStage)) -> WorldMap {
    report(GenerationStage::Relief);
    let relief = Relief::sculpt(seed, WORLD_SIZE);
    report(GenerationStage::Waters);
    let waters = Waters::carve(seed, &relief);
    report(GenerationStage::Lands);
    let mut terrain = Terrain::classify(seed, &relief, &waters);
    report(GenerationStage::Farm);
    let mut landmarks = farm::build(&mut terrain);
    report(GenerationStage::Places);
    landmarks.extend(sites::place(seed, &relief, &waters, &mut terrain));
    report(GenerationStage::Roads);
    let shrines = roads::lay(seed, &relief, &mut terrain, &landmarks);
    landmarks.extend(shrines);
    report(GenerationStage::Flora);
    flora::grow(seed, &relief, &waters, &mut terrain);
    report(GenerationStage::Treasures);
    let treasures = treasures::scatter(seed, &terrain, &landmarks);
    WorldMap::new(seed, terrain.into_tiles(), landmarks, treasures)
}
