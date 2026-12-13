// SPDX-License-Identifier: Apache-2.0

//! Clean-room tests of `ByteString` (spec2.md section 11) and `FileInput`
//! with its helpers (spec3.md section 10), derived from the specifications.
//!
//! A recording, fault-injecting global allocator logs each Rust request
//! ("+size/align"), refusal ("!size/align"), failed host answer
//! ("?size/align") and release ("-size/align"). Outside Miri the test binary
//! also interposes the C library's `malloc`, `free` and `close`, so that
//! within `record_host` the `FILE` block and the descriptor of a `FileInput`
//! appear in the same log as "malloc N", "free N" and "close". The Rust
//! allocator's own `malloc` and `free` calls are left out. Only the thread
//! inside `record` or `record_host` is observed.
//!
//! The interposers live in this test target of the C ABI crate only: no
//! production tool links them. They and the allocator policy share state
//! made of atomics alone (no lock, no thread-local, no allocation), so the
//! interposers work before the Rust runtime starts and while threads exit.
//! The observed thread is named by its `pthread_self` value; one recording
//! runs at a time.

use std::alloc::Layout;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, PoisonError};
use urc_driver::compat::byte_string::{ByteString, StringError};
use urc_driver::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};

const CAPACITY: usize = 256;
const MAX_LENGTH: usize = isize::MAX as usize - 1;

// SAFETY: the C library's pthread_self with its C signature (pthread_t is
// an unsigned long on Linux): no arguments, and it cannot fail.
unsafe extern "C" {
    fn pthread_self() -> usize;
}

/// The calling thread's `pthread_self` value: nonzero, and distinct among
/// live threads.
fn this_thread() -> usize {
    // SAFETY: pthread_self has no preconditions and needs no initialization;
    // it only reads the calling thread's own descriptor address, so it is
    // valid before the Rust runtime starts and while a thread exits.
    unsafe { pthread_self() }
}

// The configuration and log shared by the allocator policy and the
// interposers. Only the observed thread writes them while it is observed.
/// The observed thread's `pthread_self` value, or 0 when none is.
static OBSERVED: AtomicUsize = AtomicUsize::new(0);
static HOST_CALLS: AtomicBool = AtomicBool::new(false);
static RUST_BUSY: AtomicBool = AtomicBool::new(false);
static REQUESTS: AtomicUsize = AtomicUsize::new(0);
static REFUSE: AtomicUsize = AtomicUsize::new(usize::MAX);
static LENGTH: AtomicUsize = AtomicUsize::new(0);
/// Each event: kind, size, alignment, address.
static LOG: [[AtomicUsize; 4]; CAPACITY] = [const { [const { AtomicUsize::new(0) }; 4] }; CAPACITY];
/// One recording at a time; held only by safe code, never by a hook.
static RECORDING: Mutex<()> = Mutex::new(());

/// Whether the calling thread is the one being recorded.
fn watching() -> bool {
    OBSERVED.load(Relaxed) == this_thread()
}

fn note(kind: u8, size: usize, align: usize, address: usize) {
    if !watching() {
        return;
    }
    let at = LENGTH.load(Relaxed);
    LENGTH.store(at + 1, Relaxed);
    if let Some(entry) = LOG.get(at) {
        for (slot, value) in entry.iter().zip([usize::from(kind), size, align, address]) {
            slot.store(value, Relaxed);
        }
    }
}

struct Recorder;

impl AllocationPolicy for Recorder {
    fn allocate(layout: Layout) -> bool {
        if watching() {
            let index = REQUESTS.load(Relaxed);
            REQUESTS.store(index + 1, Relaxed);
            if index == REFUSE.load(Relaxed) {
                note(b'!', layout.size(), layout.align(), 0);
                return false;
            }
            RUST_BUSY.store(true, Relaxed);
        }
        true
    }

    fn allocated(layout: Layout, pointer: *mut u8) {
        if watching() {
            RUST_BUSY.store(false, Relaxed);
            let kind = if pointer.is_null() { b'?' } else { b'+' };
            note(kind, layout.size(), layout.align(), pointer as usize);
        }
    }

    fn deallocate(pointer: *mut u8, layout: Layout) {
        if watching() {
            note(b'-', layout.size(), layout.align(), pointer as usize);
            RUST_BUSY.store(true, Relaxed);
        }
    }
}

#[global_allocator]
static ALLOCATOR: ProbeAllocator<Recorder> = ProbeAllocator::new();

/// Observes the calling thread until dropped, unwinding included.
struct Watch;

impl Watch {
    fn begin(host_calls: bool) -> Self {
        HOST_CALLS.store(host_calls, Relaxed);
        OBSERVED.store(this_thread(), Relaxed);
        Watch
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        OBSERVED.store(0, Relaxed);
        HOST_CALLS.store(false, Relaxed);
    }
}

/// Run `run` with its events recorded, refusing the Rust request with index
/// `refuse` (counting from zero); with `host_calls`, the interposed C
/// library calls too.
fn record_calls<R>(
    host_calls: bool,
    refuse: Option<usize>,
    run: impl FnOnce() -> R,
) -> (R, Vec<String>) {
    let _turn = RECORDING.lock().unwrap_or_else(PoisonError::into_inner);
    LENGTH.store(0, Relaxed);
    REQUESTS.store(0, Relaxed);
    REFUSE.store(refuse.unwrap_or(usize::MAX), Relaxed);
    RUST_BUSY.store(false, Relaxed);
    let watch = Watch::begin(host_calls);
    let result = run();
    drop(watch);
    let length = LENGTH.load(Relaxed);
    assert!(length <= CAPACITY, "the event log overflowed");
    let events: Vec<_> = LOG[..length]
        .iter()
        .map(|entry| {
            let [kind, size, align, address] = entry.each_ref().map(|slot| slot.load(Relaxed));
            (kind as u8, size, align, address)
        })
        .collect();
    let text = events
        .iter()
        .map(|&(kind, size, align, address)| match kind {
            b'M' => format!("malloc {size}"),
            b'F' => match events
                .iter()
                .find(|event| event.0 == b'M' && event.3 == address)
            {
                Some(block) => format!("free {}", block.1),
                None => "free ?".to_string(),
            },
            b'C' => "close".to_string(),
            _ => format!("{}{size}/{align}", kind as char),
        })
        .collect();
    (result, text)
}

