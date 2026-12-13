use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use crate::application::ports::{ArchiveError, StoredWorld, WorldArchive};
use crate::domain::world::WorldMap;

use super::aadrm::{self, ParsedWorld};
use super::files::{decode, write_atomically};

pub struct WorldFile {
    path: PathBuf,
}

impl WorldFile {
    pub fn new(path: PathBuf) -> WorldFile {
        WorldFile { path }
    }
}

impl WorldArchive for WorldFile {
    fn load(&self) -> Result<StoredWorld, ArchiveError> {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(StoredWorld::Missing),
            Err(error) => return Err(ArchiveError::Io(error.to_string())),
        };
        let text = decode(bytes);
        if text.trim().is_empty() {
            return Ok(StoredWorld::Missing);
        }
        match aadrm::parse(&text) {
            Ok(ParsedWorld::Complete(map)) => Ok(StoredWorld::Ready(map)),
            Ok(ParsedWorld::Outdated(seed)) => Ok(StoredWorld::Outdated(seed)),
            Err(error) => Err(ArchiveError::Damaged {
                line: error.line,
                reason: error.reason,
            }),
        }
    }

    fn save(&self, world: &WorldMap) -> Result<(), ArchiveError> {
        write_atomically(&self.path, aadrm::write_world(world).as_bytes())
            .map_err(|error| ArchiveError::Io(error.to_string()))
    }

    fn location(&self) -> String {
        self.path.display().to_string()
    }
}
