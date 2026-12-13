use std::collections::HashMap;

use crate::domain::geometry::{Point, TilePos};
use crate::domain::items::Item;
use crate::domain::random::Rng;
use crate::presentation::art::{Art, ICON_SIZE};
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

use super::hud;

const GRAVITY: f32 = 300.0;
const SHAKE_SECONDS: f32 = 0.28;
const FLIGHT_SECONDS: f32 = 0.65;
const FLIGHT_ARC: f32 = 34.0;
const HEART_SECONDS: f32 = 1.1;
const HEART_RISE: f32 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Burst {
    Chips,
    Leaves,
    Dirt,
    Splash,
    Sparkles,
    Crumbs,
    Dust,
}

impl Burst {
    fn inks(self) -> &'static [Ink] {
        match self {
            Self::Chips => &[Ink::Bark2, Ink::Bark3, Ink::Bark4],
            Self::Leaves => &[Ink::Leaf2, Ink::Leaf3, Ink::Leaf4],
            Self::Dirt => &[Ink::Soil1, Ink::Soil2, Ink::Soil3],
            Self::Splash => &[Ink::Water4, Ink::Water5, Ink::Foam],
            Self::Sparkles => &[Ink::Sun2, Ink::Snow, Ink::Sun1],
            Self::Crumbs => &[Ink::Bark3, Ink::Sand2],
            Self::Dust => &[Ink::Soil3, Ink::Sand1],
        }
    }

    fn launch(self) -> (f32, f32, f32) {
        match self {
            Self::Leaves => (26.0, 50.0, 0.9),
            Self::Sparkles => (24.0, 40.0, 0.6),
            Self::Dust => (14.0, 18.0, 0.35),
            Self::Splash => (30.0, 70.0, 0.45),
            _ => (36.0, 80.0, 0.55),
        }
    }

    fn falls(self) -> bool {
        !matches!(self, Self::Sparkles)
    }
}

struct Particle {
    spot: (f32, f32),
    height: f32,
    drift: (f32, f32),
    climb: f32,
    life: f32,
    ink: Ink,
    falls: bool,
}

struct Flight {
    item: Item,
    from: (f32, f32),
    slot: usize,
    age: f32,
}

pub struct Effects {
    particles: Vec<Particle>,
    flights: Vec<Flight>,
    shakes: HashMap<TilePos, f32>,
    hearts: Vec<f32>,
    landed: Vec<usize>,
    rng: Rng,
}

impl Effects {
    pub fn new() -> Effects {
        Effects {
            particles: Vec::new(),
            flights: Vec::new(),
            shakes: HashMap::new(),
            hearts: Vec::new(),
            landed: Vec::new(),
            rng: Rng::new(0x0EFF_EC75),
        }
    }

    pub fn burst(&mut self, burst: Burst, at: Point, count: usize) {
        let (spread, lift, life) = burst.launch();
        for _ in 0..count {
            let inks = burst.inks();
            self.particles.push(Particle {
                spot: (
                    at.x + self.rng.between(-3.0, 3.0),
                    at.y + self.rng.between(-2.0, 2.0),
                ),
                height: self.rng.between(2.0, 8.0),
                drift: (
                    self.rng.between(-spread, spread),
                    self.rng.between(-spread, spread) * 0.4,
                ),
                climb: self.rng.between(lift * 0.4, lift),
                life: self.rng.between(life * 0.6, life),
                ink: *self.rng.pick(inks),
                falls: burst.falls(),
            });
        }
    }

    pub fn shake(&mut self, tile: TilePos) {
        self.shakes.insert(tile, SHAKE_SECONDS);
    }

    pub fn shake_offset(&self, tile: TilePos) -> i32 {
        self.shakes
            .get(&tile)
            .map_or(0, |left| if (left * 40.0) as i32 % 2 == 0 { 1 } else { -1 })
    }

