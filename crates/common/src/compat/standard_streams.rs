// SPDX-License-Identifier: Apache-2.0
//! The pinned tool's default, synchronized narrow standard streams. Only host
//! libc operations are bound here; no reference compiler implementation is used.
//! FILE storage stays foreign and is never exposed as a Rust reference. These
//! facades borrow the process streams and never close or reconfigure them.

use super::borrowed_stdio::{BorrowedFile, BorrowedStdout, descriptor_status, is_terminal};
use super::byte_string::ByteString;
use super::output_buffer::{OutputBuffer, write_standard_output};
use super::output_stream::{ClassicOutputStream, OutputStream, OutputStreamBuffer};
use super::process;
use super::stdio::Stat;
use super::stream::InputStreamBuffer;
use std::cell::Cell;
use std::convert::Infallible;
use std::ffi::c_int;
use std::io;

pub struct StandardInput {
    file: BorrowedFile,
    state: u8,
}

pub struct StandardOutputBuffer {
    file: Option<BorrowedFile>,
}

impl StandardOutputBuffer {
    /// A no-op buffer that discards all output without touching process stdio.
    pub const fn null() -> Self {
        Self { file: None }
    }
}

/// A no-op [`OutputStream`] for library routes whose options suppress output.
pub struct NullOutputStream;

impl OutputStream for NullOutputStream {
    fn write(&mut self, _bytes: &[u8]) {}
    fn insert_bytes(&mut self, _bytes: &[u8]) {}
    fn insert_char(&mut self, _byte: u8) {}
    fn insert_size(&mut self, _value: usize) {}
    fn flush(&mut self) {}
    fn rdstate(&self) -> u8 {
        0
    }
}

/// Give the process boundary's borrowed FILEs their separate stream states.
pub fn standard_buffers(
    (input, fallback, error): (BorrowedFile, BorrowedStdout, BorrowedFile),
) -> (StandardInput, StandardOutput, StandardOutputBuffer) {
    (
        StandardInput {
            file: input,
            state: 0,
        },
        StandardOutput { fallback },
        StandardOutputBuffer { file: Some(error) },
    )
}

/// The process's standard output, buffered in Rust exactly as glibc buffers
/// its stdout FILE, so that the same write calls carry the same bytes.
///
/// glibc chooses the buffering at the first output operation: `fstat(1)`,
/// then, for a character device that is not a pseudo-terminal by its major
/// number (136 to 143), `isatty(1)`, then `malloc` of the buffer:
/// `st_blksize` bytes when that is between 1 and 8191, otherwise 8192 (also
/// when `fstat` fails). A terminal is line buffered; anything else is fully
/// buffered. This facade makes the same calls at the same point and then
/// reproduces the fully buffered stream:
///
/// * a bulk write that fits the free space is copied;
/// * otherwise the free space is filled (none on the first operation,
///   before the buffer exists), the full buffer is written, the largest
///   multiple of the buffer size left is written directly (all of it for a
///   buffer under 128 bytes), and the rest is copied into the buffer;
/// * a character goes into the buffer, which is written first when full;
/// * a flush writes the buffered bytes; a write error empties the buffer
///   and the operation reports what it had accepted, as glibc does;
/// * exit flushes it after every exit handler, and `_exit`, `abort` and
///   fatal signals do not.
///
/// For a terminal, or when the buffer request fails (glibc then writes
/// unbuffered), every operation goes to C stdio instead, so line buffering
/// and its flush when stdin reads from a terminal remain glibc's own. A
/// fully buffered stdout is never flushed by stdin or stderr activity.
///
/// All facades share one state per thread; the tools write stdout from one
/// thread, as their C++ counterparts do.
pub struct StandardOutput {
    fallback: BorrowedStdout,
}

/// Which code owns the bytes of stdout.
#[derive(Clone, Copy, PartialEq, Eq)]
enum OutputOwner {
    /// No output operation has run yet.
    Undecided,
    /// This module's buffer.
    Rust,
    /// The C library's stdout FILE.
    CStdio(BorrowedStdout),
}

/// The compiler owns the stream choice. The host buffer owns its pending
/// bytes, which are empty until a successful Rust-buffer selection.
struct OutputState {
    buffer: OutputBuffer,
    owner: Cell<OutputOwner>,
}

