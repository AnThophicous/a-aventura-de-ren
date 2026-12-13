use super::animals::Care;
use super::garden::Plot;
use super::geometry::{Point, TilePos};
use super::inventory::{SLOTS, Stack};
use super::ren::Facing;
use super::world::{Tile, TreasureKind};

#[derive(Clone, Debug, PartialEq)]
pub struct Progress {
    pub day: u32,
    pub minute: u32,
    pub feet: Point,
    pub facing: Facing,
    pub water: u8,
    pub selected: usize,
    pub slots: [Option<Stack>; SLOTS],
    pub alterations: Vec<(TilePos, Tile)>,
    pub plots: Vec<(TilePos, Plot)>,
    pub findings: Vec<(TilePos, TreasureKind)>,
    pub holes: Vec<TilePos>,
    pub eggs: u8,
    pub cares: Vec<Care>,
    pub tallies: Vec<u8>,
}
