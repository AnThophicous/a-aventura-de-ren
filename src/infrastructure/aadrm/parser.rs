use crate::domain::geometry::TilePos;
use crate::domain::grid::Grid;
use crate::domain::seed::Seed;
use crate::domain::world::{
    Landmark, LandmarkKind, TILE_KINDS, Tile, Treasure, TreasureKind, WORLD_SIZE, WorldMap,
};

use super::{
    GENERATED_FROM_KEY, HEIGHT_KEY, LEGEND_SECTION, MAGIC, MAP_SECTION, NOTE_MARK, PLACES_SECTION,
    SEED_KEY, TREASURES_SECTION, VERSION, WIDTH_KEY,
};

const BYTE_ORDER_MARK: char = '\u{feff}';
const SECTION_OPEN: char = '[';
const SECTION_CLOSE: char = ']';
const KEY_SEPARATOR: char = ':';
const HEADER_KEYS: [&str; 4] = [SEED_KEY, GENERATED_FROM_KEY, WIDTH_KEY, HEIGHT_KEY];

pub enum ParsedWorld {
    Complete(WorldMap),
    Outdated(Seed),
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub reason: String,
}

pub fn parse(text: &str) -> Result<ParsedWorld, ParseError> {
    let text = text.strip_prefix(BYTE_ORDER_MARK).unwrap_or(text);
    let lines: Vec<Line> = text
        .lines()
        .enumerate()
        .map(|(index, text)| Line {
            number: index + 1,
            text,
        })
        .collect();
    let (preamble, sections) = split_sections(&lines);
    let header = Header::read(preamble)?;
    if header.generated_from != Some(header.seed) {
        return Ok(ParsedWorld::Outdated(header.seed));
    }
    Contents::read(sections)?.into_world(header.seed)
}

#[derive(Clone, Copy)]
struct Line<'a> {
    number: usize,
    text: &'a str,
}

impl<'a> Line<'a> {
    fn content(self) -> &'a str {
        self.text.trim()
    }

    fn is_blank(self) -> bool {
        self.content().is_empty()
    }

    fn is_note(self) -> bool {
        self.content().starts_with(NOTE_MARK)
    }

    fn section_name(self) -> Option<String> {
        let inside = self
            .content()
            .strip_prefix(SECTION_OPEN)?
            .strip_suffix(SECTION_CLOSE)?;
        Some(inside.trim().to_lowercase())
    }

    fn error(self, reason: impl Into<String>) -> ParseError {
        ParseError {
            line: self.number,
            reason: reason.into(),
        }
    }

    fn fail<T>(self, reason: impl Into<String>) -> Result<T, ParseError> {
        Err(self.error(reason))
    }
}

struct Section<'a> {
    title: Line<'a>,
    name: String,
    body: &'a [Line<'a>],
}

impl<'a> Section<'a> {
    fn entries(&self) -> impl Iterator<Item = Line<'a>> {
        self.body
            .iter()
            .copied()
            .filter(|line| !line.is_blank() && !line.is_note())
    }

    fn rows(&self) -> impl Iterator<Item = Line<'a>> {
        self.body.iter().copied().filter(|line| !line.is_blank())
    }
}

fn split_sections<'a>(lines: &'a [Line<'a>]) -> (&'a [Line<'a>], Vec<Section<'a>>) {
    let titles: Vec<(usize, String)> = lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| line.section_name().map(|name| (index, name)))
        .collect();
    let preamble_end = titles.first().map_or(lines.len(), |(index, _)| *index);
    let sections = titles
        .iter()
        .enumerate()
        .map(|(position, (start, name))| {
            let end = titles
                .get(position + 1)
                .map_or(lines.len(), |(next, _)| *next);
            Section {
                title: lines[*start],
                name: name.clone(),
                body: &lines[start + 1..end],
            }
        })
        .collect();
    (&lines[..preamble_end], sections)
}

struct Header {
    seed: Seed,
    generated_from: Option<Seed>,
}

impl Header {
    fn read(preamble: &[Line]) -> Result<Header, ParseError> {
        let mut meaningful = preamble
            .iter()
            .copied()
            .filter(|line| !line.is_blank() && !line.is_note());
        let Some(magic) = meaningful.next() else {
            return Err(ParseError {
                line: 1,
                reason: format!("a primeira linha precisa ser '{MAGIC} {VERSION}'"),
            });
        };
        check_magic(magic)?;
        let mut fields = HeaderFields::default();
        for line in meaningful {
            fields.read(line)?;
        }
        let Some(seed) = fields.seed else {
            return magic.fail(format!("falta a linha '{SEED_KEY}: ...' logo abaixo desta"));
        };
        Ok(Header {
            seed,
            generated_from: fields.generated_from,
        })
    }
}

