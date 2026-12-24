// SPDX-License-Identifier: Apache-2.0

//! The byte string of the pinned C++ library's `std::string`: its inline
//! capacity, growth rule, error messages and allocation requests.
//!
//! A string is 32 bytes: the content length, the allocation size (0 while the
//! bytes are inline, otherwise capacity + 1) and a 16-byte area that holds
//! either the inline bytes (15 content bytes and a terminator) or the heap
//! pointer. Invariants:
//! - the content is always followed by a NUL at index `length`, and the
//!   first `length + 1` bytes of the storage are initialized;
//! - `length <= capacity() <= MAX_LENGTH`;
//! - every heap block holds `allocated` bytes from `allocate`, and a heap
//!   capacity is always above the inline capacity;
//! - all 16 inline bytes are initialized while the string is inline.
//!
//! The inline form does not depend on the value's address, so a plain move
//! or swap of the 32 bytes is a valid move of the string. Storage requests
//! are `capacity + 1` bytes at alignment 1.

use super::{BadAlloc, RuntimeError};
use std::alloc::{Layout, alloc, dealloc};
use std::cmp::Ordering;
use std::ffi::{CStr, c_char};
use std::marker::PhantomData;
use std::ptr::NonNull;

/// A single-word pointer to a borrowed, immutable C string. The length is
/// still demanded by the C-string reader, rather than stored beside the pointer.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct BorrowedCStr<'a>(NonNull<c_char>, PhantomData<&'a CStr>);

// SAFETY: the referent is immutable and live for 'a, just as for &'a CStr.
// Cross-thread shared access to the handle only permits immutable reads.
unsafe impl Sync for BorrowedCStr<'_> {}
// SAFETY: as above: the handle is a shared borrow of immutable bytes.
unsafe impl Send for BorrowedCStr<'_> {}

impl<'a> BorrowedCStr<'a> {
    /// Retain the provenance of the entire C string, not just its first byte.
    #[inline(always)]
    pub const fn new(text: &'a CStr) -> Self {
        match NonNull::new(text.as_ptr().cast_mut()) {
            Some(pointer) => Self(pointer, PhantomData),
            None => unreachable!(),
        }
    }

    /// # Safety
    /// pointer names a NUL-terminated, immutable C string readable for 'a,
    /// with the full provenance and bounds required by CStr::from_ptr.
    #[inline(always)]
    pub unsafe fn from_raw(pointer: NonNull<c_char>) -> Self {
        Self(pointer, PhantomData)
    }

    #[inline(always)]
    pub const fn as_ptr(self) -> *const c_char {
        self.0.as_ptr()
    }

    #[inline(always)]
    pub fn as_c_str(self) -> &'a CStr {
        // SAFETY: new borrows the complete C string, or from_raw carries the
        // same lifetime, readable allocation and immutability contract.
        unsafe { CStr::from_ptr(self.as_ptr()) }
    }
}

pub type StaticCStr = BorrowedCStr<'static>;
const _: () = assert!(size_of::<Option<StaticCStr>>() == size_of::<*const c_char>());

/// Distinct-address read-only static byte buffer (replaces `static mut`
/// sentinel arrays used solely for unique non-merged address identity).
#[repr(transparent)]
pub struct DistinctStaticBytes<const N: usize>(std::cell::UnsafeCell<[u8; N]>);

// SAFETY: bytes are initialized at compile time and never mutated through any API.
unsafe impl<const N: usize> Sync for DistinctStaticBytes<N> {}

impl<const N: usize> DistinctStaticBytes<N> {
    #[inline(always)]
    pub const fn new(bytes: [u8; N]) -> Self {
        Self(std::cell::UnsafeCell::new(bytes))
    }

    #[inline(always)]
    pub const fn as_ptr(&self) -> *const c_char {
        self.0.get().cast()
    }
}

#[derive(Debug)]
pub enum StringError {
    Allocation(BadAlloc),
    Length(RuntimeError),
}

impl From<BadAlloc> for StringError {
    fn from(error: BadAlloc) -> Self {
        StringError::Allocation(error)
    }
}

