//! Safe, rewindable typed arena pool with exact `Arena` slab-growth parity.
//!
//! Allocations return compact 8-byte [`TaggedPoolAddr`] handles instead of raw
//! pointers or long-lived references, so rewinding a pool never creates
//! dangling references and stale or wrong-pool addresses panic deterministically.

use super::storage_slot::StorageSlot;
use super::{BadAlloc, CppDefault};
use std::alloc::{Layout, alloc, dealloc};
use std::marker::PhantomData;
use std::mem::{MaybeUninit, align_of, needs_drop, size_of};
use std::ops::{Deref, DerefMut};
use std::ptr::{self, NonNull};

const FIRST_BLOCK_SIZE: usize = 16 * 1024;
const MAX_BLOCK_GROWTH: usize = 8 * 1024 * 1024;
/// Matches `size_of::<arena_h::Block>()` (two pointer-sized words) so slab
/// capacity and block-growth thresholds match `Arena::allocate_slow` exactly.
const BLOCK_HEADER: usize = size_of::<[*mut u8; 2]>();

const _: () = assert!(BLOCK_HEADER == 2 * size_of::<usize>());
const _: () = assert!(align_of::<u128>() == 16);

/// Identifies which evaluator pool owns a [`TaggedPoolAddr`].
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PoolKind {
    Scratch = 0,
    Mutable = 1,
    Immutable = 2,
}

/// Compact 8-byte pool handle encoding a 2-bit [`PoolKind`], a 30-bit block
/// index, and a 32-bit element index within that block.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TaggedPoolAddr {
    block_and_kind: u32,
    index: u32,
}

const _: () = assert!(size_of::<TaggedPoolAddr>() == 8 && align_of::<TaggedPoolAddr>() == 4);

impl TaggedPoolAddr {
    const KIND_SHIFT: u32 = 30;
    const BLOCK_MASK: u32 = (1u32 << 30) - 1;

    /// Null sentinel (`kind` bits = `3`, disjoint from every valid [`PoolKind`]).
    pub const NULL: Self = Self {
        block_and_kind: u32::MAX,
        index: u32::MAX,
    };

    #[inline(always)]
    const fn from_parts(kind: PoolKind, block: u32, index: u32) -> Self {
        debug_assert!(block <= Self::BLOCK_MASK);
        Self {
            block_and_kind: ((kind as u32) << Self::KIND_SHIFT) | block,
            index,
        }
    }

    #[inline(always)]
    pub const fn is_null(self) -> bool {
        self.block_and_kind == u32::MAX && self.index == u32::MAX
    }

