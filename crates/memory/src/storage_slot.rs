//! Storage for members that C++ can reach through a reentrant record.
//! Generic operations finish their borrow before another demand can reach
//! the member. Values leave by copy, or as addresses whose use is unsafe.
//! A caller dereferencing a raw address must exclude conflicting accesses.
//! No safe method keeps a borrow over user code. The heap comparator is an
//! explicit unsafe boundary and carries the original non-reentry contract.
//!
//! (`StorageSlot<Vec<T>>::sort_dedup`, which nothing used, was removed.)
//!
//! ```compile_fail,E0599
//! let slot = urc_memory::storage_slot::StorageSlot::new(vec![3u32, 1, 3]);
//! slot.sort_dedup();
//! ```

use std::cell::Cell;

#[repr(transparent)]
pub struct StorageSlot<T>(Cell<T>);

impl<T> StorageSlot<T> {
    #[inline(always)]
    pub const fn new(value: T) -> Self {
        Self(Cell::new(value))
    }

    /// The contents' address. A dereference must exclude every conflicting
    /// access to the contents, including access through a reentrant call.
    #[inline(always)]
    pub const fn raw(&self) -> *mut T {
        self.0.as_ptr()
    }

    #[inline(always)]
    pub fn get_mut(&mut self) -> &mut T {
        self.0.get_mut()
    }
}

impl<T: Copy> StorageSlot<T> {
    #[inline(always)]
    pub fn get(&self) -> T {
        self.0.get()
    }

    #[inline(always)]
    pub fn set(&self, value: T) {
        self.0.set(value)
    }

    #[inline(always)]
    pub fn replace(&self, value: T) -> T {
        self.0.replace(value)
    }
}

impl StorageSlot<crate::byte_string::ByteString> {
    /// Compare the bytes for one demand. No reference to this slot escapes.
    #[inline(always)]
    pub fn string_eq(&self, other: &[u8]) -> bool {
        // SAFETY: this demand reads only the two byte ranges; comparison
        // calls no user code and releases the slot access at its return.
        unsafe { (&*self.raw()).as_bytes() == other }
    }

    #[inline(always)]
    pub fn swap_string(&self, other: &mut crate::byte_string::ByteString) {
        // SAFETY: safe access to the slot cannot lend its string. The
        // exclusive local borrow is disjoint, and swap invokes no user code.
        unsafe { core::ptr::swap(self.raw(), other) };
    }

    #[inline(always)]
    pub fn clear_string(&self) -> Result<(), crate::byte_string::StringError> {
        // SAFETY: resize to zero runs only the ByteString's own methods.
        // The exclusive slot access ends here and cannot re-enter the slot.
        unsafe { (&mut *self.raw()).resize(0, 0) }
    }
}

impl<T: Copy> StorageSlot<Vec<T>> {
    /// The element at index, by copy; panics past the end, as indexing does.
    #[inline(always)]
    pub fn at(&self, index: usize) -> T {
        // SAFETY: a shared borrow of the vector for the bound-checked read
        // only, while no other reference into the contents is live (the
        // type's contract); the element leaves by copy, so no borrow remains.
        let slice = unsafe { &*self.raw() };
        match slice.get(index) {
            Some(&value) => value,
            None => crate::node::index_out_of_bounds(),
        }
    }

    /// Alias for [`Self::at`] emphasizing zero-`RefCell` value-copy semantics.
    #[inline(always)]
    pub fn get_copy(&self, index: usize) -> T {
        self.at(index)
    }

    /// Stores value at index; panics past the end, as indexing does.
    #[inline(always)]
    pub fn set_at(&self, index: usize, value: T) {
        // SAFETY: an exclusive borrow for this store only; T: Copy runs no
        // destructor for the old element.
        let slice = unsafe { &mut *self.raw() };
        match slice.get_mut(index) {
            Some(slot) => *slot = value,
            None => crate::node::index_out_of_bounds(),
        }
    }

    /// Alias for [`Self::set_at`] emphasizing value-copy semantics.
    #[inline(always)]
    pub fn set_copy(&self, index: usize, value: T) {
        self.set_at(index, value);
    }

    /// Copy element `index` out, release the slot borrow, and pass the copy to `f`.
    #[inline(always)]
    pub fn observe_at<R>(&self, index: usize, f: impl FnOnce(T) -> R) -> R {
        let value = self.at(index);
        f(value)
    }

    /// Erase the leading `count` elements in place, shifting `self[count..]` to
    /// the front and retaining capacity (exact C++ `v.erase(v.begin(), v.begin() + count)`).
    #[inline(always)]
    pub fn drain_prefix(&self, count: usize) {
        // SAFETY: short exclusive borrow moving `T: Copy` elements bitwise with
        // no destructor and no allocator call.
        let vec = unsafe { &mut *self.raw() };
        if count > vec.len() {
            crate::node::index_out_of_bounds();
        }
        if count == 0 {
            return;
        }
        let remaining = vec.len() - count;
        vec.copy_within(count.., 0);
        vec.truncate(remaining);
    }

    /// Merge sorted runs `self[..middle]` and `self[middle..]` in place using
    /// [`crate::algorithm::inplace_merge`], moving the `Vec` header out during
    /// comparisons so `less` cannot alias `self`.
    #[inline]
    pub fn inplace_merge(&self, middle: usize, less: impl Fn(&T, &T) -> bool) {
        struct RestoreVec<'a, U: Copy> {
            slot: &'a StorageSlot<Vec<U>>,
            vec: Vec<U>,
        }
        impl<U: Copy> Drop for RestoreVec<'_, U> {
            #[inline(always)]
            fn drop(&mut self) {
                let vec = std::mem::take(&mut self.vec);
                // SAFETY: short exclusive borrow restoring the `Vec` header;
                // `U: Copy` has no drop glue.
                unsafe {
                    *self.slot.raw() = vec;
                }
            }
        }
        let mut guard = RestoreVec {
            slot: self,
            // SAFETY: short exclusive borrow moving the 3-word `Vec` header out
            // before invoking user comparator `less`.
            vec: unsafe { std::mem::take(&mut *self.raw()) },
        };
        if middle > guard.vec.len() {
            crate::node::index_out_of_bounds();
        }
        super::algorithm::inplace_merge(&mut guard.vec, middle, less);
    }

    /// compat::vector::push: the same request and failure.
    #[inline(always)]
    pub fn push(&self, value: T) -> Result<(), super::BadAlloc> {
        // SAFETY: an exclusive borrow for the push only; growth calls just
        // the global allocator, which never reaches this record.
        unsafe { super::vector::push(&mut *self.raw(), value) }
    }

    #[inline(always)]
    pub fn pop(&self) -> Option<T> {
        // SAFETY: an exclusive borrow of the vector for the pop only, while
        // no other reference into the contents is live (the type's
        // contract). pop runs no code: a Copy element has no destructor and
        // leaves by value, and shrinking never calls the allocator.
        unsafe { (*self.raw()).pop() }
    }

    #[inline(always)]
    pub fn truncate(&self, len: usize) {
        // SAFETY: an exclusive borrow of the vector for the truncation only,
        // while no other reference into the contents is live (the type's
        // contract). Dropping Copy elements runs no destructor, and the
        // capacity is kept, so no allocator call is made.
        unsafe { (*self.raw()).truncate(len) }
    }

    #[inline(always)]
    pub fn clear(&self) {
        // SAFETY: an exclusive borrow of the vector for the clear only,
        // while no other reference into the contents is live (the type's
        // contract). Clearing Copy elements runs no destructor and keeps the
        // capacity, so it calls no code that could reach this record.
        unsafe { (*self.raw()).clear() }
    }
}

// Growth of a Copy vector member of a re-entered record.
impl<T: Copy> StorageSlot<Vec<T>> {
    /// compat::vector::resize: the same request and failure.
    #[inline(always)]
    pub fn resize(&self, len: usize, value: T) -> Result<(), super::BadAlloc> {
        // SAFETY: an exclusive borrow for the resize only, while no other
        // reference into the contents is live (the type's contract). Copy
        // elements are filled bitwise and dropped without a destructor, and
        // growth calls just the global allocator, which never reaches the
        // record.
        unsafe { super::vector::resize(&mut *self.raw(), len, value) }
    }

    /// Ensures capacity for `len` elements using the exact same growth request
    /// as [`Self::resize`], without initializing the spare tail.
    #[inline(always)]
    pub fn reserve_len(&self, len: usize) -> Result<(), super::BadAlloc> {
        // SAFETY: an exclusive borrow for the capacity check/reallocation only,
        // while no other reference into the contents is live (the type's
        // contract); growth calls only the global allocator.
        unsafe { super::vector::reserve_len(&mut *self.raw(), len) }
    }
}

// Added by the preprocessor lane: the C++ `vector::back()` read of a member
// vector, by copy.
impl<T: Copy> StorageSlot<Vec<T>> {
    /// The last element, by copy (None for an empty vector, as Vec::last).
    #[inline(always)]
    pub fn last(&self) -> Option<T> {
        // SAFETY: a shared borrow of the vector for this read only, while no
        // other reference into the contents is live (the type's contract);
        // the element leaves by copy, so no borrow remains.
        unsafe { (*self.raw()).last().copied() }
    }
}