fn check_magic(line: Line) -> Result<(), ParseError> {
    let mut words = line.content().split_whitespace();
    if words.next() != Some(MAGIC) {
        return line.fail(format!("a primeira linha precisa ser '{MAGIC} {VERSION}'"));
    }
    match words.next() {
        Some(VERSION) => Ok(()),
        Some(other) => line.fail(format!(
            "este mapa usa a versão {other} do formato, e o jogo lê a versão {VERSION}"
        )),
        None => line.fail(format!(
            "falta a versão do formato: escreva '{MAGIC} {VERSION}'"
        )),
    }
}

#[derive(Default)]
struct HeaderFields {
    seen: Vec<&'static str>,
    seed: Option<Seed>,
    generated_from: Option<Seed>,
}

impl HeaderFields {
    fn read(&mut self, line: Line) -> Result<(), ParseError> {
        let Some((key, value)) = line.content().split_once(KEY_SEPARATOR) else {
            return line.fail("não entendi esta linha; o cabeçalho usa o formato 'chave: valor'");
        };
        let key = key.trim().to_lowercase();
        let Some(field) = HEADER_KEYS.into_iter().find(|known| *known == key) else {
            return line.fail(format!("não conheço a chave '{key}'"));
        };
        if self.seen.contains(&field) {
            return line.fail(format!("a chave '{field}' aparece duas vezes"));
        }
        self.seen.push(field);
        let value = value.trim();
        match field {
            SEED_KEY => {
                let seed = Seed::parse(value).ok_or_else(|| {
                    line.error("a semente está vazia; escreva números ou palavras")
                })?;
                self.seed = Some(seed);
            }
            GENERATED_FROM_KEY => self.generated_from = Seed::parse(value),
            _ => check_dimension(line, field, value)?,
        }
        Ok(())
    }
}

fn check_dimension(line: Line, field: &str, value: &str) -> Result<(), ParseError> {
    let size: i32 = value
        .parse()
        .map_err(|_| line.error(format!("a {field} precisa ser um número, e veio '{value}'")))?;
    if size != WORLD_SIZE {
        return line.fail(format!("o mundo tem {WORLD_SIZE} de {field}, não {size}"));
    }
    Ok(())
}

struct Contents<'a> {
    symbols: SymbolTable,
    places: Option<Vec<Landmark>>,
    treasures: Option<Vec<Treasure>>,
    map: Option<Section<'a>>,
}

impl<'a> Contents<'a> {
    fn read(sections: Vec<Section<'a>>) -> Result<Contents<'a>, ParseError> {
        let mut contents = Contents {
            symbols: SymbolTable::standard(),
            places: None,
            treasures: None,
            map: None,
        };
        let mut seen: Vec<String> = Vec::new();
        for section in sections {
            if seen.contains(&section.name) {
                return section
                    .title
                    .fail(format!("a seção [{}] aparece duas vezes", section.name));
            }
            seen.push(section.name.clone());
            contents.absorb(section)?;
        }
        Ok(contents)
    }

    fn absorb(&mut self, section: Section<'a>) -> Result<(), ParseError> {
        match section.name.as_str() {
            LEGEND_SECTION => section.rows().try_for_each(|line| self.symbols.learn(line)),
            PLACES_SECTION => {
                self.places = Some(
                    section
                        .entries()
                        .map(read_place)
                        .collect::<Result<_, _>>()?,
                );
                Ok(())
            }
            TREASURES_SECTION => {
                self.treasures = Some(
                    section
                        .entries()
                        .map(read_treasure)
                        .collect::<Result<_, _>>()?,
                );
                Ok(())
            }
            MAP_SECTION => {
                self.map = Some(section);
                Ok(())
            }
            unknown => section
                .title
                .fail(format!("não conheço a seção [{unknown}]")),
        }
    }

    fn into_world(self, seed: Seed) -> Result<ParsedWorld, ParseError> {
        let (Some(places), Some(treasures), Some(map)) = (self.places, self.treasures, self.map)
        else {
            return Ok(ParsedWorld::Outdated(seed));
        };
        let tiles = self.symbols.read_map(&map)?;
        Ok(ParsedWorld::Complete(WorldMap::new(
            seed, tiles, places, treasures,
        )))
    }
}

struct SymbolTable([Option<Tile>; 256]);

impl SymbolTable {
    fn standard() -> SymbolTable {
        let mut table = [None; 256];
        for (index, kind) in TILE_KINDS.iter().enumerate() {
            table[usize::from(kind.symbol)] = Some(Tile::from_index(index));
        }
        SymbolTable(table)
    }

