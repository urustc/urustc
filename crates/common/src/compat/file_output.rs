// SPDX-License-Identifier: Apache-2.0
//! Buffered output to a file, as `std::ofstream` writes through its file
//! buffer.
//!
//! Opening makes one 8192-byte buffer request after the file is created.
//! Bytes wait in the buffer as the pending sequence P until a flush, a bulk
//! write that does not fit, or a character that fills the buffer's last
//! place. The buffer keeps that last place for the overflowing character, so
//! appends stop at 8191 pending bytes. Bytes reach the file only by `write`
//! (or `writev` when both the pending bytes and new bytes remain), never on
//! a newline, and nothing is synced to disk.

use super::BadAlloc;
use super::byte_string::ByteString;
use super::file_input::path_prefix;
use super::host_file::OutputDescriptor;
use super::output_stream::OutputStreamBuffer;
use super::process;
use std::ffi::c_int;
use std::io;

/// The size of the one buffer request.
const BUFFER_BYTES: usize = 8192;

/// Appends keep the pending sequence below this length; the remaining place
/// takes only the character that overflows the buffer.
const APPEND_LIMIT: usize = BUFFER_BYTES - 1;

const EINTR: c_int = 4;

/// One exact request of `req(8192, 1)` for an empty buffer, or None if it
/// fails. The reserved bytes are not initialized; the vector's length is
/// the pending sequence.
fn new_buffer() -> Option<Vec<u8>> {
    let mut storage = Vec::new();
    storage.try_reserve_exact(BUFFER_BYTES).ok()?;
    Some(storage)
}

/// The error for a refused character or an incomplete write. It makes no
/// request.
fn write_failure() -> io::Error {
    io::ErrorKind::WriteZero.into()
}

/// Writes `first` and then `second`, retrying after `EINTR`, until both are
/// written, another error occurs, or a write returns 0. A single remaining
/// part goes by `write`, two by a two-segment `writev`; progress is taken
/// from `first` before `second`. Returns the total number of bytes written.
fn gathered_write(descriptor: &OutputDescriptor, first: &[u8], second: &[u8]) -> usize {
    let (mut first, mut second) = (first, second);
    let mut total = 0;
    while !first.is_empty() || !second.is_empty() {
        let result = if second.is_empty() {
            descriptor.write_once(first)
        } else if first.is_empty() {
            descriptor.write_once(second)
        } else {
            descriptor.write_pair(first, second)
        };
        if result < 0 {
            if process::errno() == EINTR {
                continue;
            }
            break;
        }
        if result == 0 {
            break;
        }
        let written = result as usize;
        total += written;
        let from_first = written.min(first.len());
        first = &first[from_first..];
        second = second.get(written - from_first..).unwrap_or_default();
    }
    total
}

/// A file opened for writing, or a value that is not open.
///
/// Invariant: `descriptor` is an open descriptor this value owns, or -1.
/// `buffer` has a nonzero capacity of `BUFFER_BYTES` only while a
/// descriptor is held, and the value is open exactly while it has one. Its
/// length, at most `BUFFER_BYTES`, is the pending sequence P; it never
/// grows past its capacity, so it makes no request after open.
pub struct FileOutput {
    buffer: Vec<u8>,
    descriptor: OutputDescriptor,
}

impl FileOutput {
    /// Creates or truncates the file named by the bytes of `path` up to its
    /// first NUL. A failed open gives a value that is not open, with no
    /// request. Otherwise the buffer is requested; if that fails, the
    /// descriptor is closed and the result is BadAlloc.
    pub fn open(path: &ByteString) -> Result<Self, BadAlloc> {
        let descriptor = OutputDescriptor::create(path_prefix(path));
        if !descriptor.is_open() {
            return Ok(Self {
                buffer: Vec::new(),
                descriptor,
            });
        }
        // Owning the descriptor from here on, the value closes it on every
        // path, including the failed buffer request.
        let mut file = Self {
            buffer: Vec::new(),
            descriptor,
        };
        let Some(buffer) = new_buffer() else {
            file.shut();
            return Err(BadAlloc);
        };
        file.buffer = buffer;
        Ok(file)
    }

    pub fn is_open(&self) -> bool {
        self.buffer.capacity() != 0
    }

    /// The file's descriptor, borrowed, while it is held (for tests that
    /// adjust the open file, such as a pipe's capacity or blocking mode).
    #[inline]
    pub fn descriptor(&self) -> Option<std::os::fd::BorrowedFd<'_>> {
        self.descriptor.as_fd()
    }

    /// Flushes, releases the buffer, then closes the descriptor. True when
    /// the flush wrote everything and close returned 0; false for a value
    /// that is not open.
    pub fn close(mut self) -> bool {
        if !self.is_open() {
            return false;
        }
        let flushed = self.pubsync().is_ok();
        let closed = self.shut();
        flushed && closed
    }

    /// Discards the pending bytes, releases the buffer, and then closes the
    /// descriptor if one is held. True when close returned 0.
    fn shut(&mut self) -> bool {
        self.buffer = Vec::new();
        self.descriptor.close()
    }

    /// `sputc` with at most one place left, or when not open: the character
    /// fills the buffer's last place and the full buffer is flushed. A full
    /// buffer kept after a failed flush refuses further characters.
    fn overflow(&mut self, byte: u8) -> io::Result<()> {
        let pending = self.buffer.len();
        if !self.is_open() || pending >= BUFFER_BYTES {
            return Err(write_failure());
        }
        // pending is 8191 here, below the capacity, so this does not grow.
        self.buffer.push(byte);
        if self.buffer.len() == BUFFER_BYTES {
            self.pubsync()
        } else {
            Ok(())
        }
    }
}

impl OutputStreamBuffer for FileOutput {
    /// Appends `bytes` when they fit below the append limit. Otherwise writes
    /// P and then `bytes` directly. A complete write empties P; an incomplete
    /// one keeps P unchanged, even bytes of it that were written, and the
    /// count reported is what was written beyond P.
    fn sputn(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if !self.is_open() {
            return Ok(0);
        }
        let pending = self.buffer.len();
        if bytes.len() < APPEND_LIMIT.saturating_sub(pending) {
            // The result stays below the append limit, within the capacity.
            self.buffer.extend_from_slice(bytes);
            return Ok(bytes.len());
        }
        let written = gathered_write(&self.descriptor, &self.buffer, bytes);
        if written == pending + bytes.len() {
            self.buffer.clear();
        }
        Ok(written.saturating_sub(pending))
    }

    fn sputc(&mut self, byte: u8) -> io::Result<()> {
        let pending = self.buffer.len();
        // A value that is not open has no capacity, so it takes the slow path.
        if pending < APPEND_LIMIT && pending < self.buffer.capacity() {
            self.buffer.push(byte);
            return Ok(());
        }
        self.overflow(byte)
    }

    /// Writes P, if any. All of P written empties it; otherwise P is kept and
    /// the result is an error.
    fn pubsync(&mut self) -> io::Result<()> {
        let pending = self.buffer.len();
        if pending == 0 {
            return Ok(());
        }
        if gathered_write(&self.descriptor, &self.buffer, &[]) == pending {
            self.buffer.clear();
            Ok(())
        } else {
            Err(write_failure())
        }
    }
}

impl Drop for FileOutput {
    /// Flushes, ignoring the result, releases the buffer, then closes the
    /// descriptor. A value that is not open does nothing.
    fn drop(&mut self) {
        let _ = self.pubsync();
        self.shut();
    }
}
