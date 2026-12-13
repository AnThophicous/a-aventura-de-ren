use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const STAGING_SUFFIX: &str = ".gravando";

pub fn decode(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes)
        .unwrap_or_else(|error| error.into_bytes().into_iter().map(char::from).collect())
}

pub fn write_atomically(path: &Path, contents: &[u8]) -> io::Result<()> {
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
