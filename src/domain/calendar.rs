pub const MINUTES_PER_DAY: f32 = 24.0 * 60.0;

const GAME_MINUTES_PER_SECOND: f32 = 2.0;
const FIRST_MORNING: f32 = 7.0 * 60.0;
const DAWN: (f32, f32) = (5.0 * 60.0, 6.5 * 60.0);
const DUSK: (f32, f32) = (17.5 * 60.0, 19.5 * 60.0);
const NIGHT_DARKNESS: f32 = 0.5;

pub struct Calendar {
    day: u32,
    minute: f32,
}

impl Calendar {
    pub fn first_morning() -> Calendar {
        Calendar {
            day: 1,
            minute: FIRST_MORNING,
        }
    }

    pub fn day(&self) -> u32 {
        self.day
    }

    pub fn clock(&self) -> (u32, u32) {
        let whole = self.minute as u32;
        (whole / 60, whole % 60)
    }

    pub fn advance(&mut self, seconds: f32) -> bool {
        self.minute += seconds * GAME_MINUTES_PER_SECOND;
        if self.minute < MINUTES_PER_DAY {
            return false;
        }
        self.minute -= MINUTES_PER_DAY;
        self.day += 1;
        true
    }

    pub fn darkness(&self) -> f32 {
        let minute = self.minute;
        let night = if minute < DAWN.0 || minute >= DUSK.1 {
            1.0
        } else if minute < DAWN.1 {
            1.0 - (minute - DAWN.0) / (DAWN.1 - DAWN.0)
        } else if minute >= DUSK.0 {
            (minute - DUSK.0) / (DUSK.1 - DUSK.0)
        } else {
            0.0
        };
        night * NIGHT_DARKNESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_day_starts_at_seven_in_the_morning_in_full_light() {
        let calendar = Calendar::first_morning();
        assert_eq!((calendar.day(), calendar.clock()), (1, (7, 0)));
        assert_eq!(calendar.darkness(), 0.0);
    }

    #[test]
    fn midnight_turns_the_page_of_the_calendar() {
        let mut calendar = Calendar::first_morning();
        let until_midnight = (MINUTES_PER_DAY - FIRST_MORNING) / GAME_MINUTES_PER_SECOND;
        assert!(!calendar.advance(until_midnight - 1.0));
        assert!(calendar.advance(2.0));
        assert_eq!(calendar.day(), 2);
        assert_eq!(calendar.clock().0, 0);
    }

    #[test]
    fn nights_are_dim_and_evenings_fade_in_between() {
        let mut calendar = Calendar::first_morning();
        calendar.minute = 18.5 * 60.0;
        let evening = calendar.darkness();
        calendar.minute = 23.0 * 60.0;
        assert!(evening > 0.0 && evening < calendar.darkness());
        assert_eq!(calendar.darkness(), NIGHT_DARKNESS);
    }
}
