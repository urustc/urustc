// SPDX-License-Identifier: Apache-2.0
//! Clean-room tests for the I/O and runtime group: error messages, shared
//! owners, decimal text, the diagnostic stream, the classic output stream,
//! the number formatters, floating-point input and buffered file output.
//! Every allocator request and release made on a test's thread is logged in
//! order, with failure injection by request index, and compared with the
//! sequences the specification gives.
use std::alloc::Layout;
use std::cell::{Cell, RefCell};
use std::io;
use std::sync::Mutex;
use urc_driver::compat::BadAlloc;
use urc_driver::compat::RuntimeError;
use urc_driver::compat::byte_string::{ByteString, StringError};
use urc_driver::compat::decimal;
use urc_driver::compat::file_output::FileOutput;
use urc_driver::compat::float_input::FloatInput;
use urc_driver::compat::host_metrics::{decimal_long, default_float};
use urc_driver::compat::output_stream::{ClassicOutputStream, OutputStream, OutputStreamBuffer};
use urc_driver::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};
use urc_driver::compat::shared::{InplaceShared, Shared};
use urc_driver::compat::stream::DiagnosticStream;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Event {
    /// A granted request: size, alignment.
    Request(usize, usize),
    /// A refused request: size, alignment.
    Refused(usize, usize),
    /// A release: size, alignment.
    Release(usize, usize),
    /// Whether the probed descriptor was still open at the release before.
    DescriptorOpen(bool),
}
use Event::*;

const LOG_EVENTS: usize = 512;

thread_local! {
    static WATCHING: Cell<bool> = const { Cell::new(false) };
    static SEEN: Cell<usize> = const { Cell::new(0) };
    static REFUSE: Cell<u128> = const { Cell::new(0) };
    static PROBE: Cell<i32> = const { Cell::new(-1) };
    static COUNT: Cell<usize> = const { Cell::new(0) };
    static EVENTS: RefCell<[Option<Event>; LOG_EVENTS]> =
        const { RefCell::new([None; LOG_EVENTS]) };
}

fn watching() -> bool {
    WATCHING.try_with(Cell::get).unwrap_or(false)
}

fn record(event: Event) {
    let at = COUNT.with(|count| {
        let at = count.get();
        count.set(at + 1);
        at
    });
    EVENTS.with(|events| {
        if let Some(slot) = events.borrow_mut().get_mut(at) {
            *slot = Some(event);
        }
    });
}

/// Whether `descriptor` is open in this process: its `/proc/self/fd` entry
/// exists. Called from the deallocation hook, so it must not allocate: the
/// path is formatted into a stack buffer, std converts a path this short
/// to a C string on the stack, and an OS error needs no allocation.
fn descriptor_open(descriptor: i32) -> bool {
    use std::io::Write;
    let mut name = [0u8; 32];
    let mut cursor = std::io::Cursor::new(&mut name[..]);
    write!(cursor, "/proc/self/fd/{descriptor}").unwrap();
    let length = cursor.position() as usize;
    let path = std::str::from_utf8(&name[..length]).unwrap();
    std::fs::symlink_metadata(path).is_ok()
}

struct Recorder;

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
        let refused = index < 128 && REFUSE.with(Cell::get) >> index & 1 != 0;
        if refused {
            record(Refused(layout.size(), layout.align()));
        }
        !refused
    }

    fn allocated(layout: Layout, pointer: *mut u8) {
        if watching() && !pointer.is_null() {
            record(Request(layout.size(), layout.align()));
        }
    }

    fn deallocate(_pointer: *mut u8, layout: Layout) {
        if !watching() {
            return;
        }
        record(Release(layout.size(), layout.align()));
        let probe = PROBE.with(Cell::get);
        if probe >= 0 {
            record(DescriptorOpen(descriptor_open(probe)));
        }
    }
}

#[global_allocator]
static ALLOCATOR: ProbeAllocator<Recorder> = ProbeAllocator::new();

/// Runs `body` with this thread's requests logged. Requests are numbered
/// from 0, refused ones included; those listed in `refuse` are refused.
fn watch<R>(refuse: &[usize], body: impl FnOnce() -> R) -> (R, Vec<Event>) {
    let mask = refuse.iter().fold(0u128, |mask, &index| mask | 1 << index);
    SEEN.set(0);
    COUNT.set(0);
    REFUSE.set(mask);
    WATCHING.set(true);
    let result = body();
    WATCHING.set(false);
    let count = COUNT.get().min(LOG_EVENTS);
    let events = EVENTS.with(|events| events.borrow()[..count].iter().flatten().copied().collect());
    (result, events)
}

fn quiet<R>(body: impl FnOnce() -> R) -> R {
    let (result, events) = watch(&[], body);
    assert_eq!(events, [], "expected no requests or releases");
    result
}

// ---------------------------------------------------------------- RuntimeError

#[test]
fn runtime_error_requests_exactly_25_plus_n_and_shares_the_block() {
    assert_eq!(std::mem::size_of::<RuntimeError>(), 8);
    // Includes lengths at and past 4040, where the C++ would round up.
    for n in [
        1, 2, 15, 16, 60, 4039, 4040, 4041, 8000, 8134, 8135, 9000, 12232,
    ] {
        let message: Vec<u8> = (0..n).map(|i| b'a' + (i % 26) as u8).collect();
        let (error, events) = watch(&[], || RuntimeError::new(&message).unwrap());
        assert_eq!(events, [Request(25 + n, 8)], "n = {n}");
        assert_eq!(error.what().to_bytes(), &message[..]);
        let (copies, events) = watch(&[], || (error.clone(), error.clone()));
        assert_eq!(events, []);
        assert_eq!(copies.0.what().to_bytes(), &message[..]);
        let (_, events) = watch(&[], || drop(error));
        assert_eq!(events, []);
        let (last, events) = watch(&[], || {
            drop(copies.0);
            copies.1
        });
        assert_eq!(events, []);
        assert_eq!(last.what().to_bytes(), &message[..]);
        let (_, events) = watch(&[], || drop(last));
        assert_eq!(events, [Release(25 + n, 8)]);
    }
}