const INLINE_CAPACITY: usize = 15;
/// The longest content: the pinned library's `max_size()`.
const MAX_LENGTH: usize = isize::MAX as usize - 1;
const CREATE: &[u8] = b"basic_string::_M_create";

/// The length error with `message`, or the allocation error when the
/// message itself cannot be built.
#[cold]
fn length_error(message: &'static [u8]) -> StringError {
    match RuntimeError::new(message) {
        Ok(message) => StringError::Length(message),
        Err(error) => StringError::Allocation(error),
    }
}

/// Request a heap block of `size` bytes at alignment 1.
///
/// # Safety
/// `size` must be at least 1 and at most `isize::MAX`.
unsafe fn allocate(size: usize) -> Result<NonNull<u8>, BadAlloc> {
    debug_assert!(size != 0 && size <= isize::MAX as usize);
    // SAFETY: the caller keeps size within 1..=isize::MAX, which is a valid,
    // nonzero layout at alignment 1.
    let block = unsafe { alloc(Layout::from_size_align_unchecked(size, 1)) };
    NonNull::new(block).ok_or(BadAlloc)
}

/// Release a heap block.
///
/// # Safety
/// `block` must be a live block that `allocate(size)` returned, and nothing
/// may use it afterwards.
unsafe fn release(block: NonNull<u8>, size: usize) {
    // SAFETY: the caller passes a live block with the size it was requested
    // with, which allocate made a valid layout at alignment 1.
    unsafe { dealloc(block.as_ptr(), Layout::from_size_align_unchecked(size, 1)) }
}

/// The capacity of a growth to at least `requested` from `capacity`.
/// `2 × capacity` cannot overflow, since capacity <= MAX_LENGTH.
fn grown_capacity(requested: usize, capacity: usize) -> usize {
    requested.max(2 * capacity).min(MAX_LENGTH)
}

/// A new heap block and the capacity it provides (its size less one).
struct Block {
    data: NonNull<u8>,
    capacity: usize,
}

/// The 16-byte area: the inline bytes while `allocated` is 0, otherwise the
/// heap pointer.
#[derive(Clone, Copy)]
union Storage {
    inline: [u8; INLINE_CAPACITY + 1],
    heap: NonNull<u8>,
}

pub struct ByteString {
    length: usize,
    allocated: usize,
    storage: Storage,
}
const _: () = assert!(std::mem::size_of::<ByteString>() == crate::host_layout(24, 32));

// SAFETY: a ByteString is the only owner of its heap block, like a Box<[u8]>,
// and has no interior mutability: shared access only reads the storage, and
// every write goes through an exclusive borrow. Moving it to another thread
// or sharing it between threads is therefore as sound as for Box<[u8]>.
unsafe impl Send for ByteString {}
// SAFETY: as for Send above.
unsafe impl Sync for ByteString {}

impl Default for ByteString {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for ByteString {
    #[inline]
    fn drop(&mut self) {
        if self.allocated != 0 {
            // SAFETY: a nonzero allocation size means the heap field holds the
            // live block of that size, which this sole owner releases once.
            unsafe { release(self.storage.heap, self.allocated) };
        }
    }
}

impl ByteString {
    /// An empty inline string, with all 16 inline bytes zero. No request.
    pub fn new() -> Self {
        Self {
            length: 0,
            allocated: 0,
            storage: Storage {
                inline: [0; INLINE_CAPACITY + 1],
            },
        }
    }

    /// `length` copies of `byte`: inline up to 15, otherwise exactly
    /// `length + 1` bytes.
    pub fn from_count(length: usize, byte: u8) -> Result<Self, StringError> {
        if length <= INLINE_CAPACITY {
            let mut inline = [0; INLINE_CAPACITY + 1];
            inline[..length].fill(byte);
            return Ok(Self {
                length,
                allocated: 0,
                storage: Storage { inline },
            });
        }
        if length > MAX_LENGTH {
            return Err(length_error(CREATE));
        }
        // SAFETY: 15 < length <= MAX_LENGTH, so length + 1 is within
        // 1..=isize::MAX.
        let block = unsafe { allocate(length + 1) }?;
        // SAFETY: the fresh block has length + 1 writable bytes.
        unsafe {
            block.as_ptr().write_bytes(byte, length);
            block.as_ptr().add(length).write(0);
        }
        Ok(Self {
            length,
            allocated: length + 1,
            storage: Storage { heap: block },
        })
    }

