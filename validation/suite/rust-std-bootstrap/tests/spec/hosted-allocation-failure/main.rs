//! A failed allocation goes through the error handler, which aborts the
//! process after std's report.
use std::hint::black_box;

struct Loud;

impl Drop for Loud {
    fn drop(&mut self) {
        println!("destroyed");
    }
}

fn main() {
    let _loud = Loud;
    let refused = Vec::<u8>::new().try_reserve(black_box(isize::MAX as usize - 4096));
    println!("{}", refused.is_err());
    let list = Vec::<u8>::with_capacity(black_box(isize::MAX as usize - 4096));
    println!("{}", black_box(&list).capacity());
}
