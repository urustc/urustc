// SPDX-License-Identifier: Apache-2.0
//! The message text inside `std::runtime_error` and `std::logic_error`.
//!
//! A non-empty message of n bytes is one block of exactly `24 + n + 1` bytes,
//! alignment 8: a 24-byte header (length, capacity and owner count), the
//! bytes, and a terminating NUL. Every copy of an error shares that block, so
//! copying makes no request and the last owner releases it. The empty message
//! has no block at all. The value is one pointer, null for the empty message.

use super::BadAlloc;
use std::alloc::{Layout, alloc, dealloc};
use std::cell::Cell;
use std::ffi::CStr;
use std::mem::align_of;

/// The start of a message block. The message bytes and their NUL follow.
#[repr(C)]
struct Header {
    length: usize,
    /// Written as the length and never read.
    _capacity: usize,
    /// The number of `RuntimeError` values sharing the block, at least 1.
    owners: Cell<usize>,
}

const HEADER_BYTES: usize = 3 * size_of::<usize>();
const _: () = assert!(std::mem::size_of::<Header>() == HEADER_BYTES);
const _: () = assert!(std::mem::align_of::<Header>() == align_of::<usize>());

/// The block layout for a message of `length` bytes, or None when the size
/// is not representable.
fn block_layout(length: usize) -> Option<Layout> {
    let size = HEADER_BYTES.checked_add(length)?.checked_add(1)?;
    Layout::from_size_align(size, align_of::<Header>()).ok()
}

/// Invariant: `block` is null, or points to a live block from `new` whose
/// header counts this value among its owners.
pub struct RuntimeError {
    block: *mut Header,
}

const _: () = assert!(std::mem::size_of::<RuntimeError>() == size_of::<usize>());

impl RuntimeError {
    #[cold]
    pub fn new(message: &[u8]) -> Result<Self, BadAlloc> {
        let length = message.len();
        if length == 0 {
            return Ok(Self {
                block: std::ptr::null_mut(),
            });
        }
        let layout = block_layout(length).ok_or(BadAlloc)?;
        // SAFETY: the layout's size is at least 26 bytes, never zero.
        let block = unsafe { alloc(layout) }.cast::<Header>();
        if block.is_null() {
            return Err(BadAlloc);
        }
        // SAFETY: block is a fresh, exclusively owned allocation of
        // HEADER_BYTES + length + 1 bytes aligned to 8. The header fills its
        // first 24 bytes, the message the next `length`, and the NUL the last
        // one; the source slice cannot overlap the new allocation.
        unsafe {
            block.write(Header {
                length,
                _capacity: length,
                owners: Cell::new(1),
            });
            let text = block.cast::<u8>().add(HEADER_BYTES);
            std::ptr::copy_nonoverlapping(message.as_ptr(), text, length);
            text.add(length).write(0);
        }
        Ok(Self { block })
    }

    fn header(&self) -> Option<&Header> {
        // SAFETY: by the type invariant a non-null block is live while this
        // owner is, and its header is initialized. The header is only
        // mutated through its Cell, so shared references to it may coexist.
        unsafe { self.block.as_ref() }
    }

    /// The message up to its first NUL.
    pub fn what(&self) -> &CStr {
        let Some(header) = self.header() else {
            return c"";
        };
        // SAFETY: the block holds header.length message bytes and a NUL right
        // after the header, all initialized by new and never written again.
        // They lie outside the header, and live as long as this owner.
        let text = unsafe {
            std::slice::from_raw_parts(
                self.block.cast::<u8>().add(HEADER_BYTES).cast_const(),
                header.length + 1,
            )
        };
        CStr::from_bytes_until_nul(text).unwrap_or(c"")
    }
}

impl Clone for RuntimeError {
    fn clone(&self) -> Self {
        if let Some(header) = self.header() {
            let Some(owners) = header.owners.get().checked_add(1) else {
                std::process::abort();
            };
            header.owners.set(owners);
        }
        Self { block: self.block }
    }
}

impl Drop for RuntimeError {
    fn drop(&mut self) {
        let Some(header) = self.header() else {
            return;
        };
        let owners = header.owners.get() - 1;
        if owners != 0 {
            header.owners.set(owners);
            return;
        }
        let length = header.length;
        if let Some(layout) = block_layout(length) {
            // SAFETY: this was the block's last owner, so no other value or
            // reference reaches it; new allocated it with this same layout.
            unsafe { dealloc(self.block.cast(), layout) };
        }
    }
}

impl std::fmt::Debug for RuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("RuntimeError").field(&self.what()).finish()
    }
}
