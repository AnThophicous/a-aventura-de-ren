use crate::domain::geometry::Point;
use crate::presentation::display::{SCREEN_HEIGHT, SCREEN_WIDTH};

const RESPONSE_PER_SECOND: f32 = 4.5;

pub struct Camera {
    focus: Point,
}

impl Camera {
    pub fn looking_at(focus: Point) -> Camera {
        Camera { focus }
    }

    pub fn follow(&mut self, target: Point, seconds: f32) {
        let pull = 1.0 - (-RESPONSE_PER_SECOND * seconds).exp();
        self.focus = Point::new(
            self.focus.x + (target.x - self.focus.x) * pull,
            self.focus.y + (target.y - self.focus.y) * pull,
        );
    }

    pub fn view(&self, target: Point, world_size: (i32, i32)) -> (i32, i32) {
        let lag_x = (target.x - self.focus.x).round() as i32;
        let lag_y = (target.y - self.focus.y).round() as i32;
        let left = target.x.round() as i32 - lag_x - SCREEN_WIDTH / 2;
        let top = target.y.round() as i32 - lag_y - SCREEN_HEIGHT / 2;
        (
            left.clamp(0, world_size.0 - SCREEN_WIDTH),
            top.clamp(0, world_size.1 - SCREEN_HEIGHT),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_steady_walk_keeps_ren_in_the_same_screen_spot() {
        let mut camera = Camera::looking_at(Point::new(1000.0, 1000.0));
        let mut target = Point::new(1000.0, 1000.0);
        let mut spots = Vec::new();
        for frame in 0..600 {
            target = Point::new(target.x + 0.6364, target.y + 0.6364);
            camera.follow(target, 1.0 / 60.0);
            let view = camera.view(target, (32768, 32768));
            if frame > 300 {
                spots.push((
                    target.x.round() as i32 - view.0,
                    target.y.round() as i32 - view.1,
                ));
            }
        }
        spots.dedup();
        assert_eq!(spots.len(), 1);
    }
}
