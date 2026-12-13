#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod application;
mod domain;
mod infrastructure;
mod presentation;

use std::process::ExitCode;
use std::sync::Arc;

use application::ports::{ArchiveError, Library};
use infrastructure::catalog::FolderCatalog;
use infrastructure::data_folder::DataFolder;

fn main() -> ExitCode {
    let library = DataFolder::locate()
        .map(|folder| Arc::new(FolderCatalog::new(folder.into_root())) as Library)
        .ok_or(ArchiveError::NoDataFolder);
    match presentation::shell::run(library) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("{reason}");
            ExitCode::FAILURE
        }
    }
}
