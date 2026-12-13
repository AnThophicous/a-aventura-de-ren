use std::collections::{HashMap, HashSet};

use super::animals::{Herd, Species};
use super::calendar::Calendar;
use super::garden::{CropKind, Garden, Plot, Stage};
use super::generation::farm_pens;
use super::geometry::TilePos;
use super::inventory::Inventory;
use super::items::Item;
use super::missions::{Board, Deed, Mission};
use super::progress::Progress;
use super::random::{mix, unit_at};
use super::ren::{Ren, Stride};
use super::world::{Feature, Ground, LandmarkKind, Tile, TreasureKind, WorldMap};

const CAN_CAPACITY: u8 = 12;
const DIG_STROKES: u8 = 3;
const FIELD_WHEAT: [(Item, u16); 2] = [(Item::Wheat, 1), (Item::WheatSeeds, 1)];
const ANIMAL_REACH: f32 = 13.0;
const GRAINS: [Item; 4] = [Item::Corn, Item::Wheat, Item::CornSeeds, Item::WheatSeeds];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chore {
    OpenGate,
    CloseGate,
    PickUp,
    Reap,
    Gather,
    Chop,
    Till,
    Sow(CropKind),
    Water,
    Refill,
    Dig,
    Eat,
    Sleep,
    Pet(usize),
    Feed(usize),
    FeedChickens,
    Milk(usize),
    CollectEggs,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Happening {
    GateMoved { open: bool },
    Found(TreasureKind),
    Harvested(Vec<(Item, u16)>),
    Struck { left: u8 },
    Felled { wood: u16 },
    Tilled,
    Sowed,
    Watered,
    Refilled,
    Shoveled { left: u8 },
    Unearthed(Option<Item>),
    Ate,
    BagFull,
    CanEmpty,
    Slept,
    Petted { species: Species, first: bool },
    Fed(Species),
    Milked,
}

pub struct Game {
    world: WorldMap,
    pub ren: Ren,
    pub inventory: Inventory,
    pub calendar: Calendar,
    pub garden: Garden,
    pub found: Vec<(TilePos, TreasureKind)>,
    pub herd: Herd,
    pub board: Board,
    water_left: u8,
    eggs: u8,
    wear: HashMap<TilePos, u8>,
    holes: HashSet<TilePos>,
    accomplished: Vec<Mission>,
    owed: Vec<(Item, u16)>,
}

impl Game {
    pub fn begin(world: WorldMap) -> Game {
        let seed = world.seed();
        Game {
            ren: Ren::standing_at(world.doorstep().center()),
            herd: Herd::settle(farm_pens(), seed.stream("bichos")),
            board: Board::for_day(seed.stream("missoes"), 1),
            world,
            inventory: Inventory::starting(),
            calendar: Calendar::first_morning(),
            garden: Garden::default(),
            found: Vec::new(),
            water_left: CAN_CAPACITY,
            eggs: 0,
            wear: HashMap::new(),
            holes: HashSet::new(),
            accomplished: Vec::new(),
            owed: Vec::new(),
        }
    }

    pub fn resume(mut world: WorldMap, progress: Progress) -> Game {
        for (at, tile) in &progress.alterations {
            world.alter(*at, *tile);
        }
        for (at, _) in &progress.findings {
            world.take_treasure(*at);
        }
        let seed = world.seed();
        let mut herd = Herd::settle(farm_pens(), seed.stream("bichos"));
        herd.restore_cares(&progress.cares);
        let mut board = Board::for_day(seed.stream("missoes"), progress.day.max(1));
        board.restore_tallies(&progress.tallies);
        Game {
            ren: Ren::resume(progress.feet, progress.facing),
            herd,
            board,
            world,
            inventory: Inventory::restore(progress.slots, progress.selected),
            calendar: Calendar::at(progress.day, progress.minute as f32),
            garden: Garden::restore(progress.plots),
            found: progress.findings,
            water_left: progress.water.min(CAN_CAPACITY),
            eggs: progress.eggs,
            wear: HashMap::new(),
            holes: progress.holes.into_iter().collect(),
            accomplished: Vec::new(),
            owed: Vec::new(),
        }
    }

    pub fn snapshot(&self) -> Progress {
        let mut plots: Vec<(TilePos, Plot)> = self.garden.plots().collect();
        plots.sort_by_key(|(at, _)| *at);
        let mut holes: Vec<TilePos> = self.holes.iter().copied().collect();
        holes.sort();
        Progress {
            day: self.calendar.day(),
            minute: self.calendar.minute() as u32,
            feet: self.ren.position(),
            facing: self.ren.facing(),
            water: self.water_left,
            selected: self.inventory.selected_index(),
            slots: self.inventory.slots(),
            alterations: self.world.alterations(),
            plots,
            findings: self.found.clone(),
            holes,
            eggs: self.eggs,
            cares: self.herd.cares(),
            tallies: self.board.tallies(),
        }
    }

    pub fn take_accomplished(&mut self) -> Vec<Mission> {
        std::mem::take(&mut self.accomplished)
    }

    pub fn world(&self) -> &WorldMap {
        &self.world
    }

    pub fn water_left(&self) -> (u8, u8) {
        (self.water_left, CAN_CAPACITY)
    }

    pub fn holes(&self) -> impl Iterator<Item = TilePos> + '_ {
        self.holes.iter().copied()
    }

    pub fn walk(&mut self, stride: Stride, seconds: f32) {
        self.ren.walk(stride, &self.world, seconds);
    }

    pub fn pass_time(&mut self, seconds: f32) -> bool {
        self.herd.step(seconds, self.ren.position(), &self.world);
        self.pay_what_is_owed();
        let is_new_day = self.calendar.advance(seconds);
        if is_new_day {
            self.start_new_day();
        }
        is_new_day
    }

    pub fn chore_ahead(&self) -> Option<Chore> {
        let front = self.ren.facing_point();
        self.herd
            .near(front, ANIMAL_REACH)
            .map(|index| self.animal_chore(index))
            .or_else(|| self.chore_at(self.ren.facing_tile()))
    }

    fn animal_chore(&self, index: usize) -> Chore {
        let animal = &self.herd.animals()[index];
        let held = self.inventory.held();
        let holds_grain = held.is_some_and(|item| GRAINS.contains(&item));
        match animal.species {
            Species::Cat if held == Some(Item::Milk) && !animal.care.fed => Chore::Feed(index),
            Species::Chicken if holds_grain && !animal.care.fed => Chore::FeedChickens,
            Species::Cow if !animal.care.milked => Chore::Milk(index),
            _ => Chore::Pet(index),
        }
    }

    fn start_new_day(&mut self) {
        let laid = self.herd.count_fed(Species::Chicken) as u8;
        self.eggs = self.eggs.saturating_add(laid);
        self.herd.new_day();
        self.board = Board::for_day(self.world.seed().stream("missoes"), self.calendar.day());
        self.garden.new_day();
        self.holes.clear();
        self.wear.clear();
    }

    fn record(&mut self, deed: Deed) {
        for mission in self.board.record(deed) {
            self.owed.push(mission.reward);
            self.accomplished.push(mission);
        }
        self.pay_what_is_owed();
    }

    fn pay_what_is_owed(&mut self) {
        let owed = std::mem::take(&mut self.owed);
        for (item, count) in owed {
            let left = self.inventory.add(item, count);
            if left > 0 {
                self.owed.push((item, left));
            }
        }
    }

    pub fn chore_at(&self, at: TilePos) -> Option<Chore> {
        let tile = self.world.tile(at);
        match tile.feature() {
            Feature::Gate => return Some(Chore::OpenGate),
            Feature::OpenGate if !self.ren.stands_on(at) => return Some(Chore::CloseGate),
            Feature::OpenGate => return None,
            _ => {}
        }
        if self.world.treasure_at(at).is_some() {
            return Some(Chore::PickUp);
        }
        match self.world.building_at(at).map(|building| building.kind) {
            Some(LandmarkKind::Farmhouse) => return Some(Chore::Sleep),
            Some(LandmarkKind::ChickenCoop) if self.eggs > 0 => return Some(Chore::CollectEggs),
            _ => {}
        }
        if self
            .garden
            .plot(at)
            .plant
            .is_some_and(|plant| plant.stage() == Stage::Ripe)
        {
            return Some(Chore::Reap);
        }
        if tile.ground() == Ground::Wheat {
            return Some(Chore::Gather);
        }
        self.tool_chore(at, tile)
    }

    pub fn perform(&mut self, chore: Chore, at: TilePos) -> Happening {
        let happening = self.carry_out(chore, at);
        if let Some(deed) = deed_of(&happening) {
            self.record(deed);
        }
        happening
    }

    fn carry_out(&mut self, chore: Chore, at: TilePos) -> Happening {
        match chore {
            Chore::OpenGate => self.swing_gate(at, Feature::OpenGate),
            Chore::CloseGate => self.swing_gate(at, Feature::Gate),
            Chore::PickUp => self.pick_up(at),
            Chore::Reap => self.reap(at),
            Chore::Gather => self.gather(at),
            Chore::Chop => self.chop(at),
            Chore::Till => {
                self.reshape(at, Ground::Tilled, Feature::Empty);
                Happening::Tilled
            }
            Chore::Sow(kind) => {
                self.inventory.use_held();
                self.garden.sow(at, kind);
                Happening::Sowed
            }
            Chore::Water => self.water(at),
            Chore::Refill => {
                self.water_left = CAN_CAPACITY;
                Happening::Refilled
            }
            Chore::Dig => self.dig(at),
            Chore::Eat => {
                self.inventory.use_held();
                Happening::Ate
            }
            Chore::Sleep => {
                if self.calendar.sleep_until_morning() {
                    self.start_new_day();
                }
                Happening::Slept
            }
            Chore::Pet(index) => {
                let animal = self.herd.animal_mut(index);
                let first = !animal.care.petted;
                animal.care.petted = true;
                Happening::Petted {
                    species: animal.species,
                    first,
                }
            }
            Chore::Feed(index) => {
                self.inventory.use_held();
                let animal = self.herd.animal_mut(index);
                animal.care.fed = true;
                Happening::Fed(animal.species)
            }
            Chore::FeedChickens => {
                self.inventory.use_held();
                self.herd.feed(Species::Chicken);
                self.herd.call(Species::Chicken, self.ren.facing_point());
                Happening::Fed(Species::Chicken)
            }
            Chore::Milk(index) => {
                if !self.inventory.has_room_for(Item::Milk) {
                    return Happening::BagFull;
                }
                self.herd.animal_mut(index).care.milked = true;
                self.inventory.add(Item::Milk, 1);
                Happening::Milked
            }
            Chore::CollectEggs => {
                if !self.inventory.has_room_for(Item::Egg) {
                    return Happening::BagFull;
                }
                let eggs = std::mem::take(&mut self.eggs);
                self.carry(&[(Item::Egg, u16::from(eggs))])
            }
        }
    }

    fn tool_chore(&self, at: TilePos, tile: Tile) -> Option<Chore> {
        let held = self.inventory.held()?;
        let is_open = matches!(
            tile.feature(),
            Feature::Empty | Feature::TallGrass | Feature::Flowers
        );
        let is_free = is_open && self.world.building_at(at).is_none();
        match held {
            Item::Axe => strokes_to_fell(tile.feature()).map(|_| Chore::Chop),
            Item::Hoe => (is_free && is_tillable(tile.ground())).then_some(Chore::Till),
            Item::WateringCan if self.is_water_source(at, tile) => Some(Chore::Refill),
            Item::WateringCan => (tile.ground() == Ground::Tilled).then_some(Chore::Water),
            Item::Shovel => {
                let can_dig = is_free && is_diggable(tile.ground()) && !self.holes.contains(&at);
                let is_sown = self.garden.plot(at).plant.is_some();
                (can_dig && !is_sown).then_some(Chore::Dig)
            }
            Item::Bread => Some(Chore::Eat),
            seeds => seeds
                .crop()
                .filter(|_| tile.ground() == Ground::Tilled && self.garden.plot(at).plant.is_none())
                .map(Chore::Sow),
        }
    }

    fn is_water_source(&self, at: TilePos, tile: Tile) -> bool {
        let is_well = self
            .world
            .building_at(at)
            .is_some_and(|building| building.kind == LandmarkKind::Well);
        tile.ground().is_water() || is_well
    }

    fn swing_gate(&mut self, at: TilePos, feature: Feature) -> Happening {
        let ground = self.world.tile(at).ground();
        self.reshape(at, ground, feature);
        Happening::GateMoved {
            open: feature == Feature::OpenGate,
        }
    }

    fn pick_up(&mut self, at: TilePos) -> Happening {
        match self.world.take_treasure(at) {
            Some(kind) => {
                self.found.push((at, kind));
                Happening::Found(kind)
            }
            None => Happening::Harvested(Vec::new()),
        }
    }

    fn reap(&mut self, at: TilePos) -> Happening {
        let Some(plant) = self.garden.plot(at).plant else {
            return Happening::Harvested(Vec::new());
        };
        let gains = plant.kind.yield_of();
        if !self.can_carry(&gains) {
            return Happening::BagFull;
        }
        self.garden.reap(at);
        self.carry(&gains)
    }

    fn gather(&mut self, at: TilePos) -> Happening {
        if !self.can_carry(&FIELD_WHEAT) {
            return Happening::BagFull;
        }
        self.reshape(at, Ground::Tilled, Feature::Empty);
        self.carry(&FIELD_WHEAT)
    }

    fn chop(&mut self, at: TilePos) -> Happening {
        let tile = self.world.tile(at);
        let Some(needed) = strokes_to_fell(tile.feature()) else {
            return Happening::Struck { left: 0 };
        };
        let strokes = self.wear.get(&at).copied().unwrap_or(0) + 1;
        if strokes < needed {
            self.wear.insert(at, strokes);
            return Happening::Struck {
                left: needed - strokes,
            };
        }
        let wood = wood_from(tile.feature());
        if !self.inventory.has_room_for(Item::Wood) {
            return Happening::BagFull;
        }
        self.wear.remove(&at);
        self.reshape(at, tile.ground(), remains_of(tile.feature()));
        self.inventory.add(Item::Wood, wood);
        Happening::Felled { wood }
    }

    fn water(&mut self, at: TilePos) -> Happening {
        if self.water_left == 0 {
            return Happening::CanEmpty;
        }
        self.water_left -= 1;
        self.garden.water(at);
        Happening::Watered
    }

    fn dig(&mut self, at: TilePos) -> Happening {
        let strokes = self.wear.get(&at).copied().unwrap_or(0) + 1;
        if strokes < DIG_STROKES {
            self.wear.insert(at, strokes);
            return Happening::Shoveled {
                left: DIG_STROKES - strokes,
            };
        }
        let find = self.unearth(at);
        if find.is_some_and(|item| !self.inventory.has_room_for(item)) {
            return Happening::BagFull;
        }
        self.wear.remove(&at);
        self.holes.insert(at);
        if let Some(item) = find {
            self.inventory.add(item, 1);
        }
        Happening::Unearthed(find)
    }

    fn unearth(&self, at: TilePos) -> Option<Item> {
        let salt = mix(self.world.seed().stream("cavar") ^ u64::from(self.calendar.day()));
        let roll = unit_at(salt, at.x, at.y);
        let finds: &[(Item, f32)] = match self.world.tile(at).ground() {
            Ground::Marsh => &[(Item::Clay, 0.4), (Item::Worm, 0.3)],
            Ground::Highland | Ground::Stone => &[
                (Item::Stone, 0.4),
                (Item::Crystal, 0.1),
                (Item::OldCoin, 0.04),
            ],
            Ground::Sand => &[
                (Item::Stone, 0.25),
                (Item::Clay, 0.1),
                (Item::OldCoin, 0.06),
            ],
            Ground::ForestFloor => &[
                (Item::Worm, 0.45),
                (Item::Stone, 0.15),
                (Item::OldCoin, 0.03),
            ],
            Ground::GoldenGrass => &[
                (Item::Stone, 0.3),
                (Item::Clay, 0.1),
                (Item::OldCoin, 0.04),
                (Item::Crystal, 0.02),
            ],
            _ => &[
                (Item::Worm, 0.35),
                (Item::Potato, 0.12),
                (Item::Stone, 0.15),
                (Item::OldCoin, 0.03),
            ],
        };
        let mut threshold = 0.0;
        finds.iter().find_map(|(item, chance)| {
            threshold += chance;
            (roll < threshold).then_some(*item)
        })
    }

    fn can_carry(&self, gains: &[(Item, u16)]) -> bool {
        gains
            .iter()
            .all(|(item, _)| self.inventory.has_room_for(*item))
    }

    fn carry(&mut self, gains: &[(Item, u16)]) -> Happening {
        for (item, count) in gains {
            self.inventory.add(*item, *count);
        }
        Happening::Harvested(gains.to_vec())
    }

    fn reshape(&mut self, at: TilePos, ground: Ground, feature: Feature) {
        let tile = Tile::compose(ground, feature)
            .or_else(|| Tile::compose(ground, Feature::Empty))
            .expect("todo chão existe sem objeto em cima");
        self.world.alter(at, tile);
    }
}

