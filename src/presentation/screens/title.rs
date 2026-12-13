use crate::application::ports::{Library, WorldSummary};

use super::founding::Founding;
use super::loading::Loading;
use super::menu::{Menu, Pick};
use super::shelf::Shelf;
use super::{Flow, Screen};
use crate::presentation::art::Art;
use crate::presentation::art::bayer;
use crate::presentation::controls::Controls;
use crate::presentation::display::{SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

const TITLE: &str = "A Aventura de Ren!";
const TITLE_SCALE: i32 = 2;
const TITLE_TOP: i32 = 40;
const MENU_TOP: i32 = 112;
const DEDICATION: &str = "Para o Rick, com carinho — amigo secreto do servidor dos programadores";
const FOOTER_RISE: i32 = 20;
const VERSION_MARGIN: i32 = 6;
const HORIZON: i32 = 182;
const SKY: [Ink; 7] = [
    Ink::Night,
    Ink::Dusk,
    Ink::Roof0,
    Ink::Roof1,
    Ink::Coral1,
    Ink::Orange,
    Ink::Sun1,
];
const STARS: [(i32, i32); 9] = [
    (40, 14),
    (92, 30),
    (150, 9),
    (210, 24),
    (268, 12),
    (330, 28),
    (388, 8),
    (432, 22),
    (462, 40),
];

enum Choice {
    Continue,
    Worlds,
    NewWorld,
    Quit,
}

pub struct Title {
    library: Library,
    worlds: Vec<WorldSummary>,
    menu: Menu,
    choices: Vec<Choice>,
    seconds: f32,
}

impl Title {
    pub fn new(library: Library) -> Title {
        let worlds = library.worlds();
        let choices = if worlds.is_empty() {
            vec![Choice::NewWorld, Choice::Quit]
        } else {
            vec![
                Choice::Continue,
                Choice::Worlds,
                Choice::NewWorld,
                Choice::Quit,
            ]
        };
        let labels = choices
            .iter()
            .map(|choice| match choice {
                Choice::Continue => format!("Continuar: {}", worlds[0].name),
                Choice::Worlds => "Mundos".to_owned(),
                Choice::NewWorld => "Mundo novo".to_owned(),
                Choice::Quit => "Sair".to_owned(),
            })
            .collect();
        Title {
            library,
            worlds,
            menu: Menu::new(labels),
            choices,
            seconds: 0.0,
        }
    }

    pub fn step(&mut self, controls: &mut Controls, seconds: f32) -> Flow {
        self.seconds += seconds;
        let Pick::Chosen(index) = self.menu.step(controls) else {
            return Flow::Stay;
        };
        let library = self.library.clone();
        match self.choices[index] {
            Choice::Continue => {
                let source = library.open(&self.worlds[0].name);
                Flow::Go(Screen::Loading(Loading::start(source, library)))
            }
            Choice::Worlds => Flow::Go(Screen::Shelf(Shelf::new(library))),
            Choice::NewWorld => Flow::Go(Screen::Founding(Founding::new(library))),
            Choice::Quit => Flow::Quit,
        }
    }

    pub fn draw(&self, canvas: &mut Image, art: &Art) {
        paint_sunset(canvas, self.seconds);
        let width = art.font.width_of(TITLE) * TITLE_SCALE;
        let left = (SCREEN_WIDTH - width) / 2;
        art.font.draw_scaled(
            canvas,
            TITLE,
            (left + 2, TITLE_TOP + 2),
            Ink::Outline,
            TITLE_SCALE,
        );
        art.font
            .draw_scaled(canvas, TITLE, (left, TITLE_TOP), Ink::Paper, TITLE_SCALE);
        self.menu.draw(canvas, art, MENU_TOP, self.seconds);
        let dedication_left = (SCREEN_WIDTH - art.font.width_of(DEDICATION)) / 2;
        let footer = SCREEN_HEIGHT - FOOTER_RISE;
        art.font.draw(
            canvas,
            DEDICATION,
            (dedication_left + 1, footer + 1),
            Ink::Outline,
        );
        art.font
            .draw(canvas, DEDICATION, (dedication_left, footer), Ink::Paper);
        let version = format!("v{}", env!("CARGO_PKG_VERSION"));
        let version_left = SCREEN_WIDTH - art.font.width_of(&version) - VERSION_MARGIN;
        art.font
            .draw(canvas, &version, (version_left, footer), Ink::Straw4);
    }
}

pub fn paint_sunset(canvas: &mut Image, seconds: f32) {
    for y in 0..HORIZON {
        let depth = y as f32 / HORIZON as f32 * (SKY.len() - 1) as f32;
        for x in 0..SCREEN_WIDTH {
            let level = depth + bayer(x, y) - 0.5;
            let index = (level.round().max(0.0) as usize).min(SKY.len() - 1);
            canvas.paint(x, y, SKY[index]);
        }
    }
    for (index, (x, y)) in STARS.iter().enumerate() {
        if ((seconds * 1.3 + index as f32 * 0.7).sin()) > -0.3 {
            canvas.paint(*x, *y, Ink::Snow);
        }
    }
    let sun = (372, HORIZON - 6);
    for y in -20..=20 {
        for x in -20..=20 {
            let reach = x * x + y * y;
            if reach <= 400 {
                let ink = if reach < 220 { Ink::Sun2 } else { Ink::Sun1 };
                canvas.paint(sun.0 + x, sun.1 + y, ink);
            }
        }
    }
    for x in 0..SCREEN_WIDTH {
        let far =
            HORIZON - 14 + ((x as f32 / 47.0).sin() * 9.0 + (x as f32 / 19.0).sin() * 4.0) as i32;
        canvas.fill_rect(x, far, 1, SCREEN_HEIGHT - far, Ink::Moss1);
        let near = HORIZON + 10 + ((x as f32 / 71.0 + 1.0).sin() * 8.0) as i32;
        canvas.fill_rect(x, near, 1, SCREEN_HEIGHT - near, Ink::Leaf1);
        let field = SCREEN_HEIGHT - 34 + ((x as f32 / 90.0).sin() * 3.0) as i32;
        let stalk = if (x + (seconds * 3.0) as i32) % 3 == 0 {
            Ink::Straw0
        } else {
            Ink::Straw1
        };
        canvas.fill_rect(x, field, 1, SCREEN_HEIGHT - field, stalk);
    }
    paint_farmhouse(canvas, (96, HORIZON + 4));
}

fn paint_farmhouse(canvas: &mut Image, base: (i32, i32)) {
    let (x, y) = base;
    canvas.fill_rect(x, y - 14, 34, 14, Ink::Outline);
    for row in 0..9 {
        canvas.fill_rect(x - 3 + row, y - 15 - row, 40 - 2 * row, 1, Ink::Outline);
    }
    canvas.fill_rect(x + 6, y - 10, 4, 4, Ink::Sun2);
    canvas.fill_rect(x + 24, y - 10, 4, 4, Ink::Sun1);
    canvas.fill_rect(x + 27, y - 27, 3, 6, Ink::Outline);
}
