use crate::application::ports::{Library, WorldSummary};

use super::loading::Loading;
use super::menu::{Menu, Pick};
use super::title::{Title, paint_sunset};
use super::{Flow, Screen};
use crate::presentation::art::Art;
use crate::presentation::controls::Controls;
use crate::presentation::display::{SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

const HEADING: &str = "Seus mundos";
const HEADING_TOP: i32 = 24;
const LIST_TOP: i32 = 58;
const MOST_SHOWN: usize = 9;
const HELP: &str = "Enter entra no mundo — Esc volta";

pub struct Shelf {
    library: Library,
    worlds: Vec<WorldSummary>,
    menu: Menu,
    seconds: f32,
}

impl Shelf {
    pub fn new(library: Library) -> Shelf {
        let worlds: Vec<WorldSummary> = library.worlds().into_iter().take(MOST_SHOWN).collect();
        let labels = worlds
            .iter()
            .map(|world| match world.day {
                Some(day) => format!("{}  —  dia {day}", world.name),
                None => world.name.clone(),
            })
            .collect();
        Shelf {
            library,
            worlds,
            menu: Menu::new(labels),
            seconds: 0.0,
        }
    }

    pub fn step(&mut self, controls: &mut Controls, seconds: f32) -> Flow {
        self.seconds += seconds;
        match self.menu.step(controls) {
            Pick::Nothing => Flow::Stay,
            Pick::Back => Flow::Go(Screen::Title(Title::new(self.library.clone()))),
            Pick::Chosen(index) => {
                let source = self.library.open(&self.worlds[index].name);
                Flow::Go(Screen::Loading(Loading::start(
                    source,
                    self.library.clone(),
                )))
            }
        }
    }

    pub fn draw(&self, canvas: &mut Image, art: &Art) {
        paint_sunset(canvas, self.seconds);
        canvas.shade_rect(0, 0, SCREEN_WIDTH, SCREEN_HEIGHT);
        let heading_left = (SCREEN_WIDTH - art.font.width_of(HEADING) * 2) / 2;
        art.font
            .draw_scaled(canvas, HEADING, (heading_left, HEADING_TOP), Ink::Paper, 2);
        self.menu.draw(canvas, art, LIST_TOP, self.seconds);
        if let Some(seed) = self
            .worlds
            .get(self.menu.chosen())
            .and_then(|world| world.seed.as_ref())
        {
            let note = format!("semente {seed}");
            let left = (SCREEN_WIDTH - art.font.width_of(&note)) / 2;
            art.font
                .draw(canvas, &note, (left, SCREEN_HEIGHT - 44), Ink::Mist);
        }
        let left = (SCREEN_WIDTH - art.font.width_of(HELP)) / 2;
        art.font
            .draw(canvas, HELP, (left, SCREEN_HEIGHT - 26), Ink::Mist);
    }
}