    /// A copy of `bytes`: inline up to 15, otherwise exactly `len + 1` bytes.
    #[inline]
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, StringError> {
        let length = bytes.len();
        if length <= INLINE_CAPACITY {
            let mut inline = [0; INLINE_CAPACITY + 1];
            inline[..length].copy_from_slice(bytes);
            return Ok(Self {
                length,
                allocated: 0,
                storage: Storage { inline },
            });
        }
        if length > MAX_LENGTH {
            return Err(length_error(CREATE));
        }
        // SAFETY: 15 < length <= MAX_LENGTH, so length + 1 is within
        // 1..=isize::MAX.
        let block = unsafe { allocate(length + 1) }?;
        // SAFETY: the fresh block has length + 1 writable bytes and cannot
        // overlap the borrowed source.
        unsafe {
            block
                .as_ptr()
                .copy_from_nonoverlapping(bytes.as_ptr(), length);
            block.as_ptr().add(length).write(0);
        }
        Ok(Self {
            length,
            allocated: length + 1,
            storage: Storage { heap: block },
        })
    }

    /// An empty string grown to hold both parts, then `left` and `right`
    /// appended without further growth.
    pub fn concat(left: &[u8], right: &[u8]) -> Result<Self, StringError> {
        let Some(length) = left.len().checked_add(right.len()) else {
            return Err(length_error(CREATE));
        };
        let mut text = Self::new();
        if length > INLINE_CAPACITY {
            // The growth of an empty inline string, without copying its
            // empty content: capacity max(length, 30).
            if length > MAX_LENGTH {
                return Err(length_error(CREATE));
            }
            let capacity = grown_capacity(length, INLINE_CAPACITY);
            // SAFETY: capacity <= MAX_LENGTH, so capacity + 1 is within
            // 1..=isize::MAX.
            text.storage.heap = unsafe { allocate(capacity + 1) }?;
            text.allocated = capacity + 1;
        }
        let data = text.storage_mut_ptr();
        // SAFETY: capacity() >= length, so length + 1 bytes are writable from
        // data; the borrowed parts cannot overlap the new string.
        unsafe {
            data.copy_from_nonoverlapping(left.as_ptr(), left.len());
            data.add(left.len())
                .copy_from_nonoverlapping(right.as_ptr(), right.len());
            data.add(length).write(0);
        }
        text.length = length;
        Ok(text)
    }

    /// Grow to a capacity of at least `requested`; strings never shrink.
    pub fn reserve(&mut self, requested: usize) -> Result<(), StringError> {
        if requested <= self.capacity() {
            return Ok(());
        }
        self.grow(requested)
    }

    /// The growth rule for `requested > capacity()`: a creation length error
    /// beyond the maximum, otherwise a new block holding the content.
    #[cold]
    fn grow(&mut self, requested: usize) -> Result<(), StringError> {
        if requested > MAX_LENGTH {
            return Err(length_error(CREATE));
        }
        let block = self.grown_block(requested)?;
        self.install(block);
        Ok(())
    }