/// Run `run` with its events recorded, refusing the Rust request with index
/// `refuse` (counting from zero).
fn record<R>(refuse: Option<usize>, run: impl FnOnce() -> R) -> (R, Vec<String>) {
    record_calls(false, refuse, run)
}

/// `record`, with the interposed C library calls logged too.
#[cfg(not(miri))]
fn record_host<R>(refuse: Option<usize>, run: impl FnOnce() -> R) -> (R, Vec<String>) {
    record_calls(true, refuse, run)
}

fn quiet<R>(run: impl FnOnce() -> R) -> R {
    let (result, events) = record(None, run);
    assert!(events.is_empty(), "unexpected events {events:?}");
    result
}

/// The C library calls the test interposes, forwarded to glibc's own entries.
/// Each reads and writes only the atomics above and calls glibc.
#[cfg(not(miri))]
mod interposed {
    use super::{HOST_CALLS, RUST_BUSY, note, watching};
    use std::ffi::{c_int, c_void};
    use std::sync::atomic::Ordering::Relaxed;

    // SAFETY: glibc's exported internal entries, with the C signatures of
    // malloc, free and close; each has the contract of the public function.
    unsafe extern "C" {
        fn __libc_malloc(size: usize) -> *mut c_void;
        fn __libc_free(block: *mut c_void);
        fn __close(descriptor: c_int) -> c_int;
    }

    /// # Safety
    /// None beyond C `malloc`'s: any size, and the caller owns the block.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn malloc(size: usize) -> *mut c_void {
        // SAFETY: glibc's __libc_malloc takes any size and has no preconditions.
        let block = unsafe { __libc_malloc(size) };
        if watching() && !RUST_BUSY.load(Relaxed) && HOST_CALLS.load(Relaxed) {
            note(b'M', size, 0, block as usize);
        }
        block
    }

    /// # Safety
    /// The C `free` contract: block is null or a live malloc block.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn free(block: *mut c_void) {
        if watching() {
            if RUST_BUSY.load(Relaxed) {
                RUST_BUSY.store(false, Relaxed);
            } else if !block.is_null() && HOST_CALLS.load(Relaxed) {
                note(b'F', 0, 0, block as usize);
            }
        }
        // SAFETY: block is null or a live malloc block, as free's contract
        // requires; glibc's __libc_free accepts exactly those.
        unsafe { __libc_free(block) }
    }

    /// # Safety
    /// None beyond C `close`'s: any descriptor value may be passed.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn close(descriptor: c_int) -> c_int {
        if watching() && HOST_CALLS.load(Relaxed) {
            note(b'C', descriptor as usize, 0, 0);
        }
        // SAFETY: glibc's __close accepts any descriptor value and reports
        // errors through its result.
        unsafe { __close(descriptor) }
    }
}

fn string(bytes: &[u8]) -> ByteString {
    ByteString::from_bytes(bytes).unwrap()
}

/// A heap string holding `length` copies of `byte`, with capacity
/// `capacity`: built by reserve, so it shows the doubling rule.
fn heap(length: usize, byte: u8, capacity: usize) -> ByteString {
    let mut text = ByteString::new();
    text.reserve(capacity).unwrap();
    text.resize(length, byte).unwrap();
    assert_eq!((text.len(), text.capacity()), (length, capacity));
    text
}

fn length_message(result: Result<(), StringError>) -> Vec<u8> {
    match result {
        Err(StringError::Length(message)) => message.what().to_bytes().to_vec(),
        Err(StringError::Allocation(_)) => panic!("expected a length error, found an allocation"),
        Ok(()) => panic!("expected a length error"),
    }
}

fn is_allocation<T>(result: &Result<T, StringError>) -> bool {
    matches!(result, Err(StringError::Allocation(_)))
}

// ---------------------------------------------------------------------------
// ByteString: representation and observers.

#[test]
fn representation_and_observers() {
    assert_eq!(std::mem::size_of::<ByteString>(), 32);
    fn send_sync<T: Send + Sync>() {}
    send_sync::<ByteString>();

    let text = quiet(ByteString::new);
    assert_eq!((text.len(), text.capacity()), (0, 15));
    assert_eq!(text.as_bytes(), b"");
    assert_eq!(text.as_bytes_with_nul(), b"\0");
    // All sixteen inline bytes start zeroed.
    // SAFETY: an inline string's storage is its 16 initialized inline bytes.
    let inline = unsafe { std::slice::from_raw_parts(text.storage_pointer(), 16) };
    assert_eq!(inline, [0; 16]);
    let default = quiet(ByteString::default);
    assert!(default == text);
    quiet(|| drop(text));

    let mut text = string(b"hello");
    text.as_mut_bytes()[0] = b'j';
    text.as_mut_bytes()[4] = 0;
    assert_eq!(text.as_bytes_with_nul(), b"jell\0\0");
    let borrowed: &[u8] = std::borrow::Borrow::borrow(&text);
    assert_eq!(borrowed, b"jell\0");

    let error: StringError = urc_driver::compat::BadAlloc.into();
    assert!(matches!(error, StringError::Allocation(_)));
}

#[test]
fn heap_storage_is_released_once() {
    let text = string(&[7; 40]);
    let ((), events) = record(None, move || drop(text));
    assert_eq!(events, ["-41/1"]);
    let text = heap(5, b'q', 60);
    let ((), events) = record(None, move || drop(text));
    assert_eq!(events, ["-61/1"]);
}

// ---------------------------------------------------------------------------
// ByteString: construction.

