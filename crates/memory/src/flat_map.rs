use super::bad_alloc::BadAlloc;
use super::cpp_default::CppDefault;
use std::mem::{self, MaybeUninit};
use std::ptr;

/// The C++ Hash template argument: a fresh default-constructed functor per hash.
pub trait FlatMapHash<Key: ?Sized>: Default {
    fn hash(&self, key: &Key) -> u64;
}

/// Cross-lifetime equivalence predicate for probing a [`FlatMap`] with a
/// shorter-lived query key `Q` (e.g. a stack-borrowed slice key against an
/// arena-backed stored key).
pub trait FlatMapEquiv<Q: ?Sized> {
    fn equiv(&self, query: &Q) -> bool;
}

/// Invariant (the fields are private, so only this file can break it):
///  - whenever `capacity_ != 0`, `capacity_` is a power of two and both
///    `slots_.len() == capacity_` and `full_.len() == capacity_`;
///  - where `full_[i]` is nonzero for an `i` below `capacity_`, slot `i`
///    holds an initialized key, value and hash;
///  - at most `count_` entries of `full_` are nonzero: every write that
///    fills an empty slot counts it, so `count_ == 0` means that no slot is
///    full. `clear` and `into_recycled_parts` skip the fill on that, and
///    `MonotonicBrand::bounded_map` and `RecycledFlatMapPool` rely on the
///    result being empty.
///
/// A failed grow leaves `capacity_ == 0`, so every probe need test only
/// `capacity_ == 0` before unchecked indexing into `full_` and `slots_`.
///
/// Unspecified but memory-safe results:
///  - a failed growth (an allocation failure, or a `CppDefault` that
///    panicked) drops the entries but keeps the count, so `size()` can then
///    report more entries than `find` reaches;
///  - user code that mutates the map re-entrantly (a `PartialEq`,
///    `FlatMapHash` or `CppDefault` reaching it through a shared owner such
///    as a `StorageSlot`) leaves its contents and `size()` unspecified.
///
/// Neither breaks the invariant above.
// Fields are ordered so Rust's forward drop order drops `full_` before `slots_`
// (matching C++ reverse declaration order) without a custom generic Drop impl
// that would trigger dropck on lifetimes inside `Copy` keys/values.
pub struct FlatMap<Key: Copy, Value: Copy, Hash> {
    full_: Vec<u8>,
    slots_: Vec<Slot<Key, Value>>,
    capacity_: usize,
    count_: usize,
    hash_type: std::marker::PhantomData<Hash>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Slot<Key: Copy, Value: Copy> {
    key: MaybeUninit<Key>,
    value: MaybeUninit<Value>,
    hash: MaybeUninit<u32>,
}

#[derive(Clone, Copy)]
pub(crate) struct RecycledFlatMapParts {
    pub(crate) full_ptr: *mut u8,
    pub(crate) full_len: usize,
    pub(crate) full_cap: usize,
    pub(crate) slots_ptr: *mut u8,
    pub(crate) slots_len: usize,
    pub(crate) slots_cap: usize,
    pub(crate) capacity: usize,
    pub(crate) slot_size: usize,
    pub(crate) slot_align: usize,
}

impl<Key: Copy, Value: Copy, Hash> FlatMap<Key, Value, Hash> {
    pub(crate) const fn empty_raw() -> Self {
        Self {
            full_: Vec::new(),
            slots_: Vec::new(),
            capacity_: 0,
            count_: 0,
            hash_type: std::marker::PhantomData,
        }
    }

