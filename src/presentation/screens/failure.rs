use crate::application::ports::ArchiveError;
use crate::application::world_opening::WorldSource;

use super::loading::Loading;
use super::{Flow, Screen};
use crate::presentation::art::Art;
use crate::presentation::controls::{Action, Controls};
use crate::presentation::display::SCREEN_WIDTH;
use crate::presentation::font::LINE_HEIGHT;
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

const MARGIN: i32 = 44;
const TITLE_SCALE: i32 = 2;
const TITLE_TOP: i32 = 30;
const BODY_TOP: i32 = 84;
const PARAGRAPH_GAP: i32 = 9;
const REPAIR_HINT: &str =
    "Dá para consertar o arquivo no Bloco de Notas, ou apagá-lo para nascer um mundo novo.";
const RETRY_KEYS: &str = "Enter tenta de novo — Esc fecha o jogo";
const QUIT_KEYS: &str = "Esc fecha o jogo";

pub struct Failure {
    title: &'static str,
    paragraphs: Vec<(String, Ink)>,
    retry: Option<WorldSource>,
}

impl Failure {
    pub fn new(error: &ArchiveError, retry: Option<WorldSource>) -> Failure {
        let mut paragraphs = vec![(error.to_string(), Ink::Outline)];
        if matches!(error, ArchiveError::Damaged { .. }) {
            paragraphs.push((REPAIR_HINT.to_owned(), Ink::Dusk));
        }
        if let Some(source) = &retry {
            paragraphs.push((format!("Arquivo: {}", source.location()), Ink::Ash));
        }
        let keys = if retry.is_some() {
            RETRY_KEYS
        } else {
            QUIT_KEYS
        };
        paragraphs.push((keys.to_owned(), Ink::Roof1));
        Failure {
            title: title_for(error),
            paragraphs,
            retry,
        }
    }

    pub fn step(&mut self, controls: &mut Controls) -> Flow {
        if controls.take(Action::Back) {
            return Flow::Quit;
        }
        match &self.retry {
            Some(source) if controls.take(Action::Confirm) => {
                Flow::Go(Screen::Loading(Loading::start(source.clone())))
            }
            _ => Flow::Stay,
        }
    }

    pub fn draw(&self, canvas: &mut Image, art: &Art) {
        canvas.fill(Ink::Paper);
        let title_width = art.font.width_of(self.title) * TITLE_SCALE;
        let title_left = (SCREEN_WIDTH - title_width) / 2;
        art.font.draw_scaled(
            canvas,
            self.title,
            (title_left, TITLE_TOP),
            Ink::Roof1,
            TITLE_SCALE,
        );
        let mut top = BODY_TOP;
        for (text, ink) in &self.paragraphs {
            for line in art.font.wrap(text, SCREEN_WIDTH - 2 * MARGIN) {
                art.font.draw(canvas, &line, (MARGIN, top), *ink);
                top += LINE_HEIGHT;
            }
            top += PARAGRAPH_GAP;
        }
    }
}

fn title_for(error: &ArchiveError) -> &'static str {
    match error {
        ArchiveError::Damaged { .. } => "O mapa do mundo amassou",
        ArchiveError::Io(_) => "Não consegui abrir o mundo",
        ArchiveError::NoDataFolder => "Não achei onde guardar o mundo",
    }
}
