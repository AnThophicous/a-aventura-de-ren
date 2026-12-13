use std::collections::HashMap;

use super::geometry::TilePos;
use super::items::Item;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CropKind {
    Wheat,
    Corn,
    Carrot,
    Pumpkin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Sprout,
    Young,
    Grown,
    Ripe,
}

impl CropKind {
    pub const ALL: [CropKind; 4] = [Self::Wheat, Self::Corn, Self::Carrot, Self::Pumpkin];

    pub fn key(self) -> &'static str {
        match self {
            Self::Wheat => "trigo",
            Self::Corn => "milho",
            Self::Carrot => "cenoura",
            Self::Pumpkin => "abobora",
        }
    }

    pub fn from_key(key: &str) -> Option<CropKind> {
        Self::ALL.into_iter().find(|kind| kind.key() == key)
    }

    pub fn days_to_ripen(self) -> u8 {
        match self {
            Self::Wheat | Self::Carrot => 3,
            Self::Corn => 4,
            Self::Pumpkin => 5,
        }
    }

    pub fn yield_of(self) -> [(Item, u16); 2] {
        match self {
            Self::Wheat => [(Item::Wheat, 2), (Item::WheatSeeds, 2)],
            Self::Corn => [(Item::Corn, 2), (Item::CornSeeds, 1)],
            Self::Carrot => [(Item::Carrot, 3), (Item::CarrotSeeds, 1)],
            Self::Pumpkin => [(Item::Pumpkin, 1), (Item::PumpkinSeeds, 2)],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plant {
    pub kind: CropKind,
    pub age: u8,
}

impl Plant {
    pub fn stage(self) -> Stage {
        let ripe_at = self.kind.days_to_ripen();
        match self.age {
            age if age >= ripe_at => Stage::Ripe,
            0 => Stage::Sprout,
            age if age * 2 < ripe_at => Stage::Young,
            _ => Stage::Grown,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Plot {
    pub plant: Option<Plant>,
    pub watered: bool,
}

#[derive(Default)]
pub struct Garden {
    plots: HashMap<TilePos, Plot>,
}

impl Garden {
    pub fn restore(plots: impl IntoIterator<Item = (TilePos, Plot)>) -> Garden {
        Garden {
            plots: plots.into_iter().collect(),
        }
    }

    pub fn plot(&self, at: TilePos) -> Plot {
        self.plots.get(&at).copied().unwrap_or_default()
    }

    pub fn plots(&self) -> impl Iterator<Item = (TilePos, Plot)> + '_ {
        self.plots.iter().map(|(at, plot)| (*at, *plot))
    }

    pub fn sow(&mut self, at: TilePos, kind: CropKind) -> bool {
        let plot = self.plots.entry(at).or_default();
        if plot.plant.is_some() {
            return false;
        }
        plot.plant = Some(Plant { kind, age: 0 });
        true
    }

    pub fn water(&mut self, at: TilePos) -> bool {
        let plot = self.plots.entry(at).or_default();
        let was_dry = !plot.watered;
        plot.watered = true;
        was_dry
    }

    pub fn reap(&mut self, at: TilePos) -> Option<CropKind> {
        let plot = self.plots.get_mut(&at)?;
        let plant = plot.plant.filter(|plant| plant.stage() == Stage::Ripe)?;
        plot.plant = None;
        Some(plant.kind)
    }

    pub fn new_day(&mut self) {
        for plot in self.plots.values_mut() {
            if let Some(plant) = plot.plant.as_mut().filter(|_| plot.watered) {
                plant.age = plant.age.saturating_add(1);
            }
            plot.watered = false;
        }
        self.plots.retain(|_, plot| plot.plant.is_some());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPOT: TilePos = TilePos::new(3, 4);

    #[test]
    fn a_crop_only_grows_on_the_days_it_was_watered() {
        let mut garden = Garden::default();
        assert!(garden.sow(SPOT, CropKind::Wheat));
        garden.new_day();
        assert_eq!(garden.plot(SPOT).plant.map(|plant| plant.age), Some(0));
        for _ in 0..3 {
            garden.water(SPOT);
            garden.new_day();
        }
        assert_eq!(garden.plot(SPOT).plant.map(Plant::stage), Some(Stage::Ripe));
    }

    #[test]
    fn reaping_takes_only_ripe_plants_and_frees_the_plot() {
        let mut garden = Garden::default();
        garden.sow(SPOT, CropKind::Carrot);
        assert_eq!(garden.reap(SPOT), None);
        for _ in 0..3 {
            garden.water(SPOT);
            garden.new_day();
        }
        assert_eq!(garden.reap(SPOT), Some(CropKind::Carrot));
        assert_eq!(garden.plot(SPOT).plant, None);
        assert!(garden.sow(SPOT, CropKind::Corn));
    }

    #[test]
    fn a_sowed_plot_does_not_take_a_second_seed() {
        let mut garden = Garden::default();
        assert!(garden.sow(SPOT, CropKind::Pumpkin));
        assert!(!garden.sow(SPOT, CropKind::Corn));
    }

    #[test]
    fn plants_look_older_as_the_days_pass() {
        let stages: Vec<Stage> = (0..=4)
            .map(|age| {
                Plant {
                    kind: CropKind::Corn,
                    age,
                }
                .stage()
            })
            .collect();
        assert_eq!(
            stages,
            [
                Stage::Sprout,
                Stage::Young,
                Stage::Grown,
                Stage::Grown,
                Stage::Ripe
            ]
        );
    }
}
