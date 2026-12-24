// SPDX-License-Identifier: Apache-2.0
//! Lifetime-branded dense index spaces, slices, bounded stacks, monotonic tables,
//! and verified compressed sparse row (CSR) graphs.
//!
//! Callers establish dense-index extents once at pass or scope entry and obtain
//! opaque [`ValidIdx`] / [`OptIdx`] tokens whose lifetime brand `'id` is invariant
//! and generative (`for<'id>`). Indexing matching [`DenseSlice`], [`DenseSliceMut`],
//! [`MonotonicVec`], or [`VerifiedCsr`] views with a branded token needs no per-access
//! bounds test in release builds while remaining 100% memory-safe and Miri-verified
//! under both Stacked Borrows and Tree Borrows.
//!
//! All vector-backed helpers wrap caller-supplied `&mut Vec<_>` buffers directly
//! through [`crate::vector`] so pooled capacities, allocation request order, and
//! `BadAlloc` handling remain identical to the original C++ containers.

use crate::BadAlloc;
use crate::CppDefault;
use crate::flat_map_h::{FlatMap, FlatMapHash};
use crate::sequence;
use crate::vector;
use std::marker::PhantomData;
use std::ops::{Index, IndexMut};

/// Invariant lifetime brand preventing indices from two distinct scopes from unifying.
type Brand<'id> = PhantomData<fn(&'id ()) -> &'id ()>;

/// Sentinel value matching LowIR's `kNoId` (`u32::MAX`).
pub const NO_INDEX: u32 = u32::MAX;

/// Internal bound sentinel marking an uncommitted [`OwnedCsr`].
const INVALID_BOUND: u32 = u32::MAX;

#[cold]
#[inline(never)]
fn index_space_too_large(len: usize) -> ! {
    panic!("dense index space length {len} exceeds u32::MAX sentinel bound");
}

#[cold]
#[inline(never)]
fn index_oob(raw: u32, len: usize) -> ! {
    panic!("dense index {raw} out of bounds for length {len}");
}

#[cold]
#[inline(never)]
fn invalid_link_panic(raw: u32, len: usize) -> ! {
    panic!("invalid dense link {raw} for length {len} (expected < len or u32::MAX)");
}

#[cold]
#[inline(never)]
fn slice_too_short(slice_len: usize, space_len: usize) -> ! {
    panic!("slice length {slice_len} is smaller than dense index space {space_len}");
}

#[cold]
#[inline(never)]
fn invalid_range_panic(start: u32, end: u32, len: usize) -> ! {
    panic!("invalid dense index range {start}..{end} for length {len}");
}

#[cold]
#[inline(never)]
fn invalid_csr_panic(msg: &str) -> ! {
    panic!("invalid CSR invariant: {msg}");
}

/// Proves the existence of a fixed dense index range `0..len` with
/// `len <= u32::MAX as usize`, so every valid index fits in `u32` and is
/// strictly less than [`NO_INDEX`] (`u32::MAX`).
#[derive(Clone, Copy)]
pub struct IndexSpace<'id> {
    len: usize,
    _brand: Brand<'id>,
}

/// A `u32` index proven `< len` of the matching `'id` space or monotonic table.
/// Layout is guaranteed identical to `u32`.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ValidIdx<'id> {
    raw: u32,
    _brand: Brand<'id>,
}

/// Compact optional [`ValidIdx`] using [`NO_INDEX`] (`u32::MAX`) as `None`.
/// Layout is guaranteed identical to `u32` (4 bytes, 4-byte aligned).
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OptIdx<'id> {
    raw: u32,
    _brand: Brand<'id>,
}

const _: () = {
    assert!(std::mem::size_of::<ValidIdx<'static>>() == 4);
    assert!(std::mem::align_of::<ValidIdx<'static>>() == 4);
    assert!(std::mem::size_of::<OptIdx<'static>>() == 4);
    assert!(std::mem::align_of::<OptIdx<'static>>() == 4);
};

impl<'id> ValidIdx<'id> {
    #[inline(always)]
    pub const fn raw(self) -> u32 {
        self.raw
    }

    #[inline(always)]
    pub const fn usize(self) -> usize {
        self.raw as usize
    }

    #[inline(always)]
    pub const fn opt(self) -> OptIdx<'id> {
        OptIdx {
            raw: self.raw,
            _brand: self._brand,
        }
    }
}

impl<'id> OptIdx<'id> {
    pub const NONE: Self = Self {
        raw: NO_INDEX,
        _brand: PhantomData,
    };

    #[inline(always)]
    pub const fn some(idx: ValidIdx<'id>) -> Self {
        Self {
            raw: idx.raw,
            _brand: idx._brand,
        }
    }

    #[inline(always)]
    pub const fn get(self) -> Option<ValidIdx<'id>> {
        if self.raw != NO_INDEX {
            Some(ValidIdx {
                raw: self.raw,
                _brand: self._brand,
            })
        } else {
            None
        }
    }

    #[inline(always)]
    pub const fn is_some(self) -> bool {
        self.raw != NO_INDEX
    }

    #[inline(always)]
    pub const fn is_none(self) -> bool {
        self.raw == NO_INDEX
    }

    #[inline(always)]
    pub const fn raw(self) -> u32 {
        self.raw
    }

    /// Unwrap a proven-present optional index, panicking out-of-line on `NONE`.
    #[inline(always)]
    pub fn expect_valid(self) -> ValidIdx<'id> {
        if self.raw != NO_INDEX {
            ValidIdx {
                raw: self.raw,
                _brand: self._brand,
            }
        } else {
            index_oob(NO_INDEX, 0)
        }
    }
}

impl<'id> Default for OptIdx<'id> {
    #[inline(always)]
    fn default() -> Self {
        Self::NONE
    }
}

/// Iterator over a contiguous validated subrange `start..end` of an [`IndexSpace`].
#[derive(Clone, Copy)]
pub struct IndexRange<'id> {
    next: u32,
    end: u32,
    _brand: Brand<'id>,
}

impl<'id> IndexRange<'id> {
    #[inline(always)]
    pub const fn len(&self) -> usize {
        self.end.wrapping_sub(self.next) as usize
    }

    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.next == self.end
    }

    #[inline(always)]
    pub const fn raw_start(&self) -> u32 {
        self.next
    }

    #[inline(always)]
    pub const fn raw_end(&self) -> u32 {
        self.end
    }
}

impl<'id> Iterator for IndexRange<'id> {
    type Item = ValidIdx<'id>;

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        if self.next < self.end {
            let raw = self.next;
            self.next = raw.wrapping_add(1);
            Some(ValidIdx {
                raw,
                _brand: self._brand,
            })
        } else {
            None
        }
    }

    #[inline(always)]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.len();
        (n, Some(n))
    }
}

impl<'id> DoubleEndedIterator for IndexRange<'id> {
    #[inline(always)]
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.next < self.end {
            let raw = self.end.wrapping_sub(1);
            self.end = raw;
            Some(ValidIdx {
                raw,
                _brand: self._brand,
            })
        } else {
            None
        }
    }
}

impl<'id> ExactSizeIterator for IndexRange<'id> {}

impl IndexSpace<'_> {
    /// Introduce a fresh invariant dense index space `0..len`.
    #[inline(always)]
    pub fn with<R>(len: usize, f: impl for<'id> FnOnce(IndexSpace<'id>) -> R) -> R {
        if len >= NO_INDEX as usize {
            index_space_too_large(len);
        }
        f(IndexSpace {
            len,
            _brand: PhantomData,
        })
    }

    /// Introduce two distinct invariant dense index spaces without extra nesting.
    #[inline(always)]
    pub fn with2<R>(
        len0: usize,
        len1: usize,
        f: impl for<'a, 'b> FnOnce(IndexSpace<'a>, IndexSpace<'b>) -> R,
    ) -> R {
        Self::with(len0, |s0| Self::with(len1, |s1| f(s0, s1)))
    }

    /// Introduce three distinct invariant dense index spaces without extra nesting.
    #[inline(always)]
    pub fn with3<R>(
        len0: usize,
        len1: usize,
        len2: usize,
        f: impl for<'a, 'b, 'c> FnOnce(IndexSpace<'a>, IndexSpace<'b>, IndexSpace<'c>) -> R,
    ) -> R {
        Self::with(len0, |s0| {
            Self::with(len1, |s1| Self::with(len2, |s2| f(s0, s1, s2)))
        })
    }

    /// Introduce four distinct invariant dense index spaces without extra nesting.
    #[inline(always)]
    pub fn with4<R>(
        len0: usize,
        len1: usize,
        len2: usize,
        len3: usize,
        f: impl for<'a, 'b, 'c, 'd> FnOnce(
            IndexSpace<'a>,
            IndexSpace<'b>,
            IndexSpace<'c>,
            IndexSpace<'d>,
        ) -> R,
    ) -> R {
        Self::with(len0, |s0| {
            Self::with(len1, |s1| {
                Self::with(len2, |s2| Self::with(len3, |s3| f(s0, s1, s2, s3)))
            })
        })
    }

    /// Introduce five distinct invariant dense index spaces without extra nesting.
    #[inline(always)]
    pub fn with5<R>(
        len0: usize,
        len1: usize,
        len2: usize,
        len3: usize,
        len4: usize,
        f: impl for<'a, 'b, 'c, 'd, 'e> FnOnce(
            IndexSpace<'a>,
            IndexSpace<'b>,
            IndexSpace<'c>,
            IndexSpace<'d>,
            IndexSpace<'e>,
        ) -> R,
    ) -> R {
        Self::with(len0, |s0| {
            Self::with(len1, |s1| {
                Self::with(len2, |s2| {
                    Self::with(len3, |s3| Self::with(len4, |s4| f(s0, s1, s2, s3, s4)))
                })
            })
        })
    }
}

impl<'id> IndexSpace<'id> {
    #[inline(always)]
    pub const fn len(self) -> usize {
        self.len
    }

    #[inline(always)]
    pub const fn len_u32(self) -> u32 {
        self.len as u32
    }

    #[inline(always)]
    pub const fn is_empty(self) -> bool {
        self.len == 0
    }

