use std::sync::Arc;

use crate::domain::generation::{GenerationStage, generate_world};
use crate::domain::progress::Progress;
use crate::domain::seed::Seed;
use crate::domain::world::WorldMap;

use super::ports::{ArchiveError, ProgressArchive, SeedSource, StoredWorld, WorldArchive};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldOrigin {
    Loaded,
    Regenerated,
    Created,
}

pub struct OpenedWorld {
    pub map: WorldMap,
    pub origin: WorldOrigin,
    pub progress: Option<Progress>,
}

#[derive(Clone)]
pub struct WorldSource {
    archive: Arc<dyn WorldArchive + Send + Sync>,
    diary: Arc<dyn ProgressArchive + Send + Sync>,
    seeds: Arc<dyn SeedSource + Send + Sync>,
}

impl WorldSource {
    pub fn new(
        archive: impl WorldArchive + Send + Sync + 'static,
        diary: impl ProgressArchive + Send + Sync + 'static,
        seeds: impl SeedSource + Send + Sync + 'static,
    ) -> WorldSource {
        WorldSource {
            archive: Arc::new(archive),
            diary: Arc::new(diary),
            seeds: Arc::new(seeds),
        }
    }

    pub fn open(
        &self,
        report: &mut dyn FnMut(GenerationStage),
    ) -> Result<OpenedWorld, ArchiveError> {
        let mut opened = open_world(self.archive.as_ref(), self.seeds.as_ref(), report)?;
        if opened.origin == WorldOrigin::Loaded {
            opened.progress = self.diary.load()?;
        } else {
            self.diary.discard()?;
        }
        Ok(opened)
    }

    pub fn save_progress(&self, progress: &Progress) -> Result<(), ArchiveError> {
        self.diary.save(progress)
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
            progress: None,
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
    Ok(OpenedWorld {
        map,
        origin,
        progress: None,
    })
}
