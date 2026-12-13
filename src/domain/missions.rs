use super::items::Item;
use super::random::{Rng, mix};

const MISSIONS_PER_DAY: usize = 3;
const POOL: [(Deed, u8, u8); 10] = [
    (Deed::Watered, 3, 6),
    (Deed::Chopped, 2, 4),
    (Deed::Dug, 2, 4),
    (Deed::Harvested, 3, 6),
    (Deed::Sowed, 3, 5),
    (Deed::Milked, 1, 2),
    (Deed::FedChickens, 1, 1),
    (Deed::PettedAnimal, 2, 4),
    (Deed::Found, 1, 1),
    (Deed::Ate, 1, 1),
];
const REWARDS: [(Item, u16); 5] = [
    (Item::CarrotSeeds, 4),
    (Item::PumpkinSeeds, 3),
    (Item::CornSeeds, 4),
    (Item::WheatSeeds, 5),
    (Item::Bread, 2),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    Watered,
    Chopped,
    Dug,
    Harvested,
    Sowed,
    Milked,
    FedChickens,
    PettedAnimal,
    Found,
    Ate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mission {
    pub deed: Deed,
    pub times: u8,
    pub done: u8,
    pub reward: (Item, u16),
}

impl Mission {
    pub fn is_complete(&self) -> bool {
        self.done >= self.times
    }

    pub fn describe(&self) -> String {
        let times = self.times;
        match self.deed {
            Deed::Watered => format!("Regar a horta {times} vezes"),
            Deed::Chopped => format!("Cortar {times} árvores ou arbustos"),
            Deed::Dug => format!("Cavar {times} buracos"),
            Deed::Harvested => format!("Colher {times} vezes"),
            Deed::Sowed => format!("Plantar {times} sementes"),
            Deed::Milked if times == 1 => "Ordenhar uma vaca".to_owned(),
            Deed::Milked => format!("Ordenhar {times} vezes"),
            Deed::FedChickens => "Dar milho ou trigo às galinhas".to_owned(),
            Deed::PettedAnimal => format!("Fazer carinho em {times} bichos"),
            Deed::Found => "Achar um tesouro".to_owned(),
            Deed::Ate => "Comer um pão".to_owned(),
        }
    }
}

pub struct Board {
    missions: Vec<Mission>,
}

impl Board {
    pub fn for_day(seed: u64, day: u32) -> Board {
        let mut rng = Rng::new(mix(seed ^ u64::from(day).wrapping_mul(0x9E37_79B9)));
        let mut pool: Vec<(Deed, u8, u8)> = POOL.to_vec();
        let mut missions = Vec::with_capacity(MISSIONS_PER_DAY);
        while missions.len() < MISSIONS_PER_DAY && !pool.is_empty() {
            let (deed, fewest, most) = pool.swap_remove(rng.below(pool.len()));
            missions.push(Mission {
                deed,
                times: fewest + rng.below(usize::from(most - fewest) + 1) as u8,
                done: 0,
                reward: *rng.pick(&REWARDS),
            });
        }
        Board { missions }
    }

    pub fn missions(&self) -> &[Mission] {
        &self.missions
    }

    pub fn record(&mut self, deed: Deed) -> Vec<Mission> {
        let mut finished = Vec::new();
        for mission in self
            .missions
            .iter_mut()
            .filter(|mission| mission.deed == deed)
        {
            if !mission.is_complete() {
                mission.done += 1;
                if mission.is_complete() {
                    finished.push(*mission);
                }
            }
        }
        finished
    }

    pub fn tallies(&self) -> Vec<u8> {
        self.missions.iter().map(|mission| mission.done).collect()
    }

    pub fn restore_tallies(&mut self, tallies: &[u8]) {
        for (mission, done) in self.missions.iter_mut().zip(tallies) {
            mission.done = (*done).min(mission.times);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_day_brings_three_different_missions_and_the_same_seed_repeats_them() {
        let board = Board::for_day(42, 3);
        let deeds: Vec<Deed> = board
            .missions()
            .iter()
            .map(|mission| mission.deed)
            .collect();
        assert_eq!(deeds.len(), MISSIONS_PER_DAY);
        assert!(
            deeds
                .iter()
                .enumerate()
                .all(|(index, deed)| !deeds[..index].contains(deed))
        );
        assert_eq!(Board::for_day(42, 3).missions(), board.missions());
        assert_ne!(Board::for_day(42, 4).missions(), board.missions());
    }

    #[test]
    fn a_mission_pays_its_reward_once_when_it_is_complete() {
        let mut board = Board::for_day(7, 1);
        let mission = board.missions()[0];
        let mut paid = Vec::new();
        for _ in 0..mission.times + 2 {
            paid.extend(board.record(mission.deed));
        }
        assert_eq!(paid.len(), 1);
        assert!(board.missions()[0].is_complete());
    }

    #[test]
    fn tallies_come_back_after_a_save() {
        let mut board = Board::for_day(7, 2);
        let deed = board.missions()[1].deed;
        board.record(deed);
        let tallies = board.tallies();
        let mut fresh = Board::for_day(7, 2);
        fresh.restore_tallies(&tallies);
        assert_eq!(fresh.missions(), board.missions());
    }
}
