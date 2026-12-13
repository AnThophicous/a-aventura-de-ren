mod application;
mod domain;
mod infrastructure;
mod presentation;

use std::process::ExitCode;
use std::time::Instant;

use application::world_opening::open_world;
use infrastructure::data_folder::DataFolder;
use infrastructure::entropy::SystemEntropy;
use infrastructure::world_file::WorldFile;
use presentation::console;

fn main() -> ExitCode {
    let Some(folder) = DataFolder::locate() else {
        console::report_failure("Não encontrei a pasta de dados do sistema para guardar o mundo.");
        return ExitCode::FAILURE;
    };
    let archive = WorldFile::new(folder.world_file());
    let started = Instant::now();
    match open_world(&archive, &SystemEntropy, &mut console::announce) {
        Ok(opened) => {
            console::summarize(&opened, started.elapsed());
            ExitCode::SUCCESS
        }
        Err(error) => {
            console::report_failure(&error.to_string());
            ExitCode::FAILURE
        }
    }
}
