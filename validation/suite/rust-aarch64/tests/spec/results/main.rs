//! Results that the caller has a place for, whose address goes in `x8` beside the arguments:
//! through function pointers, trait objects, closures, recursion and unwinding.

use shapes::{Ball, Row, Shape, checked, repeated, row, triple};
use std::panic::catch_unwind;

/// All eight argument registers are taken, and the result still has its own.
fn eight(a: u64, b: u64, c: u64, d: u64, e: u64, f: u64, g: u64, h: u64) -> [u64; 9] {
    [h, g, f, e, d, c, b, a, a + h]
}

extern "C" fn foreign(row: &Row, by: u64) -> Row {
    Row {
        words: row.words.map(|word| word * by),
        ..*row
    }
}

fn sums(depth: u64) -> [u64; 4] {
    if depth == 0 {
        return [1, 1, 1, 1];
    }
    let mut below = sums(depth - 1);
    let above = sums(depth / 2);
    for (one, other) in below.iter_mut().zip(above) {
        *one = one.wrapping_mul(3) ^ other;
    }
    below
}

/// The place of the result is also an argument: the function reads all before it writes.
fn turned(values: [u64; 5]) -> [u64; 5] {
    [values[4], values[0], values[1], values[2], values[3]]
}

fn risky(fail: bool) -> [String; 3] {
    let first = String::from("one");
    let second = String::from("two");
    if fail {
        panic!("no result");
    }
    [first, second, String::from("three")]
}

fn main() {
    println!("{:?} {:?}", row(7), triple(1, 1.5, 0x0f));
    println!(
        "{:?} {:?}",
        repeated::<_, 5>('x'),
        repeated::<_, 3>((1u8, 2u32))
    );
    println!("{:?} {:?}", checked(row(1), 9), checked(row(1), 4));

    let ways: [fn(u64) -> Row; 2] = [row, |start| Row {
        half: 1,
        ..row(start * 2)
    }];
    println!("{:?}", ways.map(|way| way(10).words[4]));
    println!("{:?}", eight(1, 2, 3, 4, 5, 6, 7, 8));
    let through: extern "C" fn(&Row, u64) -> Row = foreign;
    println!("{:?}", through(&row(2), 3));

    let ball: Box<dyn Shape> = Box::new(Ball {
        center: [1.0, 2.0, 3.0],
        radius: 0.5,
    });
    let moved = ball.moved(0.25);
    println!(
        "{:?} {:?} {:?}",
        ball.bounds(),
        moved.bounds(),
        moved.describe()
    );

    let offset = [1u64, 2, 3, 4, 5];
    let add =
        move |values: [u64; 5]| -> [u64; 5] { std::array::from_fn(|at| values[at] + offset[at]) };
    let boxed: Box<dyn Fn([u64; 5]) -> [u64; 5]> = Box::new(add);
    let mut values = boxed([10; 5]);
    values = turned(values);
    values = boxed(turned(values));
    println!("{values:?} {:?}", sums(9));

    std::panic::set_hook(Box::new(|_| {}));
    let caught = [false, true].map(|fail| catch_unwind(|| risky(fail)).map_err(|_| "caught"));
    println!("{caught:?}");
}
