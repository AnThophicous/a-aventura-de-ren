mod failure;
mod founding;
mod journey;
mod loading;
mod menu;
mod shelf;
mod title;

use crate::application::ports::{ArchiveError, Library};

use super::art::Art;
use super::audio::Theme;
use super::controls::Controls;
use super::image::Image;

use failure::Failure;
use founding::Founding;
use journey::Journey;
use loading::Loading;
use shelf::Shelf;
use title::Title;

const NIGHT_THEME_DARKNESS: f32 = 0.3;

pub enum Screen {
    Title(Title),
    Shelf(Shelf),
    Founding(Founding),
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
    pub fn first(library: Result<Library, ArchiveError>) -> Screen {
        match library {
            Ok(library) => Screen::Title(Title::new(library)),
            Err(error) => Screen::Failure(Failure::new(&error, None, None)),
        }
    }

    pub fn step(&mut self, controls: &mut Controls, seconds: f32) -> Flow {
        match self {
            Self::Title(title) => title.step(controls, seconds),
            Self::Shelf(shelf) => shelf.step(controls, seconds),
            Self::Founding(founding) => founding.step(controls, seconds),
            Self::Loading(loading) => loading.step(seconds),
            Self::Failure(failure) => failure.step(controls),
            Self::Journey(journey) => journey.step(controls, seconds),
        }
    }

    pub fn draw(&mut self, canvas: &mut Image, art: &Art) {
        match self {
            Self::Title(title) => title.draw(canvas, art),
            Self::Shelf(shelf) => shelf.draw(canvas, art),
            Self::Founding(founding) => founding.draw(canvas, art),
            Self::Loading(loading) => loading.draw(canvas, art),
            Self::Failure(failure) => failure.draw(canvas, art),
            Self::Journey(journey) => journey.draw(canvas, art),
        }
    }

    pub fn darkness(&self) -> f32 {
        match self {
            Self::Journey(journey) => journey.darkness(),
            _ => 0.0,
        }
    }

    pub fn theme(&self) -> Option<Theme> {
        match self {
            Self::Title(_) | Self::Shelf(_) | Self::Founding(_) | Self::Loading(_) => {
                Some(Theme::Title)
            }
            Self::Failure(_) => None,
            Self::Journey(journey) => Some(if journey.darkness() > NIGHT_THEME_DARKNESS {
                Theme::Night
            } else {
                Theme::Day
            }),
        }
    }

    pub fn farewell(&mut self) {
        if let Self::Journey(journey) = self {
            journey.save();
        }
    }
}
