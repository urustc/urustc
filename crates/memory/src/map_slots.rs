//! Non-reentrant map operations on shared storage slots.
//! The key and default witnesses keep every borrow local to one call.
//! The compiler's maps still use the same probing, growth and drop order.

use super::arena_h::KeySlice;
use super::bad_alloc::BadAlloc;
use super::cpp_default::CppDefault;
use super::flat_map_h::{FlatMap, FlatMapEquiv, FlatMapHash};
use super::pointer_map_h::PointerMap;
use super::storage_slot::StorageSlot;
use std::cell::{Cell, UnsafeCell};

/// A read-only open-addressing probe. The current row always stays within
/// the initialized slice, without a checked access on each probe step.
pub struct MaskedSlotProbe<'a, T> {
    slots: &'a [T],
    mask: u32,
    index: u32,
}

impl<'a, T: Copy> MaskedSlotProbe<'a, T> {
    #[inline(always)]
    pub fn new(slots: &'a [T], hash: u32) -> Self {
        assert!(!slots.is_empty());
        let mask = (slots.len() as u32).wrapping_sub(1);
        Self {
            slots,
            mask,
            index: hash & mask,
        }
    }

    #[inline(always)]
    pub fn current(&self) -> T {
        // SAFETY: initialization and every advance mask the index. For a
        // nonempty slice the mask is smaller than its length, including when
        // length is large enough for the u32 cast/subtraction to wrap.
        unsafe { *self.slots.get_unchecked(self.index as usize) }
    }

    #[inline(always)]
    pub fn advance(&mut self) {
        self.index = self.index.wrapping_add(1) & self.mask;
    }
}

#[cfg(test)]
mod masked_probe_tests {
    use super::{FlatMap, FlatMapHash, MaskedSlotProbe, StorageSlot};

    #[derive(Default)]
    struct U32Hash;
    impl FlatMapHash<u32> for U32Hash {
        fn hash(&self, key: &u32) -> u64 {
            *key as u64
        }
    }

    #[test]
    fn storage_slot_flat_map_passes_miri() {
        let map: StorageSlot<FlatMap<u32, u64, U32Hash>> = StorageSlot::new(FlatMap::new());
        for i in 0..200u32 {
            map.insert(&i, &(i as u64 * 10)).unwrap();
        }
        for i in 0..200u32 {
            assert_eq!(map.find(&i), Some(i as u64 * 10));
        }
        assert_eq!(map.size(), 200);
        map.set(&42, &999).unwrap();
        assert_eq!(map.find(&42), Some(999));
        map.set(&500, &5000).unwrap();
        assert_eq!(map.find(&500), Some(5000));
        map.clear().unwrap();
        assert_eq!(map.find(&42), None);
    }

    #[test]
    fn wraps_without_advancing_the_owner() {
        let slots = [None, Some(7), Some(12), Some(6)];
        let mut probe = MaskedSlotProbe::new(&slots, u32::MAX);
        assert_eq!(probe.current(), Some(6));
        probe.advance();
        assert_eq!(probe.current(), None);
        probe.advance();
        assert_eq!(probe.current(), Some(7));
        assert_eq!(probe.current(), Some(7));
        assert_eq!(*MaskedSlotProbe::new(&[&12], u32::MAX).current(), 12);
    }
}

// PointerMap members of a re-entered record: find and set hash and
// compare the key's address only, so they call no code that could reach the
// slot again, and they return values, not references into the map.
impl StorageSlot<PointerMap> {
    #[inline(always)]
    pub fn find(&self, key: *const std::ffi::c_void) -> u32 {
        // SAFETY: StorageSlot's contract: no reference into the map is live, and
        // PointerMap::find runs no user code.
        unsafe { (*self.raw()).find(key) }
    }

    #[inline(always)]
    pub fn set(&self, key: *const std::ffi::c_void, value: u32) -> Result<(), BadAlloc> {
        // SAFETY: StorageSlot's contract: no reference into the map is live, so the
        // exclusive borrow for this store is the only one. PointerMap::set
        // hashes and compares the key's address only, and growth calls just
        // the global allocator; nothing it runs can reach this slot.
        unsafe { (*self.raw()).set(key, value) }
    }

    #[inline(always)]
    pub fn clear(&self) {
        // SAFETY: StorageSlot's contract: no reference into the map is live, so the
        // exclusive borrow for the clear is the only one. PointerMap::clear
        // resets its slots in place and runs no code that could reach this
        // slot.
        unsafe { (*self.raw()).clear() }
    }

