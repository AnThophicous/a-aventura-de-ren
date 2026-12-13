use std::cmp::Reverse;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::application::ports::{ArchiveError, WorldCatalog, WorldSummary};
use crate::application::world_opening::WorldSource;

use super::aadrm;
use super::entropy::SystemEntropy;
use super::files::write_atomically;
use super::progress_file::ProgressFile;
use super::world_file::WorldFile;

const WORLDS: &str = "mundos";
const WORLD_FILE: &str = "mundo.aadrm";
const PROGRESS_FILE: &str = "progresso.aadrp";
const FIRST_WORLD: &str = "Meu mundo";
const FALLBACK_NAME: &str = "Mundo novo";
const NAME_LIMIT: usize = 24;
const FORBIDDEN: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
const PEEK_LINES: usize = 24;
const DAY_KEY: &str = "dia";
const SEED_KEY: &str = "semente";

pub struct FolderCatalog {
    root: PathBuf,
}

impl FolderCatalog {
    pub fn new(root: PathBuf) -> FolderCatalog {
        let catalog = FolderCatalog { root };
        catalog.adopt_lone_world();
        catalog
    }

    fn folder_of(&self, name: &str) -> PathBuf {
        self.root.join(WORLDS).join(name)
    }

    fn adopt_lone_world(&self) {
        let lone = self.root.join(WORLD_FILE);
        let home = self.folder_of(FIRST_WORLD);
        if lone.is_file() && !home.join(WORLD_FILE).exists() && fs::create_dir_all(&home).is_ok() {
            let _ = fs::rename(&lone, home.join(WORLD_FILE));
        }
    }
}

impl WorldCatalog for FolderCatalog {
    fn worlds(&self) -> Vec<WorldSummary> {
        let Ok(entries) = fs::read_dir(self.root.join(WORLDS)) else {
            return Vec::new();
        };
        let mut found: Vec<(WorldSummary, SystemTime)> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.is_dir())
            .filter_map(|folder| summarize(&folder))
            .collect();
        found.sort_by_key(|(_, touched)| Reverse(*touched));
        found.into_iter().map(|(summary, _)| summary).collect()
    }

    fn open(&self, name: &str) -> WorldSource {
        let folder = self.folder_of(name);
        WorldSource::new(
            WorldFile::new(folder.join(WORLD_FILE)),
            ProgressFile::new(folder.join(PROGRESS_FILE)),
            SystemEntropy,
        )
    }

    fn create(&self, name: &str, seed: &str) -> Result<WorldSource, ArchiveError> {
        let base = tidy_name(name);
        let name = (1..)
            .map(|copy| {
                if copy == 1 {
                    base.clone()
                } else {
                    format!("{base} {copy}")
                }
            })
            .find(|candidate| !self.folder_of(candidate).exists())
            .expect("sempre sobra um nome livre");
        let folder = self.folder_of(&name);
        fs::create_dir_all(&folder).map_err(io_failure)?;
        let seed = seed.trim();
        if !seed.is_empty() {
            write_atomically(
                &folder.join(WORLD_FILE),
                aadrm::write_seed_only(seed).as_bytes(),
            )
            .map_err(io_failure)?;
        }
        Ok(self.open(&name))
    }
}

pub fn tidy_name(raw: &str) -> String {
    let kept: String = raw
        .chars()
        .filter(|letter| !FORBIDDEN.contains(letter) && !letter.is_control())
        .take(NAME_LIMIT)
        .collect();
    let trimmed = kept.trim().trim_start_matches('.').trim();
    if trimmed.is_empty() {
        FALLBACK_NAME.to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn summarize(folder: &Path) -> Option<(WorldSummary, SystemTime)> {
    let name = folder.file_name()?.to_string_lossy().into_owned();
    let world = folder.join(WORLD_FILE);
    let progress = folder.join(PROGRESS_FILE);
    let touched = [&progress, &world, &folder.to_path_buf()]
        .iter()
        .filter_map(|path| fs::metadata(path).and_then(|data| data.modified()).ok())
        .max()?;
    let summary = WorldSummary {
        name,
        day: peek(&progress, DAY_KEY).and_then(|value| value.parse().ok()),
        seed: peek(&world, SEED_KEY),
    };
    Some((summary, touched))
}

fn peek(path: &Path, key: &str) -> Option<String> {
    let file = fs::File::open(path).ok()?;
    BufReader::new(file)
        .lines()
        .take(PEEK_LINES)
        .map_while(Result::ok)
        .find_map(|line| {
            let (found, value) = line.split_once(':')?;
            found
                .trim()
                .eq_ignore_ascii_case(key)
                .then(|| value.trim().to_owned())
        })
}

fn io_failure(error: io::Error) -> ArchiveError {
    ArchiveError::Io(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(label: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("aventura-de-ren-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn names_lose_what_folders_cannot_hold() {
        assert_eq!(tidy_name("  Sítio/Feliz?  "), "SítioFeliz");
        assert_eq!(tidy_name("..."), FALLBACK_NAME);
        assert_eq!(tidy_name(&"a".repeat(40)).chars().count(), NAME_LIMIT);
    }

    #[test]
    fn new_worlds_keep_their_seed_and_never_clash() {
        let root = scratch("criar");
        let catalog = FolderCatalog::new(root.clone());
        catalog.create("Roça", "12345").unwrap();
        catalog.create("Roça", "").unwrap();
        let mut names: Vec<String> = catalog
            .worlds()
            .into_iter()
            .map(|world| world.name)
            .collect();
        names.sort();
        assert_eq!(names, ["Roça", "Roça 2"]);
        let seeded = catalog
            .worlds()
            .into_iter()
            .find(|world| world.name == "Roça")
            .unwrap();
        assert_eq!(seeded.seed.as_deref(), Some("12345"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_old_single_world_moves_into_the_shelf() {
        let root = scratch("adotar");
        fs::write(root.join(WORLD_FILE), "AADRM 1\nsemente: 7\n").unwrap();
        let catalog = FolderCatalog::new(root.clone());
        assert!(!root.join(WORLD_FILE).exists());
        let worlds = catalog.worlds();
        assert_eq!(worlds.len(), 1);
        assert_eq!(worlds[0].name, FIRST_WORLD);
        fs::remove_dir_all(root).unwrap();
    }
}
