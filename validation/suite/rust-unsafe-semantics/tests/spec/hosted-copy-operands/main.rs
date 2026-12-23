// Copies between a function's own objects and from statics. A copy names the
// object, and taking its address is left to what keeps a pointer.
use std::hint::black_box;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Row([u64; 5]);

static FIRST: Row = Row([1, 2, 3, 4, 5]);
static mut LAST: Row = Row([6; 5]);

/// Both rows are values of this function by the time either changes.
#[unsafe(no_mangle)]
#[inline(never)]
fn exchanged(turn: bool) -> [u64; 2] {
    let mut kept = FIRST;
    let mut other = Row([7, 8, 9, 10, 11]);
    if turn {
        let saved = kept;
        kept = other;
        other = saved;
    }
    [kept.0[0] * 100 + other.0[0], kept.0[4] * 100 + other.0[4]]
}

/// The saved row must not follow the change through the pointer.
#[unsafe(no_mangle)]
#[inline(never)]
fn through_pointer(at: usize) -> (Row, Row) {
    let mut live = FIRST;
    let saved = live;
    let place = &raw mut live;
    unsafe { (*place).0[at] = 20 };
    let later = live;
    unsafe { (*place).0[at + 1] = 30 };
    (saved, later)
}

/// Assigns a whole static, then reads it back.
#[unsafe(no_mangle)]
#[inline(never)]
fn stored(row: Row) -> Row {
    unsafe {
        let before = LAST;
        LAST = row;
        LAST.0[1] += before.0[1];
        LAST
    }
}

/// A row that goes around a loop through two locals.
#[unsafe(no_mangle)]
#[inline(never)]
fn rotated(times: u32) -> Row {
    let mut a = FIRST;
    let mut b = a;
    for _ in 0..times {
        b.0 = [a.0[1], a.0[2], a.0[3], a.0[4], a.0[0]];
        a = b;
    }
    a
}

fn main() {
    println!("{:?} {:?}", exchanged(black_box(false)), exchanged(black_box(true)));
    println!("{:?}", through_pointer(black_box(1)));
    println!("{:?} {:?}", stored(black_box(Row([9; 5]))), stored(FIRST));
    println!("{:?} {:?}", rotated(black_box(0)), rotated(black_box(3)));
}