    #[inline(always)]
    pub fn size(&self) -> usize {
        // SAFETY: StorageSlot's contract: no reference into the map is live,
        // and PointerMap::size reads only the element count.
        unsafe { (*self.raw()).size() }
    }
}

impl<Key, Value, Hash> StorageSlot<FlatMap<Key, Value, Hash>>
where
    Key: Copy + CppDefault + PartialEq,
    Value: Copy + CppDefault,
    Hash: FlatMapHash<Key>,
{
    #[cold]
    #[inline(never)]
    fn grow_slot(&self) -> Result<(), BadAlloc> {
        // Detach old buffers under a short borrow, run `CppDefault` outside
        // any borrow of the slot, then install and rehash using stored hashes.
        // A `CppDefault` that reaches this slot again finds it detached and
        // empty; `finish_grow_detached` discards whatever it does there before
        // the install, so the stale `full_` bytes of a nested table can never
        // mark the new, uninitialized default slots as full (re-review item 4).
        let (old, old_full, old_capacity, old_count, new_capacity) =
            // SAFETY: short exclusive borrow ending before `alloc_default_slots`.
            unsafe { (*self.raw()).begin_grow_detached() };
        let slots = match FlatMap::<Key, Value, Hash>::alloc_default_slots(new_capacity) {
            Ok(slots) => slots,
            Err(error) => {
                // Reverse C++ local destruction order: old_full, old.
                drop(old_full);
                drop(old);
                return Err(error);
            }
        };
        // SAFETY: short exclusive borrow running only global alloc + stored-hash
        // rehash; no reference into the map from a reentrant call survives it.
        unsafe {
            (*self.raw()).finish_grow_detached(
                slots,
                old,
                old_full,
                old_capacity,
                old_count,
                new_capacity,
            )
        }
    }

    fn probe_entry(&self, key: &Key) -> Option<(Value, *mut Value, usize, u32)> {
        let hash = FlatMap::<Key, Value, Hash>::hash_of(key);
        let mut position = hash as usize;
        loop {
            // SAFETY: short shared borrow scanning only occupancy bytes and
            // stored hashes; copies `Copy` fields only on a 32-bit hash hit
            // before running `PartialEq`.
            let step = unsafe { (*self.raw()).find_hash_match(position, hash) };
            match step {
                crate::flat_map_h::ProbeMatch::Empty(_) => return None,
                crate::flat_map_h::ProbeMatch::Candidate {
                    key: slot_key,
                    value: slot_value,
                    value_ptr,
                    index,
                    mask,
                } => {
                    if slot_key == *key {
                        return Some((slot_value, value_ptr, index, hash));
                    }
                    position = index.wrapping_add(1) & mask;
                }
            }
        }
    }

    /// FlatMap::size.
    #[inline(always)]
    pub fn size(&self) -> usize {
        // SAFETY: short shared read of the element count; runs no user code.
        unsafe { (*self.raw()).size() }
    }

    /// FlatMap::find, with no borrow of the value leaving the slot.
    /// The result is null if absent. A raw dereference must exclude every
    /// conflicting access to the value and any growth or teardown since.
    #[inline(always)]
    pub fn find_address(&self, key: &Key) -> *mut Value {
        match self.probe_entry(key) {
            Some((_, ptr, _, _)) => ptr,
            None => std::ptr::null_mut(),
        }
    }

    /// FlatMap::find with the value copied out (None where find is null).
    #[inline(always)]
    pub fn find(&self, key: &Key) -> Option<Value> {
        self.probe_entry(key).map(|(value, _, _, _)| value)
    }

    /// Whether FlatMap::find finds key (its pointer is nonnull); the value
    /// is not read.
    #[inline(always)]
    pub fn contains(&self, key: &Key) -> bool {
        self.probe_entry(key).is_some()
    }

    #[inline(always)]
    fn probe_entry_by<Q: ?Sized>(&self, key: &Q) -> Option<(Value, *mut Value, usize, u32)>
    where
        Hash: FlatMapHash<Q>,
        Key: FlatMapEquiv<Q>,
    {
        let hash = FlatMap::<Key, Value, Hash>::hash_of_query(key);
        let mut position = hash as usize;
        loop {
            // SAFETY: short shared borrow scanning only occupancy bytes and
            // stored hashes; copies `Copy` fields before running `equiv`.
            let step = unsafe { (*self.raw()).find_hash_match(position, hash) };
            match step {
                crate::flat_map_h::ProbeMatch::Empty(_) => return None,
                crate::flat_map_h::ProbeMatch::Candidate {
                    key: slot_key,
                    value: slot_value,
                    value_ptr,
                    index,
                    mask,
                } => {
                    if slot_key.equiv(key) {
                        return Some((slot_value, value_ptr, index, hash));
                    }
                    position = index.wrapping_add(1) & mask;
                }
            }
        }
    }

    /// Probe by a shorter-lived equivalent query key `Q`, copying the value out.
    #[inline(always)]
    pub fn find_by<Q: ?Sized>(&self, key: &Q) -> Option<Value>
    where
        Hash: FlatMapHash<Q>,
        Key: FlatMapEquiv<Q>,
    {
        self.probe_entry_by(key).map(|(value, _, _, _)| value)
    }

    /// Probe by a shorter-lived equivalent query key `Q`, returning the slot's
    /// raw value pointer (or null if absent).
    #[inline(always)]
    pub fn find_address_by<Q: ?Sized>(&self, key: &Q) -> *mut Value
    where
        Hash: FlatMapHash<Q>,
        Key: FlatMapEquiv<Q>,
    {
        match self.probe_entry_by(key) {
            Some((_, ptr, _, _)) => ptr,
            None => std::ptr::null_mut(),
        }
    }

    /// Whether a shorter-lived equivalent query key `Q` is present.
    #[inline(always)]
    pub fn contains_by<Q: ?Sized>(&self, key: &Q) -> bool
    where
        Hash: FlatMapHash<Q>,
        Key: FlatMapEquiv<Q>,
    {
        self.probe_entry_by(key).is_some()
    }

    /// Replace an existing entry matching shorter-lived equivalent query key `Q`
    /// in place without inserting or allocating on miss, returning the previous
    /// value if found. Retries safely if `Q`'s `equiv` reentrantly mutates the
    /// table.
    #[inline(never)]
    pub fn replace_by<Q: ?Sized>(&self, key: &Q, value: Value) -> Option<Value>
    where
        Hash: FlatMapHash<Q>,
        Key: FlatMapEquiv<Q>,
    {
        let hash = FlatMap::<Key, Value, Hash>::hash_of_query(key);
        let mut position = hash as usize;
        loop {
            // SAFETY: short shared borrow reading table metadata and scanning
            // occupancy bytes and stored hashes; ends before `equiv` runs.
            let (state, step) = unsafe {
                let map = &*self.raw();
                (map.table_state(), map.find_hash_match(position, hash))
            };
            match step {
                crate::flat_map_h::ProbeMatch::Empty(_) => return None,
                crate::flat_map_h::ProbeMatch::Candidate {
                    key: slot_key,
                    index,
                    mask,
                    ..
                } => {
                    if slot_key.equiv(key) {
                        // SAFETY: short exclusive borrow updating the matched
                        // slot only if table state is unchanged; retries otherwise.
                        let replaced = unsafe {
                            (*self.raw()).replace_value_if_unchanged(state, index, hash, value)
                        };
                        if let Some(prev) = replaced {
                            return Some(prev);
                        }
                        position = hash as usize;
                    } else {
                        position = index.wrapping_add(1) & mask;
                    }
                }
            }
        }
    }

    /// FlatMap::insert: the same request, growth and failure.
    #[inline]
    pub fn insert(&self, key: &Key, value: &Value) -> Result<(), BadAlloc> {
        loop {
            // SAFETY: short shared check ending before growth or hashing.
            let needs_grow = unsafe { (*self.raw()).needs_grow_for_insert() };
            if needs_grow {
                self.grow_slot()?;
            }
            let hash = FlatMap::<Key, Value, Hash>::hash_of(key);
            let mut position = hash as usize;
            let (target_idx, existed) = loop {
                // SAFETY: short shared borrow ending before `PartialEq`.
                let step = unsafe { (*self.raw()).find_hash_match(position, hash) };
                match step {
                    crate::flat_map_h::ProbeMatch::Empty(idx) => break (idx, false),
                    crate::flat_map_h::ProbeMatch::Candidate {
                        key: slot_key,
                        index,
                        mask,
                        ..
                    } => {
                        if slot_key == *key {
                            break (index, true);
                        }
                        position = index.wrapping_add(1) & mask;
                    }
                }
            };
            // SAFETY: short exclusive write; retries if a reentrant `Hash` or
            // `PartialEq` mutated the table between probe and write.
            let written = unsafe {
                (*self.raw()).write_slot_at(target_idx, hash, *key, *value, !existed, true)
            };
            if written {
                return Ok(());
            }
        }
    }

    /// Replace an existing entry's value in place (or insert if absent).
    #[inline(never)]
    pub fn set(&self, key: &Key, value: &Value) -> Result<(), BadAlloc> {
        if let Some((_, _, idx, hash)) = self.probe_entry(key) {
            // SAFETY: short exclusive write updating an existing slot.
            let ok = unsafe { (*self.raw()).write_slot_at(idx, hash, *key, *value, false, false) };
            if ok {
                return Ok(());
            }
        }
        self.insert(key, value)
    }

    /// FlatMap::clear: the same request and failure.
    #[inline(always)]
    pub fn clear(&self) -> Result<(), BadAlloc> {
        // SAFETY: short exclusive borrow running only global allocator and fill(0).
        unsafe { (*self.raw()).clear() }
    }

    /// FlatMap::clear_expected: the same request and failure.
    #[inline(always)]
    pub fn clear_expected(&self, expected: usize) -> Result<(), BadAlloc> {
        // SAFETY: as clear; dropping `Copy` slots runs no user code.
        unsafe { (*self.raw()).clear_expected(expected) }
    }
}

