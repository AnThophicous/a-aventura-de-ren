use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use crate::application::ports::{ArchiveError, ProgressArchive};
use crate::domain::progress::Progress;

use super::aadrp;
use super::files::{decode, write_atomically};

pub struct ProgressFile {
    path: PathBuf,
}

impl ProgressFile {
    pub fn new(path: PathBuf) -> ProgressFile {
        ProgressFile { path }
    }
}

impl ProgressArchive for ProgressFile {
    fn load(&self) -> Result<Option<Progress>, ArchiveError> {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(ArchiveError::Io(error.to_string())),
        };
        let text = decode(bytes);
        if text.trim().is_empty() {
            return Ok(None);
        }
        aadrp::parse(&text)
            .map(Some)
            .map_err(|error| ArchiveError::DamagedProgress {
                line: error.line,
                reason: error.reason,
            })
    }

    fn save(&self, progress: &Progress) -> Result<(), ArchiveError> {
        write_atomically(&self.path, aadrp::write_progress(progress).as_bytes())
            .map_err(|error| ArchiveError::Io(error.to_string()))
    }

    fn discard(&self) -> Result<(), ArchiveError> {
        match fs::remove_file(&self.path) {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                Err(ArchiveError::Io(error.to_string()))
            }
            _ => Ok(()),
        }
    }
}
