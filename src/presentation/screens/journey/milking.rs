use crate::domain::items::Item;
use crate::presentation::art::Art;
use crate::presentation::controls::{Action, Controls};
use crate::presentation::display::{SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

const SQUEEZES_NEEDED: u8 = 5;
const BEAT_SECONDS: f32 = 1.1;
const SWEET_SPOT: std::ops::Range<f32> = 0.4..0.62;
const PANEL: (i32, i32) = (200, 92);
const RING_RADIUS: f32 = 14.0;
const HELP: &str = "Aperte F quando o círculo encostar no anel";

pub enum Outcome {
    Going,
    Filled,
    GaveUp,
}

pub struct Milking {
    pub cow: usize,
    cow_name: &'static str,
    beat: f32,
    squeezes: u8,
    flash: f32,
    missed: f32,
}

impl Milking {
    pub fn start(cow: usize, cow_name: &'static str) -> Milking {
        Milking {
            cow,
            cow_name,
            beat: 0.0,
            squeezes: 0,
            flash: 0.0,
            missed: 0.0,
        }
    }

    pub fn step(&mut self, controls: &mut Controls, seconds: f32) -> Outcome {
        self.beat = (self.beat + seconds / BEAT_SECONDS).fract();
        self.flash = (self.flash - seconds).max(0.0);
        self.missed = (self.missed - seconds).max(0.0);
        if controls.take(Action::Back) {
            return Outcome::GaveUp;
        }
        if controls.take(Action::Interact) {
            if SWEET_SPOT.contains(&self.beat) {
                self.squeezes += 1;
                self.flash = 0.25;
            } else {
                self.missed = 0.6;
            }
        }
        if self.squeezes >= SQUEEZES_NEEDED {
            Outcome::Filled
        } else {
            Outcome::Going
        }
    }

    pub fn draw(&self, canvas: &mut Image, art: &Art) {
        let left = (SCREEN_WIDTH - PANEL.0) / 2;
        let top = SCREEN_HEIGHT - PANEL.1 - 40;
        canvas.shade_rect(left, top, PANEL.0, PANEL.1);
        canvas.shade_rect(left + 2, top + 2, PANEL.0 - 4, PANEL.1 - 4);
        let title = format!("Ordenhando a {}", self.cow_name);
        art.font.draw(
            canvas,
            &title,
            ((SCREEN_WIDTH - art.font.width_of(&title)) / 2, top + 2),
            Ink::Paper,
        );
        let center = (SCREEN_WIDTH / 2 - 40, top + 50);
        let growth = (self.beat / SWEET_SPOT.end).min(1.0);
        let radius = RING_RADIUS * growth;
        let ring_ink = if self.flash > 0.0 {
            Ink::Sun2
        } else {
            Ink::Snow
        };
        circle(canvas, center, RING_RADIUS, ring_ink, false);
        circle(canvas, center, radius, Ink::Water4, true);
        if self.missed > 0.0 {
            art.font
                .draw(canvas, "Muuu!", (center.0 - 14, center.1 - 32), Ink::Rose1);
        }
        let bucket = (SCREEN_WIDTH / 2 + 30, top + 34);
        canvas.fill_rect(bucket.0, bucket.1, 26, 30, Ink::Stone2);
        canvas.fill_rect(bucket.0, bucket.1, 3, 30, Ink::Stone3);
        let filled = 28 * i32::from(self.squeezes) / i32::from(SQUEEZES_NEEDED);
        canvas.fill_rect(bucket.0 + 3, bucket.1 + 29 - filled, 22, filled, Ink::Snow);
        canvas.stamp(art.icons.of(Item::Milk), bucket.0 + 32, bucket.1 + 8, false);
        art.font.draw(
            canvas,
            HELP,
            (
                (SCREEN_WIDTH - art.font.width_of(HELP)) / 2,
                top + PANEL.1 - 14,
            ),
            Ink::Mist,
        );
    }
}

fn circle(canvas: &mut Image, center: (i32, i32), radius: f32, ink: Ink, filled: bool) {
    let reach = radius.ceil() as i32;
    for y in -reach..=reach {
        for x in -reach..=reach {
            let distance = ((x * x + y * y) as f32).sqrt();
            let inside = if filled {
                distance <= radius
            } else {
                (distance - radius).abs() < 0.7
            };
            if inside {
                canvas.paint(center.0 + x, center.1 + y, ink);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::keyboard::KeyCode;

    fn squeeze(milking: &mut Milking, controls: &mut Controls) -> Outcome {
        controls.register(KeyCode::KeyF, true, false);
        controls.register(KeyCode::KeyF, false, false);
        let outcome = milking.step(controls, 0.0);
        controls.forget_presses();
        outcome
    }

    #[test]
    fn five_squeezes_on_the_beat_fill_the_bucket() {
        let mut milking = Milking::start(0, "Mimosa");
        let mut controls = Controls::default();
        let mut outcome = Outcome::Going;
        for _ in 0..SQUEEZES_NEEDED {
            milking.beat = 0.5;
            outcome = squeeze(&mut milking, &mut controls);
        }
        assert!(matches!(outcome, Outcome::Filled));
    }

    #[test]
    fn squeezing_off_the_beat_only_makes_the_cow_moo() {
        let mut milking = Milking::start(0, "Estrela");
        let mut controls = Controls::default();
        milking.beat = 0.1;
        squeeze(&mut milking, &mut controls);
        assert_eq!(milking.squeezes, 0);
        assert!(milking.missed > 0.0);
    }
}
