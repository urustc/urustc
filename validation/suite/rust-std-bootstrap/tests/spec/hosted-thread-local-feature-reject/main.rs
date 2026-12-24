//! Asking whether the target has thread-local statics is one permission, and
//! declaring one is another.
#![feature(cfg_target_thread_local)]
use std::cell::Cell;

#[cfg(target_thread_local)]
#[thread_local]
static DEPTH: Cell<u32> = Cell::new(1);

fn main() {
    println!("{}", DEPTH.get());
}
