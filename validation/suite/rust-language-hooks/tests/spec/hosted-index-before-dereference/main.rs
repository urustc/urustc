// An index looks at each type on the way through `Deref` and takes the
// first that has an `Index` implementation.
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

// Its implementation asks for a `Copy` element, so a row of strings has none
// and the index reaches the slice.
struct Row<T>(Vec<T>);

impl<T: Copy> Index<char> for Row<T> {
    type Output = T;
    fn index(&self, letter: char) -> &T {
        &self.0[letter as usize - 'a' as usize]
    }
}

impl<T> Deref for Row<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.0
    }
}

fn main() {
    let grid = Grid { width: 2, cells: vec![1, 2, 3, 4, 5, 6] };
    println!("{} {}", grid[Cell(1, 1)], (*grid)[1]);
    println!("{:?} {}", &(*grid)[4..], grid.len());
    println!("{}", Row(vec![7, 8])['b']);
    println!("{}", Row(vec![String::from("x"), String::from("y")])[1]);
}
