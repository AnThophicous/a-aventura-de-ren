use std::env;
use std::path::PathBuf;

const WORLD_FILE: &str = "mundo.aadrm";

pub struct DataFolder {
    root: PathBuf,
}

impl DataFolder {
    pub fn locate() -> Option<DataFolder> {
        platform_root().map(|root| DataFolder { root })
    }

    pub fn world_file(&self) -> PathBuf {
        self.root.join(WORLD_FILE)
    }
}

#[cfg(target_os = "windows")]
fn platform_root() -> Option<PathBuf> {
    absolute_variable("APPDATA").map(|roaming| roaming.join("A Aventura de Ren"))
}

#[cfg(target_os = "macos")]
fn platform_root() -> Option<PathBuf> {
    absolute_variable("HOME").map(|home| {
        home.join("Library")
            .join("Application Support")
            .join("A Aventura de Ren")
    })
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn platform_root() -> Option<PathBuf> {
    absolute_variable("XDG_DATA_HOME")
        .or_else(|| absolute_variable("HOME").map(|home| home.join(".local").join("share")))
        .map(|data| data.join("a-aventura-de-ren"))
}

fn absolute_variable(name: &str) -> Option<PathBuf> {
    env::var_os(name)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}