impl StorageSlot<Vec<u32>> {
    /// Search the integer row with the source's upper-bound order.
    #[inline(always)]
    pub fn upper_bound(&self, value: u32) -> usize {
        // SAFETY: the slot owns the vector and raw users exclude overlapping
        // references. The search uses only plain integer comparisons and
        // returns an index. It cannot re-enter or retain a borrow of the slot.
        let row = unsafe { &*self.raw() };
        super::algorithm::upper_bound(row, &value, &|value, probe| value < probe)
    }
}

impl StorageSlot<Vec<u64>> {
    /// Compare `self[base..middle]` and `self[middle..]` for exact length and
    /// word equality without lending any reference out of the slot.
    #[inline(always)]
    pub fn halves_equal(&self, base: usize, middle: usize) -> bool {
        // SAFETY: short shared read running only pure slice equality.
        let words = unsafe { &*self.raw() };
        if words.len().wrapping_sub(middle) != middle.wrapping_sub(base) {
            return false;
        }
        let Some(left) = words.get(base..middle) else {
            crate::node::index_out_of_bounds()
        };
        let Some(right) = words.get(middle..) else {
            crate::node::index_out_of_bounds()
        };
        left == right
    }

    /// Compute the FNV-style `DecltypeHash` of `&self[base..]` without lending
    /// any reference out of the slot.
    #[inline(always)]
    pub fn fnv_hash_tail(&self, base: usize) -> u64 {
        // SAFETY: short shared read running only pure integer arithmetic.
        let words = unsafe { &*self.raw() };
        let Some(tail) = words.get(base..) else {
            crate::node::index_out_of_bounds()
        };
        super::map_slots::fnv_u64_slice_hash(tail)
    }

    /// Copy `&self[base..]` directly into a monotonic `'id` arena without
    /// lending a borrow of `self` across user code.
    #[inline(always)]
    pub fn copy_tail_to_arena<'id>(
        &self,
        base: usize,
        arena: super::arena_h::MonotonicArena<'id>,
    ) -> Result<&'id [u64], super::BadAlloc> {
        // SAFETY: short shared borrow of `self`; `arena.copy_slice` only calls
        // the monotonic arena allocator and copies plain `u64` words.
        let words = unsafe { &*self.raw() };
        let Some(tail) = words.get(base..) else {
            crate::node::index_out_of_bounds()
        };
        arena.copy_slice(tail)
    }

    /// Bitwise-OR `bits` into `self[index]` in place.
    #[inline(always)]
    pub fn bitor_at(&self, index: usize, bits: u64) {
        // SAFETY: short exclusive borrow for one integer read-modify-write;
        // runs no user code.
        let words = unsafe { &mut *self.raw() };
        match words.get_mut(index) {
            Some(slot) => *slot |= bits,
            None => crate::node::index_out_of_bounds(),
        }
    }

    /// Sort `self[start..]` ascending using [`crate::sort::sort`] and return
    /// whether any two adjacent elements in that sorted tail are equal.
    #[inline(always)]
    pub fn sort_tail_has_duplicate(&self, start: usize) -> bool {
        // SAFETY: short exclusive borrow running only `crate::sort::sort` with
        // plain `u64` comparisons and an adjacent-equality scan; no user code
        // runs and no reference leaves the slot.
        let words = unsafe { &mut *self.raw() };
        let Some(tail) = words.get_mut(start..) else {
            crate::node::index_out_of_bounds()
        };
        super::sort::sort(tail, |x, y| x < y);
        tail.windows(2).any(|pair| pair.first() == pair.get(1))
    }
}

// Added by the lowering-state and sema-3 lanes alike: the C++
// `vector::data()` of a member vector, for element identities that are
// compared or offset, and for code that forms an element address.
impl<T> StorageSlot<Vec<T>> {
    /// The buffer's address. Obtaining it is safe; a dereference must
    /// exclude every reference into the contents and any growth since.
    #[inline(always)]
    pub fn as_ptr(&self) -> *const T {
        // SAFETY: a shared borrow of the vector for the read of its buffer
        // pointer only, while no other reference into the contents is live
        // (the type's contract); a raw pointer leaves, so no borrow remains.
        unsafe { (*self.raw()).as_ptr() }
    }
}

// Added by the lowering-state lane: the C++ `std::swap` of a member vector
// with a vector the caller owns (a guard's saved buffer, a scratch list).
impl<T: Copy> StorageSlot<Vec<T>> {
    #[inline(always)]
    pub fn swap(&self, other: &mut Vec<T>) {
        // SAFETY: an exclusive borrow of the member for the swap only, while
        // no other reference into the contents is live (the type's
        // contract), so `other`, a live exclusive reference, is a different
        // vector. Exchanging two vectors moves three words each and runs no
        // code.
        unsafe { core::ptr::swap(self.raw(), other) }
    }
}

/// A `#[repr(C)]` `(value, key)` pair (exact 16B layout for `(Scope*, u32)` heap items).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Keyed<V: Copy, K: Copy> {
    pub value: V,
    pub key: K,
}

impl<V: Copy> StorageSlot<Vec<Keyed<V, u32>>> {
    /// Push `(value, key)` onto the max-heap ordered by `a.key < b.key` with no user callback.
    #[inline(always)]
    pub fn push_max_heap(&self, value: V, key: u32) -> Result<(), super::BadAlloc> {
        // SAFETY: exclusive borrow ends before return; integer key comparison runs no user code.
        unsafe {
            let items = &mut *self.raw();
            super::vector::push(items, Keyed { value, key })?;
            super::heap::push_heap(items, |a, b| a.key < b.key);
        }
        Ok(())
    }

    /// Pop the largest-key item from the max-heap ordered by `a.key < b.key`.
    #[inline(always)]
    pub fn pop_max_heap(&self) -> Option<Keyed<V, u32>> {
        // SAFETY: exclusive borrow ends before return; integer key comparison runs no user code.
        unsafe {
            let items = &mut *self.raw();
            if items.is_empty() {
                return None;
            }
            super::heap::pop_heap(items, |a, b| a.key < b.key);
            items.pop()
        }
    }

    /// Peek the key of the root of the max-heap, if non-empty.
    #[inline(always)]
    pub fn top_key(&self) -> Option<u32> {
        // SAFETY: short shared read of the first element's `u32` key.
        unsafe { (*self.raw()).first().map(|item| item.key) }
    }
}

// The parser's scratch-vector observers need no copy of an element.
impl<T> StorageSlot<Vec<T>> {
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        // SAFETY: a shared read of the vector's length while no reference
        // into the contents is live (safe methods end theirs before
        // returning, raw users exclude theirs across calls); only a bool
        // leaves.
        unsafe { (*self.raw()).is_empty() }
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        // SAFETY: a shared read of the length while no reference into the
        // contents is live (the type's contract).
        unsafe { (*self.raw()).len() }
    }

    #[inline(always)]
    pub fn capacity(&self) -> usize {
        // SAFETY: a shared read of the capacity while no reference into the
        // contents is live (the type's contract); only a number leaves.
        unsafe { (*self.raw()).capacity() }
    }
}

// Added by the preprocessor lane: a field of the C++ `vector::back()` of a
// member vector, read where the code tests for an empty vector.
impl<T: Copy> StorageSlot<Vec<T>> {
    /// f of the last element (None for an empty vector). The element is
    /// copied out and the borrow ends before f runs, so f may use this slot;
    /// the result's Option is decided by the emptiness test alone.
    #[inline(always)]
    pub fn last_map<R>(&self, f: impl FnOnce(T) -> R) -> Option<R> {
        // SAFETY: a shared borrow of the vector for this copy only, while no
        // other reference into the contents is live (the type's contract).
        let element = *unsafe { (*self.raw()).last() }?;
        Some(f(element))
    }
}

// Added by the lowering receiver lane: in-place edits of a Copy vector
// member that the C++ makes through a reference into it.
impl<T: Copy> StorageSlot<Vec<T>> {
    /// `std::reverse(v.begin() + start, v.end())`; panics past the end, as
    /// slicing does.
    #[inline(always)]
    pub fn reverse_tail(&self, start: usize) {
        // SAFETY: an exclusive borrow of the vector for the reversal only,
        // while no other reference into the contents is live (the type's
        // contract). Swapping Copy elements runs no code.
        let slice = unsafe { &mut *self.raw() };
        match slice.get_mut(start..) {
            Some(tail) => tail.reverse(),
            None => crate::node::index_out_of_bounds(),
        }
    }

    /// compat::vector::reserve_one: the same request and failure.
    #[inline(always)]
    pub fn reserve_one(&self) -> Result<(), super::BadAlloc> {
        // SAFETY: an exclusive borrow for the reservation only; growth calls
        // just the global allocator, which never reaches the record.
        unsafe { super::vector::reserve_one(&mut *self.raw()) }
    }

