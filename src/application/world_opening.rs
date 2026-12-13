use std::sync::Arc;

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

#[derive(Clone)]
pub struct WorldSource {
    archive: Arc<dyn WorldArchive + Send + Sync>,
    seeds: Arc<dyn SeedSource + Send + Sync>,
}

impl WorldSource {
    pub fn new(
        archive: impl WorldArchive + Send + Sync + 'static,
        seeds: impl SeedSource + Send + Sync + 'static,
    ) -> WorldSource {
        WorldSource {
            archive: Arc::new(archive),
            seeds: Arc::new(seeds),
        }
    }

    pub fn open(
        &self,
        report: &mut dyn FnMut(GenerationStage),
    ) -> Result<OpenedWorld, ArchiveError> {
        open_world(self.archive.as_ref(), self.seeds.as_ref(), report)
    }

    pub fn location(&self) -> String {
        self.archive.location()
    }
}

fn open_world(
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
