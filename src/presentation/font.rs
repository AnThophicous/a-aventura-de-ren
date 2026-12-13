use std::collections::HashMap;

use super::image::Image;
use super::palette::Ink;

pub const GLYPH_HEIGHT: i32 = 12;
pub const LINE_HEIGHT: i32 = 13;

const SHEETS: &str = include_str!("../../assets/font.txt");
const ROWS: usize = GLYPH_HEIGHT as usize;
const SPACE_WIDTH: i32 = 3;
const LETTER_SPACING: i32 = 1;
const MISSING: char = '□';
const CEDILLA: char = '¸';
const UPPERCASE_MARK_ROW: usize = 0;
const LOWERCASE_MARK_ROW: usize = 2;
const CEDILLA_ROW: usize = 10;

const COMPOSED: [(char, char, char); 24] = [
    ('á', 'a', '´'),
    ('à', 'a', '`'),
    ('â', 'a', '^'),
    ('ã', 'a', '~'),
    ('é', 'e', '´'),
    ('ê', 'e', '^'),
    ('í', 'ı', '´'),
    ('ó', 'o', '´'),
    ('ô', 'o', '^'),
    ('õ', 'o', '~'),
    ('ú', 'u', '´'),
    ('ç', 'c', CEDILLA),
    ('Á', 'A', '´'),
    ('À', 'A', '`'),
    ('Â', 'A', '^'),
    ('Ã', 'A', '~'),
    ('É', 'E', '´'),
    ('Ê', 'E', '^'),
    ('Í', 'I', '´'),
    ('Ó', 'O', '´'),
    ('Ô', 'O', '^'),
    ('Õ', 'O', '~'),
    ('Ú', 'U', '´'),
    ('Ç', 'C', CEDILLA),
];

#[derive(Clone, Copy)]
struct Glyph {
    width: i32,
    rows: [u16; ROWS],
}

impl Glyph {
    fn is_set(&self, x: i32, row: usize) -> bool {
        self.rows[row] & (1 << x) != 0
    }

    fn advance(&self) -> i32 {
        self.width + LETTER_SPACING
    }
}

pub struct Font {
    glyphs: HashMap<char, Glyph>,
}

impl Font {
    pub fn load() -> Font {
        let mut glyphs = read_sheets(SHEETS);
        for (letter, base, mark) in COMPOSED {
            let accented = compose(glyphs[&base], glyphs[&mark], mark_row(base, mark));
            glyphs.insert(letter, accented);
        }
        Font { glyphs }
    }

    pub fn width_of(&self, text: &str) -> i32 {
        let total: i32 = text.chars().map(|letter| self.advance_of(letter)).sum();
        (total - LETTER_SPACING).max(0)
    }

    pub fn draw(&self, target: &mut Image, text: &str, at: (i32, i32), ink: Ink) {
        self.draw_scaled(target, text, at, ink, 1);
    }

    pub fn draw_scaled(
        &self,
        target: &mut Image,
        text: &str,
        at: (i32, i32),
        ink: Ink,
        scale: i32,
    ) {
        let (mut pen, top) = at;
        for letter in text.chars() {
            if let Some(glyph) = self.glyph(letter) {
                paint_glyph(target, glyph, (pen, top), ink, scale);
            }
            pen += self.advance_of(letter) * scale;
        }
    }

