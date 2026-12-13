use winit::keyboard::KeyCode;

use crate::domain::ren::Stride;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Trot,
    Interact,
    Inventory,
    Slot(usize),
    Confirm,
    Back,
    Erase,
    Fullscreen,
}

impl Action {
    fn bound_to(key: KeyCode) -> Option<Action> {
        match key {
            KeyCode::KeyW | KeyCode::ArrowUp => Some(Self::Up),
            KeyCode::KeyS | KeyCode::ArrowDown => Some(Self::Down),
            KeyCode::KeyA | KeyCode::ArrowLeft => Some(Self::Left),
            KeyCode::KeyD | KeyCode::ArrowRight => Some(Self::Right),
            KeyCode::ShiftLeft | KeyCode::ShiftRight => Some(Self::Trot),
            KeyCode::KeyF | KeyCode::Space => Some(Self::Interact),
            KeyCode::KeyE | KeyCode::Tab => Some(Self::Inventory),
            KeyCode::Digit1 => Some(Self::Slot(0)),
            KeyCode::Digit2 => Some(Self::Slot(1)),
            KeyCode::Digit3 => Some(Self::Slot(2)),
            KeyCode::Digit4 => Some(Self::Slot(3)),
            KeyCode::Enter | KeyCode::NumpadEnter => Some(Self::Confirm),
            KeyCode::Escape => Some(Self::Back),
            KeyCode::Backspace => Some(Self::Erase),
            KeyCode::F11 => Some(Self::Fullscreen),
            _ => None,
        }
    }
}

#[derive(Default)]
pub struct Controls {
    held: Vec<KeyCode>,
    pressed: Vec<Action>,
    scrolled: i32,
    typed: String,
}

impl Controls {
    pub fn register(&mut self, key: KeyCode, is_down: bool, is_repeat: bool) {
        let Some(action) = Action::bound_to(key) else {
            return;
        };
        if !is_down {
            self.held.retain(|held| *held != key);
            return;
        }
        if !self.held.contains(&key) {
            self.held.push(key);
        }
        if !is_repeat {
            self.pressed.push(action);
        }
    }

    pub fn release_all(&mut self) {
        self.held.clear();
        self.pressed.clear();
        self.scrolled = 0;
    }

    pub fn type_text(&mut self, text: &str) {
        self.typed
            .extend(text.chars().filter(|letter| !letter.is_control()));
    }

    pub fn take_typed(&mut self) -> String {
        std::mem::take(&mut self.typed)
    }

    pub fn scroll(&mut self, notches: i32) {
        self.scrolled += notches;
    }

    pub fn take_scroll(&mut self) -> i32 {
        std::mem::take(&mut self.scrolled)
    }

    pub fn take_slot(&mut self) -> Option<usize> {
        let slot = self.pressed.iter().find_map(|action| match action {
            Action::Slot(index) => Some(*index),
            _ => None,
        })?;
        self.pressed
            .retain(|action| !matches!(action, Action::Slot(_)));
        Some(slot)
    }

    pub fn take(&mut self, action: Action) -> bool {
        let was_pressed = self.pressed.contains(&action);
        self.pressed.retain(|pressed| *pressed != action);
        was_pressed
    }

    pub fn forget_presses(&mut self) {
        self.pressed.clear();
        self.typed.clear();
    }

    pub fn stride(&self) -> Stride {
        let axis = |negative, positive| self.axis(negative, positive);
        Stride {
            x: axis(Action::Left, Action::Right),
            y: axis(Action::Up, Action::Down),
            trot: self.is_held(Action::Trot),
        }
    }

    fn axis(&self, negative: Action, positive: Action) -> f32 {
        let pull = |action| if self.is_held(action) { 1.0 } else { 0.0 };
        pull(positive) - pull(negative)
    }

    pub fn is_held(&self, action: Action) -> bool {
        self.held
            .iter()
            .any(|key| Action::bound_to(*key) == Some(action))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_keys_for_the_same_direction_keep_walking_until_both_are_released() {
        let mut controls = Controls::default();
        controls.register(KeyCode::KeyW, true, false);
        controls.register(KeyCode::ArrowUp, true, false);
        controls.register(KeyCode::KeyW, false, false);
        assert_eq!(controls.stride().y, -1.0);
        controls.register(KeyCode::ArrowUp, false, false);
        assert_eq!(controls.stride().y, 0.0);
    }

    #[test]
    fn a_press_is_taken_only_once_and_repeats_do_not_count() {
        let mut controls = Controls::default();
        controls.register(KeyCode::Enter, true, false);
        controls.register(KeyCode::Enter, true, true);
        assert!(controls.take(Action::Confirm));
        assert!(!controls.take(Action::Confirm));
    }

    #[test]
    fn number_keys_pick_a_hotbar_slot_and_the_wheel_adds_up() {
        let mut controls = Controls::default();
        controls.register(KeyCode::Digit3, true, false);
        controls.scroll(-1);
        controls.scroll(-1);
        assert_eq!(controls.take_slot(), Some(2));
        assert_eq!(controls.take_slot(), None);
        assert_eq!(controls.take_scroll(), -2);
        assert_eq!(controls.take_scroll(), 0);
    }

    #[test]
    fn typed_letters_keep_accents_and_skip_control_keys() {
        let mut controls = Controls::default();
        controls.type_text("Sí");
        controls.type_text("\r");
        controls.type_text("tio");
        assert_eq!(controls.take_typed(), "Sítio");
        assert_eq!(controls.take_typed(), "");
    }

    #[test]
    fn opposite_directions_cancel_out() {
        let mut controls = Controls::default();
        controls.register(KeyCode::KeyA, true, false);
        controls.register(KeyCode::KeyD, true, false);
        controls.register(KeyCode::ShiftLeft, true, false);
        let stride = controls.stride();
        assert_eq!((stride.x, stride.trot), (0.0, true));
    }
}
