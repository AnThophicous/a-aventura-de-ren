use std::thread;

#[derive(Clone, Debug)]
pub struct Grid<T> {
    width: i32,
    height: i32,
    cells: Vec<T>,
}

impl<T: Copy> Grid<T> {
    pub fn filled(width: i32, height: i32, value: T) -> Self {
        Self {
            width,
            height,
            cells: vec![value; (width * height) as usize],
        }
    }

    pub fn from_cells(width: i32, height: i32, cells: Vec<T>) -> Self {
        assert_eq!(
            cells.len(),
            (width * height) as usize,
            "a grade precisa de largura × altura células"
        );
        Self {
            width,
            height,
            cells,
        }
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.width && y < self.height
    }

    pub fn get(&self, x: i32, y: i32) -> T {
        self.cells[self.index(x, y)]
    }

    pub fn set(&mut self, x: i32, y: i32, value: T) {
        let index = self.index(x, y);
        self.cells[index] = value;
    }

    pub fn cells(&self) -> &[T] {
        &self.cells
    }

    pub fn index(&self, x: i32, y: i32) -> usize {
        (y * self.width + x) as usize
    }
}

impl<T: Copy + Send + Sync> Grid<T> {
    pub fn fill_parallel(&mut self, compute: impl Fn(i32, i32) -> T + Sync) {
        let width = self.width;
        let rows_per_band = rows_per_worker(self.height);
        thread::scope(|scope| {
            for (band, cells) in self
                .cells
                .chunks_mut(rows_per_band * width as usize)
                .enumerate()
            {
                let compute = &compute;
                scope.spawn(move || {
                    let first_row = (band * rows_per_band) as i32;
                    for (offset, cell) in cells.iter_mut().enumerate() {
                        let offset = offset as i32;
                        *cell = compute(offset % width, first_row + offset / width);
                    }
                });
            }
        });
    }

    pub fn transform_parallel(&mut self, transform: impl Fn(T) -> T + Sync) {
        let rows_per_band = rows_per_worker(self.height);
        let band_length = rows_per_band * self.width as usize;
        thread::scope(|scope| {
            for cells in self.cells.chunks_mut(band_length) {
                let transform = &transform;
                scope.spawn(move || cells.iter_mut().for_each(|cell| *cell = transform(*cell)));
            }
        });
    }
}

fn rows_per_worker(height: i32) -> usize {
    let workers = thread::available_parallelism().map_or(1, usize::from);
    (height as usize).div_ceil(workers).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parallel_fill_matches_sequential_coordinates() {
        let mut grid = Grid::filled(37, 23, (0, 0));
        grid.fill_parallel(|x, y| (x, y));
        for y in 0..23 {
            for x in 0..37 {
                assert_eq!(grid.get(x, y), (x, y));
            }
        }
    }
}