#[test]
fn construction_requests() {
    for length in 0..=15 {
        let source = vec![b'a'; length];
        let text = quiet(|| ByteString::from_bytes(&source).unwrap());
        assert_eq!((text.len(), text.capacity()), (length, 15));
        let text = quiet(|| ByteString::from_count(length, b'b').unwrap());
        assert_eq!(text.as_bytes(), vec![b'b'; length]);
        assert_eq!(text.as_bytes_with_nul()[length], 0);
    }
    for length in [16, 17, 29, 30, 31, 100, 4096] {
        let source = vec![b'c'; length];
        let (text, events) = record(None, || ByteString::from_bytes(&source).unwrap());
        assert_eq!(events, [format!("+{}/1", length + 1)]);
        assert_eq!((text.len(), text.capacity()), (length, length));
        assert_eq!(text.as_bytes_with_nul()[..length], source[..]);
        assert_eq!(text.as_bytes_with_nul()[length], 0);
        let (text, events) = record(None, || ByteString::from_count(length, b'd').unwrap());
        assert_eq!(events, [format!("+{}/1", length + 1)]);
        assert_eq!(text.capacity(), length);
        assert!(text.as_bytes().iter().all(|&byte| byte == b'd'));
    }
    // Embedded zero bytes are content.
    let text = string(b"a\0b");
    assert_eq!((text.len(), text.as_bytes_with_nul()), (3, &b"a\0b\0"[..]));
}

#[test]
fn construction_failures() {
    let (result, events) = record(Some(0), || ByteString::from_bytes(&[1; 16]));
    assert!(is_allocation(&result));
    assert_eq!(events, ["!17/1"]);
    let (result, events) = record(Some(0), || ByteString::from_count(20, 1));
    assert!(is_allocation(&result));
    assert_eq!(events, ["!21/1"]);

    for length in [MAX_LENGTH + 1, usize::MAX] {
        let (result, events) = record(None, || ByteString::from_count(length, 0).map(drop));
        assert_eq!(length_message(result), b"basic_string::_M_create");
        assert_eq!(events, ["+48/8"]);
        let (result, events) = record(Some(0), || ByteString::from_count(length, 0));
        assert!(is_allocation(&result));
        assert_eq!(events, ["!48/8"]);
    }
}

#[test]
fn concatenation_requests() {
    let cases: [(usize, usize, &[&str], usize); 8] = [
        (0, 0, &[], 15),
        (5, 10, &[], 15),
        (10, 6, &["+31/1"], 30),
        (20, 9, &["+31/1"], 30),
        (0, 29, &["+31/1"], 30),
        (20, 10, &["+31/1"], 30),
        (20, 11, &["+32/1"], 31),
        (60, 60, &["+121/1"], 120),
    ];
    for (left, right, expected, capacity) in cases {
        let (one, two) = (vec![b'l'; left], vec![b'r'; right]);
        let (text, events) = record(None, || ByteString::concat(&one, &two).unwrap());
        assert_eq!(events, expected, "{left} + {right}");
        assert_eq!(text.capacity(), capacity);
        let mut joined = one.clone();
        joined.extend_from_slice(&two);
        joined.push(0);
        assert_eq!(text.as_bytes_with_nul(), joined);
    }
    let (result, events) = record(Some(0), || ByteString::concat(&[1; 10], &[2; 10]));
    assert!(is_allocation(&result));
    assert_eq!(events, ["!31/1"]);
}

// ---------------------------------------------------------------------------
// ByteString: the growth rule of spec2.md 11.2.

#[test]
fn growth_from_inline() {
    for requested in 0..=15 {
        let mut text = string(b"abc");
        quiet(|| text.reserve(requested).unwrap());
        assert_eq!(text.capacity(), 15);
    }
    for requested in 16..=29 {
        let mut text = string(b"abc");
        let (result, events) = record(None, || text.reserve(requested));
        result.unwrap();
        assert_eq!(events, ["+31/1"], "reserve({requested})");
        assert_eq!(text.capacity(), 30);
        assert_eq!(text.as_bytes_with_nul(), b"abc\0");
    }
    for requested in [30, 31, 45, 100, 1000] {
        let mut text = string(b"abc");
        let (result, events) = record(None, || text.reserve(requested));
        result.unwrap();
        assert_eq!(events, [format!("+{}/1", requested + 1)]);
        assert_eq!(text.capacity(), requested);
        assert_eq!(text.as_bytes_with_nul(), b"abc\0");
    }
}

#[test]
fn growth_from_the_heap() {
    // Doubling, the new block before the old one's release, no shrinking.
    let mut text = heap(23, b'h', 30);
    let before = text.as_bytes().to_vec();
    let steps: [(usize, &[&str], usize); 6] = [
        (30, &[], 30),
        (31, &["+61/1", "-31/1"], 60),
        (60, &[], 60),
        (61, &["+121/1", "-61/1"], 120),
        (500, &["+501/1", "-121/1"], 500),
        (100, &[], 500),
    ];
    for (requested, expected, capacity) in steps {
        let (result, events) = record(None, || text.reserve(requested));
        result.unwrap();
        assert_eq!(events, expected, "reserve({requested})");
        assert_eq!(text.capacity(), capacity);
        assert_eq!(text.as_bytes(), before);
        assert_eq!(text.as_bytes_with_nul()[23], 0);
    }
}

#[test]
fn growth_failures_leave_the_string_unchanged() {
    let mut text = string(b"abc");
    let (result, events) = record(Some(0), || text.reserve(20));
    assert!(is_allocation(&result));
    assert_eq!(events, ["!31/1"]);
    assert_eq!(
        (text.as_bytes_with_nul(), text.capacity()),
        (&b"abc\0"[..], 15)
    );

    let mut text = heap(23, b'h', 30);
    let address = text.storage_pointer();
    let (result, events) = record(Some(0), || text.reserve(31));
    assert!(is_allocation(&result));
    assert_eq!(events, ["!61/1"]);
    assert_eq!((text.len(), text.capacity()), (23, 30));
    assert_eq!(text.storage_pointer(), address);

    for requested in [MAX_LENGTH + 1, usize::MAX] {
        let (result, events) = record(None, || text.reserve(requested));
        assert_eq!(length_message(result), b"basic_string::_M_create");
        assert_eq!(events, ["+48/8"]);
        let (result, events) = record(Some(0), || text.reserve(requested));
        assert!(is_allocation(&result));
        assert_eq!(events, ["!48/8"]);
        assert_eq!((text.len(), text.capacity()), (23, 30));
    }
}