thread_local! {
    static STANDARD_OUTPUT: OutputState = const {
        OutputState {
            buffer: OutputBuffer::new(),
            owner: Cell::new(OutputOwner::Undecided),
        }
    };
}

/// glibc's default stream buffer size, BUFSIZ.
const DEFAULT_BUFFER_BYTES: usize = 8192;

/// Below this size a bulk write is not rounded down to whole buffers.
const MINIMUM_BLOCK_BYTES: usize = 128;

const FILE_TYPE_MASK: u32 = 0o170000;
const CHARACTER_DEVICE: u32 = 0o020000;

/// Character devices with these major numbers (the pseudo-terminal slaves)
/// are terminals to glibc without an `isatty` call.
const TERMINAL_MAJORS: std::ops::RangeInclusive<u32> = 136..=143;

/// The major number of a device, as glibc's `gnu_dev_major` computes it.
fn device_major(device: u64) -> u32 {
    ((device >> 8) & 0xfff) as u32 | ((device >> 32) as u32 & !0xfff)
}

impl OutputState {
    /// The first output operation's choice, with glibc's calls in its order.
    fn decide(&self, fallback: BorrowedStdout) {
        let mut status = Stat {
            device: 0,
            inode: 0,
            links: 0,
            mode: 0,
            uid: 0,
            gid: 0,
            padding: 0,
            rdev: 0,
            size: 0,
            block_size: 0,
            blocks: 0,
            times: [0; 6],
            reserved: [0; 3],
        };
        let known = descriptor_status(1, &mut status);
        if known
            && status.mode & FILE_TYPE_MASK == CHARACTER_DEVICE
            && (TERMINAL_MAJORS.contains(&device_major(status.rdev)) || is_terminal(1))
        {
            self.owner.set(OutputOwner::CStdio(fallback));
            return;
        }
        let size = if known
            && status.block_size > 0
            && (status.block_size as usize) < DEFAULT_BUFFER_BYTES
        {
            status.block_size as usize
        } else {
            DEFAULT_BUFFER_BYTES
        };
        if !self.buffer.initialize(size) {
            self.owner.set(OutputOwner::CStdio(fallback));
            return;
        }
        self.owner.set(OutputOwner::Rust);
    }

    /// A bulk write that does not fit the free space.
    #[cold]
    fn put_overflow(&self, bytes: &[u8], fallback: BorrowedStdout) -> usize {
        let mut consumed = 0;
        match self.owner.get() {
            OutputOwner::CStdio(stream) => return stream.write(bytes),
            OutputOwner::Undecided => {
                // The buffer does not exist yet, so nothing is copied first.
                self.decide(fallback);
                if let OutputOwner::CStdio(stream) = self.owner.get() {
                    return stream.write(bytes);
                }
            }
            OutputOwner::Rust => {
                consumed = self.buffer.size() - self.buffer.pending();
                self.buffer.append(&bytes[..consumed]);
            }
        }
        if !self.buffer.flush() {
            return consumed;
        }
        let size = self.buffer.size();
        let rest = bytes.len() - consumed;
        let direct = if size >= MINIMUM_BLOCK_BYTES {
            rest - rest % size
        } else {
            rest
        };
        if direct > 0 {
            let written = write_standard_output(&bytes[consumed..consumed + direct]);
            if written < direct {
                return consumed + written;
            }
            consumed += direct;
        }
        self.buffer.append(&bytes[consumed..]);
        bytes.len()
    }

    /// A character with no room left.
    #[cold]
    fn put_byte_overflow(&self, byte: u8, fallback: BorrowedStdout) -> io::Result<()> {
        match self.owner.get() {
            OutputOwner::CStdio(stream) => return stream.put(byte),
            OutputOwner::Undecided => {
                self.decide(fallback);
                if let OutputOwner::CStdio(stream) = self.owner.get() {
                    return stream.put(byte);
                }
            }
            OutputOwner::Rust => {
                if !self.buffer.flush() {
                    return Err(io::ErrorKind::WriteZero.into());
                }
            }
        }
        self.buffer.store(byte);
        Ok(())
    }

    fn sync(&self) -> io::Result<()> {
        match self.owner.get() {
            OutputOwner::Rust => {
                if self.buffer.flush() {
                    Ok(())
                } else {
                    Err(io::ErrorKind::WriteZero.into())
                }
            }
            OutputOwner::CStdio(stream) => stream.flush(),
            // glibc's fflush of a stream that has never written does nothing.
            OutputOwner::Undecided => Ok(()),
        }
    }
}

