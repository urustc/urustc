// `Grid` has an `Index` implementation, so its key must be a `Cell`. That the
// slice behind `Deref` would take a `usize` does not help.
use std::ops::{Deref, Index};

struct Cell(usize, usize);

struct Grid {
    width: usize,
    cells: Vec<u8>,
}

impl Index<Cell> for Grid {
    type Output = u8;
    fn index(&self, Cell(row, column): Cell) -> &u8 {
        &self.cells[row * self.width + column]
    }
}

impl Deref for Grid {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.cells
    }
}

fn main() {
    let grid = Grid { width: 2, cells: vec![1, 2, 3, 4] };
    println!("{}", grid[Cell(0, 1)]);
    println!("{}", grid[3usize]);
}
