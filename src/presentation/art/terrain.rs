use crate::domain::geometry::{TILE_SIZE, TilePos};
use crate::domain::noise::lerp;
use crate::domain::random::unit_at;
use crate::domain::world::{Feature, Ground, WorldMap};
use crate::presentation::image::Image;
use crate::presentation::palette::{Ink, shadow_of};

use super::brush::bayer;
use super::scenery::Scenery;

const CHUNK_TILES: i32 = 16;
const CHUNK_SIZE: i32 = CHUNK_TILES * TILE_SIZE;
const MARGIN: i32 = 2;
const CACHE_LIMIT: usize = 16;
const WARP_PERIOD: i32 = 64;
const WARP_CELL: i32 = 16;
const WARP_REACH: f32 = 5.0;
const PATCH_PERIOD: i32 = 512;
const PATCH_CELL: i32 = 32;
const PATCH_DETAIL_CELL: i32 = 8;
const LYING_LIFT: i32 = 8;
const LIGHT_PATCH: f32 = 0.64;
const DARK_PATCH: f32 = 0.3;
const MARSH_POOL: f32 = 0.4;
const BLADE_DENSITY: f32 = 0.012;
const WARP_SALT: u64 = 0x3A2F_0001;
const PATCH_SALT: u64 = 0x3A2F_0002;
const DETAIL_SALT: u64 = 0xD371_1A55;
const ACCENT_SALT: u64 = 0xACC3_7700;
const GLINT_SALT: u64 = 0x611A_7000;
const GLINTS: [Ink; 3] = [Ink::GlintA, Ink::GlintB, Ink::GlintC];

pub struct Terrain {
    chunks: Vec<((i32, i32), Image)>,
    warp: Vec<(i8, i8)>,
    patches: Vec<u8>,
}

impl Terrain {
    pub fn new() -> Terrain {
        Terrain {
            chunks: Vec::with_capacity(CACHE_LIMIT),
            warp: warp_table(),
            patches: patch_table(),
        }
    }

    pub fn draw(
        &mut self,
        world: &WorldMap,
        scenery: &Scenery,
        canvas: &mut Image,
        view: (i32, i32),
    ) {
        let first = (view.0.div_euclid(CHUNK_SIZE), view.1.div_euclid(CHUNK_SIZE));
        let last = (
            (view.0 + canvas.width() - 1).div_euclid(CHUNK_SIZE),
            (view.1 + canvas.height() - 1).div_euclid(CHUNK_SIZE),
        );
        for chunk_y in first.1..=last.1 {
            for chunk_x in first.0..=last.0 {
                let chunk = self.chunk(world, scenery, (chunk_x, chunk_y));
                let corner = (chunk_x * CHUNK_SIZE - view.0, chunk_y * CHUNK_SIZE - view.1);
                canvas.copy_region(chunk, (0, 0), corner, (CHUNK_SIZE, CHUNK_SIZE));
            }
        }
    }

    pub fn forget(&mut self, tile: TilePos) {
        let touched: Vec<(i32, i32)> = [(-1, -1), (1, -1), (-1, 1), (1, 1)]
            .into_iter()
            .map(|(dx, dy)| {
                let x = (tile.x + dx).div_euclid(CHUNK_TILES);
                let y = (tile.y + dy).div_euclid(CHUNK_TILES);
                (x, y)
            })
            .collect();
        self.chunks.retain(|(key, _)| !touched.contains(key));
    }

    fn chunk(&mut self, world: &WorldMap, scenery: &Scenery, key: (i32, i32)) -> &Image {
        if let Some(position) = self.chunks.iter().position(|(cached, _)| *cached == key) {
            let recent = self.chunks.remove(position);
            self.chunks.push(recent);
        } else {
            let painted = self.paint_chunk(world, scenery, key);
            if self.chunks.len() == CACHE_LIMIT {
                self.chunks.remove(0);
            }
            self.chunks.push((key, painted));
        }
        &self
            .chunks
            .last()
            .expect("o pedaço do chão acabou de ser guardado")
            .1
    }

