use std::str::FromStr;

use crate::domain::animals::Care;
use crate::domain::garden::{CropKind, Plant, Plot};
use crate::domain::geometry::{Point, TilePos};
use crate::domain::inventory::{HOTBAR, SLOTS, Stack};
use crate::domain::items::Item;
use crate::domain::progress::Progress;
use crate::domain::ren::Facing;
use crate::domain::world::{TILE_KINDS, Tile, TreasureKind};

use super::{
    ANIMALS_SECTION, BAG_SECTION, CHANGES_SECTION, DAY_KEY, DRY, EGGS_KEY, EMPTY_PLOT, FACINGS,
    FED, FINDINGS_SECTION, GARDEN_SECTION, HAND_KEY, HOLES_SECTION, MAGIC, MILKED,
    MISSIONS_SECTION, NOTE_MARK, PETTED, REN_KEY, TIME_KEY, VERSION, WATER_KEY, WET,
};

const BYTE_ORDER_MARK: char = '\u{feff}';

#[derive(Debug, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub reason: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Bag,
    Changes,
    Garden,
    Findings,
    Holes,
    Animals,
    Missions,
}

#[derive(Clone, Copy)]
struct Line<'a> {
    number: usize,
    text: &'a str,
}

impl<'a> Line<'a> {
    fn error(self, reason: impl Into<String>) -> ParseError {
        ParseError {
            line: self.number,
            reason: reason.into(),
        }
    }

    fn words(self) -> Words<'a> {
        Words {
            line: self,
            rest: self.text.split_whitespace(),
        }
    }
}

struct Words<'a> {
    line: Line<'a>,
    rest: std::str::SplitWhitespace<'a>,
}

impl<'a> Words<'a> {
    fn word(&mut self, what: &str) -> Result<&'a str, ParseError> {
        self.rest
            .next()
            .ok_or_else(|| self.line.error(format!("falta {what}")))
    }

    fn number<T: FromStr>(&mut self, what: &str) -> Result<T, ParseError> {
        let word = self.word(what)?;
        word.parse().map_err(|_| {
            self.line
                .error(format!("{what} precisa ser um número, e veio '{word}'"))
        })
    }

    fn tile(&mut self) -> Result<TilePos, ParseError> {
        Ok(TilePos::new(self.number("o x")?, self.number("o y")?))
    }

    fn finish(mut self) -> Result<(), ParseError> {
        match self.rest.next() {
            Some(leftover) => Err(self
                .line
                .error(format!("sobrou '{leftover}' no fim da linha"))),
            None => Ok(()),
        }
    }
}

#[derive(Default)]
struct Draft {
    day: Option<u32>,
    minute: Option<u32>,
    ren: Option<(Point, Facing)>,
    water: u8,
    selected: usize,
    slots: [Option<Stack>; SLOTS],
    alterations: Vec<(TilePos, Tile)>,
    plots: Vec<(TilePos, Plot)>,
    findings: Vec<(TilePos, TreasureKind)>,
    holes: Vec<TilePos>,
    eggs: u8,
    cares: Vec<Care>,
    tallies: Vec<u8>,
}

pub fn parse(text: &str) -> Result<Progress, ParseError> {
    let text = text.strip_prefix(BYTE_ORDER_MARK).unwrap_or(text);
    let mut lines = text.lines().enumerate().map(|(index, text)| Line {
        number: index + 1,
        text: text.trim(),
    });
    let magic = format!("{MAGIC} {VERSION}");
    match lines.find(|line| !line.text.is_empty()) {
        Some(line) if line.text == magic => {}
        Some(line) => return Err(line.error(format!("a primeira linha precisa ser '{magic}'"))),
        None => {
            return Err(ParseError {
                line: 1,
                reason: "o arquivo está vazio".to_owned(),
            });
        }
    }
    let mut draft = Draft::default();
    let mut section = None;
    for line in lines {
        if line.text.is_empty() || line.text.starts_with(NOTE_MARK) {
            continue;
        }
        if let Some(name) = line
            .text
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            section = Some(
                section_named(name)
                    .ok_or_else(|| line.error(format!("não conheço a seção [{name}]")))?,
            );
            continue;
        }
        match section {
            None => draft.header(line)?,
            Some(Section::Bag) => draft.bag(line)?,
            Some(Section::Changes) => draft.change(line)?,
            Some(Section::Garden) => draft.plot(line)?,
            Some(Section::Findings) => draft.finding(line)?,
            Some(Section::Holes) => draft.hole(line)?,
            Some(Section::Animals) => draft.care(line)?,
            Some(Section::Missions) => draft.tally(line)?,
        }
    }
    let last = text.lines().count().max(1);
    draft.finish(last)
}