    #[inline(always)]
    pub const fn kind(self) -> Option<PoolKind> {
        match self.block_and_kind >> Self::KIND_SHIFT {
            0 => Some(PoolKind::Scratch),
            1 => Some(PoolKind::Mutable),
            2 => Some(PoolKind::Immutable),
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn block(self) -> u32 {
        self.block_and_kind & Self::BLOCK_MASK
    }

    #[inline(always)]
    pub const fn index(self) -> u32 {
        self.index
    }

    #[inline(always)]
    pub const fn offset(self, delta: u32) -> Self {
        assert!(!self.is_null(), "cannot offset null TaggedPoolAddr");
        match self.index.checked_add(delta) {
            Some(index) => Self {
                block_and_kind: self.block_and_kind,
                index,
            },
            None => panic!("TaggedPoolAddr index overflow"),
        }
    }

    /// Packed 64-bit identity key for hash/identity maps without raw pointers.
    #[inline(always)]
    pub const fn key_bits(self) -> u64 {
        ((self.block_and_kind as u64) << 32) | self.index as u64
    }
}

impl CppDefault for TaggedPoolAddr {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

/// Snapshot of a [`RewindPool`] watermark for later [`RewindPool::rewind`].
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PoolMark {
    block_count: u32,
    used: u32,
}

impl PoolMark {
    pub const EMPTY: Self = Self {
        block_count: 0,
        used: 0,
    };
}

impl Default for PoolMark {
    #[inline(always)]
    fn default() -> Self {
        Self::EMPTY
    }
}

impl CppDefault for PoolMark {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

struct PoolBlock<T> {
    raw: NonNull<u8>,
    block_size: usize,
    data: NonNull<T>,
    cap: u32,
    used: u32,
}

#[inline]
fn dealloc_slab(raw: NonNull<u8>, block_size: usize) {
    // SAFETY: every slab in `RewindPool` was allocated with `std::alloc::alloc`
    // using `Layout::from_size_align(block_size, align_of::<u128>())`, is owned
    // exclusively by this pool, and holds `T: Copy` values with no drop glue.
    unsafe {
        let layout = Layout::from_size_align_unchecked(block_size, align_of::<u128>());
        dealloc(raw.as_ptr(), layout);
    }
}

/// Rewindable typed arena pool for `Copy` non-ZST records.
///
/// Tracks dynamic borrow state (`borrow`) for reentrant [`StorageSlot`]
/// closures so conflicting reentrant reads/writes/rewinds panic instead of
/// aliasing or dangling.
pub struct RewindPool<T: Copy> {
    kind: PoolKind,
    bytes_reserved: usize,
    blocks: Vec<PoolBlock<T>>,
    borrow: i32,
}

impl<T: Copy> Drop for RewindPool<T> {
    fn drop(&mut self) {
        debug_assert!(self.borrow == 0, "RewindPool dropped while borrowed");
        for block in self.blocks.drain(..) {
            dealloc_slab(block.raw, block.block_size);
        }
    }
}

impl<T: Copy> RewindPool<T> {
    #[inline]
    pub fn new(kind: PoolKind) -> Self {
        const {
            assert!(
                !needs_drop::<T>(),
                "RewindPool elements cannot require Drop"
            );
            assert!(
                size_of::<T>() > 0,
                "RewindPool does not support zero-sized types"
            );
        }
        Self {
            kind,
            bytes_reserved: 0,
            blocks: Vec::new(),
            borrow: 0,
        }
    }

    #[inline(always)]
    pub const fn kind(&self) -> PoolKind {
        self.kind
    }

    #[inline(always)]
    pub const fn bytes_reserved(&self) -> usize {
        self.bytes_reserved
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.blocks.first().is_none_or(|b| b.used == 0)
    }

    #[inline(always)]
    pub fn mark(&self) -> PoolMark {
        PoolMark {
            block_count: self.blocks.len() as u32,
            used: self.blocks.last().map_or(0, |b| b.used),
        }
    }

    #[inline]
    pub fn rewind(&mut self, mark: PoolMark) {
        debug_assert!(self.borrow == 0, "RewindPool::rewind during active borrow");
        if self.mark() == mark {
            return;
        }
        self.rewind_changed(mark);
    }

    #[inline(never)]
    fn rewind_changed(&mut self, mark: PoolMark) {
        let target_blocks = mark.block_count as usize;
        assert!(
            target_blocks <= self.blocks.len(),
            "RewindPool::rewind target exceeds current block count"
        );
        if self.blocks.len() == target_blocks {
            if let Some(last) = self.blocks.last_mut() {
                assert!(
                    mark.used <= last.used,
                    "RewindPool::rewind target exceeds current block usage"
                );
                last.used = mark.used;
            } else {
                assert!(
                    mark.used == 0,
                    "RewindPool::rewind non-zero usage on empty pool"
                );
            }
            return;
        }
        while self.blocks.len() > target_blocks {
            if let Some(block) = self.blocks.pop() {
                self.bytes_reserved = self.bytes_reserved.wrapping_sub(block.block_size);
                dealloc_slab(block.raw, block.block_size);
            }
        }
        if let Some(last) = self.blocks.last_mut() {
            assert!(
                mark.used <= last.used,
                "RewindPool::rewind target exceeds retained block usage"
            );
            last.used = mark.used;
        } else {
            assert!(
                mark.used == 0,
                "RewindPool::rewind non-zero usage on empty pool"
            );
        }
    }

    #[cold]
    #[inline(never)]
    fn alloc_block(&mut self, count: usize) -> Result<u32, BadAlloc> {
        if self.blocks.len() >= (1usize << TaggedPoolAddr::KIND_SHIFT) {
            return Err(BadAlloc);
        }
        let size = size_of::<T>().checked_mul(count).ok_or(BadAlloc)?;
        if size > isize::MAX as usize {
            return Err(BadAlloc);
        }
        let alignment = align_of::<T>();
        let mut block_size = if self.bytes_reserved == 0 {
            FIRST_BLOCK_SIZE
        } else {
            self.bytes_reserved
        };
        if block_size > MAX_BLOCK_GROWTH {
            block_size = MAX_BLOCK_GROWTH;
        }
        let Some(needed) = BLOCK_HEADER
            .checked_add(size)
            .and_then(|n| n.checked_add(alignment))
        else {
            std::hint::cold_path();
            return Err(BadAlloc);
        };
        if block_size < needed {
            block_size = needed;
        }
        let Ok(layout) = Layout::from_size_align(block_size, align_of::<u128>()) else {
            std::hint::cold_path();
            return Err(BadAlloc);
        };
        self.blocks.try_reserve(1).map_err(|_| BadAlloc)?;
        // SAFETY: `layout` has nonzero size (`needed >= BLOCK_HEADER + alignment > 0`)
        // and valid power-of-two alignment `align_of::<u128>()`. Null is checked below.
        let raw = unsafe { alloc(layout) };
        let Some(raw) = NonNull::new(raw) else {
            return Err(BadAlloc);
        };
        let base_addr = raw.as_ptr().addr() + BLOCK_HEADER;
        let aligned_addr = (base_addr + alignment - 1) & !(alignment - 1);
        let offset = aligned_addr - raw.as_ptr().addr();
        let cap = ((block_size - offset) / size_of::<T>()).min(u32::MAX as usize) as u32;
        debug_assert!(cap as usize >= count);
        // SAFETY: `offset < BLOCK_HEADER + alignment < needed <= block_size`, so
        // `raw.as_ptr().add(offset)` stays inside the fresh slab and is aligned for `T`.
        let data = unsafe { NonNull::new_unchecked(raw.as_ptr().add(offset).cast::<T>()) };
        let block_idx = self.blocks.len() as u32;
        self.blocks.push(PoolBlock {
            raw,
            block_size,
            data,
            cap,
            used: 0,
        });
        self.bytes_reserved = self.bytes_reserved.wrapping_add(block_size);
        Ok(block_idx)
    }

    #[inline]
    fn reserve_slots(&mut self, count: usize) -> Result<(u32, u32, *mut T), BadAlloc> {
        debug_assert!(count > 0);
        let count_u32 = u32::try_from(count).map_err(|_| BadAlloc)?;
        let block_idx = match self.blocks.last() {
            Some(last) if count_u32 <= last.cap - last.used => (self.blocks.len() - 1) as u32,
            _ => self.alloc_block(count)?,
        };
        let block = &self.blocks[block_idx as usize];
        let start = block.used;
        debug_assert!(count_u32 <= block.cap - start);
        // SAFETY: `start + count <= block.cap`, so `block.data.add(start)` stays
        // within the allocated slab and addresses `count` disjoint fresh `T` slots.
        let ptr = unsafe { block.data.as_ptr().add(start as usize) };
        Ok((block_idx, start, ptr))
    }

    #[inline]
    pub fn alloc_one(&mut self, val: T) -> Result<TaggedPoolAddr, BadAlloc> {
        let (block_idx, start, dst) = self.reserve_slots(1)?;
        // SAFETY: `reserve_slots(1)` returned one aligned unaliased tail slot in
        // `block_idx` beyond `block.used`.
        unsafe { dst.write(val) };
        self.blocks[block_idx as usize].used = start + 1;
        Ok(TaggedPoolAddr::from_parts(self.kind, block_idx, start))
    }

    #[inline]
    pub fn alloc_slice_fill(&mut self, len: usize, val: T) -> Result<TaggedPoolAddr, BadAlloc> {
        let actual = len.max(1);
        let (block_idx, start, dst) = self.reserve_slots(actual)?;
        // SAFETY: `reserve_slots(actual)` returned `actual` aligned unaliased tail
        // slots in `block_idx` beyond `block.used`.
        unsafe {
            for i in 0..actual {
                dst.add(i).write(val);
            }
        }
        self.blocks[block_idx as usize].used = start + actual as u32;
        Ok(TaggedPoolAddr::from_parts(self.kind, block_idx, start))
    }

    /// Copies `src` into fresh pool storage, preserving `Arena::copy_array`'s
    /// one-element reservation (initialized with `empty_fill`) when `src` is empty.
    #[inline]
    pub fn copy_slice(&mut self, src: &[T], empty_fill: T) -> Result<TaggedPoolAddr, BadAlloc> {
        if src.is_empty() {
            return self.alloc_one(empty_fill);
        }
        let (block_idx, start, dst) = self.reserve_slots(src.len())?;
        // SAFETY: `src` is valid for `src.len()` elements and cannot overlap the
        // newly reserved tail slots beyond `block.used`.
        unsafe { ptr::copy_nonoverlapping(src.as_ptr(), dst, src.len()) };
        self.blocks[block_idx as usize].used = start + src.len() as u32;
        Ok(TaggedPoolAddr::from_parts(self.kind, block_idx, start))
    }

    #[inline]
    fn get_ptr(&self, addr: TaggedPoolAddr) -> *mut T {
        assert!(
            addr.kind() == Some(self.kind),
            "TaggedPoolAddr pool kind mismatch or null"
        );
        let block = &self.blocks[addr.block() as usize];
        let idx = addr.index();
        assert!(idx < block.used, "TaggedPoolAddr index out of bounds");
        // SAFETY: `idx < block.used <= block.cap`, so `block.data.add(idx)`
        // addresses an initialized element within this live slab.
        unsafe { block.data.as_ptr().add(idx as usize) }
    }

    #[inline]
    fn slice_ptr(&self, addr: TaggedPoolAddr, len: usize) -> Option<*mut T> {
        if len == 0 {
            if !addr.is_null() {
                assert!(
                    addr.kind() == Some(self.kind),
                    "TaggedPoolAddr pool kind mismatch"
                );
                let block = &self.blocks[addr.block() as usize];
                assert!(
                    addr.index() <= block.used,
                    "TaggedPoolAddr empty slice index out of bounds"
                );
            }
            return None;
        }
        assert!(
            addr.kind() == Some(self.kind),
            "TaggedPoolAddr pool kind mismatch or null"
        );
        let block = &self.blocks[addr.block() as usize];
        let start = addr.index() as usize;
        let end = start
            .checked_add(len)
            .expect("TaggedPoolAddr slice length overflow");
        assert!(
            end <= block.used as usize,
            "TaggedPoolAddr slice out of bounds"
        );
        // SAFETY: `start + len <= block.used <= block.cap`, so the contiguous
        // range `[start, start + len)` lies within initialized slab storage.
        Some(unsafe { block.data.as_ptr().add(start) })
    }

    #[inline]
    pub fn get(&self, addr: TaggedPoolAddr) -> &T {
        let ptr = self.get_ptr(addr);
        // SAFETY: `get_ptr` verified an initialized element in this live pool,
        // and `&self` excludes concurrent mutable borrows.
        unsafe { &*ptr }
    }

    #[inline]
    pub fn get_mut(&mut self, addr: TaggedPoolAddr) -> &mut T {
        let ptr = self.get_ptr(addr);
        // SAFETY: `get_ptr` verified an initialized element in this live pool,
        // and `&mut self` grants exclusive access.
        unsafe { &mut *ptr }
    }

    #[inline]
    pub fn slice(&self, addr: TaggedPoolAddr, len: usize) -> &[T] {
        match self.slice_ptr(addr, len) {
            None => &[],
            // SAFETY: `slice_ptr` verified `len` initialized elements in this
            // live pool, and `&self` excludes concurrent mutable borrows.
            Some(ptr) => unsafe { std::slice::from_raw_parts(ptr, len) },
        }
    }

    #[inline]
    pub fn slice_mut(&mut self, addr: TaggedPoolAddr, len: usize) -> &mut [T] {
        match self.slice_ptr(addr, len) {
            None => &mut [],
            // SAFETY: `slice_ptr` verified `len` initialized elements in this
            // live pool, and `&mut self` grants exclusive access.
            Some(ptr) => unsafe { std::slice::from_raw_parts_mut(ptr, len) },
        }
    }

    #[inline(always)]
    pub fn shares_block(&self, a: TaggedPoolAddr, b: TaggedPoolAddr) -> bool {
        a.kind() == Some(self.kind)
            && b.kind() == Some(self.kind)
            && a.block() == b.block()
            && (a.block() as usize) < self.blocks.len()
    }

    #[inline(always)]
    pub fn in_pool(&self, addr: TaggedPoolAddr) -> bool {
        addr.kind() == Some(self.kind)
            && self
                .blocks
                .get(addr.block() as usize)
                .is_some_and(|b| addr.index() < b.used)
    }
}

/// RAII shared borrow guard over a single element in a [`RewindPool`] or
/// [`StorageSlot<RewindPool<T>>`].
pub struct PoolRef<'a, T: Copy> {
    ptr: NonNull<T>,
    slot: Option<&'a StorageSlot<RewindPool<T>>>,
    _marker: PhantomData<&'a T>,
}

impl<'a, T: Copy> PoolRef<'a, T> {
    #[inline(always)]
    pub fn from_ref(value: &'a T) -> Self {
        Self {
            ptr: NonNull::from(value),
            slot: None,
            _marker: PhantomData,
        }
    }
}

impl<T: Copy> Deref for PoolRef<'_, T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        // SAFETY: `ptr` addresses an initialized element live for `'a`; if
        // backed by `slot`, the active shared borrow count blocks conflicting writes/rewinds.
        unsafe { self.ptr.as_ref() }
    }
}

impl<T: Copy> Drop for PoolRef<'_, T> {
    #[inline(always)]
    fn drop(&mut self) {
        if let Some(slot) = self.slot {
            // SAFETY: `RewindPool.borrow` is disjoint from slab storage; no
            // `&RewindPool`/`&mut RewindPool` header borrow is active during drop.
            unsafe {
                (*slot.raw()).borrow -= 1;
            }
        }
    }
}

/// RAII exclusive borrow guard over a single element in a [`RewindPool`] or
/// [`StorageSlot<RewindPool<T>>`].
pub struct PoolMut<'a, T: Copy> {
    ptr: NonNull<T>,
    slot: Option<&'a StorageSlot<RewindPool<T>>>,
    _marker: PhantomData<&'a mut T>,
}

impl<'a, T: Copy> PoolMut<'a, T> {
    #[inline(always)]
    pub fn from_mut(value: &'a mut T) -> Self {
        Self {
            ptr: NonNull::from(value),
            slot: None,
            _marker: PhantomData,
        }
    }
}

impl<T: Copy> Deref for PoolMut<'_, T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        // SAFETY: `ptr` addresses an initialized element exclusively borrowed for `'a`.
        unsafe { self.ptr.as_ref() }
    }
}

impl<T: Copy> DerefMut for PoolMut<'_, T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: `ptr` addresses an initialized element exclusively borrowed for `'a`;
        // if backed by `slot`, `borrow == -1` blocks all conflicting accesses.
        unsafe { self.ptr.as_mut() }
    }
}

impl<T: Copy> Drop for PoolMut<'_, T> {
    #[inline(always)]
    fn drop(&mut self) {
        if let Some(slot) = self.slot {
            // SAFETY: `RewindPool.borrow` is disjoint from slab storage; no
            // `&RewindPool`/`&mut RewindPool` header borrow is active during drop.
            unsafe {
                (*slot.raw()).borrow = 0;
            }
        }
    }
}

/// RAII shared borrow guard over a contiguous slice in a [`RewindPool`] or
/// [`StorageSlot<RewindPool<T>>`].
pub struct PoolSlice<'a, T: Copy> {
    ptr: NonNull<T>,
    len: usize,
    slot: Option<&'a StorageSlot<RewindPool<T>>>,
    _marker: PhantomData<&'a [T]>,
}

impl<'a, T: Copy> PoolSlice<'a, T> {
    #[inline(always)]
    pub fn from_slice(value: &'a [T]) -> Self {
        Self {
            ptr: NonNull::new(value.as_ptr().cast_mut()).unwrap_or(NonNull::dangling()),
            len: value.len(),
            slot: None,
            _marker: PhantomData,
        }
    }
}

impl<T: Copy> Deref for PoolSlice<'_, T> {
    type Target = [T];
    #[inline(always)]
    fn deref(&self) -> &[T] {
        if self.len == 0 {
            &[]
        } else {
            // SAFETY: `ptr` addresses `len` initialized contiguous elements live for `'a`.
            unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
        }
    }
}