    /// Check whether `raw` is inside `0..self.len()`.
    #[inline(always)]
    pub const fn get(self, raw: u32) -> Option<ValidIdx<'id>> {
        if (raw as usize) < self.len {
            Some(ValidIdx {
                raw,
                _brand: self._brand,
            })
        } else {
            None
        }
    }

    /// Validate `raw < self.len()`, aborting via a single cold path if out of bounds.
    #[inline(always)]
    pub fn expect(self, raw: u32) -> ValidIdx<'id> {
        if (raw as usize) < self.len {
            ValidIdx {
                raw,
                _brand: self._brand,
            }
        } else {
            index_oob(raw, self.len)
        }
    }

    /// Validate a linked-list / optional dense ID where `u32::MAX` (`kNoId`) is the
    /// sentinel and any other value must be `< self.len()`.
    ///
    /// In loops (`while let Some(idx) = space.link(i)`), the hot taken path executes
    /// a single unsigned comparison (`raw < len`), matching C++ `i != kNoId`.
    #[inline(always)]
    pub fn link(self, raw: u32) -> Option<ValidIdx<'id>> {
        if (raw as usize) < self.len {
            Some(ValidIdx {
                raw,
                _brand: self._brand,
            })
        } else if raw == NO_INDEX {
            None
        } else {
            invalid_link_panic(raw, self.len)
        }
    }

    /// Fast dense-IR link step matching `InstructionWindow::link`: executes a single
    /// unsigned comparison (`raw < len`) with zero cold panic stub in release builds,
    /// while asserting `raw == NO_INDEX` when `debug_assertions` are enabled.
    #[inline(always)]
    pub fn next_link(self, raw: u32) -> Option<ValidIdx<'id>> {
        if (raw as usize) < self.len {
            Some(ValidIdx {
                raw,
                _brand: self._brand,
            })
        } else {
            debug_assert!(
                raw == NO_INDEX,
                "invalid non-sentinel link index {raw} (len = {})",
                self.len
            );
            None
        }
    }

    /// Validate `raw` as either a valid index or [`NO_INDEX`], returning [`OptIdx`].
    #[inline(always)]
    pub fn link_opt(self, raw: u32) -> OptIdx<'id> {
        match self.link(raw) {
            Some(idx) => idx.opt(),
            None => OptIdx::NONE,
        }
    }

    /// Iterate all indices `0..self.len()` as [`ValidIdx`].
    #[inline(always)]
    pub const fn iter(self) -> IndexRange<'id> {
        IndexRange {
            next: 0,
            end: self.len as u32,
            _brand: self._brand,
        }
    }

    /// Validate `start <= end && (end as usize) <= self.len()` once and return an iterator.
    #[inline(always)]
    pub fn range(self, start: u32, end: u32) -> IndexRange<'id> {
        if start <= end && (end as usize) <= self.len {
            IndexRange {
                next: start,
                end,
                _brand: self._brand,
            }
        } else {
            invalid_range_panic(start, end, self.len)
        }
    }

    /// Borrow a shared slice covering at least `self.len()` elements.
    #[inline(always)]
    pub fn slice<'a, T>(self, data: &'a [T]) -> DenseSlice<'id, 'a, T> {
        if data.len() < self.len {
            slice_too_short(data.len(), self.len);
        }
        // SAFETY: `self.len <= data.len()` was just verified above.
        let trimmed = unsafe { data.get_unchecked(..self.len) };
        DenseSlice {
            data: trimmed,
            _brand: self._brand,
        }
    }

    /// Borrow a mutable slice covering at least `self.len()` elements.
    #[inline(always)]
    pub fn slice_mut<'a, T>(self, data: &'a mut [T]) -> DenseSliceMut<'id, 'a, T> {
        if data.len() < self.len {
            slice_too_short(data.len(), self.len);
        }
        // SAFETY: `self.len <= data.len()` was just verified above.
        let trimmed = unsafe { data.get_unchecked_mut(..self.len) };
        DenseSliceMut {
            data: trimmed,
            _brand: self._brand,
        }
    }

    /// Validate that every entry of `raw` lies in `0..self.len()` and view it as `&[ValidIdx]`.
    #[inline]
    pub fn validate_slice<'a>(self, raw: &'a [u32]) -> &'a [ValidIdx<'id>] {
        for &v in raw {
            if (v as usize) >= self.len {
                index_oob(v, self.len);
            }
        }
        // SAFETY: ValidIdx<'id> is #[repr(transparent)] over u32 with identical size and
        // alignment, and every element was verified `< self.len` above.
        unsafe { std::slice::from_raw_parts(raw.as_ptr().cast::<ValidIdx<'id>>(), raw.len()) }
    }

    /// Validate that every entry of `raw` is either `< self.len()` or `NO_INDEX`, viewing
    /// the slice as `&[OptIdx]`.
    #[inline]
    pub fn validate_opt_slice<'a>(self, raw: &'a [u32]) -> &'a [OptIdx<'id>] {
        for &v in raw {
            if (v as usize) >= self.len && v != NO_INDEX {
                invalid_link_panic(v, self.len);
            }
        }
        // SAFETY: OptIdx<'id> is #[repr(transparent)] over u32 with identical size and
        // alignment, and every element was verified `< self.len` or `NO_INDEX` above.
        unsafe { std::slice::from_raw_parts(raw.as_ptr().cast::<OptIdx<'id>>(), raw.len()) }
    }

    /// Assign a pooled `Vec<u32>` to `self.len()` copies of [`NO_INDEX`] and borrow it
    /// as a mutable dense table of [`OptIdx<'val>`] with zero extra allocations.
    #[inline]
    pub fn assign_opt_table<'a, 'val>(
        self,
        _val_space: IndexSpace<'val>,
        storage: &'a mut Vec<u32>,
    ) -> Result<DenseSliceMut<'id, 'a, OptIdx<'val>>, BadAlloc> {
        vector::assign(storage, self.len, NO_INDEX)?;
        let raw: &'a mut [u32] = storage.as_mut_slice();
        debug_assert_eq!(raw.len(), self.len);
        // SAFETY: OptIdx<'val> is #[repr(transparent)] over u32 with identical layout.
        // Every element was initialized to NO_INDEX (OptIdx::NONE) above, and `storage`
        // is exclusively borrowed for `'a`, so only valid OptIdx<'val> values can be written.
        let slice = unsafe {
            std::slice::from_raw_parts_mut(raw.as_mut_ptr().cast::<OptIdx<'val>>(), self.len)
        };
        Ok(DenseSliceMut {
            data: slice,
            _brand: self._brand,
        })
    }

    /// Assign a pooled `Vec<u32>` to `self.len()` copies of `init` and borrow it
    /// as a mutable dense table of [`ValidIdx<'val>`] with zero extra allocations.
    #[inline]
    pub fn assign_valid_table<'a, 'val>(
        self,
        init: ValidIdx<'val>,
        storage: &'a mut Vec<u32>,
    ) -> Result<DenseSliceMut<'id, 'a, ValidIdx<'val>>, BadAlloc> {
        vector::assign(storage, self.len, init.raw)?;
        let raw: &'a mut [u32] = storage.as_mut_slice();
        debug_assert_eq!(raw.len(), self.len);
        // SAFETY: ValidIdx<'val> is #[repr(transparent)] over u32 with identical layout.
        // Every element was initialized to the proven-valid `init.raw` above, and `storage`
        // is exclusively borrowed for `'a`.
        let slice = unsafe {
            std::slice::from_raw_parts_mut(raw.as_mut_ptr().cast::<ValidIdx<'val>>(), self.len)
        };
        Ok(DenseSliceMut {
            data: slice,
            _brand: self._brand,
        })
    }

    /// Assign a pooled `Vec<u32>` to `self.len()` zeros (exact `vector::assign(..., 0)`
    /// parity) and borrow it as a mutable dense table of [`ValidIdx<'val>`].
    /// Panics only if `self.len() > 0` while `val_space` is empty.
    #[inline]
    pub fn assign_zero_valid_table<'a, 'val>(
        self,
        val_space: IndexSpace<'val>,
        storage: &'a mut Vec<u32>,
    ) -> Result<DenseSliceMut<'id, 'a, ValidIdx<'val>>, BadAlloc> {
        if self.len > 0 && val_space.is_empty() {
            index_oob(0, 0);
        }
        vector::assign(storage, self.len, 0)?;
        let raw: &'a mut [u32] = storage.as_mut_slice();
        debug_assert_eq!(raw.len(), self.len);
        // SAFETY: ValidIdx<'val> is #[repr(transparent)] over u32 with identical layout.
        // Either `self.len == 0` (empty slice) or `0 < val_space.len()`, so every element
        // initialized to `0` is a valid `ValidIdx<'val>`.
        let slice = unsafe {
            std::slice::from_raw_parts_mut(raw.as_mut_ptr().cast::<ValidIdx<'val>>(), self.len)
        };
        Ok(DenseSliceMut {
            data: slice,
            _brand: self._brand,
        })
    }

    /// Clear a pooled `Vec<u32>` (preserving capacity) and borrow it as a [`BoundedVec`]
    /// holding only proven-valid indices of this space.
    #[inline(always)]
    pub fn bounded_vec<'a>(self, storage: &'a mut Vec<u32>) -> BoundedVec<'id, 'a> {
        storage.clear();
        BoundedVec {
            buf: storage,
            _brand: self._brand,
        }
    }

    /// Assign a pooled `Vec<(u32, T)>` to a single validated `(first, val)` entry
    /// (preserving exact `vector::assign(..., 1, ...)` allocation order) and borrow
    /// it as a [`BoundedPairVec`].
    #[inline(always)]
    pub fn bounded_pair_vec_with_one<'a, T: Copy>(
        self,
        storage: &'a mut Vec<(u32, T)>,
        first: ValidIdx<'id>,
        val: T,
    ) -> Result<BoundedPairVec<'id, 'a, T>, BadAlloc> {
        vector::assign(storage, 1, (first.raw, val))?;
        Ok(BoundedPairVec {
            buf: storage,
            _brand: self._brand,
        })
    }
}

/// Pooled `Vec<(u32, T)>` wrapper whose first tuple elements are all proven
/// [`ValidIdx<'id>`] values, preserving exact C++ stack allocation order with
/// zero re-validation on pop or `last_mut`.
pub struct BoundedPairVec<'id, 'a, T> {
    buf: &'a mut Vec<(u32, T)>,
    _brand: Brand<'id>,
}

impl<'id, T> BoundedPairVec<'id, '_, T> {
    #[inline(always)]
    pub fn push(&mut self, idx: ValidIdx<'id>, val: T) -> Result<(), BadAlloc> {
        vector::push(self.buf, (idx.raw, val))
    }

    #[inline(always)]
    pub fn pop(&mut self) -> Option<(ValidIdx<'id>, T)> {
        self.buf.pop().map(|(raw, val)| {
            (
                ValidIdx {
                    raw,
                    _brand: self._brand,
                },
                val,
            )
        })
    }

    #[inline(always)]
    pub fn last_mut(&mut self) -> Option<(ValidIdx<'id>, &mut T)> {
        let brand = self._brand;
        self.buf.last_mut().map(|(raw, val)| {
            (
                ValidIdx {
                    raw: *raw,
                    _brand: brand,
                },
                val,
            )
        })
    }
}

/// Shared slice whose length equals the matching [`IndexSpace<'id>`].
pub struct DenseSlice<'id, 'a, T> {
    data: &'a [T],
    _brand: Brand<'id>,
}

impl<T> Clone for DenseSlice<'_, '_, T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for DenseSlice<'_, '_, T> {}

impl<'id, 'a, T> DenseSlice<'id, 'a, T> {
    #[inline(always)]
    pub const fn len(self) -> usize {
        self.data.len()
    }

    #[inline(always)]
    pub const fn is_empty(self) -> bool {
        self.data.is_empty()
    }

    #[inline(always)]
    pub const fn as_slice(self) -> &'a [T] {
        self.data
    }

    /// Return `&'a T` keeping the full underlying slice lifetime `'a`.
    #[inline(always)]
    pub fn get_ref(self, idx: ValidIdx<'id>) -> &'a T {
        debug_assert!(idx.usize() < self.data.len());
        // SAFETY: `idx` was minted by the matching invariant `IndexSpace<'id>` whose
        // length equals `self.data.len()`.
        unsafe { self.data.get_unchecked(idx.usize()) }
    }

    #[inline(always)]
    pub fn iter(self) -> std::slice::Iter<'a, T> {
        self.data.iter()
    }
}

impl<'id, T> Index<ValidIdx<'id>> for DenseSlice<'id, '_, T> {
    type Output = T;

    #[inline(always)]
    fn index(&self, idx: ValidIdx<'id>) -> &Self::Output {
        debug_assert!(idx.usize() < self.data.len());
        // SAFETY: `idx` was minted by the matching invariant `IndexSpace<'id>` whose
        // length equals `self.data.len()`.
        unsafe { self.data.get_unchecked(idx.usize()) }
    }
}

/// Mutable slice whose length equals the matching [`IndexSpace<'id>`].
pub struct DenseSliceMut<'id, 'a, T> {
    data: &'a mut [T],
    _brand: Brand<'id>,
}

impl<'id, 'a, T> DenseSliceMut<'id, 'a, T> {
    #[inline(always)]
    pub fn len(&self) -> usize {
        self.data.len()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    #[inline(always)]
    pub fn as_slice(&self) -> &[T] {
        self.data
    }

    #[inline(always)]
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        self.data
    }

    #[inline(always)]
    pub fn as_ref(&self) -> DenseSlice<'id, '_, T> {
        DenseSlice {
            data: self.data,
            _brand: self._brand,
        }
    }

    #[inline(always)]
    pub fn into_shared(self) -> DenseSlice<'id, 'a, T> {
        DenseSlice {
            data: self.data,
            _brand: self._brand,
        }
    }

    #[inline(always)]
    pub fn fill(&mut self, value: T)
    where
        T: Clone,
    {
        self.data.fill(value);
    }
}

impl<'id, T> Index<ValidIdx<'id>> for DenseSliceMut<'id, '_, T> {
    type Output = T;

    #[inline(always)]
    fn index(&self, idx: ValidIdx<'id>) -> &Self::Output {
        debug_assert!(idx.usize() < self.data.len());
        // SAFETY: `idx` was minted by the matching invariant `IndexSpace<'id>` whose
        // length equals `self.data.len()`.
        unsafe { self.data.get_unchecked(idx.usize()) }
    }
}

impl<'id, T> IndexMut<ValidIdx<'id>> for DenseSliceMut<'id, '_, T> {
    #[inline(always)]
    fn index_mut(&mut self, idx: ValidIdx<'id>) -> &mut Self::Output {
        debug_assert!(idx.usize() < self.data.len());
        // SAFETY: `idx` was minted by the matching invariant `IndexSpace<'id>` whose
        // length equals `self.data.len()`.
        unsafe { self.data.get_unchecked_mut(idx.usize()) }
    }
}

/// Pooled `Vec<u32>` wrapper holding only proven [`ValidIdx<'id>`] elements.
///
/// Clears the underlying vector on construction while keeping heap capacity,
/// and delegates pushes to [`crate::vector::push`] for exact `BadAlloc` and
/// growth parity.
pub struct BoundedVec<'id, 'a> {
    buf: &'a mut Vec<u32>,
    _brand: Brand<'id>,
}

impl<'id, 'a> BoundedVec<'id, 'a> {
    #[inline(always)]
    pub fn len(&self) -> usize {
        self.buf.len()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    #[inline(always)]
    pub fn clear(&mut self) {
        self.buf.clear();
    }

    #[inline(always)]
    pub fn truncate(&mut self, len: usize) {
        self.buf.truncate(len);
    }

    #[inline(always)]
    pub fn push(&mut self, idx: ValidIdx<'id>) -> Result<(), BadAlloc> {
        vector::push(self.buf, idx.raw)
    }

    #[inline(always)]
    pub fn pop(&mut self) -> Option<ValidIdx<'id>> {
        self.buf.pop().map(|raw| ValidIdx {
            raw,
            _brand: self._brand,
        })
    }

    #[inline(always)]
    pub fn as_slice(&self) -> &[ValidIdx<'id>] {
        // SAFETY: ValidIdx<'id> is #[repr(transparent)] over u32, and every element
        // currently in `self.buf` was inserted through `BoundedVec` as a `ValidIdx<'id>`.
        unsafe {
            std::slice::from_raw_parts(self.buf.as_ptr().cast::<ValidIdx<'id>>(), self.buf.len())
        }
    }

    #[inline(always)]
    pub fn as_mut_slice(&mut self) -> &mut [ValidIdx<'id>] {
        // SAFETY: ValidIdx<'id> is #[repr(transparent)] over u32, and every element
        // currently in `self.buf` is a `ValidIdx<'id>`. Exclusive borrow prevents aliasing.
        unsafe {
            std::slice::from_raw_parts_mut(
                self.buf.as_mut_ptr().cast::<ValidIdx<'id>>(),
                self.buf.len(),
            )
        }
    }

    /// Compact entries in-place in original order, stopping immediately on error
    /// without truncating (matching fallible C++ compaction loops).
    #[inline]
    pub fn retain_in_place_try<E>(
        &mut self,
        mut keep: impl FnMut(ValidIdx<'id>) -> Result<bool, E>,
    ) -> Result<(), E> {
        let count = self.buf.len();
        let mut kept = 0usize;
        for k in 0..count {
            // SAFETY: `k < count == self.buf.len()`, and `self.buf` is not resized in this loop.
            let raw = unsafe { *self.buf.get_unchecked(k) };
            let entry = ValidIdx {
                raw,
                _brand: self._brand,
            };
            if keep(entry)? {
                // SAFETY: `kept <= k < count == self.buf.len()`.
                unsafe { *self.buf.get_unchecked_mut(kept) = raw };
                kept += 1;
            }
        }
        self.buf.truncate(kept);
        Ok(())
    }
}

/// Append-only branded vector wrapper: indices issued during its scope remain
/// valid across `push` calls even when the underlying `Vec<T>` reallocates.
///
/// Crucially, `MonotonicVec` never exposes an [`IndexSpace<'id>`], so its
/// growing indices can never be used against a fixed-length [`DenseSlice`].
pub struct MonotonicVec<'id, 'a, T> {
    vec: &'a mut Vec<T>,
    _brand: Brand<'id>,
}

/// Zero-sized token proving `'id` belongs to a [`MonotonicVec`], allowing
/// auxiliary [`BoundedVec`] and [`BoundedFlatMap`] containers to hold its indices.
#[derive(Clone, Copy)]
pub struct MonotonicBrand<'id>(Brand<'id>);

impl<'a, T> MonotonicVec<'_, 'a, T> {
    /// Borrow `vec` monotonically keeping its existing elements.
    #[inline(always)]
    pub fn scope<R>(
        vec: &'a mut Vec<T>,
        f: impl for<'id> FnOnce(MonotonicVec<'id, 'a, T>) -> R,
    ) -> R {
        if vec.len() > NO_INDEX as usize {
            index_space_too_large(vec.len());
        }
        f(MonotonicVec {
            vec,
            _brand: PhantomData,
        })
    }