    /// Request the block for growing to at least `requested`, at capacity
    /// `min(max(requested, 2 × capacity()), MAX_LENGTH)`, and copy the content
    /// and terminator into it. The string itself is unchanged.
    fn grown_block(&self, requested: usize) -> Result<Block, BadAlloc> {
        let capacity = grown_capacity(requested, self.capacity());
        // SAFETY: capacity <= MAX_LENGTH, so capacity + 1 is within
        // 1..=isize::MAX.
        let data = unsafe { allocate(capacity + 1) }?;
        if self.allocated == 0 {
            // SAFETY: all 16 inline bytes are initialized, and the new block
            // has capacity + 1 >= 31 bytes, since capacity >= 2 × 15. Copying
            // the whole area moves the content and terminator in one fixed
            // copy; the bytes after the terminator are never read on the heap.
            unsafe {
                data.as_ptr()
                    .cast::<[u8; INLINE_CAPACITY + 1]>()
                    .write_unaligned(self.storage.inline)
            };
        } else {
            // SAFETY: the heap storage holds length + 1 initialized bytes, and
            // the distinct new block has capacity + 1 >= length + 1 bytes.
            unsafe {
                data.as_ptr()
                    .copy_from_nonoverlapping(self.storage.heap.as_ptr(), self.length + 1)
            };
        }
        Ok(Block { data, capacity })
    }

    /// Release the old heap storage, if any, and take `block` as the storage.
    /// The length is unchanged; the block must already hold the content.
    fn install(&mut self, block: Block) {
        if self.allocated != 0 {
            // SAFETY: the old heap block is live with this size, and nothing
            // uses it after the storage is replaced just below.
            unsafe { release(self.storage.heap, self.allocated) };
        }
        self.storage.heap = block.data;
        self.allocated = block.capacity + 1;
    }

    #[inline]
    pub fn append(&mut self, bytes: &[u8]) -> Result<(), StringError> {
        let length = self.length;
        let added = bytes.len();
        if added > self.capacity() - length {
            return self.append_growing(bytes);
        }
        let data = self.storage_mut_ptr();
        self.length = length + added;
        // SAFETY: capacity() >= length + added, so the storage has room for the
        // bytes and the terminator; the shared borrow cannot overlap self. The
        // terminator is stored first so that nothing is live across the copy.
        unsafe {
            data.add(length + added).write(0);
            data.add(length)
                .copy_from_nonoverlapping(bytes.as_ptr(), added);
        }
        Ok(())
    }

