// SPDX-License-Identifier: Apache-2.0
//! Shared request tracer for the clean-room container tests. Each test file
//! installs `ALLOCATOR` as its global allocator. `trace` records, for the
//! current thread only, every request, refused request and release, plus
//! marks that test types add (for example from their `Drop`), in order and
//! without allocating while recording. `trace_failing(n, ..)` refuses the
//! n-th request (counting from 0) made during the traced closure. With
//! `CLEANROOM_TRACE_ECHO` set in the environment, each event is also written
//! to stderr as it happens, so that a child process that aborts still shows
//! its events in order.

use std::alloc::Layout;
use std::cell::{Cell, RefCell};
use std::io::Write;
use urc_driver::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A granted request: size, alignment.
    Req(usize, usize),
    /// A refused request: size, alignment.
    Fail(usize, usize),
    /// A release: size, alignment.
    Rel(usize, usize),
    /// A test mark.
    Mark(u64),
}

pub use Event::{Fail, Mark, Rel, Req};

thread_local! {
    static EVENTS: RefCell<Option<Vec<Event>>> = const { RefCell::new(None) };
    static REQUESTS: Cell<usize> = const { Cell::new(0) };
    static REFUSE_AT: Cell<usize> = const { Cell::new(usize::MAX) };
    static ECHO: Cell<bool> = const { Cell::new(false) };
    static ECHOING: Cell<bool> = const { Cell::new(false) };
}

/// Writes `event` to stderr without allocating; an allocation made by the
/// write itself is not echoed.
fn echo(event: Event) {
    if !ECHO.try_with(Cell::get).unwrap_or(false) || ECHOING.try_with(Cell::get).unwrap_or(true) {
        return;
    }
    ECHOING.set(true);
    let mut line = [0u8; 64];
    let mut rest = &mut line[..];
    if writeln!(rest, "{event:?}").is_ok() {
        let used = 64 - rest.len();
        let _ = std::io::stderr().write_all(&line[..used]);
    }
    ECHOING.set(false);
}

fn record(event: Event) {
    let _ = EVENTS.try_with(|events| {
        if let Ok(mut events) = events.try_borrow_mut()
            && let Some(events) = events.as_mut()
        {
            assert!(events.len() < events.capacity(), "trace overflow");
            events.push(event);
        }
    });
    echo(event);
}

fn tracing() -> bool {
    EVENTS
        .try_with(|events| events.try_borrow().map(|e| e.is_some()).unwrap_or(false))
        .unwrap_or(false)
}

pub struct Policy;

impl AllocationPolicy for Policy {
    fn allocate(layout: Layout) -> bool {
        if !tracing() {
            return true;
        }
        let index = REQUESTS.get();
        REQUESTS.set(index + 1);
        if index == REFUSE_AT.get() {
            record(Fail(layout.size(), layout.align()));
            return false;
        }
        true
    }

    fn allocated(layout: Layout, pointer: *mut u8) {
        if tracing() && !pointer.is_null() {
            record(Req(layout.size(), layout.align()));
        }
    }

    fn deallocate(_pointer: *mut u8, layout: Layout) {
        if tracing() {
            record(Rel(layout.size(), layout.align()));
        }
    }
}

pub type Allocator = ProbeAllocator<Policy>;

/// Records a test mark in the current trace, if any.
pub fn mark(value: u64) {
    if tracing() {
        record(Mark(value));
    }
}

fn run<R>(refuse_at: usize, body: impl FnOnce() -> R) -> (R, Vec<Event>) {
    let events = Vec::with_capacity(1 << 15);
    ECHO.set(std::env::var_os("CLEANROOM_TRACE_ECHO").is_some());
    REQUESTS.set(0);
    REFUSE_AT.set(refuse_at);
    EVENTS.with(|slot| *slot.borrow_mut() = Some(events));
    let result = body();
    let events = EVENTS.with(|slot| slot.borrow_mut().take()).unwrap();
    REFUSE_AT.set(usize::MAX);
    (result, events)
}

/// Runs `body`, returning its result and the events it caused.
pub fn trace<R>(body: impl FnOnce() -> R) -> (R, Vec<Event>) {
    run(usize::MAX, body)
}

/// As `trace`, refusing the `refuse_at`-th request (from 0).
pub fn trace_failing<R>(refuse_at: usize, body: impl FnOnce() -> R) -> (R, Vec<Event>) {
    run(refuse_at, body)
}

/// A small deterministic generator (xorshift64*).
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }
}