    /// Clear `vec` (preserving capacity) and borrow it monotonically.
    #[inline(always)]
    pub fn scope_cleared<R>(
        vec: &'a mut Vec<T>,
        f: impl for<'id> FnOnce(MonotonicVec<'id, 'a, T>) -> R,
    ) -> R {
        vec.clear();
        f(MonotonicVec {
            vec,
            _brand: PhantomData,
        })
    }
}

impl<'id, 'a, T> MonotonicVec<'id, 'a, T> {
    #[inline(always)]
    pub fn brand(&self) -> MonotonicBrand<'id> {
        MonotonicBrand(self._brand)
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.vec.len()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.vec.is_empty()
    }

    #[inline(always)]
    pub fn as_slice(&self) -> &[T] {
        self.vec.as_slice()
    }

    #[inline(always)]
    pub fn get(&self, raw: u32) -> Option<ValidIdx<'id>> {
        if (raw as usize) < self.vec.len() {
            Some(ValidIdx {
                raw,
                _brand: self._brand,
            })
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn expect(&self, raw: u32) -> ValidIdx<'id> {
        if (raw as usize) < self.vec.len() {
            ValidIdx {
                raw,
                _brand: self._brand,
            }
        } else {
            index_oob(raw, self.vec.len())
        }
    }

    /// Append `value` using [`crate::vector::push`] and return its permanent [`ValidIdx`].
    #[inline(always)]
    pub fn push(&mut self, value: T) -> Result<ValidIdx<'id>, BadAlloc> {
        let pos = self.vec.len();
        if pos >= NO_INDEX as usize {
            index_space_too_large(pos.saturating_add(1));
        }
        vector::push(self.vec, value)?;
        Ok(ValidIdx {
            raw: pos as u32,
            _brand: self._brand,
        })
    }
}

impl<'id, T> Index<ValidIdx<'id>> for MonotonicVec<'id, '_, T> {
    type Output = T;

    #[inline(always)]
    fn index(&self, idx: ValidIdx<'id>) -> &Self::Output {
        debug_assert!(idx.usize() < self.vec.len());
        // SAFETY: `idx` was minted by this `MonotonicVec` and `MonotonicVec` never shrinks.
        unsafe { self.vec.get_unchecked(idx.usize()) }
    }
}

impl<'id, T> IndexMut<ValidIdx<'id>> for MonotonicVec<'id, '_, T> {
    #[inline(always)]
    fn index_mut(&mut self, idx: ValidIdx<'id>) -> &mut Self::Output {
        debug_assert!(idx.usize() < self.vec.len());
        // SAFETY: `idx` was minted by this `MonotonicVec` and `MonotonicVec` never shrinks.
        unsafe { self.vec.get_unchecked_mut(idx.usize()) }
    }
}

impl<'id> MonotonicBrand<'id> {
    /// Clear a pooled `Vec<u32>` and borrow it as a [`BoundedVec`] holding indices of this
    /// monotonic vector.
    #[inline(always)]
    pub fn bounded_vec<'b>(self, storage: &'b mut Vec<u32>) -> BoundedVec<'id, 'b> {
        storage.clear();
        BoundedVec {
            buf: storage,
            _brand: self.0,
        }
    }

    /// Clear a pooled `FlatMap<K, u32, H>` and borrow it as a [`BoundedFlatMap`] whose
    /// values are proven indices of this monotonic vector.
    #[inline(always)]
    pub fn bounded_map<'b, K: Copy + CppDefault + PartialEq, H: FlatMapHash<K>>(
        self,
        map: &'b mut FlatMap<K, u32, H>,
    ) -> Result<BoundedFlatMap<'id, 'b, K, H>, BadAlloc> {
        map.clear()?;
        Ok(BoundedFlatMap {
            map,
            _brand: self.0,
        })
    }
}

/// Pooled [`FlatMap<K, u32, H>`] wrapper whose stored values are proven [`ValidIdx<'id>`].
pub struct BoundedFlatMap<'id, 'a, K: Copy + CppDefault + PartialEq, H: FlatMapHash<K>> {
    map: &'a mut FlatMap<K, u32, H>,
    _brand: Brand<'id>,
}

impl<'id, 'a, K: Copy + CppDefault + PartialEq, H: FlatMapHash<K>> BoundedFlatMap<'id, 'a, K, H> {
    #[inline(always)]
    pub fn clear(&mut self) -> Result<(), BadAlloc> {
        self.map.clear()
    }

    #[inline(always)]
    pub fn get(&self, key: &K) -> Option<ValidIdx<'id>> {
        self.map.get(key).map(|&raw| ValidIdx {
            raw,
            _brand: self._brand,
        })
    }

    #[inline(always)]
    pub fn find_mut(&mut self, key: &K) -> Option<&mut ValidIdx<'id>> {
        let ptr = self.map.find_mut(key)? as *mut u32;
        // SAFETY: ValidIdx<'id> is #[repr(transparent)] over u32, and every entry stored
        // in `self.map` was inserted as a `ValidIdx<'id>` after `clear()`.
        Some(unsafe { &mut *ptr.cast::<ValidIdx<'id>>() })
    }

    #[inline(always)]
    pub fn insert(&mut self, key: &K, value: ValidIdx<'id>) -> Result<(), BadAlloc> {
        self.map.insert(key, &value.raw)
    }
}

/// Verified Compressed Sparse Row (CSR) adjacency view:
/// - `offsets.len() == row_space.len() + 1`
/// - `offsets[0] <= offsets[1] <= ... <= offsets[row_space.len()] == edge_space.len() as u32`
///   (`offsets[0]` may exceed 0: the targets before it are valid but in no row,
///   and no reader assumes the rows cover every target)
/// - every entry in `targets` (length `edge_space.len()`) is a valid `ValidIdx<'col>`.
pub struct VerifiedCsr<'row, 'edge, 'col, 'a> {
    offsets: &'a [u32],
    targets: &'a [ValidIdx<'col>],
    _row: Brand<'row>,
    _edge: Brand<'edge>,
}

impl Clone for VerifiedCsr<'_, '_, '_, '_> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for VerifiedCsr<'_, '_, '_, '_> {}

impl<'row, 'col, 'a> VerifiedCsr<'row, '_, 'col, 'a> {
    /// Validate an existing `(offsets, targets)` pair once against `(row_space, col_space)`
    /// and pass the verified CSR plus its fresh `'edge` index space to `f`.
    #[inline]
    pub fn validate<R>(
        row_space: IndexSpace<'row>,
        col_space: IndexSpace<'col>,
        offsets: &'a [u32],
        targets: &'a [u32],
        f: impl for<'edge> FnOnce(IndexSpace<'edge>, VerifiedCsr<'row, 'edge, 'col, 'a>) -> R,
    ) -> R {
        let rows = row_space.len();
        if offsets.len() <= rows {
            invalid_csr_panic("offsets shorter than row_count + 1");
        }
        let offsets = &offsets[..=rows];
        let mut prev = offsets[0];
        for &off in &offsets[1..] {
            if off < prev {
                invalid_csr_panic("offsets are not nondecreasing");
            }
            prev = off;
        }
        let total = prev as usize;
        if total > targets.len() {
            invalid_csr_panic("final CSR offset exceeds targets length");
        }
        let valid_targets = col_space.validate_slice(&targets[..total]);
        IndexSpace::with(total, |edge_space| {
            f(
                edge_space,
                VerifiedCsr {
                    offsets,
                    targets: valid_targets,
                    _row: row_space._brand,
                    _edge: edge_space._brand,
                },
            )
        })
    }

    /// Validate `(offsets, targets)` where `targets` is ALREADY verified as `&[ValidIdx<'col>]`.
    #[inline]
    pub fn from_valid_targets<R>(
        row_space: IndexSpace<'row>,
        offsets: &'a [u32],
        targets: &'a [ValidIdx<'col>],
        f: impl for<'edge> FnOnce(IndexSpace<'edge>, VerifiedCsr<'row, 'edge, 'col, 'a>) -> R,
    ) -> R {
        let rows = row_space.len();
        if offsets.len() <= rows {
            invalid_csr_panic("offsets shorter than row_count + 1");
        }
        let offsets = &offsets[..=rows];
        let mut prev = offsets[0];
        for &off in &offsets[1..] {
            if off < prev {
                invalid_csr_panic("offsets are not nondecreasing");
            }
            prev = off;
        }
        let total = prev as usize;
        if total > targets.len() {
            invalid_csr_panic("final CSR offset exceeds targets length");
        }
        let trimmed_targets = &targets[..total];
        IndexSpace::with(total, |edge_space| {
            f(
                edge_space,
                VerifiedCsr {
                    offsets,
                    targets: trimmed_targets,
                    _row: row_space._brand,
                    _edge: edge_space._brand,
                },
            )
        })
    }
}

impl<'row, 'edge, 'col, 'a> VerifiedCsr<'row, 'edge, 'col, 'a> {
    #[inline(always)]
    pub const fn edge_count(self) -> usize {
        self.targets.len()
    }

    #[inline(always)]
    pub const fn offsets(self) -> &'a [u32] {
        self.offsets
    }

    #[inline(always)]
    pub const fn targets(self) -> &'a [ValidIdx<'col>] {
        self.targets
    }

    /// Unchecked `(begin, end)` edge bounds for `row`.
    #[inline(always)]
    pub fn row_bounds(self, row: ValidIdx<'row>) -> (u32, u32) {
        let i = row.usize();
        debug_assert!(i + 1 < self.offsets.len());
        // SAFETY: `offsets.len() == row_space.len() + 1` and `row < row_space.len()`.
        unsafe {
            (
                *self.offsets.get_unchecked(i),
                *self.offsets.get_unchecked(i + 1),
            )
        }
    }

    /// Number of outgoing targets in `row`.
    #[inline(always)]
    pub fn row_len(self, row: ValidIdx<'row>) -> u32 {
        let (b, e) = self.row_bounds(row);
        e.wrapping_sub(b)
    }

    /// Slice of target indices in `row` with zero bounds checks.
    #[inline(always)]
    pub fn row(self, row: ValidIdx<'row>) -> &'a [ValidIdx<'col>] {
        let (b, e) = self.row_bounds(row);
        debug_assert!(b <= e && (e as usize) <= self.targets.len());
        // SAFETY: VerifiedCsr guarantees `offsets[row] <= offsets[row + 1] <= targets.len()`.
        unsafe { self.targets.get_unchecked(b as usize..e as usize) }
    }

    /// Range of [`ValidIdx<'edge>`] edge IDs belonging to `row`.
    #[inline(always)]
    pub fn row_edges(self, row: ValidIdx<'row>) -> IndexRange<'edge> {
        let (b, e) = self.row_bounds(row);
        IndexRange {
            next: b,
            end: e,
            _brand: self._edge,
        }
    }

    /// Target of a specific proven edge ID with zero bounds checks.
    #[inline(always)]
    pub fn target(self, edge: ValidIdx<'edge>) -> ValidIdx<'col> {
        debug_assert!(edge.usize() < self.targets.len());
        // SAFETY: `edge` was minted by this CSR's `'edge` space (`len == targets.len()`).
        unsafe { *self.targets.get_unchecked(edge.usize()) }
    }

    /// First edge offset of `row` as a raw `u32` (for relative slot arithmetic like
    /// `slot - pred_first[to]`).
    #[inline(always)]
    pub fn row_start(self, row: ValidIdx<'row>) -> u32 {
        let i = row.usize();
        debug_assert!(i < self.offsets.len());
        // SAFETY: `row < row_space.len() < offsets.len()`.
        unsafe { *self.offsets.get_unchecked(i) }
    }

    #[inline(always)]
    pub fn row_end(self, row: ValidIdx<'row>) -> u32 {
        let i = row.usize();
        debug_assert!(i + 1 < self.offsets.len());
        // SAFETY: `row + 1 <= row_space.len() < offsets.len()`.
        unsafe { *self.offsets.get_unchecked(i + 1) }
    }
    /// Borrow a verified CSR without its `'edge` brand (for callers that only
    /// iterate rows or targets).
    #[inline(always)]
    pub const fn as_bound(self) -> BoundCsr<'row, 'col, 'a> {
        BoundCsr {
            offsets: self.offsets,
            targets: self.targets,
            _row: self._row,
        }
    }
}

/// Lightweight borrowed CSR view bound to `(row_space, col_space)` without an
/// `'edge` brand, so callers can obtain it directly from [`OwnedCsr::bind`] in
/// O(1) without introducing a nested closure.
pub struct BoundCsr<'row, 'col, 'a> {
    offsets: &'a [u32],
    targets: &'a [ValidIdx<'col>],
    _row: Brand<'row>,
}

impl Clone for BoundCsr<'_, '_, '_> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for BoundCsr<'_, '_, '_> {}

impl<'row, 'col, 'a> BoundCsr<'row, 'col, 'a> {
    #[inline(always)]
    pub const fn edge_count(self) -> usize {
        self.targets.len()
    }

