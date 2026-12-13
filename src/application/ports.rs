use std::fmt;
use std::sync::Arc;

use crate::domain::progress::Progress;
use crate::domain::seed::Seed;
use crate::domain::world::WorldMap;

use super::world_opening::WorldSource;

pub enum StoredWorld {
    Missing,
    Ready(WorldMap),
    Outdated(Seed),
}

pub trait WorldArchive {
    fn load(&self) -> Result<StoredWorld, ArchiveError>;
    fn save(&self, world: &WorldMap) -> Result<(), ArchiveError>;
    fn location(&self) -> String;
}

pub trait SeedSource {
    fn fresh_seed(&self) -> Seed;
}

pub trait ProgressArchive {
    fn load(&self) -> Result<Option<Progress>, ArchiveError>;
    fn save(&self, progress: &Progress) -> Result<(), ArchiveError>;
    fn discard(&self) -> Result<(), ArchiveError>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldSummary {
    pub name: String,
    pub day: Option<u32>,
    pub seed: Option<String>,
}

pub trait WorldCatalog {
    fn worlds(&self) -> Vec<WorldSummary>;
    fn open(&self, name: &str) -> WorldSource;
    fn create(&self, name: &str, seed: &str) -> Result<WorldSource, ArchiveError>;
}

pub type Library = Arc<dyn WorldCatalog + Send + Sync>;

#[derive(Debug)]
pub enum ArchiveError {
    NoDataFolder,
    Io(String),
    Damaged { line: usize, reason: String },
    DamagedProgress { line: usize, reason: String },
}

impl fmt::Display for ArchiveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDataFolder => write!(
                formatter,
                "O sistema não informou a pasta de dados do usuário, então não há onde guardar o mundo."
            ),
            Self::Io(reason) => write!(formatter, "Não consegui ler nem gravar o mundo: {reason}"),
            Self::Damaged { line, reason } => write!(
                formatter,
                "O arquivo do mundo tem um problema na linha {line}: {reason}"
            ),
            Self::DamagedProgress { line, reason } => write!(
                formatter,
                "O arquivo de progresso tem um problema na linha {line}: {reason}"
            ),
        }
    }
}
