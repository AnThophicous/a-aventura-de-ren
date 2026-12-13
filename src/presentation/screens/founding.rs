use crate::application::ports::Library;

use super::failure::Failure;
use super::loading::Loading;
use super::title::{Title, paint_sunset};
use super::{Flow, Screen};
use crate::presentation::art::Art;
use crate::presentation::controls::{Action, Controls};
use crate::presentation::display::{SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

const HEADING: &str = "Mundo novo";
const NAME_LABEL: &str = "Nome do mundo";
const SEED_LABEL: &str = "Semente (deixe em branco para sortear)";
const HELP: &str = "Enter continua — Esc volta";
const NAME_LIMIT: usize = 24;
const SEED_LIMIT: usize = 32;
const BOX_WIDTH: i32 = 240;
const BOX_HEIGHT: i32 = 16;
const CARET_BLINK: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Name,
    Seed,
}

pub struct Founding {
    library: Library,
    name: String,
    seed: String,
    field: Field,
    seconds: f32,
}

impl Founding {
    pub fn new(library: Library) -> Founding {
        let count = library.worlds().len();
        let name = if count == 0 {
            "Meu mundo".to_owned()
        } else {
            format!("Mundo {}", count + 1)
        };
        Founding {
            library,
            name,
            seed: String::new(),
            field: Field::Name,
            seconds: 0.0,
        }
    }

    pub fn step(&mut self, controls: &mut Controls, seconds: f32) -> Flow {
        self.seconds += seconds;
        if controls.take(Action::Back) {
            return Flow::Go(Screen::Title(Title::new(self.library.clone())));
        }
        let (text, limit) = match self.field {
            Field::Name => (&mut self.name, NAME_LIMIT),
            Field::Seed => (&mut self.seed, SEED_LIMIT),
        };
        for letter in controls.take_typed().chars() {
            if text.chars().count() < limit {
                text.push(letter);
            }
        }
        if controls.take(Action::Erase) {
            text.pop();
        }
        if !controls.take(Action::Confirm) {
            return Flow::Stay;
        }
        match self.field {
            Field::Name => {
                self.field = Field::Seed;
                Flow::Stay
            }
            Field::Seed => match self.library.create(&self.name, &self.seed) {
                Ok(source) => Flow::Go(Screen::Loading(Loading::start(
                    source,
                    self.library.clone(),
                ))),
                Err(error) => Flow::Go(Screen::Failure(Failure::new(
                    &error,
                    None,
                    Some(self.library.clone()),
                ))),
            },
        }
    }

    pub fn draw(&self, canvas: &mut Image, art: &Art) {
        paint_sunset(canvas, self.seconds);
        canvas.shade_rect(0, 0, SCREEN_WIDTH, SCREEN_HEIGHT);
        let heading_left = (SCREEN_WIDTH - art.font.width_of(HEADING) * 2) / 2;
        art.font
            .draw_scaled(canvas, HEADING, (heading_left, 30), Ink::Paper, 2);
        self.draw_field(
            canvas,
            art,
            (NAME_LABEL, &self.name),
            84,
            self.field == Field::Name,
        );
        self.draw_field(
            canvas,
            art,
            (SEED_LABEL, &self.seed),
            134,
            self.field == Field::Seed,
        );
        let left = (SCREEN_WIDTH - art.font.width_of(HELP)) / 2;
        art.font
            .draw(canvas, HELP, (left, SCREEN_HEIGHT - 30), Ink::Mist);
    }

    fn draw_field(
        &self,
        canvas: &mut Image,
        art: &Art,
        field: (&str, &str),
        top: i32,
        is_active: bool,
    ) {
        let (label, text) = field;
        let left = (SCREEN_WIDTH - BOX_WIDTH) / 2;
        art.font.draw(
            canvas,
            label,
            (left, top),
            if is_active { Ink::Sun2 } else { Ink::Mist },
        );
        let box_top = top + 15;
        canvas.fill_rect(left, box_top, BOX_WIDTH, BOX_HEIGHT, Ink::Outline);
        let frame = if is_active { Ink::Sun1 } else { Ink::Dusk };
        canvas.fill_rect(left, box_top + BOX_HEIGHT - 1, BOX_WIDTH, 1, frame);
        art.font.draw(canvas, text, (left + 4, box_top), Ink::Paper);
        let shows_caret = is_active && (self.seconds / CARET_BLINK) as i32 % 2 == 0;
        if shows_caret {
            let caret = left + 5 + art.font.width_of(text);
            canvas.fill_rect(caret, box_top + 3, 1, 9, Ink::Sun2);
        }
    }
}