    #[inline(always)]
    pub const fn offsets(self) -> &'a [u32] {
        self.offsets
    }

    #[inline(always)]
    pub const fn targets(self) -> &'a [ValidIdx<'col>] {
        self.targets
    }

    #[inline(always)]
    pub fn row_bounds(self, row: ValidIdx<'row>) -> (u32, u32) {
        let i = row.usize();
        debug_assert!(i + 1 < self.offsets.len());
        // SAFETY: `offsets.len() == row_space.len() + 1` and `row < row_space.len()`.
        unsafe {
            (
                *self.offsets.get_unchecked(i),
                *self.offsets.get_unchecked(i + 1),
            )
        }
    }

    #[inline(always)]
    pub fn row_len(self, row: ValidIdx<'row>) -> u32 {
        let (b, e) = self.row_bounds(row);
        e.wrapping_sub(b)
    }

    #[inline(always)]
    pub fn row(self, row: ValidIdx<'row>) -> &'a [ValidIdx<'col>] {
        let (b, e) = self.row_bounds(row);
        debug_assert!(b <= e && (e as usize) <= self.targets.len());
        // SAFETY: BoundCsr guarantees `offsets[row] <= offsets[row + 1] <= targets.len()`.
        unsafe { self.targets.get_unchecked(b as usize..e as usize) }
    }

    /// Tail of `row` starting at relative offset `rel` (0-cost safe check when `rel <= len`).
    #[inline(always)]
    pub fn row_from_rel(self, row: ValidIdx<'row>, rel: usize) -> &'a [ValidIdx<'col>] {
        self.row(row).get(rel..).unwrap_or(&[])
    }

    #[inline(always)]
    pub fn row_start(self, row: ValidIdx<'row>) -> u32 {
        let i = row.usize();
        debug_assert!(i < self.offsets.len());
        // SAFETY: `row < row_space.len() < offsets.len()`.
        unsafe { *self.offsets.get_unchecked(i) }
    }

    #[inline(always)]
    pub fn row_end(self, row: ValidIdx<'row>) -> u32 {
        let i = row.usize();
        debug_assert!(i + 1 < self.offsets.len());
        // SAFETY: `row + 1 <= row_space.len() < offsets.len()`.
        unsafe { *self.offsets.get_unchecked(i + 1) }
    }
}

/// Owned Compressed Sparse Row adjacency table maintaining CSR monotonicity and
/// target-bound invariants across its lifetime so consumers bind in O(1) without
/// O(V + E) re-validation. Committed, `offsets[0] == 0` and the offsets end at
/// `targets.len()`, so the rows cover every target (a transpose counts targets
/// over the whole buffer and fills them row by row).
///
/// Field drop order (`targets` before `offsets`) matches C++ `Cfg` destruction.
pub struct OwnedCsr {
    targets: Vec<u32>,
    offsets: Vec<u32>,
    col_bound: u32,
}

impl Default for OwnedCsr {
    #[inline]
    fn default() -> Self {
        Self {
            targets: Vec::new(),
            offsets: Vec::new(),
            col_bound: INVALID_BOUND,
        }
    }
}

/// Per-row target appender passed by [`OwnedCsr::build_sequential_pair`].
pub struct OwnedCsrRow<'col, 'a> {
    targets: &'a mut Vec<u32>,
    _col: Brand<'col>,
}

impl<'col> OwnedCsrRow<'col, '_> {
    #[inline(always)]
    pub fn push(&mut self, target: ValidIdx<'col>) -> Result<(), BadAlloc> {
        if self.targets.len() == self.targets.capacity() && self.targets.len() >= NO_INDEX as usize
        {
            index_space_too_large(self.targets.len().saturating_add(1));
        }
        vector::push(self.targets, target.raw)
    }
}

/// Sequential row-by-row builder for [`OwnedCsr`].
pub struct OwnedCsrSeq<'row, 'col, 'a> {
    row_len: usize,
    col_len: u32,
    next_row: usize,
    csr: &'a mut OwnedCsr,
    _row: Brand<'row>,
    _col: Brand<'col>,
}

impl<'row, 'col> OwnedCsrSeq<'row, 'col, '_> {
    #[inline(always)]
    pub fn begin_row(&mut self, row: ValidIdx<'row>) {
        if row.usize() != self.next_row {
            invalid_csr_panic("OwnedCsrSeq rows must be visited in 0..row_len order");
        }
        let start = self.csr.targets.len() as u32;
        // SAFETY: `self.next_row < self.row_len < self.csr.offsets.len()`.
        unsafe { *self.csr.offsets.get_unchecked_mut(self.next_row) = start };
        self.next_row += 1;
    }

    #[inline(always)]
    pub fn push(&mut self, target: ValidIdx<'col>) -> Result<(), BadAlloc> {
        if self.csr.targets.len() >= NO_INDEX as usize {
            index_space_too_large(self.csr.targets.len().saturating_add(1));
        }
        vector::push(&mut self.csr.targets, target.raw)
    }

    #[inline(always)]
    pub fn targets_slice(&self) -> &[ValidIdx<'col>] {
        // SAFETY: Every element pushed into `self.csr.targets` during this sequence
        // is a `ValidIdx<'col>`, which is #[repr(transparent)] over `u32`.
        unsafe {
            std::slice::from_raw_parts(
                self.csr.targets.as_ptr().cast::<ValidIdx<'col>>(),
                self.csr.targets.len(),
            )
        }
    }

    /// Commit the CSR. Panics, leaving it uncommitted, unless every row was
    /// opened and every target was pushed inside a row: a target pushed before
    /// `begin_row` of row 0 (or with no rows at all) would lie before
    /// `offsets[0]`, in no row, and a transpose fills only targets in rows.
    #[inline(always)]
    pub fn finish(self) {
        if self.next_row != self.row_len {
            invalid_csr_panic("OwnedCsrSeq finished before all rows were opened");
        }
        let total = self.csr.targets.len() as u32;
        // SAFETY: `self.row_len == self.csr.offsets.len() - 1`.
        unsafe { *self.csr.offsets.get_unchecked_mut(self.row_len) = total };
        if self.csr.offsets[0] != 0 {
            invalid_csr_panic("OwnedCsrSeq target pushed before the first row");
        }
        self.csr.col_bound = self.col_len;
    }
}

/// Zero-allocation in-place writer for [`OwnedCsr::build_counted_inplace`].
pub struct OwnedCsrInplaceWriter<'row, 'col, 'a> {
    offsets: &'a mut [u32],
    targets: &'a mut [u32],
    _row: Brand<'row>,
    _col: Brand<'col>,
}

impl<'row, 'col> OwnedCsrInplaceWriter<'row, 'col, '_> {
    #[inline(always)]
    pub fn put(&mut self, row: ValidIdx<'row>, target: ValidIdx<'col>) {
        let r = row.usize();
        debug_assert!(r < self.offsets.len());
        // SAFETY: `r < row_space.len() < offsets.len()`.
        let next = unsafe { self.offsets.get_unchecked_mut(r) };
        let at = *next as usize;
        if at >= self.targets.len() {
            invalid_csr_panic("OwnedCsrInplaceWriter overflowed targets");
        }
        *next = next.wrapping_add(1);
        // SAFETY: `at < self.targets.len()` checked above.
        unsafe { *self.targets.get_unchecked_mut(at) = target.raw };
    }
}

/// Scratch-backed writer for [`OwnedCsr::build_counted_with_scratch`].
pub struct OwnedCsrScratchWriter<'row, 'col, 'a> {
    offsets: &'a [u32],
    fill: &'a mut [u32],
    targets: &'a mut [u32],
    _row: Brand<'row>,
    _col: Brand<'col>,
}

impl<'row, 'col> OwnedCsrScratchWriter<'row, 'col, '_> {
    #[inline(always)]
    pub fn put(&mut self, row: ValidIdx<'row>, target: ValidIdx<'col>) {
        let r = row.usize();
        debug_assert!(r < self.fill.len() && r + 1 < self.offsets.len());
        // SAFETY: `r < n == fill.len()` and `r + 1 < offsets.len()`.
        let (cursor, end) = unsafe {
            (
                self.fill.get_unchecked_mut(r),
                *self.offsets.get_unchecked(r + 1),
            )
        };
        let at = *cursor;
        if at >= end {
            invalid_csr_panic("OwnedCsrScratchWriter overflowed row");
        }
        *cursor = at.wrapping_add(1);
        // SAFETY: `at < end <= targets.len()`.
        unsafe { *self.targets.get_unchecked_mut(at as usize) = target.raw };
    }
}

/// Owned `Vec<u32>` whose elements are all guaranteed `< self.bound`, enabling
/// O(1) binding to `&[ValidIdx<'id>]` while still dereferencing cleanly to `&[u32]`.
#[derive(Default)]
pub struct OwnedIdxVec {
    data: Vec<u32>,
    bound: u32,
}

impl std::ops::Deref for OwnedIdxVec {
    type Target = [u32];

    #[inline(always)]
    fn deref(&self) -> &[u32] {
        &self.data
    }
}

impl<'a> IntoIterator for &'a OwnedIdxVec {
    type Item = &'a u32;
    type IntoIter = std::slice::Iter<'a, u32>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        self.data.iter()
    }
}

impl OwnedIdxVec {
    #[inline(always)]
    pub fn as_slice(&self) -> &[u32] {
        &self.data
    }

    #[inline(always)]
    pub fn clear(&mut self) {
        self.data.clear();
        self.bound = 0;
    }

    #[inline(always)]
    pub fn reverse(&mut self) {
        self.data.reverse();
    }

    /// Keep the entries `keep` names, in their order.
    #[inline(always)]
    pub fn retain(&mut self, mut keep: impl FnMut(u32) -> bool) {
        self.data.retain(|&value| keep(value));
    }

    #[inline(always)]
    pub fn push<'id>(
        &mut self,
        space: IndexSpace<'id>,
        value: ValidIdx<'id>,
    ) -> Result<(), BadAlloc> {
        let len = space.len() as u32;
        if self.data.is_empty() {
            self.bound = len;
        } else if self.bound > len {
            invalid_csr_panic("OwnedIdxVec::push bound mismatch");
        } else {
            self.bound = len;
        }
        vector::push(&mut self.data, value.raw)
    }

    #[inline(always)]
    pub fn writer<'a, 'id>(&'a mut self, space: IndexSpace<'id>) -> OwnedIdxWriter<'id, 'a> {
        let len = space.len() as u32;
        if self.data.is_empty() {
            self.bound = len;
        } else if self.bound > len {
            invalid_csr_panic("OwnedIdxVec::writer bound mismatch");
        } else {
            self.bound = len;
        }
        OwnedIdxWriter {
            buf: &mut self.data,
            _brand: space._brand,
        }
    }

    /// O(1) bind to `&[ValidIdx<'id>]` (1 integer compare, zero loop).
    #[inline(always)]
    pub fn bind<'id>(&self, space: IndexSpace<'id>) -> &[ValidIdx<'id>] {
        if (self.bound as usize) > space.len() {
            invalid_csr_panic("OwnedIdxVec::bind bound exceeds space");
        }
        // SAFETY: Every element in `self.data` is `< self.bound <= space.len()`, and
        // `ValidIdx<'id>` is #[repr(transparent)] over `u32`.
        unsafe {
            std::slice::from_raw_parts(self.data.as_ptr().cast::<ValidIdx<'id>>(), self.data.len())
        }
    }
}

/// Branded push writer for [`OwnedIdxVec`].
pub struct OwnedIdxWriter<'id, 'a> {
    buf: &'a mut Vec<u32>,
    _brand: Brand<'id>,
}

impl<'id> OwnedIdxWriter<'id, '_> {
    #[inline(always)]
    pub fn len(&self) -> usize {
        self.buf.len()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    #[inline(always)]
    pub fn push(&mut self, value: ValidIdx<'id>) -> Result<(), BadAlloc> {
        vector::push(self.buf, value.raw)
    }
}

/// Owned `Vec<u32>` whose elements are all either `NO_INDEX` (`u32::MAX`) or `< self.bound`,
/// enabling O(1) binding to `&[OptIdx<'id>]` / `DenseSliceMut<OptIdx<'id>>` while still
/// dereferencing cleanly to `&[u32]`.
#[derive(Default)]
pub struct OwnedOptIdxVec {
    data: Vec<u32>,
    bound: u32,
}

impl std::ops::Deref for OwnedOptIdxVec {
    type Target = [u32];

    #[inline(always)]
    fn deref(&self) -> &[u32] {
        &self.data
    }
}

impl<'a> IntoIterator for &'a OwnedOptIdxVec {
    type Item = &'a u32;
    type IntoIter = std::slice::Iter<'a, u32>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        self.data.iter()
    }
}

impl OwnedOptIdxVec {
    #[inline(always)]
    pub fn as_slice(&self) -> &[u32] {
        &self.data
    }

    #[inline(always)]
    pub fn clear(&mut self) {
        self.data.clear();
        self.bound = 0;
    }

    /// Lowers `bound` only after the assign succeeded: a failed assign leaves
    /// `data` untouched, so its old entries keep needing the old bound.
    #[inline]
    pub fn assign_none(&mut self, len: usize) -> Result<(), BadAlloc> {
        vector::assign(&mut self.data, len, NO_INDEX)?;
        self.bound = 0;
        Ok(())
    }

