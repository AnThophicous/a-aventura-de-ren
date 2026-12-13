use crate::domain::game::{Chore, Game};
use crate::domain::inventory::{HOTBAR, Stack};
use crate::domain::items::Item;
use crate::presentation::art::{Art, ICON_SIZE};
use crate::presentation::display::{SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

pub const SLOT: i32 = 20;

const GAP: i32 = 3;
const BOTTOM_MARGIN: i32 = 6;
const TOAST_SECONDS: f32 = 2.8;
const TOAST_SLIDE: f32 = 0.2;
const TOAST_LIMIT: usize = 4;
const TOAST_HEIGHT: i32 = 15;
const POP_SECONDS: f32 = 0.25;
const MARGIN: i32 = 8;
const MISSION_ROW: i32 = 12;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SlotLook {
    Plain,
    Chosen,
    Lifted,
}

struct Toast {
    text: String,
    icon: Option<Item>,
    age: f32,
}

pub struct Hud {
    toasts: Vec<Toast>,
    pops: [f32; HOTBAR],
}

impl Hud {
    pub fn new() -> Hud {
        Hud {
            toasts: Vec::new(),
            pops: [0.0; HOTBAR],
        }
    }

    pub fn toast(&mut self, text: impl Into<String>, icon: Option<Item>) {
        self.toasts.push(Toast {
            text: text.into(),
            icon,
            age: 0.0,
        });
        if self.toasts.len() > TOAST_LIMIT {
            self.toasts.remove(0);
        }
    }

    pub fn pop(&mut self, slot: usize) {
        if let Some(pop) = self.pops.get_mut(slot) {
            *pop = POP_SECONDS;
        }
    }

    pub fn step(&mut self, seconds: f32) {
        for toast in &mut self.toasts {
            toast.age += seconds;
        }
        self.toasts.retain(|toast| toast.age < TOAST_SECONDS);
        for pop in &mut self.pops {
            *pop = (*pop - seconds).max(0.0);
        }
    }

    pub fn draw(&self, canvas: &mut Image, art: &Art, game: &Game) {
        let selected = game.inventory.selected_index();
        for (index, pop) in self.pops.iter().enumerate() {
            let (x, y) = slot_corner(index);
            let lift = if index == selected { 2 } else { 0 } + (pop * 12.0) as i32;
            let look = if index == selected {
                SlotLook::Chosen
            } else {
                SlotLook::Plain
            };
            draw_slot(canvas, art, (x, y - lift), game.inventory.slot(index), look);
        }
        if game.inventory.held() == Some(Item::WateringCan) {
            draw_water(canvas, game.water_left(), slot_corner(selected));
        }
        draw_clock(canvas, art, game);
        draw_missions(canvas, art, game);
        self.draw_toasts(canvas, art);
    }

    fn draw_toasts(&self, canvas: &mut Image, art: &Art) {
        let bottom = SCREEN_HEIGHT - SLOT - BOTTOM_MARGIN - 8;
        for (row, toast) in self.toasts.iter().rev().enumerate() {
            let entering = (toast.age / TOAST_SLIDE).min(1.0);
            let leaving = ((TOAST_SECONDS - toast.age) / TOAST_SLIDE).min(1.0);
            let shown = entering.min(leaving);
            let icon_room = if toast.icon.is_some() {
                ICON_SIZE + 3
            } else {
                0
            };
            let width = art.font.width_of(&toast.text) + icon_room + 8;
            let x = MARGIN - ((1.0 - shown) * (width + MARGIN) as f32) as i32;
            let y = bottom - (row as i32 + 1) * (TOAST_HEIGHT + 2);
            canvas.shade_rect(x, y, width, TOAST_HEIGHT);
            if let Some(item) = toast.icon {
                canvas.stamp(art.icons.of(item), x + 3, y + 1, false);
            }
            art.font
                .draw(canvas, &toast.text, (x + 4 + icon_room, y), Ink::Paper);
        }
    }
}

pub fn slot_corner(index: usize) -> (i32, i32) {
    let width = HOTBAR as i32 * SLOT + (HOTBAR as i32 - 1) * GAP;
    let left = (SCREEN_WIDTH - width) / 2;
    (
        left + index as i32 * (SLOT + GAP),
        SCREEN_HEIGHT - SLOT - BOTTOM_MARGIN,
    )
}

pub fn slot_center(index: usize) -> (i32, i32) {
    let (x, y) = slot_corner(index);
    (x + SLOT / 2, y + SLOT / 2)
}

pub fn draw_slot(
    canvas: &mut Image,
    art: &Art,
    corner: (i32, i32),
    stack: Option<Stack>,
    look: SlotLook,
) {
    let (x, y) = corner;
    canvas.shade_rect(x, y, SLOT, SLOT);
    canvas.shade_rect(x + 1, y + 1, SLOT - 2, SLOT - 2);
    let frame = match look {
        SlotLook::Plain => Ink::Dusk,
        SlotLook::Chosen => Ink::Paper,
        SlotLook::Lifted => Ink::Sun1,
    };
    canvas.fill_rect(x, y, SLOT, 1, frame);
    canvas.fill_rect(x, y + SLOT - 1, SLOT, 1, frame);
    canvas.fill_rect(x, y, 1, SLOT, frame);
    canvas.fill_rect(x + SLOT - 1, y, 1, SLOT, frame);
    let Some(stack) = stack else {
        return;
    };
    let inset = (SLOT - ICON_SIZE) / 2;
    canvas.stamp(art.icons.of(stack.item), x + inset, y + inset - 1, false);
    if stack.count > 1 {
        let count = stack.count.to_string();
        let left = x + SLOT - art.font.width_of(&count) - 1;
        let top = y + SLOT - 11;
        art.font
            .draw(canvas, &count, (left + 1, top + 1), Ink::Outline);
        art.font.draw(canvas, &count, (left, top), Ink::Paper);
    }
}

pub fn draw_hint(canvas: &mut Image, art: &Art, chore: Chore, above: (i32, i32), seconds: f32) {
    let label = chore_label(chore);
    let width = art.font.width_of(label) + 14;
    let bob = ((seconds * 4.0).sin() * 1.2) as i32;
    let x = above.0 - width / 2;
    let y = above.1 - 14 + bob;
    canvas.shade_rect(x, y, width, 12);
    canvas.fill_rect(x + 2, y + 2, 8, 8, Ink::Paper);
    art.font.draw(canvas, "F", (x + 4, y - 2), Ink::Outline);
    art.font.draw(canvas, label, (x + 12, y - 2), Ink::Paper);
}

fn chore_label(chore: Chore) -> &'static str {
    match chore {
        Chore::OpenGate => "Abrir",
        Chore::CloseGate => "Fechar",
        Chore::PickUp => "Pegar",
        Chore::Reap | Chore::Gather => "Colher",
        Chore::Chop => "Cortar",
        Chore::Till => "Arar",
        Chore::Sow(_) => "Plantar",
        Chore::Water => "Regar",
        Chore::Refill => "Encher",
        Chore::Dig => "Cavar",
        Chore::Eat => "Comer",
        Chore::Sleep => "Dormir",
        Chore::Pet(_) => "Carinho",
        Chore::Feed(_) => "Dar leite",
        Chore::FeedChickens => "Dar grãos",
        Chore::Milk(_) => "Ordenhar",
        Chore::CollectEggs => "Pegar ovos",
    }
}

