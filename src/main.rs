#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod application;
mod domain;
mod infrastructure;
mod presentation;

use std::process::ExitCode;

use application::ports::ArchiveError;
use application::world_opening::WorldSource;
use infrastructure::data_folder::DataFolder;
use infrastructure::entropy::SystemEntropy;
use infrastructure::world_file::WorldFile;

fn main() -> ExitCode {
    let source = DataFolder::locate()
        .map(|folder| WorldSource::new(WorldFile::new(folder.world_file()), SystemEntropy))
        .ok_or(ArchiveError::NoDataFolder);
    match presentation::shell::run(source) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("{reason}");
            ExitCode::FAILURE
        }
    }
}
