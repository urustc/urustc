//! Lifetime-erased capacity recycling pools for per-unit scratch `Vec` and
//! `FlatMap` storage.
//!
//! A long-lived owner (such as `ProgramLowering<'a>`) holds a
//! [`RecycledVecPool`] or [`RecycledFlatMapPool`] with no unit lifetime `'u`
//! parameter. Each compilation unit checks out a scoped [`CheckedOutVec<'p, T>`]
//! or [`CheckedOutFlatMap<'p, K, V, H>`] that derefs to a [`StorageSlot`],
//! reuses the existing heap allocation without reallocating, and returns the
//! cleared allocation to the pool on drop so no `'u`-borrowing element can ever
//! be read across units.

use super::cpp_default::CppDefault;
use super::flat_map_h::{FlatMap, FlatMapHash, RecycledFlatMapParts, Slot};
use super::storage_slot::StorageSlot;
use std::alloc::{Layout, dealloc};
use std::cell::Cell;
use std::mem::{ManuallyDrop, align_of, needs_drop, size_of};
use std::ops::Deref;
use std::ptr;

#[cold]
#[inline(never)]
fn recycled_pool_already_checked_out() -> ! {
    panic!("recycled pool is already checked out")
}

#[cold]
#[inline(never)]
fn recycled_pool_layout_mismatch() -> ! {
    panic!("recycled pool element layout mismatch")
}

#[cold]
#[inline(never)]
fn invalid_recycled_layout() -> ! {
    panic!("invalid recycled pool allocation layout")
}

#[derive(Clone, Copy)]
struct RawVecState {
    ptr: *mut u8,
    cap: usize,
    elem_size: usize,
    elem_align: usize,
    checked_out: bool,
}

impl RawVecState {
    const EMPTY: Self = Self {
        ptr: ptr::null_mut(),
        cap: 0,
        elem_size: 0,
        elem_align: 1,
        checked_out: false,
    };

    const CHECKED_OUT: Self = Self {
        ptr: ptr::null_mut(),
        cap: 0,
        elem_size: 0,
        elem_align: 1,
        checked_out: true,
    };
}

/// Zero-lifetime, zero-type-parameter pool holding an empty `Vec` heap buffer
/// that can be checked out for any `T: Copy` of matching size and alignment.
pub struct RecycledVecPool {
    state: Cell<RawVecState>,
}

impl RecycledVecPool {
    #[inline(always)]
    pub const fn new() -> Self {
        Self {
            state: Cell::new(RawVecState::EMPTY),
        }
    }

    /// Check out the pooled buffer as an empty `StorageSlot<Vec<T>>`.
    ///
    /// Panics if the pool is already checked out or holds a non-empty buffer
    /// with a different element size or alignment than `T`.
    #[inline(always)]
    pub fn checkout<'p, T: Copy>(&'p self) -> CheckedOutVec<'p, T> {
        const {
            assert!(
                !needs_drop::<T>(),
                "RecycledVecPool requires elements without drop glue"
            );
            assert!(
                size_of::<T>() > 0,
                "RecycledVecPool does not support zero-sized elements"
            );
        }
        let state = self.state.get();
        if state.checked_out {
            recycled_pool_already_checked_out();
        }
        let vec = if state.cap != 0 {
            if state.elem_size != size_of::<T>() || state.elem_align != align_of::<T>() {
                recycled_pool_layout_mismatch();
            }
            self.state.set(RawVecState::CHECKED_OUT);
            // SAFETY: `state.ptr` was obtained from a global-allocator `Vec`
            // with `Layout::array::<T0>(state.cap)` whose element size and
            // alignment match `T` (checked above), `len == 0` so no elements
            // are live, and `self.state` has been zeroed so `state.ptr` is
            // reconstituted once.
            unsafe { Vec::from_raw_parts(state.ptr.cast::<T>(), 0, state.cap) }
        } else {
            self.state.set(RawVecState::CHECKED_OUT);
            Vec::new()
        };
        CheckedOutVec {
            slot: StorageSlot::new(vec),
            pool: self,
        }
    }
}

impl Default for RecycledVecPool {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for RecycledVecPool {
    fn drop(&mut self) {
        let state = self.state.get();
        if !state.checked_out && state.cap != 0 {
            let Some(bytes) = state.cap.checked_mul(state.elem_size) else {
                invalid_recycled_layout();
            };
            let Ok(layout) = Layout::from_size_align(bytes, state.elem_align) else {
                invalid_recycled_layout();
            };
            // SAFETY: `state.ptr` came from a `Vec` allocation of
            // `Layout::array::<T0>(state.cap)` (`bytes > 0`, matching size and
            // alignment), holds no live elements, and is released once here.
            unsafe { dealloc(state.ptr, layout) };
        }
    }
}

/// Scoped checkout guard from [`RecycledVecPool`], exposing a
/// [`StorageSlot<Vec<T>>`] and returning its cleared capacity to the pool on
/// drop.
pub struct CheckedOutVec<'p, T: Copy> {
    slot: StorageSlot<Vec<T>>,
    pool: &'p RecycledVecPool,
}