#[test]
fn runtime_error_empty_message_makes_no_request() {
    let error = quiet(|| RuntimeError::new(b"").unwrap());
    assert_eq!(error.what().to_bytes(), b"");
    let copy = quiet(|| error.clone());
    quiet(|| {
        drop(error);
        drop(copy);
    });
}

#[test]
fn runtime_error_what_stops_at_the_first_nul_and_failure_is_bad_alloc() {
    let (error, events) = watch(&[], || RuntimeError::new(b"ab\0cd").unwrap());
    assert_eq!(events, [Request(30, 8)]);
    assert_eq!(error.what().to_bytes(), b"ab");
    assert_eq!(format!("{error:?}"), "RuntimeError(\"ab\")");
    let (result, events) = watch(&[0], || RuntimeError::new(b"x"));
    assert!(matches!(result, Err(BadAlloc)));
    assert_eq!(events, [Refused(26, 8)]);
}

// ---------------------------------------------------------------- Shared owners

/// A 40-byte value that owns one 4-byte allocation.
struct Payload {
    owned: Option<Box<u32>>,
    words: [u64; 4],
}

fn payload(value: u32) -> Result<Payload, BadAlloc> {
    Ok(Payload {
        owned: Some(Box::new(value)),
        words: [u64::from(value); 4],
    })
}

#[test]
fn shared_requests_object_then_control_and_releases_in_that_order() {
    assert_eq!(std::mem::size_of::<Payload>(), 40);
    assert_eq!(std::mem::size_of::<Shared<Payload>>(), 16);
    let (shared, events) = watch(&[], || Shared::try_new_with(|| payload(7)).unwrap());
    assert_eq!(events, [Request(40, 8), Request(4, 4), Request(24, 8)]);
    let mut shared = shared;
    assert!(!shared.is_null());
    assert_eq!(shared.get().unwrap().words, [7; 4]);
    assert!(shared.get_mut().is_some());
    let mut second = quiet(|| shared.clone());
    assert!(second.get_mut().is_none());
    assert!(shared.get_mut().is_none());
    assert_eq!(second.as_ptr(), shared.as_ptr());
    quiet(|| second.reset());
    assert!(second.is_null() && second.as_ptr().is_null() && second.get().is_none());
    shared.get_mut().unwrap().words[0] = 9;
    assert_eq!(**shared.get().unwrap().owned.as_ref().unwrap(), 7);
    let (_, events) = watch(&[], || drop(shared));
    // The object's own release, its storage, then the control block.
    assert_eq!(events, [Release(4, 4), Release(40, 8), Release(24, 8)]);
}

#[test]
fn shared_failures_release_what_was_requested() {
    let ran = Cell::new(false);
    let (result, events) = watch(&[0], || {
        Shared::<Payload>::try_new_with(|| {
            ran.set(true);
            payload(1)
        })
    });
    assert!(result.is_err() && !ran.get());
    assert_eq!(events, [Refused(40, 8)]);

    let (result, events) = watch(&[], || Shared::<Payload>::try_new_with(|| Err(BadAlloc)));
    assert!(result.is_err());
    assert_eq!(events, [Request(40, 8), Release(40, 8)]);

    // The control request fails: the new object is dropped and released.
    let (result, events) = watch(&[2], || Shared::try_new_with(|| payload(2)));
    assert!(result.is_err());
    assert_eq!(
        events,
        [
            Request(40, 8),
            Request(4, 4),
            Refused(24, 8),
            Release(4, 4),
            Release(40, 8)
        ]
    );
}

#[test]
fn shared_default_is_empty_and_inert() {
    let mut empty = Shared::<Payload>::default();
    assert!(empty.is_null() && empty.as_ptr().is_null());
    assert!(empty.get().is_none() && empty.get_mut().is_none());
    let copy = quiet(|| empty.clone());
    quiet(|| {
        empty.reset();
        drop(copy);
        drop(empty);
    });
}

#[test]
fn inplace_shared_is_one_block_built_after_its_request() {
    assert_eq!(std::mem::size_of::<InplaceShared<Payload>>(), 8);
    assert_eq!(std::mem::size_of::<Option<InplaceShared<Payload>>>(), 8);
    let (shared, events) = watch(&[], || InplaceShared::try_new_with(|| payload(3)).unwrap());
    assert_eq!(events, [Request(56, 8), Request(4, 4)]);
    assert_eq!(shared.words, [3; 4]);
    let copy = quiet(|| shared.clone());
    assert!(std::ptr::eq(&*copy, &*shared));
    quiet(|| drop(copy));
    let (_, events) = watch(&[], || drop(shared));
    assert_eq!(events, [Release(4, 4), Release(56, 8)]);

    let (text, events) = watch(&[], || {
        InplaceShared::try_new_with(|| ByteString::from_bytes(b"0123456789abcdefg")).unwrap()
    });
    assert_eq!(events, [Request(48, 8), Request(18, 1)]);
    assert_eq!(text.as_bytes(), b"0123456789abcdefg");
    let (_, events) = watch(&[], || drop(text));
    assert_eq!(events, [Release(18, 1), Release(48, 8)]);
}

