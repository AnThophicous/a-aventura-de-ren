use super::palette::{CLEAR, Ink, SHADE, shadow_of};

#[derive(Clone)]
pub struct Image {
    width: i32,
    height: i32,
    pixels: Vec<u8>,
}

impl Image {
    pub fn blank(width: i32, height: i32) -> Image {
        Image {
            width,
            height,
            pixels: vec![CLEAR; (width * height) as usize],
        }
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn rows(&self) -> std::slice::ChunksExact<'_, u8> {
        self.pixels.chunks_exact(self.width as usize)
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        (0..self.width).contains(&x) && (0..self.height).contains(&y)
    }

    pub fn get(&self, x: i32, y: i32) -> u8 {
        if self.contains(x, y) {
            self.pixels[self.index(x, y)]
        } else {
            CLEAR
        }
    }

    pub fn put(&mut self, x: i32, y: i32, value: u8) {
        if self.contains(x, y) {
            let index = self.index(x, y);
            self.pixels[index] = value;
        }
    }

    pub fn paint(&mut self, x: i32, y: i32, ink: Ink) {
        self.put(x, y, ink as u8);
    }

    pub fn fill(&mut self, ink: Ink) {
        self.pixels.fill(ink as u8);
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, width: i32, height: i32, ink: Ink) {
        let (left, right) = (x.max(0), (x + width).min(self.width));
        let (top, bottom) = (y.max(0), (y + height).min(self.height));
        if left >= right {
            return;
        }
        for row in top..bottom {
            let start = self.index(left, row);
            self.pixels[start..start + (right - left) as usize].fill(ink as u8);
        }
    }

    pub fn stamp(&mut self, source: &Image, x: i32, y: i32, mirrored: bool) {
        let (left, right) = (x.max(0), (x + source.width).min(self.width));
        let (top, bottom) = (y.max(0), (y + source.height).min(self.height));
        for row in top..bottom {
            let source_row = row - y;
            for column in left..right {
                let source_column = if mirrored {
                    source.width - 1 - (column - x)
                } else {
                    column - x
                };
                let value = source.pixels[source.index(source_column, source_row)];
                if value == CLEAR {
                    continue;
                }
                let index = self.index(column, row);
                self.pixels[index] = blend(value, self.pixels[index]);
            }
        }
    }

    pub fn copy_region(
        &mut self,
        source: &Image,
        from: (i32, i32),
        to: (i32, i32),
        size: (i32, i32),
    ) {
        let (mut from_x, mut from_y) = from;
        let (mut to_x, mut to_y) = to;
        let (mut width, mut height) = size;
        if to_x < 0 {
            from_x -= to_x;
            width += to_x;
            to_x = 0;
        }
        if to_y < 0 {
            from_y -= to_y;
            height += to_y;
            to_y = 0;
        }
        width = width.min(self.width - to_x).min(source.width - from_x);
        height = height.min(self.height - to_y).min(source.height - from_y);
        if width <= 0 || height <= 0 {
            return;
        }
        for row in 0..height {
            let source_start = source.index(from_x, from_y + row);
            let target_start = self.index(to_x, to_y + row);
            self.pixels[target_start..target_start + width as usize]
                .copy_from_slice(&source.pixels[source_start..source_start + width as usize]);
        }
    }

    pub fn turned(&self, quarter_turns: i32) -> Image {
        let turns = quarter_turns.rem_euclid(4);
        let (width, height) = if turns % 2 == 0 {
            (self.width, self.height)
        } else {
            (self.height, self.width)
        };
        let mut turned = Image::blank(width, height);
        for y in 0..self.height {
            for x in 0..self.width {
                let (to_x, to_y) = match turns {
                    0 => (x, y),
                    1 => (self.height - 1 - y, x),
                    2 => (self.width - 1 - x, self.height - 1 - y),
                    _ => (y, self.width - 1 - x),
                };
                turned.put(to_x, to_y, self.get(x, y));
            }
        }
        turned
    }

    pub fn shade_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        for row in y.max(0)..(y + height).min(self.height) {
            for column in x.max(0)..(x + width).min(self.width) {
                let index = self.index(column, row);
                self.pixels[index] = blend(SHADE, self.pixels[index]);
            }
        }
    }

    fn index(&self, x: i32, y: i32) -> usize {
        (y * self.width + x) as usize
    }
}

fn blend(top: u8, below: u8) -> u8 {
    match (top, below) {
        (SHADE, CLEAR | SHADE) => SHADE,
        (SHADE, lit) => shadow_of(lit),
        (lit, _) => lit,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stamping_skips_clear_pixels_and_mirrors_on_request() {
        let mut sprite = Image::blank(3, 1);
        sprite.paint(0, 0, Ink::Cherry);
        let mut target = Image::blank(5, 1);
        target.fill(Ink::Leaf3);
        target.stamp(&sprite, 1, 0, false);
        target.stamp(&sprite, 2, 0, true);
        let row: Vec<u8> = target.rows().next().unwrap().to_vec();
        let (red, grass) = (Ink::Cherry as u8, Ink::Leaf3 as u8);
        assert_eq!(row, [grass, red, grass, grass, red]);
    }

    #[test]
    fn shade_pixels_darken_what_is_below() {
        let mut shadow = Image::blank(1, 1);
        shadow.put(0, 0, SHADE);
        let mut target = Image::blank(1, 1);
        target.fill(Ink::Sand2);
        target.stamp(&shadow, 0, 0, false);
        assert_eq!(target.get(0, 0), shadow_of(Ink::Sand2 as u8));
    }

    #[test]
    fn shade_survives_on_empty_pixels_so_sprites_can_be_combined() {
        let mut shadow = Image::blank(1, 1);
        shadow.put(0, 0, SHADE);
        let mut layer = Image::blank(1, 1);
        layer.stamp(&shadow, 0, 0, false);
        assert_eq!(layer.get(0, 0), SHADE);
    }

    #[test]
    fn four_quarter_turns_bring_the_picture_back() {
        let mut picture = Image::blank(3, 2);
        picture.paint(0, 0, Ink::Cherry);
        let turned = picture.turned(1);
        assert_eq!((turned.width(), turned.height()), (2, 3));
        assert_eq!(turned.get(1, 0), Ink::Cherry as u8);
        let back = turned.turned(3);
        assert_eq!(back.get(0, 0), Ink::Cherry as u8);
    }

    #[test]
    fn copies_are_clipped_at_every_border() {
        let mut source = Image::blank(4, 4);
        source.fill(Ink::Stone2);
        let mut target = Image::blank(3, 3);
        target.copy_region(&source, (0, 0), (-2, 2), (4, 4));
        assert_eq!(target.get(0, 2), Ink::Stone2 as u8);
        assert_eq!(target.get(1, 2), Ink::Stone2 as u8);
        assert_eq!(target.get(2, 2), CLEAR);
        assert_eq!(target.get(0, 1), CLEAR);
    }
}