    fn paint_chunk(&self, world: &WorldMap, scenery: &Scenery, key: (i32, i32)) -> Image {
        let origin = (key.0 * CHUNK_SIZE, key.1 * CHUNK_SIZE);
        let span = CHUNK_SIZE + 2 * MARGIN;
        let mut grounds = Vec::with_capacity((span * span) as usize);
        for y in 0..span {
            for x in 0..span {
                grounds.push(self.ground_at(world, origin.0 + x - MARGIN, origin.1 + y - MARGIN));
            }
        }
        let mut image = Image::blank(CHUNK_SIZE, CHUNK_SIZE);
        for y in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let near = |dx: i32, dy: i32| {
                    grounds[((y + dy + MARGIN) * span + x + dx + MARGIN) as usize]
                };
                let spot = (origin.0 + x, origin.1 + y);
                let ground = near(0, 0);
                let value = shore(ground, self.texture(ground, spot), &near, spot);
                image.put(x, y, value);
            }
        }
        scatter(world, scenery, &mut image, key);
        image
    }

    fn ground_at(&self, world: &WorldMap, x: i32, y: i32) -> Ground {
        let tile = world.tile(tile_of(x, y));
        let own = tile.ground();
        if is_straight_edged(own) {
            return own;
        }
        let (dx, dy) = self.warp
            [(y.rem_euclid(WARP_PERIOD) * WARP_PERIOD + x.rem_euclid(WARP_PERIOD)) as usize];
        let warped = world.tile(tile_of(x + dx as i32, y + dy as i32)).ground();
        let keeps_footing = tile.feature() != Feature::Empty && warped.is_water() != own.is_water();
        if is_straight_edged(warped) || keeps_footing {
            own
        } else {
            warped
        }
    }

    fn patch(&self, x: i32, y: i32) -> f32 {
        let index = y.rem_euclid(PATCH_PERIOD) * PATCH_PERIOD + x.rem_euclid(PATCH_PERIOD);
        self.patches[index as usize] as f32 / 255.0
    }

    fn texture(&self, ground: Ground, spot: (i32, i32)) -> Ink {
        let (x, y) = spot;
        let patch = self.patch(x, y) + (bayer(x, y) - 0.5) * 0.12;
        let tone = |base: Ink, light: Ink| if patch > LIGHT_PATCH { light } else { base };
        let detail = unit_at(DETAIL_SALT, x, y);
        let accent = unit_at(ACCENT_SALT, x, y);
        let blade = blade_at(x, y);
        match ground {
            Ground::Grass => {
                let base = tone(Ink::Leaf3, Ink::Leaf4);
                pick(&[(blade, darker(base)), (accent < 0.006, Ink::Leaf5)], base)
            }
            Ground::Highland => {
                let base = tone(Ink::Sage2, Ink::Sage3);
                let bloom = if detail < 0.5 { Ink::Snow } else { Ink::Lilac2 };
                pick(
                    &[
                        (blade, darker(base)),
                        (accent < 0.003, bloom),
                        (accent < 0.008, Ink::Sage4),
                    ],
                    base,
                )
            }
            Ground::GoldenGrass => {
                let base = tone(Ink::Straw2, Ink::Straw3);
                pick(&[(blade, darker(base)), (accent < 0.008, Ink::Leaf3)], base)
            }
            Ground::ForestFloor => {
                let base = tone(Ink::Moss1, Ink::Moss2);
                let litter = if accent < 0.5 { Ink::Bark2 } else { Ink::Bark3 };
                pick(
                    &[(detail < 0.035, litter), (accent < 0.02, Ink::Moss3)],
                    base,
                )
            }
            Ground::Dirt => {
                let base = tone(Ink::Soil2, Ink::Soil3);
                pick(
                    &[(detail < 0.04, Ink::Soil1), (accent < 0.01, Ink::Soil4)],
                    base,
                )
            }
            Ground::Road => {
                let base = tone(Ink::Soil3, Ink::Soil4);
                pick(&[(detail < 0.05, Ink::Soil2)], base)
            }
            Ground::Sand => {
                let base = tone(Ink::Sand1, Ink::Sand2);
                pick(&[(detail < 0.03, Ink::Sand0)], base)
            }
            Ground::Stone => {
                let base = if patch < DARK_PATCH {
                    Ink::Stone1
                } else {
                    tone(Ink::Stone2, Ink::Stone3)
                };
                pick(
                    &[(detail < 0.05, Ink::Stone1), (accent < 0.03, Ink::Stone3)],
                    base,
                )
            }
            Ground::Marsh if patch < MARSH_POOL => {
                pick(&[(accent < 0.05, Ink::Water4)], Ink::Water3)
            }
            Ground::Marsh => {
                let base = tone(Ink::Marsh1, Ink::Marsh2);
                pick(&[(blade, Ink::Marsh0), (accent < 0.02, Ink::Leaf4)], base)
            }
            Ground::ShallowWater => {
                let base = if patch < DARK_PATCH {
                    Ink::Water3
                } else {
                    Ink::Water4
                };
                glint(spot, 0.012).unwrap_or(pick(&[(accent < 0.01, Ink::Water5)], base))
            }
            Ground::DeepWater => {
                let base = if patch < DARK_PATCH {
                    Ink::Water1
                } else {
                    Ink::Water2
                };
                glint(spot, 0.006).unwrap_or(pick(&[(accent < 0.008, Ink::Water3)], base))
            }
            Ground::Tilled => furrow(y, detail),
            Ground::Wheat => wheat(spot, detail),
            Ground::Bridge => pick(
                &[
                    (y.rem_euclid(5) == 4, Ink::Bark1),
                    (detail < 0.05, Ink::Bark2),
                ],
                Ink::Bark3,
            ),
        }
    }
}

