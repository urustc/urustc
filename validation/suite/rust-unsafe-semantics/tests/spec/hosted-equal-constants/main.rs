//! Equal constants may share read-only memory. A static, and memory that
//! the program writes, always has storage of its own.

use std::cell::Cell;

const LETTERS: [u8; 4] = *b"abcd";

static FIRST: [u8; 4] = LETTERS;
static SECOND: [u8; 4] = LETTERS;

static mut WRITTEN: [u8; 4] = LETTERS;
static mut KEPT: [u8; 4] = LETTERS;

/// The array behind a mutable reference in a static is writable too.
static mut BEHIND: [&mut [u8; 4]; 2] = [&mut [97, 98, 99, 100], &mut [97, 98, 99, 100]];

/// Each use of this constant is a new cell.
const CELL: Cell<u32> = Cell::new(5);

fn main() {
    println!("{}", std::ptr::eq(&FIRST, &SECOND));
    unsafe {
        WRITTEN[0] = b'W';
        BEHIND[0][0] = b'B';
        println!("{:?} {:?}", *&raw const WRITTEN, *&raw const KEPT);
        println!("{:?}", *&raw const BEHIND);
    }

    let (changed, unchanged) = (&CELL, &CELL);
    changed.set(6);
    println!("{} {}", changed.get(), unchanged.get());

    let mut local = LETTERS;
    local[3] = b'L';
    let shared: &'static [u8; 4] = &[97, 98, 99, 100];
    println!("{local:?} {LETTERS:?} {shared:?} {FIRST:?}");
}