#[test]
fn inplace_shared_failures() {
    let ran = Cell::new(false);
    let (result, events) = watch(&[0], || {
        InplaceShared::<Payload>::try_new_with(|| {
            ran.set(true);
            payload(1)
        })
    });
    assert!(result.is_err() && !ran.get());
    assert_eq!(events, [Refused(56, 8)]);
    let (result, events) = watch(&[], || {
        InplaceShared::<Payload>::try_new_with(|| Err(BadAlloc))
    });
    assert!(result.is_err());
    assert_eq!(events, [Request(56, 8), Release(56, 8)]);
}

// ---------------------------------------------------------------- decimal text

fn expected_requests(length: usize) -> Vec<Event> {
    if length <= 15 {
        vec![]
    } else {
        vec![Request(31, 1)]
    }
}

fn interesting_unsigned() -> Vec<u64> {
    let mut values = vec![
        0,
        1,
        9,
        10,
        11,
        99,
        100,
        101,
        999,
        1000,
        u64::MAX,
        u64::MAX - 1,
    ];
    let mut power = 1u64;
    while let Some(next) = power.checked_mul(10) {
        values.extend([power - 1, power, power + 1, next / 2]);
        power = next;
    }
    values.extend([power - 1, power, power + 1]);
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    for _ in 0..2000 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        values.push(state >> (state % 64));
    }
    values
}

#[test]
fn decimal_text_and_requests() {
    for value in interesting_unsigned() {
        let expected = value.to_string();
        let (text, events) = watch(&[], || decimal::unsigned(value).unwrap());
        assert_eq!(text.as_bytes(), expected.as_bytes());
        assert_eq!(events, expected_requests(expected.len()), "{value}");
        drop(text);
        for signed in [value as i64, (value as i64).wrapping_neg()] {
            let expected = signed.to_string();
            let (text, events) = watch(&[], || decimal::signed(signed).unwrap());
            assert_eq!(text.as_bytes(), expected.as_bytes());
            assert_eq!(events, expected_requests(expected.len()), "{signed}");
        }
    }
    let minimum = decimal::signed(i64::MIN).unwrap();
    assert_eq!(minimum.as_bytes(), b"-9223372036854775808");
    assert_eq!(minimum.capacity(), 30);
    let (result, events) = watch(&[0], || decimal::unsigned(u64::MAX));
    assert!(matches!(result, Err(StringError::Allocation(_))));
    assert_eq!(events, [Refused(31, 1)]);
    let (result, _) = watch(&[0], || decimal::signed(-1_000_000_000_000_000));
    assert!(matches!(result, Err(StringError::Allocation(_))));
}

#[test]
fn decimal_long_matches_and_makes_no_request() {
    for value in interesting_unsigned() {
        for signed in [
            value as i64,
            (value as i64).wrapping_neg(),
            i64::MIN,
            i64::MAX,
        ] {
            let mut buffer = [0; 20];
            let expected = signed.to_string();
            let matched = quiet(|| decimal_long(signed, &mut buffer) == expected.as_bytes());
            assert!(matched, "{signed}");
        }
    }
}

#[test]
#[cfg_attr(miri, ignore)]
fn default_float_is_the_six_digit_general_format() {
    let cases: &[(f64, &str)] = &[
        (3.25, "3.25"),
        (1234567.0, "1.23457e+06"),
        (1e-7, "1e-07"),
        (f64::INFINITY, "inf"),
        (f64::NEG_INFINITY, "-inf"),
        (0.0, "0"),
        (-0.0, "-0"),
        (100000.0, "100000"),
        (999999.0, "999999"),
        (1e6, "1e+06"),
        (0.0001, "0.0001"),
        (0.00001, "1e-05"),
        (1.5, "1.5"),
        (-2.75, "-2.75"),
        (1.0 / 3.0, "0.333333"),
        (123.456789, "123.457"),
        (f64::MAX, "1.79769e+308"),
        (f64::MIN_POSITIVE, "2.22507e-308"),
        (5e-324, "4.94066e-324"),
        (-1.7976931348623157e308, "-1.79769e+308"),
    ];
    for &(value, expected) in cases {
        let mut buffer = [0; 64];
        let matched = quiet(|| default_float(value, &mut buffer) == expected.as_bytes());
        let mut again = [0; 64];
        assert!(
            matched,
            "{value:e} gave {:?}",
            std::str::from_utf8(default_float(value, &mut again))
        );
    }
    let mut buffer = [0; 64];
    let nan = default_float(f64::NAN, &mut buffer).to_vec();
    assert!(nan == b"nan" || nan == b"-nan");
    let mut buffer = [0; 64];
    assert_eq!(default_float(-f64::NAN, &mut buffer), b"-nan");
}

// ---------------------------------------------------------------- DiagnosticStream