/// Pure FNV-style 64-bit word-slice hash matching `DecltypeHash`
/// (`seed = len`, `h = (h ^ word).wrapping_mul(0x100000001B3)`).
#[derive(Default)]
pub struct FnvU64SliceHash;

#[inline(always)]
pub(crate) fn fnv_u64_slice_hash(words: &[u64]) -> usize {
    let mut hash = words.len();
    for &word in words {
        hash = (hash ^ word as usize).wrapping_mul(0x100000001B3);
    }
    hash
}

impl FlatMapHash<[u64]> for FnvU64SliceHash {
    #[inline(always)]
    fn hash(&self, key: &[u64]) -> u64 {
        fnv_u64_slice_hash(key) as u64
    }
}

impl FlatMapHash<KeySlice<'_, u64>> for FnvU64SliceHash {
    #[inline(always)]
    fn hash(&self, key: &KeySlice<'_, u64>) -> u64 {
        fnv_u64_slice_hash(key.as_slice()) as u64
    }
}

impl FlatMapEquiv<[u64]> for KeySlice<'_, u64> {
    #[inline(always)]
    fn equiv(&self, query: &[u64]) -> bool {
        self.as_slice() == query
    }
}

impl<'a, Value: Copy + CppDefault> StorageSlot<FlatMap<KeySlice<'a, u64>, Value, FnvU64SliceHash>> {
    /// Probe the map against `&words[base..]` stored in a separate
    /// `StorageSlot<Vec<u64>>`, without allocating or running user code.
    #[inline(always)]
    pub fn find_u64_tail(&self, words: &StorageSlot<Vec<u64>>, base: usize) -> Option<Value> {
        // SAFETY: `self` (`FlatMap`) and `words` (`Vec<u64>`) are distinct
        // storage slots; both shared borrows end before return and only run
        // inert integer hashing and slice comparison inside `cppgm_memory`.
        unsafe {
            let tail = &(&*words.raw())[base..];
            (&*self.raw()).get_by(tail).copied()
        }
    }