impl<'p, T: Copy> Deref for CheckedOutVec<'p, T> {
    type Target = StorageSlot<Vec<T>>;

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.slot
    }
}

impl<T: Copy> Drop for CheckedOutVec<'_, T> {
    fn drop(&mut self) {
        let mut vec = std::mem::take(self.slot.get_mut());
        vec.clear();
        let mut vec = ManuallyDrop::new(vec);
        let cap = vec.capacity();
        let next = if cap != 0 {
            RawVecState {
                ptr: vec.as_mut_ptr().cast::<u8>(),
                cap,
                elem_size: size_of::<T>(),
                elem_align: align_of::<T>(),
                checked_out: false,
            }
        } else {
            RawVecState::EMPTY
        };
        self.pool.state.set(next);
    }
}

#[derive(Clone, Copy)]
struct RawFlatMapState {
    full_ptr: *mut u8,
    full_len: usize,
    full_cap: usize,
    slots_ptr: *mut u8,
    slots_len: usize,
    slots_cap: usize,
    capacity: usize,
    slot_size: usize,
    slot_align: usize,
    checked_out: bool,
}

impl RawFlatMapState {
    const EMPTY: Self = Self {
        full_ptr: ptr::null_mut(),
        full_len: 0,
        full_cap: 0,
        slots_ptr: ptr::null_mut(),
        slots_len: 0,
        slots_cap: 0,
        capacity: 0,
        slot_size: 0,
        slot_align: 1,
        checked_out: false,
    };

    const CHECKED_OUT: Self = Self {
        full_ptr: ptr::null_mut(),
        full_len: 0,
        full_cap: 0,
        slots_ptr: ptr::null_mut(),
        slots_len: 0,
        slots_cap: 0,
        capacity: 0,
        slot_size: 0,
        slot_align: 1,
        checked_out: true,
    };
}

/// Zero-lifetime, zero-type-parameter pool holding cleared `FlatMap` buffers
/// that can be checked out for any `(K, V, H)` with matching slot layout.
pub struct RecycledFlatMapPool {
    state: Cell<RawFlatMapState>,
}

impl RecycledFlatMapPool {
    #[inline(always)]
    pub const fn new() -> Self {
        Self {
            state: Cell::new(RawFlatMapState::EMPTY),
        }
    }

    /// Check out the pooled buffers as an empty `StorageSlot<FlatMap<K, V, H>>`.
    ///
    /// Panics if the pool is already checked out or holds a non-empty slot
    /// allocation with a different `Slot<K, V>` size or alignment.
    #[inline(always)]
    pub fn checkout<'p, K, V, H>(&'p self) -> CheckedOutFlatMap<'p, K, V, H>
    where
        K: Copy + CppDefault + PartialEq,
        V: Copy + CppDefault,
        H: FlatMapHash<K>,
    {
        const {
            assert!(
                !needs_drop::<K>() && !needs_drop::<V>(),
                "RecycledFlatMapPool requires keys and values without drop glue"
            );
        }
        let state = self.state.get();
        if state.checked_out {
            recycled_pool_already_checked_out();
        }
        if state.slots_cap != 0
            && (state.slot_size != size_of::<Slot<K, V>>()
                || state.slot_align != align_of::<Slot<K, V>>())
        {
            recycled_pool_layout_mismatch();
        }
        self.state.set(RawFlatMapState::CHECKED_OUT);
        let parts = RecycledFlatMapParts {
            full_ptr: state.full_ptr,
            full_len: state.full_len,
            full_cap: state.full_cap,
            slots_ptr: state.slots_ptr,
            slots_len: state.slots_len,
            slots_cap: state.slots_cap,
            capacity: state.capacity,
            slot_size: state.slot_size,
            slot_align: state.slot_align,
        };
        // SAFETY: `parts` came from `FlatMap::into_recycled_parts` (or is
        // all-empty), `self.state` has been zeroed so `parts` is reconstituted
        // once, `Slot<K, V>` layout matches (checked above), and every byte of
        // `full_` is 0.
        let map = unsafe { FlatMap::from_recycled_parts(parts) };
        CheckedOutFlatMap {
            slot: StorageSlot::new(map),
            pool: self,
        }
    }
}