#[test]
fn diagnostic_stream_growth_follows_the_string_buffer_rule() {
    let mut stream = quiet(DiagnosticStream::new);
    for _ in 0..15 {
        quiet(|| stream.insert(b"x"));
    }
    let (_, events) = watch(&[], || stream.insert(b"y"));
    assert_eq!(events, [Request(513, 1)]);
    for _ in 16..512 {
        quiet(|| stream.insert(b"z"));
    }
    let (_, events) = watch(&[], || stream.insert(b"w"));
    assert_eq!(events, [Request(1025, 1), Release(513, 1)]);
    for _ in 513..1024 {
        quiet(|| stream.insert(b"v"));
    }
    let (_, events) = watch(&[], || stream.insert(b"u"));
    assert_eq!(events, [Request(2049, 1), Release(1025, 1)]);
    let text = stream.str().unwrap();
    assert_eq!(text.len(), 1025);
    assert_eq!(&text.as_bytes()[..16], b"xxxxxxxxxxxxxxxy");
    assert_eq!(&text.as_bytes()[1023..], b"vu");

    let mut whole = DiagnosticStream::new();
    let bytes: Vec<u8> = (0..1100).map(|i| b'a' + (i % 26) as u8).collect();
    let (_, events) = watch(&[], || whole.insert(&bytes));
    assert_eq!(
        events,
        [
            Request(513, 1),
            Request(1025, 1),
            Release(513, 1),
            Request(2049, 1),
            Release(1025, 1)
        ]
    );
    assert_eq!(whole.str().unwrap().as_bytes(), &bytes[..]);
    let (_, events) = watch(&[], || drop(whole));
    assert_eq!(events, [Release(2049, 1)]);
}

#[test]
fn diagnostic_stream_copy_requests() {
    for (length, expected) in [
        (0, vec![]),
        (15, vec![]),
        (16, vec![Request(31, 1)]),
        (29, vec![Request(31, 1)]),
        (30, vec![Request(31, 1)]),
        (31, vec![Request(32, 1)]),
        (600, vec![Request(601, 1)]),
    ] {
        let mut stream = DiagnosticStream::new();
        stream.insert(&vec![b'q'; length]);
        let (copy, events) = watch(&[], || stream.str().unwrap());
        assert_eq!(events, expected, "length {length}");
        assert_eq!(copy.as_bytes(), &vec![b'q'; length][..]);
    }
}

#[test]
fn diagnostic_stream_numbers_and_failure() {
    let mut stream = DiagnosticStream::new();
    quiet(|| {
        stream.insert_size(0);
        stream.insert(b":");
        stream.insert_size(42);
        stream.insert(b":");
    });
    stream.insert_size(usize::MAX);
    assert_eq!(
        stream.str().unwrap().as_bytes(),
        format!("0:42:{}", usize::MAX).as_bytes()
    );

    // A refused growth makes the stream bad and keeps what was inserted.
    let mut failing = DiagnosticStream::new();
    let (_, events) = watch(&[0], || failing.insert(b"0123456789abcdefghij"));
    assert_eq!(events, [Refused(513, 1)]);
    quiet(|| {
        failing.insert(b"more");
        failing.insert_size(7);
    });
    let (text, events) = watch(&[], || failing.str().unwrap());
    assert_eq!(events, []);
    assert_eq!(text.as_bytes(), b"0123456789abcde");
}

// ---------------------------------------------------------------- ClassicOutputStream

#[derive(Debug, PartialEq, Eq)]
enum Call {
    Sputn(Vec<u8>),
    Sputc(u8),
    Pubsync,
}

/// A stream buffer that logs each call and answers as configured.
struct MockBuffer {
    calls: Vec<Call>,
    short_by: usize,
    sputn_error: bool,
    sputc_error: bool,
    sync_error: bool,
}

impl MockBuffer {
    fn new() -> Self {
        Self {
            calls: Vec::with_capacity(64),
            short_by: 0,
            sputn_error: false,
            sputc_error: false,
            sync_error: false,
        }
    }
}

impl OutputStreamBuffer for MockBuffer {
    fn sputn(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.calls.push(Call::Sputn(bytes.to_vec()));
        if self.sputn_error {
            Err(io::ErrorKind::Other.into())
        } else {
            Ok(bytes.len().saturating_sub(self.short_by))
        }
    }
    fn sputc(&mut self, byte: u8) -> io::Result<()> {
        self.calls.push(Call::Sputc(byte));
        if self.sputc_error {
            Err(io::ErrorKind::Other.into())
        } else {
            Ok(())
        }
    }
    fn pubsync(&mut self) -> io::Result<()> {
        self.calls.push(Call::Pubsync);
        if self.sync_error {
            Err(io::ErrorKind::Other.into())
        } else {
            Ok(())
        }
    }
}

#[test]
fn classic_output_stream_maps_each_operation_to_one_buffer_call() {
    let mut buffer = MockBuffer::new();
    {
        let mut out = ClassicOutputStream::new(&mut buffer);
        out.insert_bytes(b"line ");
        out.insert_size(1234);
        out.insert_char(b'\n');
        out.write(b"raw");
        out.insert_size(0);
        out.insert_size(usize::MAX);
        out.flush();
        out.unitbuf_sync();
        out.insert_bytes(b"");
        assert_eq!(out.rdstate(), 0);
        assert_eq!(OutputStream::rdstate(&out), 0);
    }
    assert_eq!(
        buffer.calls,
        [
            Call::Sputn(b"line ".to_vec()),
            Call::Sputn(b"1234".to_vec()),
            Call::Sputc(b'\n'),
            Call::Sputn(b"raw".to_vec()),
            Call::Sputn(b"0".to_vec()),
            Call::Sputn(usize::MAX.to_string().into_bytes()),
            Call::Pubsync,
            Call::Pubsync,
            Call::Sputn(vec![]),
        ]
    );
}