    /// Raw address variant of [`Self::find_u64_tail`].
    #[inline(always)]
    pub fn find_address_u64_tail(&self, words: &StorageSlot<Vec<u64>>, base: usize) -> *mut Value {
        // SAFETY: distinct slots (`FlatMap` vs `Vec<u64>`); no user code runs
        // while either borrow is live, and only a raw pointer leaves.
        unsafe {
            let tail = &(&*words.raw())[base..];
            (*self.raw()).find_by(tail)
        }
    }
}

/// Interior-mutable open-addressing slot table for `Copy` handles (`Option<T>`).
///
/// Avoids a `RefCell` borrow flag on hot lookup paths while keeping every
/// reference into the backing `Vec` strictly inside leaf blocks that never span
/// caller-supplied closures (`matches`, `hash_of`, `visit`).
pub struct CopySlotTable<T: Copy> {
    slots: UnsafeCell<Vec<Option<T>>>,
    count: Cell<u32>,
}

impl<T: Copy> CopySlotTable<T> {
    pub fn new(initial_slots: usize) -> Result<Self, BadAlloc> {
        assert!(initial_slots >= 2 && initial_slots.is_power_of_two());
        let mut slots = Vec::new();
        slots
            .try_reserve_exact(initial_slots)
            .map_err(|_| BadAlloc)?;
        slots.resize(initial_slots, None);
        Ok(Self {
            slots: UnsafeCell::new(slots),
            count: Cell::new(0),
        })
    }

    #[inline(always)]
    pub fn count(&self) -> u32 {
        self.count.get()
    }