    fn learn(&mut self, line: Line) -> Result<(), ParseError> {
        let mut characters = line.content().chars();
        let symbol = characters.next().unwrap_or_default();
        let name = characters.as_str().trim();
        if !symbol.is_ascii_graphic() || symbol == SECTION_OPEN {
            return line.fail(format!(
                "'{symbol}' não serve de símbolo; use uma letra ou sinal sem acento"
            ));
        }
        let Some(index) = TILE_KINDS.iter().position(|kind| kind.name == name) else {
            return line.fail(format!("não conheço o terreno '{name}'"));
        };
        self.0[symbol as usize] = Some(Tile::from_index(index));
        Ok(())
    }

    fn read_map(&self, map: &Section) -> Result<Grid<Tile>, ParseError> {
        let size = WORLD_SIZE as usize;
        let mut tiles = Vec::with_capacity(size * size);
        let mut rows = 0;
        for line in map.rows() {
            if rows == size {
                return line.fail(format!("o mapa passou de {WORLD_SIZE} linhas"));
            }
            self.read_row(line, &mut tiles)?;
            rows += 1;
        }
        if rows < size {
            return map.title.fail(format!(
                "o mapa tem {rows} linhas, mas precisa de {WORLD_SIZE}"
            ));
        }
        Ok(Grid::from_cells(WORLD_SIZE, WORLD_SIZE, tiles))
    }

    fn read_row(&self, line: Line, tiles: &mut Vec<Tile>) -> Result<(), ParseError> {
        let row = line.text.trim_end();
        let first = tiles.len();
        for (offset, byte) in row.bytes().enumerate() {
            let Some(tile) = self.0[usize::from(byte)] else {
                return Err(unknown_symbol(line, row, offset));
            };
            tiles.push(tile);
        }
        let width = tiles.len() - first;
        if width != WORLD_SIZE as usize {
            return line.fail(format!(
                "esta linha do mapa tem {width} símbolos, mas precisa de {WORLD_SIZE}"
            ));
        }
        Ok(())
    }
}

fn unknown_symbol(line: Line, row: &str, offset: usize) -> ParseError {
    let column = row[..offset].chars().count() + 1;
    let symbol: String = row[offset..].chars().take(1).collect();
    line.error(format!(
        "não conheço o símbolo '{symbol}' da coluna {column}"
    ))
}

fn read_place(line: Line) -> Result<Landmark, ParseError> {
    let mut words = Words(line.content());
    let key = words.next().unwrap_or_default();
    let kind = LandmarkKind::from_key(key)
        .ok_or_else(|| line.error(format!("não conheço o lugar '{key}'")))?;
    let origin = read_position(line, &mut words)?;
    let name = words.rest();
    if name.is_empty() {
        return line.fail("falta o nome do lugar no fim da linha");
    }
    Ok(Landmark::new(kind, origin, name))
}

fn read_treasure(line: Line) -> Result<Treasure, ParseError> {
    let mut words = Words(line.content());
    let key = words.next().unwrap_or_default();
    let kind = TreasureKind::from_key(key)
        .ok_or_else(|| line.error(format!("não conheço o tesouro '{key}'")))?;
    let tile = read_position(line, &mut words)?;
    let leftover = words.rest();
    if !leftover.is_empty() {
        return line.fail(format!("sobrou '{leftover}' no fim da linha"));
    }
    Ok(Treasure { kind, tile })
}

fn read_position(line: Line, words: &mut Words) -> Result<TilePos, ParseError> {
    let x = read_coordinate(line, words.next(), "x")?;
    let y = read_coordinate(line, words.next(), "y")?;
    Ok(TilePos::new(x, y))
}

fn read_coordinate(line: Line, word: Option<&str>, axis: &str) -> Result<i32, ParseError> {
    let word = word.ok_or_else(|| line.error(format!("falta a coordenada {axis}")))?;
    let value: i32 = word.parse().map_err(|_| {
        line.error(format!(
            "a coordenada {axis} precisa ser um número, e veio '{word}'"
        ))
    })?;
    if !(0..WORLD_SIZE).contains(&value) {
        return line.fail(format!(
            "a coordenada {axis} = {value} fica fora do mapa, que vai de 0 a {}",
            WORLD_SIZE - 1
        ));
    }
    Ok(value)
}

struct Words<'a>(&'a str);

impl<'a> Iterator for Words<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let text = self.0.trim_start();
        let end = text.find(char::is_whitespace).unwrap_or(text.len());
        let (word, rest) = text.split_at(end);
        self.0 = rest;
        (!word.is_empty()).then_some(word)
    }
}

impl<'a> Words<'a> {
    fn rest(&self) -> &'a str {
        self.0.trim()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::song::Song;
    use crate::domain::world::{Feature, Ground};
    use crate::infrastructure::aadrm::write_world;