    /// Vec::insert; panics past the end, as Vec::insert does. Growth calls
    /// the global allocator only.
    #[inline(always)]
    pub fn insert(&self, index: usize, value: T) {
        // SAFETY: an exclusive borrow for the insertion only, while no other
        // reference into the contents is live (the type's contract); Copy
        // elements are moved bitwise and the allocator never reaches the
        // record.
        unsafe { (*self.raw()).insert(index, value) }
    }
}

// Added by the lowering receiver lane: the pointer and nullness of a
// NullableOwned member, which read the owner's pointer and run no code.
impl<T> StorageSlot<super::nullable_owned::NullableOwned<T>> {
    #[inline(always)]
    pub fn is_null(&self) -> bool {
        // SAFETY: a shared read of the owner's pointer while no reference
        // into the contents is live (the type's contract); a bool leaves.
        unsafe { (*self.raw()).is_null() }
    }

    #[inline(always)]
    pub fn as_ptr(&self) -> *mut T {
        // SAFETY: a shared read of the owner's pointer while no reference
        // into the contents is live (the type's contract); a raw pointer
        // leaves, so no borrow remains.
        unsafe { (*self.raw()).as_ptr() }
    }
}

// Added by the lowering receiver lane: compat::vector::insert_copy between a
// Copy vector member and a vector or slice the caller owns.
impl<T: Copy> StorageSlot<Vec<T>> {
    /// compat::vector::insert_copy(self, values): the same request and
    /// failure. values is the caller's: no reference into the contents may
    /// be live (the type's contract), so it cannot alias them.
    #[inline(always)]
    pub fn insert_copy(&self, values: &[T]) -> Result<(), super::BadAlloc> {
        // SAFETY: an exclusive borrow for the append only; values is not
        // inside the contents (above), Copy elements are copied bitwise and
        // growth calls just the global allocator.
        unsafe { super::vector::insert_copy(&mut *self.raw(), values) }
    }

    /// compat::vector::insert_copy(out, &self[start..]): the same request
    /// and failure; panics past the end, as slicing does. out is the
    /// caller's vector, not the member (no reference into it may be live).
    #[inline(always)]
    pub fn copy_tail_to(&self, start: usize, out: &mut Vec<T>) -> Result<(), super::BadAlloc> {
        // SAFETY: a shared borrow of the member for the copy only, while no
        // other reference into it is live (the type's contract); out is a
        // different vector, and its growth calls just the global allocator.
        let slice = unsafe { &*self.raw() };
        let Some(tail) = slice.get(start..) else {
            crate::node::index_out_of_bounds()
        };
        super::vector::insert_copy(out, tail)
    }
}

// Added by the lowering receiver lane: compat::vector::assign_copy of a Copy
// vector member's tail into a vector the caller owns.
impl<T: Copy> StorageSlot<Vec<T>> {
    /// compat::vector::assign_copy(out, &self[start..]): the same request
    /// and failure; panics past the end, as slicing does. out is the
    /// caller's vector, not the member (no reference into it may be live).
    #[inline(always)]
    pub fn assign_tail_to(&self, start: usize, out: &mut Vec<T>) -> Result<(), super::BadAlloc> {
        // SAFETY: a shared borrow of the member for the copy only, while no
        // other reference into it is live (the type's contract); out is a
        // different vector, and its growth calls just the global allocator.
        let slice = unsafe { &*self.raw() };
        let Some(tail) = slice.get(start..) else {
            crate::node::index_out_of_bounds()
        };
        super::vector::assign_copy(out, tail)
    }
}

// Added by the lower-recv lane: an element of a fixed-size array member,
// read and stored by copy as on a member vector.
impl<T: Copy, const N: usize> StorageSlot<[T; N]> {
    /// The element at index, by copy; panics past the end, as indexing does.
    #[inline(always)]
    pub fn at(&self, index: usize) -> T {
        let cells: &Cell<[T]> = &self.0;
        match cells.as_slice_of_cells().get(index) {
            Some(cell) => cell.get(),
            None => crate::node::index_out_of_bounds(),
        }
    }

    /// Stores value at index; panics past the end, as indexing does.
    #[inline(always)]
    pub fn set_at(&self, index: usize, value: T) {
        let cells: &Cell<[T]> = &self.0;
        match cells.as_slice_of_cells().get(index) {
            Some(cell) => cell.set(value),
            None => crate::node::index_out_of_bounds(),
        }
    }
}

impl<T> StorageSlot<Vec<T>> {
    /// The buffer's address, for element writes in place. Obtaining it is
    /// safe; a dereference must exclude every reference into the contents
    /// and any growth since.
    #[inline(always)]
    pub fn as_mut_ptr(&self) -> *mut T {
        // SAFETY: an exclusive borrow of the vector for the read of its buffer
        // pointer only, while no other reference into the contents is live
        // (the type's contract); a raw pointer leaves, so no borrow remains.
        unsafe { (*self.raw()).as_mut_ptr() }
    }
}

// Added by the namelookup lane: the members of NameLookup (sema/lookup_h.rs)
// that the C++ changes through a reference: bit vectors, a vector assigned a
// fill, the exchange of two member vectors, a reservation and a push of a
// vector whose elements are not Copy (moved bitwise, as every growth moves
// them), and a priority queue's push. The push and the queue's push keep
// the element's address and the buffer they wrote in hand, as the optimizer
// did when the record's members were borrowed under &mut.
impl StorageSlot<super::bit_vector::BitVector> {
    #[inline(always)]
    pub fn len(&self) -> usize {
        // SAFETY: a shared read of the length while no reference into the
        // contents is live (the type's contract); only a number leaves.
        unsafe { (*self.raw()).len() }
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        // SAFETY: as len: a shared read while no reference into the contents
        // is live; only a bool leaves.
        unsafe { (*self.raw()).len() == 0 }
    }

    /// The bit at index; panics past the end, as BitVector::get does.
    #[inline(always)]
    pub fn get_bit(&self, index: usize) -> bool {
        // SAFETY: a shared borrow of the bits for this read only, while no
        // other reference into the contents is live (the type's contract);
        // BitVector::get runs no other code, and a bool leaves.
        unsafe { (*self.raw()).get(index) }
    }

    /// Stores the bit at index; panics past the end, as BitVector::set does.
    #[inline(always)]
    pub fn set_bit(&self, index: usize, value: bool) {
        // SAFETY: an exclusive borrow for this store only, while no other
        // reference into the contents is live (the type's contract);
        // BitVector::set writes one word and runs no other code.
        unsafe { (*self.raw()).set(index, value) }
    }

    /// BitVector::resize: the same request and failure.
    #[inline(always)]
    pub fn resize(&self, size: usize, value: bool) -> Result<(), super::byte_string::StringError> {
        // SAFETY: an exclusive borrow for the resize only, while no other
        // reference into the contents is live (the type's contract). Growth
        // calls just the global allocator, and the length error builds its
        // message with it; neither reaches the record.
        unsafe { (*self.raw()).resize(size, value) }
    }
}

impl<T: Copy> StorageSlot<Vec<T>> {
    /// compat::vector::assign(count, value): the same request and failure.
    #[inline(always)]
    pub fn assign(&self, count: usize, value: T) -> Result<(), super::BadAlloc> {
        // SAFETY: an exclusive borrow for the assignment only, while no other
        // reference into the contents is live (the type's contract). Copy
        // elements are filled bitwise and dropped without a destructor, and
        // growth calls just the global allocator.
        unsafe { super::vector::assign(&mut *self.raw(), count, value) }
    }

    /// compat::vector::push, then compat::heap::push_heap over the whole
    /// vector (C++ push_back then std::push_heap): the same request and
    /// failure, and no sift when the push fails.
    ///
    /// # Safety
    /// less runs while this method's exclusive borrow of the vector is
    /// live, so it must not reach this slot, by itself or through a callee.
    #[inline(always)]
    pub unsafe fn push_heap(
        &self,
        value: T,
        less: impl FnMut(T, T) -> bool,
    ) -> Result<(), super::BadAlloc> {
        // SAFETY: an exclusive borrow for the push and the sift only, while
        // no other reference into the contents is live (the type's contract)
        // and less, the only code the sift calls, does not reach the slot
        // (the caller's). Copy elements move bitwise, and growth calls just
        // the global allocator, which never reaches the record.
        unsafe { push_heap_in(&mut *self.raw(), value, less) }
    }
}

// compat::vector::push's growth and stores, then the sift over the buffer
// address and length already in hand, so neither is read again after an
// element store; the length is published after the sift, which sees only
// the slice. The effects and their final state are push_back's and
// push_heap's.
#[inline(always)]
fn push_heap_in<T: Copy>(
    values: &mut Vec<T>,
    value: T,
    less: impl FnMut(T, T) -> bool,
) -> Result<(), super::BadAlloc> {
    super::vector::reserve_one(values)?;
    let len = values.len();
    let base = values.as_mut_ptr();
    // SAFETY: reserve_one left capacity for len + 1 elements at base, so the
    // write at len stays inside the allocation, and the slice covers the len
    // initialized elements and the one just written. The vector is borrowed
    // exclusively and is not otherwise used while the slice is live, and
    // set_len then counts exactly the initialized elements.
    unsafe {
        base.add(len).write(value);
        super::heap::push_heap(std::slice::from_raw_parts_mut(base, len + 1), less);
        values.set_len(len + 1);
    }
    Ok(())
}

