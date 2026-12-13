use crate::application::world_opening::{OpenedWorld, WorldOrigin};
use crate::domain::geometry::{Point, TILE_SIZE, TilePos};
use crate::domain::noise::lerp;
use crate::domain::ren::{Gait, Ren};
use crate::domain::world::{Feature, Landmark, WorldMap};

use super::Flow;
use crate::presentation::art::{Art, Sprite, Terrain};
use crate::presentation::controls::Controls;
use crate::presentation::display::{SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;
use crate::presentation::shell::STEP_SECONDS;

const FADE_SECONDS: f32 = 0.9;
const CAMERA_EASE: f32 = 0.14;
const STANDING_LIFT: i32 = 12;
const BANNER_SHOWN: std::ops::Range<f32> = 1.2..6.5;
const BANNER_RISE: i32 = 26;
const SCENERY_REACH_SIDE: i32 = 3;
const SCENERY_REACH_ABOVE: i32 = 1;
const SCENERY_REACH_BELOW: i32 = 8;
const FENCE_LINKS: [(i32, i32, usize); 4] = [(0, -1, 1), (1, 0, 2), (0, 1, 4), (-1, 0, 8)];

pub struct Journey {
    world: WorldMap,
    banner: String,
    ren: Ren,
    camera: Point,
    terrain: Terrain,
    seconds: f32,
    seconds_walking: f32,
}

struct Prop<'a> {
    image: &'a Image,
    corner: (i32, i32),
    base: i32,
    mirrored: bool,
}

impl Journey {
    pub fn begin(opened: OpenedWorld) -> Journey {
        let doorstep = opened.map.doorstep().center();
        Journey {
            banner: banner_for(opened.origin, &opened.map),
            world: opened.map,
            ren: Ren::standing_at(doorstep),
            camera: doorstep,
            terrain: Terrain::new(),
            seconds: 0.0,
            seconds_walking: 0.0,
        }
    }

    pub fn step(&mut self, controls: &mut Controls) -> Flow {
        self.seconds += STEP_SECONDS;
        self.ren.walk(controls.stride(), &self.world, STEP_SECONDS);
        self.seconds_walking = match self.ren.gait() {
            Gait::Standing => 0.0,
            Gait::Walking | Gait::Trotting => self.seconds_walking + STEP_SECONDS,
        };
        let target = self.ren.position();
        self.camera = Point::new(
            lerp(self.camera.x, target.x, CAMERA_EASE),
            lerp(self.camera.y, target.y, CAMERA_EASE),
        );
        Flow::Stay
    }

    pub fn draw(&mut self, canvas: &mut Image, art: &Art) {
        let view = self.view();
        self.terrain.draw(&self.world, &art.scenery, canvas, view);
        let mut props = self.props(art, view);
        props.sort_by_key(|prop| prop.base);
        for prop in props {
            let (x, y) = (prop.corner.0 - view.0, prop.corner.1 - view.1);
            canvas.stamp(prop.image, x, y, prop.mirrored);
        }
        self.draw_banner(canvas, art);
    }

    pub fn darkness(&self) -> f32 {
        (1.0 - self.seconds / FADE_SECONDS).max(0.0)
    }

    fn view(&self) -> (i32, i32) {
        let world_width = self.world.width() * TILE_SIZE;
        let world_height = self.world.height() * TILE_SIZE;
        let left = self.camera.x.round() as i32 - SCREEN_WIDTH / 2;
        let top = self.camera.y.round() as i32 - SCREEN_HEIGHT / 2;
        (
            left.clamp(0, world_width - SCREEN_WIDTH),
            top.clamp(0, world_height - SCREEN_HEIGHT),
        )
    }

