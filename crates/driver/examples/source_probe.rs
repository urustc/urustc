//! Validation only: differential observations, never used by candidate tools.
use std::alloc::Layout;
use std::io::{self, Read};
use std::sync::atomic::{AtomicIsize, Ordering};
use urc_driver::compat::byte_string::ByteString;
use urc_driver::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};
use urc_driver::compat::stream::InputStreamBuffer;
use urc_driver::source_buffer_h::*;
use urc_driver::translation_reader_h::*;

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

const SEED: u64 = 14695981039346656037;
fn mix(mut h: u64, mut value: u64) -> u64 {
    for _ in 0..8 {
        h = (h ^ (value & 255)).wrapping_mul(1099511628211);
        value >>= 8;
    }
    h
}
fn text_hash(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(mix(SEED, bytes.len() as u64), |h, &v| mix(h, v as u64))
}
fn source_hash(b: &SourceBuffer) -> u64 {
    let h = mix(
        text_hash(&b.data()[..b.size() as usize]),
        b.begin_offset() as u64,
    );
    mix(h, b.data()[b.size() as usize] as u64)
}
fn unhex(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
fn observe(mode: u8, bytes: &[u8]) {
    let token = mode & 1 != 0;
    let bytes = ByteString::from_bytes(bytes).unwrap();
    let b = if token {
        SourceBuffer::ForTokenText(bytes)
    } else {
        SourceBuffer::new(bytes)
    }
    .unwrap();
    let mut h = source_hash(&b);
    let mut cursor = SourceLineCursor::new(&b);
    for i in b.begin_offset()..=b.size() {
        for _ in 0..2 {
            let p = cursor.advance_to(i);
            h = mix(mix(h, p.line as u64), p.column as u64);
        }
    }
    for i in [0, 1, 2, 3, b.size() / 2, b.size(), b.size() + 1, u32::MAX] {
        let e = SourceError::new(i, b"bad\0ignored").unwrap();
        let formatted = FormatSourceError(&b, &e).unwrap();
        h = mix(h, e.offset() as u64);
        h = mix(h, text_hash(formatted.as_bytes()));
    }
    for translate in [false, true] {
        let r = TranslationReader::new(&b, translate, mode & 2 != 0, None);
        for raw in [false, true] {
            for reverse in [false, true] {
                for j in 0..=b.size() + 2 {
                    let i = if reverse { b.size() + 2 - j } else { j };
                    let demanded = if raw {
                        r.raw(i)
                    } else {
                        r.logical(i, mode & 4 != 0)
                    };
                    match demanded.map_err(SourceFailure::into_kind) {
                        Ok(x) => {
                            h = mix(
                                mix(mix(mix(h, 0), x.code_point as u32 as u64), x.begin as u64),
                                x.end as u64,
                            )
                        }
                        Err(SourceFailureKind::Lexical(e)) => {
                            h = mix(
                                mix(mix(h, 1), e.offset() as u64),
                                text_hash(e.runtime_error.what().to_bytes()),
                            )
                        }
                        Err(e) => panic!("unexpected failure: {e:?}"),
                    }
                }
            }
        }
    }
    println!("S {} {} {}", b.size(), b.begin_offset(), h);
}
struct Stream {
    bytes: Vec<u8>,
    pos: usize,
    chunk: usize,
    mode: u8,
    reads: u32,
    trace: u64,
}
impl Stream {
    fn new(mode: u8, n: usize, pos: usize, chunk: usize) -> Self {
        Self {
            bytes: (0..n)
                .map(|i| if i % 17 == 0 { b'\n' } else { i as u8 })
                .collect(),
            pos,
            chunk,
            mode,
            reads: 0,
            trace: SEED,
        }
    }
}
impl InputStreamBuffer for Stream {
    type Error = u8;
    fn seek_current(&mut self) -> Result<i64, u8> {
        self.trace = mix(mix(self.trace, 1), 0);
        if self.mode == 7 {
            return Err(7);
        }
        Ok(if self.mode == 1 || self.mode == 2 {
            -1
        } else {
            self.pos as i64
        })
    }
    fn seek_end(&mut self) -> Result<i64, u8> {
        self.trace = mix(mix(self.trace, 2), 0);
        if self.mode == 8 {
            return Err(8);
        }
        if self.mode == 1 || self.mode == 3 {
            return Ok(-1);
        }
        if self.mode == 5 {
            self.pos = 0;
            return Ok(0);
        }
        self.pos = self.bytes.len();
        Ok(self.pos as i64)
    }
    fn seek_position(&mut self, p: i64) -> Result<i64, u8> {
        self.trace = mix(mix(self.trace, 3), p as u64);
        if self.mode == 9 {
            return Err(9);
        }
        if self.mode == 4 {
            return Ok(-1);
        }
        self.pos = p as usize;
        Ok(p)
    }
    fn getn(&mut self, output: &mut [u8]) -> Result<isize, u8> {
        self.trace = mix(mix(self.trace, 4), output.len() as u64);
        self.reads += 1;
        if self.mode == 10 || (self.mode == 11 && self.reads == 2) {
            return Err(self.mode);
        }
        if self.mode == 6 && self.reads == 2 {
            return Ok(-2);
        }
        let count = output
            .len()
            .min(self.chunk)
            .min(self.bytes.len() - self.pos);
        output[..count].copy_from_slice(&self.bytes[self.pos..self.pos + count]);
        self.pos += count;
        self.trace = mix(self.trace, count as u64);
        Ok(count as isize)
    }
}
fn read_stream(mode: u8, n: usize, start: usize, chunk: usize, fail: isize) {
    let mut buffer = Stream::new(mode, n, start, chunk);
    FAIL_AFTER.store(fail, Ordering::SeqCst);
    let result = SourceBuffer::ReadFrom(&mut buffer);
    let remaining = FAIL_AFTER.swap(-1, Ordering::SeqCst);
    let (status, h) = match result.map_err(ReadSourceFailure::into_kind) {
        Ok(b) => (0, source_hash(&b)),
        Err(ReadSourceFailureKind::Stream(e)) => (10 + e, 0),
        Err(ReadSourceFailureKind::Source(e)) => match e.into_kind() {
            SourceFailureKind::InputOutput(e) => (3, text_hash(e.0.what().to_bytes())),
            SourceFailureKind::String(
                urc_driver::compat::byte_string::StringError::Allocation(_),
            )
            | SourceFailureKind::Allocation(_) => (2, 0),
            // Thrown again inside its owner for the panic text of the whole object.
            e => panic!(
                "unexpected: {:?}",
                ReadSourceFailureKind::<u8>::Source(SourceFailure::throw(e))
            ),
        },
    };
    println!(
        "I {status} {remaining} {h} {} {} {}",
        buffer.pos, buffer.reads, buffer.trace
    );
}
fn construct(token: bool, bytes: &[u8], fail: isize) {
    let bytes = ByteString::from_bytes(bytes).unwrap();
    FAIL_AFTER.store(fail, Ordering::SeqCst);
    let result = if token {
        SourceBuffer::ForTokenText(bytes)
    } else {
        SourceBuffer::new(bytes)
    };
    let remaining = FAIL_AFTER.swap(-1, Ordering::SeqCst);
    let (status, h) = match result {
        Ok(b) => (0, source_hash(&b)),
        Err(_) => (2, 0),
    };
    println!("C {status} {remaining} {h}");
}
fn decode(bytes: &[u8], offset: u32, translate: bool, raw: bool, fail: isize) {
    let b = SourceBuffer::ForTokenText(ByteString::from_bytes(bytes).unwrap()).unwrap();
    let r = TranslationReader::new(&b, translate, false, None);
    FAIL_AFTER.store(fail, Ordering::SeqCst);
    let result = if raw {
        r.raw(offset)
    } else {
        r.logical(offset, false)
    };
    let remaining = FAIL_AFTER.swap(-1, Ordering::SeqCst);
    let (status, h) = match result.map_err(SourceFailure::into_kind) {
        Ok(c) => (
            0,
            mix(
                mix(mix(SEED, c.code_point as u32 as u64), c.begin as u64),
                c.end as u64,
            ),
        ),
        Err(SourceFailureKind::Lexical(e)) => (
            1,
            mix(
                text_hash(e.runtime_error.what().to_bytes()),
                e.offset() as u64,
            ),
        ),
        Err(_) => (2, 0),
    };
    println!("D {status} {remaining} {h}");
}
fn format(bytes: &[u8], offset: u32, msg: &[u8], fail: isize) {
    let b = SourceBuffer::new(ByteString::from_bytes(bytes).unwrap()).unwrap();
    let e = SourceError::new(offset, msg).unwrap();
    FAIL_AFTER.store(fail, Ordering::SeqCst);
    let result = FormatSourceError(&b, &e);
    let remaining = FAIL_AFTER.swap(-1, Ordering::SeqCst);
    let (status, h, len, cap) = match result {
        Ok(out) => (0, text_hash(out.as_bytes()), out.len(), out.capacity()),
        Err(_) => (2, 0, 0, 0),
    };
    println!("F {status} {remaining} {h} {len} {cap}");
}
fn strings(prefix: &[u8], reserve: usize, suffix: &[u8], fail: isize) {
    let mut out = ByteString::from_bytes(prefix).unwrap();
    FAIL_AFTER.store(fail, Ordering::SeqCst);
    let result = out.reserve(reserve).and_then(|()| out.append(suffix));
    let remaining = FAIL_AFTER.swap(-1, Ordering::SeqCst);
    println!(
        "A {} {remaining} {} {} {} {}",
        if result.is_err() { 2 } else { 0 },
        out.len(),
        out.capacity(),
        text_hash(out.as_bytes()),
        u8::from(out.as_bytes_with_nul()[out.len()] == 0)
    );
}
fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    for line in input.lines() {
        let p: Vec<&str> = line.split_whitespace().collect();
        let number = |i: usize| p[i].parse::<u32>().unwrap();
        let fail = |i: usize| p[i].parse::<isize>().unwrap();
        match p[0] {
            "S" => observe(number(1) as u8, &unhex(p[2])),
            "I" => read_stream(
                number(1) as u8,
                number(2) as usize,
                number(3) as usize,
                number(4) as usize,
                fail(5),
            ),
            "C" => construct(number(1) != 0, &unhex(p[2]), fail(3)),
            "D" => decode(
                &unhex(p[1]),
                number(2),
                number(3) != 0,
                number(4) != 0,
                fail(5),
            ),
            "F" => format(
                &unhex(p[1]),
                p[2].parse::<i32>().unwrap() as u32,
                &unhex(p[3]),
                fail(4),
            ),
            "A" => strings(&unhex(p[1]), number(2) as usize, &unhex(p[3]), fail(4)),
            _ => panic!("invalid validation command"),
        }
    }
}
