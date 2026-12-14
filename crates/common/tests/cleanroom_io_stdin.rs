// SPDX-License-Identifier: Apache-2.0
//! Clean-room tests of `StandardInput::getline` and
//! `DiagnosticStream::insert_standard_buffer` over the process's real C
//! stdin. Each scenario puts a fresh temporary file on descriptor 0 and
//! clears the C stream's end-of-file indicator. The scenarios share that one
//! stream, so they run in sequence inside a single test.
#![cfg(not(miri))]
use std::alloc::Layout;
use std::cell::{Cell, RefCell};
use urc_common::compat::borrowed_stdio::standard_files;
use urc_common::compat::byte_string::ByteString;
use urc_common::compat::host_file::StdinRedirect;
use urc_common::compat::output_stream::OutputStream;
use urc_common::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};
use urc_common::compat::standard_streams::{
    StandardInput, clear_c_standard_errors, standard_buffers,
};
use urc_common::compat::stream::DiagnosticStream;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Event {
    Request(usize),
    Refused(usize),
    Release(usize),
}
use Event::*;

thread_local! {
    static WATCHING: Cell<bool> = const { Cell::new(false) };
    static SEEN: Cell<usize> = const { Cell::new(0) };
    static REFUSE_AT: Cell<usize> = const { Cell::new(usize::MAX) };
    static COUNT: Cell<usize> = const { Cell::new(0) };
    static EVENTS: RefCell<[Option<Event>; 64]> = const { RefCell::new([None; 64]) };
}

fn watching() -> bool {
    WATCHING.try_with(Cell::get).unwrap_or(false)
}

fn record(event: Event) {
    let at = COUNT.get();
    COUNT.set(at + 1);
    EVENTS.with(|events| {
        if let Some(slot) = events.borrow_mut().get_mut(at) {
            *slot = Some(event);
        }
    });
}

struct Recorder;

impl AllocationPolicy for Recorder {
    fn allocate(layout: Layout) -> bool {
        if !watching() {
            return true;
        }
        let index = SEEN.get();
        SEEN.set(index + 1);
        if index == REFUSE_AT.get() {
            record(Refused(layout.size()));
            return false;
        }
        true
    }
    fn allocated(layout: Layout, pointer: *mut u8) {
        if watching() && !pointer.is_null() {
            record(Request(layout.size()));
        }
    }
    fn deallocate(_pointer: *mut u8, layout: Layout) {
        if watching() {
            record(Release(layout.size()));
        }
    }
}

#[global_allocator]
static ALLOCATOR: ProbeAllocator<Recorder> = ProbeAllocator::new();

/// Runs `body` with this thread's requests logged, refusing request number
/// `refuse_at` (counting from 0).
fn watch<R>(refuse_at: usize, body: impl FnOnce() -> R) -> (R, Vec<Event>) {
    SEEN.set(0);
    COUNT.set(0);
    REFUSE_AT.set(refuse_at);
    WATCHING.set(true);
    let result = body();
    WATCHING.set(false);
    let count = COUNT.get().min(64);
    let events = EVENTS.with(|events| events.borrow()[..count].iter().flatten().copied().collect());
    (result, events)
}

/// The tied cout: counts flushes.
#[derive(Default)]
struct Tied {
    flushes: usize,
}

impl OutputStream for Tied {
    fn insert_bytes(&mut self, _bytes: &[u8]) {}
    fn insert_size(&mut self, _value: usize) {}
    fn write(&mut self, _bytes: &[u8]) {}
    fn insert_char(&mut self, _byte: u8) {}
    fn flush(&mut self) {
        self.flushes += 1;
    }
}

thread_local! {
    /// The redirection of descriptor 0 to the current scenario's file.
    static REDIRECT: RefCell<Option<StdinRedirect>> = const { RefCell::new(None) };
}

/// Puts `content` on descriptor 0 and returns a fresh stdin facade. The C
/// stream has no buffered bytes left, because every scenario reads it to
/// its end. The previous scenario's redirection ends first.
fn feed(content: &[u8]) -> StandardInput {
    use std::os::fd::AsFd;
    let path = std::env::temp_dir().join(format!("cleanroom-io-stdin-{}", std::process::id()));
    std::fs::write(&path, content).unwrap();
    let file = std::fs::File::open(&path).unwrap();
    REDIRECT.with(|redirect| {
        drop(redirect.take());
        redirect.replace(Some(StdinRedirect::new(file.as_fd()).unwrap()));
    });
    drop(file);
    std::fs::remove_file(&path).unwrap();
    clear_c_standard_errors();
    let (input, _, _) = standard_buffers(standard_files());
    input
}

/// Gives descriptor 0 back its original file.
fn restore_stdin() {
    REDIRECT.with(|redirect| drop(redirect.take()));
}

fn lines(input: &mut StandardInput, tied: &mut Tied) -> Vec<(bool, Vec<u8>, u8)> {
    let mut line = ByteString::new();
    let mut results = Vec::new();
    loop {
        let good = input.getline(&mut line, tied);
        results.push((good, line.as_bytes().to_vec(), input.rdstate()));
        if !good {
            return results;
        }
    }
}

#[test]
fn standard_input_scenarios() {
    getline_growth_follows_push_back();
    getline_end_of_input_rules();
    getline_append_failure_leaves_the_byte_unread();
    transfer_moves_everything_and_stops_at_a_failure();
    restore_stdin();
}

