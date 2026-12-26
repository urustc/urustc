//! A crate without a prelude, as `libc` is one. `Sync` is the trait that its
//! own `use` brings from `core`, and the `impl` below is of that trait.
#![feature(no_core)]
#![allow(internal_features)]
#![no_core]

extern crate core;

mod prelude {
    pub use core::marker::{Copy, Sync};
}

use prelude::*;

#[repr(C)]
pub struct Entry {
    name: *const u8,
    pub size: usize,
}

unsafe impl Sync for Entry {}

pub static ENTRIES: [Entry; 2] = [
    Entry { name: b"first" as *const [u8; 5] as *const u8, size: 5 },
    Entry { name: 0 as *const u8, size: 0 },
];

pub fn named(entry: &Entry) -> bool {
    entry.name as usize != 0
}

pub fn twice<T: Copy>(value: T) -> (T, T) {
    (value, value)
}