impl OutputStreamBuffer for StandardOutput {
    /// fwrite on stdout: the count of bytes the stream accepted.
    fn sputn(&mut self, bytes: &[u8]) -> io::Result<usize> {
        STANDARD_OUTPUT.with(|state| {
            if bytes.len() <= state.buffer.size() - state.buffer.pending() {
                state.buffer.append(bytes);
                Ok(bytes.len())
            } else {
                Ok(state.put_overflow(bytes, self.fallback))
            }
        })
    }

    /// putc on stdout.
    fn sputc(&mut self, byte: u8) -> io::Result<()> {
        STANDARD_OUTPUT.with(|state| {
            if state.buffer.pending() < state.buffer.size() {
                state.buffer.store(byte);
                Ok(())
            } else {
                state.put_byte_overflow(byte, self.fallback)
            }
        })
    }

    /// fflush on stdout.
    fn pubsync(&mut self) -> io::Result<()> {
        STANDARD_OUTPUT.with(OutputState::sync)
    }
}

/// Flushes stdout where it is Rust-owned; false if that write failed.
/// fflush(NULL) callers run this after the C library's own streams, which
/// all precede stdout in glibc's flush order. Out of line, like the C
/// library call it completes, so callers keep their shape.
#[inline(never)]
pub(crate) fn flush_rust_standard_output() -> bool {
    STANDARD_OUTPUT
        .try_with(|state| state.owner.get() != OutputOwner::Rust || state.buffer.flush())
        .unwrap_or(true)
}

/// glibc flushes stdout at exit after every exit handler and every
/// `.fini_array` entry, together with the other open streams, newest first.
/// Pending Rust-owned bytes are written here, after the C library flushes
/// the streams that precede stdout, which keeps that order. An executable
/// that writes stdout through this module lists this function in its own
/// `.fini_array` (the tools do so in the C ABI boundary crate).
pub extern "C" fn flush_standard_output_at_exit() {
    let pending = STANDARD_OUTPUT
        .try_with(|state| state.owner.get() == OutputOwner::Rust && state.buffer.pending() != 0)
        .unwrap_or(false);
    if pending {
        process::flush_all_streams();
    }
}

impl StandardInput {
    /// basic_istream::get(char&), with the default exception mask and tied cout.
    /// A failed extraction leaves the caller's character unchanged.
    pub fn get(&mut self, byte: &mut u8, cout: &mut dyn OutputStream) -> bool {
        if self.state != 0 {
            self.state |= 4;
            return false;
        }
        cout.flush();
        let value = self.file.get();
        if value == -1 {
            self.state |= 2 | 4;
            false
        } else {
            *byte = value as u8;
            true
        }
    }

    pub fn rdstate(&self) -> u8 {
        self.state
    }

    pub fn clear(&mut self) {
        self.state = 0;
    }
    fn seek(&mut self, position: i64, whence: c_int) -> i64 {
        self.file.seek(position, whence)
    }

    /// `sgetc` of the synchronized stdin buffer.
    pub(super) fn peek(&mut self) -> Option<u8> {
        let value = self.file.peek();
        if value == EOF {
            None
        } else {
            Some(value as u8)
        }
    }

    /// `sbumpc` after a peek. The caller already has the byte.
    pub(super) fn consume(&mut self) {
        self.file.get();
    }

    /// `std::getline(std::cin, line)` with the default exception mask and
    /// the tied cout. Bytes are appended one at a time with the string's
    /// push_back rule; the newline is consumed but not stored.
    pub fn getline(&mut self, line: &mut ByteString, cout: &mut dyn OutputStream) -> bool {
        if self.state != 0 {
            self.state |= FAILBIT;
            return false;
        }
        cout.flush();
        line.erase_suffix(0);
        let mut extracted: usize = 0;
        let mut next = self.peek();
        while extracted < LINE_LIMIT {
            let Some(byte) = next else {
                break;
            };
            if byte == b'\n' {
                break;
            }
            if line.push_back(byte).is_err() {
                self.state |= if extracted == 0 {
                    BADBIT | FAILBIT
                } else {
                    BADBIT
                };
                return false;
            }
            extracted += 1;
            self.consume();
            next = self.peek();
        }
        match next {
            None => self.state |= EOFBIT,
            Some(b'\n') => {
                extracted += 1;
                self.consume();
            }
            Some(_) => self.state |= FAILBIT,
        }
        if extracted == 0 {
            self.state |= FAILBIT;
        }
        self.state & (BADBIT | FAILBIT) == 0
    }
}