    pub(crate) fn into_recycled_parts(mut self) -> RecycledFlatMapParts {
        // Every marker is cleared whatever the count says, so a map whose
        // count lost track of a full slot cannot hand a stale slot to the
        // pool's next checkout, which may use another key type.
        if self.capacity_ != 0 {
            self.full_.fill(0);
        }
        self.count_ = 0;
        let capacity = self.capacity_;
        let mut full = mem::ManuallyDrop::new(self.full_);
        let mut slots = mem::ManuallyDrop::new(self.slots_);
        let full_len = full.len();
        let full_cap = full.capacity();
        let full_ptr = if full_cap != 0 {
            full.as_mut_ptr()
        } else {
            ptr::null_mut()
        };
        let slots_len = slots.len();
        let slots_cap = slots.capacity();
        let slots_ptr = if slots_cap != 0 {
            slots.as_mut_ptr().cast::<u8>()
        } else {
            ptr::null_mut()
        };
        let (slot_size, slot_align) = if slots_cap != 0 {
            (
                mem::size_of::<Slot<Key, Value>>(),
                mem::align_of::<Slot<Key, Value>>(),
            )
        } else {
            (0, 1)
        };
        RecycledFlatMapParts {
            full_ptr,
            full_len,
            full_cap,
            slots_ptr,
            slots_len,
            slots_cap,
            capacity,
            slot_size,
            slot_align,
        }
    }