impl<T: Copy> Drop for PoolSlice<'_, T> {
    #[inline(always)]
    fn drop(&mut self) {
        if let Some(slot) = self.slot {
            // SAFETY: `RewindPool.borrow` is disjoint from slab storage; no
            // `&RewindPool`/`&mut RewindPool` header borrow is active during drop.
            unsafe {
                (*slot.raw()).borrow -= 1;
            }
        }
    }
}

/// RAII exclusive borrow guard over a contiguous slice in a [`RewindPool`] or
/// [`StorageSlot<RewindPool<T>>`].
pub struct PoolSliceMut<'a, T: Copy> {
    ptr: NonNull<T>,
    len: usize,
    slot: Option<&'a StorageSlot<RewindPool<T>>>,
    _marker: PhantomData<&'a mut [T]>,
}

impl<'a, T: Copy> PoolSliceMut<'a, T> {
    #[inline(always)]
    pub fn from_slice_mut(value: &'a mut [T]) -> Self {
        Self {
            ptr: NonNull::new(value.as_mut_ptr()).unwrap_or(NonNull::dangling()),
            len: value.len(),
            slot: None,
            _marker: PhantomData,
        }
    }
}

impl<T: Copy> Deref for PoolSliceMut<'_, T> {
    type Target = [T];
    #[inline(always)]
    fn deref(&self) -> &[T] {
        if self.len == 0 {
            &[]
        } else {
            // SAFETY: `ptr` addresses `len` initialized contiguous elements live for `'a`.
            unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
        }
    }
}