    fn props<'a>(&self, art: &'a Art, view: (i32, i32)) -> Vec<Prop<'a>> {
        let mut props = Vec::new();
        self.gather_scenery(art, view, &mut props);
        self.gather_buildings(art, view, &mut props);
        let (sprite, mirrored) =
            art.ren
                .frame(self.ren.facing(), self.ren.gait(), self.seconds_walking);
        let feet = self.ren.position();
        props.push(prop(
            sprite,
            (feet.x.round() as i32, feet.y.round() as i32),
            mirrored,
        ));
        props
    }

    fn gather_scenery<'a>(&self, art: &'a Art, view: (i32, i32), props: &mut Vec<Prop<'a>>) {
        let left = view.0.div_euclid(TILE_SIZE) - SCENERY_REACH_SIDE;
        let right = (view.0 + SCREEN_WIDTH).div_euclid(TILE_SIZE) + SCENERY_REACH_SIDE;
        let top = view.1.div_euclid(TILE_SIZE) - SCENERY_REACH_ABOVE;
        let bottom = (view.1 + SCREEN_HEIGHT).div_euclid(TILE_SIZE) + SCENERY_REACH_BELOW;
        for y in top..=bottom {
            for x in left..=right {
                let tile = TilePos::new(x, y);
                let kind = self.world.tile(tile).kind();
                let foot = (x * TILE_SIZE + TILE_SIZE / 2, y * TILE_SIZE + STANDING_LIFT);
                if kind.feature == Feature::Fence {
                    props.push(prop(art.scenery.fence(self.fence_links(tile)), foot, false));
                } else if let Some(placement) =
                    art.scenery.standing(kind.feature, kind.ground, tile)
                {
                    let nudged = (foot.0 + placement.nudge.0, foot.1 + placement.nudge.1);
                    props.push(prop(placement.sprite, nudged, placement.mirrored));
                }
            }
        }
    }

    fn gather_buildings<'a>(&self, art: &'a Art, view: (i32, i32), props: &mut Vec<Prop<'a>>) {
        for landmark in self.world.landmarks() {
            let Some(sprite) = art.buildings.sprite(landmark.kind) else {
                continue;
            };
            let foot = building_foot(landmark);
            let corner = sprite.corner_for(foot, false);
            let size = (sprite.image.width(), sprite.image.height());
            if overlaps_view(corner, size, view) {
                props.push(Prop {
                    image: &sprite.image,
                    corner,
                    base: foot.1 - 1,
                    mirrored: false,
                });
            }
        }
    }

    fn fence_links(&self, tile: TilePos) -> usize {
        FENCE_LINKS
            .iter()
            .filter(|(dx, dy, _)| {
                self.world.tile(tile.offset(*dx, *dy)).feature() == Feature::Fence
            })
            .map(|(_, _, link)| link)
            .sum()
    }

    fn draw_banner(&self, canvas: &mut Image, art: &Art) {
        if !BANNER_SHOWN.contains(&self.seconds) {
            return;
        }
        let width = art.font.width_of(&self.banner);
        let left = (SCREEN_WIDTH - width) / 2;
        let top = SCREEN_HEIGHT - BANNER_RISE;
        canvas.shade_rect(left - 6, top + 1, width + 12, 14);
        art.font.draw(canvas, &self.banner, (left, top), Ink::Paper);
    }
}

fn prop(sprite: &Sprite, foot: (i32, i32), mirrored: bool) -> Prop<'_> {
    Prop {
        image: &sprite.image,
        corner: sprite.corner_for(foot, mirrored),
        base: foot.1,
        mirrored,
    }
}

fn building_foot(landmark: &Landmark) -> (i32, i32) {
    let depth = landmark.kind.footprint().height.max(1);
    (
        landmark.origin.x * TILE_SIZE,
        (landmark.origin.y + depth) * TILE_SIZE,
    )
}

fn overlaps_view(corner: (i32, i32), size: (i32, i32), view: (i32, i32)) -> bool {
    corner.0 < view.0 + SCREEN_WIDTH
        && corner.0 + size.0 > view.0
        && corner.1 < view.1 + SCREEN_HEIGHT
        && corner.1 + size.1 > view.1
}

fn banner_for(origin: WorldOrigin, world: &WorldMap) -> String {
    let seed = world.seed();
    match origin {
        WorldOrigin::Created => format!("Um mundo novo nasceu da semente {seed}"),
        WorldOrigin::Regenerated => format!("O mundo renasceu da semente {seed}"),
        WorldOrigin::Loaded => format!("Mundo da semente {seed}"),
    }
}