    #[inline(always)]
    pub fn find(&self, hash: u32, mut matches: impl FnMut(T) -> bool) -> Option<T> {
        let mut index = hash;
        loop {
            let slot = {
                // SAFETY: `self` is `!Sync`, no `&mut` to `self.slots` is live,
                // and this shared borrow ends before `matches` runs.
                let slots = unsafe { &*self.slots.get() };
                debug_assert!(!slots.is_empty() && slots.len().is_power_of_two());
                let mask = (slots.len() as u32).wrapping_sub(1);
                index &= mask;
                // SAFETY: `slots` is a nonempty power of two and `mask == slots.len() - 1`,
                // so `index < slots.len()`.
                unsafe { *slots.get_unchecked(index as usize) }
            };
            let found = slot?;
            if matches(found) {
                return Some(found);
            }
            index = index.wrapping_add(1);
        }
    }

    #[inline(always)]
    pub fn insert(
        &self,
        hash: u32,
        value: T,
        mut hash_of: impl FnMut(T) -> u32,
    ) -> Result<(), BadAlloc> {
        let needs_grow = {
            // SAFETY: `self` is `!Sync` and no `&mut` to `self.slots` is live.
            let slots = unsafe { &*self.slots.get() };
            self.count.get().wrapping_add(1).wrapping_mul(2) as usize > slots.len()
        };
        if needs_grow {
            self.grow(&mut hash_of)?;
        }
        // SAFETY: `self` is `!Sync`, no other reference to `self.slots` is live,
        // and no caller closure runs inside this block.
        unsafe {
            let slots = &mut *self.slots.get();
            debug_assert!(!slots.is_empty() && slots.len().is_power_of_two());
            let mask = (slots.len() as u32).wrapping_sub(1);
            let mut index = hash & mask;
            while slots.get_unchecked(index as usize).is_some() {
                index = index.wrapping_add(1) & mask;
            }
            *slots.get_unchecked_mut(index as usize) = Some(value);
        }
        self.count.set(self.count.get().wrapping_add(1));
        Ok(())
    }

    #[inline(never)]
    fn grow(&self, hash_of: &mut impl FnMut(T) -> u32) -> Result<(), BadAlloc> {
        let old = {
            // SAFETY: `self` is `!Sync`, no other reference to `self.slots` is live,
            // and only the global allocator runs while swapping in the new table.
            let slots = unsafe { &mut *self.slots.get() };
            let size = slots.len().checked_mul(2).ok_or(BadAlloc)?;
            let mut next = Vec::new();
            next.try_reserve_exact(size).map_err(|_| BadAlloc)?;
            next.resize(size, None);
            std::mem::replace(slots, next)
        };
        for item in old.into_iter().flatten() {
            let h = hash_of(item);
            // SAFETY: `self` is `!Sync`, `hash_of` has returned, and no other
            // reference to `self.slots` is live.
            unsafe {
                let slots = &mut *self.slots.get();
                let len = slots.len();
                let mask = (len as u32).wrapping_sub(1);
                let mut index = h & mask;
                let mut steps = 0usize;
                while slots.get_unchecked(index as usize).is_some() {
                    steps += 1;
                    assert!(steps < len, "reentrant CopySlotTable overflow");
                    index = index.wrapping_add(1) & mask;
                }
                *slots.get_unchecked_mut(index as usize) = Some(item);
            }
        }
        Ok(())
    }

