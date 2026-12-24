//! Only a static has storage that each thread can have its own of.
#![feature(thread_local)]

#[thread_local]
const LEVEL: u32 = 1;

fn main() {
    println!("{LEVEL}");
}