impl<T: Copy> DerefMut for PoolSliceMut<'_, T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut [T] {
        if self.len == 0 {
            &mut []
        } else {
            // SAFETY: `ptr` addresses `len` initialized contiguous elements
            // exclusively borrowed for `'a`.
            unsafe { std::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
        }
    }
}

impl<T: Copy> Drop for PoolSliceMut<'_, T> {
    #[inline(always)]
    fn drop(&mut self) {
        if let Some(slot) = self.slot {
            // SAFETY: `RewindPool.borrow` is disjoint from slab storage; no
            // `&RewindPool`/`&mut RewindPool` header borrow is active during drop.
            unsafe {
                (*slot.raw()).borrow = 0;
            }
        }
    }
}

impl<T: Copy> StorageSlot<RewindPool<T>> {
    #[inline(always)]
    fn read_meta<R>(&self, f: impl FnOnce(&RewindPool<T>) -> R) -> R {
        // SAFETY: `f` is a private non-reentrant metadata reader in this module
        // that inspects only `RewindPool` header fields and never touches slab data.
        f(unsafe { &*self.raw() })
    }

    #[inline(always)]
    fn mut_tail<R>(&self, f: impl FnOnce(&mut RewindPool<T>) -> R) -> R {
        // SAFETY: `f` is a private non-reentrant allocator in this module that
        // writes only to fresh tail slots `>= old_used` (disjoint from every slot
        // reachable by an active `with_*` borrow) and never frees slabs.
        f(unsafe { &mut *self.raw() })
    }

