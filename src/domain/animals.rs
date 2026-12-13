use super::geometry::{Point, TILE_SIZE, TilePos, length};
use super::random::Rng;
use super::world::WorldMap;

const ARRIVED: f32 = 2.0;
const FOLLOW_FROM: f32 = 36.0;
const FOLLOW_UNTIL: f32 = 260.0;
const FOLLOW_SPEED: f32 = 78.0;
const CALL_SECONDS: f32 = 8.0;
const FLOCK_SPREAD: f32 = 6.0;
const CHICKENS: usize = 4;
const COW_NAMES: [&str; 2] = ["Mimosa", "Estrela"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Species {
    Cat,
    Dog,
    Chicken,
    Cow,
}

impl Species {
    fn pace(self) -> f32 {
        match self {
            Self::Cat => 24.0,
            Self::Dog => 38.0,
            Self::Chicken => 20.0,
            Self::Cow => 9.0,
        }
    }

    fn rest(self) -> (f32, f32) {
        match self {
            Self::Cat => (2.0, 7.0),
            Self::Dog => (1.0, 4.0),
            Self::Chicken => (0.6, 2.5),
            Self::Cow => (3.0, 9.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pen {
    corner: TilePos,
    size: (i32, i32),
}

impl Pen {
    pub const fn new(corner: TilePos, size: (i32, i32)) -> Pen {
        Pen { corner, size }
    }

    fn spot(&self, rng: &mut Rng) -> Point {
        let x =
            (self.corner.x as f32 + rng.between(0.3, self.size.0 as f32 - 0.3)) * TILE_SIZE as f32;
        let y =
            (self.corner.y as f32 + rng.between(0.3, self.size.1 as f32 - 0.3)) * TILE_SIZE as f32;
        Point::new(x, y)
    }

    fn holds(&self, point: Point) -> bool {
        let tile = point.tile();
        (self.corner.x..self.corner.x + self.size.0).contains(&tile.x)
            && (self.corner.y..self.corner.y + self.size.1).contains(&tile.y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pens {
    pub yard: Pen,
    pub coop: Pen,
    pub pasture: Pen,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Care {
    pub petted: bool,
    pub fed: bool,
    pub milked: bool,
}

pub struct Animal {
    pub species: Species,
    pub name: &'static str,
    pub care: Care,
    position: Point,
    target: Option<Point>,
    resting: f32,
    called: f32,
    facing_left: bool,
    pen: Pen,
}

impl Animal {
    fn new(species: Species, name: &'static str, pen: Pen, rng: &mut Rng) -> Animal {
        Animal {
            species,
            name,
            care: Care::default(),
            position: pen.spot(rng),
            target: None,
            resting: rng.between(0.0, 2.0),
            called: 0.0,
            facing_left: rng.chance(0.5),
            pen,
        }
    }

    pub fn position(&self) -> Point {
        self.position
    }

    pub fn facing_left(&self) -> bool {
        self.facing_left
    }

    pub fn is_moving(&self) -> bool {
        self.target.is_some() && self.resting <= 0.0
    }

    fn step(&mut self, seconds: f32, ren: Point, world: &WorldMap, rng: &mut Rng) {
        self.called = (self.called - seconds).max(0.0);
        let distance_to_ren = length(ren.x - self.position.x, ren.y - self.position.y);
        let follows =
            self.species == Species::Dog && (FOLLOW_FROM..FOLLOW_UNTIL).contains(&distance_to_ren);
        if follows {
            self.resting = 0.0;
            self.target = Some(Point::new(ren.x - 14.0, ren.y + 4.0));
        }
        if self.resting > 0.0 {
            self.resting -= seconds;
            return;
        }
        let Some(target) = self.target else {
            self.target = Some(self.pen.spot(rng));
            return;
        };
        let (dx, dy) = (target.x - self.position.x, target.y - self.position.y);
        let distance = length(dx, dy);
        if distance < ARRIVED {
            self.target = None;
            let (shortest, longest) = self.species.rest();
            self.resting = if self.called > 0.0 {
                self.called
            } else {
                rng.between(shortest, longest)
            };
            return;
        }
        let pace = if follows {
            FOLLOW_SPEED
        } else {
            self.species.pace()
        };
        let travel = (pace * seconds).min(distance);
        let next = Point::new(
            self.position.x + dx / distance * travel,
            self.position.y + dy / distance * travel,
        );
        let stays_home = follows || self.species == Species::Dog || self.pen.holds(next);
        if stays_home && world.is_walkable(next.tile()) {
            self.position = next;
            if dx.abs() > 0.2 {
                self.facing_left = dx < 0.0;
            }
        } else {
            self.target = None;
            self.resting = 0.5;
        }
    }

    fn call_to(&mut self, spot: Point) {
        if self.pen.holds(spot) {
            self.target = Some(spot);
            self.resting = 0.0;
            self.called = CALL_SECONDS;
        }
    }
}

pub struct Herd {
    animals: Vec<Animal>,
    rng: Rng,
}

impl Herd {
    pub fn settle(pens: Pens, seed: u64) -> Herd {
        let mut rng = Rng::new(seed);
        let mut animals = vec![
            Animal::new(Species::Cat, "Paçoca", pens.yard, &mut rng),
            Animal::new(Species::Dog, "Pipoca", pens.yard, &mut rng),
        ];
        for _ in 0..CHICKENS {
            animals.push(Animal::new(
                Species::Chicken,
                "Galinha",
                pens.coop,
                &mut rng,
            ));
        }
        for name in COW_NAMES {
            animals.push(Animal::new(Species::Cow, name, pens.pasture, &mut rng));
        }
        Herd { animals, rng }
    }

    pub fn animals(&self) -> &[Animal] {
        &self.animals
    }

    pub fn animal_mut(&mut self, index: usize) -> &mut Animal {
        &mut self.animals[index]
    }

    pub fn step(&mut self, seconds: f32, ren: Point, world: &WorldMap) {
        for animal in &mut self.animals {
            animal.step(seconds, ren, world, &mut self.rng);
        }
    }

    pub fn near(&self, spot: Point, reach: f32) -> Option<usize> {
        self.animals
            .iter()
            .enumerate()
            .map(|(index, animal)| {
                let away = length(animal.position.x - spot.x, animal.position.y - spot.y);
                (index, away)
            })
            .filter(|(_, away)| *away <= reach)
            .min_by(|first, second| first.1.total_cmp(&second.1))
            .map(|(index, _)| index)
    }

    pub fn call(&mut self, species: Species, spot: Point) {
        for animal in self
            .animals
            .iter_mut()
            .filter(|animal| animal.species == species)
        {
            let nudge = (
                self.rng.between(-FLOCK_SPREAD, FLOCK_SPREAD),
                self.rng.between(-FLOCK_SPREAD, FLOCK_SPREAD),
            );
            animal.call_to(Point::new(spot.x + nudge.0, spot.y + nudge.1));
        }
    }

    pub fn feed(&mut self, species: Species) {
        for animal in self
            .animals
            .iter_mut()
            .filter(|animal| animal.species == species)
        {
            animal.care.fed = true;
        }
    }

    pub fn count_fed(&self, species: Species) -> usize {
        self.animals
            .iter()
            .filter(|animal| animal.species == species && animal.care.fed)
            .count()
    }

    pub fn new_day(&mut self) {
        for animal in &mut self.animals {
            animal.care = Care::default();
        }
    }

    pub fn cares(&self) -> Vec<Care> {
        self.animals.iter().map(|animal| animal.care).collect()
    }

    pub fn restore_cares(&mut self, cares: &[Care]) {
        for (animal, care) in self.animals.iter_mut().zip(cares) {
            animal.care = *care;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::grid::Grid;
    use crate::domain::seed::Seed;
    use crate::domain::world::{Feature, Ground, Tile};

    fn open_field() -> WorldMap {
        let grass = Tile::compose(Ground::Grass, Feature::Empty).unwrap();
        WorldMap::new(
            Seed::new(3),
            Grid::filled(64, 64, grass),
            Vec::new(),
            Vec::new(),
        )
    }

    fn pens() -> Pens {
        Pens {
            yard: Pen::new(TilePos::new(2, 2), (10, 10)),
            coop: Pen::new(TilePos::new(20, 2), (6, 6)),
            pasture: Pen::new(TilePos::new(30, 2), (10, 10)),
        }
    }

    #[test]
    fn everyone_lives_inside_their_own_pen() {
        let world = open_field();
        let mut herd = Herd::settle(pens(), 9);
        for _ in 0..3000 {
            herd.step(1.0 / 30.0, Point::new(900.0, 900.0), &world);
        }
        for animal in herd.animals() {
            let home = match animal.species {
                Species::Cat | Species::Dog => pens().yard,
                Species::Chicken => pens().coop,
                Species::Cow => pens().pasture,
            };
            assert!(home.holds(animal.position()), "{} fugiu", animal.name);
        }
    }

    #[test]
    fn pipoca_trots_after_ren_when_he_is_near() {
        let world = open_field();
        let mut herd = Herd::settle(pens(), 4);
        let dog = herd
            .animals()
            .iter()
            .position(|animal| animal.species == Species::Dog)
            .unwrap();
        let ren = Point::new(
            herd.animals()[dog].position().x + 120.0,
            herd.animals()[dog].position().y,
        );
        for _ in 0..120 {
            herd.step(1.0 / 30.0, ren, &world);
        }
        let away = length(
            ren.x - herd.animals()[dog].position().x,
            ren.y - herd.animals()[dog].position().y,
        );
        assert!(away < FOLLOW_FROM + 20.0);
    }

    #[test]
    fn grain_calls_the_chickens_to_eat() {
        let world = open_field();
        let mut herd = Herd::settle(pens(), 2);
        let grain = Point::new(23.0 * 16.0, 5.0 * 16.0);
        herd.call(Species::Chicken, grain);
        for _ in 0..210 {
            herd.step(1.0 / 30.0, Point::new(0.0, 0.0), &world);
        }
        let close = herd
            .animals()
            .iter()
            .filter(|animal| animal.species == Species::Chicken)
            .filter(|animal| {
                length(animal.position().x - grain.x, animal.position().y - grain.y) < 12.0
            })
            .count();
        assert!(close >= 1);
    }

    #[test]
    fn every_morning_the_care_starts_over() {
        let mut herd = Herd::settle(pens(), 1);
        herd.animal_mut(0).care.petted = true;
        herd.new_day();
        assert!(herd.cares().iter().all(|care| *care == Care::default()));
    }
}