impl<T> StorageSlot<Vec<T>> {
    /// compat::vector::reserve_move: the same request and failure.
    #[inline(always)]
    pub fn reserve_move(&self, capacity: usize) -> Result<(), super::BadAlloc> {
        // SAFETY: an exclusive borrow for the reservation only, while no other
        // reference into the contents is live (the type's contract). Growth
        // moves the elements bitwise (no Clone, no destructor) and calls just
        // the global allocator, which never reaches the record.
        unsafe { super::vector::reserve_move(&mut *self.raw(), capacity) }
    }

    /// compat::vector::push, returning the new last element's address (C++
    /// push_back then &back()): the same request and failure. T must have
    /// no drop glue (checked at compile time): a refused growth drops the
    /// value inside this method's borrow, so a destructor would run there.
    #[inline(always)]
    pub fn push_address(&self, value: T) -> Result<*mut T, super::BadAlloc> {
        const {
            assert!(
                !std::mem::needs_drop::<T>(),
                "StorageSlot<Vec<T>>::push_address needs a T without drop glue"
            )
        };
        // SAFETY: an exclusive borrow for the push only, while no other
        // reference into the contents is live (the type's contract). No code
        // of T runs inside it: the value and, on growth, the elements move
        // bitwise (no Clone), and T has no drop glue (asserted above at
        // compile time), so dropping the value when growth fails runs
        // nothing. Growth calls just the global allocator, which never
        // reaches the record. Only an address leaves.
        unsafe { push_address_in(&mut *self.raw(), value) }
    }

    /// compat::vector::push for any non-Drop `T` (such as `DraftVal<'a, U>`).
    #[inline(always)]
    pub fn push_non_drop(&self, value: T) -> Result<(), super::BadAlloc> {
        const {
            assert!(
                !std::mem::needs_drop::<T>(),
                "StorageSlot<Vec<T>>::push_non_drop needs a T without drop glue"
            )
        };
        // SAFETY: an exclusive borrow for the push only, while no other
        // reference into the contents is live (the type's contract). `T` has
        // no drop glue (asserted above at compile time), so refused growth
        // runs no user code.
        unsafe { super::vector::push(&mut *self.raw(), value) }
    }
}

impl<'a, T> StorageSlot<Vec<super::node::DraftVal<'a, T>>> {
    /// The `Copy` draft at `index`, by copy, preserving the `'a` brand.
    ///
    /// Only a `Copy` record: a member-wise copy runs user code, which must not
    /// run while the slot lends an element (see [`Self::visit_draft_at`]).
    /// ```compile_fail,E0277
    /// use urc_memory::{node::DraftVal, storage_slot::StorageSlot};
    /// use std::{cell::Cell, mem::ManuallyDrop};
    /// struct Owner { bytes: ManuallyDrop<Cell<Vec<u8>>> }
    /// let slot: StorageSlot<Vec<DraftVal<'_, Owner>>> = StorageSlot::new(Vec::new());
    /// let _ = slot.copy_at(0);
    /// ```
    #[inline(always)]
    pub fn copy_at(&self, index: usize) -> super::node::DraftVal<'a, T>
    where
        T: Copy,
    {
        // SAFETY: shared borrow for the indexed read only, while no exclusive
        // borrow of the Vec is live (StorageSlot's contract); a `Copy` value
        // leaves by a copy that runs no user code.
        let slice = unsafe { &*self.raw() };
        match slice.get(index) {
            Some(value) => super::node::DraftVal::from_copy(**value),
            None => crate::node::index_out_of_bounds(),
        }
    }

    /// Run `f` on the draft at `index` with no borrow of the slot live: the
    /// draft is taken out (leaving [`DraftVal::zeroed`](super::node::DraftVal::zeroed)
    /// in its place) for the call and put back after it, at `index` if the
    /// vector still reaches it. For a record that is not `Copy`, whose reads
    /// run user code (the projections of a `DraftCopy` or a link copy). The
    /// slot owns the draft, so `f` gets it by unique reference, which the
    /// draft-copying routes need.
    #[inline(always)]
    pub fn visit_draft_at<R>(
        &self,
        index: usize,
        f: impl FnOnce(&mut super::node::DraftVal<'a, T>) -> R,
    ) -> R
    where
        T: super::zeroed::Zeroed,
    {
        const {
            assert!(
                !std::mem::needs_drop::<T>(),
                "StorageSlot<Vec<DraftVal<T>>>::visit_draft_at needs a T without drop glue"
            );
        }
        // SAFETY: short exclusive borrow for the swap only; `DraftVal::zeroed`
        // is constant initialization, so no user code runs while it is live.
        let mut taken = match unsafe { &mut *self.raw() }.get_mut(index) {
            Some(slot) => std::mem::replace(slot, super::node::DraftVal::zeroed()),
            None => crate::node::index_out_of_bounds(),
        };
        let out = f(&mut taken);
        // SAFETY: as above; overwriting a `T` without drop glue runs no user code.
        if let Some(slot) = unsafe { &mut *self.raw() }.get_mut(index) {
            *slot = taken;
        }
        out
    }

    /// Replace the non-Drop `DraftVal<'a, T>` at `index`.
    #[inline(always)]
    pub fn set_draft_at(&self, index: usize, value: super::node::DraftVal<'a, T>) {
        const {
            assert!(
                !std::mem::needs_drop::<T>(),
                "StorageSlot<Vec<DraftVal<T>>>::set_draft_at needs a T without drop glue"
            );
        }
        // SAFETY: short exclusive borrow; `T` has no drop glue so overwriting
        // the prior element runs no user code.
        let slice = unsafe { &mut *self.raw() };
        match slice.get_mut(index) {
            Some(slot) => *slot = value,
            None => crate::node::index_out_of_bounds(),
        }
    }

    /// Copy the `Copy` draft at `index` out, run `f` outside any borrow of
    /// `self`, and store the updated draft back at `index`.
    #[inline(always)]
    pub fn update_draft_at<R>(
        &self,
        index: usize,
        f: impl FnOnce(&mut super::node::DraftVal<'a, T>) -> R,
    ) -> R
    where
        T: Copy,
    {
        let mut draft = self.copy_at(index);
        let out = f(&mut draft);
        self.set_draft_at(index, draft);
        out
    }

    /// Clear all non-Drop draft elements without releasing capacity.
    #[inline(always)]
    pub fn clear_drafts(&self) {
        const {
            assert!(
                !std::mem::needs_drop::<T>(),
                "StorageSlot<Vec<DraftVal<T>>>::clear_drafts needs a T without drop glue"
            );
        }
        // SAFETY: short exclusive borrow; `T` has no drop glue so clearing
        // runs no user code and makes no allocator call.
        unsafe { (*self.raw()).clear() }
    }

    /// Truncate non-Drop draft elements to `len` without releasing capacity.
    #[inline(always)]
    pub fn truncate_drafts(&self, len: usize) {
        const {
            assert!(
                !std::mem::needs_drop::<T>(),
                "StorageSlot<Vec<DraftVal<T>>>::truncate_drafts needs a T without drop glue"
            );
        }
        // SAFETY: short exclusive borrow; `T` has no drop glue so truncating
        // runs no user code.
        unsafe { (*self.raw()).truncate(len) }
    }

    /// Resize non-Drop draft elements to `count` using C++ range-rule growth
    /// and [`DraftVal::zeroed`] for new entries.
    #[inline(always)]
    pub fn resize_drafts_zeroed(&self, count: usize) -> Result<(), super::BadAlloc>
    where
        T: super::zeroed::Zeroed,
    {
        const {
            assert!(
                !std::mem::needs_drop::<T>(),
                "StorageSlot<Vec<DraftVal<T>>>::resize_drafts_zeroed needs a T without drop glue"
            );
        }
        // SAFETY: short exclusive borrow; `T` has no drop glue and
        // `DraftVal::zeroed` is pure constant initialization, so only the
        // global allocator runs on growth.
        unsafe {
            super::vector::resize_with_non_drop(
                &mut *self.raw(),
                count,
                super::node::DraftVal::zeroed,
            )
        }
    }
}

impl<'id, T: Copy + 'id> StorageSlot<Vec<super::node::DraftVal<'id, T>>> {
    /// Copy all transparent [`DraftVal<'id, T>`] elements of a `Copy` record
    /// directly into `arena` as an [`ArenaSlice<'id, T>`] with exact
    /// `max(1, len)` allocation.
    ///
    /// ```compile_fail,E0599
    /// use urc_memory::arena_h::MonotonicArenaStorage;
    /// use urc_memory::{node::DraftVal, storage_slot::StorageSlot};
    /// use std::{cell::Cell, mem::ManuallyDrop};
    /// struct Owner { bytes: ManuallyDrop<Cell<Vec<u8>>> }
    /// let mut storage = MonotonicArenaStorage::new();
    /// let arena = storage.monotonic();
    /// let slot: StorageSlot<Vec<DraftVal<'_, Owner>>> = StorageSlot::new(Vec::new());
    /// let _ = slot.copy_drafts_to_arena(arena);
    /// ```
    #[inline(always)]
    pub fn copy_drafts_to_arena(
        &self,
        arena: super::arena_h::MonotonicArena<'id>,
    ) -> Result<super::arena_slice::ArenaSlice<'id, T>, super::BadAlloc> {
        // SAFETY: short shared borrow of `self`; `copy_records` only calls the
        // monotonic arena allocator and copies transparent `DraftVal<'id, T>`
        // elements bitwise.
        let items = unsafe { &*self.raw() };
        let len = u32::try_from(items.len()).map_err(|_| super::BadAlloc)?;
        // SAFETY: `DraftVal<'id, T>` is `#[repr(transparent)]` over `T`, a byte
        // copy of a `Copy` `T` is an independent `T`, and `items` is disjoint
        // from the fresh arena slot.
        let dst = unsafe { arena.copy_records(items.as_ptr().cast::<T>(), items.len())? };
        // SAFETY: `dst` addresses `len` initialized immutable `'id` elements in
        // `arena` (and is non-null aligned even when `len == 0`).
        Ok(unsafe { super::arena_slice::ArenaSlice::from_raw_parts(dst, len) })
    }
}

