mod bag;
mod camera;
mod effects;
mod hud;
mod milking;
mod pause;
mod regions;
mod scene;

use std::ops::Range;

use crate::application::ports::Library;
use crate::application::world_opening::{OpenedWorld, WorldOrigin, WorldSource};
use crate::domain::animals::Species;
use crate::domain::game::{Chore, Game, Happening};
use crate::domain::geometry::{Point, TILE_SIZE, TilePos};
use crate::domain::inventory::HOTBAR;
use crate::domain::items::Item;
use crate::domain::ren::{Facing, Gait, Stride};
use crate::domain::world::{Feature, WorldMap};

use super::title::Title;
use super::{Flow, Screen};
use crate::presentation::art::{Art, ICON_SIZE, Terrain};
use crate::presentation::controls::{Action, Controls};
use crate::presentation::display::{SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

use bag::Bag;
use camera::Camera;
use effects::{Burst, Effects};
use hud::Hud;
use milking::{Milking, Outcome};
use pause::{Choice as PauseChoice, Pause};
use regions::{Region, RegionSign};
use scene::{Prop, Stage};

const FADE_SECONDS: f32 = 0.9;
const SEED_NOTE_SHOWN: Range<f32> = 1.2..6.5;
const SEED_NOTE_RISE: i32 = 52;
const DUST_EVERY: f32 = 0.12;
const CANOPY_RISE: f32 = 22.0;
const SLUMBER_SECONDS: f32 = 2.6;
const NIGHT_FROM: f32 = 0.25;
const RUSTLE_EVERY: f32 = 0.18;

struct Task {
    chore: Chore,
    left: f32,
    length: f32,
}

impl Task {
    fn new(chore: Chore) -> Task {
        let length = match chore {
            Chore::Chop => 0.32,
            Chore::Till => 0.38,
            Chore::Dig => 0.3,
            Chore::Water => 0.45,
            Chore::Refill => 0.5,
            Chore::Sow(_) => 0.25,
            Chore::Reap | Chore::Gather => 0.22,
            Chore::Eat => 0.9,
            Chore::OpenGate | Chore::CloseGate => 0.2,
            Chore::PickUp | Chore::Sleep => 0.25,
            Chore::Pet(_) => 0.45,
            Chore::Feed(_) | Chore::FeedChickens => 0.5,
            Chore::Milk(_) | Chore::CollectEggs => 0.3,
        };
        Task {
            chore,
            left: length,
            length,
        }
    }

    fn progress(&self) -> f32 {
        1.0 - self.left / self.length
    }
}

pub struct Journey {
    game: Game,
    source: WorldSource,
    library: Library,
    pause: Option<Pause>,
    slumber: Option<f32>,
    seed_note: String,
    camera: Camera,
    terrain: Terrain,
    regions: RegionSign,
    effects: Effects,
    hud: Hud,
    bag: Option<Bag>,
    milking: Option<Milking>,
    task: Option<Task>,
    seconds: f32,
    seconds_walking: f32,
    dust_clock: f32,
}

impl Journey {
    pub fn begin(opened: OpenedWorld, source: WorldSource, library: Library) -> Journey {
        let seed_note = seed_note_for(opened.origin, &opened.map);
        let game = match opened.progress {
            Some(progress) => Game::resume(opened.map, progress),
            None => Game::begin(opened.map),
        };
        let feet = game.ren.position();
        let region = Region::under(game.world(), feet.tile()).unwrap_or(Region::Farm);
        Journey {
            source,
            library,
            pause: None,
            slumber: None,
            seed_note,
            camera: Camera::looking_at(feet),
            regions: RegionSign::starting_in(region),
            game,
            terrain: Terrain::new(),
            effects: Effects::new(),
            hud: Hud::new(),
            bag: None,
            milking: None,
            task: None,
            seconds: 0.0,
            seconds_walking: 0.0,
            dust_clock: 0.0,
        }
    }

    pub fn step(&mut self, controls: &mut Controls, seconds: f32) -> Flow {
        self.seconds += seconds;
        if let Some(flow) = self.step_overlays(controls, seconds) {
            return flow;
        }
        if self.game.pass_time(seconds) {
            self.save();
            self.hud
                .toast(format!("Dia {}", self.game.calendar.day()), None);
        }
        self.celebrate_missions();
        self.effects.step(seconds);
        let is_night = self.game.calendar.darkness() > NIGHT_FROM;
        self.effects.stir_critters(seconds, self.view(), is_night);
        for slot in self.effects.take_landed() {
            self.hud.pop(slot);
        }
        self.hud.step(seconds);
        if let Some(bag) = &mut self.bag {
            if !bag.step(controls, &mut self.game.inventory) {
                self.bag = None;
            }
            self.settle(Stride::default(), seconds);
            return Flow::Stay;
        }
        if controls.take(Action::Inventory) {
            self.bag = Some(Bag::open(self.game.inventory.selected_index()));
            return Flow::Stay;
        }
        if controls.take(Action::Back) {
            self.pause = Some(Pause::new());
            return Flow::Stay;
        }
        if let Some(slot) = controls.take_slot() {
            self.game.inventory.select(slot);
        }
        let scroll = controls.take_scroll();
        if scroll != 0 {
            self.game.inventory.select_next(scroll as isize);
        }
        self.advance_task(seconds);
        if self.task.is_none() {
            self.try_chore(controls);
        }
        let stride = if self.task.is_some() {
            Stride::default()
        } else {
            controls.stride()
        };
        self.settle(stride, seconds);
        Flow::Stay
    }

    pub fn draw(&mut self, canvas: &mut Image, art: &Art) {
        let feet = self.game.ren.position();
        let view = self.view();
        self.terrain
            .draw(self.game.world(), &art.scenery, canvas, view);
        let stage = Stage {
            game: &self.game,
            art,
            effects: &self.effects,
            view,
            seconds: self.seconds,
        };
        stage.decorate_ground(canvas);
        let mut props = stage.gather();
        props.extend(self.animal_props(art));
        props.push(self.ren_prop(art, feet));
        if let Some(tool) = self.tool_prop(art, feet) {
            props.push(tool);
        }
        scene::paint(canvas, props, view);
        self.effects.draw_particles(canvas, view);
        self.effects.draw_hearts(canvas, art, view);
        let is_free = self.task.is_none() && self.bag.is_none() && self.milking.is_none();
        if let Some(chore) = self.game.chore_ahead().filter(|_| is_free) {
            let above = self.hint_spot(chore);
            let spot = (
                above.x.round() as i32 - view.0,
                above.y.round() as i32 - view.1,
            );
            hud::draw_hint(canvas, art, chore, spot, self.seconds);
        }
        self.regions.draw(canvas, art);
        self.hud.draw(canvas, art, &self.game);
        self.effects.draw_flights(canvas, art);
        self.draw_seed_note(canvas, art);
        if let Some(bag) = &self.bag {
            bag.draw(canvas, art, &self.game.inventory);
        }
        if let Some(milking) = &self.milking {
            milking.draw(canvas, art);
        }
        if let Some(pause) = &self.pause {
            pause.draw(canvas, art, self.seconds);
        }
    }

    pub fn darkness(&self) -> f32 {
        let fade = (1.0 - self.seconds / FADE_SECONDS).max(0.0);
        let sleep = self.slumber.map_or(0.0, |elapsed| {
            let half = SLUMBER_SECONDS / 2.0;
            1.0 - ((elapsed - half).abs() / half).min(1.0)
        });
        fade.max(sleep).max(self.game.calendar.darkness())
    }

    pub fn save(&mut self) -> bool {
        match self.source.save_progress(&self.game.snapshot()) {
            Ok(()) => true,
            Err(error) => {
                self.hud
                    .toast(format!("Não consegui salvar: {error}"), None);
                false
            }
        }
    }

    fn step_overlays(&mut self, controls: &mut Controls, seconds: f32) -> Option<Flow> {
        if let Some(milking) = &mut self.milking {
            let outcome = milking.step(controls, seconds);
            let cow = milking.cow;
            match outcome {
                Outcome::Going => {}
                Outcome::GaveUp => self.milking = None,
                Outcome::Filled => {
                    self.milking = None;
                    let at = self.game.ren.facing_tile();
                    let happening = self.game.perform(Chore::Milk(cow), at);
                    self.react(Chore::Milk(cow), at, happening);
                }
            }
            self.effects.step(seconds);
            self.hud.step(seconds);
            return Some(Flow::Stay);
        }
        if let Some(elapsed) = &mut self.slumber {
            let before = *elapsed;
            *elapsed += seconds;
            let after = *elapsed;
            let half = SLUMBER_SECONDS / 2.0;
            if before < half && after >= half {
                let doorstep = self.game.ren.facing_tile();
                let happening = self.game.perform(Chore::Sleep, doorstep);
                self.react(Chore::Sleep, doorstep, happening);
            }
            if after >= SLUMBER_SECONDS {
                self.slumber = None;
            }
            self.hud.step(seconds);
            return Some(Flow::Stay);
        }
        let pause = self.pause.as_mut()?;
        let choice = pause.step(controls)?;
        self.pause = None;
        match choice {
            PauseChoice::Resume => Some(Flow::Stay),
            PauseChoice::ToMenu => {
                self.save();
                Some(Flow::Go(Screen::Title(Title::new(self.library.clone()))))
            }
            PauseChoice::Quit => {
                self.save();
                Some(Flow::Quit)
            }
        }
    }

    fn view(&self) -> (i32, i32) {
        let world = self.game.world();
        let size = (world.width() * TILE_SIZE, world.height() * TILE_SIZE);
        self.camera.view(self.game.ren.position(), size)
    }

    fn settle(&mut self, stride: Stride, seconds: f32) {
        self.game.walk(stride, seconds);
        self.seconds_walking = match self.game.ren.gait() {
            Gait::Standing => 0.0,
            Gait::Walking | Gait::Trotting => self.seconds_walking + seconds,
        };
        let feet = self.game.ren.position();
        self.rustle(feet, seconds);
        if self.game.ren.gait() == Gait::Trotting {
            self.dust_clock += seconds;
            if self.dust_clock > DUST_EVERY {
                self.dust_clock = 0.0;
                self.effects.burst(Burst::Dust, feet, 2);
            }
        }
        self.camera.follow(feet, seconds);
        self.regions
            .notice(Region::under(self.game.world(), feet.tile()), seconds);
    }

    fn advance_task(&mut self, seconds: f32) {
        if let Some(task) = &mut self.task {
            task.left -= seconds;
            if task.left <= 0.0 {
                self.task = None;
            }
        }
    }

    fn try_chore(&mut self, controls: &mut Controls) {
        let pressed = controls.take(Action::Interact);
        if !pressed && !controls.is_held(Action::Interact) {
            return;
        }
        let at = self.game.ren.facing_tile();
        let Some(chore) = self.game.chore_ahead() else {
            return;
        };
        if chore == Chore::Sleep {
            self.slumber = Some(0.0);
            return;
        }
        if let Chore::Milk(cow) = chore {
            if pressed {
                let name = self.game.herd.animals()[cow].name;
                self.milking = Some(Milking::start(cow, name));
            }
            return;
        }
        let repeats = matches!(
            chore,
            Chore::Chop | Chore::Dig | Chore::Gather | Chore::Water
        );
        if !pressed && !repeats {
            return;
        }
        let happening = self.game.perform(chore, at);
        self.react(chore, at, happening);
        self.task = Some(Task::new(chore));
    }

    fn react(&mut self, chore: Chore, at: TilePos, happening: Happening) {
        let spot = at.center();
        let canopy = Point::new(spot.x, spot.y - CANOPY_RISE);
        match happening {
            Happening::GateMoved { .. } => self.effects.burst(Burst::Dust, spot, 4),
            Happening::Found(kind) => {
                self.effects.burst(Burst::Sparkles, spot, 16);
                self.hud.toast(format!("Achou: {}", kind.name()), None);
            }
            Happening::Harvested(gains) => {
                self.effects.burst(Burst::Leaves, spot, 6);
                self.terrain.forget(at);
                for (item, count) in gains {
                    self.collect(item, count, spot);
                }
            }
            Happening::Struck { .. } => {
                self.effects.shake(at);
                self.effects.burst(Burst::Chips, spot, 5);
                self.effects.burst(Burst::Leaves, canopy, 4);
            }
            Happening::Felled { wood } => {
                self.effects.burst(Burst::Leaves, canopy, 24);
                self.effects.burst(Burst::Chips, spot, 10);
                self.terrain.forget(at);
                self.collect(Item::Wood, wood, spot);
            }
            Happening::Tilled => {
                self.effects.burst(Burst::Dirt, spot, 12);
                self.terrain.forget(at);
            }
            Happening::Sowed => self.effects.burst(Burst::Dirt, spot, 4),
            Happening::Watered => self.effects.burst(Burst::Splash, spot, 12),
            Happening::Refilled => {
                self.effects.burst(Burst::Splash, spot, 16);
                self.hud.toast("Regador cheio", Some(Item::WateringCan));
            }
            Happening::Shoveled { .. } => self.effects.burst(Burst::Dirt, spot, 8),
            Happening::Unearthed(find) => {
                self.effects.burst(Burst::Dirt, spot, 14);
                match find {
                    Some(item) => self.collect(item, 1, spot),
                    None => self.hud.toast("Só terra desta vez", None),
                }
            }
            Happening::Ate => {
                let mouth = self.game.ren.position();
                self.effects
                    .burst(Burst::Crumbs, Point::new(mouth.x, mouth.y - 4.0), 8);
                self.effects
                    .cheer(Point::new(mouth.x, mouth.y - CANOPY_RISE - 12.0));
            }
            Happening::Petted { species, first } => {
                self.effects.cheer(self.hint_spot(chore));
                if first {
                    self.hud
                        .toast(gratitude(species, self.animal_name(chore)), None);
                }
            }
            Happening::Fed(Species::Chicken) => {
                self.effects
                    .burst(Burst::Grain, self.game.ren.facing_point(), 14);
                self.hud.toast("As galinhas vieram comer", Some(Item::Corn));
            }
            Happening::Fed(_) => {
                self.effects.cheer(self.hint_spot(chore));
                let name = self.animal_name(chore);
                self.hud
                    .toast(format!("{name} tomou o leite todinho"), Some(Item::Milk));
            }
            Happening::Milked => {
                self.effects.burst(Burst::Splash, spot, 6);
                self.collect(Item::Milk, 1, spot);
            }
            Happening::BagFull => self.hud.toast("A bolsa está cheia", None),
            Happening::Slept => {
                let day = self.game.calendar.day();
                let saved = self.save();
                let greeting = if saved {
                    format!("Bom dia! Dia {day}, jogo salvo")
                } else {
                    format!("Bom dia! Dia {day}")
                };
                self.hud.toast(greeting, None);
            }
            Happening::CanEmpty => self.hud.toast(
                "Regador vazio: encha no poço ou no rio",
                Some(Item::WateringCan),
            ),
        }
    }

    fn celebrate_missions(&mut self) {
        for mission in self.game.take_accomplished() {
            self.hud
                .toast(format!("Missão cumprida: {}", mission.describe()), None);
            let (item, count) = mission.reward;
            let feet = self.game.ren.position();
            self.effects
                .burst(Burst::Sparkles, Point::new(feet.x, feet.y - 20.0), 18);
            self.collect(item, count, Point::new(feet.x, feet.y - 20.0));
        }
    }

    fn rustle(&mut self, feet: Point, seconds: f32) {
        if self.game.ren.gait() == Gait::Standing {
            return;
        }
        let burst = match self.game.world().tile(feet.tile()).feature() {
            Feature::TallGrass => Burst::Leaves,
            Feature::Flowers => Burst::Petals,
            _ => return,
        };
        self.dust_clock += seconds;
        if self.dust_clock > RUSTLE_EVERY {
            self.dust_clock = 0.0;
            self.effects.burst(burst, feet, 2);
        }
    }

    fn animal_name(&self, chore: Chore) -> &'static str {
        match chore {
            Chore::Pet(index) | Chore::Feed(index) | Chore::Milk(index) => {
                self.game.herd.animals()[index].name
            }
            _ => "",
        }
    }

    fn hint_spot(&self, chore: Chore) -> Point {
        match chore {
            Chore::Pet(index) | Chore::Feed(index) | Chore::Milk(index) => {
                let animal = &self.game.herd.animals()[index];
                let at = animal.position();
                Point::new(at.x, at.y - height_of(animal.species))
            }
            Chore::FeedChickens => {
                let front = self.game.ren.facing_point();
                Point::new(front.x, front.y - 12.0)
            }
            _ => {
                let tile = self.game.ren.facing_tile();
                Point::new(
                    (tile.x * TILE_SIZE + TILE_SIZE / 2) as f32,
                    (tile.y * TILE_SIZE) as f32,
                )
            }
        }
    }

    fn animal_props<'a>(&self, art: &'a Art) -> Vec<Prop<'a>> {
        self.game
            .herd
            .animals()
            .iter()
            .map(|animal| {
                let sprite = art
                    .animals
                    .frame(animal.species, animal.is_moving(), self.seconds);
                let at = animal.position();
                let foot = (at.x.round() as i32, at.y.round() as i32);
                Prop::standing(sprite, foot, animal.facing_left())
            })
            .collect()
    }

    fn collect(&mut self, item: Item, count: u16, from: Point) {
        let view = self.view();
        let screen = (from.x as i32 - view.0, from.y as i32 - view.1 - 10);
        let slot = self
            .game
            .inventory
            .position(item)
            .filter(|slot| *slot < HOTBAR)
            .unwrap_or(HOTBAR - 1);
        self.effects.fly(item, screen, slot);
        self.hud
            .toast(format!("+{count} {}", item.name()), Some(item));
    }

    fn ren_prop<'a>(&self, art: &'a Art, feet: Point) -> Prop<'a> {
        let (gait, dip) = match &self.task {
            Some(task) => (
                Gait::Standing,
                i32::from((0.35..0.7).contains(&task.progress())),
            ),
            None => (self.game.ren.gait(), 0),
        };
        let (sprite, mirrored) = art
            .ren
            .frame(self.game.ren.facing(), gait, self.seconds_walking);
        let foot = (feet.x.round() as i32, feet.y.round() as i32 + dip);
        Prop::standing(sprite, foot, mirrored)
    }

    fn tool_prop<'a>(&self, art: &'a Art, feet: Point) -> Option<Prop<'a>> {
        let task = self.task.as_ref()?;
        let item = tool_of(task.chore)?;
        let progress = task.progress();
        let facing = self.game.ren.facing();
        let turns = match item {
            Item::WateringCan => 1,
            Item::Bread => 0,
            _ => ((progress * 3.0) as i32).min(2) - 1,
        };
        let swing = progress * 8.0;
        let (x, y, base) = match facing {
            Facing::Right => (
                feet.x + 2.0 + swing * 0.6,
                feet.y - 22.0 + swing,
                feet.y + 1.0,
            ),
            Facing::Left => (
                feet.x - 2.0 - ICON_SIZE as f32 - swing * 0.6,
                feet.y - 22.0 + swing,
                feet.y + 1.0,
            ),
            Facing::Down => (feet.x - 2.0, feet.y - 16.0 + swing * 0.5, feet.y + 2.0),
            Facing::Up => (feet.x - 8.0, feet.y - 28.0 + swing * 0.3, feet.y - 1.0),
        };
        let image = art.icons.turned(item, turns);
        let corner = (x.round() as i32, y.round() as i32);
        Some(Prop::floating(
            image,
            corner,
            base.round() as i32,
            facing == Facing::Left,
        ))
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

fn height_of(species: Species) -> f32 {
    match species {
        Species::Cow => 24.0,
        Species::Dog => 16.0,
        Species::Cat => 14.0,
        Species::Chicken => 12.0,
    }
}

fn gratitude(species: Species, name: &str) -> String {
    match species {
        Species::Cat => format!("{name} ronronou"),
        Species::Dog => format!("{name} abanou o rabo"),
        Species::Chicken => "A galinha cacarejou".to_owned(),
        Species::Cow => format!("{name} mugiu feliz"),
    }
}

fn tool_of(chore: Chore) -> Option<Item> {
    match chore {
        Chore::Chop => Some(Item::Axe),
        Chore::Till => Some(Item::Hoe),
        Chore::Dig => Some(Item::Shovel),
        Chore::Water | Chore::Refill => Some(Item::WateringCan),
        Chore::Eat => Some(Item::Bread),
        _ => None,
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