impl Default for RecycledFlatMapPool {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for RecycledFlatMapPool {
    fn drop(&mut self) {
        let state = self.state.get();
        if state.checked_out {
            return;
        }
        // Drop `full_` before `slots_`, matching `FlatMap`'s exact drop order.
        if state.full_cap != 0 {
            // SAFETY: `full_ptr`/`full_len`/`full_cap` came from a `Vec<u8>` in
            // `FlatMap::into_recycled_parts` and are released once here.
            drop(unsafe { Vec::from_raw_parts(state.full_ptr, state.full_len, state.full_cap) });
        }
        if state.slots_cap != 0 {
            let Some(bytes) = state.slots_cap.checked_mul(state.slot_size) else {
                invalid_recycled_layout();
            };
            let Ok(layout) = Layout::from_size_align(bytes, state.slot_align) else {
                invalid_recycled_layout();
            };
            // SAFETY: `slots_ptr` came from a `Vec<Slot<K0, V0>>` allocation
            // with `Layout::array::<Slot<K0, V0>>(state.slots_cap)` (exact size
            // and alignment recorded in `state`), `Slot` has no drop glue, and
            // it is released once here.
            unsafe { dealloc(state.slots_ptr, layout) };
        }
    }
}

/// Scoped checkout guard from [`RecycledFlatMapPool`], exposing a
/// [`StorageSlot<FlatMap<K, V, H>>`] and returning its cleared buffers to the
/// pool on drop.
pub struct CheckedOutFlatMap<'p, K: Copy, V: Copy, H> {
    slot: StorageSlot<FlatMap<K, V, H>>,
    pool: &'p RecycledFlatMapPool,
}

impl<'p, K: Copy, V: Copy, H> Deref for CheckedOutFlatMap<'p, K, V, H> {
    type Target = StorageSlot<FlatMap<K, V, H>>;

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.slot
    }
}