// compat::vector::push's growth and stores (its put_back), keeping the
// element's address from the store, before the length store. Its one caller,
// push_address, holds the slot's exclusive borrow across this call and has
// asserted that T has no drop glue, so the drop of value on a refused growth
// (the `?`) runs no code.
#[inline(always)]
fn push_address_in<T>(values: &mut Vec<T>, value: T) -> Result<*mut T, super::BadAlloc> {
    super::vector::reserve_one(values)?;
    let len = values.len();
    let address: *mut T = match values.spare_capacity_mut().first_mut() {
        Some(slot) => slot.write(value),
        None => crate::node::index_out_of_bounds(),
    };
    // SAFETY: the element at len, inside the capacity reserve_one left, was
    // just written.
    unsafe { values.set_len(len + 1) };
    Ok(address)
}

// Only for vectors of Copy elements: an exchange is a write to the whole
// contents of both slots, so it must not run while safe code holds a
// reference into either. A Vec of Copy elements is never such a target: its
// safe methods lend no reference into it.
impl<T: Copy> StorageSlot<Vec<T>> {
    /// Exchanges the contents of two vector slots (std::swap of two
    /// members).
    #[inline(always)]
    pub fn swap_with(&self, other: &StorageSlot<Vec<T>>) {
        // SAFETY: both slots are live and aligned with no active borrows into
        // their Vec headers (StorageSlot's contract). `ptr::swap` is sound even
        // when `self` and `other` alias (`self == other`), moves only the three
        // header words with zero branch overhead, and runs no user code.
        unsafe { std::ptr::swap(self.raw(), other.raw()) }
    }

    /// compat::vector::reserve: exact growth to `capacity` when it exceeds
    /// the current capacity.
    #[inline(always)]
    pub fn reserve(&self, capacity: usize) -> Result<(), super::BadAlloc> {
        self.reserve_move(capacity)
    }

    /// Copy element `index` out, run `f` on the copy outside any borrow of
    /// `self`, and store the updated copy back at `index`.
    #[inline(always)]
    pub fn update_at<R>(&self, index: usize, f: impl FnOnce(&mut T) -> R) -> R {
        let mut value = self.at(index);
        let out = f(&mut value);
        self.set_at(index, value);
        out
    }

    /// compat::vector::assign_copy: overwrite from `source` with exact C++ growth.
    #[inline(always)]
    pub fn assign_copy(&self, source: &[T]) -> Result<(), super::BadAlloc> {
        // SAFETY: short exclusive borrow running only global allocator and bitwise copy.
        unsafe { super::vector::assign_copy(&mut *self.raw(), source) }
    }

    /// Copy the full vector contents into a monotonic `'id` arena (`Arena::copy_array`).
    #[inline(always)]
    pub fn copy_to_arena<'id>(
        &self,
        arena: super::arena_h::MonotonicArena<'id>,
    ) -> Result<&'id [T], super::BadAlloc> {
        // SAFETY: short shared borrow; `arena.copy_slice` calls only the
        // monotonic arena allocator and copies `T: Copy` elements bitwise.
        let items = unsafe { &*self.raw() };
        arena.copy_slice(items)
    }

    /// Copy `&self[start..end]` into a monotonic `'id` arena (`Arena::copy_array`).
    #[inline(always)]
    pub fn copy_range_to_arena<'id>(
        &self,
        start: usize,
        end: usize,
        arena: super::arena_h::MonotonicArena<'id>,
    ) -> Result<&'id [T], super::BadAlloc> {
        // SAFETY: short shared borrow; `arena.copy_slice` calls only the
        // monotonic arena allocator and copies `T: Copy` elements bitwise.
        let items = unsafe { &*self.raw() };
        let Some(range) = items.get(start..end) else {
            crate::node::index_out_of_bounds()
        };
        arena.copy_slice(range)
    }

    /// Remove and return the element at `index`, shifting later elements left;
    /// panics via `index_out_of_bounds` if `index >= self.len()`.
    #[inline(always)]
    pub fn remove(&self, index: usize) -> T {
        // SAFETY: short exclusive borrow; `T: Copy` moves elements bitwise with
        // no drop glue and no allocator call.
        let vec = unsafe { &mut *self.raw() };
        if index >= vec.len() {
            crate::node::index_out_of_bounds();
        }
        vec.remove(index)
    }

    /// Rotate `&mut self[start..]` left by `k` positions; panics via
    /// `index_out_of_bounds` if `start > self.len()` or `k > self.len() - start`.
    #[inline(always)]
    pub fn rotate_left_tail(&self, start: usize, k: usize) {
        // SAFETY: short exclusive borrow; rotating `T: Copy` moves elements
        // bitwise and runs no user code.
        let slice = unsafe { &mut *self.raw() };
        let Some(tail) = slice.get_mut(start..) else {
            crate::node::index_out_of_bounds()
        };
        if k > tail.len() {
            crate::node::index_out_of_bounds();
        }
        tail.rotate_left(k);
    }

    /// Rotate `&mut self[start..]` right by `k` positions; panics via
    /// `index_out_of_bounds` if `start > self.len()` or `k > self.len() - start`.
    #[inline(always)]
    pub fn rotate_right_tail(&self, start: usize, k: usize) {
        // SAFETY: short exclusive borrow; rotating `T: Copy` moves elements
        // bitwise and runs no user code.
        let slice = unsafe { &mut *self.raw() };
        let Some(tail) = slice.get_mut(start..) else {
            crate::node::index_out_of_bounds()
        };
        if k > tail.len() {
            crate::node::index_out_of_bounds();
        }
        tail.rotate_right(k);
    }

    /// Append `&self[start..end]` to `out` via `compat::vector::insert_copy`;
    /// panics via `index_out_of_bounds` if `start..end` is out of range.
    #[inline(always)]
    pub fn copy_range_to(
        &self,
        start: usize,
        end: usize,
        out: &mut Vec<T>,
    ) -> Result<(), super::BadAlloc> {
        // SAFETY: short shared borrow of `self`; `out` is a distinct caller
        // vector and its growth calls only the global allocator.
        let slice = unsafe { &*self.raw() };
        let Some(range) = slice.get(start..end) else {
            crate::node::index_out_of_bounds()
        };
        super::vector::insert_copy(out, range)
    }

    /// Compare the elements of `self` against `other` without holding a borrow
    /// of `self` across `T::eq`.
    #[inline(always)]
    pub fn equal_to_slice(&self, other: &[T]) -> bool
    where
        T: PartialEq,
    {
        if self.len() != other.len() {
            return false;
        }
        for (i, rhs) in other.iter().enumerate() {
            if self.at(i) != *rhs {
                return false;
            }
        }
        true
    }
}

impl<'id, T: 'id> StorageSlot<Vec<super::arena_h::ArenaNode<'id, T>>> {
    /// Copy all stationary `ArenaNode<'id, T>` elements into `arena` as
    /// `&'id [&'id T]` (exact `Arena::copy_array` allocation).
    #[inline(always)]
    pub fn copy_refs_to_arena(
        &self,
        arena: super::arena_h::MonotonicArena<'id>,
    ) -> Result<&'id [&'id T], super::BadAlloc> {
        // SAFETY: short shared borrow; `copy_node_ref_slice` calls only the
        // monotonic arena allocator and copies node addresses bitwise.
        let items = unsafe { &*self.raw() };
        arena.copy_node_ref_slice(items)
    }
}

impl<T: Copy> StorageSlot<Vec<Vec<T>>> {
    /// Append an empty inner `Vec<T>` using C++ single-rule growth.
    #[inline(always)]
    pub fn push_empty_vec(&self) -> Result<(), super::BadAlloc> {
        // SAFETY: short exclusive borrow; `Vec::new()` owns no heap buffer, so
        // growth failure drops it without touching any allocator or user code.
        unsafe { super::vector::push(&mut *self.raw(), Vec::new()) }
    }

