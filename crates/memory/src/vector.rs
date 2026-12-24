// SPDX-License-Identifier: Apache-2.0
//! Fallible std::vector storage operations. Vec's default push aborts on OOM
//! and grows tiny elements differently from the pinned libstdc++ vector.
use super::BadAlloc;
use super::byte_string::{ByteString, StringError};
use std::alloc::{self, Layout};
use std::mem::{self, MaybeUninit};
use std::ptr::{self, NonNull};

/// std::vector operator[] through element storage hoisted out of a loop, as
/// the source's optimized loops index: no bound test in release builds. Debug
/// builds keep the extent and assert every index against it, so a build with
/// debug assertions validates each caller's stated invariant.
pub struct Elements<T> {
    first: *mut T,
    #[cfg(debug_assertions)]
    count: usize,
}
impl<T> Clone for Elements<T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Elements<T> {}
impl<T> Elements<T> {
    /// Elements that may be read and written through this view.
    #[inline(always)]
    pub fn new(values: &mut [T]) -> Self {
        Self {
            first: values.as_mut_ptr(),
            #[cfg(debug_assertions)]
            count: values.len(),
        }
    }
    /// Elements that may only be read through this view (and through `at`).
    #[inline(always)]
    pub fn shared(values: &[T]) -> Self {
        Self {
            first: values.as_ptr().cast_mut(),
            #[cfg(debug_assertions)]
            count: values.len(),
        }
    }
    /// # Safety
    /// index is below the extent this view was created with, and the owning
    /// storage has not been reallocated, shortened below index or freed since.
    /// The result follows raw pointer rules: no live reference may conflict
    /// with a use, and a `shared` view must never be written.
    #[inline(always)]
    pub unsafe fn at(self, index: usize) -> *mut T {
        #[cfg(debug_assertions)]
        assert!(index < self.count, "element index outside its vector");
        // SAFETY: the caller bounds index inside the live allocation.
        unsafe { self.first.add(index) }
    }
    /// # Safety
    /// As `at`; the element is initialized.
    #[inline(always)]
    pub unsafe fn get(self, index: usize) -> T
    where
        T: Copy,
    {
        // SAFETY: forwarded contract.
        unsafe { *self.at(index) }
    }
    /// # Safety
    /// As `at`, for a view created by `new`.
    #[inline(always)]
    pub unsafe fn set(self, index: usize, value: T)
    where
        T: Copy,
    {
        // SAFETY: forwarded contract.
        unsafe { *self.at(index) = value }
    }
}

/// Exchange vector ownership with fixed-size moves. No element is moved or
/// dropped and no allocation is attempted; pointers and capacities transfer
/// with their original owner, as in the source's vector::swap.
#[inline(always)]
pub fn swap<T>(left: &mut Vec<T>, right: &mut Vec<T>) {
    // SAFETY: exclusive Vec borrows provide live aligned, disjoint header
    // storage. ptr::swap transfers both complete owners without dropping an
    // element or allocation, calling user code, or unwinding between moves.
    // Element addresses and original allocation layouts are unchanged.
    unsafe { std::ptr::swap(left, right) };
}

// Growth and assignment (spec3 section 2). Every growth is one exact request
// for the new capacity, then the old elements are moved or copied into it,
// and the old block is released afterwards. A zero capacity or a zero-sized
// T makes no request. A failed request, or a capacity whose size overflows,
// leaves the vector unchanged and reports BadAlloc. Three capacity rules
// apply:
// * single: max(2 * len, the elements that fit FIRST_BLOCK bytes, 1);
// * range: len + max(len, added);
// * exact: the requested count.
// The no-growth paths are one capacity test, the stores and the length
// update; growth is out of line.

/// An empty vector with storage for exactly `capacity` elements.
fn exact<T>(capacity: usize) -> Result<Vec<T>, BadAlloc> {
    let mut storage = Vec::new();
    storage.try_reserve_exact(capacity).map_err(|_| BadAlloc)?;
    Ok(storage)
}