    /// Assign `rows.len()` copies of `NO_INDEX` and return a mutable dense slice of
    /// [`OptIdx<'val>`] without re-initializing twice.
    #[inline]
    pub fn assign_none_dense<'a, 'r, 'val>(
        &'a mut self,
        rows: IndexSpace<'r>,
        cols: IndexSpace<'val>,
    ) -> Result<DenseSliceMut<'r, 'a, OptIdx<'val>>, BadAlloc> {
        // `bound` changes only after the assign succeeded (see `assign_none`).
        vector::assign(&mut self.data, rows.len(), NO_INDEX)?;
        self.bound = cols.len() as u32;
        // SAFETY: Every element is `NO_INDEX` (`OptIdx::NONE`), and any future write through
        // `DenseSliceMut<OptIdx<'val>>` is `NO_INDEX` or `< cols.len() == self.bound`.
        let slice = unsafe {
            std::slice::from_raw_parts_mut(
                self.data.as_mut_ptr().cast::<OptIdx<'val>>(),
                rows.len(),
            )
        };
        Ok(DenseSliceMut {
            data: slice,
            _brand: rows._brand,
        })
    }

    /// O(1) bind to `&[OptIdx<'val>]` (1 integer compare, zero loop).
    #[inline(always)]
    pub fn bind<'val>(&self, cols: IndexSpace<'val>) -> &[OptIdx<'val>] {
        if (self.bound as usize) > cols.len() {
            invalid_csr_panic("OwnedOptIdxVec::bind bound exceeds space");
        }
        // SAFETY: Every element in `self.data` is `NO_INDEX` or `< self.bound <= cols.len()`.
        unsafe {
            std::slice::from_raw_parts(self.data.as_ptr().cast::<OptIdx<'val>>(), self.data.len())
        }
    }

    /// O(1) bind as a dense shared slice over `rows` (2 integer compares, zero loop).
    #[inline(always)]
    pub fn bind_dense<'a, 'r, 'val>(
        &'a self,
        rows: IndexSpace<'r>,
        cols: IndexSpace<'val>,
    ) -> DenseSlice<'r, 'a, OptIdx<'val>> {
        if self.data.len() < rows.len() || (self.bound as usize) > cols.len() {
            invalid_csr_panic("OwnedOptIdxVec::bind_dense shape or bound mismatch");
        }
        // SAFETY: `rows.len() <= self.data.len()` and every entry is `NO_INDEX` or `< cols.len()`.
        let data = unsafe {
            std::slice::from_raw_parts(self.data.as_ptr().cast::<OptIdx<'val>>(), rows.len())
        };
        DenseSlice {
            data,
            _brand: rows._brand,
        }
    }

    /// O(1) bind as a dense mutable slice over `rows` (2 integer compares, zero loop).
    #[inline(always)]
    pub fn bind_dense_mut<'a, 'r, 'val>(
        &'a mut self,
        rows: IndexSpace<'r>,
        cols: IndexSpace<'val>,
    ) -> DenseSliceMut<'r, 'a, OptIdx<'val>> {
        if self.data.len() < rows.len() || (self.bound as usize) > cols.len() {
            invalid_csr_panic("OwnedOptIdxVec::bind_dense_mut shape or bound mismatch");
        }
        self.bound = cols.len() as u32;
        // SAFETY: Existing entries are `NO_INDEX` or `< old_bound <= cols.len() == new_bound`,
        // and any entry written through `DenseSliceMut<OptIdx<'val>>` is `NO_INDEX` or `< new_bound`.
        let data = unsafe {
            std::slice::from_raw_parts_mut(
                self.data.as_mut_ptr().cast::<OptIdx<'val>>(),
                rows.len(),
            )
        };
        DenseSliceMut {
            data,
            _brand: rows._brand,
        }
    }
}

/// Builds a [`VerifiedCsr`] from pre-counted per-row counts without a post-build
/// validation scan, preserving C++'s exact `vector::assign` + `sequence::copy(fill)`
/// allocation pattern.
pub struct CountingCsrWriter<'row, 'edge, 'col, 'a> {
    offsets: &'a [u32],
    fill: Vec<u32>,
    targets: &'a mut [u32],
    _row: Brand<'row>,
    _edge: Brand<'edge>,
    _col: Brand<'col>,
}

impl<'row, 'edge, 'col, 'a> CountingCsrWriter<'row, 'edge, 'col, 'a> {
    /// Write `target` into `row`'s next slot and return its proven [`ValidIdx<'edge>`],
    /// allowing parallel edge arrays to be populated with zero bounds checks.
    #[inline(always)]
    pub fn put(&mut self, row: ValidIdx<'row>, target: ValidIdx<'col>) -> ValidIdx<'edge> {
        let r = row.usize();
        debug_assert!(r < self.fill.len() && r + 1 < self.offsets.len());
        // SAFETY: `r < row_space.len() == fill.len()` and `r + 1 < offsets.len()`.
        let (cursor, end) = unsafe {
            (
                self.fill.get_unchecked_mut(r),
                *self.offsets.get_unchecked(r + 1),
            )
        };
        let at = *cursor;
        if at >= end {
            invalid_csr_panic("CountingCsrWriter overflowed pre-counted row");
        }
        *cursor = at.wrapping_add(1);
        debug_assert!((at as usize) < self.targets.len());
        // SAFETY: `at < end <= targets.len()`.
        unsafe { *self.targets.get_unchecked_mut(at as usize) = target.raw };
        ValidIdx {
            raw: at,
            _brand: self._edge,
        }
    }

    /// Consume the writer, verify every row was completely filled (so every target
    /// slot holds a written `ValidIdx<'col>`), and invoke `f(csr, fill)`.
    #[inline(always)]
    pub fn finish_with<R>(
        self,
        f: impl for<'s> FnOnce(VerifiedCsr<'row, 'edge, 'col, 's>, Vec<u32>) -> R,
    ) -> R {
        let n = self.fill.len();
        for r in 0..n {
            // SAFETY: `r < n == fill.len()` and `r + 1 < offsets.len()`.
            let (filled, end) = unsafe {
                (
                    *self.fill.get_unchecked(r),
                    *self.offsets.get_unchecked(r + 1),
                )
            };
            if filled != end {
                invalid_csr_panic("CountingCsrWriter row underfilled");
            }
        }
        let raw: &[u32] = &*self.targets;
        let len = raw.len();
        let ptr = raw.as_ptr().cast::<ValidIdx<'col>>();
        // SAFETY: `build_counted_csr` (the only constructor) checked `offsets[0] == 0`
        // and made `offsets` nondecreasing with `offsets[rows] == len`, so every slot
        // `0..len` was covered by some row `[offsets[r]..offsets[r+1])` and verified
        // filled with a `ValidIdx<'col>` above.
        let targets = unsafe { std::slice::from_raw_parts(ptr, len) };
        f(
            VerifiedCsr {
                offsets: self.offsets,
                targets,
                _row: self._row,
                _edge: self._edge,
            },
            self.fill,
        )
    }

    /// Consume the writer, verify every row was completely filled, and return `fill`
    /// when the caller only needs the persisted CSR buffers.
    #[inline]
    pub fn finish_into_fill(self) -> Vec<u32> {
        self.finish_with(|_, fill| fill)
    }
}

/// Convert `offsets` (length `row_space.len() + 1`, with `offsets[0] == 0` and per-row
/// counts stored in `offsets[1..]`) into monotonic prefix sums, allocate `targets` via
/// `vector::assign` and `fill` via `sequence::copy`, and invoke `f(edge_space, writer)`.
///
/// Panics unless `offsets[0] == 0` (rows then cover every target slot, so a
/// completely filled writer has written each one), and when a non-empty CSR
/// would target an empty `col_space`.
#[inline(always)]
pub fn build_counted_csr<'row, 'col, 'a, R>(
    row_space: IndexSpace<'row>,
    col_space: IndexSpace<'col>,
    offsets: &'a mut [u32],
    targets: &'a mut Vec<u32>,
    f: impl for<'edge> FnOnce(
        IndexSpace<'edge>,
        CountingCsrWriter<'row, 'edge, 'col, 'a>,
    ) -> Result<R, BadAlloc>,
) -> Result<R, BadAlloc> {
    let rows = row_space.len();
    if offsets.len() <= rows {
        invalid_csr_panic("offsets shorter than row_count + 1");
    }
    let offsets = &mut offsets[..=rows];
    let mut prefix = offsets[0];
    if prefix != 0 {
        invalid_csr_panic("build_counted_csr requires offsets[0] == 0");
    }
    for slot in &mut offsets[1..] {
        let Some(next) = prefix.checked_add(*slot) else {
            invalid_csr_panic("CSR edge count overflowed u32");
        };
        prefix = next;
        *slot = prefix;
    }
    let total = prefix as usize;
    if total > 0 && col_space.is_empty() {
        invalid_csr_panic("non-empty CSR cannot target empty column space");
    }
    vector::assign(targets, total, 0)?;
    let fill = sequence::copy(&offsets[..rows])?;
    let targets_slice = &mut targets[..total];
    let offsets_ref: &'a [u32] = &*offsets;
    IndexSpace::with(total, |edge_space| {
        let writer = CountingCsrWriter {
            offsets: offsets_ref,
            fill,
            targets: targets_slice,
            _row: row_space._brand,
            _edge: edge_space._brand,
            _col: PhantomData,
        };
        f(edge_space, writer)
    })
}

/// Sequential row-by-row CSR builder (e.g. `phi_first` / `phis` in constant propagation).
pub struct SequentialCsrBuilder<'row, 'col, 'a> {
    row_len: usize,
    next_row: usize,
    offsets: &'a mut [u32],
    targets: &'a mut Vec<u32>,
    _row: Brand<'row>,
    _col: Brand<'col>,
}

impl<'row, 'col, 'a> SequentialCsrBuilder<'row, 'col, 'a> {
    /// Prepare `offsets` (`row_space.len() + 1` zeros via `vector::assign`) and clear `targets`.
    #[inline]
    pub fn new(
        row_space: IndexSpace<'row>,
        _col_space: IndexSpace<'col>,
        offsets: &'a mut Vec<u32>,
        targets: &'a mut Vec<u32>,
    ) -> Result<Self, BadAlloc> {
        let row_len = row_space.len();
        vector::assign(offsets, row_len.wrapping_add(1), 0)?;
        targets.clear();
        Ok(Self {
            row_len,
            next_row: 0,
            offsets: &mut offsets[..=row_len],
            targets,
            _row: row_space._brand,
            _col: PhantomData,
        })
    }

    /// Record the starting offset of the next sequential row (`0, 1, ..., row_len - 1`).
    #[inline(always)]
    pub fn begin_row(&mut self, row: ValidIdx<'row>) -> u32 {
        if row.usize() != self.next_row {
            invalid_csr_panic("SequentialCsrBuilder rows must be visited in 0..row_len order");
        }
        let start = self.targets.len() as u32;
        // SAFETY: `self.next_row < self.row_len < self.offsets.len()`.
        unsafe { *self.offsets.get_unchecked_mut(self.next_row) = start };
        self.next_row += 1;
        start
    }

    /// Append a validated target into the current row.
    #[inline(always)]
    pub fn push(&mut self, target: ValidIdx<'col>) -> Result<(), BadAlloc> {
        if self.targets.len() >= NO_INDEX as usize {
            index_space_too_large(self.targets.len().saturating_add(1));
        }
        vector::push(self.targets, target.raw)
    }

    #[inline(always)]
    pub fn len(&self) -> u32 {
        self.targets.len() as u32
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Access an already-pushed target within the current row by raw offset `< self.len()`.
    #[inline(always)]
    pub fn get_pushed(&self, offset: u32) -> ValidIdx<'col> {
        if (offset as usize) >= self.targets.len() {
            index_oob(offset, self.targets.len());
        }
        // SAFETY: checked above; every pushed element is a `ValidIdx<'col>`.
        let raw = unsafe { *self.targets.get_unchecked(offset as usize) };
        ValidIdx {
            raw,
            _brand: self._col,
        }
    }

    /// Finalize the trailing sentinel offset and pass the resulting [`VerifiedCsr`]
    /// to `f` with zero post-build scanning. Targets pushed before the first
    /// `begin_row` lie before `offsets[0]`, in no row; [`VerifiedCsr`] allows
    /// that prefix (they are still pushed `ValidIdx<'col>`s in its edge space).
    #[inline(always)]
    pub fn finish<R>(
        self,
        f: impl for<'s, 'edge> FnOnce(IndexSpace<'edge>, VerifiedCsr<'row, 'edge, 'col, 's>) -> R,
    ) -> R {
        if self.next_row != self.row_len {
            invalid_csr_panic("SequentialCsrBuilder finished before all rows were opened");
        }
        let total = self.targets.len();
        // SAFETY: `self.row_len == self.offsets.len() - 1`.
        unsafe { *self.offsets.get_unchecked_mut(self.row_len) = total as u32 };
        let offsets: &[u32] = &*self.offsets;
        let raw_targets: &[u32] = self.targets.as_slice();
        let ptr = raw_targets.as_ptr().cast::<ValidIdx<'col>>();
        // SAFETY: Every element pushed into `self.targets` was a `ValidIdx<'col>`,
        // and `ValidIdx<'col>` is #[repr(transparent)] over `u32`.
        let targets = unsafe { std::slice::from_raw_parts(ptr, total) };
        IndexSpace::with(total, |edge_space| {
            f(
                edge_space,
                VerifiedCsr {
                    offsets,
                    targets,
                    _row: self._row,
                    _edge: edge_space._brand,
                },
            )
        })
    }
}

/// Owned DFS discovery tables `(dfs_vertex, dfs_parent, dfs_index)` maintaining
/// mutual dense-index invariants across their lifetime so dominator construction
/// binds all three in O(1) without O(V) validation scans.
///
/// Field drop order (`dfs_vertex`, `dfs_parent`, `dfs_index`) matches C++ `Cfg`.
#[derive(Default)]
pub struct OwnedDfsOrder {
    vertex: Vec<u32>,
    parent: Vec<u32>,
    index: Vec<u32>,
    block_bound: u32,
}

impl OwnedDfsOrder {
    #[inline(always)]
    pub fn vertex_count(&self) -> usize {
        self.vertex.len()
    }

    #[inline(always)]
    pub fn vertices(&self) -> &[u32] {
        &self.vertex
    }

    #[inline(always)]
    pub fn parents(&self) -> &[u32] {
        &self.parent
    }

    #[inline(always)]
    pub fn indices(&self) -> &[u32] {
        &self.index
    }

    /// Reset all three buffers in exact C++ allocation order (`index`, `vertex`, `parent`).
    #[inline(always)]
    pub fn reset(&mut self, block_count: usize) -> Result<(), BadAlloc> {
        self.block_bound = INVALID_BOUND;
        vector::assign(&mut self.index, block_count, NO_INDEX)?;
        self.vertex.clear();
        self.parent.clear();
        Ok(())
    }