impl<K: Copy, V: Copy, H> Drop for CheckedOutFlatMap<'_, K, V, H> {
    fn drop(&mut self) {
        let map = std::mem::replace(self.slot.get_mut(), FlatMap::empty_raw());
        let parts = map.into_recycled_parts();
        self.pool.state.set(RawFlatMapState {
            full_ptr: parts.full_ptr,
            full_len: parts.full_len,
            full_cap: parts.full_cap,
            slots_ptr: parts.slots_ptr,
            slots_len: parts.slots_len,
            slots_cap: parts.slots_cap,
            capacity: parts.capacity,
            slot_size: parts.slot_size,
            slot_align: parts.slot_align,
            checked_out: false,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{RecycledFlatMapPool, RecycledVecPool};
    use crate::flat_map_h::FlatMapHash;

    #[derive(Default)]
    struct RefAddrHash;

    impl<T> FlatMapHash<&T> for RefAddrHash {
        fn hash(&self, key: &&T) -> u64 {
            std::ptr::from_ref(*key).addr() as u64
        }
    }

    #[derive(Default)]
    struct U64Hash;

    impl FlatMapHash<u64> for U64Hash {
        fn hash(&self, key: &u64) -> u64 {
            *key
        }
    }

    #[test]
    fn vec_pool_recycles_capacity_across_disjoint_lifetimes() {
        let pool = RecycledVecPool::new();
        let saved_ptr;
        let saved_cap;
        {
            let a = 11u32;
            let b = 22u32;
            let vec = pool.checkout::<&u32>();
            assert!(vec.is_empty());
            vec.push(&a).unwrap();
            vec.push(&b).unwrap();
            assert_eq!(*vec.at(0), 11);
            assert_eq!(*vec.at(1), 22);
            saved_ptr = vec.as_ptr().cast::<u8>();
            saved_cap = vec.capacity();
            assert!(saved_cap >= 2);
        }
        // `a` and `b` are now dropped; re-checking out for a new lifetime must
        // start empty, reuse the exact allocation, and stay Miri SB+TB clean.
        {
            let c = 33u32;
            let vec = pool.checkout::<&u32>();
            assert!(vec.is_empty());
            assert_eq!(vec.capacity(), saved_cap);
            assert_eq!(vec.as_ptr().cast::<u8>(), saved_ptr);
            vec.push(&c).unwrap();
            assert_eq!(*vec.at(0), 33);
            assert_eq!(vec.as_ptr().cast::<u8>(), saved_ptr);
        }
        // Re-checking out as a distinct type with identical size & align.
        {
            let vec = pool.checkout::<u64>();
            assert!(vec.is_empty());
            assert_eq!(vec.capacity(), saved_cap);
            assert_eq!(vec.as_ptr().cast::<u8>(), saved_ptr);
            for i in 0..32u64 {
                vec.push(i * 3).unwrap();
            }
            assert_eq!(vec.at(31), 93);
        }
    }

    #[test]
    fn vec_pool_empty_checkout_allows_different_type_next() {
        let pool = RecycledVecPool::default();
        {
            let vec = pool.checkout::<u16>();
            assert_eq!(vec.capacity(), 0);
        }
        {
            let vec = pool.checkout::<[u64; 3]>();
            vec.push([1, 2, 3]).unwrap();
            assert_eq!(vec.at(0), [1, 2, 3]);
        }
    }

    #[test]
    #[should_panic(expected = "already checked out")]
    fn vec_pool_double_checkout_panics_cleanly() {
        let pool = RecycledVecPool::new();
        {
            let v = pool.checkout::<u64>();
            v.push(1).unwrap();
        }
        let _first = pool.checkout::<u64>();
        let _second = pool.checkout::<u64>();
    }

    #[test]
    #[should_panic(expected = "layout mismatch")]
    fn vec_pool_layout_mismatch_panics_cleanly() {
        let pool = RecycledVecPool::new();
        {
            let v = pool.checkout::<u64>();
            v.push(7).unwrap();
        }
        let _bad = pool.checkout::<u32>();
    }

    #[test]
    fn vec_pool_empty_forget_does_not_double_free() {
        let pool = RecycledVecPool::new();
        let v = pool.checkout::<u64>();
        std::mem::forget(v);
        drop(pool);
    }

    #[test]
    fn flat_map_pool_recycles_across_disjoint_lifetimes() {
        let pool = RecycledFlatMapPool::new();
        let first_table_ptr;
        {
            let vals = [10u32, 20, 30, 40];
            let map = pool.checkout::<&u32, u64, RefAddrHash>();
            assert_eq!(map.size(), 0);
            for (i, v) in vals.iter().enumerate() {
                map.insert(&v, &(i as u64 + 100)).unwrap();
            }
            assert_eq!(map.size(), 4);
            assert_eq!(map.find(&&vals[2]), Some(102));
            first_table_ptr = map.find_address(&&vals[0]);
            assert!(!first_table_ptr.is_null());
        }
        // `vals` are dropped; stale `MaybeUninit<&u32>` bytes remain in the
        // recycled `slots_` buffer while `full_` is zeroed. Re-checking out
        // with a brand-new lifetime must see an empty table and reuse memory.
        {
            let fresh = [50u32, 60, 70];
            let more: Vec<u32> = (0..100).collect();
            let map = pool.checkout::<&u32, u64, RefAddrHash>();
            assert_eq!(map.size(), 0);
            assert_eq!(map.find(&&fresh[0]), None);
            for (i, v) in fresh.iter().enumerate() {
                map.insert(&v, &(i as u64 + 200)).unwrap();
            }
            assert_eq!(map.size(), 3);
            assert_eq!(map.find(&&fresh[1]), Some(201));
            // Force growth across recycled storage.
            for (i, v) in more.iter().enumerate() {
                map.insert(&v, &(i as u64 + 1000)).unwrap();
            }
            assert_eq!(map.size(), 103);
            assert_eq!(map.find(&&more[77]), Some(1077));
        }
        // Re-check out with a different key type of identical slot layout (`u64` vs `&u32`).
        {
            let map = pool.checkout::<u64, u64, U64Hash>();
            assert_eq!(map.size(), 0);
            map.insert(&42, &420).unwrap();
            assert_eq!(map.find(&42), Some(420));
            // Shrinking `clear_expected(0)` resets allocations so a later
            // checkout may switch to a different slot layout cleanly.
            map.clear_expected(0).unwrap();
        }
        {
            let map = pool.checkout::<u64, u8, U64Hash>();
            map.insert(&9, &99).unwrap();
            assert_eq!(map.find(&9), Some(99));
        }
    }

    #[test]
    #[should_panic(expected = "already checked out")]
    fn flat_map_pool_double_checkout_panics_cleanly() {
        let pool = RecycledFlatMapPool::default();
        {
            let map = pool.checkout::<u64, u64, U64Hash>();
            map.insert(&1, &2).unwrap();
        }
        let _first = pool.checkout::<u64, u64, U64Hash>();
        let _second = pool.checkout::<u64, u64, U64Hash>();
    }

    #[test]
    #[should_panic(expected = "layout mismatch")]
    fn flat_map_pool_layout_mismatch_panics_cleanly() {
        let pool = RecycledFlatMapPool::new();
        {
            let map = pool.checkout::<u64, u64, U64Hash>();
            map.insert(&1, &2).unwrap();
        }
        let _bad = pool.checkout::<u64, u8, U64Hash>();
    }

    #[test]
    fn flat_map_pool_empty_forget_does_not_double_free() {
        let pool = RecycledFlatMapPool::new();
        let map = pool.checkout::<u64, u64, U64Hash>();
        std::mem::forget(map);
        drop(pool);
    }
}
