use crate::domain::generation::{GenerationStage, generate_world};
use crate::domain::seed::Seed;
use crate::domain::world::WorldMap;

use super::ports::{ArchiveError, SeedSource, StoredWorld, WorldArchive};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldOrigin {
    Loaded,
    Regenerated,
    Created,
}

pub struct OpenedWorld {
    pub map: WorldMap,
    pub origin: WorldOrigin,
}

pub fn open_world(
    archive: &dyn WorldArchive,
    seeds: &dyn SeedSource,
    report: &mut dyn FnMut(GenerationStage),
) -> Result<OpenedWorld, ArchiveError> {
    match archive.load()? {
        StoredWorld::Ready(map) => Ok(OpenedWorld {
            map,
            origin: WorldOrigin::Loaded,
        }),
        StoredWorld::Outdated(seed) => create(archive, seed, WorldOrigin::Regenerated, report),
        StoredWorld::Missing => create(archive, seeds.fresh_seed(), WorldOrigin::Created, report),
    }
}

fn create(
    archive: &dyn WorldArchive,
    seed: Seed,
    origin: WorldOrigin,
    report: &mut dyn FnMut(GenerationStage),
) -> Result<OpenedWorld, ArchiveError> {
    let map = generate_world(seed, report);
    archive.save(&map)?;
    Ok(OpenedWorld { map, origin })
}
