// Tables filled in a loop that borrows them at each turn, and locals that are
// stored to between two borrows.

const fn sum(cells: &[u32]) -> u32 {
    let mut at = 0;
    let mut sum = 0;
    while at < cells.len() {
        sum += cells[at];
        at += 1;
    }
    sum
}

const fn squares() -> [u32; 20_000] {
    let mut cells = [0; 20_000];
    let mut at = 0;
    while at < cells.len() {
        cells[at] = (at as u32).wrapping_mul(at as u32);
        at += 1;
    }
    cells
}
static SQUARES: [u32; 20_000] = squares();

// Each element is the sum of those before it.
const DOUBLED: [u32; 6] = {
    let mut cells = [1, 0, 0, 0, 0, 0];
    let mut at = 1;
    while at < cells.len() {
        cells[at] = sum(&cells);
        at += 1;
    }
    cells
};

#[derive(Clone, Copy, Debug)]
struct Row {
    total: u32,
    cells: [u32; 3],
}

const ROWS: [Row; 3] = {
    let mut row = Row { total: 0, cells: [1, 2, 3] };
    let first = row;
    row.total = sum(&row.cells);
    let second = {
        let borrowed = &row;
        *borrowed
    };
    row.cells[0] = row.total;
    row.total = sum(&row.cells);
    let last = &row;
    [first, second, *last]
};

// Every call has storage of its own.
const fn nested(depth: u32) -> u32 {
    let mut cells = [depth; 3];
    cells[0] = sum(&cells);
    let before = sum(&cells);
    if depth == 0 {
        return before;
    }
    cells[1] = nested(depth - 1);
    before + sum(&cells)
}
const NESTED: u32 = nested(4);

fn main() {
    println!("{} {}", SQUARES[7], SQUARES[19_999]);
    println!("{DOUBLED:?} {NESTED}");
    for row in ROWS {
        println!("{} {:?}", row.total, row.cells);
    }
}
