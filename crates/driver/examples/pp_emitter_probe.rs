//! Validation only: production emitter, virtual callbacks and ostream operations.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_imports
)]
use compat::BadAlloc;
use compat::byte_string::{ByteString, StringError};
use compat::output_stream::{ClassicOutputStream, OutputStream, OutputStreamBuffer};
use std::alloc::Layout;
use std::io::{self, Read};
use std::ptr;
use std::sync::atomic::{AtomicIsize, Ordering};
use urc_driver::DebugPPTokenStream_h::DebugPPTokenStream;
use urc_driver::IPPTokenStream_h::IPPTokenStream;
use urc_driver::compat;
use urc_driver::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};
use urc_driver::pp_lexer_h::PPLexerOptions;
use urc_driver::pp_token_emitter_h::{EmitPPTokens, EmitPPTokens_options};
use urc_driver::source_buffer_h::*;
static FAIL_AFTER: AtomicIsize = AtomicIsize::new(-1);
struct ProbePolicy;
impl AllocationPolicy for ProbePolicy {
    fn allocate(_layout: Layout) -> bool {
        let n = FAIL_AFTER.load(Ordering::SeqCst);
        if n == 0 {
            FAIL_AFTER.store(-1, Ordering::SeqCst);
            return false;
        }
        if n > 0 {
            FAIL_AFTER.fetch_sub(1, Ordering::SeqCst);
        }
        true
    }
}
#[global_allocator]
static ALLOCATOR: ProbeAllocator<ProbePolicy> = ProbeAllocator::new();
fn unhex(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".into();
    }
    use std::fmt::Write;
    let mut out = String::new();
    for byte in bytes {
        write!(out, "{byte:02x}").unwrap();
    }
    out
}
fn number(out: &mut Vec<u8>, n: usize) {
    out.extend_from_slice(&(n as u64).to_le_bytes());
}
struct Trace {
    bytes: Vec<u8>,
    count: i32,
    stop: i32,
    first: *const ByteString,
}
impl Trace {
    fn new(stop: i32) -> Self {
        Self {
            bytes: Vec::with_capacity(1024 * 1024),
            count: 0,
            stop,
            first: ptr::null(),
        }
    }
    fn event(&mut self, id: u8) -> Result<(), SourceFailure> {
        self.bytes.push(id);
        let count = self.count;
        self.count += 1;
        if count == self.stop {
            return Err(SourceFailure::Allocation(BadAlloc));
        }
        Ok(())
    }
    fn data(&mut self, id: u8, s: &ByteString) -> Result<(), SourceFailure> {
        self.event(id)?;
        if self.first.is_null() {
            self.first = s;
        }
        number(&mut self.bytes, s.len());
        number(&mut self.bytes, s.capacity());
        self.bytes.push(ptr::eq(self.first, s) as u8);
        self.bytes.extend_from_slice(s.as_bytes());
        Ok(())
    }
}
struct LineTrace(Trace);
struct LocationTrace(Trace);
macro_rules! events {
    () => {
        fn set_source_line(&mut self, line: usize) -> Result<(), SourceFailure> {
            self.0.event(20)?;
            number(&mut self.0.bytes, line);
            Ok(())
        }
        fn emit_whitespace_sequence(&mut self) -> Result<(), SourceFailure> {
            self.0.event(0)
        }
        fn emit_new_line(&mut self) -> Result<(), SourceFailure> {
            self.0.event(1)
        }
        fn emit_header_name(&mut self, s: &ByteString) -> Result<(), SourceFailure> {
            self.0.data(2, s)
        }
        fn emit_identifier(&mut self, s: &ByteString) -> Result<(), SourceFailure> {
            self.0.data(3, s)
        }
        fn emit_pp_number(&mut self, s: &ByteString) -> Result<(), SourceFailure> {
            self.0.data(4, s)
        }
        fn emit_character_literal(&mut self, s: &ByteString) -> Result<(), SourceFailure> {
            self.0.data(5, s)
        }
        fn emit_user_defined_character_literal(
            &mut self,
            s: &ByteString,
        ) -> Result<(), SourceFailure> {
            self.0.data(6, s)
        }
        fn emit_string_literal(&mut self, s: &ByteString) -> Result<(), SourceFailure> {
            self.0.data(7, s)
        }
        fn emit_user_defined_string_literal(
            &mut self,
            s: &ByteString,
        ) -> Result<(), SourceFailure> {
            self.0.data(8, s)
        }
        fn emit_preprocessing_op_or_punc(&mut self, s: &ByteString) -> Result<(), SourceFailure> {
            self.0.data(9, s)
        }
        fn emit_non_whitespace_char(&mut self, s: &ByteString) -> Result<(), SourceFailure> {
            self.0.data(10, s)
        }
        fn emit_eof(&mut self) -> Result<(), SourceFailure> {
            self.0.event(11)
        }
    };
}
impl IPPTokenStream for LineTrace {
    events!();
}
impl IPPTokenStream for LocationTrace {
    fn set_source_location(&mut self, line: usize, column: usize) -> Result<(), SourceFailure> {
        self.0.event(21)?;
        number(&mut self.0.bytes, line);
        number(&mut self.0.bytes, column);
        Ok(())
    }
    events!();
}
fn error(result: Result<(), SourceFailure>, offset: &mut u32, message: &mut Vec<u8>) -> u8 {
    match result.map_err(SourceFailure::into_kind) {
        Ok(()) => 0,
        Err(SourceFailureKind::Lexical(e)) => {
            FAIL_AFTER.store(-1, Ordering::SeqCst);
            *offset = e.offset();
            message.extend_from_slice(e.runtime_error.what().to_bytes());
            1
        }
        Err(SourceFailureKind::Allocation(_))
        | Err(SourceFailureKind::String(StringError::Allocation(_))) => 2,
        Err(e) => panic!("unexpected {e:?}"),
    }
}
fn emit(location: i32, fail: isize, stop: i32, input: &[u8]) {
    let source = SourceBuffer::new(ByteString::from_bytes(input).unwrap()).unwrap();
    let mut line = LineTrace(Trace::new(stop));
    let mut loc = LocationTrace(Trace::new(stop));
    let (mut offset, mut message) = (0, Vec::new());
    let options = PPLexerOptions {
        c_source: (location >> 1) & 128 != 0,
        digit_separators: (location >> 1) & 256 != 0,
        cxx_edition: if (location >> 1) & 512 != 0 { 20 } else { 11 },
        gnu_escapes: (location >> 1) & 1024 != 0,
        keyword_macros: (location >> 1) & 2048 != 0,
        conditional_escapes: (location >> 1) & 4096 != 0,
        dollar_identifiers: (location >> 1) & 8192 != 0,
        binary_exponents: (location >> 1) & 8 != 0,
        legacy_comment_bytes: (location >> 1) & 16 != 0,
        lone_quotes: (location >> 1) & 32 != 0,
        crlf_splices: (location >> 1) & 64 != 0,
        token_text: (location >> 1) & 4 != 0,
        header_names_on_request: (location >> 1) & 2 != 0,
        ..PPLexerOptions::default()
    };
    FAIL_AFTER.store(fail, Ordering::SeqCst);
    let output: &mut dyn IPPTokenStream = if location & 1 != 0 {
        &mut loc
    } else {
        &mut line
    };
    let result = if location < 2 {
        EmitPPTokens(&source, output)
    } else {
        EmitPPTokens_options(&source, output, &options)
    };
    let status = error(result, &mut offset, &mut message);
    let remaining = FAIL_AFTER.swap(-1, Ordering::SeqCst);
    let trace = if location & 1 != 0 { &loc.0 } else { &line.0 };
    println!(
        "E {status} {offset} {remaining} {} {} {}",
        trace.count,
        hex(&trace.bytes),
        hex(&message)
    );
}
struct Buffer {
    bytes: Vec<u8>,
    calls: Vec<u8>,
    limit: usize,
    error: i32,
    count: i32,
}
impl Buffer {
    fn new(limit: usize, error: i32) -> Self {
        Self {
            bytes: Vec::with_capacity(1024 * 1024),
            calls: Vec::with_capacity(1024 * 1024),
            limit,
            error,
            count: 0,
        }
    }
}
impl OutputStreamBuffer for Buffer {
    fn sputn(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.calls.push(0);
        number(&mut self.calls, bytes.len());
        let count = self.count;
        self.count += 1;
        if count == self.error {
            return Err(io::ErrorKind::Other.into());
        }
        let take = bytes.len().min(self.limit - self.bytes.len());
        self.bytes.extend_from_slice(&bytes[..take]);
        Ok(take)
    }
    fn sputc(&mut self, byte: u8) -> io::Result<()> {
        self.calls.push(1);
        number(&mut self.calls, 1);
        let count = self.count;
        self.count += 1;
        if count == self.error || self.bytes.len() == self.limit {
            return Err(io::ErrorKind::Other.into());
        }
        self.bytes.push(byte);
        Ok(())
    }
}
fn debug(kind: i32, limit: usize, err: i32, text: &[u8]) {
    let text = ByteString::from_bytes(text).unwrap();
    let mut buffer = Buffer::new(limit, err);
    let state;
    {
        let mut cout = ClassicOutputStream::new(&mut buffer);
        let mut concrete = DebugPPTokenStream::new(&mut cout);
        let stream: &mut dyn IPPTokenStream = &mut concrete;
        stream.set_source_location(9, 17).unwrap();
        for _ in 0..2 {
            match kind {
                0 => stream.emit_whitespace_sequence(),
                1 => stream.emit_new_line(),
                2 => stream.emit_header_name(&text),
                3 => stream.emit_identifier(&text),
                4 => stream.emit_pp_number(&text),
                5 => stream.emit_character_literal(&text),
                6 => stream.emit_user_defined_character_literal(&text),
                7 => stream.emit_string_literal(&text),
                8 => stream.emit_user_defined_string_literal(&text),
                9 => stream.emit_preprocessing_op_or_punc(&text),
                10 => stream.emit_non_whitespace_char(&text),
                11 => stream.emit_eof(),
                _ => Ok(()),
            }
            .unwrap();
        }
        drop(concrete);
        state = cout.rdstate();
    }
    println!(
        "D {state} {} {} {}",
        buffer.count,
        hex(&buffer.calls),
        hex(&buffer.bytes)
    );
}
fn debug_emit(fail: isize, limit: usize, err: i32, input: &[u8]) {
    let source = SourceBuffer::new(ByteString::from_bytes(input).unwrap()).unwrap();
    let mut buffer = Buffer::new(limit, err);
    let mut cout = ClassicOutputStream::new(&mut buffer);
    let mut concrete = DebugPPTokenStream::new(&mut cout);
    let (mut offset, mut message) = (0, Vec::new());
    FAIL_AFTER.store(fail, Ordering::SeqCst);
    let result =
        EmitPPTokens(&source, &mut concrete).and_then(|()| EmitPPTokens(&source, &mut concrete));
    let status = error(result, &mut offset, &mut message);
    let remaining = FAIL_AFTER.swap(-1, Ordering::SeqCst);
    drop(concrete);
    let state = cout.rdstate();
    println!(
        "G {status} {offset} {remaining} {state} {} {} {} {}",
        buffer.count,
        hex(&buffer.calls),
        hex(&buffer.bytes),
        hex(&message)
    );
}
fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    for line in input.lines() {
        let a: Vec<_> = line.split_whitespace().collect();
        let bytes = unhex(a[4]);
        match a[0] {
            "E" => emit(
                a[1].parse().unwrap(),
                a[2].parse().unwrap(),
                a[3].parse().unwrap(),
                &bytes,
            ),
            "D" => debug(
                a[1].parse().unwrap(),
                a[2].parse().unwrap(),
                a[3].parse().unwrap(),
                &bytes,
            ),
            "G" => debug_emit(
                a[1].parse().unwrap(),
                a[2].parse().unwrap(),
                a[3].parse().unwrap(),
                &bytes,
            ),
            _ => panic!("unknown command"),
        }
    }
}