/// The single rule's capacity for a full vector of `len` elements.
#[inline]
fn single_capacity<T>(len: usize) -> Result<usize, BadAlloc> {
    let first = FIRST_BLOCK / size_of::<T>().max(1);
    Ok(len.checked_mul(2).ok_or(BadAlloc)?.max(first).max(1))
}

/// The bytes that the first element of a vector asks for. Most vectors get a
/// few elements; without a smallest block each of the first ones would move
/// the vector to a new block.
const FIRST_BLOCK: usize = 64;

/// The range rule's capacity for adding `added` elements to `len`.
fn range_capacity(len: usize, added: usize) -> Result<usize, BadAlloc> {
    len.checked_add(len.max(added)).ok_or(BadAlloc)
}

/// One request for a block of exactly `capacity` elements of T (no request,
/// and a dangling block, when that is zero bytes). A failed request, or a
/// capacity whose size overflows (no request), reports BadAlloc.
#[inline(always)]
fn allocate<T>(capacity: usize) -> Result<*mut T, BadAlloc> {
    let layout = Layout::array::<T>(capacity).map_err(|_| BadAlloc)?;
    if layout.size() == 0 {
        return Ok(NonNull::<T>::dangling().as_ptr());
    }
    // SAFETY: the layout has a nonzero size, as `alloc` requires.
    let block = unsafe { alloc::alloc(layout) }.cast::<T>();
    if block.is_null() {
        return Err(BadAlloc);
    }
    Ok(block)
}

/// Moves `count` elements from `from` to `to`. The one- and two-element
/// moves, the most frequent ones in growth from empty, are inline copies;
/// longer ones use memcpy.
///
/// # Safety
/// `from` is valid for reading and `to` for writing `count` elements, and
/// the two ranges do not overlap.
#[inline(always)]
unsafe fn move_elements<T>(from: *const T, to: *mut T, count: usize) {
    // SAFETY: the caller guarantees `from` is readable and `to` writable for
    // `count` elements without overlap; each arm copies exactly `count`.
    unsafe {
        match count {
            0 => {}
            1 => ptr::copy_nonoverlapping(from, to, 1),
            2 => ptr::copy_nonoverlapping(from, to, 2),
            _ => ptr::copy_nonoverlapping(from, to, count),
        }
    }
}

/// Replaces the storage of `values` with a new block of exactly `capacity`
/// elements: one request, then the first `kept` elements move into it, then
/// the old block is released. Elements from `kept` on are discarded without
/// being dropped, so only callers whose elements are Copy pass `kept < len`.
/// A failed request, or a capacity whose size overflows (no request), leaves
/// `values` unchanged.
#[inline(always)]
fn reallocate<T>(values: &mut Vec<T>, capacity: usize, kept: usize) -> Result<(), BadAlloc> {
    assert!(
        kept <= values.len() && kept <= capacity,
        "kept elements outside the vector"
    );
    let block = allocate::<T>(capacity)?;
    // SAFETY: `block` is a fresh global-allocator block with the layout of
    // `capacity` elements of T (dangling when that layout is zero-sized, as
    // Vec uses), disjoint from the old storage, whose first `kept` elements
    // are initialized (kept <= len was asserted). Copying them into `block`
    // moves them; the old vector's length is then 0, so dropping it releases
    // only its block and drops no element. The new vector owns `block` with
    // `kept <= capacity` initialized elements, and Vec releases it with the
    // same layout it was requested with.
    let grown = unsafe {
        move_elements(values.as_ptr(), block, kept);
        values.set_len(0);
        Vec::from_raw_parts(block, kept, capacity)
    };
    drop(mem::replace(values, grown));
    Ok(())
}

/// Appends `value` in the spare capacity, which must not be empty (the
/// slot index panics otherwise).
#[inline(always)]
fn put_back<T>(values: &mut Vec<T>, value: T) {
    let len = values.len();
    values.spare_capacity_mut()[0].write(value);
    // SAFETY: the slot at len lies within the capacity (the index above was
    // in range) and was just written.
    unsafe { values.set_len(len + 1) };
}