/// The C library's end-of-file result.
const EOF: c_int = -1;

/// The ios_base state bits.
const BADBIT: u8 = 1;
const EOFBIT: u8 = 2;
const FAILBIT: u8 = 4;

/// getline stops extracting at PMAX - 1 characters.
const LINE_LIMIT: usize = isize::MAX as usize - 1;

impl InputStreamBuffer for StandardInput {
    type Error = Infallible;
    fn seek_current(&mut self) -> Result<i64, Infallible> {
        Ok(self.seek(0, 1))
    }
    fn seek_end(&mut self) -> Result<i64, Infallible> {
        Ok(self.seek(0, 2))
    }
    fn seek_position(&mut self, position: i64) -> Result<i64, Infallible> {
        Ok(self.seek(position, 0))
    }
    fn getn(&mut self, output: &mut [u8]) -> Result<isize, Infallible> {
        Ok(self.file.read_into(output) as isize)
    }
    fn getn_into<'a>(
        &mut self,
        output: &'a mut [std::mem::MaybeUninit<u8>],
    ) -> Result<&'a [u8], Infallible> {
        Ok(self.file.read_uninit(output))
    }
}

impl OutputStreamBuffer for StandardOutputBuffer {
    fn sputn(&mut self, bytes: &[u8]) -> io::Result<usize> {
        match self.file.as_mut() {
            Some(file) => Ok(file.write(bytes)),
            None => Ok(bytes.len()),
        }
    }

    fn sputc(&mut self, byte: u8) -> io::Result<()> {
        match self.file.as_mut() {
            Some(file) => file.put(byte),
            None => Ok(()),
        }
    }

    fn pubsync(&mut self) -> io::Result<()> {
        match self.file.as_mut() {
            Some(file) => file.flush(),
            None => Ok(()),
        }
    }
}

/// cerr keeps its own persistent state and flushes its tie before every good
/// sentry, then syncs after each insertion (unitbuf). endl has an additional
/// explicit flush, whose own sentry also observes tie and unitbuf.
pub struct StandardError<'a> {
    stream: ClassicOutputStream<'a, StandardOutputBuffer>,
}

impl<'a> StandardError<'a> {
    pub fn clear(&mut self) {
        self.stream.clear();
    }
    pub fn new(buffer: &'a mut StandardOutputBuffer) -> Self {
        Self {
            stream: ClassicOutputStream::new(buffer),
        }
    }
    pub fn insert_bytes(&mut self, cout: &mut dyn OutputStream, bytes: &[u8]) {
        if self.stream.rdstate() == 0 {
            cout.flush();
        }
        self.stream.insert_bytes(bytes);
        self.stream.unitbuf_sync();
    }
    /// Formatted character insertion has its own sputc failure boundary.
    pub fn insert_char(&mut self, cout: &mut dyn OutputStream, byte: u8) {
        if self.stream.rdstate() == 0 {
            cout.flush();
        }
        self.stream.insert_char(byte);
        self.stream.unitbuf_sync();
    }
    pub fn insert_size(&mut self, cout: &mut dyn OutputStream, value: usize) {
        if self.stream.rdstate() == 0 {
            cout.flush();
        }
        self.stream.insert_size(value);
        self.stream.unitbuf_sync();
    }
    pub fn endl(&mut self, cout: &mut dyn OutputStream) {
        if self.stream.rdstate() == 0 {
            cout.flush();
        }
        self.stream.insert_char(b'\n');
        self.stream.unitbuf_sync();
        self.flush(cout);
    }
    pub fn flush(&mut self, cout: &mut dyn OutputStream) {
        if self.stream.rdstate() == 0 {
            cout.flush();
        }
        self.stream.flush();
        self.stream.unitbuf_sync();
    }
}

pub use super::borrowed_stdio::clear_standard_errors as clear_c_standard_errors;

/// fflush(stdout). Out of line, like the C library call it replaces, so the
/// diagnostic paths that call it keep their shape.
#[inline(never)]
pub fn flush_c_standard_output() {
    let _ = STANDARD_OUTPUT.with(OutputState::sync);
}