    #[inline(always)]
    pub fn kind(&self) -> PoolKind {
        self.read_meta(RewindPool::kind)
    }

    #[inline(always)]
    pub fn bytes_reserved(&self) -> usize {
        self.read_meta(RewindPool::bytes_reserved)
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.read_meta(RewindPool::is_empty)
    }

    #[inline(always)]
    pub fn mark(&self) -> PoolMark {
        self.read_meta(RewindPool::mark)
    }

    #[inline]
    pub fn rewind(&self, mark: PoolMark) {
        // SAFETY: asserts `borrow == 0` before rewinding so no active element
        // borrow can be invalidated; exclusive header borrow ends on return.
        unsafe {
            let pool = &mut *self.raw();
            if pool.borrow == 0 && pool.mark() == mark {
                return;
            }
            assert!(
                pool.borrow == 0,
                "cannot rewind RewindPool while an element or slice borrow is active"
            );
            pool.rewind_changed(mark);
        }
    }

    #[inline]
    pub fn alloc_one(&self, val: T) -> Result<TaggedPoolAddr, BadAlloc> {
        self.mut_tail(|pool| pool.alloc_one(val))
    }

    #[inline]
    pub fn alloc_slice_fill(&self, len: usize, val: T) -> Result<TaggedPoolAddr, BadAlloc> {
        self.mut_tail(|pool| pool.alloc_slice_fill(len, val))
    }