fn section_named(name: &str) -> Option<Section> {
    [
        (BAG_SECTION, Section::Bag),
        (CHANGES_SECTION, Section::Changes),
        (GARDEN_SECTION, Section::Garden),
        (FINDINGS_SECTION, Section::Findings),
        (HOLES_SECTION, Section::Holes),
        (ANIMALS_SECTION, Section::Animals),
        (MISSIONS_SECTION, Section::Missions),
    ]
    .into_iter()
    .find(|(known, _)| known.eq_ignore_ascii_case(name.trim()))
    .map(|(_, section)| section)
}

impl Draft {
    fn header(&mut self, line: Line) -> Result<(), ParseError> {
        let (key, value) = line
            .text
            .split_once(':')
            .ok_or_else(|| line.error("esperava uma linha no formato 'chave: valor'"))?;
        let value_line = Line {
            number: line.number,
            text: value.trim(),
        };
        let mut words = value_line.words();
        match key.trim().to_lowercase().as_str() {
            DAY_KEY => self.day = Some(words.number("o dia")?),
            TIME_KEY => {
                self.minute = Some(clock(value_line)?);
                return Ok(());
            }
            REN_KEY => {
                let feet = Point::new(words.number("o x do Ren")?, words.number("o y do Ren")?);
                let facing = facing(line, words.word("para onde o Ren olha")?)?;
                self.ren = Some((feet, facing));
            }
            WATER_KEY => self.water = words.number("a água do regador")?,
            EGGS_KEY => self.eggs = words.number("os ovos")?,
            HAND_KEY => {
                let slot: usize = words.number("o espaço da mão")?;
                if !(1..=HOTBAR).contains(&slot) {
                    return Err(line.error(format!("a mão vai de 1 a {HOTBAR}, e veio {slot}")));
                }
                self.selected = slot - 1;
            }
            other => return Err(line.error(format!("não conheço a chave '{other}'"))),
        }
        words.finish()
    }

    fn bag(&mut self, line: Line) -> Result<(), ParseError> {
        let mut words = line.words();
        let slot: usize = words.number("o espaço")?;
        if !(1..=SLOTS).contains(&slot) {
            return Err(line.error(format!("a bolsa tem espaços de 1 a {SLOTS}, e veio {slot}")));
        }
        let key = words.word("o item")?;
        let item =
            Item::from_key(key).ok_or_else(|| line.error(format!("não conheço o item '{key}'")))?;
        let count: u16 = words.number("a quantidade")?;
        if count == 0 || count > item.stack_limit() {
            return Err(line.error(format!(
                "{} cabe de 1 a {} por espaço",
                item.name(),
                item.stack_limit()
            )));
        }
        self.slots[slot - 1] = Some(Stack { item, count });
        words.finish()
    }

    fn change(&mut self, line: Line) -> Result<(), ParseError> {
        let mut words = line.words();
        let at = words.tile()?;
        let symbol = words.word("o símbolo do terreno")?;
        let tile = TILE_KINDS
            .iter()
            .position(|kind| symbol.len() == 1 && kind.symbol == symbol.as_bytes()[0])
            .map(Tile::from_index)
            .ok_or_else(|| line.error(format!("não conheço o terreno '{symbol}'")))?;
        self.alterations.push((at, tile));
        words.finish()
    }