    pub fn wrap(&self, text: &str, width: i32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();
        for word in text.split_whitespace() {
            for piece in self.pieces_of(word, width) {
                let joined = format!("{line} {piece}");
                if line.is_empty() {
                    line = piece;
                } else if self.width_of(&joined) <= width {
                    line = joined;
                } else {
                    lines.push(std::mem::replace(&mut line, piece));
                }
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
        lines
    }

    fn pieces_of(&self, word: &str, width: i32) -> Vec<String> {
        let mut pieces = vec![String::new()];
        for letter in word.chars() {
            let current = pieces.last_mut().expect("sempre há um pedaço aberto");
            current.push(letter);
            if self.width_of(current) > width && current.chars().count() > 1 {
                current.pop();
                pieces.push(letter.to_string());
            }
        }
        pieces
    }

    fn glyph(&self, letter: char) -> Option<&Glyph> {
        if letter.is_whitespace() {
            return None;
        }
        self.glyphs
            .get(&letter)
            .or_else(|| self.glyphs.get(&MISSING))
    }

    fn advance_of(&self, letter: char) -> i32 {
        self.glyph(letter).map_or(SPACE_WIDTH, Glyph::advance)
    }
}

fn paint_glyph(target: &mut Image, glyph: &Glyph, at: (i32, i32), ink: Ink, scale: i32) {
    for row in 0..ROWS {
        for x in (0..glyph.width).filter(|x| glyph.is_set(*x, row)) {
            target.fill_rect(
                at.0 + x * scale,
                at.1 + row as i32 * scale,
                scale,
                scale,
                ink,
            );
        }
    }
}

fn read_sheets(text: &str) -> HashMap<char, Glyph> {
    let mut glyphs = HashMap::new();
    let mut lines = text.lines().filter(|line| !line.is_empty());
    while let Some(header) = lines.next() {
        let letters: Vec<char> = header.chars().collect();
        let mut sheet = vec![
            Glyph {
                width: 0,
                rows: [0; ROWS],
            };
            letters.len()
        ];
        for row in 0..ROWS {
            let line = lines
                .next()
                .expect("cada folha da fonte tem doze linhas de desenho");
            let cells: Vec<&str> = line.split('|').collect();
            assert_eq!(
                cells.len(),
                letters.len(),
                "folha da fonte desalinhada em {header}"
            );
            for (glyph, cell) in sheet.iter_mut().zip(cells) {
                glyph.width = cell.len() as i32;
                glyph.rows[row] = bits_of(cell);
            }
        }
        glyphs.extend(letters.into_iter().zip(sheet));
    }
    glyphs
}

fn bits_of(cell: &str) -> u16 {
    cell.bytes()
        .enumerate()
        .filter(|(_, pixel)| *pixel == b'#')
        .fold(0, |bits, (x, _)| bits | 1 << x)
}

fn mark_row(base: char, mark: char) -> usize {
    if mark == CEDILLA {
        CEDILLA_ROW
    } else if base.is_uppercase() {
        UPPERCASE_MARK_ROW
    } else {
        LOWERCASE_MARK_ROW
    }
}

fn compose(base: Glyph, mark: Glyph, mark_row: usize) -> Glyph {
    let width = base.width.max(mark.width);
    let base_shift = (width - base.width) / 2;
    let mark_shift = (width - mark.width + 1) / 2;
    let mut rows = base.rows.map(|bits| bits << base_shift);
    let inked = mark.rows.into_iter().filter(|bits| *bits != 0);
    for (row, bits) in rows[mark_row..].iter_mut().zip(inked) {
        *row |= bits << mark_shift;
    }
    Glyph { width, rows }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_of_portuguese_has_its_own_glyph() {
        let font = Font::load();
        let alphabet = "abcdefghijklmnopqrstuvwxyzáàâãéêíóôõúçABCDEFGHIJKLMNOPQRSTUVWXYZÁÀÂÃÉÊÍÓÔÕÚÇ0123456789.,:;!?-—…'\"()";
        assert!(
            alphabet
                .chars()
                .all(|letter| font.glyphs.contains_key(&letter))
        );
    }

    #[test]
    fn accents_sit_above_the_letter_without_touching_it() {
        let font = Font::load();
        let lower = font.glyphs[&'ã'];
        let upper = font.glyphs[&'Ã'];
        assert!(lower.rows[2] != 0 && lower.rows[4] == 0 && lower.rows[5] != 0);
        assert!(upper.rows[0] != 0 && upper.rows[2] == 0 && upper.rows[3] != 0);
    }

    #[test]
    fn wrapping_keeps_every_line_inside_the_width() {
        let font = Font::load();
        let text =
            "Conserte o arquivo e aperte Enter /um/caminho/muito/comprido/que/não/cabe/numa/linha";
        let lines = font.wrap(text, 80);
        assert!(lines.len() > 2);
        assert!(lines.iter().all(|line| font.width_of(line) <= 80));
        assert_eq!(lines.concat().replace(' ', ""), text.replace(' ', ""));
    }

    #[test]
    fn unknown_letters_are_drawn_as_a_box() {
        let font = Font::load();
        assert_eq!(font.width_of("§"), font.width_of("□"));
    }
}
