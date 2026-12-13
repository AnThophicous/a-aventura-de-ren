use crate::presentation::art::Art;
use crate::presentation::controls::{Action, Controls};
use crate::presentation::display::SCREEN_WIDTH;
use crate::presentation::font::LINE_HEIGHT;
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

const ROW_GAP: i32 = 4;

pub enum Pick {
    Nothing,
    Chosen(usize),
    Back,
}

pub struct Menu {
    choices: Vec<String>,
    chosen: usize,
}

impl Menu {
    pub fn new(choices: Vec<String>) -> Menu {
        Menu { choices, chosen: 0 }
    }

    pub fn chosen(&self) -> usize {
        self.chosen
    }

    pub fn step(&mut self, controls: &mut Controls) -> Pick {
        let count = self.choices.len().max(1);
        if controls.take(Action::Up) {
            self.chosen = (self.chosen + count - 1) % count;
        }
        if controls.take(Action::Down) {
            self.chosen = (self.chosen + 1) % count;
        }
        if controls.take(Action::Back) {
            return Pick::Back;
        }
        let confirmed = controls.take(Action::Confirm) || controls.take(Action::Interact);
        if confirmed && !self.choices.is_empty() {
            return Pick::Chosen(self.chosen);
        }
        Pick::Nothing
    }

    pub fn draw(&self, canvas: &mut Image, art: &Art, top: i32, seconds: f32) {
        for (index, choice) in self.choices.iter().enumerate() {
            let y = top + index as i32 * (LINE_HEIGHT + ROW_GAP);
            let x = (SCREEN_WIDTH - art.font.width_of(choice)) / 2;
            let is_chosen = index == self.chosen;
            let ink = if is_chosen { Ink::Sun2 } else { Ink::Paper };
            art.font.draw(canvas, choice, (x + 1, y + 1), Ink::Outline);
            art.font.draw(canvas, choice, (x, y), ink);
            if is_chosen {
                let nudge = ((seconds * 5.0).sin() * 1.5) as i32;
                arrow(canvas, (x - 10 + nudge, y + 5));
            }
        }
    }
}

fn arrow(canvas: &mut Image, at: (i32, i32)) {
    for row in 0..5 {
        let width = 3 - (row - 2_i32).abs();
        canvas.fill_rect(at.0, at.1 + row, width + 1, 1, Ink::Sun1);
    }
}
