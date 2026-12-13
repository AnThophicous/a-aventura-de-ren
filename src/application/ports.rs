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
    fn location(&self) -> String;
}

pub trait SeedSource {
    fn fresh_seed(&self) -> Seed;
}

#[derive(Debug)]
pub enum ArchiveError {
    NoDataFolder,
    Io(String),
    Damaged { line: usize, reason: String },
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
        }
    }
}