    pub fn for_each<E>(&self, mut visit: impl FnMut(T) -> Result<(), E>) -> Result<(), E> {
        let mut index = 0usize;
        loop {
            let item = {
                // SAFETY: `self` is `!Sync`, no `&mut` to `self.slots` is live,
                // and this shared borrow ends before `visit` runs.
                let slots = unsafe { &*self.slots.get() };
                if index >= slots.len() {
                    break;
                }
                slots[index]
            };
            index += 1;
            if let Some(value) = item {
                visit(value)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod copy_slot_table_tests {
    use super::CopySlotTable;

    #[test]
    fn insert_find_grow_and_for_each() {
        let table = CopySlotTable::<u32>::new(4).unwrap();
        for i in 0..40u32 {
            let h = i.wrapping_mul(2654435761);
            assert_eq!(table.find(h, |v| v == i), None);
            table.insert(h, i, |v| v.wrapping_mul(2654435761)).unwrap();
        }
        assert_eq!(table.count(), 40);
        for i in 0..40u32 {
            let h = i.wrapping_mul(2654435761);
            assert_eq!(table.find(h, |v| v == i), Some(i));
        }
        let mut seen = Vec::new();
        table
            .for_each::<()>(|v| {
                seen.push(v);
                Ok(())
            })
            .unwrap();
        seen.sort();
        assert_eq!(seen, (0..40u32).collect::<Vec<_>>());
    }

    #[test]
    fn reentrant_callbacks_remain_sound() {
        let table = CopySlotTable::<u32>::new(4).unwrap();
        table.insert(1, 10, |v| v).unwrap();
        // Mutating the table inside `find`'s predicate must not alias or dangle.
        let found = table.find(1, |v| {
            if v == 10 && table.count() < 12 {
                for extra in 20..30u32 {
                    table.insert(extra, extra, |x| x).unwrap();
                }
            }
            v == 10
        });
        assert_eq!(found, Some(10));
        assert_eq!(table.count(), 11);
        // Mutating inside `for_each` must not alias or dangle either.
        let mut visits = 0usize;
        table
            .for_each::<()>(|v| {
                visits += 1;
                if v == 10 && table.count() == 11 {
                    table.insert(99, 99, |x| x).unwrap();
                }
                Ok(())
            })
            .unwrap();
        assert!(visits >= 11);
        assert_eq!(table.find(99, |v| v == 99), Some(99));
    }

    #[test]
    fn flat_map_replace_by_and_reentrancy_pass_miri() {
        use super::{FlatMap, FlatMapEquiv, FlatMapHash, StorageSlot};
        use crate::CppDefault;
        use std::cell::Cell;
        use std::mem::MaybeUninit;

        #[derive(Clone, Copy, PartialEq, Eq)]
        struct K(u32);
        impl CppDefault for K {
            fn cpp_default() -> MaybeUninit<Self> {
                MaybeUninit::uninit()
            }
        }
        struct Query<'m> {
            id: u32,
            map: Option<&'m StorageSlot<FlatMap<K, u64, KH>>>,
            triggered: &'m Cell<bool>,
        }
        #[derive(Default)]
        struct KH;
        impl FlatMapHash<K> for KH {
            fn hash(&self, key: &K) -> u64 {
                u64::from(key.0)
            }
        }
        impl FlatMapHash<Query<'_>> for KH {
            fn hash(&self, key: &Query<'_>) -> u64 {
                u64::from(key.id)
            }
        }
        impl FlatMapEquiv<Query<'_>> for K {
            fn equiv(&self, query: &Query<'_>) -> bool {
                if self.0 == query.id
                    && !query.triggered.get()
                    && let Some(map) = query.map
                {
                    query.triggered.set(true);
                    // Force table reallocation/growth while `replace_by` is probing.
                    for extra in 100..200u32 {
                        map.insert(&K(extra), &(u64::from(extra) * 10)).unwrap();
                    }
                }
                self.0 == query.id
            }
        }

        let map: StorageSlot<FlatMap<K, u64, KH>> = StorageSlot::new(FlatMap::new());
        let flag = Cell::new(false);
        let q_empty = Query {
            id: 7,
            map: None,
            triggered: &flag,
        };
        assert_eq!(map.replace_by(&q_empty, 111), None);
        assert_eq!(map.size(), 0);

        map.insert(&K(7), &70).unwrap();
        map.insert(&K(8), &80).unwrap();
        let q_miss = Query {
            id: 9,
            map: None,
            triggered: &flag,
        };
        assert_eq!(map.replace_by(&q_miss, 90), None);
        assert_eq!(map.size(), 2);

        let q_hit = Query {
            id: 7,
            map: None,
            triggered: &flag,
        };
        assert_eq!(map.replace_by(&q_hit, 700), Some(70));
        assert_eq!(map.find(&K(7)), Some(700));
        assert_eq!(map.size(), 2);

        // Reentrant table growth inside `equiv`: `replace_by` must detect the
        // table change, re-probe cleanly, and update the moved entry with no UB.
        let q_reenter = Query {
            id: 7,
            map: Some(&map),
            triggered: &flag,
        };
        assert_eq!(map.replace_by(&q_reenter, 7777), Some(700));
        assert!(flag.get());
        assert_eq!(map.find(&K(7)), Some(7777));
        assert_eq!(map.find(&K(150)), Some(1500));
        assert_eq!(map.size(), 102);
    }

    /// A key or value default constructor that reaches the slot while
    /// `grow_slot` builds the new slots finds the map detached; whatever it
    /// inserts there (here enough to grow the detached map twice) is
    /// discarded, and the grown map holds exactly the old entries. Before the
    /// fix the nested table's `full_` bytes marked uninitialized slots full.
    #[test]
    fn flat_map_slot_grow_discards_reentrant_default_passes_miri() {
        use super::{FlatMap, FlatMapHash, StorageSlot};
        use crate::CppDefault;
        use std::cell::Cell;
        use std::mem::MaybeUninit;

        type Map = FlatMap<u64, V, VH>;
        thread_local! {
            static MAP: StorageSlot<Map> = StorageSlot::new(FlatMap::new());
            static ARMED: Cell<bool> = const { Cell::new(false) };
        }
        #[derive(Clone, Copy, Debug, PartialEq)]
        struct V(u64);
        impl CppDefault for V {
            fn cpp_default() -> MaybeUninit<Self> {
                if ARMED.with(|armed| armed.replace(false)) {
                    MAP.with(|map| {
                        for key in 1000..1100_u64 {
                            map.insert(&key, &V(key)).unwrap();
                        }
                        // The detached map keeps the old count (32).
                        assert_eq!(map.size(), 132);
                    });
                }
                MaybeUninit::uninit()
            }
        }
        #[derive(Default)]
        struct VH;
        impl FlatMapHash<u64> for VH {
            fn hash(&self, key: &u64) -> u64 {
                *key
            }
        }

        MAP.with(|map| {
            for key in 0..32_u64 {
                map.insert(&key, &V(key * 10)).unwrap();
            }
            ARMED.with(|armed| armed.set(true));
            // The 33rd insert grows 64 -> 128 and re-enters.
            map.insert(&32, &V(320)).unwrap();
            assert!(!ARMED.with(Cell::get));
            assert_eq!(map.size(), 33);
            for key in 0..33_u64 {
                assert_eq!(map.find(&key), Some(V(key * 10)));
            }
            for key in 33..1200_u64 {
                assert_eq!(map.find(&key), None);
            }
            for key in 33..200_u64 {
                map.insert(&key, &V(key * 10)).unwrap();
            }
            assert_eq!(map.size(), 200);
            assert_eq!(map.find(&150), Some(V(1500)));
        });
    }

    #[test]
    fn pointer_map_slot_size_and_ops_pass_miri() {
        use super::{PointerMap, StorageSlot};

        let a = 1u32;
        let b = 2u32;
        let pa = std::ptr::from_ref(&a).cast::<std::ffi::c_void>();
        let pb = std::ptr::from_ref(&b).cast::<std::ffi::c_void>();

        let map = StorageSlot::new(PointerMap::new());
        assert_eq!(map.size(), 0);
        assert_eq!(map.find(pa), PointerMap::kMissing);
        map.set(pa, 10).unwrap();
        assert_eq!(map.size(), 1);
        map.set(pb, 20).unwrap();
        assert_eq!(map.size(), 2);
        map.set(pa, 30).unwrap();
        assert_eq!(map.size(), 2);
        assert_eq!(map.find(pa), 30);
        assert_eq!(map.find(pb), 20);
        map.clear();
        assert_eq!(map.size(), 0);
        assert_eq!(map.find(pa), PointerMap::kMissing);
    }
}

#[cfg(test)]
mod flat_map_count_tests {
    use super::{FlatMap, FlatMapHash, StorageSlot};
    use crate::CppDefault;
    use std::cell::{Cell, RefCell};
    use std::mem::MaybeUninit;
    use std::rc::Rc;

