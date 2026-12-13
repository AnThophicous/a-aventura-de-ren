use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use crate::application::ports::{ArchiveError, StoredWorld, WorldArchive};
use crate::domain::world::WorldMap;

use super::aadrm::{self, ParsedWorld};

const STAGING_SUFFIX: &str = ".gravando";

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

fn decode(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes)
        .unwrap_or_else(|error| error.into_bytes().into_iter().map(char::from).collect())
}

fn write_atomically(path: &Path, contents: &[u8]) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut staging_name = OsString::from(path.as_os_str());
    staging_name.push(STAGING_SUFFIX);
    let staging = PathBuf::from(staging_name);
    let written = write_synced(&staging, contents).and_then(|()| fs::rename(&staging, path));
    if written.is_err() {
        let _ = fs::remove_file(&staging);
    }
    written
}

fn write_synced(path: &Path, contents: &[u8]) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(contents)?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_saved_in_latin_1_is_still_understood() {
        assert_eq!(decode(vec![b'P', b'o', 0xE7, b'o']), "Poço");
    }

    #[test]
    fn utf_8_text_is_kept_as_is() {
        assert_eq!(decode("Poço".as_bytes().to_vec()), "Poço");
    }
}
