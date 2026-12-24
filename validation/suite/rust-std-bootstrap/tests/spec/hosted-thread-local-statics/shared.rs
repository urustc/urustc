//! Statics of which every thread has its own, used by another crate also
//! through code that is compiled there.
#![feature(thread_local)]

use std::cell::Cell;

#[thread_local]
pub static VISITS: Cell<u32> = Cell::new(10);

#[thread_local]
static HIDDEN: Cell<u32> = Cell::new(0);

#[inline]
pub fn visit() -> u32 {
    VISITS.set(VISITS.get() + 1);
    VISITS.get()
}

/// One static for all types.
pub fn named<T: Default + ToString>() -> String {
    #[thread_local]
    static NAMED: Cell<u32> = Cell::new(100);
    NAMED.set(NAMED.get() + 1);
    HIDDEN.set(HIDDEN.get() + NAMED.get());
    format!("{}{}/{}", T::default().to_string(), NAMED.get(), HIDDEN.get())
}

pub fn address() -> usize {
    &raw const VISITS as usize
}
