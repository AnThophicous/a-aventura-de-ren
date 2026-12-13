use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use crate::application::ports::{ArchiveError, Library};
use crate::application::world_opening::{OpenedWorld, WorldSource};
use crate::domain::generation::GenerationStage;

use super::failure::Failure;
use super::journey::Journey;
use super::{Flow, Screen};
use crate::presentation::art::Art;
use crate::presentation::display::SCREEN_WIDTH;
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

const TITLE: &str = "A Aventura de Ren!";
const OPENING_PHRASE: &str = "Abrindo o mundo…";
const BROKEN_PHRASE: &str = "A criação do mundo parou no meio do caminho.";
const TITLE_SCALE: i32 = 2;
const TITLE_TOP: i32 = 62;
const FIELD_GROUND: i32 = 182;
const SPROUT_SPACING: i32 = 22;
const PHRASE_TOP: i32 = 200;
const GROWTH_PER_SECOND: f32 = 2.4;
const TALLEST_SPROUT: f32 = 26.0;

enum Progress {
    Reached(GenerationStage),
    Finished(Box<Result<OpenedWorld, ArchiveError>>),
}

pub struct Loading {
    source: WorldSource,
    library: Library,
    progress: Receiver<Progress>,
    stage: Option<GenerationStage>,
    growth: [f32; GenerationStage::COUNT],
    seconds: f32,
}

impl Loading {
    pub fn start(source: WorldSource, library: Library) -> Loading {
        let (sender, progress) = mpsc::channel();
        let worker_source = source.clone();
        thread::spawn(move || {
            let mut report = |stage| {
                let _ = sender.send(Progress::Reached(stage));
            };
            let outcome = worker_source.open(&mut report);
            let _ = sender.send(Progress::Finished(Box::new(outcome)));
        });
        Loading {
            source,
            library,
            progress,
            stage: None,
            growth: [0.0; GenerationStage::COUNT],
            seconds: 0.0,
        }
    }

    pub fn step(&mut self, seconds: f32) -> Flow {
        self.seconds += seconds;
        self.grow_sprouts(seconds);
        loop {
            match self.progress.try_recv() {
                Ok(Progress::Reached(stage)) => self.stage = Some(stage),
                Ok(Progress::Finished(outcome)) => {
                    return match *outcome {
                        Ok(opened) => {
                            let journey =
                                Journey::begin(opened, self.source.clone(), self.library.clone());
                            Flow::Go(Screen::Journey(Box::new(journey)))
                        }
                        Err(error) => self.fail(&error),
                    };
                }
                Err(TryRecvError::Empty) => return Flow::Stay,
                Err(TryRecvError::Disconnected) => {
                    return self.fail(&ArchiveError::Io(BROKEN_PHRASE.to_owned()));
                }
            }
        }
    }

    fn fail(&self, error: &ArchiveError) -> Flow {
        let failure = Failure::new(error, Some(self.source.clone()), Some(self.library.clone()));
        Flow::Go(Screen::Failure(failure))
    }

    pub fn draw(&self, canvas: &mut Image, art: &Art) {
        canvas.fill(Ink::Night);
        let title_width = art.font.width_of(TITLE) * TITLE_SCALE;
        let title_left = (SCREEN_WIDTH - title_width) / 2;
        art.font.draw_scaled(
            canvas,
            TITLE,
            (title_left, TITLE_TOP + 2),
            Ink::Dusk,
            TITLE_SCALE,
        );
        art.font.draw_scaled(
            canvas,
            TITLE,
            (title_left, TITLE_TOP),
            Ink::Paper,
            TITLE_SCALE,
        );
        let field_width = SPROUT_SPACING * (GenerationStage::COUNT as i32 - 1);
        let first = (SCREEN_WIDTH - field_width) / 2;
        canvas.fill_rect(first - 14, FIELD_GROUND + 1, field_width + 28, 1, Ink::Dusk);
        for (index, growth) in self.growth.iter().enumerate() {
            let x = first + index as i32 * SPROUT_SPACING;
            let sway = ((self.seconds * 1.7 + index as f32 * 0.8).sin() * 1.2 * growth) as i32;
            draw_sprout(canvas, (x, FIELD_GROUND), *growth, sway);
        }
        let phrase = self.stage.map_or(OPENING_PHRASE, describe);
        let phrase_left = (SCREEN_WIDTH - art.font.width_of(phrase)) / 2;
        art.font
            .draw(canvas, phrase, (phrase_left, PHRASE_TOP), Ink::Mist);
    }

    fn grow_sprouts(&mut self, seconds: f32) {
        let finished = self.stage.map_or(0, |stage| stage as usize);
        for (index, growth) in self.growth.iter_mut().enumerate() {
            let target = match index.cmp(&finished) {
                std::cmp::Ordering::Less => 1.0,
                std::cmp::Ordering::Equal if self.stage.is_some() => 0.55,
                _ => 0.0,
            };
            let reach = GROWTH_PER_SECOND * seconds;
            *growth += (target - *growth).clamp(-reach, reach);
        }
    }
}

fn draw_sprout(canvas: &mut Image, base: (i32, i32), growth: f32, sway: i32) {
    let (x, ground) = base;
    canvas.fill_rect(x - 1, ground, 3, 1, Ink::Soil1);
    if growth <= 0.02 {
        canvas.paint(x, ground - 1, Ink::Bark3);
        return;
    }
    let height = (growth * TALLEST_SPROUT).round().max(2.0) as i32;
    let ripe = growth >= 0.98;
    let (stem, leaf) = if ripe {
        (Ink::Straw1, Ink::Straw2)
    } else {
        (Ink::Leaf2, Ink::Leaf3)
    };
    for rise in 0..height {
        let lean = sway * rise / height.max(1);
        canvas.paint(x + lean, ground - 1 - rise, stem);
    }
    if height > 6 {
        let middle = ground - height / 2;
        canvas.paint(x - 1, middle, leaf);
        canvas.paint(x - 2, middle - 1, leaf);
        canvas.paint(x + 1, middle + 2, leaf);
        canvas.paint(x + 2, middle + 1, leaf);
    }
    if ripe {
        let top = ground - height;
        for grain in 0..6 {
            let side = if grain % 2 == 0 { -1 } else { 1 };
            let ink = if grain < 2 { Ink::Straw4 } else { Ink::Straw3 };
            canvas.paint(x + sway + side, top + grain, ink);
        }
        canvas.paint(x + sway, top - 1, Ink::Straw4);
    }
}

fn describe(stage: GenerationStage) -> &'static str {
    match stage {
        GenerationStage::Relief => "Erguendo os morros e as serras…",
        GenerationStage::Waters => "Abrindo os rios, as lagoas e as cachoeiras…",
        GenerationStage::Lands => "Espalhando matas, campos e areia…",
        GenerationStage::Farm => "Arrumando a fazenda dos tios…",
        GenerationStage::Places => "Escolhendo onde ficam a igrejinha e os vizinhos…",
        GenerationStage::Roads => "Abrindo as estradas de terra…",
        GenerationStage::Flora => "Plantando árvores e flores…",
        GenerationStage::Treasures => "Escondendo os tesouros…",
    }
}
