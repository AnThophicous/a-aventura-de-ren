use winit::keyboard::KeyCode;

use crate::domain::ren::Stride;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Trot,
    Confirm,
    Back,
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
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::KeyE | KeyCode::Space => {
                Some(Self::Confirm)
            }
            KeyCode::Escape => Some(Self::Back),
            KeyCode::F11 => Some(Self::Fullscreen),
            _ => None,
        }
    }
}

#[derive(Default)]
pub struct Controls {
    held: Vec<KeyCode>,
    pressed: Vec<Action>,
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
    }

    pub fn take(&mut self, action: Action) -> bool {
        let was_pressed = self.pressed.contains(&action);
        self.pressed.retain(|pressed| *pressed != action);
        was_pressed
    }

    pub fn forget_presses(&mut self) {
        self.pressed.clear();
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

    fn is_held(&self, action: Action) -> bool {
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
    fn opposite_directions_cancel_out() {
        let mut controls = Controls::default();
        controls.register(KeyCode::KeyA, true, false);
        controls.register(KeyCode::KeyD, true, false);
        controls.register(KeyCode::ShiftLeft, true, false);
        let stride = controls.stride();
        assert_eq!((stride.x, stride.trot), (0.0, true));
    }
}