#[test]
fn classic_output_stream_state_rules() {
    // A short count is badbit; then every guarded operation only adds failbit.
    let mut buffer = MockBuffer::new();
    buffer.short_by = 1;
    {
        let mut out = ClassicOutputStream::new(&mut buffer);
        out.insert_bytes(b"ab");
        assert_eq!(out.rdstate(), 1);
        out.insert_bytes(b"cd");
        out.write(b"ef");
        out.insert_size(5);
        out.insert_char(b'g');
        out.flush();
        assert_eq!(out.rdstate(), 5);
        // The unit-buffer sync runs whatever the state.
        out.unitbuf_sync();
        out.clear();
        assert_eq!(out.rdstate(), 0);
    }
    assert_eq!(buffer.calls, [Call::Sputn(b"ab".to_vec()), Call::Pubsync]);

    fn state_after(
        configure: fn(&mut MockBuffer),
        operation: fn(&mut ClassicOutputStream<'_, MockBuffer>),
    ) -> u8 {
        let mut buffer = MockBuffer::new();
        configure(&mut buffer);
        let mut out = ClassicOutputStream::new(&mut buffer);
        operation(&mut out);
        out.rdstate()
    }
    assert_eq!(state_after(|b| b.sputn_error = true, |o| o.write(b"x")), 1);
    assert_eq!(
        state_after(|b| b.sputn_error = true, |o| o.insert_size(12)),
        1
    );
    assert_eq!(state_after(|b| b.short_by = 1, |o| o.insert_size(12)), 1);
    assert_eq!(
        state_after(|b| b.sputc_error = true, |o| o.insert_char(b'c')),
        1
    );
    assert_eq!(state_after(|b| b.sync_error = true, |o| o.flush()), 1);
    assert_eq!(
        state_after(|b| b.sync_error = true, |o| o.unitbuf_sync()),
        1
    );
    assert_eq!(state_after(|_| {}, |o| o.insert_bytes(b"ok")), 0);

    let mut buffer = MockBuffer::new();
    buffer.sync_error = true;
    {
        let mut out = ClassicOutputStream::with_state(&mut buffer, 4);
        assert_eq!(out.rdstate(), 4);
        out.insert_bytes(b"skipped");
        out.flush();
        assert_eq!(out.rdstate(), 4);
        out.unitbuf_sync();
        assert_eq!(out.rdstate(), 5);
    }
    assert_eq!(buffer.calls, [Call::Pubsync]);
}

/// Counts calls without storing anything.
#[derive(Default)]
struct CountingBuffer {
    bytes: usize,
    characters: usize,
    syncs: usize,
}

impl OutputStreamBuffer for CountingBuffer {
    fn sputn(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.bytes += bytes.len();
        Ok(bytes.len())
    }
    fn sputc(&mut self, _byte: u8) -> io::Result<()> {
        self.characters += 1;
        Ok(())
    }
    fn pubsync(&mut self) -> io::Result<()> {
        self.syncs += 1;
        Ok(())
    }
}

#[test]
fn classic_output_stream_makes_no_request() {
    let mut buffer = CountingBuffer::default();
    {
        let mut out = ClassicOutputStream::new(&mut buffer);
        quiet(|| {
            out.insert_size(987654321);
            out.insert_bytes(b"text");
            out.insert_char(b'.');
            out.flush();
            out.unitbuf_sync();
        });
    }
    assert_eq!((buffer.bytes, buffer.characters, buffer.syncs), (13, 1, 2));
}

// ---------------------------------------------------------------- FloatInput

fn extract_double(text: &[u8]) -> Option<f64> {
    FloatInput::new(text).unwrap().extract_double()
}

#[test]
#[cfg_attr(miri, ignore)]
fn float_input_accepts_text_as_specified() {
    assert_eq!(extract_double(b"  -0012.50e+3x"), Some(-12500.0));
    assert_eq!(extract_double(b"1e"), Some(0.0));
    assert_eq!(extract_double(b"."), Some(0.0));
    assert_eq!(extract_double(b"e5"), Some(0.0));
    assert_eq!(extract_double(b"1e.5"), Some(0.0));
    assert_eq!(extract_double(b"0x1p3"), Some(0.0));
    assert_eq!(extract_double(b"1e400"), Some(f64::MAX));
    assert_eq!(extract_double(b"-1e400"), Some(-f64::MAX));
    assert_eq!(extract_double(b""), None);
    assert_eq!(extract_double(b" \t\n\x0b\x0c\r"), None);
    assert_eq!(extract_double(b"\x0b3.5"), Some(3.5));
    assert_eq!(extract_double(b"+.5"), Some(0.5));
    assert_eq!(extract_double(b".e5"), Some(0.0));
    assert_eq!(extract_double(b"1.2.3"), Some(1.2));
    assert_eq!(extract_double(b"1e5e6"), Some(1e5));
    assert_eq!(extract_double(b"1E+2"), Some(100.0));
    assert_eq!(extract_double(b"1e+"), Some(0.0));
    assert_eq!(extract_double(b"1e-2"), Some(0.01));
    assert_eq!(extract_double(b"00e1"), Some(0.0));
    assert_eq!(extract_double(b"- 5"), Some(0.0));
    assert_eq!(extract_double(b"inf"), Some(0.0));
    assert_eq!(extract_double(b"nan"), Some(0.0));
    assert_eq!(extract_double(b"1e-400"), Some(0.0));
    assert_eq!(extract_double(b"4.9e-324"), Some(5e-324));
    let negative_zero = extract_double(b"-0").unwrap();
    assert!(negative_zero == 0.0 && negative_zero.is_sign_negative());
    let positive_zero = extract_double(b"junk").unwrap();
    assert!(positive_zero == 0.0 && positive_zero.is_sign_positive());

    let float = |text: &[u8]| FloatInput::new(text).unwrap().extract_float();
    assert_eq!(float(b"1e39"), Some(f32::MAX));
    assert_eq!(float(b"-1e39"), Some(-f32::MAX));
    assert_eq!(float(b"3.25"), Some(3.25));
    assert_eq!(float(b"1e-50"), Some(0.0));
    assert_eq!(float(b"x"), Some(0.0));
    assert_eq!(float(b"   "), None);

    let long = |text: &[u8]| {
        FloatInput::new(text)
            .unwrap()
            .extract_long_double()
            .map(|value| value.words())
    };
    assert_eq!(long(b"1e5000"), Some((u64::MAX, 0x7ffe)));
    assert_eq!(long(b"-1e5000"), Some((u64::MAX, 0xfffe)));
    assert_eq!(long(b"2.5"), Some((0xa000_0000_0000_0000, 0x4000)));
    assert_eq!(long(b"-1"), Some((1 << 63, 0xbfff)));
    assert_eq!(long(b"1e"), Some((0, 0)));
    assert_eq!(long(b""), None);
}

/// The specification's rule, built independently: the scratch text of
/// spec2 13.2 (zero run collapsed, exponent mark lowercased), converted by
/// the C library, zero unless it consumes the whole scratch, and the largest
/// finite value on overflow.
fn reference_scratch(input: &[u8]) -> Option<Vec<u8>> {
    let start = input.iter().position(|b| !b" \t\n\x0b\x0c\r".contains(b))?;
    let mut rest = &input[start..];
    let mut out = Vec::new();
    if let [sign @ (b'+' | b'-'), tail @ ..] = rest {
        out.push(*sign);
        rest = tail;
    }
    let (mut mantissa, mut point, mut exponent) = (false, false, false);
    if let [b'0', ..] = rest {
        out.push(b'0');
        mantissa = true;
        while let [b'0', tail @ ..] = rest {
            rest = tail;
        }
    }
    while let [byte, tail @ ..] = rest {
        match *byte {
            digit @ b'0'..=b'9' => {
                out.push(digit);
                mantissa = true;
                rest = tail;
            }
            b'.' if !point && !exponent => {
                out.push(b'.');
                point = true;
                rest = tail;
            }
            b'e' | b'E' if !exponent && mantissa => {
                out.push(b'e');
                exponent = true;
                rest = tail;
                match rest {
                    [] => break,
                    [sign @ (b'+' | b'-'), tail @ ..] => {
                        out.push(*sign);
                        rest = tail;
                    }
                    _ => {}
                }
            }
            _ => break,
        }
    }
    Some(out)
}

#[test]
#[cfg_attr(miri, ignore)]
fn float_input_matches_the_c_library_on_generated_text() {
    use urc_driver::compat::long_double::{scan_double_value, scan_float_value};
    let alphabet = b"0000123456789..eE+- x";
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut cases: Vec<Vec<u8>> = vec![
        b"1e999999999999999999999".to_vec(),
        b"-1e-999999999999999999".to_vec(),
        b"0.000000000000000000000000000000000000000000001e-300".to_vec(),
        b"179769313486231580793728971405303415079934132710037826936173778980444968292764750946649017977587207096330286416692887910946555547851940402630657488671505820681908902000708383676273854845817711531764475730270069855571366959622842914819860834936475292719074168444365510704342711559699508093042880177904174497791.9999999999".to_vec(),
        b"2.4703282292062327208828439643411068618252990130716238221279284125033775363510437593264991818081799618989828234772285886546332835517796989819938739800539093906315035659515570226392290858392449105184435931802849936536152500319370457678249219365623669863658480757001585769269903706311928279558551332927834338409351978015531246597263579574622766465272827220056374006485499977096599470454020828166226237857393450736339007967761930577506740176324673600968951340535537458516661134223766678604162159680461914467291840300530057530849048765391711386591646239524912623653881879636239373280423891018672348497668235089863388587925628302755995657524455507255189313690836254779186948667994968324049705821028513185451396213837722826145437693412532098591327667236328125e-324".to_vec(),
    ];
    for _ in 0..20000 {
        let length = (next() % 14) as usize;
        cases.push(
            (0..length)
                .map(|_| alphabet[(next() % alphabet.len() as u64) as usize])
                .collect(),
        );
    }
    for case in &cases {
        let expected = reference_scratch(case).map(|scratch| {
            let text = std::ffi::CString::new(scratch.clone()).unwrap();
            let (double, consumed) = scan_double_value(&text);
            let (float, float_consumed) = scan_float_value(&text);
            let double = if consumed == 0 || consumed != scratch.len() {
                0.0
            } else if double.is_infinite() {
                f64::MAX.copysign(double)
            } else {
                double
            };
            let float = if float_consumed == 0 || float_consumed != scratch.len() {
                0.0
            } else if float.is_infinite() {
                f32::MAX.copysign(float)
            } else {
                float
            };
            (double.to_bits(), float.to_bits())
        });
        let mut input = FloatInput::new(case).unwrap();
        let double = input.extract_double().map(f64::to_bits);
        let float = input.extract_float().map(f32::to_bits);
        assert_eq!(
            double.zip(float),
            expected,
            "{:?}",
            String::from_utf8_lossy(case)
        );
    }
}

#[test]
#[cfg_attr(miri, ignore)]
fn float_input_requests() {
    let (input, events) = watch(&[], || FloatInput::new(b"123456789012345").unwrap());
    assert_eq!(events, []);
    let mut input = input;
    // Float and double parse the accepted text in place: no request.
    let value = quiet(|| input.extract_double());
    assert_eq!(value, Some(123456789012345.0));
    assert_eq!(quiet(|| input.extract_float()), Some(123456789012345.0));
    // Long double makes one terminated copy of the accepted text.
    let (value, events) = watch(&[], || input.extract_long_double());
    assert!(value.is_some());
    assert_eq!(events, []);

    let (input, events) = watch(&[], || FloatInput::new(b"1234567890123456").unwrap());
    assert_eq!(events, [Request(17, 1)]);
    let mut input = input;
    let (_, events) = watch(&[], || input.extract_long_double());
    assert_eq!(events, [Request(17, 1), Release(17, 1)]);
    let (value, events) = watch(&[0], || input.extract_long_double());
    assert!(value.is_none());
    assert_eq!(events, [Refused(17, 1)]);
    let (_, events) = watch(&[], || drop(input));
    assert_eq!(events, [Release(17, 1)]);

    // White space only: the extraction does not run and requests nothing.
    let mut blank = FloatInput::new(b"     ").unwrap();
    assert_eq!(quiet(|| blank.extract_float()), None);
    assert!(quiet(|| blank.extract_long_double()).is_none());

    // Long texts need no scratch either.
    let digits: Vec<u8> = std::iter::repeat_n(b'1', 70).collect();
    let mut long = FloatInput::new(&digits).unwrap();
    let value = quiet(|| long.extract_double());
    assert_eq!(
        value,
        Some(std::str::from_utf8(&digits).unwrap().parse().unwrap())
    );
    let zeros: Vec<u8> = std::iter::repeat_n(b'0', 80).chain(*b"25").collect();
    let mut zeros = FloatInput::new(&zeros).unwrap();
    assert_eq!(quiet(|| zeros.extract_double()), Some(25.0));
    let (value, events) = watch(&[], || zeros.extract_long_double());
    assert_eq!(
        value.map(|value| value.words()),
        Some((0xc800_0000_0000_0000, 0x4003))
    );
    assert_eq!(events, [Request(83, 1), Release(83, 1)]);
}

// ---------------------------------------------------------------- FileOutput

/// File-output tests share descriptor numbers, so they run one at a time.
static FILES: Mutex<()> = Mutex::new(());

fn scratch_path(name: &str) -> std::path::PathBuf {
    let directory = std::env::temp_dir().join(format!("cleanroom-io-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    directory.join(name)
}

fn byte_path(path: &std::path::Path) -> ByteString {
    use std::os::unix::ffi::OsStrExt;
    ByteString::from_bytes(path.as_os_str().as_bytes()).unwrap()
}

fn contents(path: &std::path::Path) -> Vec<u8> {
    std::fs::read(path).unwrap()
}

/// The lowest free descriptor, which the next open will get.
fn next_descriptor() -> i32 {
    use std::os::fd::AsRawFd;
    std::fs::File::open("/dev/null").unwrap().as_raw_fd()
}

fn pattern(length: usize, seed: u8) -> Vec<u8> {
    (0..length).map(|i| seed.wrapping_add(i as u8)).collect()
}

#[test]
#[cfg_attr(miri, ignore)]
fn file_output_open_and_not_open() {
    let _serial = FILES.lock().unwrap();
    let missing = byte_path(&scratch_path("no-such-directory").join("file"));
    let (file, events) = watch(&[], || FileOutput::open(&missing).unwrap());
    assert_eq!(events, []);
    let mut file = file;
    assert!(!file.is_open());
    quiet(|| {
        assert_eq!(file.sputn(b"abc").unwrap(), 0);
        assert!(file.sputc(b'a').is_err());
        assert!(file.pubsync().is_ok());
    });
    assert!(!quiet(|| file.close()));

    // The path stops at its first NUL.
    let path = scratch_path("prefix");
    let mut bytes = byte_path(&path);
    bytes.append(b"\0ignored").unwrap();
    let (file, events) = watch(&[], || FileOutput::open(&bytes).unwrap());
    assert_eq!(events, [Request(8192, 1)]);
    assert!(file.is_open());
    assert!(file.close());
    assert_eq!(contents(&path), b"");
}

#[test]
#[cfg_attr(miri, ignore)]
fn file_output_buffer_failure_closes_the_descriptor() {
    let _serial = FILES.lock().unwrap();
    let path = scratch_path("refused");
    std::fs::write(&path, b"old").unwrap();
    let name = byte_path(&path);
    let descriptor = next_descriptor();
    let (result, events) = watch(&[0], || FileOutput::open(&name));
    assert!(matches!(result, Err(BadAlloc)));
    assert_eq!(events, [Refused(8192, 1)]);
    assert!(!descriptor_open(descriptor));
    assert_eq!(next_descriptor(), descriptor);
    // The file was created (here: truncated) before the buffer request.
    assert_eq!(contents(&path), b"");
}

#[test]
#[cfg_attr(miri, ignore)]
fn file_output_bulk_writes_at_the_append_limit() {
    let _serial = FILES.lock().unwrap();
    for (pending, size, direct) in [
        (0, 8190, false),
        (0, 8191, true),
        (0, 8192, true),
        (100, 8090, false),
        (100, 8091, true),
        (100, 8092, true),
        (0, 0, false),
        (8190, 0, false),
        (8190, 1, true),
    ] {
        let path = scratch_path("bulk");
        let mut file = FileOutput::open(&byte_path(&path)).unwrap();
        let first = pattern(pending, 1);
        assert_eq!(file.sputn(&first).unwrap(), pending);
        assert_eq!(contents(&path), b"", "pending {pending}");
        let second = pattern(size, 7);
        assert_eq!(quiet(|| file.sputn(&second).unwrap()), size);
        let mut expected = first.clone();
        expected.extend_from_slice(&second);
        if direct {
            assert_eq!(contents(&path), expected, "pending {pending} size {size}");
        } else {
            assert_eq!(contents(&path), b"", "pending {pending} size {size}");
        }
        assert!(file.close());
        assert_eq!(contents(&path), expected);
    }
}

#[test]
#[cfg_attr(miri, ignore)]
fn file_output_characters_fill_the_whole_buffer() {
    let _serial = FILES.lock().unwrap();
    let path = scratch_path("characters");
    let mut file = FileOutput::open(&byte_path(&path)).unwrap();
    let bytes = pattern(8192 * 2 + 5, 3);
    quiet(|| {
        for &byte in &bytes[..8191] {
            file.sputc(byte).unwrap();
        }
    });
    assert_eq!(contents(&path), b"");
    // The 8192nd character fills the last place and flushes the buffer.
    file.sputc(bytes[8191]).unwrap();
    assert_eq!(contents(&path), &bytes[..8192]);
    for &byte in &bytes[8192..] {
        file.sputc(byte).unwrap();
    }
    assert_eq!(contents(&path), &bytes[..8192 * 2]);
    file.pubsync().unwrap();
    assert_eq!(contents(&path), bytes);
    // An empty flush makes no system call and succeeds.
    file.pubsync().unwrap();

    // An empty bulk write with 8191 pending bytes writes them directly.
    let mut file = FileOutput::open(&byte_path(&path)).unwrap();
    assert_eq!(file.sputn(&bytes[..8190]).unwrap(), 8190);
    file.sputc(bytes[8190]).unwrap();
    assert_eq!(contents(&path), b"");
    assert_eq!(file.sputn(b"").unwrap(), 0);
    assert_eq!(contents(&path), &bytes[..8191]);
    drop(file);
    assert_eq!(contents(&path), &bytes[..8191]);
}

#[test]
#[cfg_attr(miri, ignore)]
fn file_output_releases_the_buffer_before_closing() {
    let _serial = FILES.lock().unwrap();
    let path = scratch_path("order");
    for explicit in [true, false] {
        let descriptor = next_descriptor();
        let mut file = FileOutput::open(&byte_path(&path)).unwrap();
        assert!(descriptor_open(descriptor));
        file.sputn(b"pending").unwrap();
        PROBE.set(descriptor);
        let (closed, events) = watch(&[], || {
            if explicit {
                file.close()
            } else {
                drop(file);
                true
            }
        });
        PROBE.set(-1);
        assert!(closed);
        assert_eq!(events, [Release(8192, 1), DescriptorOpen(true)]);
        assert!(!descriptor_open(descriptor));
        assert_eq!(contents(&path), b"pending");
    }
}

#[test]
#[cfg_attr(miri, ignore)]
fn file_output_write_failure_keeps_the_pending_bytes() {
    let _serial = FILES.lock().unwrap();
    let full = ByteString::from_bytes(b"/dev/full").unwrap();
    let mut file = FileOutput::open(&full).unwrap();
    assert!(file.is_open());
    assert_eq!(file.sputn(b"abc").unwrap(), 3);
    assert!(file.pubsync().is_err());
    // Nothing was written: the direct arm reports no new bytes.
    assert_eq!(file.sputn(&pattern(9000, 0)).unwrap(), 0);
    for _ in 3..8191 {
        file.sputc(b'x').unwrap();
    }
    // Filling the last place flushes; the failure keeps all 8192 bytes.
    assert!(file.sputc(b'y').is_err());
    assert!(file.sputc(b'z').is_err());
    assert_eq!(file.sputn(b"").unwrap(), 0);
    assert!(!file.close());
}

/// A pipe whose write end refuses to block, so a large write is partial.
#[test]
#[cfg_attr(miri, ignore)]
fn file_output_partial_write_keeps_and_rewrites_the_pending_bytes() {
    use std::io::Read;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::OpenOptionsExt;
    use urc_driver::compat::host_file::{make_fifo, set_nonblocking, set_pipe_capacity};
    let _serial = FILES.lock().unwrap();
    let fifo = scratch_path("fifo");
    let _ = std::fs::remove_file(&fifo);
    let name = std::ffi::CString::new(fifo.as_os_str().as_bytes()).unwrap();
    make_fifo(&name, 0o600).unwrap();
    // The reader opens first, without blocking, so the writer's open succeeds.
    let mut reader = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(0o4000)
        .open(&fifo)
        .unwrap();
    let mut file = FileOutput::open(&byte_path(&fifo)).unwrap();
    // The file's write end: a small pipe, and writes that do not block.
    let capacity = {
        let descriptor = file.descriptor().unwrap();
        let capacity = set_pipe_capacity(descriptor, 4096).unwrap();
        set_nonblocking(descriptor, true).unwrap();
        capacity
    };
    assert!(capacity >= 4096);
    let pending = pattern(100, 50);
    file.sputn(&pending).unwrap();
    let bulk = pattern(capacity * 4, 9);
    let reported = file.sputn(&bulk).unwrap();
    assert_eq!(reported, capacity - pending.len());
    let mut drained = vec![0u8; capacity * 8];
    let mut drain = || -> Vec<u8> {
        // The read end does not block: an empty pipe reads as nothing.
        let count = reader.read(&mut drained).unwrap_or(0);
        drained[..count].to_vec()
    };
    let first = drain();
    assert_eq!(first.len(), capacity);
    assert_eq!(&first[..100], &pending[..]);
    assert_eq!(&first[100..], &bulk[..capacity - 100]);
    // The pending bytes were kept, so a flush writes them again.
    file.pubsync().unwrap();
    assert_eq!(drain(), pending);
    assert!(file.close());
    drop(reader);
}