/// Appends `count` values built by `make`, in order, in the spare capacity,
/// which must hold them (the slicing panics otherwise).
fn fill_back_with<T>(values: &mut Vec<T>, count: usize, mut make: impl FnMut() -> T) {
    let len = values.len();
    for slot in &mut values.spare_capacity_mut()[..count] {
        slot.write(make());
    }
    // SAFETY: the `count` slots after len lie within the capacity (the
    // slicing above was in range) and were all just written.
    unsafe { values.set_len(len + count) };
}

/// Appends `count` copies of `value` in the spare capacity, which must hold
/// them (the slicing panics otherwise). Elements wider than 16 bytes are
/// copied through memory on every store, so long runs of them are filled by
/// doubling copies of the filled prefix instead.
fn fill_back<T: Copy>(values: &mut Vec<T>, count: usize, value: T) {
    let len = values.len();
    let spare = &mut values.spare_capacity_mut()[..count];
    if size_of::<T>() > 16 && count >= 16 {
        spare[0].write(value);
        let mut filled = 1;
        while filled < count {
            let step = filled.min(count - filled);
            spare.copy_within(..step, filled);
            filled += step;
        }
    } else {
        spare.fill(MaybeUninit::new(value));
    }
    // SAFETY: the `count` slots after len lie within the capacity (the
    // slicing above was in range) and were all just written.
    unsafe { values.set_len(len + count) };
}

/// Appends a copy of `items` in the spare capacity, which must hold them
/// (the slicing panics otherwise).
fn copy_back<T: Copy>(values: &mut Vec<T>, items: &[T]) {
    let len = values.len();
    values.spare_capacity_mut()[..items.len()].write_copy_of_slice(items);
    // SAFETY: the items.len() slots after len lie within the capacity (the
    // slicing above was in range) and were all just written.
    unsafe { values.set_len(len + items.len()) };
}

/// Appends `added`, in place when it fits, otherwise by range growth.
pub fn insert_copy<T: Copy>(values: &mut Vec<T>, added: &[T]) -> Result<(), BadAlloc> {
    if added.len() > values.capacity() - values.len() {
        return insert_copy_grow(values, added);
    }
    copy_back(values, added);
    Ok(())
}

#[cold]
#[inline(never)]
fn insert_copy_grow<T: Copy>(values: &mut Vec<T>, added: &[T]) -> Result<(), BadAlloc> {
    let len = values.len();
    reallocate(values, range_capacity(len, added.len())?, len)?;
    copy_back(values, added);
    Ok(())
}

/// Appends a fixed initialized range after the same storage request as
/// insert_copy, projecting each copied value from its original holder.
pub fn insert_projected_copy<'a, T: Copy, U>(
    values: &mut Vec<T>,
    added: &'a [U],
    project: impl FnMut(&'a U) -> T,
) -> Result<(), BadAlloc> {
    let len = values.len();
    if added.len() > values.capacity() - len {
        reallocate(values, range_capacity(len, added.len())?, len)?;
    }
    values.extend(added.iter().map(project));
    Ok(())
}

/// Reduces the capacity to the length with one exact request (none for an
/// empty vector, which only releases). A failed request leaves the vector as
/// it was and is not reported.
pub fn shrink_to_fit<T>(values: &mut Vec<T>) {
    if values.len() != values.capacity() {
        shrink_exact(values);
    }
}

#[cold]
#[inline(never)]
fn shrink_exact<T>(values: &mut Vec<T>) {
    let len = values.len();
    let _ = reallocate(values, len, len);
}

