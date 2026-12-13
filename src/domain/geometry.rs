pub const TILE_SIZE: i32 = 16;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn tile(self) -> TilePos {
        let size = TILE_SIZE as f32;
        TilePos::new(
            (self.x / size).floor() as i32,
            (self.y / size).floor() as i32,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TilePos {
    pub x: i32,
    pub y: i32,
}

impl TilePos {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub const fn offset(self, dx: i32, dy: i32) -> TilePos {
        TilePos::new(self.x + dx, self.y + dy)
    }

    pub fn distance_to(self, other: TilePos) -> f32 {
        length((self.x - other.x) as f32, (self.y - other.y) as f32)
    }

    pub fn center(self) -> Point {
        let half = TILE_SIZE as f32 / 2.0;
        Point::new(
            (self.x * TILE_SIZE) as f32 + half,
            (self.y * TILE_SIZE) as f32 + half,
        )
    }
}

pub fn length(dx: f32, dy: f32) -> f32 {
    (dx * dx + dy * dy).sqrt()
}