fn deed_of(happening: &Happening) -> Option<Deed> {
    match happening {
        Happening::Watered => Some(Deed::Watered),
        Happening::Felled { .. } => Some(Deed::Chopped),
        Happening::Unearthed(_) => Some(Deed::Dug),
        Happening::Harvested(gains) if !gains.is_empty() => Some(Deed::Harvested),
        Happening::Sowed => Some(Deed::Sowed),
        Happening::Found(_) => Some(Deed::Found),
        Happening::Ate => Some(Deed::Ate),
        Happening::Milked => Some(Deed::Milked),
        Happening::Fed(Species::Chicken) => Some(Deed::FedChickens),
        Happening::Petted { first: true, .. } => Some(Deed::PettedAnimal),
        _ => None,
    }
}

fn strokes_to_fell(feature: Feature) -> Option<u8> {
    match feature {
        Feature::Bush | Feature::PitangaBush => Some(1),
        Feature::Stump => Some(2),
        Feature::OrangeTree | Feature::CerradoTree | Feature::Bamboo => Some(3),
        Feature::Tree
        | Feature::ForestTree
        | Feature::Araucaria
        | Feature::Palm
        | Feature::YellowIpe
        | Feature::PinkIpe
        | Feature::PurpleIpe
        | Feature::JabuticabaTree => Some(4),
        _ => None,
    }
}