    /// Resize the outer vector to `count` using default empty `Vec<T>`s (C++
    /// range-rule growth).
    #[inline(always)]
    pub fn resize_empty_vecs(&self, count: usize) -> Result<(), super::BadAlloc> {
        // SAFETY: short exclusive borrow; `Vec<T>::default()` allocates nothing,
        // and dropping `Vec<T>` (`T: Copy`) calls only the global deallocator.
        unsafe { super::vector::resize_default(&mut *self.raw(), count) }
    }

    /// Clear all inner vectors (dropping only `Vec<T>` buffers of `T: Copy`).
    #[inline(always)]
    pub fn clear_vecs(&self) {
        // SAFETY: short exclusive borrow; dropping `Vec<T>` (`T: Copy`) runs no user code.
        unsafe { (*self.raw()).clear() }
    }

    /// Truncate the outer vector to `len` (dropping excess `Vec<T>` buffers of `T: Copy`).
    #[inline(always)]
    pub fn truncate_vecs(&self, len: usize) {
        // SAFETY: short exclusive borrow; dropping `Vec<T>` (`T: Copy`) calls
        // only the global deallocator and runs no user code.
        unsafe { (*self.raw()).truncate(len) }
    }

    /// Pop the last inner vector, if any.
    #[inline(always)]
    pub fn pop_vec(&self) -> Option<Vec<T>> {
        // SAFETY: short exclusive borrow; moving a `Vec<T>` header out runs no user code.
        unsafe { (*self.raw()).pop() }
    }

    #[inline(always)]
    pub fn inner_truncate(&self, outer: usize, len: usize) {
        // SAFETY: short exclusive borrow; truncating `T: Copy` runs no code.
        let vecs = unsafe { &mut *self.raw() };
        match vecs.get_mut(outer) {
            Some(row) => row.truncate(len),
            None => crate::node::index_out_of_bounds(),
        }
    }

    #[inline(always)]
    pub fn inner_pop(&self, outer: usize) -> Option<T> {
        // SAFETY: short exclusive borrow; popping `T: Copy` runs no drop glue.
        let vecs = unsafe { &mut *self.raw() };
        match vecs.get_mut(outer) {
            Some(row) => row.pop(),
            None => crate::node::index_out_of_bounds(),
        }
    }

    #[inline(always)]
    pub fn inner_last(&self, outer: usize) -> Option<T> {
        // SAFETY: short shared borrow; `T: Copy` leaves by value.
        let vecs = unsafe { &*self.raw() };
        match vecs.get(outer) {
            Some(row) => row.last().copied(),
            None => crate::node::index_out_of_bounds(),
        }
    }

    #[inline(always)]
    pub fn inner_len(&self, outer: usize) -> usize {
        // SAFETY: short shared borrow reading only an inner vector's length.
        let vecs = unsafe { &*self.raw() };
        match vecs.get(outer) {
            Some(inner) => inner.len(),
            None => crate::node::index_out_of_bounds(),
        }
    }

    #[inline(always)]
    pub fn inner_is_empty(&self, outer: usize) -> bool {
        // SAFETY: short shared borrow reading only an inner vector's emptiness.
        let vecs = unsafe { &*self.raw() };
        match vecs.get(outer) {
            Some(inner) => inner.is_empty(),
            None => crate::node::index_out_of_bounds(),
        }
    }

    #[inline(always)]
    pub fn inner_at(&self, outer: usize, inner: usize) -> T {
        // SAFETY: short shared borrow; `T: Copy` leaves by value.
        let vecs = unsafe { &*self.raw() };
        let Some(row) = vecs.get(outer) else {
            crate::node::index_out_of_bounds()
        };
        match row.get(inner) {
            Some(&value) => value,
            None => crate::node::index_out_of_bounds(),
        }
    }

    #[inline(always)]
    pub fn inner_set_at(&self, outer: usize, inner: usize, value: T) {
        // SAFETY: short exclusive borrow; overwriting `T: Copy` runs no drop glue.
        let vecs = unsafe { &mut *self.raw() };
        let Some(row) = vecs.get_mut(outer) else {
            crate::node::index_out_of_bounds()
        };
        match row.get_mut(inner) {
            Some(slot) => *slot = value,
            None => crate::node::index_out_of_bounds(),
        }
    }

    #[inline(always)]
    pub fn inner_push(&self, outer: usize, value: T) -> Result<(), super::BadAlloc> {
        // SAFETY: short exclusive borrow; growth calls only the global allocator.
        let vecs = unsafe { &mut *self.raw() };
        let Some(row) = vecs.get_mut(outer) else {
            crate::node::index_out_of_bounds()
        };
        super::vector::push(row, value)
    }

    #[inline(always)]
    pub fn inner_resize(&self, outer: usize, len: usize, value: T) -> Result<(), super::BadAlloc> {
        // SAFETY: short exclusive borrow; `T: Copy` resize calls only the global allocator.
        let vecs = unsafe { &mut *self.raw() };
        let Some(row) = vecs.get_mut(outer) else {
            crate::node::index_out_of_bounds()
        };
        super::vector::resize(row, len, value)
    }

    #[inline(always)]
    pub fn inner_clear(&self, outer: usize) {
        // SAFETY: short exclusive borrow; clearing `T: Copy` runs no code.
        let vecs = unsafe { &mut *self.raw() };
        match vecs.get_mut(outer) {
            Some(row) => row.clear(),
            None => crate::node::index_out_of_bounds(),
        }
    }

    #[inline(always)]
    pub fn inner_assign_copy(&self, outer: usize, source: &[T]) -> Result<(), super::BadAlloc> {
        // SAFETY: short exclusive borrow running only global allocator and bitwise copy.
        let vecs = unsafe { &mut *self.raw() };
        let Some(row) = vecs.get_mut(outer) else {
            crate::node::index_out_of_bounds()
        };
        super::vector::assign_copy(row, source)
    }

    #[inline(always)]
    pub fn inner_insert_copy(&self, outer: usize, added: &[T]) -> Result<(), super::BadAlloc> {
        // SAFETY: short exclusive borrow running only global allocator and bitwise copy.
        let vecs = unsafe { &mut *self.raw() };
        let Some(row) = vecs.get_mut(outer) else {
            crate::node::index_out_of_bounds()
        };
        super::vector::insert_copy(row, added)
    }

    #[inline(always)]
    pub fn inner_assign_to(&self, outer: usize, dst: &mut Vec<T>) -> Result<(), super::BadAlloc> {
        // SAFETY: short shared borrow of `self`; `dst` is a disjoint caller `&mut Vec<T>`.
        let vecs = unsafe { &*self.raw() };
        let Some(row) = vecs.get(outer) else {
            crate::node::index_out_of_bounds()
        };
        super::vector::assign_copy(dst, row)
    }

    #[inline(always)]
    pub fn inner_insert_to(&self, outer: usize, dst: &mut Vec<T>) -> Result<(), super::BadAlloc> {
        // SAFETY: short shared borrow of `self`; `dst` is a disjoint caller `&mut Vec<T>`.
        let vecs = unsafe { &*self.raw() };
        let Some(row) = vecs.get(outer) else {
            crate::node::index_out_of_bounds()
        };
        super::vector::insert_copy(dst, row)
    }

    #[inline(always)]
    pub fn inner_copy_to_arena<'id>(
        &self,
        outer: usize,
        arena: super::arena_h::MonotonicArena<'id>,
    ) -> Result<&'id [T], super::BadAlloc> {
        // SAFETY: short shared borrow; `arena.copy_slice` calls only the
        // monotonic arena allocator and copies `T: Copy` elements bitwise.
        let vecs = unsafe { &*self.raw() };
        let Some(items) = vecs.get(outer) else {
            crate::node::index_out_of_bounds()
        };
        arena.copy_slice(items)
    }
}

/// 48-byte `#[repr(C)]` pair of `Vec<T>`s dropping `first` before `second`
/// (exact C++ `ClassDeductionSet` layout and destruction order).
#[repr(C)]
pub struct VecPair<T> {
    pub first: Vec<T>,
    pub second: Vec<T>,
}

impl<T> VecPair<T> {
    #[inline(always)]
    pub const fn new() -> Self {
        Self {
            first: Vec::new(),
            second: Vec::new(),
        }
    }
}

impl<T> Default for VecPair<T> {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

const _: () = assert!(
    std::mem::size_of::<VecPair<*mut u8>>() == 6 * size_of::<usize>()
        && std::mem::align_of::<VecPair<*mut u8>>() == size_of::<usize>()
);

impl<T: Copy> StorageSlot<Vec<VecPair<T>>> {
    /// Append an empty [`VecPair<T>`] using C++ single-rule growth.
    #[inline(always)]
    pub fn push_empty_pair(&self) -> Result<(), super::BadAlloc> {
        // SAFETY: short exclusive borrow; empty `VecPair::new()` owns no heap
        // storage so a failed growth drops it with zero allocator or user calls.
        unsafe { super::vector::push(&mut *self.raw(), VecPair::new()) }
    }