    /// Take the vertices `gone` names out of the order, as if the walk had
    /// passed from the parent of each straight to its children. The root stays.
    /// The entries that stay are numbered anew without a gap, so `bind` finds
    /// each index and parent below the new vertex count.
    pub fn take_out(
        &mut self,
        gone: impl Fn(u32) -> bool,
        numbers: &mut Vec<u32>,
    ) -> Result<(), BadAlloc> {
        let count = self.vertex.len();
        if self.block_bound == INVALID_BOUND || self.parent.len() != count {
            invalid_csr_panic("OwnedDfsOrder::take_out on an uncommitted order");
        }
        // The new number of each old vertex; of one that is gone, the new
        // number of the closest vertex above it that stays.
        vector::assign(numbers, count, NO_INDEX)?;
        let mut kept = 0usize;
        for v in 0..count {
            let block = self.vertex[v];
            let above = self.parent[v];
            let parent = if above == NO_INDEX {
                NO_INDEX
            } else {
                numbers[above as usize]
            };
            if v != 0 && gone(block) {
                self.index[block as usize] = NO_INDEX;
                numbers[v] = parent;
                continue;
            }
            self.index[block as usize] = kept as u32;
            self.vertex[kept] = block;
            self.parent[kept] = parent;
            numbers[v] = kept as u32;
            kept += 1;
        }
        self.vertex.truncate(kept);
        self.parent.truncate(kept);
        Ok(())
    }

    /// Record the DFS root `entry` in exact C++ push order (`index[entry] = 0`,
    /// `vertex.push(entry)`, `parent.push(NO_INDEX)`) and return a builder for
    /// the remaining traversal.
    #[inline(always)]
    pub fn start_root<'a, 'b>(
        &'a mut self,
        blks: IndexSpace<'b>,
        entry: ValidIdx<'b>,
    ) -> Result<OwnedDfsWriter<'b, 'a>, BadAlloc> {
        if self.index.len() < blks.len() || !self.vertex.is_empty() || !self.parent.is_empty() {
            invalid_csr_panic(
                "OwnedDfsOrder::start_root requires fresh reset matching block space",
            );
        }
        self.block_bound = INVALID_BOUND;
        // SAFETY: `entry < blks.len() <= self.index.len()`.
        unsafe { *self.index.get_unchecked_mut(entry.usize()) = 0 };
        if vector::push(&mut self.vertex, entry.raw).is_err() {
            // SAFETY: `entry < blks.len() <= self.index.len()`.
            unsafe { *self.index.get_unchecked_mut(entry.usize()) = NO_INDEX };
            return Err(BadAlloc);
        }
        if vector::push(&mut self.parent, NO_INDEX).is_err() {
            self.vertex.pop();
            // SAFETY: `entry < blks.len() <= self.index.len()`.
            unsafe { *self.index.get_unchecked_mut(entry.usize()) = NO_INDEX };
            return Err(BadAlloc);
        }
        self.block_bound = blks.len() as u32;
        Ok(OwnedDfsWriter {
            owner: self,
            _blks: blks._brand,
        })
    }

    /// O(1) bind of `(dfs_index, dfs_vertex, dfs_parent)` to `blks` and a fresh
    /// `'v` vertex index space (0..vertex_count) with zero O(V) scanning.
    #[inline(always)]
    pub fn bind<'a, 'b, R>(
        &'a self,
        blks: IndexSpace<'b>,
        f: impl for<'s, 'v> FnOnce(
            IndexSpace<'v>,
            DenseSlice<'b, 's, OptIdx<'v>>,
            DenseSlice<'v, 's, ValidIdx<'b>>,
            DenseSlice<'v, 's, OptIdx<'v>>,
        ) -> R,
    ) -> R {
        let vcount = self.vertex.len();
        if self.block_bound == INVALID_BOUND
            || (self.block_bound as usize) > blks.len()
            || self.index.len() < blks.len()
            || self.parent.len() != vcount
        {
            invalid_csr_panic("OwnedDfsOrder::bind uncommitted or shape mismatch");
        }
        let raw_index: &[u32] = &self.index;
        let raw_vertex: &[u32] = &self.vertex;
        let raw_parent: &[u32] = &self.parent;
        IndexSpace::with(vcount, |verts| {
            // SAFETY: Committed `OwnedDfsOrder` guarantees:
            // - every entry in `self.index[..blks.len()]` is `NO_INDEX` or `< vcount`,
            // - every entry in `self.vertex[..vcount]` is `< block_bound <= blks.len()`,
            // - every entry in `self.parent[..vcount]` is `NO_INDEX` or `< vcount`,
            // and `ValidIdx`/`OptIdx` are #[repr(transparent)] over `u32`.
            let (number, vertex, parent) = unsafe {
                (
                    std::slice::from_raw_parts(raw_index.as_ptr().cast::<OptIdx<'_>>(), blks.len()),
                    std::slice::from_raw_parts(raw_vertex.as_ptr().cast::<ValidIdx<'b>>(), vcount),
                    std::slice::from_raw_parts(raw_parent.as_ptr().cast::<OptIdx<'_>>(), vcount),
                )
            };
            f(
                verts,
                DenseSlice {
                    data: number,
                    _brand: blks._brand,
                },
                DenseSlice {
                    data: vertex,
                    _brand: verts._brand,
                },
                DenseSlice {
                    data: parent,
                    _brand: verts._brand,
                },
            )
        })
    }
}

/// Active DFS writer maintaining the `OwnedDfsOrder` invariant on every visited edge.
pub struct OwnedDfsWriter<'b, 'a> {
    owner: &'a mut OwnedDfsOrder,
    _blks: Brand<'b>,
}

impl<'b> OwnedDfsWriter<'b, '_> {
    /// Record discovery of `target` from already-visited `from` in exact C++ order
    /// (`index[target] = vertex.len()`, `vertex.push(target)`, `parent.push(index[from])`).
    #[inline(always)]
    pub fn discover(&mut self, from: ValidIdx<'b>, target: ValidIdx<'b>) -> Result<(), BadAlloc> {
        let next_num = self.owner.vertex.len();
        if next_num >= NO_INDEX as usize {
            index_space_too_large(next_num.saturating_add(1));
        }
        debug_assert!(
            from.usize() < self.owner.index.len() && target.usize() < self.owner.index.len()
        );
        // SAFETY: `from` and `target` are branded by `'b`, whose length was checked `<= self.owner.index.len()` in `start_root`.
        let parent_num = unsafe {
            let p = *self.owner.index.get_unchecked(from.usize());
            *self.owner.index.get_unchecked_mut(target.usize()) = next_num as u32;
            p
        };
        if vector::push(&mut self.owner.vertex, target.raw).is_err() {
            self.owner.block_bound = INVALID_BOUND;
            return Err(BadAlloc);
        }
        if vector::push(&mut self.owner.parent, parent_num).is_err() {
            self.owner.block_bound = INVALID_BOUND;
            return Err(BadAlloc);
        }
        Ok(())
    }
}

/// Owned loop-nesting interval tables `(leave, enter, dropped, innermost)` guaranteeing
/// that every non-`NO_INDEX` entry of `innermost` is `< loop_count <= enter.len() == leave.len()`.
///
/// Field drop order (`leave`, `enter`, `dropped`, `innermost`) matches C++ `LoopForest`.
#[derive(Default)]
pub struct OwnedLoopIntervals {
    leave: Vec<u32>,
    enter: Vec<u32>,
    pub dropped: Vec<u8>,
    innermost: Vec<u32>,
    loop_count: u32,
}

impl std::ops::Deref for OwnedLoopIntervals {
    type Target = [u32];

    #[inline(always)]
    fn deref(&self) -> &[u32] {
        &self.innermost
    }
}

impl OwnedLoopIntervals {
    #[inline(always)]
    pub fn innermost_slice(&self) -> &[u32] {
        &self.innermost
    }

    /// Test whether `block` lies inside `loop_id` with no panic paths, no `.min()`,
    /// and zero bounds checks on `enter[x]` or `leave[loop_id]`.
    #[inline(always)]
    pub fn contains(&self, loop_id: u32, block: u32) -> bool {
        let b = block as usize;
        if b >= self.innermost.len() {
            return false;
        }
        // SAFETY: `b < self.innermost.len()` checked above.
        let x = unsafe { *self.innermost.get_unchecked(b) };
        if x == NO_INDEX {
            return false;
        }
        let l = loop_id as usize;
        if l >= self.loop_count as usize {
            return false;
        }
        debug_assert!(
            (x as usize) < self.enter.len() && l < self.enter.len() && l < self.leave.len()
        );
        // SAFETY: Committed `OwnedLoopIntervals` guarantees every non-`NO_INDEX` entry of
        // `innermost` is `< loop_count <= enter.len() == leave.len()`, and `l < loop_count`.
        unsafe {
            let ex = *self.enter.get_unchecked(x as usize);
            *self.enter.get_unchecked(l) <= ex && ex < *self.leave.get_unchecked(l)
        }
    }

    /// Pre-load `loop_id`'s `(enter, leave)` interval once outside a hot loop so
    /// repeated membership tests perform only a single check on `block` and never
    /// reload `enter[loop_id]` / `leave[loop_id]`.
    #[inline(always)]
    pub fn filter(&self, loop_id: u32) -> LoopFilter<'_> {
        let l = loop_id as usize;
        if l < self.loop_count as usize {
            debug_assert!(l < self.enter.len() && l < self.leave.len());
            // SAFETY: Committed `OwnedLoopIntervals` guarantees `loop_count <= enter.len() == leave.len()`.
            let (start, end) =
                unsafe { (*self.enter.get_unchecked(l), *self.leave.get_unchecked(l)) };
            LoopFilter {
                innermost: &self.innermost,
                enter: &self.enter,
                start,
                end,
            }
        } else {
            LoopFilter {
                innermost: &[],
                enter: &[],
                start: 0,
                end: 0,
            }
        }
    }

    /// Reset `innermost` (`blks.len()` copies of `NO_INDEX`) and `dropped` (`blks.len()`
    /// zeros) in exact C++ allocation order, returning a builder bound to `'b` that tracks
    /// assigned loop IDs.
    #[inline]
    pub fn begin_build<'a, 'b>(
        &'a mut self,
        blks: IndexSpace<'b>,
    ) -> Result<OwnedLoopIntervalsBuilder<'b, 'a>, BadAlloc> {
        self.loop_count = 0;
        vector::assign(&mut self.innermost, blks.len(), NO_INDEX)?;
        vector::assign(&mut self.dropped, blks.len(), 0)?;
        Ok(OwnedLoopIntervalsBuilder {
            owner: self,
            next_loop: 0,
            _blks: blks._brand,
        })
    }
}

/// Pre-bound loop membership filter created by [`OwnedLoopIntervals::filter`].
#[derive(Clone, Copy)]
pub struct LoopFilter<'a> {
    innermost: &'a [u32],
    enter: &'a [u32],
    start: u32,
    end: u32,
}

impl LoopFilter<'_> {
    #[inline(always)]
    pub fn contains(self, block: u32) -> bool {
        let b = block as usize;
        if b >= self.innermost.len() {
            return false;
        }
        // SAFETY: `b < self.innermost.len()` checked above.
        let x = unsafe { *self.innermost.get_unchecked(b) };
        if x == NO_INDEX {
            return false;
        }
        debug_assert!((x as usize) < self.enter.len());
        // SAFETY: Every non-`NO_INDEX` entry of `innermost` is `< loop_count <= enter.len()`.
        let ex = unsafe { *self.enter.get_unchecked(x as usize) };
        self.start <= ex && ex < self.end
    }
}

/// Active builder for [`OwnedLoopIntervals`] guaranteeing every non-`NO_INDEX` entry
/// written to `innermost` is `< next_loop`, and every block index is bound to `'b`.
pub struct OwnedLoopIntervalsBuilder<'b, 'a> {
    owner: &'a mut OwnedLoopIntervals,
    next_loop: u32,
    _blks: Brand<'b>,
}

impl<'b> OwnedLoopIntervalsBuilder<'b, '_> {
    #[inline(always)]
    pub fn innermost_of(&self, b: ValidIdx<'b>) -> u32 {
        debug_assert!(b.usize() < self.owner.innermost.len());
        // SAFETY: `b` is branded by the exact `IndexSpace<'b>` passed to `begin_build`,
        // whose length equals `self.owner.innermost.len()`.
        unsafe { *self.owner.innermost.get_unchecked(b.usize()) }
    }

    #[inline(always)]
    pub fn mark_dropped(&mut self, blocks: &[ValidIdx<'b>]) {
        for &b in blocks {
            debug_assert!(b.usize() < self.owner.dropped.len());
            // SAFETY: `b` is branded by `IndexSpace<'b>` whose length equals `dropped.len()`.
            unsafe { *self.owner.dropped.get_unchecked_mut(b.usize()) = 1 };
        }
    }

    /// Assign sequential loop index `next_loop` to every block in `blocks`, returning
    /// the assigned ID (guaranteed `< next_loop` after this call).
    #[inline(always)]
    pub fn assign_loop(&mut self, blocks: &[ValidIdx<'b>]) -> u32 {
        let id = self.next_loop;
        if id == NO_INDEX {
            index_space_too_large(NO_INDEX as usize);
        }
        self.next_loop = id.wrapping_add(1);
        for &b in blocks {
            debug_assert!(b.usize() < self.owner.innermost.len());
            // SAFETY: `b` is branded by `IndexSpace<'b>` whose length equals `innermost.len()`.
            unsafe { *self.owner.innermost.get_unchecked_mut(b.usize()) = id };
        }
        id
    }

    /// Allocate `enter` and `leave` (`n` zeros each, exact C++ allocation order),
    /// then allocate `cursor` (`n` zeros) via `vector::assign`, let caller populate
    /// them via `DenseSliceMut`, and commit `loop_count = n`.
    #[inline]
    pub fn finish_intervals<R>(
        self,
        n: usize,
        cursor: &mut Vec<u32>,
        populate: impl for<'lp> FnOnce(
            IndexSpace<'lp>,
            DenseSliceMut<'lp, '_, u32>,
            DenseSliceMut<'lp, '_, u32>,
            DenseSliceMut<'lp, '_, u32>,
        ) -> R,
    ) -> Result<R, BadAlloc> {
        if n < self.next_loop as usize || n >= NO_INDEX as usize {
            invalid_csr_panic("OwnedLoopIntervals loop count smaller than assigned IDs");
        }
        vector::assign(&mut self.owner.enter, n, 0)?;
        vector::assign(&mut self.owner.leave, n, 0)?;
        vector::assign(cursor, n, 0)?;
        let res = IndexSpace::with(n, |lps| {
            let enter = lps.slice_mut(&mut self.owner.enter);
            let leave = lps.slice_mut(&mut self.owner.leave);
            let cursor_d = lps.slice_mut(cursor);
            populate(lps, enter, leave, cursor_d)
        });
        self.owner.loop_count = n as u32;
        Ok(res)
    }
}