    fn sample_world() -> WorldMap {
        let mut tiles = Grid::filled(WORLD_SIZE, WORLD_SIZE, Tile::DEEP_WATER);
        tiles.set(
            10,
            20,
            Tile::compose(Ground::Wheat, Feature::Empty).unwrap(),
        );
        let landmarks = vec![Landmark::new(
            LandmarkKind::Church,
            TilePos::new(5, 6),
            "Igrejinha do Morro",
        )];
        let treasures = vec![Treasure {
            kind: TreasureKind::HymnPage(Song::SilentNight),
            tile: TilePos::new(7, 8),
        }];
        WorldMap::new(Seed::new(42), tiles, landmarks, treasures)
    }

    fn error_line(text: &str) -> Option<usize> {
        parse(text).err().map(|error| error.line)
    }

    #[test]
    fn written_world_reads_back_identically() {
        let world = sample_world();
        let Ok(ParsedWorld::Complete(read)) = parse(&write_world(&world)) else {
            panic!("o mundo gravado deveria voltar completo");
        };
        assert_eq!(read.seed(), world.seed());
        assert_eq!(read.landmarks(), world.landmarks());
        assert_eq!(read.treasures(), world.treasures());
        assert_eq!(
            read.tile(TilePos::new(10, 20)),
            world.tile(TilePos::new(10, 20))
        );
        assert_eq!(read.tile(TilePos::new(11, 20)), Tile::DEEP_WATER);
    }

    #[test]
    fn changing_the_seed_asks_for_a_new_world() {
        let text = write_world(&sample_world()).replacen(
            "semente: 00000-00000-00000-00042",
            "semente: 7",
            1,
        );
        assert!(matches!(parse(&text), Ok(ParsedWorld::Outdated(seed)) if seed == Seed::new(7)));
    }

    #[test]
    fn a_bare_seed_is_enough_to_grow_a_world() {
        assert!(matches!(
            parse("AADRM 1\nsemente: fazenda do ren\n"),
            Ok(ParsedWorld::Outdated(_))
        ));
    }

    #[test]
    fn missing_sections_ask_for_the_world_to_grow_again() {
        let text = "AADRM 1\nsemente: 5\nmapa gerado pela semente: 5\n[lugares]\n";
        assert!(matches!(parse(text), Ok(ParsedWorld::Outdated(seed)) if seed == Seed::new(5)));
    }

    #[test]
    fn windows_line_endings_and_byte_order_mark_are_accepted() {
        let text = format!(
            "\u{feff}{}",
            write_world(&sample_world()).replace('\n', "\r\n")
        );
        assert!(matches!(parse(&text), Ok(ParsedWorld::Complete(_))));
    }

    #[test]
    fn the_legend_decides_what_each_symbol_means() {
        let text = write_world(&sample_world()).replace('%', "W");
        let Ok(ParsedWorld::Complete(read)) = parse(&text) else {
            panic!("a legenda nova deveria ser aceita");
        };
        assert_eq!(
            read.tile(TilePos::new(10, 20)),
            Tile::compose(Ground::Wheat, Feature::Empty).unwrap()
        );
    }

    #[test]
    fn mistakes_point_to_their_line() {
        let text = "AADRM 1\nsemente: 1\nmapa gerado pela semente: 1\n\n[lugares]\nigrejinha 10 10 Igreja\nnave 3 4 Nave\n";
        assert_eq!(error_line(text), Some(7));
        assert_eq!(error_line("AADRM 1\nsemente: 1\nsemente: 2\n"), Some(3));
        assert_eq!(error_line("AADRM 1\nsemente:\n"), Some(2));
        assert_eq!(error_line("AADRM 1\nlargura: 100\nsemente: 1\n"), Some(2));
        assert_eq!(error_line("# nota\nAADRM 1\n"), Some(2));
    }

    #[test]
    fn other_format_versions_are_refused() {
        assert_eq!(error_line("AADRM 2\nsemente: 1\n"), Some(1));
        assert_eq!(error_line("mapa qualquer\n"), Some(1));
    }

    #[test]
    fn a_torn_map_row_is_reported_where_it_breaks() {
        let text = write_world(&sample_world());
        let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
        let map_title = lines.iter().position(|line| line == "[mapa]").unwrap();
        lines[map_title + 5].pop();
        lines[map_title + 9].replace_range(3..4, "é");
        let shortened = lines.join("\n");
        assert_eq!(error_line(&shortened), Some(map_title + 6));
        lines[map_title + 5].push('~');
        let accented = lines.join("\n");
        let error = parse(&accented).err().unwrap();
        assert_eq!(error.line, map_title + 10);
        assert!(error.reason.contains("coluna 4"));
    }
}