/// The largest growths: one request of capacity + 1 bytes, up to
/// isize::MAX, which the host refuses, leaving the string unchanged.
#[test]
#[cfg_attr(miri, ignore = "Miri cannot attempt an isize::MAX allocation")]
fn the_largest_growths_are_exact() {
    for requested in [MAX_LENGTH, MAX_LENGTH - 1] {
        let mut text = string(b"abc");
        let (result, events) = record(None, || text.reserve(requested));
        assert!(is_allocation(&result));
        assert_eq!(
            events,
            [format!("?{}/1", requested + 1)],
            "reserve({requested})"
        );
        assert_eq!(
            (text.as_bytes_with_nul(), text.capacity()),
            (&b"abc\0"[..], 15)
        );
    }
}

#[test]
fn pushes_double_the_capacity() {
    let mut text = ByteString::new();
    let mut expected = Vec::new();
    for index in 0..242usize {
        let byte = b'a' + (index % 26) as u8;
        let (result, events) = record(None, || text.push_back(byte));
        result.unwrap();
        let wanted: &[&str] = match index {
            15 => &["+31/1"],
            30 => &["+61/1", "-31/1"],
            60 => &["+121/1", "-61/1"],
            120 => &["+241/1", "-121/1"],
            240 => &["+481/1", "-241/1"],
            _ => &[],
        };
        assert_eq!(events, wanted, "push {index}");
        expected.push(byte);
        assert_eq!(text.as_bytes(), expected);
        assert_eq!(text.as_bytes_with_nul()[index + 1], 0);
    }
    assert_eq!(text.capacity(), 480);

    let mut text = string(&[b'x'; 15]);
    let (result, events) = record(Some(0), || text.push_back(b'y'));
    assert!(is_allocation(&result));
    assert_eq!(events, ["!31/1"]);
    assert_eq!((text.len(), text.capacity()), (15, 15));
    assert_eq!(text.as_bytes_with_nul()[15], 0);
}

// ---------------------------------------------------------------------------
// ByteString: appending, resizing, assigning and erasing.

#[test]
fn appends() {
    let mut text = string(b"abc");
    quiet(|| text.append(b"defghijklmno").unwrap());
    assert_eq!(
        (text.as_bytes_with_nul(), text.capacity()),
        (&b"abcdefghijklmno\0"[..], 15)
    );
    quiet(|| text.append(b"").unwrap());
    let (result, events) = record(None, || text.append(b"pqrst"));
    result.unwrap();
    assert_eq!(events, ["+31/1"]);
    assert_eq!(text.as_bytes_with_nul(), b"abcdefghijklmnopqrst\0");

    let mut text = heap(25, b'h', 30);
    quiet(|| text.append(b"12345").unwrap());
    assert_eq!(text.capacity(), 30);
    // max(35, 60).
    let (result, events) = record(None, || text.append(b"67890"));
    result.unwrap();
    assert_eq!(events, ["+61/1", "-31/1"]);
    let mut expected = vec![b'h'; 25];
    expected.extend_from_slice(b"1234567890\0");
    assert_eq!(text.as_bytes_with_nul(), expected);
    // max(200, 120).
    let (result, events) = record(None, || text.append(&[b'z'; 165]));
    result.unwrap();
    assert_eq!(events, ["+201/1", "-61/1"]);
    assert_eq!((text.len(), text.capacity()), (200, 200));

    // Appending a copy of the string's own bytes.
    let mut text = string(b"0123456789");
    let copy = text.as_bytes().to_vec();
    text.append(&copy).unwrap();
    assert_eq!(text.as_bytes_with_nul(), b"01234567890123456789\0");

    let mut text = string(b"abc");
    let (result, events) = record(Some(0), || text.append(&[b'x'; 20]));
    assert!(is_allocation(&result));
    assert_eq!(events, ["!31/1"]);
    assert_eq!(text.as_bytes_with_nul(), b"abc\0");
}

#[test]
fn resizes() {
    let mut text = string(b"abcdef");
    quiet(|| text.resize(6, b'!').unwrap());
    quiet(|| text.resize(3, b'!').unwrap());
    assert_eq!(
        (text.as_bytes_with_nul(), text.capacity()),
        (&b"abc\0"[..], 15)
    );
    quiet(|| text.resize(10, b'z').unwrap());
    assert_eq!(text.as_bytes_with_nul(), b"abczzzzzzz\0");
    let (result, events) = record(None, || text.resize(20, b'y'));
    result.unwrap();
    assert_eq!(events, ["+31/1"]);
    assert_eq!(text.as_bytes_with_nul(), b"abczzzzzzzyyyyyyyyyy\0");

    // Truncating heap storage keeps it.
    let mut text = heap(30, b'h', 30);
    let address = text.storage_pointer();
    quiet(|| text.resize(2, 0).unwrap());
    assert_eq!(
        (text.as_bytes_with_nul(), text.capacity()),
        (&b"hh\0"[..], 30)
    );
    assert_eq!(text.storage_pointer(), address);
    text.resize(30, b'g').unwrap();
    let (result, events) = record(None, || text.resize(31, b'f'));
    result.unwrap();
    assert_eq!(events, ["+61/1", "-31/1"]);
    let mut expected = b"hh".to_vec();
    expected.extend([b'g'; 28]);
    expected.extend(*b"f\0");
    assert_eq!(text.as_bytes_with_nul(), expected);

    let mut text = string(b"abc");
    let (result, events) = record(Some(0), || text.resize(40, b'x'));
    assert!(is_allocation(&result));
    assert_eq!(events, ["!41/1"]);
    assert_eq!(text.as_bytes_with_nul(), b"abc\0");

    for length in [MAX_LENGTH + 1, usize::MAX] {
        let (result, events) = record(None, || text.resize(length, 0));
        assert_eq!(length_message(result), b"basic_string::_M_replace_aux");
        assert_eq!(events, ["+53/8"]);
        let (result, events) = record(Some(0), || text.resize(length, 0));
        assert!(is_allocation(&result));
        assert_eq!(events, ["!53/8"]);
        assert_eq!(text.as_bytes_with_nul(), b"abc\0");
    }
}

