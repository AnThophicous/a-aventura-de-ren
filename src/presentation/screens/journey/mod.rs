mod camera;
mod regions;
mod scene;

use std::ops::Range;

use crate::application::world_opening::{OpenedWorld, WorldOrigin};
use crate::domain::geometry::TILE_SIZE;
use crate::domain::ren::{Gait, Ren};
use crate::domain::world::WorldMap;

use super::Flow;
use crate::presentation::art::{Art, Terrain};
use crate::presentation::controls::Controls;
use crate::presentation::display::{SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

use camera::Camera;
use regions::{Region, RegionSign};
use scene::Prop;

const FADE_SECONDS: f32 = 0.9;
const SEED_NOTE_SHOWN: Range<f32> = 1.2..6.5;
const SEED_NOTE_RISE: i32 = 26;

pub struct Journey {
    world: WorldMap,
    seed_note: String,
    ren: Ren,
    camera: Camera,
    terrain: Terrain,
    regions: RegionSign,
    seconds: f32,
    seconds_walking: f32,
}

impl Journey {
    pub fn begin(opened: OpenedWorld) -> Journey {
        let doorstep = opened.map.doorstep();
        let feet = doorstep.center();
        Journey {
            seed_note: seed_note_for(opened.origin, &opened.map),
            regions: RegionSign::starting_in(
                Region::under(&opened.map, doorstep).unwrap_or(Region::Farm),
            ),
            world: opened.map,
            ren: Ren::standing_at(feet),
            camera: Camera::looking_at(feet),
            terrain: Terrain::new(),
            seconds: 0.0,
            seconds_walking: 0.0,
        }
    }

    pub fn step(&mut self, controls: &mut Controls, seconds: f32) -> Flow {
        self.seconds += seconds;
        self.ren.walk(controls.stride(), &self.world, seconds);
        self.seconds_walking = match self.ren.gait() {
            Gait::Standing => 0.0,
            Gait::Walking | Gait::Trotting => self.seconds_walking + seconds,
        };
        let feet = self.ren.position();
        self.camera.follow(feet, seconds);
        self.regions
            .notice(Region::under(&self.world, feet.tile()), seconds);
        Flow::Stay
    }

    pub fn draw(&mut self, canvas: &mut Image, art: &Art) {
        let feet = self.ren.position();
        let world_size = (
            self.world.width() * TILE_SIZE,
            self.world.height() * TILE_SIZE,
        );
        let view = self.camera.view(feet, world_size);
        self.terrain.draw(&self.world, &art.scenery, canvas, view);
        let mut props = scene::gather(&self.world, art, view);
        let (sprite, mirrored) =
            art.ren
                .frame(self.ren.facing(), self.ren.gait(), self.seconds_walking);
        let foot = (feet.x.round() as i32, feet.y.round() as i32);
        props.push(Prop::standing(sprite, foot, mirrored));
        scene::paint(canvas, props, view);
        self.regions.draw(canvas, art);
        self.draw_seed_note(canvas, art);
    }

    pub fn darkness(&self) -> f32 {
        (1.0 - self.seconds / FADE_SECONDS).max(0.0)
    }

    fn draw_seed_note(&self, canvas: &mut Image, art: &Art) {
        if !SEED_NOTE_SHOWN.contains(&self.seconds) {
            return;
        }
        let width = art.font.width_of(&self.seed_note);
        let left = (SCREEN_WIDTH - width) / 2;
        let top = SCREEN_HEIGHT - SEED_NOTE_RISE;
        canvas.shade_rect(left - 6, top + 1, width + 12, 14);
        art.font
            .draw(canvas, &self.seed_note, (left, top), Ink::Paper);
    }
}

fn seed_note_for(origin: WorldOrigin, world: &WorldMap) -> String {
    let seed = world.seed();
    match origin {
        WorldOrigin::Created => format!("Um mundo novo nasceu da semente {seed}"),
        WorldOrigin::Regenerated => format!("O mundo renasceu da semente {seed}"),
        WorldOrigin::Loaded => format!("Mundo da semente {seed}"),
    }
}
