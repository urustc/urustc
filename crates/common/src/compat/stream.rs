// SPDX-License-Identifier: Apache-2.0
//! The streambuf operations used directly by SourceBuffer::ReadFrom.
//! Seek failure is position -1, distinct from an exception. Calls bypass
//! istream flags/ties and do not restore state after a failed end seek.

use super::byte_string::{ByteString, StringError};
use super::host_file::zeroed_window;
pub use super::host_file::{READ_CHUNK_BYTES, with_read_chunk};
use std::mem::MaybeUninit;

pub trait InputStreamBuffer {
    type Error;
    fn seek_current(&mut self) -> Result<i64, Self::Error>;
    fn seek_end(&mut self) -> Result<i64, Self::Error>;
    fn seek_position(&mut self, position: i64) -> Result<i64, Self::Error>;
    /// Return a signed streamsize <= output.len(); <=0 ends the read loop.
    fn getn(&mut self, output: &mut [u8]) -> Result<isize, Self::Error>;
    /// The same extraction into storage the caller has not initialized, as for
    /// the C++ `char chunk[1 << 16]` that sgetn fills: the result is exactly
    /// the extracted prefix of output, empty where getn returns <= 0. This
    /// default first zeroes the whole destination; the host file and standard
    /// input owners instead let the host write the prefix, so bytes that are
    /// never extracted are never touched.
    fn getn_into<'a>(
        &mut self,
        output: &'a mut [MaybeUninit<u8>],
    ) -> Result<&'a [u8], Self::Error> {
        let bytes = zeroed_window(output);
        let count = self.getn(bytes)?;
        Ok(&bytes[..count.max(0) as usize])
    }
}

/// The largest capacity the string buffer reaches: PMAX - 1.
const MAX_CAPACITY: usize = isize::MAX as usize - 1;

/// The first heap capacity of the string buffer.
const FIRST_CAPACITY: usize = 512;

/// `std::ostringstream` for building diagnostic text.
///
/// The text starts inline, with room for 15 bytes and no request. When it is
/// full, the next byte grows it to `min(max(2 * capacity, 512), PMAX - 1)`:
/// one request of that capacity plus 1, the text copied, then the old storage
/// released. A failed growth, or a full buffer at the largest capacity, makes
/// the stream bad; the bytes already inserted stay, and later insertions do
/// nothing.
pub struct DiagnosticStream {
    text: ByteString,
    bad: bool,
}

impl Default for DiagnosticStream {
    fn default() -> Self {
        Self::new()
    }
}

impl DiagnosticStream {
    pub fn new() -> Self {
        Self {
            text: ByteString::new(),
            bad: false,
        }
    }

    /// Grows the full text buffer by the string-buffer rule; false if that
    /// is impossible or the request fails.
    fn grow(&mut self) -> bool {
        let capacity = self.text.capacity();
        if capacity == MAX_CAPACITY {
            return false;
        }
        let wanted = (2 * capacity).clamp(FIRST_CAPACITY, MAX_CAPACITY);
        self.text.reserve(wanted).is_ok()
    }

    /// Appends one byte, growing first if the buffer is full; false if the
    /// stream had to become bad.
    fn put(&mut self, byte: u8) -> bool {
        if self.text.len() == self.text.capacity() && !self.grow() {
            return false;
        }
        self.text.push_back(byte).is_ok()
    }

    /// Inserts `text` byte by byte, in effect: every byte that fits is
    /// appended without a request, and the buffer grows each time it is full
    /// and another byte remains.
    pub fn insert(&mut self, text: &[u8]) {
        if self.bad {
            return;
        }
        let mut rest = text;
        while !rest.is_empty() {
            let room = self.text.capacity() - self.text.len();
            if room == 0 {
                if !self.grow() {
                    self.bad = true;
                    return;
                }
                continue;
            }
            let (now, later) = rest.split_at(room.min(rest.len()));
            // The bytes fit in the current capacity, so this makes no request.
            if self.text.append(now).is_err() {
                self.bad = true;
                return;
            }
            rest = later;
        }
    }

    pub fn insert_size(&mut self, value: usize) {
        let mut digits = [0; 20];
        let start = super::decimal::write_digits(value as u64, &mut digits);
        self.insert(&digits[start..]);
    }

    /// `stream << std::cin.rdbuf()`: moves bytes from standard input until
    /// its end. Each byte is peeked, inserted and only then consumed, so a
    /// byte the stream could not take stays unread. Transferring nothing
    /// makes the stream bad. Returns whether the stream is still good.
    pub fn insert_standard_buffer(
        &mut self,
        input: &mut super::standard_streams::StandardInput,
    ) -> bool {
        if self.bad {
            return false;
        }
        let mut transferred = false;
        while let Some(byte) = input.peek() {
            if !self.put(byte) {
                self.bad = true;
                return false;
            }
            input.consume();
            transferred = true;
        }
        if !transferred {
            self.bad = true;
        }
        !self.bad
    }

    /// A copy of the text, whatever the stream state, built by appending it
    /// to an empty string: no request up to 15 bytes, 31 bytes for 16 to 29,
    /// and exactly length + 1 bytes from 30.
    pub fn str(&self) -> Result<ByteString, StringError> {
        let mut copy = ByteString::new();
        copy.append(self.text.as_bytes())?;
        Ok(copy)
    }
}
