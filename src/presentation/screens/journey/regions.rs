use crate::domain::generation::is_on_farm;
use crate::domain::geometry::TilePos;
use crate::domain::world::{Ground, WorldMap};
use crate::presentation::art::Art;
use crate::presentation::display::SCREEN_WIDTH;
use crate::presentation::image::Image;
use crate::presentation::palette::Ink;

const SETTLE_SECONDS: f32 = 1.2;
const SHOWN_SECONDS: f32 = 3.4;
const SLIDE_SECONDS: f32 = 0.35;
const RESTING_TOP: i32 = 10;
const HIDDEN_RISE: f32 = 30.0;
const NAME_SCALE: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    Farm,
    Fields,
    Cerrado,
    Woods,
    Highlands,
    Rocks,
    Beach,
    Wetland,
}

impl Region {
    pub fn under(world: &WorldMap, tile: TilePos) -> Option<Region> {
        if is_on_farm(tile) {
            return Some(Region::Farm);
        }
        match world.tile(tile).ground() {
            Ground::Grass => Some(Region::Fields),
            Ground::GoldenGrass => Some(Region::Cerrado),
            Ground::ForestFloor => Some(Region::Woods),
            Ground::Highland => Some(Region::Highlands),
            Ground::Stone => Some(Region::Rocks),
            Ground::Sand => Some(Region::Beach),
            Ground::Marsh => Some(Region::Wetland),
            Ground::DeepWater
            | Ground::ShallowWater
            | Ground::Dirt
            | Ground::Road
            | Ground::Tilled
            | Ground::Wheat
            | Ground::Bridge => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Region::Farm => "Fazenda dos Tios",
            Region::Fields => "Campos",
            Region::Cerrado => "Cerrado",
            Region::Woods => "Mata",
            Region::Highlands => "Serra das Araucárias",
            Region::Rocks => "Rochedos",
            Region::Beach => "Praia",
            Region::Wetland => "Brejo",
        }
    }
}

pub struct RegionSign {
    current: Region,
    candidate: Option<(Region, f32)>,
    announced: Option<(Region, f32)>,
}

impl RegionSign {
    pub fn starting_in(region: Region) -> RegionSign {
        RegionSign {
            current: region,
            candidate: None,
            announced: None,
        }
    }

    pub fn notice(&mut self, region: Option<Region>, seconds: f32) {
        if let Some((_, age)) = &mut self.announced {
            *age += seconds;
        }
        if self.announced.is_some_and(|(_, age)| age > SHOWN_SECONDS) {
            self.announced = None;
        }
        let Some(region) = region.filter(|region| *region != self.current) else {
            self.candidate = None;
            return;
        };
        let waited = match self.candidate {
            Some((candidate, waited)) if candidate == region => waited + seconds,
            _ => seconds,
        };
        if waited >= SETTLE_SECONDS {
            self.current = region;
            self.candidate = None;
            self.announced = Some((region, 0.0));
        } else {
            self.candidate = Some((region, waited));
        }
    }

    pub fn draw(&self, canvas: &mut Image, art: &Art) {
        let Some((region, age)) = self.announced else {
            return;
        };
        let entering = (age / SLIDE_SECONDS).min(1.0);
        let leaving = ((SHOWN_SECONDS - age) / SLIDE_SECONDS).min(1.0);
        let shown = ease(entering.min(leaving));
        let top = RESTING_TOP - ((1.0 - shown) * HIDDEN_RISE) as i32;
        let name = region.name();
        let left = (SCREEN_WIDTH - art.font.width_of(name) * NAME_SCALE) / 2;
        art.font
            .draw_scaled(canvas, name, (left + 1, top + 2), Ink::Outline, NAME_SCALE);
        art.font
            .draw_scaled(canvas, name, (left, top), Ink::Paper, NAME_SCALE);
    }
}

fn ease(amount: f32) -> f32 {
    amount * amount * (3.0 - 2.0 * amount)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_region_is_announced_only_after_ren_stays_in_it() {
        let mut sign = RegionSign::starting_in(Region::Farm);
        sign.notice(Some(Region::Cerrado), 0.5);
        sign.notice(None, 0.5);
        sign.notice(Some(Region::Cerrado), 0.5);
        assert!(sign.announced.is_none());
        sign.notice(Some(Region::Cerrado), 0.8);
        assert_eq!(
            sign.announced.map(|(region, _)| region),
            Some(Region::Cerrado)
        );
        assert_eq!(sign.current, Region::Cerrado);
    }

    #[test]
    fn the_announcement_goes_away_by_itself() {
        let mut sign = RegionSign::starting_in(Region::Farm);
        sign.notice(Some(Region::Woods), 2.0);
        sign.notice(Some(Region::Woods), SHOWN_SECONDS + 0.1);
        assert!(sign.announced.is_none());
    }
}