/// Four equal-length shared slices checked once at construction so looking up one
/// index reads all four columns with a single bounds check.
#[derive(Clone, Copy)]
pub struct AlignedQuad<'a, T> {
    c0: &'a [T],
    c1: &'a [T],
    c2: &'a [T],
    c3: &'a [T],
    len: usize,
}

type QuadPair<T> = ((T, T, T, T), (T, T, T, T));
impl<'a, T: Copy> AlignedQuad<'a, T> {
    #[inline(always)]
    pub fn new(len: usize, c0: &'a [T], c1: &'a [T], c2: &'a [T], c3: &'a [T]) -> Self {
        if c0.len() < len || c1.len() < len || c2.len() < len || c3.len() < len {
            slice_too_short(c0.len().min(c1.len()).min(c2.len()).min(c3.len()), len);
        }
        Self {
            c0: &c0[..len],
            c1: &c1[..len],
            c2: &c2[..len],
            c3: &c3[..len],
            len,
        }
    }

    #[inline(always)]
    pub fn get(self, idx: u32) -> (T, T, T, T) {
        let i = idx as usize;
        if i >= self.len {
            index_oob(idx, self.len);
        }
        // SAFETY: `i < self.len == c0.len() == c1.len() == c2.len() == c3.len()`.
        unsafe {
            (
                *self.c0.get_unchecked(i),
                *self.c1.get_unchecked(i),
                *self.c2.get_unchecked(i),
                *self.c3.get_unchecked(i),
            )
        }
    }

    #[inline(always)]
    pub fn pair(self, a: u32, b: u32) -> QuadPair<T> {
        let (ai, bi) = (a as usize, b as usize);
        if ai >= self.len || bi >= self.len {
            index_oob(if ai >= self.len { a } else { b }, self.len);
        }
        // SAFETY: `ai < self.len` and `bi < self.len`, matching all four columns.
        unsafe {
            (
                (
                    *self.c0.get_unchecked(ai),
                    *self.c1.get_unchecked(ai),
                    *self.c2.get_unchecked(ai),
                    *self.c3.get_unchecked(ai),
                ),
                (
                    *self.c0.get_unchecked(bi),
                    *self.c1.get_unchecked(bi),
                    *self.c2.get_unchecked(bi),
                    *self.c3.get_unchecked(bi),
                ),
            )
        }
    }

    /// Validate `(a, b)` once and return two lazy row handles whose column
    /// accessors load each column on demand with zero extra bounds checks.
    #[inline(always)]
    pub fn pair_rows(self, a: u32, b: u32) -> (AlignedQuadRow<'a, T>, AlignedQuadRow<'a, T>) {
        let (ai, bi) = (a as usize, b as usize);
        if ai >= self.len || bi >= self.len {
            index_oob(if ai >= self.len { a } else { b }, self.len);
        }
        (
            AlignedQuadRow {
                quad: self,
                index: ai,
            },
            AlignedQuadRow {
                quad: self,
                index: bi,
            },
        )
    }
}

/// Lazy validated row handle into an [`AlignedQuad`]; reads each column on demand.
#[derive(Clone, Copy)]
pub struct AlignedQuadRow<'a, T> {
    quad: AlignedQuad<'a, T>,
    index: usize,
}

impl<T: Copy> AlignedQuadRow<'_, T> {
    #[inline(always)]
    pub fn c0(self) -> T {
        debug_assert!(self.index < self.quad.c0.len());
        // SAFETY: `index < quad.len == c0.len()` verified on construction.
        unsafe { *self.quad.c0.get_unchecked(self.index) }
    }

    #[inline(always)]
    pub fn c1(self) -> T {
        debug_assert!(self.index < self.quad.c1.len());
        // SAFETY: `index < quad.len == c1.len()` verified on construction.
        unsafe { *self.quad.c1.get_unchecked(self.index) }
    }

    #[inline(always)]
    pub fn c2(self) -> T {
        debug_assert!(self.index < self.quad.c2.len());
        // SAFETY: `index < quad.len == c2.len()` verified on construction.
        unsafe { *self.quad.c2.get_unchecked(self.index) }
    }

    #[inline(always)]
    pub fn c3(self) -> T {
        debug_assert!(self.index < self.quad.c3.len());
        // SAFETY: `index < quad.len == c3.len()` verified on construction.
        unsafe { *self.quad.c3.get_unchecked(self.index) }
    }
}

/// Owned monotonic entry store paired with a `FlatMap<K, u32, H>` index, active `live`
/// IDs, `saved_live` checkpoint stack, and `(id, S)` undo log.
///
/// Guarantees every `u32` stored in `index`, `live`, `saved_live`, and `undo` is strictly
/// `< entries.len()`, eliminating all bounds checks on `entries` lookups, updates, live
/// scans, and undo rollbacks while keeping exact C++ container drop and swap order.
///
/// `V: Copy` and `S: Copy` keep every element drop trivial, so no panic can
/// unwind out of a container update half done: `clear_expected` empties
/// `entries` before the containers holding ids into it, and when `upsert_live`
/// fails to grow `entries` the rejected value is dropped before the undo
/// record naming its id is popped.
///
/// ```
/// use urc_memory::flat_map_h::FlatMapHash;
/// use urc_memory::indexed::OwnedLiveMap;
/// #[derive(Default)]
/// struct H;
/// impl FlatMapHash<u32> for H {
///     fn hash(&self, key: &u32) -> u64 {
///         u64::from(*key)
///     }
/// }
/// #[derive(Clone, Copy)]
/// struct V(u64);
/// let mut map: OwnedLiveMap<u32, V, (), H> = OwnedLiveMap::new();
/// map.clear_expected(0).unwrap();
/// ```
///
/// A value (or undo) type with drop glue is refused, since its `Drop` could
/// panic in the middle of `clear_expected` (S-I-3):
///
/// ```compile_fail,E0277
/// use urc_memory::flat_map_h::FlatMapHash;
/// use urc_memory::indexed::OwnedLiveMap;
/// #[derive(Default)]
/// struct H;
/// impl FlatMapHash<u32> for H {
///     fn hash(&self, key: &u32) -> u64 {
///         u64::from(*key)
///     }
/// }
/// struct V(u64);
/// impl Drop for V {
///     fn drop(&mut self) {
///         panic!("V::drop");
///     }
/// }
/// let mut map: OwnedLiveMap<u32, V, (), H> = OwnedLiveMap::new();
/// map.clear_expected(0).unwrap();
/// ```
///
/// ```compile_fail,E0277
/// use urc_memory::flat_map_h::FlatMapHash;
/// use urc_memory::indexed::OwnedLiveMap;
/// #[derive(Default)]
/// struct H;
/// impl FlatMapHash<u32> for H {
///     fn hash(&self, key: &u32) -> u64 {
///         u64::from(*key)
///     }
/// }
/// let mut map: OwnedLiveMap<u32, u64, Vec<u8>, H> = OwnedLiveMap::new();
/// map.clear_expected(0).unwrap();
/// ```
pub struct OwnedLiveMap<K: Copy + CppDefault + PartialEq, V: Copy, S: Copy, H: FlatMapHash<K>> {
    // Drop order matches MemoryForwarding / Pool: saved_live, live, undo, entries, index.
    saved_live: Vec<u32>,
    live: Vec<u32>,
    undo: Vec<(u32, S)>,
    entries: Vec<V>,
    index: FlatMap<K, u32, H>,
}

impl<K: Copy + CppDefault + PartialEq, V: Copy, S: Copy, H: FlatMapHash<K> + Default> Default
    for OwnedLiveMap<K, V, S, H>
{
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Copy + CppDefault + PartialEq, V: Copy, S: Copy, H: FlatMapHash<K> + Default>
    OwnedLiveMap<K, V, S, H>
{
    pub fn new() -> Self {
        Self {
            saved_live: Vec::new(),
            live: Vec::new(),
            undo: Vec::new(),
            entries: Vec::new(),
            index: FlatMap::new(),
        }
    }
}

impl<K: Copy + CppDefault + PartialEq, V: Copy, S: Copy, H: FlatMapHash<K>>
    OwnedLiveMap<K, V, S, H>
{
    /// Swap all five backing containers in exact C++ pool-exchange order
    /// (`index`, `entries`, `undo`, `live`, `saved_live`).
    #[inline]
    pub fn swap(&mut self, other: &mut Self) {
        self.index.swap(&mut other.index);
        vector::swap(&mut self.entries, &mut other.entries);
        vector::swap(&mut self.undo, &mut other.undo);
        vector::swap(&mut self.live, &mut other.live);
        vector::swap(&mut self.saved_live, &mut other.saved_live);
    }

    /// Clear all five containers together with `expected` table sizing.
    #[inline]
    pub fn clear_expected(&mut self, expected: usize) -> Result<(), BadAlloc> {
        self.index.clear_expected(expected)?;
        self.entries.clear();
        self.undo.clear();
        self.live.clear();
        self.saved_live.clear();
        Ok(())
    }

    #[inline(always)]
    pub fn live_len(&self) -> usize {
        self.live.len()
    }

    #[inline(always)]
    pub fn is_live_empty(&self) -> bool {
        self.live.is_empty()
    }

    #[inline(always)]
    pub fn clear_live(&mut self) {
        self.live.clear();
    }

    #[inline(always)]
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    #[inline(always)]
    pub fn saved_live_len(&self) -> usize {
        self.saved_live.len()
    }

    /// Append current `live` IDs onto the `saved_live` checkpoint stack.
    #[inline(always)]
    pub fn save_live(&mut self) -> Result<(), BadAlloc> {
        sequence::insert(&mut self.saved_live, &self.live)
    }

    /// Restore `live` from `saved_live[mark..]` (without truncating `saved_live` yet so
    /// callers can mirror C++'s exact sequence with `zeros`).
    #[inline(always)]
    pub fn restore_live_from(&mut self, mark: usize) -> Result<(), BadAlloc> {
        sequence::assign(&mut self.live, &self.saved_live[mark..])
    }

    #[inline(always)]
    pub fn truncate_saved_live(&mut self, mark: usize) {
        self.saved_live.truncate(mark);
    }

    /// Look up `key` in the index and return `&V` with zero bounds checks on `entries`.
    #[inline(always)]
    pub fn find(&mut self, key: &K) -> Option<&V> {
        let idx = *self.index.find_mut(key)? as usize;
        debug_assert!(idx < self.entries.len());
        // SAFETY: Every value in `self.index` was inserted for an entry pushed to `self.entries`,
        // and `self.entries` is cleared only together with `self.index`.
        Some(unsafe { self.entries.get_unchecked(idx) })
    }

    /// Iterate all entries currently referenced by `live` with zero bounds checks on `entries`.
    #[inline(always)]
    pub fn live_values(&self) -> LiveValuesIter<'_, V> {
        LiveValuesIter {
            entries: &self.entries,
            live: self.live.iter(),
        }
    }

    /// Read the entry referenced at `live[pos]` (checks `pos < live.len()`, zero check on `entries`).
    #[inline(always)]
    pub fn live_entry(&self, pos: usize) -> &V {
        let idx = self.live[pos] as usize;
        debug_assert!(idx < self.entries.len());
        // SAFETY: Every element in `self.live` is `< self.entries.len()`.
        unsafe { self.entries.get_unchecked(idx) }
    }

    /// Record an undo snapshot for `live[pos]` and mutate its entry in place.
    #[inline(always)]
    pub fn drop_live_entry(
        &mut self,
        pos: usize,
        saved: S,
        clear: impl FnOnce(&mut V),
    ) -> Result<(), BadAlloc> {
        let id = self.live[pos];
        vector::push(&mut self.undo, (id, saved))?;
        let idx = id as usize;
        debug_assert!(idx < self.entries.len());
        // SAFETY: Every element in `self.live` is `< self.entries.len()`.
        clear(unsafe { self.entries.get_unchecked_mut(idx) });
        Ok(())
    }

    /// Snapshot and clear `live[pos]` on demand (only copying `S` when actually dropped).
    #[inline(always)]
    pub fn drop_live_entry_with(
        &mut self,
        pos: usize,
        save: impl FnOnce(&V) -> S,
        clear: impl FnOnce(&mut V),
    ) -> Result<(), BadAlloc> {
        let id = self.live[pos];
        let idx = id as usize;
        debug_assert!(idx < self.entries.len());
        // SAFETY: Every element in `self.live` is `< self.entries.len()`.
        let saved = save(unsafe { self.entries.get_unchecked(idx) });
        vector::push(&mut self.undo, (id, saved))?;
        // SAFETY: Same valid `idx < self.entries.len()`.
        clear(unsafe { self.entries.get_unchecked_mut(idx) });
        Ok(())
    }

    /// Compact `live[kept] = live[pos]` when retaining a live entry.
    #[inline(always)]
    pub fn keep_live_at(&mut self, kept: usize, pos: usize) {
        if kept != pos {
            let id = self.live[pos];
            self.live[kept] = id;
        }
    }

    #[inline(always)]
    pub fn truncate_live(&mut self, len: usize) {
        self.live.truncate(len);
    }

    /// Upsert `key` with exact C++ allocation/undo order and zero bounds checks on `entries`.
    #[inline(always)]
    pub fn upsert_live<C>(
        &mut self,
        key: &K,
        ctx: &mut C,
        is_live: impl FnOnce(&V, &C) -> bool,
        (max_live, on_overflow): (usize, impl FnOnce(&mut C)),
        make_value: impl FnOnce(&C) -> V,
        (save_existing, make_fresh_undo): (impl FnOnce(&V) -> S, impl FnOnce() -> S),
    ) -> Result<(), BadAlloc> {
        let existing = self.index.find_mut(key).copied();
        // SAFETY: Every index in `self.index` is `< self.entries.len()`.
        let live = existing
            .is_some_and(|i| is_live(unsafe { self.entries.get_unchecked(i as usize) }, ctx));
        if !live && self.live.len() >= max_live {
            self.live.clear();
            on_overflow(ctx);
        }
        let new_val = make_value(ctx);
        let entry_id = if let Some(idx) = existing {
            // SAFETY: `idx < self.entries.len()`.
            let saved = save_existing(unsafe { self.entries.get_unchecked(idx as usize) });
            vector::push(&mut self.undo, (idx, saved))?;
            // SAFETY: `idx < self.entries.len()`.
            unsafe { *self.entries.get_unchecked_mut(idx as usize) = new_val };
            idx
        } else {
            let idx = self.entries.len() as u32;
            if self.entries.len() >= NO_INDEX as usize {
                index_space_too_large(self.entries.len().saturating_add(1));
            }
            vector::push(&mut self.undo, (idx, make_fresh_undo()))?;
            if vector::push(&mut self.entries, new_val).is_err() {
                self.undo.pop();
                return Err(BadAlloc);
            }
            self.index.insert(key, &idx)?;
            idx
        };
        if !live {
            vector::push(&mut self.live, entry_id)?;
        }
        Ok(())
    }

    /// Replay and truncate undo records back to `mark` with zero bounds checks on `entries`.
    #[inline(always)]
    pub fn rollback_undo(&mut self, mark: usize, mut restore: impl FnMut(&mut V, S)) {
        if mark > self.undo.len() {
            index_oob(mark as u32, self.undo.len());
        }
        while self.undo.len() > mark {
            // SAFETY: `self.undo.len() > mark >= 0`.
            let (id, saved) = unsafe { self.undo.pop().unwrap_unchecked() };
            let idx = id as usize;
            debug_assert!(idx < self.entries.len());
            // SAFETY: Every `id` committed to `self.undo` is `< self.entries.len()`.
            restore(unsafe { self.entries.get_unchecked_mut(idx) }, saved);
        }
    }
}