    type Map = FlatMap<K, u32, KH>;

    #[derive(Clone, Copy)]
    enum OnDefault {
        Nothing,
        Insert,
        Clear,
        Panic,
    }

    thread_local! {
        static SHARED: RefCell<Option<Rc<StorageSlot<Map>>>> = const { RefCell::new(None) };
        static CLEAR_ON_EQ: Cell<bool> = const { Cell::new(false) };
        static ON_DEFAULT: Cell<OnDefault> = const { Cell::new(OnDefault::Nothing) };
    }

    fn shared() -> Option<Rc<StorageSlot<Map>>> {
        SHARED.with(|s| s.borrow().clone())
    }

    #[derive(Clone, Copy, Debug)]
    struct K(u32);
    impl CppDefault for K {
        fn cpp_default() -> MaybeUninit<Self> {
            let map = shared();
            match ON_DEFAULT.with(|c| c.replace(OnDefault::Nothing)) {
                OnDefault::Nothing => {}
                OnDefault::Insert => map.unwrap().insert(&K(1000), &1).unwrap(),
                OnDefault::Clear => map.unwrap().clear().unwrap(),
                OnDefault::Panic => panic!("CppDefault panicked during growth"),
            }
            MaybeUninit::uninit()
        }
    }
    impl PartialEq for K {
        fn eq(&self, other: &K) -> bool {
            if CLEAR_ON_EQ.with(|c| c.replace(false))
                && let Some(map) = shared()
            {
                map.clear().unwrap();
            }
            self.0 == other.0
        }
    }
    #[derive(Default)]
    struct KH;
    impl FlatMapHash<K> for KH {
        fn hash(&self, key: &K) -> u64 {
            u64::from(key.0)
        }
    }

