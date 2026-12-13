use std::fmt;

use crate::domain::seed::Seed;
use crate::domain::world::WorldMap;

pub enum StoredWorld {
    Missing,
    Ready(WorldMap),
    Outdated(Seed),
}

pub trait WorldArchive {
    fn load(&self) -> Result<StoredWorld, ArchiveError>;
    fn save(&self, world: &WorldMap) -> Result<(), ArchiveError>;
}

pub trait SeedSource {
    fn fresh_seed(&self) -> Seed;
}

#[derive(Debug)]
pub enum ArchiveError {
    Io(String),
    Damaged { line: usize, reason: String },
}

impl fmt::Display for ArchiveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(reason) => write!(formatter, "Não consegui ler nem gravar o mundo: {reason}"),
            Self::Damaged { line, reason } => write!(
                formatter,
                "O arquivo do mundo tem um problema na linha {line}: {reason}"
            ),
        }
    }
}