    #[inline(always)]
    pub fn first_len(&self, outer: usize) -> usize {
        // SAFETY: short shared borrow reading only `first.len()`.
        let pairs = unsafe { &*self.raw() };
        match pairs.get(outer) {
            Some(pair) => pair.first.len(),
            None => crate::node::index_out_of_bounds(),
        }
    }

    #[inline(always)]
    pub fn first_is_empty(&self, outer: usize) -> bool {
        // SAFETY: short shared borrow reading only `first.is_empty()`.
        let pairs = unsafe { &*self.raw() };
        match pairs.get(outer) {
            Some(pair) => pair.first.is_empty(),
            None => crate::node::index_out_of_bounds(),
        }
    }

    #[inline(always)]
    pub fn first_at(&self, outer: usize, inner: usize) -> T {
        // SAFETY: short shared borrow; `T: Copy` leaves by value.
        let pairs = unsafe { &*self.raw() };
        let Some(pair) = pairs.get(outer) else {
            crate::node::index_out_of_bounds()
        };
        match pair.first.get(inner) {
            Some(&value) => value,
            None => crate::node::index_out_of_bounds(),
        }
    }

    #[inline(always)]
    pub fn first_push(&self, outer: usize, value: T) -> Result<(), super::BadAlloc> {
        // SAFETY: short exclusive borrow; growth calls only the global allocator.
        let pairs = unsafe { &mut *self.raw() };
        let Some(pair) = pairs.get_mut(outer) else {
            crate::node::index_out_of_bounds()
        };
        super::vector::push(&mut pair.first, value)
    }

    #[inline(always)]
    pub fn first_assign_to(&self, outer: usize, dst: &mut Vec<T>) -> Result<(), super::BadAlloc> {
        // SAFETY: short shared borrow of `self`; `dst` is a disjoint caller `&mut Vec<T>`.
        let pairs = unsafe { &*self.raw() };
        let Some(pair) = pairs.get(outer) else {
            crate::node::index_out_of_bounds()
        };
        super::vector::assign_copy(dst, &pair.first)
    }

    #[inline(always)]
    pub fn first_insert_to(&self, outer: usize, dst: &mut Vec<T>) -> Result<(), super::BadAlloc> {
        // SAFETY: short shared borrow of `self`; `dst` is a disjoint caller `&mut Vec<T>`.
        let pairs = unsafe { &*self.raw() };
        let Some(pair) = pairs.get(outer) else {
            crate::node::index_out_of_bounds()
        };
        super::vector::insert_copy(dst, &pair.first)
    }

    #[inline(always)]
    pub fn second_len(&self, outer: usize) -> usize {
        // SAFETY: short shared borrow reading only `second.len()`.
        let pairs = unsafe { &*self.raw() };
        match pairs.get(outer) {
            Some(pair) => pair.second.len(),
            None => crate::node::index_out_of_bounds(),
        }
    }

    #[inline(always)]
    pub fn second_is_empty(&self, outer: usize) -> bool {
        // SAFETY: short shared borrow reading only `second.is_empty()`.
        let pairs = unsafe { &*self.raw() };
        match pairs.get(outer) {
            Some(pair) => pair.second.is_empty(),
            None => crate::node::index_out_of_bounds(),
        }
    }

    #[inline(always)]
    pub fn second_at(&self, outer: usize, inner: usize) -> T {
        // SAFETY: short shared borrow; `T: Copy` leaves by value.
        let pairs = unsafe { &*self.raw() };
        let Some(pair) = pairs.get(outer) else {
            crate::node::index_out_of_bounds()
        };
        match pair.second.get(inner) {
            Some(&value) => value,
            None => crate::node::index_out_of_bounds(),
        }
    }

    #[inline(always)]
    pub fn second_push(&self, outer: usize, value: T) -> Result<(), super::BadAlloc> {
        // SAFETY: short exclusive borrow; growth calls only the global allocator.
        let pairs = unsafe { &mut *self.raw() };
        let Some(pair) = pairs.get_mut(outer) else {
            crate::node::index_out_of_bounds()
        };
        super::vector::push(&mut pair.second, value)
    }

    #[inline(always)]
    pub fn second_assign_to(&self, outer: usize, dst: &mut Vec<T>) -> Result<(), super::BadAlloc> {
        // SAFETY: short shared borrow of `self`; `dst` is a disjoint caller `&mut Vec<T>`.
        let pairs = unsafe { &*self.raw() };
        let Some(pair) = pairs.get(outer) else {
            crate::node::index_out_of_bounds()
        };
        super::vector::assign_copy(dst, &pair.second)
    }

    #[inline(always)]
    pub fn second_insert_to(&self, outer: usize, dst: &mut Vec<T>) -> Result<(), super::BadAlloc> {
        // SAFETY: short shared borrow of `self`; `dst` is a disjoint caller `&mut Vec<T>`.
        let pairs = unsafe { &*self.raw() };
        let Some(pair) = pairs.get(outer) else {
            crate::node::index_out_of_bounds()
        };
        super::vector::insert_copy(dst, &pair.second)
    }
}

#[cfg(test)]
mod string_tests {
    use super::StorageSlot;
    use crate::byte_string::ByteString;

    #[test]
    fn a_file_spelling_swaps_with_the_local_buffer() {
        let old = b"the current source file is long enough for heap storage";
        let next = b"the next source file has an independent heap allocation";
        let slot = StorageSlot::new(ByteString::from_bytes(old).unwrap());
        let mut local = ByteString::from_bytes(next).unwrap();
        let next_address = local.as_bytes().as_ptr();
        assert!(slot.string_eq(old) && !slot.string_eq(next));
        slot.swap_string(&mut local);
        assert_eq!(local.as_bytes(), old);
        assert!(slot.string_eq(next));
        slot.swap_string(&mut local);
        assert_eq!(local.as_bytes().as_ptr(), next_address);
        slot.clear_string().unwrap();
        assert!(slot.string_eq(b""));
        assert_eq!(local.as_bytes(), next);

        let a: StorageSlot<Vec<u32>> = StorageSlot::new(Vec::new());
        let b: StorageSlot<Vec<u32>> = StorageSlot::new(Vec::new());
        a.push(1).unwrap();
        b.push(2).unwrap();
        b.push(3).unwrap();
        a.swap_with(&b);
        assert_eq!(a.len(), 2);
        assert_eq!(b.len(), 1);
        a.swap_with(&a);
        assert_eq!(a.len(), 2);
        assert_eq!(a.at(0), 2);
        assert_eq!(a.at(1), 3);
    }

    #[test]
    fn a_visited_draft_is_out_of_the_vector_while_user_code_runs() {
        use crate::arena_link::Link;
        use crate::node::DraftVal;
        use crate::zeroed::Zeroed;
        // Not `Copy`: read through `visit_draft_at`.
        struct Saved {
            tag: std::cell::Cell<u32>,
            link: Link<u32>,
        }
        impl Zeroed for Saved {
            const ZEROED: Self = Self {
                tag: std::cell::Cell::new(0),
                link: Link::null(),
            };
        }
        let saved = |tag| {
            DraftVal::new(Saved {
                tag: std::cell::Cell::new(tag),
                link: Link::null(),
            })
        };
        let slot: StorageSlot<Vec<DraftVal<'_, Saved>>> = StorageSlot::new(Vec::new());
        slot.push_non_drop(saved(7)).unwrap();
        // The visit grows the vector (moving its storage) while it holds the draft.
        let seen = slot.visit_draft_at(0, |draft| {
            for tag in 0..64 {
                slot.push_non_drop(saved(tag)).unwrap();
            }
            assert_eq!(slot.visit_draft_at(0, |inner| inner.tag.get()), 0);
            assert!(draft.link.get().is_none());
            draft.tag.get()
        });
        assert_eq!(seen, 7);
        assert_eq!(slot.visit_draft_at(0, |draft| draft.tag.get()), 7);
        assert_eq!(slot.visit_draft_at(64, |draft| draft.tag.get()), 63);
    }