    fn with_shared<R>(f: impl FnOnce(&Rc<StorageSlot<Map>>) -> R) -> R {
        let map = Rc::new(StorageSlot::new(Map::new()));
        SHARED.with(|s| *s.borrow_mut() = Some(map.clone()));
        let r = f(&map);
        SHARED.with(|s| *s.borrow_mut() = None);
        CLEAR_ON_EQ.with(|c| c.set(false));
        ON_DEFAULT.with(|c| c.set(OnDefault::Nothing));
        r
    }

    /// Fill keys 0..32: the next insert grows the table from 64 to 128.
    fn fill_to_the_growth_point(map: &StorageSlot<Map>) {
        for i in 0..32 {
            map.insert(&K(i), &(i * 10)).unwrap();
        }
        assert_eq!(map.size(), 32);
    }

    fn assert_holds_exactly(map: &StorageSlot<Map>, keys: std::ops::Range<u32>) {
        for i in keys.clone() {
            assert_eq!(map.find(&K(i)), Some(i * 10));
        }
        assert_eq!(map.find(&K(1000)), None);
        assert_eq!(map.size(), keys.len());
        map.clear().unwrap();
        assert_eq!(map.size(), 0);
        for i in keys {
            assert_eq!(map.find(&K(i)), None);
        }
    }

    #[test]
    fn growth_discards_what_a_reentrant_cpp_default_inserted() {
        // `CppDefault` runs while growth holds the old table detached; here it
        // inserts into the shared map, which grows a table of its own. The
        // outer growth drops that table and restores its count, so no stray
        // full flag survives over a slot without a hash.
        with_shared(|map| {
            fill_to_the_growth_point(map);
            ON_DEFAULT.with(|c| c.set(OnDefault::Insert));
            map.insert(&K(32), &320).unwrap();
            assert_holds_exactly(map, 0..33);
        });
    }

    #[test]
    fn growth_restores_the_count_a_reentrant_cpp_default_cleared() {
        // A clear while the table is detached zeroes only the count; the
        // outer growth then rehashes the 32 old rows and counts them again.
        with_shared(|map| {
            fill_to_the_growth_point(map);
            ON_DEFAULT.with(|c| c.set(OnDefault::Clear));
            map.insert(&K(32), &320).unwrap();
            assert_holds_exactly(map, 0..33);
        });
    }

    #[test]
    fn panicking_cpp_default_leaves_a_failed_growth() {
        // Audit: a panic out of `CppDefault` leaves what a failed growth
        // leaves, an empty table with `capacity_ == 0`, and the map works on.
        with_shared(|map| {
            fill_to_the_growth_point(map);
            ON_DEFAULT.with(|c| c.set(OnDefault::Panic));
            let r =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| map.insert(&K(32), &320)));
            assert!(r.is_err());
            assert_eq!(map.find(&K(0)), None);
            assert_eq!(map.size(), 32);
            map.insert(&K(5), &50).unwrap();
            assert_eq!(map.find(&K(5)), Some(50));
            map.clear().unwrap();
            assert_eq!(map.find(&K(5)), None);
        });
    }

    #[test]
    fn set_counts_a_slot_its_own_probe_emptied() {
        // M01: `set` finds K(1), whose `PartialEq` clears the shared map
        // before the rewrite. The rewrite fills an empty slot again, so it
        // counts it, and the next `clear` empties the map.
        with_shared(|map| {
            map.insert(&K(1), &10).unwrap();
            map.insert(&K(2), &20).unwrap();
            CLEAR_ON_EQ.with(|c| c.set(true));
            map.set(&K(1), &11).unwrap();
            assert_eq!(map.size(), 1);
            assert_eq!(map.find(&K(1)), Some(11));
            assert_eq!(map.find(&K(2)), None);
            map.clear().unwrap();
            assert_eq!(map.size(), 0);
            assert_eq!(map.find(&K(1)), None);
        });
    }

    #[test]
    fn insert_counts_as_before_around_a_reentrant_clear() {
        with_shared(|map| {
            // A present key: the C++ insert counts the rewrite again.
            map.insert(&K(1), &10).unwrap();
            map.insert(&K(1), &12).unwrap();
            assert_eq!(map.size(), 2);
            // The probe's `PartialEq` empties the slot it then rewrites: one
            // count for the fill.
            CLEAR_ON_EQ.with(|c| c.set(true));
            map.insert(&K(1), &13).unwrap();
            assert_eq!(map.size(), 1);
            assert_eq!(map.find(&K(1)), Some(13));
            map.clear().unwrap();
            assert_eq!(map.find(&K(1)), None);
        });
    }
}
