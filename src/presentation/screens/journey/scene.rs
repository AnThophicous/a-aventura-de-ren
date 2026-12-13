use crate::domain::geometry::{TILE_SIZE, TilePos};
use crate::domain::world::{Feature, Landmark, WorldMap};
use crate::presentation::art::{Art, Sprite};
use crate::presentation::display::{SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::presentation::image::Image;

const STANDING_LIFT: i32 = 12;
const REACH_SIDE: i32 = 3;
const REACH_ABOVE: i32 = 1;
const REACH_BELOW: i32 = 8;
const FENCE_LINKS: [(i32, i32, usize); 4] = [(0, -1, 1), (1, 0, 2), (0, 1, 4), (-1, 0, 8)];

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
}

pub fn gather<'a>(world: &WorldMap, art: &'a Art, view: (i32, i32)) -> Vec<Prop<'a>> {
    let mut props = Vec::new();
    gather_scenery(world, art, view, &mut props);
    gather_buildings(world, art, view, &mut props);
    props
}

pub fn paint(canvas: &mut Image, mut props: Vec<Prop<'_>>, view: (i32, i32)) {
    props.sort_by_key(|prop| prop.base);
    for prop in props {
        let (x, y) = (prop.corner.0 - view.0, prop.corner.1 - view.1);
        canvas.stamp(prop.image, x, y, prop.mirrored);
    }
}

fn gather_scenery<'a>(world: &WorldMap, art: &'a Art, view: (i32, i32), props: &mut Vec<Prop<'a>>) {
    let left = view.0.div_euclid(TILE_SIZE) - REACH_SIDE;
    let right = (view.0 + SCREEN_WIDTH).div_euclid(TILE_SIZE) + REACH_SIDE;
    let top = view.1.div_euclid(TILE_SIZE) - REACH_ABOVE;
    let bottom = (view.1 + SCREEN_HEIGHT).div_euclid(TILE_SIZE) + REACH_BELOW;
    for y in top..=bottom {
        for x in left..=right {
            let tile = TilePos::new(x, y);
            let kind = world.tile(tile).kind();
            let foot = (x * TILE_SIZE + TILE_SIZE / 2, y * TILE_SIZE + STANDING_LIFT);
            if kind.feature == Feature::Fence {
                props.push(Prop::standing(
                    art.scenery.fence(fence_links(world, tile)),
                    foot,
                    false,
                ));
            } else if let Some(placement) = art.scenery.standing(kind.feature, kind.ground, tile) {
                let nudged = (foot.0 + placement.nudge.0, foot.1 + placement.nudge.1);
                props.push(Prop::standing(placement.sprite, nudged, placement.mirrored));
            }
        }
    }
}

fn gather_buildings<'a>(
    world: &WorldMap,
    art: &'a Art,
    view: (i32, i32),
    props: &mut Vec<Prop<'a>>,
) {
    for landmark in world.landmarks() {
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

fn fence_links(world: &WorldMap, tile: TilePos) -> usize {
    FENCE_LINKS
        .iter()
        .filter(|(dx, dy, _)| world.tile(tile.offset(*dx, *dy)).feature() == Feature::Fence)
        .map(|(_, _, link)| link)
        .sum()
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