fn wood_from(feature: Feature) -> u16 {
    match feature {
        Feature::Bush | Feature::PitangaBush | Feature::Stump => 1,
        Feature::OrangeTree | Feature::CerradoTree | Feature::Bamboo => 2,
        _ => 3,
    }
}

fn remains_of(feature: Feature) -> Feature {
    match feature {
        Feature::Bush | Feature::PitangaBush | Feature::Stump | Feature::Bamboo => Feature::Empty,
        _ => Feature::Stump,
    }
}

fn is_tillable(ground: Ground) -> bool {
    matches!(
        ground,
        Ground::Grass | Ground::Dirt | Ground::GoldenGrass | Ground::Highland | Ground::ForestFloor
    )
}

fn is_diggable(ground: Ground) -> bool {
    is_tillable(ground) || matches!(ground, Ground::Sand | Ground::Marsh | Ground::Tilled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::grid::Grid;
    use crate::domain::seed::Seed;

    const SPOT: TilePos = TilePos::new(6, 7);

    fn game_with(spot_ground: Ground, spot_feature: Feature) -> Game {
        let grass = Tile::compose(Ground::Grass, Feature::Empty).unwrap();
        let mut tiles = Grid::filled(12, 12, grass);
        tiles.set(
            SPOT.x,
            SPOT.y,
            Tile::compose(spot_ground, spot_feature).unwrap(),
        );
        tiles.set(
            9,
            9,
            Tile::compose(Ground::ShallowWater, Feature::Empty).unwrap(),
        );
        Game::begin(WorldMap::new(Seed::new(8), tiles, Vec::new(), Vec::new()))
    }

    fn hold(game: &mut Game, item: Item) {
        let slot = (0..10)
            .find(|index| {
                game.inventory
                    .slot(*index)
                    .is_some_and(|stack| stack.item == item)
            })
            .expect("o item está na bolsa");
        game.inventory.swap(slot, 0);
        game.inventory.select(0);
    }

    #[test]
    fn a_tree_falls_after_four_axe_strokes_and_leaves_a_stump() {
        let mut game = game_with(Ground::Grass, Feature::Tree);
        hold(&mut game, Item::Axe);
        assert_eq!(game.chore_at(SPOT), Some(Chore::Chop));
        for left in [3, 2, 1] {
            assert_eq!(game.perform(Chore::Chop, SPOT), Happening::Struck { left });
        }
        assert_eq!(
            game.perform(Chore::Chop, SPOT),
            Happening::Felled { wood: 3 }
        );
        assert_eq!(game.world().tile(SPOT).feature(), Feature::Stump);
    }

    #[test]
    fn the_mango_tree_with_the_swing_is_never_cut() {
        let mut game = game_with(Ground::Grass, Feature::MangoTree);
        hold(&mut game, Item::Axe);
        assert_eq!(game.chore_at(SPOT), None);
    }

    #[test]
    fn gates_open_and_close_but_not_on_top_of_ren() {
        let mut game = game_with(Ground::Grass, Feature::Gate);
        assert_eq!(game.chore_at(SPOT), Some(Chore::OpenGate));
        game.perform(Chore::OpenGate, SPOT);
        assert!(game.world().is_walkable(SPOT));
        assert_eq!(game.chore_at(SPOT), Some(Chore::CloseGate));
        game.ren = Ren::standing_at(SPOT.center());
        assert_eq!(game.chore_at(SPOT), None);
    }

    #[test]
    fn tilled_soil_takes_seeds_and_watered_seeds_grow_overnight() {
        let mut game = game_with(Ground::Grass, Feature::Empty);
        hold(&mut game, Item::Hoe);
        assert_eq!(game.perform(Chore::Till, SPOT), Happening::Tilled);
        hold(&mut game, Item::WheatSeeds);
        assert_eq!(game.chore_at(SPOT), Some(Chore::Sow(CropKind::Wheat)));
        game.perform(Chore::Sow(CropKind::Wheat), SPOT);
        hold(&mut game, Item::WateringCan);
        assert_eq!(game.chore_at(SPOT), Some(Chore::Water));
        assert_eq!(game.perform(Chore::Water, SPOT), Happening::Watered);
        let a_whole_day = crate::domain::calendar::MINUTES_PER_DAY;
        assert!(game.pass_time(a_whole_day));
        assert_eq!(game.garden.plot(SPOT).plant.map(|plant| plant.age), Some(1));
    }

    #[test]
    fn the_watering_can_runs_dry_and_fills_up_again_at_the_water() {
        let mut game = game_with(Ground::Tilled, Feature::Empty);
        hold(&mut game, Item::WateringCan);
        for _ in 0..CAN_CAPACITY {
            assert_eq!(game.perform(Chore::Water, SPOT), Happening::Watered);
        }
        assert_eq!(game.perform(Chore::Water, SPOT), Happening::CanEmpty);
        assert_eq!(game.chore_at(TilePos::new(9, 9)), Some(Chore::Refill));
        game.perform(Chore::Refill, TilePos::new(9, 9));
        assert_eq!(game.water_left(), (CAN_CAPACITY, CAN_CAPACITY));
    }

    #[test]
    fn digging_takes_three_strokes_and_the_hole_lasts_until_tomorrow() {
        let mut game = game_with(Ground::Grass, Feature::Empty);
        hold(&mut game, Item::Shovel);
        assert_eq!(
            game.perform(Chore::Dig, SPOT),
            Happening::Shoveled { left: 2 }
        );
        assert_eq!(
            game.perform(Chore::Dig, SPOT),
            Happening::Shoveled { left: 1 }
        );
        assert!(matches!(
            game.perform(Chore::Dig, SPOT),
            Happening::Unearthed(_)
        ));
        assert_eq!(game.chore_at(SPOT), None);
        game.pass_time(crate::domain::calendar::MINUTES_PER_DAY);
        assert_eq!(game.chore_at(SPOT), Some(Chore::Dig));
    }

    #[test]
    fn a_saved_day_comes_back_exactly_as_it_was() {
        let mut game = game_with(Ground::Grass, Feature::Tree);
        hold(&mut game, Item::Axe);
        for _ in 0..4 {
            game.perform(Chore::Chop, SPOT);
        }
        let saved = game.snapshot();
        let fresh = game_with(Ground::Grass, Feature::Tree);
        let restored = Game::resume(fresh.world, saved.clone());
        assert_eq!(restored.world().tile(SPOT).feature(), Feature::Stump);
        assert_eq!(restored.snapshot(), saved);
    }

    #[test]
    fn sleeping_at_home_brings_the_next_morning() {
        let mut game = game_with(Ground::Grass, Feature::Empty);
        game.pass_time(300.0);
        let day = game.calendar.day();
        assert_eq!(game.perform(Chore::Sleep, SPOT), Happening::Slept);
        assert_eq!(game.calendar.day(), day + 1);
        assert_eq!(game.calendar.clock(), (6, 0));
    }

    #[test]
    fn gathering_the_wheat_field_leaves_soil_ready_for_seeds() {
        let mut game = game_with(Ground::Wheat, Feature::Empty);
        assert_eq!(game.chore_at(SPOT), Some(Chore::Gather));
        assert_eq!(
            game.perform(Chore::Gather, SPOT),
            Happening::Harvested(FIELD_WHEAT.to_vec())
        );
        assert_eq!(game.world().tile(SPOT).ground(), Ground::Tilled);
    }
}