#[test]
fn assignments() {
    let mut text = string(b"abcdef");
    quiet(|| text.assign(b"xyz").unwrap());
    assert_eq!(
        (text.as_bytes_with_nul(), text.capacity()),
        (&b"xyz\0"[..], 15)
    );
    quiet(|| text.assign(b"").unwrap());
    assert_eq!(text.as_bytes_with_nul(), b"\0");
    // From inline: max(20, 30).
    let (result, events) = record(None, || text.assign(&[b'q'; 20]));
    result.unwrap();
    assert_eq!(events, ["+31/1"]);
    assert_eq!((text.len(), text.capacity()), (20, 30));

    // Heap storage is reused for anything that fits, even short text.
    let address = text.storage_pointer();
    quiet(|| text.assign(b"short").unwrap());
    assert_eq!(
        (text.as_bytes_with_nul(), text.capacity()),
        (&b"short\0"[..], 30)
    );
    assert_eq!(text.storage_pointer(), address);
    // max(40, 60), the new bytes only.
    let (result, events) = record(None, || text.assign(&[b'n'; 40]));
    result.unwrap();
    assert_eq!(events, ["+61/1", "-31/1"]);
    assert_eq!((text.as_bytes(), text.capacity()), (&[b'n'; 40][..], 60));
    // max(130, 120).
    let (result, events) = record(None, || text.assign(&[b'm'; 130]));
    result.unwrap();
    assert_eq!(events, ["+131/1", "-61/1"]);
    assert_eq!(text.capacity(), 130);
    assert_eq!(text.as_bytes_with_nul()[130], 0);

    let mut text = heap(23, b'h', 30);
    let (result, events) = record(Some(0), || text.assign(&[b'x'; 31]));
    assert!(is_allocation(&result));
    assert_eq!(events, ["!61/1"]);
    assert_eq!(text.as_bytes(), [b'h'; 23]);
    assert_eq!(text.capacity(), 30);
}

#[test]
fn erasing_writes_only_the_terminator() {
    let mut text = string(b"abcdefghij");
    quiet(|| text.erase_suffix(10));
    assert_eq!(text.as_bytes_with_nul(), b"abcdefghij\0");
    quiet(|| text.erase_suffix(3));
    assert_eq!(
        (text.as_bytes_with_nul(), text.capacity()),
        (&b"abc\0"[..], 15)
    );
    // SAFETY: an inline string's storage is its 16 initialized inline bytes.
    let inline = unsafe { std::slice::from_raw_parts(text.storage_pointer(), 16) };
    assert_eq!(inline, b"abc\0efghij\0\0\0\0\0\0");

    let mut text = heap(30, b'h', 30);
    let address = text.storage_pointer();
    quiet(|| text.erase_suffix(0));
    assert_eq!((text.len(), text.capacity()), (0, 30));
    assert_eq!(text.storage_pointer(), address);
    // SAFETY: the first 31 heap bytes were initialized by the resize that
    // built the string; erasing writes only the terminator.
    let bytes = unsafe { std::slice::from_raw_parts(text.storage_pointer(), 31) };
    assert_eq!(bytes[0], 0);
    assert!(bytes[1..30].iter().all(|&byte| byte == b'h'));
}

#[test]
#[should_panic]
fn erasing_past_the_end_panics() {
    let mut text = string(b"abc");
    text.erase_suffix(4);
}

// ---------------------------------------------------------------------------
// ByteString: moves.

#[test]
fn move_assignment_from_a_temporary() {
    // Inline source into inline storage: copied, nothing requested.
    let mut text = string(b"abcdefghijklm");
    let ((), events) = record(None, || text.move_assign(string(b"xyz")));
    assert!(events.is_empty());
    assert_eq!(
        (text.as_bytes_with_nul(), text.capacity()),
        (&b"xyz\0"[..], 15)
    );
    // Only the content and terminator are copied.
    // SAFETY: an inline string's storage is its 16 initialized inline bytes.
    let inline = unsafe { std::slice::from_raw_parts(text.storage_pointer(), 16) };
    assert_eq!(&inline[4..13], b"efghijklm");

    // Inline source into heap storage: copied, the capacity kept.
    let mut text = heap(23, b'h', 30);
    let address = text.storage_pointer();
    let source = string(b"inline");
    let ((), events) = record(None, || text.move_assign(source));
    assert!(events.is_empty());
    assert_eq!(
        (text.as_bytes_with_nul(), text.capacity()),
        (&b"inline\0"[..], 30)
    );
    assert_eq!(text.storage_pointer(), address);

    // Heap source into heap storage: the old block released, the source's
    // block taken over.
    let source = heap(40, b's', 60);
    let source_address = source.storage_pointer();
    let ((), events) = record(None, || text.move_assign(source));
    assert_eq!(events, ["-31/1"]);
    assert_eq!((text.len(), text.capacity()), (40, 60));
    assert_eq!(text.storage_pointer(), source_address);
    assert_eq!(text.as_bytes(), [b's'; 40]);

    // Heap source into inline storage.
    let mut text = string(b"abc");
    let source = string(&[b't'; 20]);
    let source_address = source.storage_pointer();
    let ((), events) = record(None, || text.move_assign(source));
    assert!(events.is_empty());
    assert_eq!((text.len(), text.capacity()), (20, 20));
    assert_eq!(text.storage_pointer(), source_address);
    let ((), events) = record(None, move || drop(text));
    assert_eq!(events, ["-21/1"]);
}