/// Zero-check iterator over the live entries of an [`OwnedLiveMap`].
pub struct LiveValuesIter<'a, V> {
    entries: &'a [V],
    live: std::slice::Iter<'a, u32>,
}

impl<'a, V> Iterator for LiveValuesIter<'a, V> {
    type Item = &'a V;

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        let &id = self.live.next()?;
        debug_assert!((id as usize) < self.entries.len());
        // SAFETY: Every ID in `live` is `< self.entries.len()`.
        Some(unsafe { self.entries.get_unchecked(id as usize) })
    }

    #[inline(always)]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.live.size_hint()
    }
}

impl<V> ExactSizeIterator for LiveValuesIter<'_, V> {}

/// Proves a 1-indexed binary segment tree over `leaf_count` leaves stored in a
/// `2 * leaf_count`-element array (`1 <= leaf_count`, `2 * leaf_count < NO_INDEX`).
///
/// The paired [`IndexSpace`] has length `2 * leaf_count`, so every [`ValidIdx`]
/// produced by [`TreeRange`], [`TreeNode`], and [`TreeInternal`] is proven
/// `< 2 * leaf_count` by induction and indexes matching [`DenseSlice`] /
/// [`DenseSliceMut`] views without per-access bounds checks or power-of-two masks.
#[derive(Clone, Copy)]
pub struct BinaryTreeSpace<'id> {
    leaf_count: usize,
    _brand: Brand<'id>,
}

/// Bottom-up inclusive leaf-range cursor over a [`BinaryTreeSpace`].
///
/// Invariant: `1 <= l <= 2 * leaf_count`, `r < 2 * leaf_count`, and whenever
/// `l <= r`, `1 <= l <= r < 2 * leaf_count`.
#[derive(Clone, Copy)]
pub struct TreeRange<'id> {
    l: usize,
    r: usize,
    _brand: Brand<'id>,
}

/// A boundary ancestor cursor in `0..2 * leaf_count` that steps strictly upward
/// via right-shift (`raw >>= 1`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TreeNode<'id> {
    raw: usize,
    _brand: Brand<'id>,
}

/// An internal node index in `0..leaf_count` whose node (`raw`) and both
/// children (`2 * raw`, `2 * raw + 1`) are all `< 2 * leaf_count`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TreeInternal<'id> {
    raw: usize,
    _brand: Brand<'id>,
}

impl BinaryTreeSpace<'_> {
    /// Introduce a branded binary tree over `leaf_count` leaves and its paired
    /// `2 * leaf_count`-element [`IndexSpace`].
    #[inline(always)]
    pub fn with<R>(
        leaf_count: usize,
        f: impl for<'id> FnOnce(BinaryTreeSpace<'id>, IndexSpace<'id>) -> R,
    ) -> R {
        let Some(total) = leaf_count.checked_mul(2) else {
            index_space_too_large(leaf_count);
        };
        if leaf_count == 0 || total >= NO_INDEX as usize {
            index_space_too_large(leaf_count);
        }
        f(
            BinaryTreeSpace {
                leaf_count,
                _brand: PhantomData,
            },
            IndexSpace {
                len: total,
                _brand: PhantomData,
            },
        )
    }

    /// Validate a segment-tree range `(first..=last)` and two backing arrays of
    /// at least `2 * leaf_count` entries with zero panic paths, returning `None`
    /// so the caller can fall back when out of range or partially built.
    #[inline(always)]
    pub fn try_with_pair_bounds<T, R>(
        leaf_count: usize,
        s0: &[T],
        s1: &[T],
        first: u32,
        last: u32,
        f: impl for<'id> FnOnce(
            TreeRange<'id>,
            TreeNode<'id>,
            TreeNode<'id>,
            DenseSlice<'id, '_, T>,
            DenseSlice<'id, '_, T>,
        ) -> R,
    ) -> Option<R> {
        let total = leaf_count.saturating_mul(2);
        if first > last
            || (last as usize) >= leaf_count
            || total >= NO_INDEX as usize
            || s0.len() < total
            || s1.len() < total
        {
            return None;
        }
        let l = first as usize + leaf_count;
        let r = last as usize + leaf_count;
        let la = if first == 0 { 0 } else { l - 1 };
        let ra = if (last as usize) + 1 == leaf_count {
            0
        } else {
            r + 1
        };
        Some(f(
            TreeRange {
                l,
                r,
                _brand: PhantomData,
            },
            TreeNode {
                raw: la,
                _brand: PhantomData,
            },
            TreeNode {
                raw: ra,
                _brand: PhantomData,
            },
            DenseSlice {
                data: s0,
                _brand: PhantomData,
            },
            DenseSlice {
                data: s1,
                _brand: PhantomData,
            },
        ))
    }

    /// Mutable pair variant for bottom-up range updates with parent cursors and
    /// zero panic paths.
    #[inline(always)]
    pub fn try_with_pair_parents_mut<T, R>(
        leaf_count: usize,
        s0: &mut [T],
        s1: &mut [T],
        first: u32,
        last: u32,
        f: impl for<'id> FnOnce(
            TreeRange<'id>,
            TreeInternal<'id>,
            TreeInternal<'id>,
            DenseSliceMut<'id, '_, T>,
            DenseSliceMut<'id, '_, T>,
        ) -> R,
    ) -> Option<R> {
        let total = leaf_count.saturating_mul(2);
        if first > last
            || (last as usize) >= leaf_count
            || total >= NO_INDEX as usize
            || s0.len() < total
            || s1.len() < total
        {
            return None;
        }
        let l = first as usize + leaf_count;
        let r = last as usize + leaf_count;
        Some(f(
            TreeRange {
                l,
                r,
                _brand: PhantomData,
            },
            TreeInternal {
                raw: l >> 1,
                _brand: PhantomData,
            },
            TreeInternal {
                raw: r >> 1,
                _brand: PhantomData,
            },
            DenseSliceMut {
                data: s0,
                _brand: PhantomData,
            },
            DenseSliceMut {
                data: s1,
                _brand: PhantomData,
            },
        ))
    }

    /// Mutable four-array variant for `PressureTree::add` with parent cursors
    /// and zero panic paths.
    #[inline(always)]
    pub fn try_with_quad_parents_mut<A, B, R>(
        leaf_count: usize,
        (a0, a1): (&mut [A], &mut [A]),
        (b0, b1): (&mut [B], &mut [B]),
        first: u32,
        last: u32,
        f: impl for<'id> FnOnce(
            TreeRange<'id>,
            TreeInternal<'id>,
            TreeInternal<'id>,
            DenseSliceMut<'id, '_, A>,
            DenseSliceMut<'id, '_, A>,
            DenseSliceMut<'id, '_, B>,
            DenseSliceMut<'id, '_, B>,
        ) -> R,
    ) -> Option<R> {
        let total = leaf_count.saturating_mul(2);
        if first > last
            || (last as usize) >= leaf_count
            || total >= NO_INDEX as usize
            || a0.len() < total
            || a1.len() < total
            || b0.len() < total
            || b1.len() < total
        {
            return None;
        }
        let l = first as usize + leaf_count;
        let r = last as usize + leaf_count;
        Some(f(
            TreeRange {
                l,
                r,
                _brand: PhantomData,
            },
            TreeInternal {
                raw: l >> 1,
                _brand: PhantomData,
            },
            TreeInternal {
                raw: r >> 1,
                _brand: PhantomData,
            },
            DenseSliceMut {
                data: a0,
                _brand: PhantomData,
            },
            DenseSliceMut {
                data: a1,
                _brand: PhantomData,
            },
            DenseSliceMut {
                data: b0,
                _brand: PhantomData,
            },
            DenseSliceMut {
                data: b1,
                _brand: PhantomData,
            },
        ))
    }
}

impl<'id> BinaryTreeSpace<'id> {
    /// Validate `first <= last < leaf_count` once and return the bottom-up
    /// range cursor along with its left/right boundary neighbor nodes (`0` if
    /// the range touches the corresponding tree edge).
    #[inline(always)]
    pub fn leaf_range_with_bounds(
        self,
        first: u32,
        last: u32,
    ) -> (TreeRange<'id>, TreeNode<'id>, TreeNode<'id>) {
        if first > last || (last as usize) >= self.leaf_count {
            invalid_range_panic(first, last, self.leaf_count);
        }
        let l = first as usize + self.leaf_count;
        let r = last as usize + self.leaf_count;
        let la = if first == 0 { 0 } else { l - 1 };
        let ra = if (last as usize) + 1 == self.leaf_count {
            0
        } else {
            r + 1
        };
        (
            TreeRange {
                l,
                r,
                _brand: self._brand,
            },
            TreeNode {
                raw: la,
                _brand: self._brand,
            },
            TreeNode {
                raw: ra,
                _brand: self._brand,
            },
        )
    }

    /// Validate `first <= last < leaf_count` once and return the bottom-up
    /// range cursor along with the initial parent internal nodes of `first`
    /// and `last` (`l0 >> 1`, `r0 >> 1`).
    #[inline(always)]
    pub fn leaf_range_with_parents(
        self,
        first: u32,
        last: u32,
    ) -> (TreeRange<'id>, TreeInternal<'id>, TreeInternal<'id>) {
        if first > last || (last as usize) >= self.leaf_count {
            invalid_range_panic(first, last, self.leaf_count);
        }
        let l = first as usize + self.leaf_count;
        let r = last as usize + self.leaf_count;
        (
            TreeRange {
                l,
                r,
                _brand: self._brand,
            },
            TreeInternal {
                raw: l >> 1,
                _brand: self._brand,
            },
            TreeInternal {
                raw: r >> 1,
                _brand: self._brand,
            },
        )
    }
}

impl<'id> TreeRange<'id> {
    /// Advance one level up the segment tree, returning any left and/or right
    /// boundary node visited at the current level.
    #[inline(always)]
    pub fn step(&mut self) -> Option<(Option<ValidIdx<'id>>, Option<ValidIdx<'id>>)> {
        if self.l > self.r {
            return None;
        }
        let left = if self.l & 1 != 0 {
            let v = ValidIdx {
                raw: self.l as u32,
                _brand: self._brand,
            };
            self.l += 1;
            Some(v)
        } else {
            None
        };
        let right = if self.r & 1 == 0 {
            let v = ValidIdx {
                raw: self.r as u32,
                _brand: self._brand,
            };
            self.r -= 1;
            Some(v)
        } else {
            None
        };
        self.l >>= 1;
        self.r >>= 1;
        Some((left, right))
    }
}

impl<'id> TreeNode<'id> {
    #[inline(always)]
    pub const fn is_nonzero(self) -> bool {
        self.raw != 0
    }

    #[inline(always)]
    pub const fn gt_root(self) -> bool {
        self.raw > 1
    }

    #[inline(always)]
    pub fn step_up(&mut self) -> ValidIdx<'id> {
        self.raw >>= 1;
        ValidIdx {
            raw: self.raw as u32,
            _brand: self._brand,
        }
    }
}

impl<'id> TreeInternal<'id> {
    #[inline(always)]
    pub const fn is_nonzero(self) -> bool {
        self.raw != 0
    }

    #[inline(always)]
    pub const fn node(self) -> ValidIdx<'id> {
        ValidIdx {
            raw: self.raw as u32,
            _brand: self._brand,
        }
    }

    #[inline(always)]
    pub const fn left_child(self) -> ValidIdx<'id> {
        ValidIdx {
            raw: (self.raw << 1) as u32,
            _brand: self._brand,
        }
    }

    #[inline(always)]
    pub const fn right_child(self) -> ValidIdx<'id> {
        ValidIdx {
            raw: ((self.raw << 1) | 1) as u32,
            _brand: self._brand,
        }
    }

    #[inline(always)]
    pub const fn parent(self) -> Self {
        Self {
            raw: self.raw >> 1,
            _brand: self._brand,
        }
    }
}

mod owned_csr;

#[cfg(test)]
mod tests;
