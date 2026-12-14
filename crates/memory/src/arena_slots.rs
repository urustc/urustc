// SPDX-License-Identifier: Apache-2.0
//! A reentrant arena member. Each borrow ends before another demand.

use super::arena_h::{Arena, Mark};
use super::storage_slot::StorageSlot;
use super::{BadAlloc, CppDefault};
use std::mem::MaybeUninit;

impl StorageSlot<Arena> {
    /// Arena::bytes_reserved.
    #[inline(always)]
    pub fn bytes_reserved(&self) -> usize {
        // SAFETY: a shared read of the arena record while no reference into
        // the contents is live (the type's contract); a number leaves.
        unsafe { (*self.raw()).bytes_reserved() }
    }

    /// Arena::mark, by copy.
    #[inline(always)]
    pub fn mark(&self) -> Mark {
        // SAFETY: a shared read of the arena record while no reference into
        // the contents is live (the type's contract); the mark leaves by copy.
        unsafe { (*self.raw()).mark() }
    }

    /// Arena::allocate: the same request and failure. The storage leaves as
    /// a raw pointer, so no borrow of the arena remains.
    #[inline(always)]
    pub fn allocate(&self, size: usize, alignment: usize) -> Result<*mut u8, BadAlloc> {
        // SAFETY: an exclusive borrow of the arena record for the call only,
        // while no other reference into the contents is live (the type's
        // contract); a new block calls just the global allocator.
        unsafe { (*self.raw()).allocate(size, alignment) }
    }

    /// Arena::allocate_array: the same request and failure. Allocates raw
    /// storage under a brief borrow, then runs `T::cpp_default()` after the
    /// borrow ends so reentrant defaults stay sound.
    #[inline(always)]
    pub fn allocate_array<T: CppDefault>(&self, count: usize) -> Result<*mut T, BadAlloc> {
        const {
            assert!(
                !std::mem::needs_drop::<T>(),
                "arena objects are not destroyed"
            );
        }
        let actual = if count == 0 { 1 } else { count };
        let size = std::mem::size_of::<T>()
            .checked_mul(actual)
            .ok_or(BadAlloc)?;
        let storage = self
            .allocate(size, std::mem::align_of::<T>())?
            .cast::<MaybeUninit<T>>();
        for i in 0..actual {
            let value = T::cpp_default();
            // SAFETY: `storage` holds `actual` fresh aligned slots in the
            // arena, disjoint from any other allocation.
            unsafe { storage.add(i).write(value) };
        }
        Ok(storage.cast())
    }

    /// Arena::copy_bytes: copies `text` and a trailing NUL, returning the
    /// copied bytes' address.
    #[inline(always)]
    pub fn copy_bytes(&self, text: &[u8]) -> Result<*const u8, BadAlloc> {
        // SAFETY: short exclusive borrow running only bump-allocation and memcpy.
        unsafe { (*self.raw()).copy_bytes(text) }
    }

    /// Arena::rewind.
    ///
    /// # Safety
    /// Arena::rewind's contract: mark comes from this arena and is still
    /// reachable, and nothing allocated after it is used again.
    #[inline(always)]
    pub unsafe fn rewind(&self, mark: &Mark) {
        // SAFETY: an exclusive borrow of the arena record for the call only,
        // while no other reference into the contents is live (the type's
        // contract); mark is the caller's promise. Freeing blocks calls just
        // the global allocator.
        unsafe { (*self.raw()).rewind(mark) }
    }
}

/// A published NUL-terminated spelling and its adjacent length and hash.
/// The hash occupies the source record's next word without introducing padding
/// before its remaining fields. The length counts bytes independently of the
/// first NUL, as it does in the identifier table.
#[repr(C)]
pub struct HashedSpelling {
    text: *const u8,
    length: u32,
    hash: u32,
}

impl HashedSpelling {
    /// Empty NUL-terminated static spelling with hash 0.
    pub const EMPTY: Self = Self {
        text: c"".as_ptr().cast(),
        length: 0,
        hash: 0,
    };

    /// # Safety
    /// text points to length readable bytes, followed at or after length by
    /// a NUL in the same allocation. The complete range through that NUL
    /// remains initialized and immutable for every use of the record.
    #[inline(always)]
    pub unsafe fn from_raw(text: *const u8, length: u32, hash: u32) -> Self {
        Self { text, length, hash }
    }

    /// Use a static C spelling with the independently recorded prefix length.
    pub fn from_static(text: &'static std::ffi::CStr, length: u32, hash: u32) -> Self {
        assert!(length as usize <= text.to_bytes().len());
        Self {
            text: text.as_ptr().cast(),
            length,
            hash,
        }
    }

    #[inline(always)]
    pub const fn as_ptr(&self) -> *const u8 {
        self.text
    }

    #[inline(always)]
    pub const fn length(&self) -> u32 {
        self.length
    }

    #[inline(always)]
    pub const fn length_key(&self) -> *const u32 {
        &raw const self.length
    }

    #[inline(always)]
    pub const fn hash(&self) -> u32 {
        self.hash
    }

    #[inline(always)]
    pub fn bytes(&self) -> &[u8] {
        // SAFETY: the spelling invariant covers its entire recorded length.
        unsafe { std::slice::from_raw_parts(self.text, self.length as usize) }
    }