    /// Reconstitute an empty `FlatMap` reusing the recycled heap allocations in
    /// `parts`.
    ///
    /// # Safety
    /// - `parts` must have been produced by [`Self::into_recycled_parts`] and
    ///   not previously reconstituted or deallocated.
    /// - Whenever `parts.slots_cap != 0`, `parts.slot_size == size_of::<Slot<Key, Value>>()`
    ///   and `parts.slot_align == align_of::<Slot<Key, Value>>()`.
    /// - Every byte of `full_` in `0..parts.full_len` must be `0`.
    pub(crate) unsafe fn from_recycled_parts(parts: RecycledFlatMapParts) -> Self {
        debug_assert!(
            parts.capacity == 0
                || (parts.capacity.is_power_of_two()
                    && parts.full_len == parts.capacity
                    && parts.slots_len == parts.capacity)
        );
        let full_ = if parts.full_cap != 0 {
            // SAFETY: `parts.full_ptr`, `parts.full_len`, `parts.full_cap` came
            // from `Vec<u8>` via `into_recycled_parts` and are reconstituted once.
            unsafe { Vec::from_raw_parts(parts.full_ptr, parts.full_len, parts.full_cap) }
        } else {
            Vec::new()
        };
        let slots_ = if parts.slots_cap != 0 {
            debug_assert!(
                parts.slot_size == mem::size_of::<Slot<Key, Value>>()
                    && parts.slot_align == mem::align_of::<Slot<Key, Value>>()
            );
            // SAFETY: `parts.slots_ptr` was allocated by the global allocator
            // with `Layout::array::<Slot<K0, V0>>(parts.slots_cap)`, whose size
            // and alignment match `Slot<Key, Value>` (caller's contract). All
            // fields of `Slot<Key, Value>` are `MaybeUninit`, so any prior bytes
            // in `0..parts.slots_len` are valid `Slot<Key, Value>` values, and
            // `full_` is all zeros so no slot is read as initialized until
            // overwritten.
            unsafe {
                Vec::from_raw_parts(
                    parts.slots_ptr.cast::<Slot<Key, Value>>(),
                    parts.slots_len,
                    parts.slots_cap,
                )
            }
        } else {
            Vec::new()
        };
        Self {
            full_,
            slots_,
            capacity_: parts.capacity,
            count_: 0,
            hash_type: std::marker::PhantomData,
        }
    }
}

pub(crate) enum ProbeMatch<Key, Value> {
    Empty(usize),
    Candidate {
        key: Key,
        value: Value,
        value_ptr: *mut Value,
        index: usize,
        mask: usize,
    },
}

impl<Key: Copy + CppDefault + PartialEq, Value: Copy + CppDefault, Hash: FlatMapHash<Key>> Default
    for FlatMap<Key, Value, Hash>
{
    fn default() -> Self {
        Self::new()
    }
}

impl<Key: Copy + CppDefault + PartialEq, Value: Copy + CppDefault, Hash: FlatMapHash<Key>>
    FlatMap<Key, Value, Hash>
{
    pub fn new() -> Self {
        Self {
            slots_: Vec::new(),
            full_: Vec::new(),
            capacity_: 0,
            count_: 0,
            hash_type: std::marker::PhantomData,
        }
    }

    /// The raw result is valid until its storage is released (growth, shrinking
    /// clear, or owner destruction). Dereferencing requires exclusive access to
    /// that value; never retain a Rust reference across a conflicting map call.
    #[inline(always)]
    pub fn find(&mut self, key: &Key) -> *mut Value {
        if self.capacity_ == 0 {
            return ptr::null_mut();
        }
        let (slot, _, occupied) = self.position_of(key, Self::hash_of(key));
        if occupied {
            // SAFETY: the probe found an initialized key and value in this
            // live allocation. This projection borrows no value.
            unsafe { ptr::addr_of_mut!((*slot).value).cast::<Value>() }
        } else {
            ptr::null_mut()
        }
    }

    /// find as an exclusive reference: None where find returns null.
    #[inline(always)]
    pub fn find_mut(&mut self, key: &Key) -> Option<&mut Value> {
        // SAFETY: find returns null or a pointer to an initialized value in
        // this map's live storage. The exclusive borrow of the map keeps that
        // storage in place and excludes every other access for the
        // reference's lifetime.
        unsafe { self.find(key).as_mut() }
    }

    /// find through a shared borrow: the value of key, or None where find
    /// returns null. The same probe sequence as find.
    #[inline(always)]
    pub fn get(&self, key: &Key) -> Option<&Value> {
        if self.capacity_ == 0 {
            return None;
        }
        let hash = Self::hash_of(key);
        let mask = self.capacity_ - 1;
        let mut position = hash as usize & mask;
        loop {
            // SAFETY: `capacity_ != 0` guarantees `position <= mask < capacity_`,
            // `full_.len() == capacity_`, and `slots_.len() == capacity_`.
            let (slot, occupied) = unsafe {
                (
                    self.slots_.get_unchecked(position),
                    *self.full_.get_unchecked(position),
                )
            };
            if occupied == 0 {
                return None;
            }
            // SAFETY: the type's invariant: a nonzero flag certifies the
            // slot's hash, key and value. The value is lent for the shared
            // borrow of the map, which excludes insert, clear and growth.
            unsafe {
                if slot.hash.assume_init() == hash && slot.key.assume_init_ref() == key {
                    return Some(slot.value.assume_init_ref());
                }
            }
            position = position.wrapping_add(1) & mask;
        }
    }

    /// Whether key has an entry (find's result is nonnull).
    #[inline(always)]
    pub fn contains(&self, key: &Key) -> bool {
        self.get(key).is_some()
    }

    /// Insert a missing key or return a copy of the previous value without
    /// replacing it. Reuse the first vacant slot unless a resize moves it.
    #[inline(always)]
    pub fn insert_if_absent(
        &mut self,
        key: &Key,
        value: &Value,
    ) -> Result<Option<Value>, BadAlloc> {
        let hash = Self::hash_of(key);
        let mut position = hash as usize;
        loop {
            match self.find_hash_match(position, hash) {
                ProbeMatch::Empty(index) => {
                    if self.needs_grow_for_insert() {
                        self.grow()?;
                        position = hash as usize;
                        continue;
                    }
                    let inserted = self.write_slot_at(index, hash, *key, *value, true, false);
                    debug_assert!(inserted);
                    return Ok(None);
                }
                ProbeMatch::Candidate {
                    key: found,
                    value,
                    index,
                    ..
                } => {
                    if found == *key {
                        return Ok(Some(value));
                    }
                    position = index + 1;
                }
            }
        }
    }

    // The source requires key to be absent, and increments count unconditionally.
    #[inline(always)]
    pub fn insert(&mut self, key: &Key, value: &Value) -> Result<(), BadAlloc> {
        if self.count_.wrapping_add(1).wrapping_mul(2) > self.capacity_ {
            self.grow()?;
        }
        let hash = Self::hash_of(key);
        let (slot, full, _) = self.position_of(key, hash);
        // SAFETY: the probe bounded both pointers to the retained allocations.
        // Neither points to an active reference. Key and Value are Copy.
        unsafe {
            slot.write(Slot {
                key: MaybeUninit::new(*key),
                value: MaybeUninit::new(*value),
                hash: MaybeUninit::new(hash),
            });
            *full = 1;
        }
        self.count_ = self.count_.wrapping_add(1);
        Ok(())
    }

    pub fn size(&self) -> usize {
        self.count_
    }

    pub fn swap(&mut self, other: &mut Self) {
        mem::swap(&mut self.slots_, &mut other.slots_);
        mem::swap(&mut self.full_, &mut other.full_);
        mem::swap(&mut self.capacity_, &mut other.capacity_);
        mem::swap(&mut self.count_, &mut other.count_);
    }

    pub fn clear(&mut self) -> Result<(), BadAlloc> {
        if self.count_ == 0 {
            return Ok(());
        }
        if self.capacity_ != 0 {
            self.full_.fill(0);
        }
        self.count_ = 0;
        Ok(())
    }

    pub fn clear_expected(&mut self, expected: usize) -> Result<(), BadAlloc> {
        if self.capacity_ > 64 && self.capacity_ > 8usize.wrapping_mul(expected) {
            self.slots_ = Vec::new();
            self.full_ = Vec::new();
            self.capacity_ = 0;
            self.count_ = 0;
            return Ok(());
        }
        self.clear()
    }

    #[inline]
    pub(crate) fn hash_of(key: &Key) -> u32 {
        let mut bits = Hash::default().hash(key);
        bits ^= bits >> 33;
        bits = bits.wrapping_mul(0xff51afd7ed558ccd);
        bits ^= bits >> 33;
        bits as u32
    }

    #[inline]
    pub(crate) fn hash_of_query<Q: ?Sized>(key: &Q) -> u32
    where
        Hash: FlatMapHash<Q>,
    {
        let mut bits = Hash::default().hash(key);
        bits ^= bits >> 33;
        bits = bits.wrapping_mul(0xff51afd7ed558ccd);
        bits ^= bits >> 33;
        bits as u32
    }

    /// Borrow a value by a shorter-lived equivalent query key `Q`.
    #[inline(always)]
    pub fn get_by<Q: ?Sized>(&self, key: &Q) -> Option<&Value>
    where
        Hash: FlatMapHash<Q>,
        Key: FlatMapEquiv<Q>,
    {
        if self.capacity_ == 0 {
            return None;
        }
        let hash = Self::hash_of_query(key);
        let mask = self.capacity_ - 1;
        let mut position = hash as usize & mask;
        loop {
            // SAFETY: `capacity_ != 0` guarantees `position <= mask < capacity_`,
            // `full_.len() == capacity_`, and `slots_.len() == capacity_`.
            let (slot, occupied) = unsafe {
                (
                    self.slots_.get_unchecked(position),
                    *self.full_.get_unchecked(position),
                )
            };
            if occupied == 0 {
                return None;
            }
            // SAFETY: nonzero occupancy certifies initialized hash, key, and value.
            unsafe {
                if slot.hash.assume_init() == hash && slot.key.assume_init_ref().equiv(key) {
                    return Some(slot.value.assume_init_ref());
                }
            }
            position = position.wrapping_add(1) & mask;
        }
    }

    /// Raw `find` by a shorter-lived equivalent query key `Q`.
    #[inline(always)]
    pub fn find_by<Q: ?Sized>(&mut self, key: &Q) -> *mut Value
    where
        Hash: FlatMapHash<Q>,
        Key: FlatMapEquiv<Q>,
    {
        if self.capacity_ == 0 {
            return ptr::null_mut();
        }
        let hash = Self::hash_of_query(key);
        let mask = self.capacity_ - 1;
        let mut position = hash as usize & mask;
        loop {
            // SAFETY: `capacity_ != 0` guarantees `position <= mask < capacity_`.
            let (slot, occupied) = unsafe {
                (
                    self.slots_.get_unchecked_mut(position),
                    *self.full_.get_unchecked(position),
                )
            };
            if occupied == 0 {
                return ptr::null_mut();
            }
            // SAFETY: nonzero occupancy certifies initialized hash, key, and value.
            unsafe {
                if slot.hash.assume_init() == hash && slot.key.assume_init_ref().equiv(key) {
                    return ptr::addr_of_mut!(slot.value).cast::<Value>();
                }
            }
            position = position.wrapping_add(1) & mask;
        }
    }

    #[inline(always)]
    pub(crate) fn needs_grow_for_insert(&self) -> bool {
        self.count_.wrapping_add(1).wrapping_mul(2) > self.capacity_
    }

    #[inline(always)]
    pub(crate) fn table_state(&self) -> (*const Slot<Key, Value>, usize, usize) {
        (self.slots_.as_ptr(), self.capacity_, self.count_)
    }

    #[inline(always)]
    pub(crate) fn replace_value_if_unchanged(
        &mut self,
        expected_state: (*const Slot<Key, Value>, usize, usize),
        index: usize,
        expected_hash: u32,
        value: Value,
    ) -> Option<Value> {
        if self.table_state() != expected_state || index >= self.capacity_ {
            return None;
        }
        // SAFETY: `index < self.capacity_ == self.full_.len() == self.slots_.len()`.
        unsafe {
            if *self.full_.get_unchecked(index) == 0 {
                return None;
            }
            let slot = self.slots_.get_unchecked_mut(index);
            if slot.hash.assume_init() != expected_hash {
                return None;
            }
            let prev = slot.value.assume_init();
            slot.value = MaybeUninit::new(value);
            Some(prev)
        }
    }

    #[inline(always)]
    pub(crate) fn find_hash_match(
        &self,
        start_position: usize,
        hash: u32,
    ) -> ProbeMatch<Key, Value> {
        if self.capacity_ == 0 {
            return ProbeMatch::Empty(start_position);
        }
        let mask = self.capacity_ - 1;
        let mut idx = start_position & mask;
        loop {
            // SAFETY: `capacity_ != 0` guarantees `idx <= mask < capacity_`,
            // `full_.len() == capacity_`, and `slots_.len() == capacity_`.
            let occupied = unsafe { *self.full_.get_unchecked(idx) };
            if occupied == 0 {
                return ProbeMatch::Empty(idx);
            }
            // SAFETY: `occupied != 0` certifies initialized hash, key, and value.
            unsafe {
                let slot = self.slots_.get_unchecked(idx);
                if slot.hash.assume_init() == hash {
                    let value_ptr = ptr::addr_of!(slot.value).cast_mut().cast::<Value>();
                    return ProbeMatch::Candidate {
                        key: slot.key.assume_init(),
                        value: slot.value.assume_init(),
                        value_ptr,
                        index: idx,
                        mask,
                    };
                }
            }
            idx = idx.wrapping_add(1) & mask;
        }
    }

    /// Write a full slot at `position` (masked). `increment_count` counts the
    /// write even over a full slot, as the C++ `insert` of a present key
    /// does. A write that fills an empty slot is counted whatever the flag:
    /// the caller's probe ran `Hash` and `PartialEq`, which may have re-entered
    /// a shared map and emptied the slot since.
    #[inline(always)]
    pub(crate) fn write_slot_at(
        &mut self,
        position: usize,
        hash: u32,
        key: Key,
        value: Value,
        require_empty: bool,
        increment_count: bool,
    ) -> bool {
        if self.capacity_ == 0 {
            return false;
        }
        let index = position & (self.capacity_ - 1);
        // SAFETY: `capacity_ != 0` guarantees `index < capacity_`,
        // `full_.len() == capacity_`, and `slots_.len() == capacity_`.
        let was_empty = unsafe {
            let full_slot = self.full_.get_unchecked_mut(index);
            let was_empty = *full_slot == 0;
            if require_empty && !was_empty {
                return false;
            }
            *self.slots_.get_unchecked_mut(index) = Slot {
                key: MaybeUninit::new(key),
                value: MaybeUninit::new(value),
                hash: MaybeUninit::new(hash),
            };
            *full_slot = 1;
            was_empty
        };
        if increment_count || was_empty {
            self.count_ = self.count_.wrapping_add(1);
        }
        true
    }

    /// Detach the table for growth: the old slots, flags, capacity and
    /// count, and the new capacity. The map is left empty with
    /// `capacity_ == 0` until [`Self::finish_grow_detached`].
    #[inline(always)]
    pub(crate) fn begin_grow_detached(
        &mut self,
    ) -> (Vec<Slot<Key, Value>>, Vec<u8>, usize, usize, usize) {
        let old = mem::take(&mut self.slots_);
        let old_full = mem::take(&mut self.full_);
        let old_capacity = self.capacity_;
        let new_capacity = if old_capacity == 0 {
            64
        } else {
            old_capacity.wrapping_mul(2)
        };
        self.capacity_ = 0;
        (old, old_full, old_capacity, self.count_, new_capacity)
    }

    #[inline(always)]
    pub(crate) fn alloc_default_slots(
        new_capacity: usize,
    ) -> Result<Vec<Slot<Key, Value>>, BadAlloc> {
        let mut slots = Vec::new();
        slots
            .try_reserve_exact(new_capacity)
            .map_err(|_| BadAlloc)?;
        slots.resize_with(new_capacity, || Slot {
            key: Key::cpp_default(),
            value: Value::cpp_default(),
            hash: MaybeUninit::uninit(),
        });
        Ok(slots)
    }

    #[inline(always)]
    pub(crate) fn finish_grow_detached(
        &mut self,
        slots: Vec<Slot<Key, Value>>,
        old: Vec<Slot<Key, Value>>,
        old_full: Vec<u8>,
        old_capacity: usize,
        old_count: usize,
        new_capacity: usize,
    ) -> Result<(), BadAlloc> {
        // Since `begin_grow_detached`, `alloc_default_slots` ran `CppDefault`,
        // which can re-enter a map shared through a `StorageSlot` and grow,
        // fill or clear it (in C++ such a call indexes the empty `full_`
        // through the null `slots_`, which is undefined behavior). Drop
        // whatever that left and restore the detached count, so the full
        // slots are again exactly the old ones rehashed below and at most
        // `count_` of them. Without re-entry the table is still empty with
        // this count, and these stores change nothing.
        self.slots_ = slots;
        self.full_ = Vec::new();
        self.capacity_ = 0;
        self.count_ = old_count;
        self.full_
            .try_reserve_exact(new_capacity)
            .map_err(|_| BadAlloc)?;
        self.full_.resize(new_capacity, 0);
        self.capacity_ = new_capacity;
        let mask = new_capacity.wrapping_sub(1);
        if old_capacity != 0 {
            debug_assert!(old_full.len() == old_capacity && old.len() == old_capacity);
            debug_assert!(self.full_.len() == new_capacity && self.slots_.len() == new_capacity);
            for k in 0..old_capacity {
                // SAFETY: `k < old_capacity == old_full.len() == old.len()`.
                if unsafe { *old_full.get_unchecked(k) } == 0 {
                    continue;
                }
                // SAFETY: `old_full[k] != 0` certifies initialized hash/key/value.
                let (slot, mut position) = unsafe {
                    let slot = *old.get_unchecked(k);
                    (slot, slot.hash.assume_init() as usize & mask)
                };
                // SAFETY: `position <= mask < new_capacity == full_.len() == slots_.len()`.
                unsafe {
                    while *self.full_.get_unchecked(position) != 0 {
                        position = position.wrapping_add(1) & mask;
                    }
                    *self.slots_.get_unchecked_mut(position) = slot;
                    *self.full_.get_unchecked_mut(position) = 1;
                }
            }
        }
        drop(old_full);
        drop(old);
        Ok(())
    }

    #[inline(always)]
    fn position_of(&mut self, key: &Key, hash: u32) -> (*mut Slot<Key, Value>, *mut u8, bool) {
        assert!(self.capacity_ != 0);
        let mask = self.capacity_ - 1;
        let full = self.full_.as_mut_ptr();
        let slots = self.slots_.as_mut_ptr();
        let mut position = hash as usize & mask;
        loop {
            // SAFETY: `capacity_ != 0` guarantees both allocations have length
            // `capacity_`, and `position <= mask < capacity_`.
            let (slot, occupied) = unsafe { (slots.add(position), full.add(position)) };
            // SAFETY: these interior pointers remain valid through the probe,
            // and PartialEq receives a borrow of only the initialized key.
            unsafe {
                if *occupied == 0 {
                    return (slot, occupied, false);
                }
                if (*slot).hash.assume_init() == hash && (*slot).key.assume_init_ref() == key {
                    return (slot, occupied, true);
                }
            }
            position = position.wrapping_add(1) & mask;
        }
    }

    #[inline(never)]
    fn grow(&mut self) -> Result<(), BadAlloc> {
        let (old, old_full, old_capacity, old_count, new_capacity) = self.begin_grow_detached();
        let slots = match Self::alloc_default_slots(new_capacity) {
            Ok(slots) => slots,
            Err(error) => {
                drop(old_full);
                drop(old);
                return Err(error);
            }
        };
        self.finish_grow_detached(slots, old, old_full, old_capacity, old_count, new_capacity)
    }
}

#[cfg(test)]
mod recycle_tests {
    use super::{FlatMap, FlatMapHash};

