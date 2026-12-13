mod failure;
mod journey;
mod loading;

use crate::application::ports::ArchiveError;
use crate::application::world_opening::WorldSource;

use super::art::Art;
use super::controls::Controls;
use super::image::Image;

use failure::Failure;
use journey::Journey;
use loading::Loading;

pub enum Screen {
    Loading(Loading),
    Failure(Failure),
    Journey(Box<Journey>),
}

pub enum Flow {
    Stay,
    Go(Screen),
    Quit,
}

impl Screen {
    pub fn first(source: Result<WorldSource, ArchiveError>) -> Screen {
        match source {
            Ok(source) => Screen::Loading(Loading::start(source)),
            Err(error) => Screen::Failure(Failure::new(&error, None)),
        }
    }

    pub fn step(&mut self, controls: &mut Controls, seconds: f32) -> Flow {
        match self {
            Self::Loading(loading) => loading.step(seconds),
            Self::Failure(failure) => failure.step(controls),
            Self::Journey(journey) => journey.step(controls, seconds),
        }
    }

    pub fn draw(&mut self, canvas: &mut Image, art: &Art) {
        match self {
            Self::Loading(loading) => loading.draw(canvas, art),
            Self::Failure(failure) => failure.draw(canvas, art),
            Self::Journey(journey) => journey.draw(canvas, art),
        }
    }

    pub fn darkness(&self) -> f32 {
        match self {
            Self::Journey(journey) => journey.darkness(),
            Self::Loading(_) | Self::Failure(_) => 0.0,
        }
    }
}
