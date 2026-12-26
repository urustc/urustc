//! WASI has no clock of the CPU and no counter of instructions. The time that passes takes the place of the first, so
//! nothing else may run on the same processor.

use std::sync::LazyLock;
use std::time::Instant;

static START: LazyLock<Instant> = LazyLock::new(Instant::now);

/// The nanoseconds since the first call.
pub fn cpu_time() -> u64 {
    START.elapsed().as_nanos() as u64
}

/// Counts nothing.
#[derive(Default)]
pub struct Counter;

impl Counter {
    pub fn new() -> Self {
        Counter
    }

    pub fn start(&self) {}

    pub fn stop(&self) -> Option<u64> {
        None
    }
}
