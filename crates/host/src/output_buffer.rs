// SPDX-License-Identifier: Apache-2.0
//! Pending bytes for the Rust-owned, process-lifetime stdout buffer.
//! Stream selection, C stdio policy and exit ordering stay with the caller.

use super::process_abi::{host_malloc, write};
use std::cell::Cell;

/// No allocator request until the stream chooses this buffer. The installed
/// block is never freed, like the underlying C standard stream's buffer.
/// Its initialized prefix is private. Nothing exposes a pointer or keeps a
/// borrow over a Rust callback, and Cell keeps this buffer thread-local.
pub struct OutputBuffer {
    buffer: Cell<*mut u8>,
    size: Cell<usize>,
    pending: Cell<usize>,
}

impl OutputBuffer {
    pub const fn new() -> Self {
        Self {
            buffer: Cell::new(std::ptr::null_mut()),
            size: Cell::new(0),
            pending: Cell::new(0),
        }
    }

    /// Install once, at the first operation that selects this buffer.
    #[inline]
    pub fn initialize(&self, size: usize) -> bool {
        assert!(size > 0 && self.size.get() == 0);
        let buffer = host_malloc(size).cast::<u8>();
        if buffer.is_null() {
            return false;
        }
        self.buffer.set(buffer);
        self.size.set(size);
        true
    }

    #[inline(always)]
    pub fn size(&self) -> usize {
        self.size.get()
    }

    #[inline(always)]
    pub fn pending(&self) -> usize {
        self.pending.get()
    }

    /// Copies `bytes` after the pending ones.
    #[inline]
    pub fn append(&self, bytes: &[u8]) {
        let pending = self.pending.get();
        assert!(bytes.len() <= self.size.get() - pending);
        if bytes.is_empty() {
            return;
        }
        // SAFETY: bytes is non-empty and fits the room checked above, so the
        // room is nonzero and the buffer is installed and contains
        // size bytes; pending + bytes.len() <= size. The source is a borrowed
        // slice, disjoint from the C allocation.
        unsafe {
            std::ptr::copy_nonoverlapping(
                bytes.as_ptr(),
                self.buffer.get().add(pending),
                bytes.len(),
            );
        }
        self.pending.set(pending + bytes.len());
    }

    /// Stores one byte after the pending ones.
    #[inline]
    pub fn store(&self, byte: u8) {
        let pending = self.pending.get();
        assert!(pending < self.size.get());
        // SAFETY: pending < size, which is nonzero only for an installed
        // buffer holding size bytes.
        unsafe { self.buffer.get().add(pending).write(byte) };
        self.pending.set(pending + 1);
    }

    /// Writes the pending bytes, if any. The buffer is empty afterwards even
    /// when the write fails, as glibc discards it; true when all were written.
    #[inline]
    pub fn flush(&self) -> bool {
        let pending = self.pending.get();
        if pending == 0 {
            return true;
        }
        self.pending.set(0);
        // SAFETY: a nonzero pending count means an installed buffer whose
        // first pending bytes were written by append or store. Nothing else
        // writes the buffer while this synchronous slice is in use.
        let bytes = unsafe { std::slice::from_raw_parts(self.buffer.get(), pending) };
        write_standard_output(bytes) == pending
    }
}

impl Default for OutputBuffer {
    fn default() -> Self {
        Self::new()
    }
}

/// Writes all of `bytes` to descriptor 1, continuing after short writes and
/// stopping at the first error, as glibc does (without retrying EINTR).
/// Returns the number of bytes written.
#[inline]
pub fn write_standard_output(bytes: &[u8]) -> usize {
    let mut written = 0;
    while written < bytes.len() {
        let rest = &bytes[written..];
        // SAFETY: rest is live and readable for rest.len() bytes during this
        // synchronous call; write only reads it.
        let result = unsafe { write(1, rest.as_ptr().cast(), rest.len()) };
        if result < 0 {
            break;
        }
        written += result as usize;
    }
    written
}