fn blade_at(x: i32, y: i32) -> bool {
    let root = |x, y| unit_at(DETAIL_SALT, x, y) < BLADE_DENSITY;
    root(x, y) || root(x + 1, y + 1) || root(x - 1, y + 1)
}

fn tile_of(x: i32, y: i32) -> TilePos {
    TilePos::new(x.div_euclid(TILE_SIZE), y.div_euclid(TILE_SIZE))
}

fn is_straight_edged(ground: Ground) -> bool {
    matches!(ground, Ground::Bridge | Ground::Tilled | Ground::Wheat)
}

fn pick(choices: &[(bool, Ink)], otherwise: Ink) -> Ink {
    choices
        .iter()
        .find(|(chosen, _)| *chosen)
        .map_or(otherwise, |(_, ink)| *ink)
}

fn darker(ink: Ink) -> Ink {
    match ink {
        Ink::Leaf4 => Ink::Leaf3,
        Ink::Leaf3 => Ink::Leaf2,
        Ink::Leaf2 => Ink::Leaf1,
        Ink::Straw3 => Ink::Straw2,
        Ink::Straw2 => Ink::Straw1,
        Ink::Straw1 => Ink::Straw0,
        Ink::Sage3 => Ink::Sage2,
        Ink::Sage2 => Ink::Sage1,
        other => other,
    }
}

fn glint(spot: (i32, i32), rate: f32) -> Option<Ink> {
    let (x, y) = spot;
    let streak = x.div_euclid(3);
    (unit_at(GLINT_SALT, streak, y) < rate)
        .then(|| GLINTS[(unit_at(GLINT_SALT + 1, streak, y) * 3.0) as usize % GLINTS.len()])
}

fn furrow(y: i32, detail: f32) -> Ink {
    match y.rem_euclid(6) {
        0 => Ink::Soil0,
        1 | 5 => Ink::Soil1,
        _ if detail < 0.08 => Ink::Soil1,
        _ => Ink::Soil2,
    }
}

fn wheat(spot: (i32, i32), detail: f32) -> Ink {
    let (x, y) = spot;
    let row = y.rem_euclid(6);
    let column = (x + y.div_euclid(6).rem_euclid(2) * 2).rem_euclid(4);
    let has_head = unit_at(DETAIL_SALT + 7, x.div_euclid(4), y.div_euclid(6)) > 0.12;
    match (row, column) {
        (0, 1) if has_head => Ink::Straw4,
        (1, 0..=2) if has_head => Ink::Straw3,
        (2, 1) if has_head => Ink::Straw3,
        (5, _) => Ink::Straw1,
        (_, 3) => Ink::Straw1,
        _ if detail < 0.05 => Ink::Straw1,
        _ => Ink::Straw2,
    }
}

fn rank(ground: Ground) -> u8 {
    match ground {
        Ground::DeepWater => 0,
        Ground::ShallowWater => 1,
        Ground::Marsh => 2,
        Ground::Sand => 3,
        Ground::Road | Ground::Dirt | Ground::Tilled | Ground::Bridge => 4,
        Ground::Stone => 5,
        Ground::Grass | Ground::GoldenGrass | Ground::ForestFloor | Ground::Highland => 6,
        Ground::Wheat => 7,
    }
}