#[test]
fn move_assignment_from_a_named_string() {
    // Inline source: copied, then emptied in place.
    let mut text = heap(23, b'h', 30);
    let mut source = string(b"named");
    let ((), events) = record(None, || text.move_assign_from(&mut source));
    assert!(events.is_empty());
    assert_eq!(
        (text.as_bytes_with_nul(), text.capacity()),
        (&b"named\0"[..], 30)
    );
    assert_eq!(
        (source.as_bytes_with_nul(), source.capacity()),
        (&b"\0"[..], 15)
    );

    // Heap source into heap storage: the storage is exchanged and the source
    // emptied; it keeps the former block until it is dropped.
    let mut text = heap(23, b'h', 30);
    let address = text.storage_pointer();
    let mut source = heap(40, b's', 60);
    let source_address = source.storage_pointer();
    let ((), events) = record(None, || text.move_assign_from(&mut source));
    assert!(events.is_empty());
    assert_eq!((text.as_bytes(), text.capacity()), (&[b's'; 40][..], 60));
    assert_eq!(text.storage_pointer(), source_address);
    assert_eq!(
        (source.as_bytes_with_nul(), source.capacity()),
        (&b"\0"[..], 30)
    );
    assert_eq!(source.storage_pointer(), address);
    let ((), events) = record(None, move || drop(source));
    assert_eq!(events, ["-31/1"]);

    // Heap source into inline storage: the source becomes inline and empty.
    let mut text = string(b"abc");
    let mut source = string(&[b'u'; 16]);
    let ((), events) = record(None, || text.move_assign_from(&mut source));
    assert!(events.is_empty());
    assert_eq!((text.len(), text.capacity()), (16, 16));
    assert_eq!(
        (source.as_bytes_with_nul(), source.capacity()),
        (&b"\0"[..], 15)
    );
    let ((), events) = record(None, move || drop(source));
    assert!(events.is_empty());
}

/// The inline form does not depend on the value's address, so plain moves,
/// swaps and relocating containers keep every string intact.
#[test]
fn plain_moves_keep_strings_intact() {
    let contents: Vec<Vec<u8>> = (0..40)
        .map(|index| (0..(index * 7) % 45).map(|byte| byte as u8 + 1).collect())
        .collect();
    let mut strings: Vec<ByteString> = contents.iter().map(|bytes| string(bytes)).collect();
    strings.reverse();
    strings.swap(0, 39);
    let (left, right) = strings.split_at_mut(20);
    std::mem::swap(&mut left[3], &mut right[5]);
    std::mem::swap(&mut left[3], &mut right[5]);
    strings.swap(0, 39);
    strings.reverse();
    let mut moved = Vec::with_capacity(1);
    for text in strings {
        moved.push(text);
    }
    for (text, expected) in moved.iter().zip(&contents) {
        assert_eq!(text.as_bytes(), &expected[..]);
        assert_eq!(text.as_bytes_with_nul()[expected.len()], 0);
    }
    let heap_strings = contents.iter().filter(|bytes| bytes.len() > 15).count();
    let ((), events) = record(None, move || drop(moved));
    let releases = events
        .iter()
        .filter(|event| event.starts_with('-') && event.ends_with("/1"));
    assert_eq!(releases.count(), heap_strings);
}

// ---------------------------------------------------------------------------
// ByteString: comparison.

#[test]
fn comparisons_order_by_unsigned_bytes_with_prefixes_first() {
    use std::cmp::Ordering::{Equal, Greater, Less};
    let cases: [(&[u8], &[u8], std::cmp::Ordering); 10] = [
        (b"", b"", Equal),
        (b"", b"\0", Less),
        (b"a", b"b", Less),
        (b"ab", b"abc", Less),
        (b"abd", b"abc", Greater),
        (b"\x7f", b"\x80", Less),
        (b"\xff", b"a", Greater),
        (b"a\0", b"a", Greater),
        (b"a\0b", b"a\0c", Less),
        (
            b"same text over sixteen bytes",
            b"same text over sixteen bytes",
            Equal,
        ),
    ];
    for (left, right, ordering) in cases {
        let (one, two) = (string(left), string(right));
        assert_eq!(quiet(|| one.cmp(&two)), ordering, "{left:?} {right:?}");
        assert_eq!(two.cmp(&one), ordering.reverse());
        assert_eq!(one.partial_cmp(&two), Some(ordering));
        assert_eq!(one == two, ordering == Equal);
    }
    // Inline and heap strings with the same content are equal.
    let mut long = string(b"abc and more than fifteen");
    long.erase_suffix(3);
    assert!(long == string(b"abc"));
    assert_eq!(long.cmp(&string(b"abc")), Equal);

    // Sorting agrees with the C++ rule: memcmp over the common length, then
    // the shorter first.
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    let mut sample = Vec::new();
    for _ in 0..300 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let length = (seed % 24) as usize;
        let bytes: Vec<u8> = (0..length)
            .map(|index| [0, 1, 0x7f, 0x80, 0xfe, 0xff][((seed >> (index * 2)) % 6) as usize])
            .collect();
        sample.push(bytes);
    }
    let mut strings: Vec<ByteString> = sample.iter().map(|bytes| string(bytes)).collect();
    strings.sort();
    sample.sort_by(|left, right| {
        let common = left.len().min(right.len());
        left[..common]
            .iter()
            .zip(&right[..common])
            .map(|(a, b)| a.cmp(b))
            .find(|ordering| ordering.is_ne())
            .unwrap_or(left.len().cmp(&right.len()))
    });
    for (text, bytes) in strings.iter().zip(&sample) {
        assert_eq!(text.as_bytes(), &bytes[..]);
    }

    // Borrow<[u8]> lets ordered containers look strings up by bytes.
    let set: std::collections::BTreeSet<ByteString> = [string(b"beta"), string(b"alpha")].into();
    assert!(set.contains(&b"alpha"[..]));
    assert!(!set.contains(&b"gamma"[..]));
}

// ---------------------------------------------------------------------------
// FileInput and the path helpers (outside Miri: they call the host).

