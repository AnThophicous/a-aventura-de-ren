use crate::application::ports::{ArchiveError, Library};
use crate::application::world_opening::WorldSource;

use super::loading::Loading;
use super::title::Title;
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
const DIARY_HINT: &str = "Dá para consertar o arquivo de progresso no Bloco de Notas, ou apagá-lo para recomeçar do primeiro dia.";
const RETRY_OR_BACK_KEYS: &str = "Enter tenta de novo — Esc volta ao menu";
const RETRY_KEYS: &str = "Enter tenta de novo — Esc fecha o jogo";
const BACK_KEYS: &str = "Esc volta ao menu";
const QUIT_KEYS: &str = "Esc fecha o jogo";

pub struct Failure {
    title: &'static str,
    paragraphs: Vec<(String, Ink)>,
    retry: Option<WorldSource>,
    library: Option<Library>,
}

impl Failure {
    pub fn new(
        error: &ArchiveError,
        retry: Option<WorldSource>,
        library: Option<Library>,
    ) -> Failure {
        let mut paragraphs = vec![(error.to_string(), Ink::Outline)];
        match error {
            ArchiveError::Damaged { .. } => paragraphs.push((REPAIR_HINT.to_owned(), Ink::Dusk)),
            ArchiveError::DamagedProgress { .. } => {
                paragraphs.push((DIARY_HINT.to_owned(), Ink::Dusk))
            }
            _ => {}
        }
        if let Some(source) = &retry {
            paragraphs.push((format!("Arquivo: {}", source.location()), Ink::Ash));
        }
        let keys = match (&retry, &library) {
            (Some(_), Some(_)) => RETRY_OR_BACK_KEYS,
            (Some(_), None) => RETRY_KEYS,
            (None, Some(_)) => BACK_KEYS,
            (None, None) => QUIT_KEYS,
        };
        paragraphs.push((keys.to_owned(), Ink::Roof1));
        Failure {
            title: title_for(error),
            paragraphs,
            retry,
            library,
        }
    }

    pub fn step(&mut self, controls: &mut Controls) -> Flow {
        if controls.take(Action::Back) {
            return match &self.library {
                Some(library) => Flow::Go(Screen::Title(Title::new(library.clone()))),
                None => Flow::Quit,
            };
        }
        match (&self.retry, &self.library) {
            (Some(source), Some(library)) if controls.take(Action::Confirm) => Flow::Go(
                Screen::Loading(Loading::start(source.clone(), library.clone())),
            ),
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
        ArchiveError::DamagedProgress { .. } => "O diário do Ren borrou",
        ArchiveError::Io(_) => "Não consegui abrir o mundo",
        ArchiveError::NoDataFolder => "Não achei onde guardar o mundo",
    }
}