    /// append for bytes that do not fit: the length check (which, as
    /// capacity() <= MAX_LENGTH, can only fail here), then the growth with
    /// the bytes and terminator written into the new block.
    #[cold]
    fn append_growing(&mut self, bytes: &[u8]) -> Result<(), StringError> {
        let length = self.length;
        let added = bytes.len();
        if added > MAX_LENGTH - length {
            return Err(length_error(b"basic_string::append"));
        }
        let block = self.grown_block(length + added)?;
        // SAFETY: the block has capacity + 1 >= length + added + 1 bytes; the
        // shared borrow of bytes cannot overlap it.
        unsafe {
            let data = block.data.as_ptr();
            data.add(length)
                .copy_from_nonoverlapping(bytes.as_ptr(), added);
            data.add(length + added).write(0);
        }
        self.install(block);
        self.length = length + added;
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.length
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn resize(&mut self, length: usize, byte: u8) -> Result<(), StringError> {
        let old = self.length;
        if length <= old {
            if length < old {
                self.erase_suffix(length);
            }
            return Ok(());
        }
        if length > MAX_LENGTH {
            return Err(length_error(b"basic_string::_M_replace_aux"));
        }
        self.reserve(length)?;
        debug_assert!(length <= self.capacity());
        let data = self.storage_mut_ptr();
        // SAFETY: capacity() >= length, so indices old through length are in
        // the storage.
        unsafe {
            data.add(old).write_bytes(byte, length - old);
            data.add(length).write(0);
        }
        self.length = length;
        Ok(())
    }

    /// The content, without the terminator.
    pub fn as_mut_bytes(&mut self) -> &mut [u8] {
        let length = self.length;
        // SAFETY: the first length bytes of the storage are initialized, and
        // the exclusive borrow of self covers the slice's lifetime.
        unsafe { std::slice::from_raw_parts_mut(self.storage_mut_ptr(), length) }
    }

    // Start of the current storage, capacity() + 1 bytes long.
    fn storage_mut_ptr(&mut self) -> *mut u8 {
        if self.allocated == 0 {
            (&raw mut self.storage.inline).cast()
        } else {
            // SAFETY: a nonzero allocation size means the heap field was the
            // last one written.
            unsafe { self.storage.heap }.as_ptr()
        }
    }

    /// Insert `bytes` at the front: exactly `insert_at(0, bytes)`.
    pub fn insert_prefix(&mut self, bytes: &[u8]) -> Result<(), StringError> {
        self.insert_at(0, bytes)
    }

    /// Insert `bytes` before index `position`, which must not exceed the
    /// length. Growth follows `reserve`, so the new storage is obtained before
    /// the old is released, and on any error the string is unchanged. The
    /// shared borrow of `bytes` cannot overlap the exclusively borrowed string.
    pub fn insert_at(&mut self, position: usize, bytes: &[u8]) -> Result<(), StringError> {
        assert!(position <= self.length);
        let max_size = isize::MAX as usize - 1;
        if bytes.len() > max_size - self.length {
            return Err(match RuntimeError::new(b"basic_string::_M_replace") {
                Ok(message) => StringError::Length(message),
                Err(error) => StringError::Allocation(error),
            });
        }
        let length = self.length + bytes.len();
        self.reserve(length)?;
        let data = self.storage_mut_ptr();
        // SAFETY: reserve left capacity() >= length, so length + 1 bytes are
        // writable from data. The moved tail, from position through the
        // terminator, is initialized and ends at index length. bytes is a
        // disjoint shared borrow.
        unsafe {
            let at = data.add(position);
            at.copy_to(at.add(bytes.len()), self.length - position + 1);
            at.copy_from_nonoverlapping(bytes.as_ptr(), bytes.len());
        }
        self.length = length;
        Ok(())
    }

    /// Reserve `requested`, then let `operation` write the first
    /// `requested + 1` bytes of the storage (the old content first, the
    /// terminator slot last) and return the new length, at most `requested`.
    /// On heap storage the bytes after the old terminator are zeroed first;
    /// inline storage shows whatever its buffer held. On a reserve error the
    /// string is unchanged and `operation` is not called.
    pub fn resize_and_overwrite(
        &mut self,
        requested: usize,
        operation: impl FnOnce(&mut [u8]) -> usize,
    ) -> Result<(), StringError> {
        self.reserve(requested)?;
        let data = self.storage_mut_ptr();
        if self.allocated != 0 && requested > self.length {
            // SAFETY: capacity() >= requested, so indices length + 1 through
            // requested lie inside the heap storage.
            unsafe {
                data.add(self.length + 1)
                    .write_bytes(0, requested - self.length)
            };
        }
        // SAFETY: capacity() >= requested, so the storage has requested + 1
        // bytes, and all are initialized: inline storage always is, and on the
        // heap the length-plus-terminator prefix is and the bytes after it were
        // just zeroed. The exclusive borrow of self covers the window, through
        // which alone the storage is reached until it ends.
        let window = unsafe { std::slice::from_raw_parts_mut(data, requested + 1) };
        let length = operation(&mut *window);
        assert!(length <= requested);
        window[length] = 0;
        self.length = length;
        Ok(())
    }

    /// Truncate to `position`, keeping the storage. Only the terminator is
    /// written; the bytes after it are left as they are.
    pub fn erase_suffix(&mut self, position: usize) {
        assert!(position <= self.length);
        let data = self.storage_mut_ptr();
        // SAFETY: position <= length <= capacity(), inside the storage.
        unsafe { data.add(position).write(0) };
        self.length = position;
    }

    /// Replace the content by a copy of `bytes`, growing with the doubling
    /// rule (without copying the old content) when they do not fit.
    #[inline]
    pub fn assign(&mut self, bytes: &[u8]) -> Result<(), StringError> {
        let length = bytes.len();
        // capacity() <= MAX_LENGTH, so the length check can only fail when
        // the bytes do not fit.
        if length > self.capacity() {
            return self.assign_growing(bytes);
        }
        let data = self.storage_mut_ptr();
        // SAFETY: capacity() >= length, so the storage has room for the bytes
        // and the terminator; the shared borrow cannot overlap self.
        unsafe {
            data.copy_from_nonoverlapping(bytes.as_ptr(), length);
            data.add(length).write(0);
        }
        self.length = length;
        Ok(())
    }

    /// assign for bytes that do not fit: the length check, then a block by
    /// the doubling rule that receives only the new bytes; the old storage is
    /// released after the request.
    #[cold]
    fn assign_growing(&mut self, bytes: &[u8]) -> Result<(), StringError> {
        let length = bytes.len();
        if length > MAX_LENGTH {
            return Err(length_error(b"basic_string::_M_replace"));
        }
        let capacity = grown_capacity(length, self.capacity());
        // SAFETY: capacity <= MAX_LENGTH, so capacity + 1 is within
        // 1..=isize::MAX.
        let data = unsafe { allocate(capacity + 1) }?;
        // SAFETY: the new block has capacity + 1 >= length + 1 bytes; the
        // shared borrow of bytes cannot overlap it.
        unsafe {
            data.as_ptr()
                .copy_from_nonoverlapping(bytes.as_ptr(), length);
            data.as_ptr().add(length).write(0);
        }
        self.install(Block { data, capacity });
        self.length = length;
        Ok(())
    }

    /// Move assignment from a temporary. An inline source is copied into the
    /// current storage, which keeps its capacity. A heap source replaces the
    /// string: the old heap storage, if any, is released and the source's
    /// storage taken over.
    pub fn move_assign(&mut self, other: Self) {
        if other.allocated == 0 {
            self.copy_inline(&other);
        } else {
            *self = other;
        }
    }

    /// Move assignment from a named string. An inline source is copied into
    /// the current storage and then emptied. A heap source exchanges its whole
    /// storage with this string and is then emptied, so it keeps this string's
    /// former storage until it is dropped.
    pub fn move_assign_from(&mut self, other: &mut Self) {
        if other.allocated == 0 {
            self.copy_inline(other);
        } else {
            std::mem::swap(self, other);
        }
        other.erase_suffix(0);
    }

    /// Copy the content and terminator of the inline string `other` into
    /// the current storage.
    fn copy_inline(&mut self, other: &Self) {
        let length = other.length;
        debug_assert!(other.allocated == 0 && length <= INLINE_CAPACITY);
        let data = self.storage_mut_ptr();
        // SAFETY: other's length + 1 <= 16 bytes are initialized, and every
        // storage holds at least 16 bytes. The shared borrow of other cannot
        // overlap the exclusively borrowed self.
        unsafe { data.copy_from_nonoverlapping(other.storage_pointer(), length + 1) };
        self.length = length;
    }

    /// The address of the current storage: the inline area or the heap block.
    pub fn storage_pointer(&self) -> *const u8 {
        if self.allocated == 0 {
            (&raw const self.storage.inline).cast()
        } else {
            // SAFETY: a nonzero allocation size means the heap field was the
            // last one written.
            unsafe { self.storage.heap }.as_ptr()
        }
    }

    /// 15 inline, otherwise the allocation size − 1.
    pub fn capacity(&self) -> usize {
        if self.allocated == 0 {
            INLINE_CAPACITY
        } else {
            self.allocated - 1
        }
    }

    pub fn as_bytes(&self) -> &[u8] {
        // SAFETY: the first length bytes of the storage are initialized and
        // live while self is borrowed.
        unsafe { std::slice::from_raw_parts(self.storage_pointer(), self.length) }
    }

    /// The content and its terminator.
    pub fn as_bytes_with_nul(&self) -> &[u8] {
        // SAFETY: the first length + 1 bytes of the storage (the content and
        // the terminator) are initialized and live while self is borrowed.
        unsafe { std::slice::from_raw_parts(self.storage_pointer(), self.length + 1) }
    }

    /// The current C spelling, stopping at the first zero, even when the
    /// byte string contains more bytes before its final terminator.
    #[inline(always)]
    pub fn as_c_str(&self) -> &CStr {
        // SAFETY: the initialized storage is live for this shared borrow and
        // contains at least its terminating zero at offset self.length.
        unsafe { CStr::from_ptr(self.storage_pointer().cast()) }
    }

    /// Scan from the given byte offset through the first byte outside the
    /// selected class. The classifier must exclude the trailing NUL.
    #[inline(always)]
    pub fn scan_classified(
        &self,
        mut offset: usize,
        classes: &[u8; 256],
        mask: u8,
    ) -> (usize, u8, u8) {
        let text = self.as_bytes_with_nul();
        assert!(offset < text.len() && classes[0] & mask == 0);
        loop {
            // SAFETY: the start is in bounds and the final byte is NUL. Its
            // class stops the scan, so any byte that advances it has a successor.
            let byte = unsafe { *text.get_unchecked(offset) };
            let class = classes[byte as usize];
            if class & mask == 0 {
                return (offset, byte, class);
            }
            offset += 1;
        }
    }

    #[inline]
    pub fn push_back(&mut self, byte: u8) -> Result<(), StringError> {
        let length = self.length;
        if length == self.capacity() {
            return self.push_back_growing(byte);
        }
        let data = self.storage_mut_ptr();
        // SAFETY: capacity() > length, so indices length and length + 1 are in
        // the storage.
        unsafe {
            data.add(length).write(byte);
            data.add(length + 1).write(0);
        }
        self.length = length + 1;
        Ok(())
    }

    /// push_back on a full string: a creation length error at the maximum
    /// length, otherwise the growth with the byte and terminator written into
    /// the new block.
    #[cold]
    fn push_back_growing(&mut self, byte: u8) -> Result<(), StringError> {
        let length = self.length;
        if length == MAX_LENGTH {
            return Err(length_error(CREATE));
        }
        let block = self.grown_block(length + 1)?;
        // SAFETY: the block has capacity + 1 >= length + 2 bytes.
        unsafe {
            let data = block.data.as_ptr();
            data.add(length).write(byte);
            data.add(length + 1).write(0);
        }
        self.install(block);
        self.length = length + 1;
        Ok(())
    }
}

impl std::borrow::Borrow<[u8]> for ByteString {
    fn borrow(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl PartialEq for ByteString {
    fn eq(&self, other: &Self) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}

impl Eq for ByteString {}

impl PartialOrd for ByteString {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Lexicographic by unsigned byte, a proper prefix first, as the C++
/// `std::string` comparison orders.
impl Ord for ByteString {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_bytes().cmp(other.as_bytes())
    }
}

#[cfg(test)]
mod scan_tests {
    use super::ByteString;

    #[test]
    fn scans_stop_at_embedded_zero_and_at_the_terminator() {
        let mut classes = [0; 256];
        classes[usize::from(b'a')] = 1;
        let inline = ByteString::from_bytes(b"aa\0a").unwrap();
        assert_eq!(inline.scan_classified(0, &classes, 1), (2, 0, 0));
        assert_eq!(inline.scan_classified(3, &classes, 1), (4, 0, 0));
    }
}

#[cfg(test)]
mod thin_name_tests {
    use super::*;

    #[test]
    fn thin_c_str_keeps_the_full_allocation_and_first_terminator() {
        static NAME: StaticCStr = StaticCStr::new(c"__builtin_choose_expr");
        assert_eq!(NAME.as_c_str(), c"__builtin_choose_expr");
        assert_eq!(NAME.as_ptr(), NAME.as_c_str().as_ptr());
        let local = [b'a', b'b', b'c', b'd', 0];
        let raw = CStr::from_bytes_with_nul(&local).unwrap();
        let thin = BorrowedCStr::new(raw);
        assert_eq!(thin.as_ptr(), local.as_ptr().cast());
        assert_eq!(thin.as_c_str().to_bytes(), &local[..4]);
        assert_eq!(
            size_of::<Option<BorrowedCStr<'_>>>(),
            size_of::<*const c_char>()
        );
        let short = ByteString::from_bytes(b"A\0unterminated").unwrap();
        let long = ByteString::from_bytes(b"arena-sized label\0and trailing data").unwrap();
        assert_eq!(short.as_c_str(), c"A");
        assert_eq!(long.as_c_str(), c"arena-sized label");
    }
}