#[cfg(not(miri))]
mod files {
    use super::{ByteString, quiet, record, record_host, string};
    use std::ffi::c_int;
    use std::io::Write;
    use std::mem::MaybeUninit;
    use std::os::fd::AsRawFd;
    use std::path::PathBuf;
    use urc_driver::compat::BadAlloc;
    use urc_driver::compat::file_input::{
        FileInput, FileReadFailure, IoErrorCategory, open_nonblocking_read, path_prefix, stat_path,
    };
    use urc_driver::compat::stream::InputStreamBuffer;

    // SAFETY: the C library's fcntl, pipe and write with their C signatures.
    unsafe extern "C" {
        fn fcntl(descriptor: c_int, command: c_int, ...) -> c_int;
        fn pipe(descriptors: *mut c_int) -> c_int;
        fn write(descriptor: c_int, data: *const u8, count: usize) -> isize;
    }
    const F_GETFL: c_int = 3;
    const O_ACCMODE: c_int = 3;
    const O_NONBLOCK: c_int = 0o4000;

    /// The bytes of the test file: position-dependent, so offsets show.
    fn pattern(length: usize) -> Vec<u8> {
        (0..length).map(|index| (index * 31 % 251) as u8).collect()
    }

    fn scratch(name: &str, contents: &[u8]) -> PathBuf {
        let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("cleanroom-{}-{name}", std::process::id()));
        std::fs::write(&path, contents).unwrap();
        path
    }

    fn byte_path(path: &std::path::Path) -> ByteString {
        string(path.as_os_str().as_encoded_bytes())
    }

    fn io(failure: FileReadFailure) -> urc_driver::compat::file_input::IoFailure {
        match failure {
            FileReadFailure::Io(failure) => failure,
            other => panic!("expected an I/O failure, found {other:?}"),
        }
    }

    #[test]
    fn path_prefixes_stop_at_the_first_zero_byte() {
        let path = string(b"/tmp/a\0b");
        assert_eq!(quiet(|| path_prefix(&path)).to_bytes(), b"/tmp/a");
        assert_eq!(path_prefix(&ByteString::new()).to_bytes(), b"");
        let long = string(&[b'p'; 40]);
        assert_eq!(path_prefix(&long).to_bytes(), &[b'p'; 40][..]);
    }

    #[test]
    fn stat_records() {
        let path = scratch("stat", &pattern(1234));
        let name = byte_path(&path);
        let info = quiet(|| stat_path(path_prefix(&name))).unwrap();
        assert_eq!(info.size, 1234);
        assert_eq!(info.mode & 0o170000, 0o100000);
        let metadata = std::fs::metadata(&path).unwrap();
        use std::os::unix::fs::MetadataExt;
        assert_eq!((info.device, info.inode), (metadata.dev(), metadata.ino()));
        let directory = stat_path(c".").unwrap();
        assert_eq!(directory.mode & 0o170000, 0o040000);
        assert!(stat_path(c"/nonexistent/cleanroom/path").is_none());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn nonblocking_opens() {
        let path = scratch("nonblocking", b"abc");
        let name = byte_path(&path);
        let file = quiet(|| open_nonblocking_read(path_prefix(&name))).unwrap();
        // SAFETY: F_GETFL on a descriptor the borrowed file owns.
        let flags = unsafe { fcntl(file.as_raw_fd(), F_GETFL) };
        assert_eq!(flags & O_ACCMODE, 0);
        assert_eq!(flags & O_NONBLOCK, O_NONBLOCK);
        assert!(open_nonblocking_read(c"/nonexistent/cleanroom/path").is_none());
        std::fs::remove_file(path).unwrap();
    }

    /// malloc(472), the open, the 8192-byte buffer; on drop the buffer, then
    /// the descriptor, then the block.
    #[test]
    fn opening_and_dropping_in_the_cpp_order() {
        let path = byte_path(&scratch("order", b"abc"));
        let (opened, events) = record_host(None, || {
            let input = FileInput::open(&path).unwrap();
            let opened = input.is_some();
            drop(input);
            opened
        });
        assert!(opened);
        assert_eq!(
            events,
            ["malloc 472", "+8192/1", "-8192/1", "close", "free 472"]
        );

        let missing = string(b"/nonexistent/cleanroom/path");
        let (result, events) = record_host(None, || {
            FileInput::open(&missing).map(|input| input.is_none())
        });
        assert_eq!(result, Ok(true));
        assert_eq!(events, ["malloc 472", "free 472"]);

        // A refused buffer closes the descriptor, then frees the block.
        let (result, events) = record_host(Some(0), || {
            FileInput::open(&path).map(|input| input.is_some())
        });
        assert_eq!(result, Err(BadAlloc));
        assert_eq!(events, ["malloc 472", "!8192/1", "close", "free 472"]);

        // A directory opens for reading.
        let directory = string(env!("CARGO_TARGET_TMPDIR").as_bytes());
        assert!(FileInput::open(&directory).unwrap().is_some());
    }

    /// Each refill is one read of 8191 bytes; the bytes come back in order
    /// with no request; the end reads again on the next call.
    #[test]
    fn byte_iteration_refills() {
        let contents = pattern(20000);
        let path = scratch("refill", &contents);
        let mut input = FileInput::open(&byte_path(&path)).unwrap().unwrap();
        let mut cursor = 0;
        assert_eq!(input.seek_current().unwrap(), 0);
        let mut read = Vec::with_capacity(contents.len() + 10);
        let ((), events) = record(None, || {
            for index in 0..contents.len() {
                let byte = input.next_byte(&mut cursor).unwrap().unwrap();
                read.push(byte);
                let offset = input.seek_current().unwrap();
                let expected = (8191 * (index / 8191 + 1)).min(contents.len());
                assert_eq!(offset as usize, expected, "after byte {index}");
            }
        });
        assert!(events.is_empty(), "{events:?}");
        assert_eq!(read, contents);
        assert_eq!(cursor, 20000 - 2 * 8191);
        assert!(quiet(|| input.next_byte(&mut cursor)).unwrap().is_none());
        assert_eq!(cursor, 0);
        assert!(input.next_byte(&mut cursor).unwrap().is_none());

        // The file grows: the next call reads again.
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap();
        file.write_all(b"xy").unwrap();
        assert_eq!(input.next_byte(&mut cursor).unwrap(), Some(b'x'));
        assert_eq!(input.next_byte(&mut cursor).unwrap(), Some(b'y'));
        assert_eq!(input.next_byte(&mut cursor).unwrap(), None);
        std::fs::remove_file(path).unwrap();

        // Exactly one refill's worth, then the end.
        let contents = pattern(8191);
        let path = scratch("refill-exact", &contents);
        let mut input = FileInput::open(&byte_path(&path)).unwrap().unwrap();
        let mut cursor = 0;
        for &byte in &contents {
            assert_eq!(input.next_byte(&mut cursor).unwrap(), Some(byte));
        }
        assert_eq!(input.seek_current().unwrap(), 8191);
        assert_eq!(input.next_byte(&mut cursor).unwrap(), None);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn bulk_reads_and_seeks() {
        let contents = pattern(20000);
        let path = scratch("bulk", &contents);
        let mut input = FileInput::open(&byte_path(&path)).unwrap().unwrap();
        let ((), events) = record(None, || {
            assert_eq!(input.seek_end().unwrap(), 20000);
            assert_eq!(input.seek_position(0).unwrap(), 0);
            assert_eq!(input.seek_position(-1).unwrap(), -1);
            assert_eq!(input.seek_current().unwrap(), 0);
            assert_eq!(input.seek_position(19990).unwrap(), 19990);
            assert_eq!(input.seek_position(0).unwrap(), 0);
        });
        assert!(events.is_empty());

        // Small requests read directly, in order.
        let mut small = [0u8; 16];
        assert_eq!(quiet(|| input.getn(&mut small)).unwrap(), 16);
        assert_eq!(small[..], contents[..16]);
        assert_eq!(input.getn(&mut [0u8; 0]).unwrap(), 0);
        assert_eq!(input.seek_current().unwrap(), 16);
        let mut chunk = vec![MaybeUninit::<u8>::uninit(); 65536];
        let matches = quiet(|| input.getn_into(&mut chunk[..10]).unwrap() == &contents[16..26]);
        assert!(matches);

        // A large request fills what the file has.
        let extracted = input.getn_into(&mut chunk).unwrap();
        assert_eq!(extracted, &contents[26..]);
        assert!(input.getn_into(&mut chunk).unwrap().is_empty());
        assert_eq!(input.seek_position(0).unwrap(), 0);
        let mut whole = vec![0u8; 65536];
        assert_eq!(input.getn(&mut whole).unwrap(), 20000);
        assert_eq!(whole[..20000], contents[..]);
        assert_eq!(input.getn(&mut whole).unwrap(), 0);
        std::fs::remove_file(path).unwrap();
    }

    /// A bulk read keeps reading after a short read until the output is full
    /// or a read returns 0.
    #[test]
    fn bulk_reads_continue_after_short_reads() {
        for into in [false, true] {
            let mut ends = [0 as c_int; 2];
            {
                // SAFETY: pipe writes two descriptors into the array.
                let hoisted = unsafe { pipe(ends.as_mut_ptr()) };
                assert_eq!(hoisted, 0)
            };
            let path = string(format!("/proc/self/fd/{}", ends[0]).as_bytes());
            let mut input = FileInput::open(&path).unwrap().unwrap();
            // SAFETY: the read descriptor is owned here and closed once.
            drop(unsafe { <std::fs::File as std::os::fd::FromRawFd>::from_raw_fd(ends[0]) });
            {
                // SAFETY: five live bytes to the pipe's write end.
                let hoisted = unsafe { write(ends[1], b"abcde".as_ptr(), 5) };
                assert_eq!(hoisted, 5)
            };
            let writer = ends[1];
            let late = std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(50));
                {
                    // SAFETY: five live bytes to the pipe's write end.
                    let hoisted = unsafe { write(writer, b"fghij".as_ptr(), 5) };
                    assert_eq!(hoisted, 5)
                };
                // SAFETY: the write end is owned here and closed once.
                drop(unsafe { <std::fs::File as std::os::fd::FromRawFd>::from_raw_fd(writer) });
            });
            let mut output = [0u8; 16];
            let extracted = if into {
                let mut chunk = [MaybeUninit::<u8>::uninit(); 16];
                let bytes = input.getn_into(&mut chunk).unwrap();
                output[..bytes.len()].copy_from_slice(bytes);
                bytes.len()
            } else {
                input.getn(&mut output).unwrap() as usize
            };
            late.join().unwrap();
            assert_eq!(&output[..extracted], b"abcdefghij");
        }
    }

    #[test]
    fn read_errors_name_their_operation() {
        let directory = string(env!("CARGO_TARGET_TMPDIR").as_bytes());
        let mut input = FileInput::open(&directory).unwrap().unwrap();
        let mut cursor = 0;
        let (result, events) = record(None, || input.next_byte(&mut cursor));
        let failure = io(result.unwrap_err());
        assert_eq!(
            failure.what().to_bytes(),
            b"basic_filebuf::underflow error reading the file: Is a directory"
        );
        assert_eq!(failure.code, 21);
        assert!(matches!(failure.category, IoErrorCategory::Generic));
        assert_eq!(
            events,
            ["+61/1", "+121/1", "-61/1", "+88/8", "-121/1", "+88/8"]
        );

        for into in [false, true] {
            let mut input = FileInput::open(&directory).unwrap().unwrap();
            let (result, events) = record(None, || {
                if into {
                    let mut chunk = [MaybeUninit::<u8>::uninit(); 65536];
                    input
                        .getn_into(&mut chunk)
                        .map(|bytes| bytes.len() as isize)
                } else {
                    input.getn(&mut [0; 16])
                }
            });
            let failure = io(result.unwrap_err());
            assert_eq!(
                failure.what().to_bytes(),
                b"basic_filebuf::xsgetn error reading the file: Is a directory"
            );
            assert_eq!(failure.code, 21);
            assert_eq!(events, ["+61/1", "+85/8", "-61/1", "+85/8"]);
        }
    }
}
