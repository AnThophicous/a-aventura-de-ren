use crate::presentation::art::Art;
use crate::presentation::controls::Controls;
use crate::presentation::display::{SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

use super::super::menu::{Menu, Pick};

const HEADING: &str = "Pausa";
const CHOICES: [&str; 3] = [
    "Voltar a brincar",
    "Salvar e ir ao menu",
    "Salvar e fechar o jogo",
];

pub enum Choice {
    Resume,
    ToMenu,
    Quit,
}

pub struct Pause {
    menu: Menu,
}

impl Pause {
    pub fn new() -> Pause {
        Pause {
            menu: Menu::new(CHOICES.iter().map(|choice| (*choice).to_owned()).collect()),
        }
    }

    pub fn step(&mut self, controls: &mut Controls) -> Option<Choice> {
        match self.menu.step(controls) {
            Pick::Nothing => None,
            Pick::Back | Pick::Chosen(0) => Some(Choice::Resume),
            Pick::Chosen(1) => Some(Choice::ToMenu),
            Pick::Chosen(_) => Some(Choice::Quit),
        }
    }

    pub fn draw(&self, canvas: &mut Image, art: &Art, seconds: f32) {
        canvas.shade_rect(0, 0, SCREEN_WIDTH, SCREEN_HEIGHT);
        canvas.shade_rect(0, 0, SCREEN_WIDTH, SCREEN_HEIGHT);
        let left = (SCREEN_WIDTH - art.font.width_of(HEADING) * 2) / 2;
        art.font
            .draw_scaled(canvas, HEADING, (left, 70), Ink::Paper, 2);
        self.menu.draw(canvas, art, 120, seconds);
    }
}