    #[derive(Default)]
    struct Identity;
    impl FlatMapHash<u64> for Identity {
        fn hash(&self, key: &u64) -> u64 {
            *key
        }
    }

    /// A map whose count lost track of its full slots (count 0, markers
    /// set: the state the M01 re-entry left) still goes back to a pool with
    /// every marker clear, so the next checkout reads no stale slot.
    #[test]
    fn recycling_clears_markers_whatever_the_count_passes_miri() {
        let mut map = FlatMap::<u64, u64, Identity>::new();
        for key in 0..5u64 {
            map.insert(&key, &(key * 10)).unwrap();
        }
        assert_eq!(map.size(), 5);
        assert!(map.full_.iter().any(|&marker| marker != 0));
        map.count_ = 0;
        let parts = map.into_recycled_parts();
        assert_ne!(parts.capacity, 0);
        // SAFETY: the parts come from into_recycled_parts for the same key
        // and value types and are reconstituted once. The markers are all
        // zero by the property under test, which the assertion right below
        // reads before any slot.
        let mut back = unsafe { FlatMap::<u64, u64, Identity>::from_recycled_parts(parts) };
        assert!(back.full_.iter().all(|&marker| marker == 0));
        assert_eq!(back.size(), 0);
        for key in 0..5u64 {
            assert!(back.get(&key).is_none());
        }
        back.insert(&3, &33).unwrap();
        assert_eq!(back.get(&3), Some(&33));
    }
}

#[cfg(test)]
mod insertion_tests {
    use super::{FlatMap, FlatMapHash};

    #[derive(Default)]
    struct Collide;
    impl FlatMapHash<u64> for Collide {
        fn hash(&self, _: &u64) -> u64 {
            1
        }
    }

    #[test]
    fn insert_if_absent_preserves_existing_values_across_collisions_and_growth() {
        let mut map = FlatMap::<u64, u64, Collide>::new();
        for n in 0..65 {
            assert_eq!(map.insert_if_absent(&n, &(n + 10)).unwrap(), None);
            let capacity = map.capacity_;
            for key in 0..=n {
                assert_eq!(map.insert_if_absent(&key, &0).unwrap(), Some(key + 10));
            }
            assert_eq!(map.capacity_, capacity);
            assert_eq!(map.size(), n as usize + 1);
        }
        map.clear().unwrap();
        for key in 0..65 {
            assert_eq!(map.insert_if_absent(&key, &key).unwrap(), None);
            assert_eq!(map.get(&key), Some(&key));
        }
    }
}