fn shore(ground: Ground, ink: Ink, near: &impl Fn(i32, i32) -> Ground, spot: (i32, i32)) -> u8 {
    let (above, below) = (near(0, -1), near(0, 1));
    let shaded = shadow_of(ink as u8);
    if ground == Ground::Bridge {
        let beside_water = [above, below, near(-1, 0), near(1, 0)]
            .iter()
            .any(|side| side.is_water());
        return if beside_water {
            Ink::Bark1 as u8
        } else {
            ink as u8
        };
    }
    if ground.is_water() {
        if !above.is_water() || !near(0, -2).is_water() {
            return shaded;
        }
        let touches_land = [near(-1, 0), near(1, 0), below]
            .iter()
            .any(|side| !side.is_water());
        if touches_land {
            let foam = if unit_at(ACCENT_SALT + 3, spot.0, spot.1) < 0.5 {
                Ink::Foam
            } else {
                Ink::Water5
            };
            return foam as u8;
        }
        return ink as u8;
    }
    if below.is_water() || near(0, 2).is_water() {
        return bank(ground, below.is_water()) as u8;
    }
    if rank(above) > rank(ground) || rank(below) < rank(ground) {
        return shaded;
    }
    ink as u8
}

fn bank(ground: Ground, is_edge: bool) -> Ink {
    let (edge, inner) = match ground {
        Ground::Sand => (Ink::Sand0, Ink::Sand0),
        Ground::Stone => (Ink::Stone1, Ink::Stone2),
        Ground::Marsh => (Ink::Marsh0, Ink::Marsh1),
        Ground::Dirt | Ground::Road | Ground::Tilled => (Ink::Soil0, Ink::Soil1),
        _ => (Ink::Soil1, Ink::Soil2),
    };
    if is_edge { edge } else { inner }
}

fn scatter(world: &WorldMap, scenery: &Scenery, image: &mut Image, key: (i32, i32)) {
    let origin = (key.0 * CHUNK_SIZE, key.1 * CHUNK_SIZE);
    let first = (key.0 * CHUNK_TILES - 1, key.1 * CHUNK_TILES - 1);
    for tile_y in first.1..first.1 + CHUNK_TILES + 2 {
        for tile_x in first.0..first.0 + CHUNK_TILES + 2 {
            let tile = TilePos::new(tile_x, tile_y);
            let kind = world.tile(tile).kind();
            let Some(placement) = scenery.lying(kind.feature, kind.ground, tile) else {
                continue;
            };
            let foot = (
                tile_x * TILE_SIZE + TILE_SIZE / 2 + placement.nudge.0 - origin.0,
                tile_y * TILE_SIZE + LYING_LIFT + placement.nudge.1 - origin.1,
            );
            let corner = placement.sprite.corner_for(foot, placement.mirrored);
            image.stamp(
                &placement.sprite.image,
                corner.0,
                corner.1,
                placement.mirrored,
            );
        }
    }
}

fn warp_table() -> Vec<(i8, i8)> {
    let cells = WARP_PERIOD / WARP_CELL;
    let mut table = Vec::with_capacity((WARP_PERIOD * WARP_PERIOD) as usize);
    for y in 0..WARP_PERIOD {
        for x in 0..WARP_PERIOD {
            let push =
                |salt| (periodic_noise(salt, (x, y), WARP_CELL, cells) - 0.5) * 2.0 * WARP_REACH;
            table.push((
                push(WARP_SALT).round() as i8,
                push(WARP_SALT + 1).round() as i8,
            ));
        }
    }
    table
}

fn patch_table() -> Vec<u8> {
    let mut table = Vec::with_capacity((PATCH_PERIOD * PATCH_PERIOD) as usize);
    for y in 0..PATCH_PERIOD {
        for x in 0..PATCH_PERIOD {
            let broad = periodic_noise(PATCH_SALT, (x, y), PATCH_CELL, PATCH_PERIOD / PATCH_CELL);
            let fine = periodic_noise(
                PATCH_SALT + 1,
                (x, y),
                PATCH_DETAIL_CELL,
                PATCH_PERIOD / PATCH_DETAIL_CELL,
            );
            let value = (broad * 0.88 + fine * 0.12 - 0.5) * 1.6 + 0.5;
            table.push((value.clamp(0.0, 1.0) * 255.0) as u8);
        }
    }
    table
}

fn periodic_noise(salt: u64, spot: (i32, i32), cell: i32, cells: i32) -> f32 {
    let (x, y) = (spot.0 as f32 / cell as f32, spot.1 as f32 / cell as f32);
    let (left, top) = (x.floor() as i32, y.floor() as i32);
    let ease = |amount: f32| amount * amount * (3.0 - 2.0 * amount);
    let (across, down) = (ease(x - left as f32), ease(y - top as f32));
    let corner = |dx: i32, dy: i32| {
        unit_at(
            salt,
            (left + dx).rem_euclid(cells),
            (top + dy).rem_euclid(cells),
        )
    };
    let upper = lerp(corner(0, 0), corner(1, 0), across);
    let lower = lerp(corner(0, 1), corner(1, 1), across);
    lerp(upper, lower, down)
}