    #[test]
    fn sort_tail_has_duplicate_and_copy_drafts_to_arena_pass_miri() {
        use crate::arena_h::{Arena, MonotonicArena};
        use crate::arena_link::ValueLink;
        use crate::node::DraftVal;
        use crate::zeroed::Zeroed;

        // 1. StorageSlot<Vec<u64>>::sort_tail_has_duplicate
        let cases: StorageSlot<Vec<u64>> = StorageSlot::new(Vec::new());
        // Prefix outside `start..` must remain untouched even if it has duplicates.
        for &w in &[99u64, 99, 5, 1, 4, 2, 3] {
            cases.push(w).unwrap();
        }
        assert!(!cases.sort_tail_has_duplicate(2));
        assert_eq!(cases.at(0), 99);
        assert_eq!(cases.at(1), 99);
        assert_eq!(
            (2..7).map(|i| cases.at(i)).collect::<Vec<_>>(),
            vec![1, 2, 3, 4, 5]
        );
        // Empty and 1-element tails.
        assert!(!cases.sort_tail_has_duplicate(7));
        assert!(!cases.sort_tail_has_duplicate(6));
        // Duplicate in tail (larger than insertion-sort threshold 16 too).
        cases.truncate(2);
        for v in (0..20u64).rev() {
            cases.push(v).unwrap();
        }
        cases.push(11).unwrap();
        assert!(cases.sort_tail_has_duplicate(2));
        assert_eq!(cases.at(0), 99);
        assert_eq!(cases.at(1), 99);

        // 2. StorageSlot<Vec<DraftVal<'id, T>>>::copy_drafts_to_arena + draft ops
        #[repr(C)]
        #[derive(Clone, Copy)]
        struct Entry {
            target: ValueLink<u32>,
            tag: u32,
        }
        impl Zeroed for Entry {
            const ZEROED: Self = Self {
                target: ValueLink::ZEROED,
                tag: 0,
            };
        }

        let mut backing = Arena::new();
        let arena = MonotonicArena::from_mut(&mut backing);
        let t1 = arena.alloc_node(111u32).unwrap();
        let t2 = arena.alloc_node(222u32).unwrap();

        let scratch: StorageSlot<Vec<DraftVal<'_, Entry>>> = StorageSlot::new(Vec::new());
        assert!(scratch.is_empty());

        // Empty copy still reserves `max(1, 0) == 1` slot in arena and yields non-null aligned ptr.
        let empty_slice = scratch.copy_drafts_to_arena(arena).unwrap();
        assert_eq!(empty_slice.len(), 0);
        assert!(!empty_slice.as_raw_slice().as_ptr().is_null());
        assert!(arena.bytes_reserved() > 0);

        scratch.resize_drafts_zeroed(2).unwrap();
        assert_eq!(scratch.len(), 2);
        assert!(!scratch.is_empty());
        scratch.update_draft_at(0, |d| {
            d.set_value_link_ref(|e| &e.target, Some(t1.as_ref()));
            d.set(|e| &e.tag, 7);
        });
        let mut d1 = DraftVal::<Entry>::zeroed();
        d1.set_value_link_ref(|e| &e.target, Some(t2.as_ref()));
        d1.set(|e| &e.tag, 9);
        scratch.set_draft_at(1, d1);

        let copied = scratch.copy_drafts_to_arena(arena).unwrap();
        assert_eq!(copied.len(), 2);
        let raw = copied.as_raw_slice();
        assert_eq!(*raw.get(0).unwrap().target.get().unwrap(), 111);
        assert_eq!(raw.get(0).unwrap().tag, 7);
        assert_eq!(*raw.get(1).unwrap().target.get().unwrap(), 222);
        assert_eq!(raw.get(1).unwrap().tag, 9);

        scratch.truncate_drafts(1);
        assert_eq!(scratch.len(), 1);
        scratch.clear_drafts();
        assert!(scratch.is_empty());
    }
}

pub mod reentrant {
    //! The stationary and reentrant member facade over the shared memory leaf.
    //!
    //! Reentrant compiler members and their record-specific contracts.
    //! The leaf owns generic container access. Arena, map and trusted-field
    //! invariants stay with the compiler types that establish them.

    // The slot is only as strong as its holder: safe code holding `&mut` to
    // two TrustedSlots of one type (two members of a record, or one member of
    // two records) can exchange or overwrite them whole (mem::swap,
    // mem::replace) without calling set. So a holder must never lend `&mut`
    // to itself or to such a member to safe code. The holders (their members
    // are pub(super)) keep that. Preprocessor: init builds it in place in
    // caller storage under the contract that it is never moved, its methods
    // take &self, no function hands out &mut Preprocessor, and SyntaxUnit,
    // which embeds one, is built and kept the same way; an exchange therefore
    // needs unsafe code that breaks init's contract. NameLookup (slot_mask_,
    // parameter_prefix_) and TypeTable (mask_): unsafe constructors make them,
    // the semantic graph holds each as a plain member built in place, every
    // method of both takes &self, and holders reach them only as & (through
    // &SemanticGraph); only their Drop forms &mut.
    pub use crate::trusted_slot::*;

    /// Marks a stationary owner whose methods all take `&self`, changing it
    /// only through `Cell`s and slots, so that
    /// [`crate::initialized_fields::Stationary::shared_ref`] and
    /// [`crate::initialized_fields::StationarySlot::init_shared`] lend it
    /// shared. A safe marker: no soundness argument rests on it (a shared
    /// borrow of a `Stationary` excludes its exclusive borrow by itself).
    ///
    /// (The unused `Owner` pointer member, with its `Deref` and arena methods,
    /// was removed.)
    ///
    /// ```compile_fail,E0432
    /// use urc_memory::storage_slot::reentrant::Owner;
    /// ```
    pub trait SharedOwnerTarget {}
}

#[cfg(test)]
mod vec_slot_helper_tests {
    use super::StorageSlot;

    #[test]
    fn remove_rotate_copy_range_and_equal() {
        let slot = StorageSlot::new(Vec::<u32>::new());
        slot.insert_copy(&[10, 20, 30, 40, 50]).unwrap();
        assert!(slot.equal_to_slice(&[10, 20, 30, 40, 50]));
        assert!(!slot.equal_to_slice(&[10, 20, 30, 40]));
        assert!(!slot.equal_to_slice(&[10, 20, 99, 40, 50]));

        assert_eq!(slot.remove(2), 30);
        assert!(slot.equal_to_slice(&[10, 20, 40, 50]));

        slot.rotate_left_tail(1, 2);
        assert!(slot.equal_to_slice(&[10, 50, 20, 40]));

        slot.rotate_right_tail(1, 1);
        assert!(slot.equal_to_slice(&[10, 40, 50, 20]));

        // Zero-distance and full-length rotations are valid no-ops.
        slot.rotate_left_tail(4, 0);
        slot.rotate_right_tail(1, 3);
        assert!(slot.equal_to_slice(&[10, 40, 50, 20]));

        let mut out = vec![1u32];
        slot.copy_range_to(1, 3, &mut out).unwrap();
        assert_eq!(out, vec![1, 40, 50]);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn remove_oob_panics() {
        let slot = StorageSlot::new(vec![1u32, 2]);
        let _ = slot.remove(2);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn rotate_left_tail_oob_panics() {
        let slot = StorageSlot::new(vec![1u32, 2, 3]);
        slot.rotate_left_tail(1, 3);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn rotate_right_tail_oob_panics() {
        let slot = StorageSlot::new(vec![1u32, 2, 3]);
        slot.rotate_right_tail(4, 0);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn copy_range_to_oob_panics() {
        let slot = StorageSlot::new(vec![1u32, 2]);
        let mut out = Vec::new();
        let _ = slot.copy_range_to(2, 1, &mut out);
    }

    #[test]
    fn train120_vec_slot_helpers_pass_miri() {
        use crate::arena_h::MonotonicArenaStorage;

        let slot = StorageSlot::new(Vec::<u32>::new());
        slot.insert_copy(&[10, 30, 50, 20, 40]).unwrap();
        assert_eq!(slot.get_copy(1), 30);
        slot.set_copy(1, 35);
        assert_eq!(slot.observe_at(1, |v| v + 1), 36);

        // inplace_merge restores Vec even if comparator observes `slot.len()` (sees 0).
        slot.inplace_merge(3, |a, b| {
            assert_eq!(slot.len(), 0);
            a < b
        });
        assert!(slot.equal_to_slice(&[10, 20, 35, 40, 50]));

        // copy_range_to_arena
        let mut storage = MonotonicArenaStorage::new();
        let copied = slot.copy_range_to_arena(1, 4, storage.monotonic()).unwrap();
        assert_eq!(copied, &[20, 35, 40]);

        // drain_prefix
        slot.drain_prefix(0);
        assert_eq!(slot.len(), 5);
        slot.drain_prefix(2);
        assert!(slot.equal_to_slice(&[35, 40, 50]));
        slot.drain_prefix(3);
        assert!(slot.is_empty());

        // Vec<Vec<u32>> helpers: truncate_vecs, pop_vec, inner_truncate, inner_pop, inner_last
        let nested: StorageSlot<Vec<Vec<u32>>> = StorageSlot::new(Vec::new());
        nested.resize_empty_vecs(3).unwrap();
        nested.inner_assign_copy(0, &[1, 2, 3, 4]).unwrap();
        nested.inner_assign_copy(1, &[10, 20]).unwrap();
        nested.inner_assign_copy(2, &[99]).unwrap();
        assert_eq!(nested.inner_last(0), Some(4));
        assert_eq!(nested.inner_pop(0), Some(4));
        nested.inner_truncate(0, 2);
        assert_eq!(nested.inner_len(0), 2);
        assert_eq!(nested.inner_last(0), Some(2));
        assert_eq!(nested.pop_vec(), Some(vec![99]));
        assert_eq!(nested.len(), 2);
        nested.truncate_vecs(1);
        assert_eq!(nested.len(), 1);
    }
}
