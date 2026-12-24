//! A constant is the same in every thread, so it cannot name a
//! `#[thread_local]` static; neither can the initial value of another static.
#![feature(thread_local)]

use std::cell::Cell;

#[thread_local]
static LEVEL: Cell<u32> = Cell::new(1);

static HOLDER: Holder = Holder(&raw const LEVEL);

struct Holder(*const Cell<u32>);

unsafe impl Sync for Holder {}

fn main() {
    println!("{}", unsafe { &*HOLDER.0 }.get());
}
