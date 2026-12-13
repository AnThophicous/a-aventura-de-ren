use crate::domain::inventory::{HOTBAR, Inventory, SLOTS};
use crate::presentation::art::Art;
use crate::presentation::controls::{Action, Controls};
use crate::presentation::display::{SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

use super::hud::{SLOT, SlotLook, draw_slot};

const PACK: [usize; SLOTS - HOTBAR] = [4, 5, 6, 7, 8, 9];
const BELT: [usize; HOTBAR] = [0, 1, 2, 3];
const GAP: i32 = 4;
const PANEL_WIDTH: i32 = 190;
const PANEL_HEIGHT: i32 = 112;
const HELP: &str = "F pega e troca — E fecha";

pub struct Bag {
    cursor: usize,
    picked: Option<usize>,
}

impl Bag {
    pub fn open(selected: usize) -> Bag {
        Bag {
            cursor: selected,
            picked: None,
        }
    }

    pub fn step(&mut self, controls: &mut Controls, inventory: &mut Inventory) -> bool {
        if controls.take(Action::Inventory) || controls.take(Action::Back) {
            return false;
        }
        for (action, sideways, downward) in [
            (Action::Left, -1, 0),
            (Action::Right, 1, 0),
            (Action::Up, 0, -1),
            (Action::Down, 0, 1),
        ] {
            if controls.take(action) {
                self.cursor = moved(self.cursor, sideways, downward);
            }
        }
        if controls.take(Action::Interact) || controls.take(Action::Confirm) {
            match self.picked {
                None if inventory.slot(self.cursor).is_some() => self.picked = Some(self.cursor),
                None => {}
                Some(from) => {
                    inventory.swap(from, self.cursor);
                    self.picked = None;
                }
            }
        }
        true
    }

    pub fn draw(&self, canvas: &mut Image, art: &Art, inventory: &Inventory) {
        canvas.shade_rect(0, 0, SCREEN_WIDTH, SCREEN_HEIGHT);
        let left = (SCREEN_WIDTH - PANEL_WIDTH) / 2;
        let top = (SCREEN_HEIGHT - PANEL_HEIGHT) / 2;
        canvas.fill_rect(left, top, PANEL_WIDTH, PANEL_HEIGHT, Ink::Outline);
        canvas.fill_rect(
            left + 1,
            top + 1,
            PANEL_WIDTH - 2,
            PANEL_HEIGHT - 2,
            Ink::Dusk,
        );
        canvas.fill_rect(left + 3, top + 3, PANEL_WIDTH - 6, 1, Ink::Ash);
        let title = "Bolsa";
        art.font.draw(
            canvas,
            title,
            ((SCREEN_WIDTH - art.font.width_of(title)) / 2, top + 4),
            Ink::Paper,
        );
        for index in 0..SLOTS {
            let look = if Some(index) == self.picked {
                SlotLook::Lifted
            } else if index == self.cursor {
                SlotLook::Chosen
            } else {
                SlotLook::Plain
            };
            let (x, y) = slot_spot(index, (left, top));
            let lift = if look == SlotLook::Lifted { 3 } else { 0 };
            draw_slot(canvas, art, (x, y - lift), inventory.slot(index), look);
        }
        let caption = inventory.slot(self.cursor).map_or(String::new(), |stack| {
            if stack.count > 1 {
                format!("{} ({})", stack.item.name(), stack.count)
            } else {
                stack.item.name().to_owned()
            }
        });
        let caption_top = top + PANEL_HEIGHT - 30;
        art.font.draw(
            canvas,
            &caption,
            (
                (SCREEN_WIDTH - art.font.width_of(&caption)) / 2,
                caption_top,
            ),
            Ink::Sun2,
        );
        art.font.draw(
            canvas,
            HELP,
            (
                (SCREEN_WIDTH - art.font.width_of(HELP)) / 2,
                caption_top + 13,
            ),
            Ink::Mist,
        );
    }
}

fn slot_spot(index: usize, panel: (i32, i32)) -> (i32, i32) {
    let (row, column, count) = match PACK.iter().position(|slot| *slot == index) {
        Some(column) => (0, column, PACK.len()),
        None => (1, index, BELT.len()),
    };
    let width = count as i32 * SLOT + (count as i32 - 1) * GAP;
    let left = (SCREEN_WIDTH - width) / 2;
    (
        left + column as i32 * (SLOT + GAP),
        panel.1 + 18 + row * (SLOT + 8),
    )
}

fn moved(cursor: usize, sideways: i32, downward: i32) -> usize {
    let in_pack = PACK.iter().position(|slot| *slot == cursor);
    match (in_pack, downward) {
        (Some(column), 1) => BELT[(column * BELT.len() + 1) / PACK.len()],
        (None, -1) => PACK[(cursor * PACK.len() + 1) / BELT.len()],
        (Some(column), _) => {
            PACK[(column as i32 + sideways).rem_euclid(PACK.len() as i32) as usize]
        }
        (None, _) => BELT[(cursor as i32 + sideways).rem_euclid(BELT.len() as i32) as usize],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::items::Item;
    use winit::keyboard::KeyCode;

    fn press(controls: &mut Controls, key: KeyCode) {
        controls.register(key, true, false);
        controls.register(key, false, false);
    }

    #[test]
    fn the_cursor_walks_between_the_bag_and_the_hotbar() {
        assert_eq!(moved(0, 0, -1), 4);
        assert_eq!(moved(9, 0, 1), 3);
        assert_eq!(moved(3, 1, 0), 0);
        assert_eq!(moved(4, -1, 0), 9);
    }

    #[test]
    fn picking_a_slot_and_choosing_another_swaps_them() {
        let mut inventory = Inventory::starting();
        let mut bag = Bag::open(0);
        let mut controls = Controls::default();
        press(&mut controls, KeyCode::KeyF);
        assert!(bag.step(&mut controls, &mut inventory));
        press(&mut controls, KeyCode::ArrowUp);
        press(&mut controls, KeyCode::KeyF);
        bag.step(&mut controls, &mut inventory);
        assert_eq!(inventory.slot(4).map(|stack| stack.item), Some(Item::Axe));
        assert_eq!(
            inventory.slot(0).map(|stack| stack.item),
            Some(Item::Shovel)
        );
        press(&mut controls, KeyCode::KeyE);
        assert!(!bag.step(&mut controls, &mut inventory));
    }
}
