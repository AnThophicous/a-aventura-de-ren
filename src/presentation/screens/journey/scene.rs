use crate::domain::game::Game;
use crate::domain::geometry::{TILE_SIZE, TilePos};
use crate::domain::world::{Feature, Ground, Landmark, WorldMap};
use crate::presentation::art::{Art, Sprite};
use crate::presentation::display::{SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::presentation::image::Image;

use super::effects::Effects;

const STANDING_LIFT: i32 = 12;
const REACH_SIDE: i32 = 3;
const REACH_ABOVE: i32 = 1;
const REACH_BELOW: i32 = 8;
const FENCE_LINKS: [(i32, i32, usize); 4] = [(0, -1, 1), (1, 0, 2), (0, 1, 4), (-1, 0, 8)];
const WET_INSET: i32 = 1;
const WHEAT_SWAY_SPEED: f32 = 1.7;
const SPARKLE_BLINK: f32 = 0.45;

pub struct Stage<'a> {
    pub game: &'a Game,
    pub art: &'a Art,
    pub effects: &'a Effects,
    pub view: (i32, i32),
    pub seconds: f32,
}

pub struct Prop<'a> {
    image: &'a Image,
    corner: (i32, i32),
    base: i32,
    mirrored: bool,
}

impl<'a> Prop<'a> {
    pub fn standing(sprite: &'a Sprite, foot: (i32, i32), mirrored: bool) -> Prop<'a> {
        Prop {
            image: &sprite.image,
            corner: sprite.corner_for(foot, mirrored),
            base: foot.1,
            mirrored,
        }
    }

    pub fn floating(image: &'a Image, corner: (i32, i32), base: i32, mirrored: bool) -> Prop<'a> {
        Prop {
            image,
            corner,
            base,
            mirrored,
        }
    }
}

impl<'a> Stage<'a> {
    pub fn gather(&self) -> Vec<Prop<'a>> {
        let mut props = Vec::new();
        self.gather_tiles(&mut props);
        self.gather_garden(&mut props);
        self.gather_buildings(&mut props);
        self.gather_treasures(&mut props);
        props
    }

    pub fn decorate_ground(&self, canvas: &mut Image) {
        let hole = self.art.farmwork.hole();
        for tile in self.game.holes() {
            let foot = (
                tile.x * TILE_SIZE + TILE_SIZE / 2,
                tile.y * TILE_SIZE + TILE_SIZE / 2,
            );
            let corner = hole.corner_for(foot, false);
            canvas.stamp(
                &hole.image,
                corner.0 - self.view.0,
                corner.1 - self.view.1,
                false,
            );
        }
        for (tile, plot) in self.game.garden.plots() {
            if plot.watered {
                let x = tile.x * TILE_SIZE + WET_INSET - self.view.0;
                let y = tile.y * TILE_SIZE + WET_INSET - self.view.1;
                canvas.shade_rect(x, y, TILE_SIZE - 2 * WET_INSET, TILE_SIZE - 2 * WET_INSET);
            }
        }
    }

    fn world(&self) -> &'a WorldMap {
        self.game.world()
    }

