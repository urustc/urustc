//! The feature that allows `#[thread_local]` is not the one that allows a
//! program to ask whether the target has it.
#![feature(thread_local)]

#[cfg(target_thread_local)]
#[thread_local]
static LEVEL: u32 = 1;

fn main() {
    println!("{LEVEL}");
}