fn draw_water(canvas: &mut Image, water: (u8, u8), slot: (i32, i32)) {
    let (left, capacity) = water;
    let top = slot.1 - 7;
    for drop in 0..capacity {
        let x = slot.0 + 1 + i32::from(drop) * 3 / 2;
        let ink = if drop < left { Ink::Water4 } else { Ink::Dusk };
        canvas.fill_rect(x, top, 1, 3, ink);
    }
}

fn draw_missions(canvas: &mut Image, art: &Art, game: &Game) {
    let missions = game.board.missions();
    let lines: Vec<String> = missions
        .iter()
        .map(|mission| {
            format!(
                "{} ({}/{})",
                mission.describe(),
                mission.done,
                mission.times
            )
        })
        .collect();
    let width = lines
        .iter()
        .map(|line| art.font.width_of(line))
        .max()
        .unwrap_or(0)
        + 18;
    let height = MISSION_ROW * lines.len() as i32 + 16;
    canvas.shade_rect(MARGIN - 4, 4, width, height);
    art.font.draw(canvas, "Hoje", (MARGIN, 1), Ink::Sun2);
    for (row, (mission, line)) in missions.iter().zip(&lines).enumerate() {
        let y = 15 + row as i32 * MISSION_ROW;
        canvas.fill_rect(MARGIN, y + 5, 7, 7, Ink::Paper);
        canvas.fill_rect(MARGIN + 1, y + 6, 5, 5, Ink::Outline);
        let ink = if mission.is_complete() {
            canvas.fill_rect(MARGIN + 2, y + 7, 3, 3, Ink::Leaf4);
            Ink::Leaf4
        } else {
            Ink::Paper
        };
        art.font.draw(canvas, line, (MARGIN + 11, y + 1), ink);
    }
}

fn draw_clock(canvas: &mut Image, art: &Art, game: &Game) {
    let (hour, minute) = game.calendar.clock();
    let text = format!("Dia {}  {hour:02}:{minute:02}", game.calendar.day());
    let width = art.font.width_of(&text);
    let x = SCREEN_WIDTH - width - MARGIN;
    let is_night = !(6..18).contains(&hour);
    let (sky, glow) = if is_night {
        (Ink::Snow, Ink::Mist)
    } else {
        (Ink::Sun1, Ink::Sun2)
    };
    canvas.fill_rect(x - 9, 7, 5, 5, sky);
    canvas.fill_rect(x - 8, 8, 2, 2, glow);
    art.font.draw(canvas, &text, (x + 1, 3), Ink::Outline);
    art.font.draw(canvas, &text, (x, 2), Ink::Paper);
}