    fn plot(&mut self, line: Line) -> Result<(), ParseError> {
        let mut words = line.words();
        let at = words.tile()?;
        let crop = words.word("a planta")?;
        let age: u8 = words.number("a idade")?;
        let plant = if crop == EMPTY_PLOT {
            None
        } else {
            let kind = CropKind::from_key(crop)
                .ok_or_else(|| line.error(format!("não conheço a planta '{crop}'")))?;
            Some(Plant { kind, age })
        };
        let watered = match words.word("se está regada")? {
            WET => true,
            DRY => false,
            other => {
                return Err(
                    line.error(format!("a terra fica '{WET}' ou '{DRY}', e veio '{other}'"))
                );
            }
        };
        self.plots.push((at, Plot { plant, watered }));
        words.finish()
    }

    fn finding(&mut self, line: Line) -> Result<(), ParseError> {
        let mut words = line.words();
        let at = words.tile()?;
        let key = words.word("o achado")?;
        let kind = TreasureKind::from_key(key)
            .ok_or_else(|| line.error(format!("não conheço o achado '{key}'")))?;
        self.findings.push((at, kind));
        words.finish()
    }

    fn hole(&mut self, line: Line) -> Result<(), ParseError> {
        let mut words = line.words();
        self.holes.push(words.tile()?);
        words.finish()
    }

    fn care(&mut self, line: Line) -> Result<(), ParseError> {
        let mut words = line.words();
        let index: usize = words.number("o número do bicho")?;
        if index == 0 {
            return Err(line.error("os bichos são contados a partir de 1"));
        }
        if self.cares.len() < index {
            self.cares.resize(index, Care::default());
        }
        let care = &mut self.cares[index - 1];
        for word in words.rest.by_ref() {
            match word {
                PETTED => care.petted = true,
                FED => care.fed = true,
                MILKED => care.milked = true,
                other => {
                    return Err(line.error(format!(
                        "um bicho recebe '{PETTED}', '{FED}' ou '{MILKED}', e veio '{other}'"
                    )));
                }
            }
        }
        Ok(())
    }

    fn tally(&mut self, line: Line) -> Result<(), ParseError> {
        let mut words = line.words();
        let index: usize = words.number("o número da missão")?;
        let done: u8 = words.number("quantas vezes foi feita")?;
        if index == 0 {
            return Err(line.error("as missões são contadas a partir de 1"));
        }
        if self.tallies.len() < index {
            self.tallies.resize(index, 0);
        }
        self.tallies[index - 1] = done;
        words.finish()
    }

    fn finish(self, last_line: usize) -> Result<Progress, ParseError> {
        let missing = |what: &str| ParseError {
            line: last_line,
            reason: format!("falta a linha '{what}: ...' no começo do arquivo"),
        };
        let (feet, facing) = self.ren.ok_or_else(|| missing(REN_KEY))?;
        Ok(Progress {
            day: self.day.ok_or_else(|| missing(DAY_KEY))?,
            minute: self.minute.ok_or_else(|| missing(TIME_KEY))?,
            feet,
            facing,
            water: self.water,
            selected: self.selected,
            slots: self.slots,
            alterations: self.alterations,
            plots: self.plots,
            findings: self.findings,
            holes: self.holes,
            eggs: self.eggs,
            cares: self.cares,
            tallies: self.tallies,
        })
    }
}

fn clock(line: Line) -> Result<u32, ParseError> {
    let shape = || {
        line.error(format!(
            "a hora precisa ser no formato 14:25, e veio '{}'",
            line.text
        ))
    };
    let (hours, minutes) = line.text.split_once(':').ok_or_else(shape)?;
    let hours: u32 = hours.trim().parse().map_err(|_| shape())?;
    let minutes: u32 = minutes.trim().parse().map_err(|_| shape())?;
    if hours > 23 || minutes > 59 {
        return Err(shape());
    }
    Ok(hours * 60 + minutes)
}

fn facing(line: Line, word: &str) -> Result<Facing, ParseError> {
    FACINGS
        .iter()
        .find(|(name, _)| *name == word)
        .map(|(_, facing)| *facing)
        .ok_or_else(|| {
            line.error(format!(
                "o Ren olha para baixo, cima, esquerda ou direita, e veio '{word}'"
            ))
        })
}
