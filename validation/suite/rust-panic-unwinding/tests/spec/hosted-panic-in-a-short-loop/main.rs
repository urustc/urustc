//! A loop of a few known passes with a way out that panics while a value
//! is still to be dropped. The value holds what the failing pass found.

use std::hint::black_box;
use std::panic::catch_unwind;

struct Excess {
    over: u64,
}

impl Drop for Excess {
    fn drop(&mut self) {
        println!("too large by {}", self.over);
    }
}

#[inline(never)]
fn stop(position: usize) -> ! {
    std::panic::panic_any(position)
}

#[inline(never)]
fn total(numbers: &[u64; 4]) -> u64 {
    let mut sum = 0;
    for position in 0..4 {
        let value = numbers[position];
        if value > 100 {
            let _excess = Excess { over: value - 100 };
            stop(position);
        }
        sum += value;
    }
    sum
}

/// The same with the value behind a reference, so that it has an address.
#[inline(never)]
fn product(numbers: &[u64; 3]) -> u64 {
    let mut product = 1;
    for (position, value) in numbers.iter().enumerate() {
        if *value > 100 {
            let excess = Excess { over: value - 100 };
            black_box(&excess);
            stop(position);
        }
        product *= value;
    }
    product
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    println!("{}", total(black_box(&[1, 20, 100, 3])));
    println!("{}", product(black_box(&[2, 3, 7])));
    for numbers in [[101, 0, 0, 0], [1, 20, 107, 300], [1, 2, 3, 900]] {
        let failed = catch_unwind(|| total(black_box(&numbers))).unwrap_err();
        println!("position {:?}", failed.downcast_ref::<usize>());
    }
    for numbers in [[200, 1, 1], [1, 1, 105]] {
        let failed = catch_unwind(|| product(black_box(&numbers))).unwrap_err();
        println!("position {:?}", failed.downcast_ref::<usize>());
    }
}
