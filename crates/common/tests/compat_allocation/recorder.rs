// SPDX-License-Identifier: Apache-2.0

//! A recording, fault-injecting global allocator for these tests. Only the
//! thread running inside `record` is observed, so tests can run in parallel.
//! The hooks never allocate: events go to a fixed thread-local log, and may
//! also be echoed to standard error with one unbuffered write each.
use std::alloc::Layout;
use std::cell::Cell;
use std::io::Write;
use urc_common::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};

const CAPACITY: usize = 1024;

thread_local! {
    static WATCH: Cell<bool> = const { Cell::new(false) };
    static ECHO: Cell<bool> = const { Cell::new(false) };
    static REQUESTS: Cell<usize> = const { Cell::new(0) };
    static REFUSE: Cell<usize> = const { Cell::new(usize::MAX) };
    static QUIET_SIZE: Cell<usize> = const { Cell::new(0) };
    static LENGTH: Cell<usize> = const { Cell::new(0) };
    static LOG: [Cell<(u8, usize, usize, usize)>; CAPACITY] =
        const { [const { Cell::new((0, 0, 0, 0)) }; CAPACITY] };
}

/// One observed request (`+`), refusal (`!`) or release (`-`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    pub kind: u8,
    pub size: usize,
    pub align: usize,
    pub address: usize,
}

impl Event {
    pub fn text(&self) -> String {
        format!("{}{}/{}", self.kind as char, self.size, self.align)
    }
}

/// The events as "+size/align", "!size/align" and "-size/align" texts.
pub fn trace(events: &[Event]) -> Vec<String> {
    events.iter().map(Event::text).collect()
}

fn echo(kind: u8, layout: Layout) {
    let mut line = [0u8; 48];
    let mut length = 0;
    let mut put = |byte: u8| {
        line[length] = byte;
        length += 1;
    };
    put(kind);
    for (index, value) in [layout.size(), layout.align()].into_iter().enumerate() {
        if index == 1 {
            put(b'/');
        }
        let mut digits = [0u8; 20];
        let mut count = 0;
        let mut rest = value;
        loop {
            digits[count] = b'0' + (rest % 10) as u8;
            count += 1;
            rest /= 10;
            if rest == 0 {
                break;
            }
        }
        for &digit in digits[..count].iter().rev() {
            put(digit);
        }
    }
    put(b'\n');
    // std's standard error is unbuffered: one write(2) on descriptor 2 under
    // a reentrant lock, with no allocation (pinned by the test below).
    let _ = std::io::stderr().write(&line[..length]);
}

fn note(kind: u8, layout: Layout, address: usize) {
    if layout.size() == QUIET_SIZE.get() {
        return;
    }
    if ECHO.get() {
        echo(kind, layout);
    }
    let at = LENGTH.get();
    LENGTH.set(at + 1);
    if at < CAPACITY {
        LOG.with(|log| log[at].set((kind, layout.size(), layout.align(), address)));
    }
}

pub struct Recorder;

impl AllocationPolicy for Recorder {
    fn allocate(layout: Layout) -> bool {
        if !WATCH.get() {
            return true;
        }
        let index = REQUESTS.get();
        REQUESTS.set(index + 1);
        if index == REFUSE.get() {
            note(b'!', layout, 0);
            return false;
        }
        true
    }

    fn allocated(layout: Layout, pointer: *mut u8) {
        if WATCH.get() && !pointer.is_null() {
            note(b'+', layout, pointer as usize);
        }
    }

    fn deallocate(pointer: *mut u8, layout: Layout) {
        if WATCH.get() {
            note(b'-', layout, pointer as usize);
        }
    }
}

#[global_allocator]
static ALLOCATOR: ProbeAllocator<Recorder> = ProbeAllocator::new();

/// Run `run` on this thread with its requests, refusals and releases
/// recorded, refusing the request with index `refuse` (counting from zero)
/// and leaving events of `quiet_size` bytes out of the log.
pub fn record_with<R>(
    refuse: Option<usize>,
    quiet_size: usize,
    run: impl FnOnce() -> R,
) -> (R, Vec<Event>) {
    LENGTH.set(0);
    REQUESTS.set(0);
    REFUSE.set(refuse.unwrap_or(usize::MAX));
    QUIET_SIZE.set(quiet_size);
    WATCH.set(true);
    let result = run();
    WATCH.set(false);
    let length = LENGTH.get();
    assert!(length <= CAPACITY, "the event log overflowed");
    let events = (0..length)
        .map(|index| {
            let (kind, size, align, address) = LOG.with(|log| log[index].get());
            Event {
                kind,
                size,
                align,
                address,
            }
        })
        .collect();
    (result, events)
}

pub fn record<R>(refuse: Option<usize>, run: impl FnOnce() -> R) -> (R, Vec<Event>) {
    record_with(refuse, 0, run)
}

/// The number of requests `run` makes, refused or not.
pub fn requests<R>(run: impl FnOnce() -> R) -> usize {
    let (_result, events) = record(None, run);
    events.iter().filter(|event| event.kind == b'+').count()
}

/// Echo events to standard error as they happen, for a run that ends the
/// process. The refused request has index `refuse`.
pub fn echo_from_now(refuse: usize) {
    LENGTH.set(0);
    REQUESTS.set(0);
    REFUSE.set(refuse);
    QUIET_SIZE.set(0);
    ECHO.set(true);
    WATCH.set(true);
}

/// `echo` runs inside the allocator hooks, so writing to std's standard
/// error must request nothing.
#[test]
fn standard_error_write_requests_nothing() {
    assert_eq!(
        requests(|| {
            let _ = std::io::stderr().write(b"");
        }),
        0
    );
}
