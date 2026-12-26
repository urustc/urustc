#![no_std]

include!(concat!(env!("OUT_DIR"), "/squares.rs"));

pub const TARGET: &str = env!("TARGET");

pub fn squares() -> &'static [u32] {
    &SQUARES
}

pub fn square(number: usize) -> u32 {
    *SQUARES.get(number).expect("out of range")
}