    #[inline]
    pub fn copy_slice(&self, src: &[T], empty_fill: T) -> Result<TaggedPoolAddr, BadAlloc> {
        self.mut_tail(|pool| pool.copy_slice(src, empty_fill))
    }

    #[inline]
    pub fn get_copy(&self, addr: TaggedPoolAddr) -> T {
        // SAFETY: asserts no active mutable borrow (`borrow >= 0`); element leaves
        // by copy so the shared borrow ends before return.
        unsafe {
            let pool = &*self.raw();
            assert!(
                pool.borrow >= 0,
                "cannot read RewindPool during active mutable borrow"
            );
            *pool.get(addr)
        }
    }

    #[inline]
    pub fn set(&self, addr: TaggedPoolAddr, val: T) {
        // SAFETY: asserts no active shared or mutable borrow (`borrow == 0`);
        // exclusive write ends before return.
        unsafe {
            let pool = &mut *self.raw();
            assert!(
                pool.borrow == 0,
                "cannot write RewindPool during active borrow"
            );
            *pool.get_mut(addr) = val;
        }
    }

    #[inline]
    pub fn borrow_ref(&self, addr: TaggedPoolAddr) -> PoolRef<'_, T> {
        // SAFETY: brief exclusive header access checks `borrow >= 0`, validates
        // `addr`, and increments `borrow` before ending `&mut RewindPool`.
        let ptr = unsafe {
            let pool = &mut *self.raw();
            assert!(
                pool.borrow >= 0,
                "cannot immutably borrow RewindPool during active mutable borrow"
            );
            let next = pool
                .borrow
                .checked_add(1)
                .expect("RewindPool shared borrow count overflow");
            let ptr = pool.get_ptr(addr);
            pool.borrow = next;
            NonNull::new_unchecked(ptr)
        };
        PoolRef {
            ptr,
            slot: Some(self),
            _marker: PhantomData,
        }
    }

    #[inline]
    pub fn borrow_mut(&self, addr: TaggedPoolAddr) -> PoolMut<'_, T> {
        // SAFETY: brief exclusive header access checks `borrow == 0`, validates
        // `addr`, and marks `borrow = -1` before ending `&mut RewindPool`.
        let ptr = unsafe {
            let pool = &mut *self.raw();
            assert!(
                pool.borrow == 0,
                "cannot mutably borrow RewindPool while already borrowed"
            );
            let ptr = pool.get_ptr(addr);
            pool.borrow = -1;
            NonNull::new_unchecked(ptr)
        };
        PoolMut {
            ptr,
            slot: Some(self),
            _marker: PhantomData,
        }
    }

    #[inline]
    pub fn borrow_slice(&self, addr: TaggedPoolAddr, len: usize) -> PoolSlice<'_, T> {
        // SAFETY: brief exclusive header access checks `borrow >= 0`, validates
        // the slice range, and increments `borrow` before ending `&mut RewindPool`.
        let ptr = unsafe {
            let pool = &mut *self.raw();
            assert!(
                pool.borrow >= 0,
                "cannot immutably borrow RewindPool slice during active mutable borrow"
            );
            let next = pool
                .borrow
                .checked_add(1)
                .expect("RewindPool shared borrow count overflow");
            let ptr = pool.slice_ptr(addr, len);
            pool.borrow = next;
            ptr.map_or(NonNull::dangling(), |p| NonNull::new_unchecked(p))
        };
        PoolSlice {
            ptr,
            len,
            slot: Some(self),
            _marker: PhantomData,
        }
    }

    #[inline]
    pub fn borrow_slice_mut(&self, addr: TaggedPoolAddr, len: usize) -> PoolSliceMut<'_, T> {
        // SAFETY: brief exclusive header access checks `borrow == 0`, validates
        // the slice range, and marks `borrow = -1` before ending `&mut RewindPool`.
        let ptr = unsafe {
            let pool = &mut *self.raw();
            assert!(
                pool.borrow == 0,
                "cannot mutably borrow RewindPool slice while already borrowed"
            );
            let ptr = pool.slice_ptr(addr, len);
            pool.borrow = -1;
            ptr.map_or(NonNull::dangling(), |p| NonNull::new_unchecked(p))
        };
        PoolSliceMut {
            ptr,
            len,
            slot: Some(self),
            _marker: PhantomData,
        }
    }

    #[inline(always)]
    pub fn with_ref<R>(&self, addr: TaggedPoolAddr, f: impl FnOnce(&T) -> R) -> R {
        let guard = self.borrow_ref(addr);
        f(&guard)
    }

    #[inline(always)]
    pub fn with_mut<R>(&self, addr: TaggedPoolAddr, f: impl FnOnce(&mut T) -> R) -> R {
        let mut guard = self.borrow_mut(addr);
        f(&mut guard)
    }

    #[inline(always)]
    pub fn with_slice<R>(&self, addr: TaggedPoolAddr, len: usize, f: impl FnOnce(&[T]) -> R) -> R {
        let guard = self.borrow_slice(addr, len);
        f(&guard)
    }

    #[inline(always)]
    pub fn with_slice_mut<R>(
        &self,
        addr: TaggedPoolAddr,
        len: usize,
        f: impl FnOnce(&mut [T]) -> R,
    ) -> R {
        let mut guard = self.borrow_slice_mut(addr, len);
        f(&mut guard)
    }

    #[inline(always)]
    pub fn shares_block(&self, a: TaggedPoolAddr, b: TaggedPoolAddr) -> bool {
        self.read_meta(|pool| pool.shares_block(a, b))
    }

    #[inline(always)]
    pub fn in_pool(&self, addr: TaggedPoolAddr) -> bool {
        self.read_meta(|pool| pool.in_pool(addr))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[repr(C, align(16))]
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    struct Item48 {
        words: [u64; 6],
    }

    impl Item48 {
        const fn new(v: u64) -> Self {
            Self {
                words: [v, v + 1, v + 2, v + 3, v + 4, v + 5],
            }
        }
    }

    #[test]
    fn addr_layout_and_helpers() {
        assert_eq!(size_of::<TaggedPoolAddr>(), 8);
        assert_eq!(align_of::<TaggedPoolAddr>(), 4);
        assert!(TaggedPoolAddr::NULL.is_null());
        assert_eq!(TaggedPoolAddr::NULL.kind(), None);

        let a = TaggedPoolAddr::from_parts(PoolKind::Mutable, 7, 13);
        assert!(!a.is_null());
        assert_eq!(a.kind(), Some(PoolKind::Mutable));
        assert_eq!(a.block(), 7);
        assert_eq!(a.index(), 13);
        let b = a.offset(5);
        assert_eq!(b.kind(), Some(PoolKind::Mutable));
        assert_eq!(b.block(), 7);
        assert_eq!(b.index(), 18);
        assert_ne!(a.key_bits(), b.key_bits());
        assert_ne!(a.key_bits(), TaggedPoolAddr::NULL.key_bits());
    }

    #[test]
    #[should_panic(expected = "cannot offset null TaggedPoolAddr")]
    fn offset_null_panics() {
        let _ = TaggedPoolAddr::NULL.offset(1);
    }

    #[test]
    #[should_panic(expected = "TaggedPoolAddr index overflow")]
    fn offset_overflow_panics() {
        let a = TaggedPoolAddr::from_parts(PoolKind::Scratch, 0, u32::MAX);
        let _ = a.offset(1);
    }

    #[test]
    fn block_growth_oversized_and_nested_rewind_pass_miri() {
        let mut pool: RewindPool<Item48> = RewindPool::new(PoolKind::Scratch);
        assert_eq!(pool.kind(), PoolKind::Scratch);
        assert_eq!(pool.bytes_reserved(), 0);
        assert!(pool.is_empty());
        let m0 = pool.mark();
        assert_eq!(m0, PoolMark::EMPTY);

        // First block holds exactly (16384 - 16) / 48 = 341 elements.
        let first = pool.alloc_one(Item48::new(10)).unwrap();
        assert_eq!(pool.bytes_reserved(), FIRST_BLOCK_SIZE);
        assert!(!pool.is_empty());
        assert!(pool.in_pool(first));
        assert_eq!(pool.get(first).words[0], 10);

        let m1 = pool.mark();
        let mut last_in_b0 = first;
        for i in 1..341u64 {
            last_in_b0 = pool.alloc_one(Item48::new(i)).unwrap();
        }
        assert!(pool.shares_block(first, last_in_b0));
        assert_eq!(pool.bytes_reserved(), FIRST_BLOCK_SIZE);

        // 342nd allocation triggers second block (growth doubles: +16KB -> 32KB total).
        let in_b1 = pool.alloc_one(Item48::new(999)).unwrap();
        assert!(!pool.shares_block(first, in_b1));
        assert_eq!(pool.bytes_reserved(), FIRST_BLOCK_SIZE * 2);
        assert_eq!(pool.get(in_b1).words[0], 999);

        let m2 = pool.mark();
        // Oversized slice allocation (> 32KB) allocates a custom-sized block.
        let big = pool.alloc_slice_fill(1000, Item48::new(77)).unwrap();
        assert!(pool.bytes_reserved() > FIRST_BLOCK_SIZE * 2);
        assert_eq!(pool.slice(big, 1000).len(), 1000);
        assert_eq!(pool.slice(big, 1000)[999].words[0], 77);
        pool.slice_mut(big, 1000)[500] = Item48::new(1234);
        assert_eq!(pool.get(big.offset(500)).words[0], 1234);

        // Copy slice (both empty and non-empty).
        let empty_cp = pool.copy_slice(&[], Item48::new(0)).unwrap();
        assert!(pool.in_pool(empty_cp));
        assert_eq!(pool.slice(empty_cp, 0), &[]);
        assert_eq!(pool.slice(TaggedPoolAddr::NULL, 0), &[]);
        let cp = pool
            .copy_slice(&[Item48::new(1), Item48::new(2)], Item48::new(0))
            .unwrap();
        assert_eq!(pool.slice(cp, 2), &[Item48::new(1), Item48::new(2)]);

        // Rewind to m2 frees the oversized block and retains block 1.
        pool.rewind(m2);
        assert!(!pool.in_pool(big));
        assert!(pool.in_pool(in_b1));
        assert_eq!(pool.bytes_reserved(), FIRST_BLOCK_SIZE * 2);
        assert_eq!(pool.get(in_b1).words[0], 999);

        // Rewind to m1 frees block 1 and truncates block 0 to 1 element.
        pool.rewind(m1);
        assert!(!pool.in_pool(in_b1));
        assert!(!pool.in_pool(last_in_b0));
        assert!(pool.in_pool(first));
        assert_eq!(pool.bytes_reserved(), FIRST_BLOCK_SIZE);
        assert_eq!(pool.get(first).words[0], 10);

        // Rewind to m0 frees block 0 completely.
        pool.rewind(m0);
        assert!(!pool.in_pool(first));
        assert_eq!(pool.bytes_reserved(), 0);
        assert!(pool.is_empty());
    }

    #[test]
    #[should_panic(expected = "TaggedPoolAddr index out of bounds")]
    fn stale_addr_after_same_block_rewind_panics() {
        let mut pool: RewindPool<u64> = RewindPool::new(PoolKind::Mutable);
        let a = pool.alloc_one(1).unwrap();
        let m = pool.mark();
        let b = pool.alloc_one(2).unwrap();
        assert_eq!(*pool.get(a), 1);
        pool.rewind(m);
        let _ = pool.get(b);
    }

    #[test]
    #[should_panic(expected = "TaggedPoolAddr pool kind mismatch or null")]
    fn wrong_pool_addr_panics() {
        let mut p1: RewindPool<u64> = RewindPool::new(PoolKind::Scratch);
        let p2: RewindPool<u64> = RewindPool::new(PoolKind::Immutable);
        let a = p1.alloc_one(42).unwrap();
        let _ = p2.get(a);
    }

    #[test]
    fn storage_slot_reentrant_ops_and_conflict_guards_pass_miri() {
        let slot: StorageSlot<RewindPool<u64>> =
            StorageSlot::new(RewindPool::new(PoolKind::Mutable));
        let m0 = slot.mark();
        let a = slot.alloc_one(10).unwrap();
        let s = slot.alloc_slice_fill(4, 20).unwrap();
        assert_eq!(slot.get_copy(a), 10);
        slot.set(a, 15);
        assert_eq!(slot.get_copy(a), 15);
        assert!(slot.shares_block(a, s));

        // Nested shared borrows and tail allocation inside `with_slice` & `with_mut`.
        let cloned = slot.with_slice(s, 4, |xs| {
            let nested = slot.with_ref(a, |v| *v + xs[0]);
            assert_eq!(nested, 35);
            // Force many allocations (past 16KB!) while holding `&[u64]`.
            let _ = slot.alloc_slice_fill(3000, 99).unwrap();
            slot.copy_slice(xs, 0).unwrap()
        });
        assert_eq!(slot.with_slice(cloned, 4, |xs| xs.to_vec()), vec![20; 4]);

        slot.with_mut(a, |v| {
            let extra = slot.alloc_one(777).unwrap();
            assert!(slot.in_pool(extra));
            *v += 5;
        });
        assert_eq!(slot.get_copy(a), 20);

        slot.with_slice_mut(s, 4, |xs| {
            xs[2] = 99;
        });
        assert_eq!(slot.get_copy(s.offset(2)), 99);

        // Conflicting reentrant borrows must panic cleanly without poisoning `borrow`.
        let rewind_in_ref = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            slot.with_ref(a, |_| {
                slot.rewind(m0);
            });
        }));
        assert!(rewind_in_ref.is_err());

        let mut_in_ref = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            slot.with_ref(a, |_| {
                slot.with_mut(a, |v| *v = 0);
            });
        }));
        assert!(mut_in_ref.is_err());

        let ref_in_mut = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            slot.with_mut(a, |_| {
                let _ = slot.get_copy(a);
            });
        }));
        assert!(ref_in_mut.is_err());

        let set_in_ref = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            slot.with_ref(a, |_| {
                slot.set(a, 0);
            });
        }));
        assert!(set_in_ref.is_err());

        // After all panics unwound cleanly, `rewind` succeeds.
        slot.rewind(m0);
        assert!(slot.is_empty());
        assert_eq!(slot.bytes_reserved(), 0);
    }
}