    #[inline(always)]
    pub fn cstr_from(&self, start: usize) -> &std::ffi::CStr {
        assert!(start <= self.length as usize);
        // SAFETY: start is in the spelling and the same live allocation
        // contains a NUL at or after it. Ignore any NUL preceding start.
        unsafe { std::ffi::CStr::from_ptr(self.text.add(start).cast()) }
    }
}
const _: () = assert!(std::mem::size_of::<HashedSpelling>() == crate::host_layout(12, 16));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArenaTextRecord {
    text: *const u8,
    length: u32,
}

/// Arena-backed byte records with a separate dense index. Every indexed
/// record names push's arena copy of its bytes. Only rewind can release a
/// copy early and it clears every record first. Moving the owner leaves the
/// text blocks in place. The field order retains the original destruction
/// order, and release_records lets the containing owner release records
/// before its arena when explicitly required.
pub struct ArenaTextRecords {
    arena: Arena,
    start: Mark,
    texts: Vec<ArenaTextRecord>,
}
impl ArenaTextRecords {
    /// The members' initializers: an empty arena, its mark and no records.
    pub fn new() -> Self {
        let arena = Arena::new();
        let start = arena.mark();
        Self {
            arena,
            start,
            texts: Vec::new(),
        }
    }
    /// Establish the reset mark after the owner's initial byte request.
    pub fn start(&mut self) -> Result<(), BadAlloc> {
        if let Err(error) = self.arena.allocate(1, 1) {
            std::hint::cold_path();
            return Err(error);
        }
        self.start = self.arena.mark();
        Ok(())
    }
    pub fn len(&self) -> usize {
        self.texts.len()
    }
    pub fn is_empty(&self) -> bool {
        self.texts.is_empty()
    }
    pub fn capacity(&self) -> usize {
        self.texts.capacity()
    }
    pub fn arena_bytes_reserved(&self) -> usize {
        self.arena.bytes_reserved()
    }
    /// Copy the bytes and their terminator, then append a record.
    pub fn push(&mut self, text: &[u8]) -> Result<(), BadAlloc> {
        let copied = match self.arena.copy_bytes(text) {
            Ok(copied) => copied,
            Err(error) => {
                std::hint::cold_path();
                return Err(error);
            }
        };
        super::vector::push(
            &mut self.texts,
            ArenaTextRecord {
                text: copied,
                length: text.len() as u32,
            },
        )
    }
    /// reset's `texts_.clear()`.
    pub fn clear(&mut self) {
        self.texts.clear();
    }
    /// reset's `arena_.rewind(arena_start_)`. The records name storage the
    /// rewind releases, so none may survive it: reset has cleared them
    /// already, and clearing an empty vector again has no effect.
    pub fn rewind(&mut self) {
        self.texts.clear();
        // SAFETY: start is a mark of this arena (new or start took it, and
        // nothing else writes the private field) and the arena is rewound only
        // to it, so it stays reachable; no record is left, and nothing but the
        // records keeps a pointer into the arena (push stores each copy only
        // there), so nothing addresses the released storage.
        unsafe { self.arena.rewind(&self.start) }
    }
    /// The destructor's release of texts_, before the arena's own.
    pub fn release_records(&mut self) {
        drop(std::mem::take(&mut self.texts));
    }
    /// The bytes of record `index` (a NUL follows them in the arena).
    #[inline(always)]
    pub fn get(&self, index: usize) -> &[u8] {
        let text = &self.texts[index];
        // SAFETY: by the ArenaTextRecords invariant the record names push's arena copy
        // of its length bytes, which stays allocated while the record is in
        // texts; the result borrows self, so no rewind or drop can release it
        // first.
        unsafe { std::slice::from_raw_parts(text.text, text.length as usize) }
    }
}

impl Default for ArenaTextRecords {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retained_byte_records_keep_scope_and_reset_mark() {
        assert_eq!(size_of::<ArenaTextRecord>(), 16);
        assert_eq!(align_of::<ArenaTextRecord>(), 8);
        assert_eq!(size_of::<ArenaTextRecords>(), 80);
        let mut a = ArenaTextRecords::new();
        let mut b = ArenaTextRecords::new();
        a.start().unwrap();
        let initial = a.arena_bytes_reserved();
        a.push(b"").unwrap();
        a.push(b"has\0zero").unwrap();
        assert_eq!(a.get(0), b"");
        assert_eq!(a.get(1), b"has\0zero");
        let large = vec![9; 1 << 18];
        a.push(&large).unwrap();
        assert!(a.arena_bytes_reserved() > initial);
        assert_eq!(a.get(2), large);
        std::mem::swap(&mut a, &mut b);
        assert_eq!(b.get(1), b"has\0zero");
        let capacity = b.capacity();
        b.clear();
        assert!(b.is_empty());
        assert_eq!(b.capacity(), capacity);
        b.rewind();
        assert_eq!(b.arena_bytes_reserved(), initial);
        assert_eq!(b.capacity(), capacity);
        b.push(b"after rewind").unwrap();
        assert_eq!(b.get(0), b"after rewind");
        b.release_records();
        assert!(b.is_empty());
        assert_eq!(b.capacity(), 0);
        b.rewind();
    }
}
