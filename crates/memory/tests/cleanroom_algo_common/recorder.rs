// SPDX-License-Identifier: Apache-2.0
//! Shared support for the clean-room algorithm tests: a recording,
//! fault-injecting allocation policy for the probe allocator, and a small
//! deterministic random generator. Test files declare it with `pub mod`, so
//! helpers a file does not use raise no dead-code warning.

use super::AllocationPolicy;
use std::alloc::Layout;
use std::cell::{Cell, RefCell};

/// One allocator event seen while watching.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A request of (size, align) that succeeded.
    Got(usize, usize),
    /// A request of (size, align) that was refused (returned null).
    Refused(usize, usize),
    /// A release of (size, align).
    Released(usize, usize),
}

const CAPACITY: usize = 4096;

thread_local! {
    static WATCH: Cell<bool> = const { Cell::new(false) };
    static SEEN: Cell<usize> = const { Cell::new(0) };
    static REFUSE_FROM: Cell<usize> = const { Cell::new(usize::MAX) };
    static REFUSE_TO: Cell<usize> = const { Cell::new(usize::MAX) };
    static LENGTH: Cell<usize> = const { Cell::new(0) };
    static LOG: RefCell<[Event; CAPACITY]> = const { RefCell::new([Event::Got(0, 0); CAPACITY]) };
}

fn watching() -> bool {
    WATCH.try_with(Cell::get).unwrap_or(false)
}

fn record(event: Event) {
    let at = LENGTH.with(Cell::get);
    assert!(at < CAPACITY, "allocation log overflow");
    LOG.with(|log| log.borrow_mut()[at] = event);
    LENGTH.with(|length| length.set(at + 1));
}

/// The policy: while watching on this thread, requests whose watched index
/// lies in [REFUSE_FROM, REFUSE_TO) are refused, and every event is logged.
pub struct Recorder;

impl AllocationPolicy for Recorder {
    fn allocate(layout: Layout) -> bool {
        if !watching() {
            return true;
        }
        let index = SEEN.with(|seen| {
            let index = seen.get();
            seen.set(index + 1);
            index
        });
        let from = REFUSE_FROM.with(Cell::get);
        let to = REFUSE_TO.with(Cell::get);
        if index >= from && index < to {
            record(Event::Refused(layout.size(), layout.align()));
            return false;
        }
        true
    }
    fn allocated(layout: Layout, pointer: *mut u8) {
        if watching() && !pointer.is_null() {
            record(Event::Got(layout.size(), layout.align()));
        }
    }
    fn deallocate(_pointer: *mut u8, layout: Layout) {
        if watching() {
            record(Event::Released(layout.size(), layout.align()));
        }
    }
}

/// Runs `body` while recording this thread's allocator events, refusing the
/// watched requests with indices in `refuse` (counted from 0). Returns the
/// body's result and the events in order.
pub fn watch<R>(refuse: std::ops::Range<usize>, body: impl FnOnce() -> R) -> (R, Vec<Event>) {
    SEEN.with(|seen| seen.set(0));
    LENGTH.with(|length| length.set(0));
    REFUSE_FROM.with(|from| from.set(refuse.start));
    REFUSE_TO.with(|to| to.set(refuse.end));
    WATCH.with(|watch| watch.set(true));
    let result = body();
    WATCH.with(|watch| watch.set(false));
    let length = LENGTH.with(Cell::get);
    let events = LOG.with(|log| log.borrow()[..length].to_vec());
    (result, events)
}

/// Whether the tests run under Miri, which shrinks their loops.
pub const MIRI: bool = cfg!(miri);

/// No refusals.
pub const NONE: std::ops::Range<usize> = usize::MAX..usize::MAX;

/// A small xorshift generator, so runs are reproducible.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn next_word(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// Uniform in [0, bound).
    pub fn below(&mut self, bound: u64) -> u64 {
        self.next_word() % bound
    }
}

/// Input shapes for sort tests: keys for n elements.
pub fn shapes(n: usize, rng: &mut Rng) -> Vec<Vec<u32>> {
    let mut out = Vec::new();
    for range in [1u64, 2, 3, 5, 8, 100, 1 << 30] {
        out.push((0..n).map(|_| rng.below(range) as u32).collect());
    }
    out.push((0..n as u32).collect());
    out.push((0..n as u32).rev().collect());
    // organ pipe: rising then falling
    out.push(
        (0..n)
            .map(|i| if i < n / 2 { i as u32 } else { (n - i) as u32 })
            .collect(),
    );
    // sorted with duplicates, and reverse with duplicates
    out.push((0..n).map(|i| (i / 3) as u32).collect());
    out.push((0..n).map(|i| ((n - i) / 4) as u32).collect());
    // sawtooth
    out.push((0..n).map(|i| (i % 7) as u32).collect());
    out
}