    fn gather_tiles(&self, props: &mut Vec<Prop<'a>>) {
        let view = self.view;
        let left = view.0.div_euclid(TILE_SIZE) - REACH_SIDE;
        let right = (view.0 + SCREEN_WIDTH).div_euclid(TILE_SIZE) + REACH_SIDE;
        let top = view.1.div_euclid(TILE_SIZE) - REACH_ABOVE;
        let bottom = (view.1 + SCREEN_HEIGHT).div_euclid(TILE_SIZE) + REACH_BELOW;
        for y in top..=bottom {
            for x in left..=right {
                let tile = TilePos::new(x, y);
                let kind = self.world().tile(tile).kind();
                let foot = (x * TILE_SIZE + TILE_SIZE / 2, y * TILE_SIZE + STANDING_LIFT);
                match kind.feature {
                    Feature::Fence => {
                        let fence = self.art.scenery.fence(self.links(tile));
                        props.push(Prop::standing(fence, foot, false));
                    }
                    Feature::Gate | Feature::OpenGate => {
                        let links = self.links(tile);
                        let upright = links & 5 != 0;
                        let gate = self
                            .art
                            .farmwork
                            .gate(kind.feature == Feature::OpenGate, upright);
                        props.push(Prop::standing(gate, foot, false));
                    }
                    feature => {
                        if let Some(placement) =
                            self.art.scenery.standing(feature, kind.ground, tile)
                        {
                            let shake = self.effects.shake_offset(tile);
                            let nudged = (
                                foot.0 + placement.nudge.0 + shake,
                                foot.1 + placement.nudge.1,
                            );
                            props.push(Prop::standing(
                                placement.sprite,
                                nudged,
                                placement.mirrored,
                            ));
                        }
                    }
                }
                if kind.ground == Ground::Wheat {
                    let phase = (x * 7 + y * 13) as f32 * 0.37;
                    let sway = (self.seconds * WHEAT_SWAY_SPEED + phase).sin();
                    props.push(Prop::standing(self.art.farmwork.wheat(sway), foot, false));
                }
            }
        }
    }

    fn gather_garden(&self, props: &mut Vec<Prop<'a>>) {
        for (tile, plot) in self.game.garden.plots() {
            let Some(plant) = plot.plant else {
                continue;
            };
            let foot = (
                tile.x * TILE_SIZE + TILE_SIZE / 2,
                tile.y * TILE_SIZE + STANDING_LIFT,
            );
            if self.is_near_view(foot) {
                let sprite = self.art.farmwork.crop(plant.kind, plant.stage());
                props.push(Prop::standing(sprite, foot, false));
            }
        }
    }

    fn gather_buildings(&self, props: &mut Vec<Prop<'a>>) {
        for landmark in self.world().landmarks() {
            let Some(sprite) = self.art.buildings.sprite(landmark.kind) else {
                continue;
            };
            let foot = building_foot(landmark);
            let corner = sprite.corner_for(foot, false);
            let size = (sprite.image.width(), sprite.image.height());
            if overlaps_view(corner, size, self.view) {
                props.push(Prop::floating(&sprite.image, corner, foot.1 - 1, false));
            }
        }
    }

    fn gather_treasures(&self, props: &mut Vec<Prop<'a>>) {
        let sparkle = self.art.icons.sparkle();
        for treasure in self.world().treasures() {
            let tile = treasure.tile;
            let center = (
                tile.x * TILE_SIZE + TILE_SIZE / 2,
                tile.y * TILE_SIZE + TILE_SIZE / 2,
            );
            let blink =
                ((self.seconds + (tile.x + tile.y) as f32 * 0.13) / SPARKLE_BLINK) as i32 % 3;
            if blink == 2 || !self.is_near_view(center) {
                continue;
            }
            let corner = (
                center.0 - sparkle.width() / 2,
                center.1 - sparkle.height() / 2 - blink,
            );
            props.push(Prop::floating(sparkle, corner, center.1, false));
        }
    }

    fn links(&self, tile: TilePos) -> usize {
        FENCE_LINKS
            .iter()
            .filter(|(dx, dy, _)| {
                matches!(
                    self.world().tile(tile.offset(*dx, *dy)).feature(),
                    Feature::Fence | Feature::Gate | Feature::OpenGate
                )
            })
            .map(|(_, _, link)| link)
            .sum()
    }

    fn is_near_view(&self, point: (i32, i32)) -> bool {
        let reach = 4 * TILE_SIZE;
        (self.view.0 - reach..self.view.0 + SCREEN_WIDTH + reach).contains(&point.0)
            && (self.view.1 - reach..self.view.1 + SCREEN_HEIGHT + reach).contains(&point.1)
    }
}

pub fn paint(canvas: &mut Image, mut props: Vec<Prop<'_>>, view: (i32, i32)) {
    props.sort_by_key(|prop| prop.base);
    for prop in props {
        let (x, y) = (prop.corner.0 - view.0, prop.corner.1 - view.1);
        canvas.stamp(prop.image, x, y, prop.mirrored);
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