/// Makes room for one more element by the single rule when the vector is
/// full, before the caller writes it directly.
pub fn reserve_one<T>(values: &mut Vec<T>) -> Result<(), BadAlloc> {
    if values.len() == values.capacity() {
        return grow_single(values);
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn grow_single<T>(values: &mut Vec<T>) -> Result<(), BadAlloc> {
    let len = values.len();
    reallocate(values, single_capacity::<T>(len)?, len)
}

/// push_back: grows by the single rule when full, then appends. Always
/// inline: the fast path is a capacity test, the stores and the length
/// update, and growth stays out of line.
///
/// Growth runs before the value is stored and never sees it. The value
/// therefore has no address: the caller's field values go straight into the
/// slot. A form that hands the value's address to the growth routine makes
/// the caller assemble the element in a stack temporary with one store per
/// field and copy it into the slot with wide loads, which the processor
/// cannot forward from the narrower stores (measured 2026-12-05: 6M of the
/// 14M cycles of `MacroExpander::push_expansion` on the hosted Wasm
/// workload). If growth fails, the value is dropped on return, as the C++
/// argument is destroyed when the exception leaves push_back.
#[inline(always)]
pub fn push<T>(values: &mut Vec<T>, value: T) -> Result<(), BadAlloc> {
    if values.len() == values.capacity() {
        grow_single(values)?;
    }
    put_back(values, value);
    Ok(())
}

/// resize with a fill value: truncates or fills in place within the
/// capacity, otherwise grows by the range rule.
pub fn resize<T: Copy>(values: &mut Vec<T>, count: usize, value: T) -> Result<(), BadAlloc> {
    if count > values.capacity() {
        return resize_grow(values, count, value);
    }
    let len = values.len();
    if count <= len {
        values.truncate(count);
    } else {
        fill_back(values, count - len, value);
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn resize_grow<T: Copy>(values: &mut Vec<T>, count: usize, value: T) -> Result<(), BadAlloc> {
    let len = values.len();
    reallocate(values, range_capacity(len, count - len)?, len)?;
    fill_back(values, count - len, value);
    Ok(())
}

/// Ensures `values.capacity() >= count` with the exact same growth request as
/// [`resize`], without filling elements the caller will push individually.
#[inline(always)]
pub fn reserve_len<T: Copy>(values: &mut Vec<T>, count: usize) -> Result<(), BadAlloc> {
    if count > values.capacity() {
        return reserve_len_grow(values, count);
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn reserve_len_grow<T: Copy>(values: &mut Vec<T>, count: usize) -> Result<(), BadAlloc> {
    let len = values.len();
    reallocate(values, range_capacity(len, count - len)?, len)
}

/// assign(count, value): exact growth when the capacity is too small,
/// otherwise overwrite in place.
pub fn assign<T: Copy>(values: &mut Vec<T>, count: usize, value: T) -> Result<(), BadAlloc> {
    if count > values.capacity() {
        return assign_grow(values, count, value);
    }
    values.clear();
    fill_back(values, count, value);
    Ok(())
}

/// Clears `values` and ensures `capacity() >= count` with the exact same
/// allocation request (`reallocate(values, count, 0)`) as `assign`, without
/// zero-filling elements the caller is about to overwrite completely.
#[inline(always)]
pub(crate) fn clear_and_ensure_exact_cap<T: Copy>(
    values: &mut Vec<T>,
    count: usize,
) -> Result<(), BadAlloc> {
    if count > values.capacity() {
        return clear_and_ensure_exact_cap_grow(values, count);
    }
    values.clear();
    Ok(())
}

#[cold]
#[inline(never)]
fn clear_and_ensure_exact_cap_grow<T: Copy>(
    values: &mut Vec<T>,
    count: usize,
) -> Result<(), BadAlloc> {
    reallocate(values, count, 0)
}

#[cold]
#[inline(never)]
fn assign_grow<T: Copy>(values: &mut Vec<T>, count: usize, value: T) -> Result<(), BadAlloc> {
    reallocate(values, count, 0)?;
    fill_back(values, count, value);
    Ok(())
}

/// push_back of a copy of `value` (made by `ByteString::from_bytes`).
pub fn push_string_copy(
    values: &mut Vec<ByteString>,
    value: &ByteString,
) -> Result<(), StringError> {
    push_with(values, || ByteString::from_bytes(value.as_bytes()))
}

/// A new vector of copies of `values`: one exact request (none when empty),
/// then each copy in order. If a copy fails, the copies made so far are
/// dropped in index order and then the storage is released.
pub fn copy_strings(values: &[ByteString]) -> Result<Vec<ByteString>, StringError> {
    let mut copies = exact(values.len())?;
    for value in values {
        copies.push(ByteString::from_bytes(value.as_bytes())?);
    }
    Ok(copies)
}

/// Appends copies of `added` (spec3 2.3).
pub fn insert_strings(
    values: &mut Vec<ByteString>,
    added: &[ByteString],
) -> Result<(), StringError> {
    if added.is_empty() {
        return Ok(());
    }
    let len = values.len();
    if added.len() > values.capacity() - len {
        return insert_strings_grow(values, added);
    }
    for value in added {
        match ByteString::from_bytes(value.as_bytes()) {
            Ok(copy) => values.push(copy),
            Err(error) => {
                // The copies made in this call, in index order.
                values.truncate(len);
                return Err(error);
            }
        }
    }
    Ok(())
}

/// Range growth for `insert_strings`: the old strings move into the new
/// storage, leaving their old slots empty, and the copies follow them. If a
/// copy fails, this call's copies are dropped, then the moved strings (in
/// index order), then the new storage is released; the vector keeps its old
/// storage and length, every string now empty.
#[cold]
#[inline(never)]
fn insert_strings_grow(
    values: &mut Vec<ByteString>,
    added: &[ByteString],
) -> Result<(), StringError> {
    let len = values.len();
    let mut grown = exact(range_capacity(len, added.len())?)?;
    grown.append(values);
    for value in added {
        match ByteString::from_bytes(value.as_bytes()) {
            Ok(copy) => grown.push(copy),
            Err(error) => {
                grown.truncate(len);
                drop(grown);
                values.resize_with(len, ByteString::new);
                return Err(error);
            }
        }
    }
    *values = grown;
    Ok(())
}

/// emplace_back of a string built from `bytes`.
pub fn emplace_string_bytes(values: &mut Vec<ByteString>, bytes: &[u8]) -> Result<(), StringError> {
    push_with(values, || ByteString::from_bytes(bytes))
}

/// Copy assignment from `source`: exact growth when the capacity is too
/// small, otherwise overwrite in place.
pub fn assign_copy<T: Copy>(values: &mut Vec<T>, source: &[T]) -> Result<(), BadAlloc> {
    if source.len() > values.capacity() {
        return assign_copy_grow(values, source);
    }
    values.clear();
    copy_back(values, source);
    Ok(())
}

#[cold]
#[inline(never)]
fn assign_copy_grow<T: Copy>(values: &mut Vec<T>, source: &[T]) -> Result<(), BadAlloc> {
    reallocate(values, source.len(), 0)?;
    copy_back(values, source);
    Ok(())
}

/// resize with default values: within the capacity, truncates (dropping the
/// removed elements in index order) or default-constructs in place; otherwise
/// grows by the range rule.
pub fn resize_default<T: Default>(values: &mut Vec<T>, count: usize) -> Result<(), BadAlloc> {
    if count > values.capacity() {
        return resize_default_grow(values, count);
    }
    let len = values.len();
    if count <= len {
        values.truncate(count);
    } else {
        fill_back_with(values, count - len, T::default);
    }
    Ok(())
}

/// Range growth for `resize_default`: the new request, then the defaults
/// (whose own requests, if any, come before the old block's release), then
/// the release. The C++ builds the defaults before moving the old elements;
/// moves make no requests, so building them after the moves gives the same
/// sequence.
#[cold]
#[inline(never)]
fn resize_default_grow<T: Default>(values: &mut Vec<T>, count: usize) -> Result<(), BadAlloc> {
    let len = values.len();
    let mut grown = exact(range_capacity(len, count - len)?)?;
    grown.append(values);
    grown.resize_with(count, T::default);
    *values = grown;
    Ok(())
}

/// reserve: exact growth to `capacity` when it exceeds the current one.
pub fn reserve<T: Copy>(values: &mut Vec<T>, capacity: usize) -> Result<(), BadAlloc> {
    reserve_move(values, capacity)
}

/// reserve for any element type; the elements move into the new storage.
pub fn reserve_move<T>(values: &mut Vec<T>, capacity: usize) -> Result<(), BadAlloc> {
    if capacity > values.capacity() {
        return reserve_grow(values, capacity);
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn reserve_grow<T>(values: &mut Vec<T>, capacity: usize) -> Result<(), BadAlloc> {
    let len = values.len();
    reallocate(values, capacity, len)
}

/// Inserts `count` copies of `value` before position `index`: in place
/// within the spare capacity, otherwise by range growth with the elements
/// before `index`, the copies, then the rest.
pub fn insert_fill<T: Copy>(
    values: &mut Vec<T>,
    index: usize,
    count: usize,
    value: T,
) -> Result<(), BadAlloc> {
    if count == 0 {
        return Ok(());
    }
    let len = values.len();
    assert!(index <= len, "insertion position outside its vector");
    if count > values.capacity() - len {
        return insert_fill_grow(values, index, count, value);
    }
    open_gap(values, index, count, value);
    Ok(())
}

/// Appends `count` copies, then shifts the tail from `index` up by `count`
/// and fills the gap, leaving the copies before the old tail.
fn open_gap<T: Copy>(values: &mut Vec<T>, index: usize, count: usize, value: T) {
    let len = values.len();
    fill_back(values, count, value);
    values.copy_within(index..len, index + count);
    values[index..index + count].fill(value);
}

#[cold]
#[inline(never)]
fn insert_fill_grow<T: Copy>(
    values: &mut Vec<T>,
    index: usize,
    count: usize,
    value: T,
) -> Result<(), BadAlloc> {
    let len = values.len();
    reallocate(values, range_capacity(len, count)?, len)?;
    open_gap(values, index, count, value);
    Ok(())
}

/// push_back of a value built by `copy`. When full, the single-rule storage
/// is requested before `copy` runs; if `copy` fails, that storage is
/// released and the vector is unchanged.
pub fn push_with<T, E: From<BadAlloc>>(
    values: &mut Vec<T>,
    copy: impl FnOnce() -> Result<T, E>,
) -> Result<(), E> {
    if values.len() == values.capacity() {
        return push_with_grow(values, copy);
    }
    put_back(values, copy()?);
    Ok(())
}

#[cold]
#[inline(never)]
fn push_with_grow<T, E: From<BadAlloc>>(
    values: &mut Vec<T>,
    copy: impl FnOnce() -> Result<T, E>,
) -> Result<(), E> {
    let mut grown = exact(single_capacity::<T>(values.len())?)?;
    let item = copy()?;
    grown.append(values);
    grown.push(item);
    *values = grown;
    Ok(())
}

/// Resize a vector of non-Drop elements using C++ range-rule growth and `make`
/// for new slots (e.g. `DraftVal<'id, T>::zeroed`).
pub(crate) fn resize_with_non_drop<T>(
    values: &mut Vec<T>,
    count: usize,
    mut make: impl FnMut() -> T,
) -> Result<(), BadAlloc> {
    const {
        assert!(
            !mem::needs_drop::<T>(),
            "resize_with_non_drop requires a T without drop glue"
        );
    }
    let len = values.len();
    if count > values.capacity() {
        reallocate(values, range_capacity(len, count - len)?, len)?;
    }
    if count <= len {
        values.truncate(count);
    } else {
        fill_back_with(values, count - len, &mut make);
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn exact_spare_overflow() -> ! {
    panic!("ExactSpareWriter exceeded reserved exact capacity")
}

#[cold]
#[inline(never)]
fn exact_spare_wrong_slot() -> ! {
    panic!("ExactSpareWriter::push_with must initialize and return the provided slot")
}

/// Bounded writer into a pre-reserved suffix of a `Vec<T>`'s spare capacity.
///
/// Constructed via [`Self::new`] after verifying `vec.capacity() - vec.len() >= exact`
/// once up front. Each [`Self::push`] / [`Self::push_mut`] / [`Self::push_with`]
/// writes directly into the spare buffer with a single remaining-slot check (zero
/// growth, zero `BadAlloc` / cold-path bloat, and no per-push `Vec::len` update).
/// On drop (including unwind), `vec.set_len` commits the exact number of elements
/// written so far.
pub struct ExactSpareWriter<'a, T> {
    vec: &'a mut Vec<T>,
    cursor: *mut MaybeUninit<T>,
    remaining: usize,
    target_len: usize,
}

impl<'a, T> ExactSpareWriter<'a, T> {
    /// Create a writer over `exact` spare slots at the end of `vec`.
    /// Panics if `vec.capacity() - vec.len() < exact`.
    #[inline(always)]
    pub fn new(vec: &'a mut Vec<T>, exact: usize) -> Self {
        let len = vec.len();
        let spare = vec.capacity() - len;
        assert!(
            spare >= exact,
            "ExactSpareWriter: spare capacity ({spare}) < exact ({exact})"
        );
        // SAFETY: `len <= vec.capacity()`, so `vec.as_mut_ptr().add(len)` lies
        // within (or one past the end of) the vector's allocation.
        let cursor = unsafe { vec.as_mut_ptr().add(len).cast::<MaybeUninit<T>>() };
        Self {
            vec,
            cursor,
            remaining: exact,
            target_len: len + exact,
        }
    }

    /// Number of reserved slots still unwritten.
    #[inline(always)]
    pub fn remaining(&self) -> usize {
        self.remaining
    }

    /// Number of elements written by this writer so far.
    #[inline(always)]
    pub fn written(&self) -> usize {
        self.target_len - self.remaining - self.vec.len()
    }

    /// Append `value` directly into the next spare slot. Panics if `exact`
    /// elements have already been written.
    #[inline(always)]
    pub fn push(&mut self, value: T) {
        if self.remaining == 0 {
            exact_spare_overflow();
        }
        // SAFETY: `self.remaining > 0` guarantees `self.cursor` points to a
        // live uninitialized slot inside `self.vec`'s reserved spare capacity;
        // advancing by 1 stays within or one past the end of the allocation.
        unsafe {
            self.cursor.write(MaybeUninit::new(value));
            self.cursor = self.cursor.add(1);
        }
        self.remaining -= 1;
    }

    /// Append `value` directly into the next spare slot and return `&mut T`
    /// to patch fields in place without an intermediate stack copy.
    #[inline(always)]
    pub fn push_mut(&mut self, value: T) -> &mut T {
        if self.remaining == 0 {
            exact_spare_overflow();
        }
        // SAFETY: `self.remaining > 0` guarantees `self.cursor` points to a
        // live uninitialized slot inside `self.vec`'s reserved spare capacity;
        // the returned `&mut T` borrows `self` exclusively so no subsequent
        // push or drop can alias it.
        let slot = unsafe {
            let slot = (*self.cursor).write(value);
            self.cursor = self.cursor.add(1);
            slot
        };
        self.remaining -= 1;
        slot
    }

    /// Initialize the next spare slot in place via `init`, which must write
    /// and return the `&mut T` for the supplied `MaybeUninit<T>` slot.
    #[inline(always)]
    pub fn push_with(&mut self, init: impl FnOnce(&mut MaybeUninit<T>) -> &mut T) {
        if self.remaining == 0 {
            exact_spare_overflow();
        }
        let expected = self.cursor.cast::<T>().cast_const();
        // SAFETY: `self.remaining > 0` guarantees `self.cursor` points to a
        // live uninitialized slot inside `self.vec`'s reserved spare capacity.
        let slot = unsafe { &mut *self.cursor };
        let initialized = init(slot);
        if !ptr::eq(initialized, expected) {
            exact_spare_wrong_slot();
        }
        // SAFETY: `init` returned `&mut T` at `expected`, certifying that the
        // slot is initialized; advancing by 1 stays within capacity.
        unsafe {
            self.cursor = self.cursor.add(1);
        }
        self.remaining -= 1;
    }

    /// Commit written elements to `vec` (equivalent to dropping `self`).
    #[inline(always)]
    pub fn finish(self) {}
}

impl<T> Drop for ExactSpareWriter<'_, T> {
    #[inline(always)]
    fn drop(&mut self) {
        let new_len = self.target_len - self.remaining;
        // SAFETY: `new_len - orig_len` elements starting at `orig_len` were
        // initialized sequentially and `new_len <= self.target_len <= self.vec.capacity()`.
        unsafe {
            self.vec.set_len(new_len);
        }
    }
}

#[cfg(test)]
mod exact_spare_writer_tests {
    use super::ExactSpareWriter;
    use std::cell::Cell;
    use std::rc::Rc;

    #[derive(Debug, PartialEq, Eq)]
    struct BigRecord {
        tag: u32,
        words: [u64; 7],
    }

    #[test]
    fn exact_spare_writer_basic_partial_empty_and_zst() {
        // Empty exact = 0 on unallocated Vec.
        let mut empty = Vec::<u32>::new();
        {
            let w = ExactSpareWriter::new(&mut empty, 0);
            assert_eq!(w.remaining(), 0);
            assert_eq!(w.written(), 0);
            w.finish();
        }
        assert!(empty.is_empty());

        // Pre-populated Vec + push + push_mut + push_with.
        let mut v = Vec::<BigRecord>::with_capacity(6);
        v.push(BigRecord {
            tag: 1,
            words: [10; 7],
        });
        {
            let mut w = ExactSpareWriter::new(&mut v, 4);
            w.push(BigRecord {
                tag: 2,
                words: [20; 7],
            });
            let r = w.push_mut(BigRecord {
                tag: 3,
                words: [30; 7],
            });
            r.words[6] = 33;
            w.push_with(|slot| {
                let r = slot.write(BigRecord {
                    tag: 4,
                    words: [40; 7],
                });
                r.words[0] = 44;
                r
            });
            assert_eq!(w.written(), 3);
            assert_eq!(w.remaining(), 1);
            // Partial fill: drop commits exactly 3 new elements.
        }
        assert_eq!(v.len(), 4);
        assert_eq!(v[0].tag, 1);
        assert_eq!(v[1].tag, 2);
        assert_eq!(v[2].words[6], 33);
        assert_eq!(v[3].words[0], 44);

        // ZST payload.
        let mut zst = Vec::<()>::new();
        {
            let mut w = ExactSpareWriter::new(&mut zst, 3);
            w.push(());
            let _ = w.push_mut(());
            w.push_with(|slot| slot.write(()));
            assert_eq!(w.remaining(), 0);
            assert_eq!(w.written(), 3);
        }
        assert_eq!(zst.len(), 3);
    }

    #[test]
    fn exact_spare_writer_drop_and_unwind_safety() {
        struct Tracked(u32, Rc<Cell<usize>>);
        impl Drop for Tracked {
            fn drop(&mut self) {
                self.1.set(self.1.get() + 1);
            }
        }

        let drops = Rc::new(Cell::new(0));
        let mut v = Vec::with_capacity(4);
        v.push(Tracked(0, drops.clone()));

        // Overflow panic commits already-written elements cleanly on unwind.
        let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut w = ExactSpareWriter::new(&mut v, 2);
            w.push(Tracked(1, drops.clone()));
            w.push(Tracked(2, drops.clone()));
            w.push(Tracked(3, drops.clone())); // overflows!
        }))
        .is_err();
        assert!(panicked);
        // Tracked(3) dropped during overflow panic; Tracked(0, 1, 2) remain in `v`.
        assert_eq!(v.len(), 3);
        assert_eq!((v[0].0, v[1].0, v[2].0), (0, 1, 2));
        assert_eq!(drops.get(), 1);

        // Wrong slot returned from `push_with` panics cleanly without incrementing len.
        let other_ptr = Box::into_raw(Box::new(Tracked(99, drops.clone())));
        let wrong = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut w = ExactSpareWriter::new(&mut v, 1);
            // SAFETY: `other_ptr` is uniquely owned and stays allocated until
            // reclaimed right after `catch_unwind`.
            let bogus: &'static mut Tracked = unsafe { &mut *other_ptr };
            w.push_with(|_| bogus);
        }))
        .is_err();
        assert!(wrong);
        assert_eq!(v.len(), 3);
        // SAFETY: `other_ptr` came from `Box::into_raw` above and no reference survives.
        unsafe { drop(Box::from_raw(other_ptr)) };
        assert_eq!(drops.get(), 2);

        drop(v);
        assert_eq!(drops.get(), 5);
    }
}
