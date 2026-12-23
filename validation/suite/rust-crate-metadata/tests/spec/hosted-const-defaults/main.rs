// The defaults of another crate's const parameters.

use shapes::{Line, Options, Row, Square, Step, Table};

const ROW: Row = Row::filled(4);

struct Walker;
impl Step for Walker {}
impl Step<9> for Walker {}

fn total(row: &Row) -> u32 {
    row.0.iter().map(|&x| u32::from(x)).sum()
}

fn sizes(a: &Table, b: &Table<u8>, c: &Table<u8, 1>) -> [usize; 3] {
    [size_of_val(a), size_of_val(b), size_of_val(c)]
}

fn square(s: Square<2>) -> usize {
    s.0.len() * 10 + s.0[0].len()
}

fn step(x: &dyn Step) -> usize {
    x.step()
}

fn line(l: Line) -> String {
    l.iter().collect()
}

fn main() {
    println!("{} {:?}", total(&ROW), sizes(&Table([1; 4]), &Table([1; 4]), &Table([1])));
    println!("{} {}", square(Square([[1, 2], [3, 4]])), step(&Walker));
    let plain: Options = Options;
    let other: Options<'!', false> = Options;
    println!("{}, {}, {}", plain.text(), other.text(), line(['x'; 5]));
}