fn getline_growth_follows_push_back() {
    let ten = "0123456789";
    let forty = ten.repeat(4);
    let hundred = ten.repeat(10);
    let text = format!("{ten}\n{forty}\n{hundred}\nshort\n");
    let mut input = feed(text.as_bytes());
    let mut tied = Tied::default();
    let mut line = ByteString::new();
    {
        let mut step = |expected_line: &str| {
            let (good, events) = watch(usize::MAX, || input.getline(&mut line, &mut tied));
            assert!(good);
            assert_eq!(line.as_bytes(), expected_line.as_bytes());
            events
        };
        assert_eq!(step(ten), []);
        assert_eq!(step(&forty), [Request(31), Request(61), Release(31)]);
        assert_eq!(step(&hundred), [Request(121), Release(61)]);
        assert_eq!(step("short"), []);
    }
    assert_eq!(line.capacity(), 120);
    assert!(!input.getline(&mut line, &mut tied));
    assert_eq!(input.rdstate(), 6);
    assert_eq!(line.as_bytes(), b"");
    assert_eq!(tied.flushes, 5);
    // A failed stream neither reads nor flushes.
    assert!(!input.getline(&mut line, &mut tied));
    assert_eq!(input.rdstate(), 6);
    assert_eq!(tied.flushes, 5);
}

fn getline_end_of_input_rules() {
    let mut tied = Tied::default();
    let mut input = feed(b"first\nlast");
    assert_eq!(
        lines(&mut input, &mut tied),
        [
            (true, b"first".to_vec(), 0),
            (true, b"last".to_vec(), 2),
            (false, b"last".to_vec(), 6),
        ]
    );
    assert_eq!(tied.flushes, 2);

    let mut input = feed(b"");
    assert_eq!(lines(&mut input, &mut tied), [(false, vec![], 6)]);

    let mut input = feed(b"\n\nx\n");
    assert_eq!(
        lines(&mut input, &mut tied),
        [
            (true, vec![], 0),
            (true, vec![], 0),
            (true, b"x".to_vec(), 0),
            (false, vec![], 6),
        ]
    );
    let mut input = feed(b"carriage\r\n");
    assert_eq!(
        lines(&mut input, &mut tied),
        [(true, b"carriage\r".to_vec(), 0), (false, vec![], 6)]
    );
}

fn getline_append_failure_leaves_the_byte_unread() {
    let mut tied = Tied::default();
    let mut input = feed(b"0123456789abcdefghij\nrest\n");
    let mut line = ByteString::new();
    let (good, events) = watch(0, || input.getline(&mut line, &mut tied));
    assert!(!good);
    assert_eq!(events, [Refused(31)]);
    assert_eq!(input.rdstate(), 1);
    assert_eq!(line.as_bytes(), b"0123456789abcde");
    input.clear();
    assert_eq!(
        lines(&mut input, &mut tied),
        [
            (true, b"fghij".to_vec(), 0),
            (true, b"rest".to_vec(), 0),
            (false, vec![], 6),
        ]
    );
}

fn transfer_moves_everything_and_stops_at_a_failure() {
    let mut tied = Tied::default();
    let mut input = feed(b"hello\nworld");
    let mut stream = DiagnosticStream::new();
    assert!(stream.insert_standard_buffer(&mut input));
    assert_eq!(stream.str().unwrap().as_bytes(), b"hello\nworld");

    // Nothing to transfer makes the stream bad.
    let mut input = feed(b"");
    let mut stream = DiagnosticStream::new();
    assert!(!stream.insert_standard_buffer(&mut input));
    assert!(!stream.insert_standard_buffer(&mut input));
    stream.insert(b"ignored");
    assert_eq!(stream.str().unwrap().as_bytes(), b"");

    // Large input grows the stream by the string-buffer rule.
    let large: Vec<u8> = (0..1100).map(|i| b'a' + (i % 26) as u8).collect();
    let mut input = feed(&large);
    let mut stream = DiagnosticStream::new();
    let (good, events) = watch(usize::MAX, || stream.insert_standard_buffer(&mut input));
    assert!(good);
    assert_eq!(
        events,
        [
            Request(513),
            Request(1025),
            Release(513),
            Request(2049),
            Release(1025)
        ]
    );
    assert_eq!(stream.str().unwrap().as_bytes(), &large[..]);

    // A failed growth stops the transfer before consuming that byte.
    let mut input = feed(b"ABCDEFGHIJKLMNOPQRST\n");
    let mut stream = DiagnosticStream::new();
    let (good, events) = watch(0, || stream.insert_standard_buffer(&mut input));
    assert!(!good);
    assert_eq!(events, [Refused(513)]);
    assert_eq!(stream.str().unwrap().as_bytes(), b"ABCDEFGHIJKLMNO");
    assert_eq!(
        lines(&mut input, &mut tied),
        [(true, b"PQRST".to_vec(), 0), (false, vec![], 6)]
    );

    // A stream that is already bad reads nothing.
    let mut input = feed(b"kept\n");
    assert!(!stream.insert_standard_buffer(&mut input));
    assert_eq!(
        lines(&mut input, &mut tied),
        [(true, b"kept".to_vec(), 0), (false, vec![], 6)]
    );
}