    pub fn fly(&mut self, item: Item, from_screen: (i32, i32), slot: usize) {
        self.flights.push(Flight {
            item,
            from: (from_screen.0 as f32, from_screen.1 as f32),
            slot,
            age: 0.0,
        });
    }

    pub fn cheer(&mut self) {
        self.hearts.push(0.0);
    }

    pub fn take_landed(&mut self) -> Vec<usize> {
        std::mem::take(&mut self.landed)
    }

    pub fn step(&mut self, seconds: f32) {
        for particle in &mut self.particles {
            particle.life -= seconds;
            particle.spot.0 += particle.drift.0 * seconds;
            particle.spot.1 += particle.drift.1 * seconds;
            particle.height += particle.climb * seconds;
            if particle.falls {
                particle.climb -= GRAVITY * seconds;
            }
            if particle.height < 0.0 {
                particle.height = 0.0;
                particle.climb = 0.0;
                particle.drift = (particle.drift.0 * 0.5, particle.drift.1 * 0.5);
            }
        }
        self.particles.retain(|particle| particle.life > 0.0);
        for flight in &mut self.flights {
            flight.age += seconds;
        }
        let (arrived, flying): (Vec<Flight>, Vec<Flight>) = self
            .flights
            .drain(..)
            .partition(|flight| flight.age >= FLIGHT_SECONDS);
        self.flights = flying;
        self.landed.extend(arrived.iter().map(|flight| flight.slot));
        self.shakes.retain(|_, left| {
            *left -= seconds;
            *left > 0.0
        });
        for heart in &mut self.hearts {
            *heart += seconds;
        }
        self.hearts.retain(|age| *age < HEART_SECONDS);
    }

    pub fn draw_particles(&self, canvas: &mut Image, view: (i32, i32)) {
        for particle in &self.particles {
            let x = particle.spot.0 as i32 - view.0;
            let y = (particle.spot.1 - particle.height) as i32 - view.1;
            canvas.paint(x, y, particle.ink);
        }
    }

    pub fn draw_hearts(&self, canvas: &mut Image, art: &Art, above_head: (i32, i32)) {
        let heart = art.icons.heart();
        for age in &self.hearts {
            let rise = (age / HEART_SECONDS * HEART_RISE) as i32;
            let x = above_head.0 - heart.width() / 2;
            canvas.stamp(heart, x, above_head.1 - rise, false);
        }
    }

    pub fn draw_flights(&self, canvas: &mut Image, art: &Art) {
        for flight in &self.flights {
            let progress = (flight.age / FLIGHT_SECONDS).min(1.0);
            let target = hud::slot_center(flight.slot);
            let eased = progress * progress * (3.0 - 2.0 * progress);
            let x = flight.from.0 + (target.0 as f32 - flight.from.0) * eased;
            let lift = (progress * std::f32::consts::PI).sin() * FLIGHT_ARC;
            let y = flight.from.1 + (target.1 as f32 - flight.from.1) * eased - lift;
            let half = ICON_SIZE / 2;
            canvas.stamp(
                art.icons.of(flight.item),
                x as i32 - half,
                y as i32 - half,
                false,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bursts_fade_away_and_flights_land_in_their_slot() {
        let mut effects = Effects::new();
        effects.burst(Burst::Chips, Point::new(10.0, 10.0), 8);
        effects.fly(Item::Wood, (100, 100), 2);
        effects.step(FLIGHT_SECONDS + 0.01);
        assert_eq!(effects.take_landed(), [2]);
        effects.step(2.0);
        assert!(effects.particles.is_empty());
    }

    #[test]
    fn a_shaken_tree_wiggles_for_a_moment_only() {
        let mut effects = Effects::new();
        let tree = TilePos::new(4, 4);
        effects.shake(tree);
        assert_ne!(effects.shake_offset(tree), 0);
        effects.step(SHAKE_SECONDS + 0.01);
        assert_eq!(effects.shake_offset(tree), 0);
    }
}
