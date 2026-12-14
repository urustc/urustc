//! Translation of dev/src/support/memory/arena.h.

use super::{BadAlloc, CppDefault};
use std::convert::Infallible;
use std::marker::PhantomData;
use std::mem::{MaybeUninit, align_of, needs_drop, size_of};
use std::ptr::{self, NonNull};

pub struct Arena {
    pub(super) head_: *mut Block,
    pub(super) next_: *mut u8,
    pub(super) limit_: *mut u8,
    pub(super) bytes_reserved_: usize,
}

#[repr(C)]
pub(super) struct Block {
    pub(super) next: *mut Block,
    pub(super) size: usize,
}

#[derive(Clone, Copy)]
pub struct Mark {
    pub(super) head: *mut Block,
    pub(super) next: *mut u8,
    pub(super) limit: *mut u8,
}

impl Mark {
    /// Unused space in the current block at this mark.
    #[doc(hidden)]
    pub fn remaining_bytes(&self) -> usize {
        if self.head.is_null() {
            0
        } else {
            self.limit.addr() - self.next.addr()
        }
    }
}

impl Default for Arena {
    fn default() -> Self {
        Self::new()
    }
}

impl Arena {
    #[inline]
    pub fn new() -> Self {
        Self {
            head_: ptr::null_mut(),
            next_: ptr::null_mut(),
            limit_: ptr::null_mut(),
            bytes_reserved_: 0,
        }
    }

    #[inline(always)]
    pub(super) const fn locked_sentinel() -> Self {
        Self {
            head_: ptr::null_mut(),
            next_: ptr::null_mut(),
            limit_: ptr::without_provenance_mut(1),
            bytes_reserved_: 0,
        }
    }

    #[inline(always)]
    pub(super) fn is_discard_locked(&self) -> bool {
        self.next_.is_null() && !self.limit_.is_null()
    }

    // Frozen inventory includes the two deleted definitions. Infallible makes
    // these correspondences uncallable, as in C++; Arena implements no Clone.
    pub fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }

    pub fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }

    /// alignment must be a nonzero power of two, as for C++ alignof(T).
    #[inline(always)]
    pub fn allocate(&mut self, size: usize, alignment: usize) -> Result<*mut u8, BadAlloc> {
        assert!(alignment.is_power_of_two());
        if size > isize::MAX as usize {
            return Err(BadAlloc);
        }
        let start = self
            .next_
            .addr()
            .checked_add(alignment - 1)
            .ok_or(BadAlloc)?
            & !(alignment - 1);
        if self.next_.is_null() || start.checked_add(size).ok_or(BadAlloc)? > self.limit_.addr() {
            return self.allocate_slow(size, alignment);
        }
        let result = self.next_.with_addr(start);
        self.next_ = self.next_.with_addr(start.wrapping_add(size));
        Ok(result)
    }

    #[inline]
    pub fn allocate_array<T: CppDefault>(&mut self, count: usize) -> Result<*mut T, BadAlloc> {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        let actual = if count == 0 { 1 } else { count };
        let size = size_of::<T>().checked_mul(actual).ok_or(BadAlloc)?;
        let storage = self
            .allocate(size, align_of::<T>())?
            .cast::<MaybeUninit<T>>();
        for i in 0..actual {
            // SAFETY: allocate reserved aligned storage for actual elements,
            // disjoint from all prior allocations. MaybeUninit permits C++'s
            // indeterminate scalar members. T cannot require destruction.
            unsafe { storage.add(i).write(T::cpp_default()) };
        }
        Ok(storage.cast::<T>())
    }

    /// # Safety
    /// For nonzero count, source must be aligned and readable for count elements
    /// (possibly containing uninitialized bytes), disjoint from the new allocation.
    /// No pointer returned here may be used after owner drop or rewind past it.
    #[inline]
    pub unsafe fn copy_array<T: Copy>(
        &mut self,
        source: *const T,
        count: usize,
    ) -> Result<*mut T, BadAlloc> {
        let actual = if count == 0 { 1 } else { count };
        let size = size_of::<T>().checked_mul(actual).ok_or(BadAlloc)?;
        let target = self.allocate(size, align_of::<T>())?.cast::<T>();
        if count != 0 {
            // SAFETY: caller supplies readable, nonoverlapping source; target
            // covers count aligned elements. Raw copying preserves padding.
            unsafe { ptr::copy_nonoverlapping(source, target, count) };
        }
        Ok(target)
    }

    /// # Safety
    /// text must be readable for length bytes and disjoint from the new storage.
    /// The result is invalid after owner drop or rewind past this allocation.
    #[inline]
    pub unsafe fn copy_string(
        &mut self,
        text: *const u8,
        length: usize,
    ) -> Result<*const u8, BadAlloc> {
        let target = self.allocate(length.checked_add(1).ok_or(BadAlloc)?, 1)?;
        // SAFETY: caller supplies length readable bytes; allocation includes
        // their trailing null. Skip zero-length memcpy to permit a null input.
        unsafe {
            if length != 0 {
                ptr::copy_nonoverlapping(text, target, length);
            }
            target.add(length).write(0);
        }
        Ok(target)
    }

    #[inline]
    pub fn bytes_reserved(&self) -> usize {
        self.bytes_reserved_
    }

    #[inline]
    pub fn mark(&self) -> Mark {
        Mark {
            head: self.head_,
            next: self.next_,
            limit: self.limit_,
        }
    }

    /// copy_string for a borrowed byte slice: the same allocation, copy and
    /// trailing null. The result is invalid after owner drop or rewind past
    /// this allocation; reading it is the caller's unsafe operation.
    #[inline]
    pub fn copy_bytes(&mut self, text: &[u8]) -> Result<*const u8, BadAlloc> {
        // SAFETY: the slice is readable for its length and, being borrowed
        // while self is exclusively borrowed, is disjoint from new storage.
        unsafe { self.copy_string(text.as_ptr(), text.len()) }
    }

    /// copy_array for a borrowed slice: the same request (one element when
    /// the slice is empty) and bitwise copy. The result addresses
    /// source.len() elements and carries no lifetime: it is invalid after
    /// owner drop or rewind past this allocation, and reading it is the
    /// caller's unsafe operation.
    #[inline]
    pub fn copy_elements<T: Copy>(&mut self, source: &[T]) -> Result<*mut T, BadAlloc> {
        // SAFETY: the slice is aligned and readable for its length and, being
        // borrowed while self is exclusively borrowed, is disjoint from the
        // new storage.
        unsafe { self.copy_array(source.as_ptr(), source.len()) }
    }

    /// Placement construction, `new (arena.allocate(sizeof(T), alignof(T)))
    /// T(value)`: the request allocate_array::<T>(1) makes, then value moved
    /// into the storage. The result carries no lifetime: it is invalid after
    /// owner drop or rewind past this allocation, and dereferencing it is
    /// the caller's unsafe operation.
    #[inline]
    pub fn place<T>(&mut self, value: T) -> Result<*mut T, BadAlloc> {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        let storage = self.allocate(size_of::<T>(), align_of::<T>())?.cast::<T>();
        // SAFETY: allocate returned size_of::<T>() fresh bytes aligned for T
        // inside a live block, disjoint from every other allocation and from
        // this record; nothing else addresses them yet.
        unsafe { storage.write(value) };
        Ok(storage)
    }
}

/// A shared handle to a stationary arena, for records that live as long as
/// the arena's owner: allocations through it yield `&'a T`. Each call makes
/// exactly the request and the exclusive raw call the corresponding Arena
/// method makes, so the Arena record keeps its plain fields. (Cells there,
/// for a `&'a self` entry point, cost measured instructions: every record
/// that embeds an Arena by value stopped being Freeze, and its shared
/// borrows lost their noalias and readonly attributes.)
#[derive(Clone, Copy)]
pub struct ArenaRef<'a> {
    arena: NonNull<Arena>,
    _records: PhantomData<&'a Arena>,
}

impl<'a> ArenaRef<'a> {
    /// # Safety
    /// arena addresses a live Arena that stays live and unmoved for 'a and is
    /// neither dropped nor rewound past an allocation made through the handle
    /// while that allocation is in use ('a). No reference to the Arena record
    /// may be live during a call through the handle (raw-pointer operations
    /// between calls, which the owner's other users make, are allowed).
    #[inline(always)]
    pub unsafe fn new(arena: *mut Arena) -> Self {
        Self {
            // SAFETY: the caller supplies a live, hence nonnull, arena.
            arena: unsafe { NonNull::new_unchecked(arena) },
            _records: PhantomData,
        }
    }

    /// A handle that holds the arena's exclusive borrow for 'a. The borrow
    /// is new's contract: for 'a the arena cannot move, be dropped, be
    /// rewound or be reached at all except through copies of this handle
    /// (rewind stays an unsafe call on as_ptr()'s result).
    #[inline(always)]
    pub fn from_mut(arena: &'a mut Arena) -> Self {
        Self {
            arena: NonNull::from(arena),
            _records: PhantomData,
        }
    }

    #[inline(always)]
    pub fn as_ptr(self) -> *mut Arena {
        self.arena.as_ptr()
    }

    /// Arena::bytes_reserved through the handle.
    #[inline(always)]
    pub fn bytes_reserved(self) -> usize {
        // SAFETY: new's contract: the arena is live and no reference to its
        // record overlaps this shared borrow, which ends with the read.
        unsafe { (*self.arena.as_ptr()).bytes_reserved() }
    }

    /// Arena::mark through the handle.
    #[inline(always)]
    pub fn mark(self) -> Mark {
        // SAFETY: new's contract: the arena is live and no reference to its
        // record overlaps this shared borrow, which ends with the read.
        unsafe { (*self.arena.as_ptr()).mark() }
    }

    /// Arena::allocate through the handle.
    #[inline(always)]
    pub fn allocate(self, size: usize, alignment: usize) -> Result<*mut u8, BadAlloc> {
        // SAFETY: new's contract: the arena is live and no reference to its
        // record overlaps this exclusive borrow, which ends with the call.
        unsafe { (*self.arena.as_ptr()).allocate(size, alignment) }
    }

    /// Typed storage for one T: the request allocate_array::<T>(1) makes
    /// (size_of::<T>() bytes at align_of::<T>()), left uninitialized as C++
    /// default-initialization leaves a trivial record. Writing the slot
    /// yields the record for 'a.
    #[inline(always)]
    pub fn allocate_uninit<T>(self) -> Result<ArenaSlot<'a, T>, BadAlloc> {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        let storage = self.allocate(size_of::<T>(), align_of::<T>())?;
        // SAFETY: allocate returned size_of::<T>() bytes aligned for T inside
        // a block, disjoint from every other allocation and from the Arena
        // record; new's contract keeps the block live and unreused for 'a.
        // MaybeUninit<T> has no validity requirement on the bytes.
        Ok(ArenaSlot(unsafe { &mut *storage.cast::<MaybeUninit<T>>() }))
    }

    /// allocate_uninit followed by moving value into the storage.
    #[inline(always)]
    pub fn alloc<T>(self, value: T) -> Result<&'a T, BadAlloc> {
        Ok(self.allocate_uninit::<T>()?.write(value))
    }

    /// Arena::copy_array for a borrowed slice: the same request (one element
    /// when the slice is empty) and bitwise copy; the result has
    /// source.len() elements, live for 'a.
    #[inline(always)]
    pub fn copy_slice<T: Copy>(self, source: &[T]) -> Result<&'a [T], BadAlloc> {
        // SAFETY: new's contract: the arena is live and no reference to its
        // record overlaps the call. The borrowed source is readable for its
        // length and disjoint from the fresh target.
        let target = unsafe { (*self.arena.as_ptr()).copy_array(source.as_ptr(), source.len())? };
        // SAFETY: copy_array returned storage for at least source.len()
        // elements aligned for T, initialized by the copy and, by new's
        // contract, live for 'a and lent to no other borrow.
        Ok(unsafe { std::slice::from_raw_parts(target, source.len()) })
    }

    /// alloc with the record lent for writing: `new (storage) T(value)` whose
    /// members are then set through the reference.
    #[inline(always)]
    pub fn alloc_mut<T>(self, value: T) -> Result<&'a mut T, BadAlloc> {
        Ok(self.allocate_uninit::<T>()?.write(value))
    }

    /// Allocate `T` in this `'a` arena and return an [`ArenaNode<'a, T>`].
    #[inline(always)]
    pub fn alloc_arena_node<T: 'a>(self, value: T) -> Result<ArenaNode<'a, T>, BadAlloc> {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        let storage = self.allocate(size_of::<T>(), align_of::<T>())?;
        let ptr = storage.cast::<T>();
        // SAFETY: `ptr` is unique aligned storage for `T` inside this `'a` arena.
        unsafe {
            ptr.write(value);
            Ok(ArenaNode::from_ptr(ptr))
        }
    }

    /// Allocate an [`ExtendedRecord<B, E>`] (writing `extra` first, then
    /// `make_base()`, then `EXT` into the base's tag that `tag` projects, as
    /// C++ `push_enum` marks the record), returning an [`ArenaNode<'a, B>`]
    /// whose provenance spans the full `ExtendedRecord`. The base is built with
    /// a plain tag ([`ExtTag::new_base`]); no tag equal to `EXT` is lent.
    #[inline(always)]
    pub fn alloc_extended<B: 'a, E: 'a, const EXT: u8>(
        self,
        make_base: impl FnOnce() -> B,
        tag: impl for<'h> FnOnce(&'h B) -> &'h ExtTag<B, E, EXT>,
        extra: E,
    ) -> Result<ArenaNode<'a, B>, BadAlloc> {
        const {
            assert!(!needs_drop::<B>() && !needs_drop::<E>());
            assert!(std::mem::offset_of!(ExtendedRecord<B, E>, base) == 0);
        }
        let storage = self.allocate(
            size_of::<ExtendedRecord<B, E>>(),
            align_of::<ExtendedRecord<B, E>>(),
        )?;
        let ptr = storage.cast::<ExtendedRecord<B, E>>();
        // SAFETY: `ptr` is unique aligned storage for `ExtendedRecord<B, E>`
        // inside this `'a` arena; writing `extra` then `base` initializes the
        // complete record (`seal_ext_tag`'s contract: written, unpublished,
        // unreferenced) before publishing an `ArenaNode<'a, B>` retaining full
        // `ExtendedRecord<B, E>` provenance.
        unsafe {
            ptr::addr_of_mut!((*ptr).extra).write(extra);
            ptr::addr_of_mut!((*ptr).base).write(make_base());
            seal_ext_tag(ptr.cast::<B>(), tag);
            Ok(ArenaNode::from_ptr(ptr.cast::<B>()))
        }
    }

    /// copy_slice with the copy lent for writing.
    #[inline(always)]
    pub fn copy_slice_mut<T: Copy>(self, source: &[T]) -> Result<&'a mut [T], BadAlloc> {
        // SAFETY: new's contract: the arena is live and no reference to its
        // record overlaps the call. The borrowed source is readable for its
        // length and disjoint from the fresh target.
        let target = unsafe { (*self.arena.as_ptr()).copy_array(source.as_ptr(), source.len())? };
        // SAFETY: copy_array returned storage for at least source.len()
        // elements aligned for T, initialized by the copy, addressed by
        // nothing else and, by new's contract, live for 'a.
        Ok(unsafe { std::slice::from_raw_parts_mut(target, source.len()) })
    }

    /// Typed storage for count elements: the request allocate_array::<T>
    /// makes (one element when count is zero), left uninitialized as C++
    /// default-initialization leaves trivial elements. The slice has count
    /// slots; each is written before it is read.
    #[inline(always)]
    pub fn allocate_array_uninit<T>(
        self,
        count: usize,
    ) -> Result<&'a mut [MaybeUninit<T>], BadAlloc> {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        let actual = if count == 0 { 1 } else { count };
        let size = size_of::<T>().checked_mul(actual).ok_or(BadAlloc)?;
        let storage = self.allocate(size, align_of::<T>())?;
        // SAFETY: allocate returned size_of::<T>() * actual fresh bytes
        // aligned for T inside a block, disjoint from every other allocation
        // and from the Arena record; new's contract keeps the block live and
        // unreused for 'a. MaybeUninit<T> has no validity requirement on the
        // bytes, and count <= actual.
        Ok(unsafe { std::slice::from_raw_parts_mut(storage.cast::<MaybeUninit<T>>(), count) })
    }

    /// Arena::allocate_array through the handle: the same request and the
    /// same C++ default-initialization of each element (the member
    /// initializers T::cpp_default supplies; one element when count is
    /// zero). The slice has count slots.
    #[inline(always)]
    pub fn allocate_array<T: CppDefault>(
        self,
        count: usize,
    ) -> Result<&'a mut [MaybeUninit<T>], BadAlloc> {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        let actual = if count == 0 { 1 } else { count };
        let size = size_of::<T>().checked_mul(actual).ok_or(BadAlloc)?;
        // The header borrow ends inside allocate, before any cpp_default runs:
        // a cpp_default that reaches this arena through another handle only
        // makes a further, disjoint request, as a C++ constructor would.
        let storage = self
            .allocate(size, align_of::<T>())?
            .cast::<MaybeUninit<T>>();
        for i in 0..actual {
            // SAFETY: allocate reserved actual aligned elements in a block that
            // new's contract keeps live and unreused for 'a, disjoint from the
            // Arena record and from every other request, including any that
            // cpp_default makes. MaybeUninit permits C++'s indeterminate scalar
            // members, and T cannot require destruction.
            unsafe { storage.add(i).write(T::cpp_default()) };
        }
        // SAFETY: storage addresses actual >= count initialized elements,
        // reachable from nothing else for 'a.
        Ok(unsafe { std::slice::from_raw_parts_mut(storage, count) })
    }

    /// allocate_array_uninit with every element set to value: the C++
    /// allocate_array followed by a fill loop.
    #[inline(always)]
    pub fn alloc_slice_fill<T: Copy>(
        self,
        count: usize,
        value: T,
    ) -> Result<&'a mut [T], BadAlloc> {
        self.alloc_slice_with(count, |_| value)
    }

    /// allocate_array_uninit with element i set to element(i), for i from 0
    /// up: the C++ allocate_array followed by an indexed loop. The storage is
    /// requested before the first element is computed, and element may
    /// allocate from this arena.
    #[inline(always)]
    pub fn alloc_slice_with<T>(
        self,
        count: usize,
        mut element: impl FnMut(usize) -> T,
    ) -> Result<&'a mut [T], BadAlloc> {
        let storage = self.allocate_array_uninit::<T>(count)?;
        for (i, slot) in storage.iter_mut().enumerate() {
            slot.write(element(i));
        }
        // SAFETY: the loop wrote every slot of storage; [MaybeUninit<T>] and
        // [T] have the same layout.
        Ok(unsafe { &mut *(std::ptr::from_mut(storage) as *mut [T]) })
    }

    /// alloc_slice_with for an element that can fail: the first error is
    /// returned at once, as the C++ exception leaves the loop, and the
    /// storage stays with the arena.
    #[inline(always)]
    pub fn try_alloc_slice_with<T, E: From<BadAlloc>>(
        self,
        count: usize,
        mut element: impl FnMut(usize) -> Result<T, E>,
    ) -> Result<&'a mut [T], E> {
        let storage = self.allocate_array_uninit::<T>(count)?;
        for (i, slot) in storage.iter_mut().enumerate() {
            slot.write(element(i)?);
        }
        // SAFETY: the loop wrote every slot of storage before reaching here;
        // [MaybeUninit<T>] and [T] have the same layout.
        Ok(unsafe { &mut *(std::ptr::from_mut(storage) as *mut [T]) })
    }

    /// Arena::copy_string for a borrowed slice: the same request, copy and
    /// trailing null. The result is the copied bytes followed by the null, so
    /// a pointer taken from it may read the terminated string.
    #[inline(always)]
    pub fn copy_terminated(self, text: &[u8]) -> Result<&'a [u8], BadAlloc> {
        // SAFETY: new's contract: the arena is live and no reference to its
        // record overlaps the call. The borrowed text is disjoint from the
        // fresh copy.
        let target = unsafe { (*self.arena.as_ptr()).copy_bytes(text)? };
        // SAFETY: copy_bytes returned text.len() + 1 fresh bytes, the copy
        // and its null, live for 'a by new's contract and written by no one.
        Ok(unsafe { std::slice::from_raw_parts(target, text.len() + 1) })
    }
}

/// Fresh, uninitialized arena storage for one T, written once.
pub struct ArenaSlot<'a, T>(&'a mut MaybeUninit<T>);

impl<'a, T> ArenaSlot<'a, T> {
    /// Moves value into the storage; the record lives for the handle's 'a.
    #[inline(always)]
    pub fn write(self, value: T) -> &'a mut T {
        self.0.write(value)
    }
}

impl Arena {
    /// copy_array for records that C++ copies as bytes but that hold `Cell`
    /// or `Link` members, so cannot be `Copy` (AST nodes with annotation
    /// cells): the same request and the same copy.
    ///
    /// # Safety
    /// copy_array's contract. T has no destructor, and a byte copy of a T is
    /// an independent T.
    #[inline]
    pub unsafe fn copy_records<T>(
        &mut self,
        source: *const T,
        count: usize,
    ) -> Result<*mut T, BadAlloc> {
        let actual = if count == 0 { 1 } else { count };
        let size = size_of::<T>().checked_mul(actual).ok_or(BadAlloc)?;
        let target = self.allocate(size, align_of::<T>())?.cast::<T>();
        if count != 0 {
            // SAFETY: caller supplies readable, nonoverlapping source; target
            // covers count aligned elements. Raw copying preserves padding.
            unsafe { ptr::copy_nonoverlapping(source, target, count) };
        }
        Ok(target)
    }
}

impl Arena {
    /// The request `copy_records` makes for `count` records (`max(1, count)`
    /// elements), without the copy.
    #[inline(always)]
    pub(crate) fn allocate_records<T>(&mut self, count: usize) -> Result<*mut T, BadAlloc> {
        let actual = if count == 0 { 1 } else { count };
        let size = size_of::<T>().checked_mul(actual).ok_or(BadAlloc)?;
        Ok(self.allocate(size, align_of::<T>())?.cast::<T>())
    }
}

/// Write the member-wise copy of each record `src` yields into `dst`, in order.
/// The copies run outside every borrow of the arena (they run `DraftCopy`
/// implementations, which may reach the arena by another handle).
///
/// # Safety
/// `dst` is valid for writes of as many `T` as `src` yields, and no reference
/// reaches that storage.
#[inline(always)]
unsafe fn write_draft_copies<'s, T: super::node::DraftCopy + 's>(
    dst: *mut T,
    src: impl Iterator<Item = &'s T>,
) {
    for (index, item) in src.enumerate() {
        let value = super::node::draft_copy_value(item);
        // SAFETY: the caller's contract covers element `index`.
        unsafe { dst.add(index).write(value) };
    }
}

#[cold]
#[inline(never)]
fn child_not_after_base() -> ! {
    panic!("child_field must lie immediately after Base")
}

/// A `'id`-borrowed `Copy` draft value whose representation is identical to a
/// non-`Copy`, lifetime-erased `Self::Stored` record placed directly inside a
/// monotonic `'id` arena.
///
/// # Safety
/// - `Self` and `Self::Stored` must have identical size, alignment, and
///   in-memory representation (transmuting `Self` to `Self::Stored` is valid).
/// - `Self::Stored` must have no drop glue (`!needs_drop::<Self::Stored>()`).
/// - Safe code must have no way to move `Self::Stored` out of `&Self::Stored`
///   or observe pointers stored in `Self::Stored` beyond the lifetime of the
///   borrow `&Self::Stored`.
pub unsafe trait EraseInArena<'id>: Copy {
    type Stored: 'id;
}

// SAFETY: `&'id T` and `RequiredLink<T>` are both `NonNull<T>` (size 8, align 8),
// `RequiredLink<T>` is `!Copy`, `!Clone`, has no drop glue, and its safe `get(&self)`
// lends `&T` bound to the borrow of `&RequiredLink<T>` inside the `'id` arena.
unsafe impl<'id, T: 'id> EraseInArena<'id> for &'id T {
    type Stored = super::arena_link::RequiredLink<T>;
}

#[cold]
#[inline(never)]
fn field_outside_holder() -> ! {
    panic!("field does not lie inside holder")
}

#[cold]
#[inline(never)]
fn parallel_group3_len_mismatch() -> ! {
    panic!("ParallelLinkGroup3 length mismatch")
}

#[cold]
#[inline(never)]
fn arena_node_wrong_kind() -> ! {
    panic!("ArenaNode downcast kind mismatch")
}

#[cold]
#[inline(never)]
fn ref_outside_arena() -> ! {
    panic!("reference does not lie in this monotonic arena")
}

#[inline(always)]
pub(crate) fn check_field_in_holder<H, F>(holder: &H, field: &F) {
    const {
        assert!(size_of::<H>() >= size_of::<F>());
    }
    let base = ptr::from_ref(holder).addr();
    let addr = ptr::from_ref(field).addr();
    // `holder` is a valid non-wrapping object of size `size_of::<H>()` and
    // `&F` is non-null (`addr >= 1`), so `addr < base` implies
    // `addr.wrapping_sub(base) >= 1 + size_of::<H>() > size_of::<H>() - size_of::<F>()`.
    if addr.wrapping_sub(base) > size_of::<H>() - size_of::<F>() {
        field_outside_holder();
    }
}

/// 8-byte `Copy` handle to an immutable arena-allocated length-prefixed `u64`
/// array `[len as u64, w0, ..., w_{len-1}]` (`len <= u32::MAX`).
#[repr(transparent)]
pub struct U64Prefixed<'a> {
    ptr: NonNull<u64>,
    _life: PhantomData<&'a [u64]>,
}

impl Clone for U64Prefixed<'_> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for U64Prefixed<'_> {}

impl CppDefault for U64Prefixed<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<'a> U64Prefixed<'a> {
    /// # Safety
    /// `ptr` is non-null, aligned for `u64`, and points to an immutable
    /// `[len: u64, w0..w_{len-1}]` allocation (`len <= u32::MAX`) that stays
    /// allocated and unchanged for `'a`.
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *const u64) -> Self {
        Self {
            // SAFETY: caller guarantees `ptr` is non-null.
            ptr: unsafe { NonNull::new_unchecked(ptr.cast_mut()) },
            _life: PhantomData,
        }
    }

    #[inline(always)]
    pub const fn as_ptr(self) -> *const u64 {
        self.ptr.as_ptr().cast_const()
    }

    #[inline(always)]
    pub fn len(self) -> usize {
        // SAFETY: `self.ptr` points to a live initialized `u64` length word for `'a`.
        unsafe { *self.ptr.as_ptr() as usize }
    }

    #[inline(always)]
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// Borrow the payload words `&[w0..w_{len-1}]` (skipping the leading count word).
    #[inline(always)]
    pub fn as_slice(self) -> &'a [u64] {
        let len = self.len();
        if len == 0 {
            &[]
        } else {
            // SAFETY: `self.ptr` addresses `len + 1` initialized immutable `u64`
            // words living for `'a`, so `ptr.add(1)..ptr.add(1 + len)` is valid.
            unsafe { std::slice::from_raw_parts(self.ptr.as_ptr().add(1), len) }
        }
    }
}

const _: () = {
    assert!(
        size_of::<U64Prefixed<'static>>() == size_of::<usize>()
            && align_of::<U64Prefixed<'static>>() == size_of::<usize>()
    );
    assert!(
        size_of::<Option<U64Prefixed<'static>>>() == size_of::<usize>()
            && align_of::<Option<U64Prefixed<'static>>>() == size_of::<usize>()
    );
};

/// View a slice of stationary [`ArenaNode<'id, T>`] handles as `&[&'id T]` with
/// zero allocation and zero copying.
#[inline(always)]
pub fn arena_nodes_as_refs<'s, 'id, T: 'id>(nodes: &'s [ArenaNode<'id, T>]) -> &'s [&'id T] {
    const {
        assert!(
            size_of::<ArenaNode<'_, T>>() == size_of::<&T>()
                && align_of::<ArenaNode<'_, T>>() == align_of::<&T>()
        );
    }
    if nodes.is_empty() {
        return &[];
    }
    // SAFETY: `ArenaNode<'id, T>` is `#[repr(transparent)]` over `NonNull<T>`
    // addressing a live shareable `T` in the monotonic `'id` arena, matching
    // `&'id T`'s exact representation and validity invariant.
    unsafe { std::slice::from_raw_parts(nodes.as_ptr().cast::<&'id T>(), nodes.len()) }
}

/// An owned monotonic `Arena` that never rewinds and never lends `&mut Arena`.
/// Safe handles (`arena_ref`, `monotonic`) can allocate concurrently through
/// shared borrows because each allocation touches only the arena header for
/// the duration of the bump-pointer update and returns references into
/// disjoint heap slabs that live until this storage drops.
#[repr(transparent)]
pub struct MonotonicArenaStorage(std::cell::UnsafeCell<Arena>);

const _: () = assert!(size_of::<MonotonicArenaStorage>() == size_of::<Arena>());

impl MonotonicArenaStorage {
    #[inline(always)]
    pub fn new() -> Self {
        Self(std::cell::UnsafeCell::new(Arena::new()))
    }

    /// The storage's monotonic handle, branded with this exclusive borrow.
    ///
    /// The borrow is the brand `'id`, and a brand promises one thing: every
    /// record that a value of brand `'id` (a handle, a node, a reference or a
    /// same-brand link) can reach stays live, in place and unrewound at
    /// least until `'id` ends. The borrow keeps that promise: while it lasts
    /// the storage cannot be dropped, moved, rewound or minted again, and
    /// when it ends every value of brand `'id` is dead, and the storage
    /// offers no route back to a record of an ended brand. A brand does not
    /// name a storage: two storages borrowed for one region share its brand,
    /// and a link from one into the other is sound because both outlive the
    /// brand (finding S-A7; re-review q1b):
    ///
    /// ```
    /// use urc_memory::arena_h::{ArenaNode, MonotonicArena, MonotonicArenaStorage};
    /// use urc_memory::arena_link::SameArenaLink;
    /// struct Holder {
    ///     link: SameArenaLink<u64>,
    /// }
    /// fn link<'id>(a: MonotonicArena<'id>, b: MonotonicArena<'id>) -> ArenaNode<'id, Holder> {
    ///     let holder = a.alloc_node(Holder { link: SameArenaLink::null() }).unwrap();
    ///     holder.set_same_link(|h| &h.link, Some(b.alloc_node(7_u64).unwrap()));
    ///     holder
    /// }
    /// let (mut sa, mut sb) = (MonotonicArenaStorage::new(), MonotonicArenaStorage::new());
    /// let holder = link(sa.monotonic(), sb.monotonic());
    /// assert_eq!(*holder.get_same_link(|h| &h.link).unwrap().as_ref(), 7);
    /// ```
    ///
    /// Either storage stays borrowed for the whole brand, so neither can be
    /// dropped while a value of the brand is live:
    ///
    /// ```compile_fail,E0505
    /// use urc_memory::arena_h::{ArenaNode, MonotonicArena, MonotonicArenaStorage};
    /// use urc_memory::arena_link::SameArenaLink;
    /// struct Holder {
    ///     link: SameArenaLink<u64>,
    /// }
    /// fn link<'id>(a: MonotonicArena<'id>, b: MonotonicArena<'id>) -> ArenaNode<'id, Holder> {
    ///     let holder = a.alloc_node(Holder { link: SameArenaLink::null() }).unwrap();
    ///     holder.set_same_link(|h| &h.link, Some(b.alloc_node(7_u64).unwrap()));
    ///     holder
    /// }
    /// let (mut sa, mut sb) = (MonotonicArenaStorage::new(), MonotonicArenaStorage::new());
    /// let holder = link(sa.monotonic(), sb.monotonic());
    /// drop(sb);
    /// let _ = holder.get_same_link(|h| &h.link);
    /// ```
    ///
    /// Two handles of one storage at once are rejected:
    ///
    /// ```compile_fail,E0499
    /// use urc_memory::arena_h::MonotonicArenaStorage;
    /// let mut storage = MonotonicArenaStorage::new();
    /// let long = storage.monotonic().alloc_node(1u64).unwrap();
    /// let short = storage.monotonic(); // a second, shorter brand
    /// let _ = short.own_ref(long.as_ref());
    /// ```
    ///
    /// and a node or reference cannot outlive the brand it came from:
    ///
    /// ```compile_fail,E0499
    /// use urc_memory::arena_h::MonotonicArenaStorage;
    /// let mut storage = MonotonicArenaStorage::new();
    /// let kept: &u64 = storage.monotonic().alloc_node(1u64).unwrap().as_ref();
    /// let again = storage.monotonic();
    /// let _ = again.own_ref(kept);
    /// ```
    ///
    /// The storage cannot be read while a handle is live either; read the
    /// handle's own `bytes_reserved` instead:
    ///
    /// ```compile_fail,E0502
    /// use urc_memory::arena_h::MonotonicArenaStorage;
    /// let mut storage = MonotonicArenaStorage::new();
    /// let arena = storage.monotonic();
    /// let _ = storage.bytes_reserved();
    /// let _ = arena.alloc_node(1u64);
    /// ```
    #[inline(always)]
    pub fn monotonic(&mut self) -> MonotonicArena<'_> {
        // SAFETY: MonotonicArena::new's contract for the brand `'id`, which is
        // this exclusive borrow. The storage owns the Arena, so for all of
        // `'id` it is live and unmoved, nothing rewinds it, and no reference
        // to its record exists (bytes_reserved needs `&self`). A value of
        // brand `'id` reaches only records allocated in this arena during
        // `'id` (the storage offers no route to records of an ended brand),
        // or records of other arenas that carry the same brand and so keep
        // the same promise.
        unsafe { MonotonicArena::new(self.0.get()) }
    }

    #[inline(always)]
    pub fn bytes_reserved(&self) -> usize {
        // SAFETY: `&self` excludes the `&mut self` that every handle of the
        // storage borrows, so no handle is live and nothing else borrows the
        // header.
        unsafe { (*self.0.get()).bytes_reserved() }
    }
}

impl Default for MonotonicArenaStorage {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

/// A copyable handle to a monotonic (non-rewindable) arena branded with
/// invariant lifetime `'id`. Every `ArenaNode<'id, T>` minted here is live,
/// stationary, and never mutably borrowed after publication for `'id`, so
/// `ArenaNode::set_link` can safely link records whose targets outlive `'id`.
#[repr(transparent)]
pub struct MonotonicArena<'id> {
    arena: NonNull<Arena>,
    _brand: PhantomData<fn(&'id ()) -> &'id ()>,
}

impl Clone for MonotonicArena<'_> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for MonotonicArena<'_> {}

impl<'id, T: 'id> super::arena_slice::ArenaCellSlice<'id, T> {
    /// Project element `index` of this monotonic `'id` arena slice as a
    /// stationary [`ArenaNode<'id, T>`] so its interior links can be published
    /// safely.
    #[inline(always)]
    pub fn node_at(self, index: usize) -> ArenaNode<'id, T> {
        let slice = self.as_slice();
        let Some(elem) = slice.get(index) else {
            super::node::index_out_of_bounds()
        };
        ArenaNode {
            ptr: NonNull::from(elem),
            _brand: PhantomData,
        }
    }
}

/// The hash of an [`ArenaSliceMap`] key: the caller's tag and the elements,
/// lent for the call only.
pub trait SliceKeyHash<Tag, E>: Default {
    fn hash(&self, tag: &Tag, elements: &[E]) -> u64;
}

/// An [`ArenaSliceMap`] key: the caller's tag and a handle over elements that
/// the map alone forms, over a probe's borrowed elements for one lookup or
/// over the map's own arena copy. The type is private and the map lends its
/// keys to no caller code but `Tag`'s and `E`'s `PartialEq` and the
/// [`SliceKeyHash`], which receive references for one call, so no copy of
/// the handle reaches safe code (finding S-A6). The C++ key has this layout
/// (a pointer-sized tag, then the pointer and count).
#[repr(C)]
struct SliceKey<Tag, E> {
    tag: Tag,
    elements: super::arena_slice::Slice<E>,
}

// The C++ key's size, with a pointer tag (constant_memo's ConstantCallKey).
const _: () = assert!(size_of::<SliceKey<*const u8, u64>>() == 3 * size_of::<usize>());

impl<Tag: Copy, E> Clone for SliceKey<Tag, E> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<Tag: Copy, E> Copy for SliceKey<Tag, E> {}

impl<Tag, E> CppDefault for SliceKey<Tag, E> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<Tag: PartialEq, E: PartialEq> PartialEq for SliceKey<Tag, E> {
    fn eq(&self, other: &Self) -> bool {
        if self.tag != other.tag || self.elements.len() != other.elements.len() {
            return false;
        }
        for (value, other_value) in self
            .elements
            .as_slice()
            .iter()
            .zip(other.elements.as_slice())
        {
            if value != other_value {
                return false;
            }
        }
        true
    }
}

/// The FlatMap hash of a [`SliceKey`]: the caller's [`SliceKeyHash`] over the
/// key's tag and elements.
#[derive(Default)]
struct SliceKeyHasher<H>(H);

impl<Tag, E, H: SliceKeyHash<Tag, E>> super::flat_map_h::FlatMapHash<SliceKey<Tag, E>>
    for SliceKeyHasher<H>
{
    #[inline(always)]
    fn hash(&self, key: &SliceKey<Tag, E>) -> u64 {
        self.0.hash(&key.tag, key.elements.as_slice())
    }
}

/// A FlatMap from a tag and a run of elements to a value, which copies each
/// inserted run into a private, non-rewindable [`Arena`] owned alongside the
/// map (exact drop order: `calls` before `arena`), as the C++ memo of a call's
/// argument words does.
///
/// Callers never see a key: lookups and inserts take the tag and the
/// elements, so the slice handle inside a key cannot outlive what it covers.
/// The keys' closures of earlier versions handed out that handle:
///
/// ```compile_fail,E0599
/// use urc_memory::arena_h::{ArenaSliceMap, SliceKeyHash};
/// #[derive(Default)]
/// struct H;
/// impl SliceKeyHash<u64, u64> for H {
///     fn hash(&self, tag: &u64, elements: &[u64]) -> u64 {
///         *tag ^ elements.len() as u64
///     }
/// }
/// let mut map = ArenaSliceMap::<u64, u64, u32, H>::new();
/// let mut kept = None;
/// let _ = map.get_with_slice(&[1, 2, 3], |slice| {
///     kept = Some(slice);
///     1
/// });
/// ```
pub struct ArenaSliceMap<Tag, E, V, H>
where
    Tag: Copy + PartialEq,
    E: Copy + PartialEq,
    V: Copy + CppDefault,
    H: SliceKeyHash<Tag, E>,
{
    calls: super::flat_map_h::FlatMap<SliceKey<Tag, E>, V, SliceKeyHasher<H>>,
    arena: Arena,
}

impl<Tag, E, V, H> Default for ArenaSliceMap<Tag, E, V, H>
where
    Tag: Copy + PartialEq,
    E: Copy + PartialEq,
    V: Copy + CppDefault,
    H: SliceKeyHash<Tag, E>,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<Tag, E, V, H> ArenaSliceMap<Tag, E, V, H>
where
    Tag: Copy + PartialEq,
    E: Copy + PartialEq,
    V: Copy + CppDefault,
    H: SliceKeyHash<Tag, E>,
{
    pub fn new() -> Self {
        Self {
            calls: super::flat_map_h::FlatMap::new(),
            arena: Arena::new(),
        }
    }

    #[inline(always)]
    pub fn size(&self) -> usize {
        self.calls.size()
    }

    /// Look up by a temporary borrowed `elements` slice without copying it
    /// into the private arena.
    #[inline(always)]
    pub fn get(&mut self, tag: Tag, elements: &[E]) -> Option<V> {
        let len = u32::try_from(elements.len()).ok()?;
        let slice = if len == 0 {
            super::arena_slice::Slice::none()
        } else {
            // SAFETY: `slice` borrows `elements` strictly for this `find_mut`
            // probe, which hashes and compares keys without retaining it; the
            // key is private, so no copy of `slice` reaches other code.
            unsafe { super::arena_slice::Slice::from_raw_parts(elements.as_ptr().cast_mut(), len) }
        };
        let key = SliceKey {
            tag,
            elements: slice,
        };
        self.calls.find_mut(&key).copied()
    }

    pub fn insert(&mut self, tag: Tag, elements: &[E], value: &V) -> Result<(), BadAlloc> {
        if elements.len() > u32::MAX as usize {
            super::node::slice_len_overflow();
        }
        let copied = self.arena.copy_elements(elements)?;
        // SAFETY: `copy_elements` initialized `elements.len()` items in this
        // private, never-rewound arena which drops after `self.calls`, and
        // the key holding the handle stays inside `self.calls`.
        let slice =
            unsafe { super::arena_slice::Slice::from_raw_parts(copied, elements.len() as u32) };
        let stored = SliceKey {
            tag,
            elements: slice,
        };
        self.calls.insert(&stored, value)
    }
}

/// Non-readable token representing the final stationary address of an
/// uninitialized [`MonotonicSlot<'id, T>`], usable solely to build
/// self-referential links inside the value written into that slot.
#[repr(transparent)]
pub struct SelfSlot<'id, T> {
    ptr: NonNull<T>,
    _brand: PhantomData<fn(&'id ()) -> &'id ()>,
}

impl<T> Clone for SelfSlot<'_, T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for SelfSlot<'_, T> {}

impl<'id, T: 'id> SelfSlot<'id, T> {
    #[inline(always)]
    pub(crate) const fn as_ptr(self) -> *const T {
        self.ptr.as_ptr().cast_const()
    }

    /// OPEN (findings S-A1/S-A2, not closed): the link is readable through
    /// `RequiredCellLink::get` before the slot is written, never written if
    /// the build fails, and carries no lifetime, so it can be read inside the
    /// build closure or kept past the arena. The type table's first record has
    /// no other valid target, so a sound form needs a checked or relative
    /// `get` (priced on `Type::unqualified_type`) or a change in how the
    /// compiler builds a `Type`; see the harden2 report.
    #[inline(always)]
    pub fn as_required_cell_link(self) -> super::arena_link::RequiredCellLink<T> {
        // SAFETY: NOT upheld for every safe caller (see above). `self.ptr`
        // is initialized before the enclosing `write_draft_with_self` publishes
        // `ArenaNode<'id, T>` when the build neither reads nor keeps the link.
        unsafe { super::arena_link::RequiredCellLink::new(self.ptr.as_ptr()) }
    }
}

/// Fresh uninitialized storage in a monotonic `'id` arena, initialized once.
pub struct MonotonicSlot<'id, T> {
    slot: &'id mut MaybeUninit<T>,
    _brand: PhantomData<fn(&'id ()) -> &'id ()>,
}

impl<'id, T> MonotonicSlot<'id, T> {
    #[inline(always)]
    pub fn write_node(self, value: T) -> ArenaNode<'id, T> {
        let written: &mut T = self.slot.write(value);
        ArenaNode {
            ptr: NonNull::from(written),
            _brand: PhantomData,
        }
    }

    /// Initialize this slot from an `'id`-branded [`DraftVal<'id, T>`] (such as
    /// an `Identifier` containing a `HashedSpelling` copied into the same arena).
    #[inline(always)]
    pub fn write_draft(self, value: super::node::DraftVal<'id, T>) -> ArenaNode<'id, T>
    where
        T: 'id,
    {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        let raw = self.slot.as_mut_ptr();
        // SAFETY: `self.slot` is unique aligned storage for `T` in `'id`;
        // `DraftVal<'id, T>` is `#[repr(transparent)]` over `T`.
        unsafe {
            raw.cast::<super::node::DraftVal<'id, T>>().write(value);
            ArenaNode::from_ptr(raw)
        }
    }

    /// Initialize this slot in a single write from a `'id`-branded
    /// [`DraftVal<'id, T>`] built with its future stationary [`SelfSlot<'id, T>`].
    #[inline(always)]
    pub fn write_draft_with_self(
        self,
        build: impl FnOnce(SelfSlot<'id, T>) -> super::node::DraftVal<'id, T>,
    ) -> ArenaNode<'id, T>
    where
        T: 'id,
    {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        let raw = self.slot.as_mut_ptr();
        // SAFETY: `self.slot` is a unique `&mut MaybeUninit<T>`, hence nonnull.
        let ptr = unsafe { NonNull::new_unchecked(raw) };
        let token = SelfSlot {
            ptr,
            _brand: PhantomData,
        };
        let value = build(token);
        // SAFETY: `DraftVal<'id, T>` is `#[repr(transparent)]` over `T`;
        // writing directly through `raw` without re-borrowing `self.slot`
        // preserves `token`'s Stacked/Tree Borrows provenance.
        unsafe { raw.cast::<super::node::DraftVal<'id, T>>().write(value) };
        ArenaNode {
            ptr,
            _brand: PhantomData,
        }
    }

    #[inline(always)]
    pub fn write_erased<E: EraseInArena<'id, Stored = T>>(self, value: E) -> ArenaNode<'id, T> {
        const {
            assert!(size_of::<E>() == size_of::<T>());
            assert!(align_of::<E>() == align_of::<T>());
            assert!(!needs_drop::<T>());
        }
        let raw = self.slot.as_mut_ptr();
        // SAFETY: `raw` is exclusively owned uninitialized aligned storage for
        // `T` in the `'id` arena; EraseInArena guarantees `E` has the exact
        // layout of `T`, and `ArenaNode` never lends `&mut T` or moves `T` out.
        unsafe {
            raw.cast::<E>().write(value);
        }
        ArenaNode {
            // SAFETY: `raw` came from `&mut MaybeUninit<T>`, hence nonnull.
            ptr: unsafe { NonNull::new_unchecked(raw) },
            _brand: PhantomData,
        }
    }
}

/// Handle to a stationary, non-Drop record allocated in a monotonic `'id` arena.
/// Invariant in `'id` so links written into this record can only point to targets
/// living at least as long as `'id`.
macro_rules! arena_node_tagged_setter {
    ($method:ident, $raw_method:ident, $arm:ident) => {
        #[inline(always)]
        pub fn $method<'t: 'id, H0, H1, Tail, N0, P0, P1, P2, P3, P4, P5, P6, P7, G0>(
            self,
            field: impl for<'h> FnOnce(
                &'h T,
            ) -> &'h crate::arena_link::TaggedWordCell<
                H0,
                H1,
                Tail,
                N0,
                P0,
                P1,
                P2,
                P3,
                P4,
                P5,
                P6,
                P7,
                G0,
            >,
            target: Option<&'t $arm>,
        ) {
            self.as_in_arena().$method(field, target);
        }
    };
}

macro_rules! in_arena_tagged_setter {
    ($method:ident, $raw_method:ident, $arm:ident) => {
        #[inline(always)]
        pub fn $method<'t: 'id, H0, H1, Tail, N0, P0, P1, P2, P3, P4, P5, P6, P7, G0>(
            self,
            field: impl for<'h> FnOnce(
                &'h T,
            ) -> &'h crate::arena_link::TaggedWordCell<
                H0,
                H1,
                Tail,
                N0,
                P0,
                P1,
                P2,
                P3,
                P4,
                P5,
                P6,
                P7,
                G0,
            >,
            target: Option<&'t $arm>,
        ) {
            let holder = self.holder;
            let slot = field(holder);
            check_field_in_holder(holder, slot);
            let target_ptr = target.map_or(ptr::null(), ptr::from_ref);
            // SAFETY: `slot` lies inside this stationary `'id` record and
            // `target` is null or a live shareable reference for `'t: 'id`.
            unsafe { slot.$raw_method(target_ptr) };
        }
    };
}

/// Proof that `&'id T` physically resides inside the monotonic `'id` arena.
///
/// Unlike [`ArenaNode<'id, T>`], `InArena<'id, T>` carries only `&'id T`
/// provenance (not whole-record derived/extended provenance), so it cannot
/// downcast or read `extended_extra`. It safely permits writing `Cell`-backed
/// links, tagged cells, and arena slices into `&'id T`.
#[repr(transparent)]
pub struct InArena<'id, T> {
    holder: &'id T,
    _brand: PhantomData<fn(&'id ()) -> &'id ()>,
}

impl<T> Clone for InArena<'_, T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for InArena<'_, T> {}

impl<'id, T: 'id> std::ops::Deref for InArena<'id, T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        self.holder
    }
}

type BrandedRef<'id, T> = PhantomData<(&'id T, fn(&'id ()) -> &'id ())>;
#[repr(transparent)]
pub struct ArenaNode<'id, T> {
    ptr: NonNull<T>,
    _brand: BrandedRef<'id, T>,
}

impl<T> Clone for ArenaNode<'_, T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for ArenaNode<'_, T> {}

impl<T> PartialEq for ArenaNode<'_, T> {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        self.ptr == other.ptr
    }
}
impl<T> Eq for ArenaNode<'_, T> {}

impl<T> CppDefault for ArenaNode<'_, T> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<T> CppDefault for Option<ArenaNode<'_, T>> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<'id, B: 'id, E: 'id> ArenaNode<'id, ExtendedRecord<B, E>> {
    /// Project an arena node holding an [`ExtendedRecord<B, E>`] to its
    /// embedded `B` at offset 0, retaining full allocation provenance in `'id`.
    #[inline(always)]
    pub fn base_node(self) -> ArenaNode<'id, B> {
        const {
            assert!(std::mem::offset_of!(ExtendedRecord<B, E>, base) == 0);
        }
        ArenaNode {
            ptr: self.ptr.cast::<B>(),
            _brand: PhantomData,
        }
    }
}

type TagTypes<B, E> = PhantomData<fn(B, E) -> (B, E)>;
/// Sealed 1-byte tag member of a base record `B` distinguishing a plain `B`
/// from the head of an extended [`ExtendedRecord<B, E>`], whose tag equals
/// `EXT`.
///
/// The tag's type names the record `B` it sits in and the extension `E`, so
/// a reader cannot choose `E` ([`super::derived::GraphRef::extended_extra`]
/// infers it from the tag). Safe code never holds a tag equal to `EXT`:
/// [`Self::new_base`] refuses it, the type is neither `Copy` nor `Clone`, and
/// only the extended allocators write `EXT`, into the projected tag of the
/// base they just placed at the head of a fresh `ExtendedRecord<B, E>`.
///
/// ```compile_fail,E0599
/// use urc_memory::arena_h::ExtTag;
/// struct Base { tag: ExtTag<Base, u64, 1> }
/// fn copy(b: &Base) -> ExtTag<Base, u64, 1> { b.tag.clone() }
/// ```
///
/// ```compile_fail,E0507
/// use urc_memory::arena_h::ExtTag;
/// struct Base { tag: ExtTag<Base, u64, 1> }
/// fn copy(b: &Base) -> ExtTag<Base, u64, 1> { b.tag }
/// ```
///
/// ```compile_fail,E0308
/// use urc_memory::arena_h::{ArenaNode, ExtTag};
/// struct Base { tag: ExtTag<Base, u64, 1> }
/// fn pick(node: ArenaNode<'_, Base>) -> Option<&[u64; 8]> {
///     node.extended_extra(|b| &b.tag) // the tag says `u64`
/// }
/// ```
///
/// ```compile_fail,E0080
/// use urc_memory::arena_h::ExtTag;
/// struct Base { tag: ExtTag<Base, u64, 0> }
/// const TAG: ExtTag<Base, u64, 0> = ExtTag::new_base(1); // zeroed bytes would read as extended
/// ```
///
/// The tag is invariant in `B` and `E`: a covariant tag would let the sealing
/// projection coerce `&ExtTag<B, &'static X, _>` to the allocator's
/// `&ExtTag<B, &'short X, _>`, and the reader would get `&'static X` back.
///
/// ```compile_fail
/// // (fails with "lifetime may not live long enough", which has no code)
/// use urc_memory::arena_h::{ArenaNode, ExtTag, MonotonicArena};
/// struct B { tag: ExtTag<B, &'static u8, 1> }
/// fn plant<'id, 's: 'id>(arena: MonotonicArena<'id>, local: &'s u8) -> ArenaNode<'id, B> {
///     arena.alloc_extended::<B, &'s u8, 1>(|| B { tag: ExtTag::new_base(0) }, |b| &b.tag, local)
///         .unwrap()
/// }
/// ```
#[repr(transparent)]
pub struct ExtTag<B, E, const EXT: u8>(u8, TagTypes<B, E>);

impl<B, E, const EXT: u8> ExtTag<B, E, EXT> {
    /// A plain (not extended) tag holding `raw`; `raw == EXT` panics (and
    /// fails to compile in a constant).
    #[inline(always)]
    pub const fn new_base(raw: u8) -> Self {
        const { assert!(EXT != 0, "a zeroed record must not read as extended") };
        assert!(raw != EXT, "extended tag requires ArenaRef::alloc_extended");
        Self(raw, PhantomData)
    }

    #[inline(always)]
    pub const fn raw(&self) -> u8 {
        self.0
    }
}

impl<B, E, const EXT: u8> PartialEq for ExtTag<B, E, EXT> {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<B, E, const EXT: u8> Eq for ExtTag<B, E, EXT> {}

impl<B, E, const EXT: u8> std::fmt::Debug for ExtTag<B, E, EXT> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ExtTag").field(&self.0).finish()
    }
}

/// Writes `EXT` into the tag `tag` projects from the base at `base`.
///
/// # Safety
/// `base` addresses a completely written `B` at the head of fresh, aligned
/// `ExtendedRecord<B, E>` storage whose `extra` is written, that nothing has
/// published yet and that no live reference covers.
#[inline(always)]
unsafe fn seal_ext_tag<B, E, const EXT: u8>(
    base: *mut B,
    tag: impl for<'h> FnOnce(&'h B) -> &'h ExtTag<B, E, EXT>,
) {
    const { assert!(EXT != 0, "a zeroed record must not read as extended") };
    // SAFETY: the caller's contract: `base` is a written `B` no one else
    // references; this shared borrow ends before the write below.
    let holder: &B = unsafe { &*base };
    let slot = tag(holder);
    check_field_in_holder(holder, slot);
    let offset = ptr::from_ref(slot).addr() - ptr::from_ref(holder).addr();
    // SAFETY: `slot` is a `#[repr(transparent)]` `u8` tag inside `*base`
    // (checked above), written through the allocation's own pointer while
    // no reference into the record is live.
    unsafe { base.cast::<u8>().add(offset).write(EXT) };
}

/// Exact `#[repr(C)]` base-plus-extra record allocated by [`ArenaRef::alloc_extended`].
#[repr(C)]
pub struct ExtendedRecord<B, E> {
    pub base: B,
    pub extra: E,
}

type BrandedSlice<'id, T> = PhantomData<(&'id [T], fn(&'id ()) -> &'id ())>;
/// Exact 16-byte growable arena buffer (`{ ptr, len, cap }`) branded to a
/// monotonic arena `'id` (C++ `Checkpoints` in `lookup.h`).
#[repr(C)]
pub struct ArenaGrowBuf<'id, T: Copy> {
    data: *mut T,
    len: u32,
    cap: u32,
    _brand: BrandedSlice<'id, T>,
}

impl<T: Copy> Clone for ArenaGrowBuf<'_, T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: Copy> Copy for ArenaGrowBuf<'_, T> {}

impl<T: Copy> Default for ArenaGrowBuf<'_, T> {
    #[inline(always)]
    fn default() -> Self {
        Self::empty()
    }
}

impl<T: Copy> CppDefault for ArenaGrowBuf<'_, T> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<'id, T: Copy + 'id> ArenaGrowBuf<'id, T> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self {
            data: ptr::null_mut(),
            len: 0,
            cap: 0,
            _brand: PhantomData,
        }
    }

    #[inline(always)]
    pub const fn len(&self) -> u32 {
        self.len
    }

    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The written prefix, as cells: the buffer is `Copy`, and every copy
    /// appends into the same spare capacity, so an element under a view can
    /// be rewritten through another copy (finding S-A4). A shared `&'id [T]`
    /// would make that a write under a live shared reference:
    ///
    /// ```compile_fail,E0308
    /// use urc_memory::arena_h::{ArenaGrowBuf, MonotonicArenaStorage};
    /// let mut storage = MonotonicArenaStorage::new();
    /// let arena = storage.monotonic();
    /// let mut a = ArenaGrowBuf::<u64>::empty();
    /// a.append_in(arena, &[1]).unwrap();
    /// let frozen: &[u64] = a.as_slice();
    /// ```
    #[inline(always)]
    pub fn as_slice(&self) -> &'id [std::cell::Cell<T>] {
        if self.len == 0 {
            &[]
        } else {
            // SAFETY: `append_in` initialized `self.len` elements in monotonic
            // arena `'id`, which stays live for `'id`. `Cell<T>` has `T`'s
            // layout, and the cells admit the writes other copies of this
            // buffer make through `data` while the view is live.
            unsafe { std::slice::from_raw_parts(self.data.cast(), self.len as usize) }
        }
    }

    #[inline(always)]
    pub fn last(&self) -> Option<T> {
        self.as_slice().last().map(std::cell::Cell::get)
    }

    /// Append `items` into this buffer, growing in `arena` with exact C++
    /// capacity policy `16.max((len + items.len()) * 2)`.
    pub fn append_in(&mut self, arena: MonotonicArena<'id>, items: &[T]) -> Result<(), BadAlloc> {
        let add = u32::try_from(items.len()).map_err(|_| BadAlloc)?;
        if add == 0 {
            return Ok(());
        }
        let needed = self.len.checked_add(add).ok_or(BadAlloc)?;
        if needed > self.cap {
            let new_cap = 16usize.max((needed as usize).checked_mul(2).ok_or(BadAlloc)?);
            let new_cap_u32 = u32::try_from(new_cap).map_err(|_| BadAlloc)?;
            let storage = arena.as_arena_ref().allocate_array_uninit::<T>(new_cap)?;
            let raw = storage.as_mut_ptr().cast::<T>();
            if self.len != 0 {
                // SAFETY: existing `self.len` elements are initialized and
                // disjoint from the fresh arena allocation.
                unsafe { ptr::copy_nonoverlapping(self.data, raw, self.len as usize) };
            }
            self.data = raw;
            self.cap = new_cap_u32;
        }
        // SAFETY: `self.len + add <= self.cap`, and `items` is disjoint from
        // the freshly reserved tail of `self.data`.
        unsafe {
            ptr::copy_nonoverlapping(
                items.as_ptr(),
                self.data.add(self.len as usize),
                items.len(),
            );
        }
        self.len = needed;
        Ok(())
    }
}

const _: () = assert!(size_of::<ArenaGrowBuf<'static, u64>>() == crate::host_layout(12, 16));

/// 16-byte `#[repr(C)]` lifetime-bound slice key (`{ ptr, count }`) for safe
/// borrowed-array map keys (`DecltypeKey`, `SpecializationKey`, `SubstitutionKey`).
#[repr(C)]
pub struct KeySlice<'a, T: Copy> {
    ptr: *const T,
    count: u32,
    _life: PhantomData<&'a [T]>,
}

impl<T: Copy> Clone for KeySlice<'_, T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: Copy> Copy for KeySlice<'_, T> {}

impl<'a, T: Copy> KeySlice<'a, T> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self {
            ptr: ptr::null(),
            count: 0,
            _life: PhantomData,
        }
    }

    #[inline(always)]
    pub fn from_slice(slice: &'a [T]) -> Self {
        let count = super::node::expect_u32_len(slice.len());
        Self {
            ptr: if count == 0 {
                ptr::null()
            } else {
                slice.as_ptr()
            },
            count,
            _life: PhantomData,
        }
    }

    #[inline(always)]
    pub const fn len(&self) -> u32 {
        self.count
    }

    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }

    #[inline(always)]
    pub const fn as_ptr(&self) -> *const T {
        self.ptr
    }

    /// # Safety
    /// If `count != 0`, `ptr` points to `count` initialized `T` elements living
    /// unchanged for `'a`.
    #[inline(always)]
    pub const unsafe fn from_raw_parts(ptr: *const T, count: u32) -> Self {
        Self {
            ptr,
            count,
            _life: PhantomData,
        }
    }

    #[inline(always)]
    pub fn as_slice(&self) -> &'a [T] {
        if self.count == 0 {
            &[]
        } else {
            // SAFETY: `from_slice` / `from_raw_parts` guarantee `ptr` points to
            // `count` initialized `T` elements living for `'a`.
            unsafe { std::slice::from_raw_parts(self.ptr, self.count as usize) }
        }
    }
}

impl<'a, T> KeySlice<'a, Option<&'a T>> {
    /// Construct a `KeySlice<'a, Option<&'a T>>` directly from `&'a [&'a T]`
    /// with zero allocation and zero copying.
    #[inline(always)]
    pub fn from_ref_slice(slice: &'a [&'a T]) -> Self {
        Self::from_slice(super::arena_slice::refs_as_opt_refs(slice))
    }
}

impl<T: Copy + PartialEq> PartialEq for KeySlice<'_, T> {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}
impl<T: Copy + Eq> Eq for KeySlice<'_, T> {}

impl<T: Copy> CppDefault for KeySlice<'_, T> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const _: () = assert!(size_of::<KeySlice<'static, u64>>() == 2 * size_of::<usize>());

/// Unique arena-allocated slice of [`DraftVal<'out, T>`] elements awaiting
/// publication as an [`ArenaSlice<'out, T>`].
pub struct DraftSlice<'out, T> {
    data: *mut super::node::DraftVal<'out, T>,
    len: u32,
    _scope: PhantomData<fn(&'out ()) -> &'out ()>,
}

impl<'out, T> DraftSlice<'out, T> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self {
            data: ptr::null_mut(),
            len: 0,
            _scope: PhantomData,
        }
    }

    #[inline(always)]
    pub const fn len(&self) -> u32 {
        self.len
    }

    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline(always)]
    pub fn as_slice(&self) -> &[super::node::DraftVal<'out, T>] {
        if self.len == 0 {
            &[]
        } else {
            // SAFETY: unique initialized `'out` arena allocation of `self.len` elements.
            unsafe { std::slice::from_raw_parts(self.data, self.len as usize) }
        }
    }

    #[inline(always)]
    pub fn as_mut_slice(&mut self) -> &mut [super::node::DraftVal<'out, T>] {
        if self.len == 0 {
            &mut []
        } else {
            // SAFETY: unique initialized `'out` arena allocation of `self.len` elements.
            unsafe { std::slice::from_raw_parts_mut(self.data, self.len as usize) }
        }
    }

    #[inline(always)]
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, super::node::DraftVal<'out, T>> {
        self.as_mut_slice().iter_mut()
    }

    /// Consume this unique draft slice and publish it as an immutable [`ArenaSlice<'out, T>`].
    #[inline(always)]
    pub fn publish(self) -> super::arena_slice::ArenaSlice<'out, T> {
        // SAFETY: consuming `self` ends all exclusive borrows; the `self.len`
        // elements remain live and immutable for `'out`.
        unsafe { super::arena_slice::ArenaSlice::from_raw_parts(self.data.cast::<T>(), self.len) }
    }

    /// Consume this unique draft slice and publish it as a shared `&'out [T]`.
    #[inline(always)]
    pub fn publish_slice(self) -> &'out [T] {
        if self.len == 0 {
            &[]
        } else {
            // SAFETY: consuming `self` ends all exclusive borrows; `self.len`
            // initialized elements live for `'out`.
            unsafe { std::slice::from_raw_parts(self.data.cast::<T>(), self.len as usize) }
        }
    }

    /// Consume this unique draft slice and publish it as an invariant
    /// [`ArenaCellSlice<'out, T>`].
    #[inline(always)]
    pub fn publish_cell_slice(self) -> super::arena_slice::ArenaCellSlice<'out, T> {
        if self.len == 0 {
            super::arena_slice::ArenaCellSlice::empty()
        } else {
            // SAFETY: consuming `self` ends all exclusive borrows; `self.len`
            // initialized elements live directly in `'out`.
            unsafe {
                super::arena_slice::ArenaCellSlice::from_raw_parts(self.data.cast::<T>(), self.len)
            }
        }
    }
}

impl<'out, E> DraftSlice<'out, super::node::OptChild<E>> {
    #[inline(always)]
    pub fn set_child<'t: 'out>(&mut self, index: usize, target: Option<super::node::Node<'t, E>>) {
        let Some(slot) = self.as_mut_slice().get_mut(index) else {
            super::node::index_out_of_bounds()
        };
        slot.set_child(|x| x, target);
    }
}

impl<'out, E> DraftSlice<'out, super::node::OptRef<E>> {
    #[inline(always)]
    pub fn set_ref<'t: 'out>(&mut self, index: usize, target: Option<super::node::RefNode<'t, E>>) {
        let Some(slot) = self.as_mut_slice().get_mut(index) else {
            super::node::index_out_of_bounds()
        };
        slot.set_ref(|x| x, target);
    }
}

impl<'out, E> DraftSlice<'out, super::node::Child<E>> {
    #[inline(always)]
    pub fn set_child_req<'t: 'out>(&mut self, index: usize, target: super::node::Node<'t, E>) {
        let Some(slot) = self.as_mut_slice().get_mut(index) else {
            super::node::index_out_of_bounds()
        };
        slot.set_child_req(|x| x, target);
    }
}

/// Scoped handle passed to [`DiscardArena::discard_scope`] carrying a rank-2
/// `'tmp` arena lifetime together with the well-formedness witness `'out: 'tmp`,
/// so outer `'out` nodes and slices can be read/cloned inside the discard scope
/// while no `'tmp` allocation can escape it.
pub struct DiscardScope<'tmp, 'out> {
    arena: DiscardArena<'tmp>,
    _outlives: PhantomData<&'tmp &'out ()>,
}

impl<'tmp> std::ops::Deref for DiscardScope<'tmp, '_> {
    type Target = DiscardArena<'tmp>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.arena
    }
}

impl<'tmp> std::ops::DerefMut for DiscardScope<'tmp, '_> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.arena
    }
}

/// An arena handle branded with invariant lifetime `'out` that is monotonic
/// outside [`DiscardArena::discard_scope`], where a rank-2 `'tmp` sub-scope
/// allocates scratch nodes and rewinds on `Ok` exit (leaving allocations intact
/// on `Err`, matching C++ `SyntaxCloner::pattern_packs`).
pub struct DiscardArena<'out> {
    arena: NonNull<Arena>,
    _brand: PhantomData<fn(&'out ()) -> &'out ()>,
}

type ChildScope<'out, C> = PhantomData<(fn(&'out ()) -> &'out (), fn(C) -> C)>;
/// Storage reserved for a record that is its base and one child
/// ([`DiscardArena::reserve_derived_with_child`]): zeroed, its base written,
/// its child not yet. Not `Copy`; dropping it abandons the storage.
pub struct ReservedWithChild<'out, T, C> {
    ptr: NonNull<T>,
    _scope: ChildScope<'out, C>,
}

impl<'out, T: super::node::DerivedNode + 'out, C> ReservedWithChild<'out, T, C> {
    /// Where the child goes: right after the base, the record's only other
    /// member.
    const CHILD_OFFSET: usize = {
        assert!(!needs_drop::<T>(), "arena objects are not destroyed");
        assert!(
            T::LAYOUT_STATED,
            "alloc_derived_with_child requires a record whose layout is stated"
        );
        let aligned_base = (size_of::<T::Base>() + align_of::<super::node::Child<C>>() - 1)
            & !(align_of::<super::node::Child<C>>() - 1);
        assert!(
            size_of::<T>() == aligned_base + size_of::<super::node::Child<C>>(),
            "alloc_derived_with_child requires T to contain only Base and Child<C>"
        );
        aligned_base
    };

    /// Write `child` into the reserved record's child member, which
    /// `child_field` must name, and lend the record as a draft.
    #[inline(always)]
    pub fn complete<'t: 'out>(
        self,
        child_field: impl for<'h> FnOnce(&'h T) -> &'h super::node::Child<C>,
        child: super::node::Node<'t, C>,
    ) -> super::node::DraftNode<'out, T> {
        let child_offset = Self::CHILD_OFFSET;
        let ptr = self.ptr.as_ptr();
        // SAFETY: the reservation owns its zeroed `size_of::<T>()` storage,
        // which nothing else addresses, with `T::Base::ZEROED` at offset 0;
        // `Child::new(child)` at `child_offset` (in bounds and aligned:
        // `CHILD_OFFSET`) initializes the record's only other member, so `T`
        // is initialized; `child_field` is verified to project to
        // `child_offset` before the draft is lent, and consuming `self` gives
        // the draft the only access.
        unsafe {
            ptr.cast::<u8>()
                .add(child_offset)
                .cast::<super::node::Child<C>>()
                .write(super::node::Child::new(child.as_ptr()));
            let actual = super::node::draft_field_offset(&*ptr, child_field);
            assert!(
                actual == child_offset,
                "child_field must lie immediately after Base"
            );
            super::node::DraftNode::from_ptr(self.ptr)
        }
    }
}

/// # Safety
/// `arena` points to a live, non-aliasing `Arena` that stays unrewound for `'out`.
#[inline(always)]
pub(crate) unsafe fn raw_alloc_family_bare<'out, F, const TAG: u8, Flags: 'out, Facts: 'out>(
    arena: *mut Arena,
    flags: Flags,
    location: u32,
    facts: Facts,
) -> Result<super::node::FamilyDraft<'out, super::node::LocatedBase<F, Flags, Facts>>, BadAlloc>
where
    F: 'out + super::node::FamilySlot<TAG, Record = super::node::LocatedBase<F, Flags, Facts>>,
{
    type Rec<F, Flags, Facts> = super::node::LocatedBase<F, Flags, Facts>;
    const {
        assert!(
            !needs_drop::<Rec<F, Flags, Facts>>(),
            "arena objects are not destroyed"
        )
    };
    // SAFETY: caller guarantees live unrewound `'out` arena.
    let raw = unsafe {
        (*arena).allocate(
            size_of::<Rec<F, Flags, Facts>>(),
            align_of::<Rec<F, Flags, Facts>>(),
        )?
    };
    let ptr = raw.cast::<Rec<F, Flags, Facts>>();
    // SAFETY: fresh aligned `'out` storage; `TAG` matches `F::Record`.
    unsafe {
        ptr.write(super::node::LocatedBase::new_sealed(
            super::node::KindTag::from_raw(TAG),
            flags,
            location,
            facts,
        ));
        Ok(super::node::FamilyDraft::from_ptr(NonNull::new_unchecked(
            ptr,
        )))
    }
}

type RecordDraft<'id, F, Flags, Facts, Extra> = crate::node::FamilyDraft<
    'id,
    crate::node::AstRecord<crate::node::LocatedBase<F, Flags, Facts>, Extra>,
>;
/// # Safety
/// `arena` points to a live, non-aliasing `Arena` that stays unrewound for `'out`.
#[inline(always)]
pub(crate) unsafe fn raw_alloc_family<
    'out,
    F,
    const TAG: u8,
    Flags: 'out,
    Facts: 'out,
    Extra: 'out,
>(
    arena: *mut Arena,
    flags: Flags,
    location: u32,
    facts: Facts,
    extra: Extra,
) -> Result<RecordDraft<'out, F, Flags, Facts, Extra>, BadAlloc>
where
    F: 'out
        + super::node::FamilySlot<
            TAG,
            Record = super::node::AstRecord<super::node::LocatedBase<F, Flags, Facts>, Extra>,
        >,
{
    type Rec<F, Flags, Facts, Extra> =
        super::node::AstRecord<super::node::LocatedBase<F, Flags, Facts>, Extra>;
    const {
        assert!(
            !needs_drop::<Rec<F, Flags, Facts, Extra>>(),
            "arena objects are not destroyed"
        )
    };
    // SAFETY: caller guarantees live unrewound `'out` arena.
    let raw = unsafe {
        (*arena).allocate(
            size_of::<Rec<F, Flags, Facts, Extra>>(),
            align_of::<Rec<F, Flags, Facts, Extra>>(),
        )?
    };
    let ptr = raw.cast::<Rec<F, Flags, Facts, Extra>>();
    // SAFETY: fresh aligned `'out` storage; `TAG` matches `F::Record`.
    unsafe {
        ptr.write(super::node::AstRecord::new_sealed(
            super::node::LocatedBase::new_sealed(
                super::node::KindTag::from_raw(TAG),
                flags,
                location,
                facts,
            ),
            extra,
        ));
        Ok(super::node::FamilyDraft::from_ptr(NonNull::new_unchecked(
            ptr,
        )))
    }
}

type NestedRecordDraft<'id, F, Flags, Facts, E1, E2> = crate::node::FamilyDraft<
    'id,
    crate::node::AstRecord<
        crate::node::AstRecord<crate::node::LocatedBase<F, Flags, Facts>, E1>,
        E2,
    >,
>;
/// # Safety
/// `arena` points to a live, non-aliasing `Arena` that stays unrewound for `'out`.
#[inline(always)]
pub(crate) unsafe fn raw_alloc_family2<
    'out,
    F,
    const TAG: u8,
    Flags: 'out,
    Facts: 'out,
    E1: 'out,
    E2: 'out,
>(
    arena: *mut Arena,
    flags: Flags,
    location: u32,
    facts: Facts,
    e1: E1,
    e2: E2,
) -> Result<NestedRecordDraft<'out, F, Flags, Facts, E1, E2>, BadAlloc>
where
    F: 'out
        + super::node::FamilySlot<
            TAG,
            Record = super::node::AstRecord<
                super::node::AstRecord<super::node::LocatedBase<F, Flags, Facts>, E1>,
                E2,
            >,
        >,
{
    type Rec<F, Flags, Facts, E1, E2> = super::node::AstRecord<
        super::node::AstRecord<super::node::LocatedBase<F, Flags, Facts>, E1>,
        E2,
    >;
    const {
        assert!(
            !needs_drop::<Rec<F, Flags, Facts, E1, E2>>(),
            "arena objects are not destroyed"
        )
    };
    // SAFETY: caller guarantees live unrewound `'out` arena.
    let raw = unsafe {
        (*arena).allocate(
            size_of::<Rec<F, Flags, Facts, E1, E2>>(),
            align_of::<Rec<F, Flags, Facts, E1, E2>>(),
        )?
    };
    let ptr = raw.cast::<Rec<F, Flags, Facts, E1, E2>>();
    // SAFETY: fresh aligned `'out` storage; `TAG` matches `F::Record`.
    unsafe {
        ptr.write(super::node::AstRecord::new_sealed(
            super::node::AstRecord::new_sealed(
                super::node::LocatedBase::new_sealed(
                    super::node::KindTag::from_raw(TAG),
                    flags,
                    location,
                    facts,
                ),
                e1,
            ),
            e2,
        ));
        Ok(super::node::FamilyDraft::from_ptr(NonNull::new_unchecked(
            ptr,
        )))
    }
}

type SubfamilyDraft<'id, F, Flags, Facts, SubF, Lead, Tail> = crate::node::FamilyDraft<
    'id,
    crate::node::AstSubBase<crate::node::LocatedBase<F, Flags, Facts>, SubF, Lead, Tail>,
>;
/// # Safety
/// `arena` points to a live, non-aliasing `Arena` that stays unrewound for `'out`.
#[inline(always)]
pub(crate) unsafe fn raw_alloc_sub_base<
    'out,
    F,
    const TAG: u8,
    SubF,
    const SUB_TAG: u8,
    Flags: 'out,
    Facts: 'out,
    Lead: 'out,
    Tail: 'out,
>(
    arena: *mut Arena,
    flags: Flags,
    location: u32,
    facts: Facts,
    lead: Lead,
    tail: Tail,
) -> Result<SubfamilyDraft<'out, F, Flags, Facts, SubF, Lead, Tail>, BadAlloc>
where
    F: 'out
        + super::node::FamilySlot<
            TAG,
            Record = super::node::AstSubBase<
                super::node::LocatedBase<F, Flags, Facts>,
                SubF,
                Lead,
                Tail,
            >,
        >,
    SubF: 'out
        + super::node::FamilySlot<
            SUB_TAG,
            Record = super::node::AstSubBase<
                super::node::LocatedBase<F, Flags, Facts>,
                SubF,
                Lead,
                Tail,
            >,
        >,
{
    type Rec<F, SubF, Flags, Facts, Lead, Tail> =
        super::node::AstSubBase<super::node::LocatedBase<F, Flags, Facts>, SubF, Lead, Tail>;
    const {
        assert!(
            !needs_drop::<Rec<F, SubF, Flags, Facts, Lead, Tail>>(),
            "arena objects are not destroyed"
        );
    }
    // SAFETY: caller guarantees live unrewound `'out` arena.
    let raw = unsafe {
        (*arena).allocate(
            size_of::<Rec<F, SubF, Flags, Facts, Lead, Tail>>(),
            align_of::<Rec<F, SubF, Flags, Facts, Lead, Tail>>(),
        )?
    };
    let ptr = raw.cast::<Rec<F, SubF, Flags, Facts, Lead, Tail>>();
    // SAFETY: fresh aligned `'out` storage; both `TAG` and `SUB_TAG` match `Rec`.
    unsafe {
        ptr.write(super::node::AstSubBase::new_sealed(
            super::node::LocatedBase::new_sealed(
                super::node::KindTag::from_raw(TAG),
                flags,
                location,
                facts,
            ),
            lead,
            super::node::KindTag::from_raw(SUB_TAG),
            tail,
        ));
        Ok(super::node::FamilyDraft::from_ptr(NonNull::new_unchecked(
            ptr,
        )))
    }
}

type SubfamilyRecordAllocation<'id, F, Flags, Facts, SubF, Lead, Tail, Extra> =
    Result<SubfamilyRecordDraft<'id, F, Flags, Facts, SubF, Lead, Tail, Extra>, BadAlloc>;
type SubfamilyRecordDraft<'id, F, Flags, Facts, SubF, Lead, Tail, Extra> = crate::node::FamilyDraft<
    'id,
    crate::node::AstRecord<
        crate::node::AstSubBase<crate::node::LocatedBase<F, Flags, Facts>, SubF, Lead, Tail>,
        Extra,
    >,
>;
/// # Safety
/// `arena` points to a live, non-aliasing `Arena` that stays unrewound for `'out`.
#[inline(always)]
pub(crate) unsafe fn raw_alloc_sub_family<
    'out,
    F,
    const TAG: u8,
    SubF,
    const SUB_TAG: u8,
    Flags: 'out,
    Facts: 'out,
    Lead: 'out,
    Tail: 'out,
    Extra: 'out,
>(
    arena: *mut Arena,
    flags: Flags,
    location: u32,
    facts: Facts,
    lead: Lead,
    tail: Tail,
    extra: Extra,
) -> SubfamilyRecordAllocation<'out, F, Flags, Facts, SubF, Lead, Tail, Extra>
where
    F: 'out
        + super::node::FamilySlot<
            TAG,
            Record = super::node::AstSubBase<
                super::node::LocatedBase<F, Flags, Facts>,
                SubF,
                Lead,
                Tail,
            >,
        >,
    SubF: 'out
        + super::node::FamilySlot<
            SUB_TAG,
            Record = super::node::AstRecord<
                super::node::AstSubBase<
                    super::node::LocatedBase<F, Flags, Facts>,
                    SubF,
                    Lead,
                    Tail,
                >,
                Extra,
            >,
        >,
{
    type Rec<F, SubF, Flags, Facts, Lead, Tail, Extra> = super::node::AstRecord<
        super::node::AstSubBase<super::node::LocatedBase<F, Flags, Facts>, SubF, Lead, Tail>,
        Extra,
    >;
    const {
        assert!(
            !needs_drop::<Rec<F, SubF, Flags, Facts, Lead, Tail, Extra>>(),
            "arena objects are not destroyed"
        );
    }
    // SAFETY: caller guarantees live unrewound `'out` arena.
    let raw = unsafe {
        (*arena).allocate(
            size_of::<Rec<F, SubF, Flags, Facts, Lead, Tail, Extra>>(),
            align_of::<Rec<F, SubF, Flags, Facts, Lead, Tail, Extra>>(),
        )?
    };
    let ptr = raw.cast::<Rec<F, SubF, Flags, Facts, Lead, Tail, Extra>>();
    // SAFETY: fresh aligned `'out` storage; both `TAG` and `SUB_TAG` match `Rec`.
    unsafe {
        ptr.write(super::node::AstRecord::new_sealed(
            super::node::AstSubBase::new_sealed(
                super::node::LocatedBase::new_sealed(
                    super::node::KindTag::from_raw(TAG),
                    flags,
                    location,
                    facts,
                ),
                lead,
                super::node::KindTag::from_raw(SUB_TAG),
                tail,
            ),
            extra,
        ));
        Ok(super::node::FamilyDraft::from_ptr(NonNull::new_unchecked(
            ptr,
        )))
    }
}

type SubfamilyNestedAllocation<'id, F, Flags, Facts, SubF, Lead, Tail, E1, E2> =
    Result<SubfamilyNestedDraft<'id, F, Flags, Facts, SubF, Lead, Tail, E1, E2>, BadAlloc>;
type SubfamilyNestedDraft<'id, F, Flags, Facts, SubF, Lead, Tail, E1, E2> =
    crate::node::FamilyDraft<
        'id,
        crate::node::AstRecord<
            crate::node::AstRecord<
                crate::node::AstSubBase<
                    crate::node::LocatedBase<F, Flags, Facts>,
                    SubF,
                    Lead,
                    Tail,
                >,
                E1,
            >,
            E2,
        >,
    >;
/// # Safety
/// `arena` points to a live, non-aliasing `Arena` that stays unrewound for `'out`.
#[inline(always)]
pub(crate) unsafe fn raw_alloc_sub_family2<
    'out,
    F,
    const TAG: u8,
    SubF,
    const SUB_TAG: u8,
    Flags: 'out,
    Facts: 'out,
    Lead: 'out,
    Tail: 'out,
    E1: 'out,
    E2: 'out,
>(
    arena: *mut Arena,
    flags: Flags,
    location: u32,
    facts: Facts,
    lead: Lead,
    tail: Tail,
    (e1, e2): (E1, E2),
) -> SubfamilyNestedAllocation<'out, F, Flags, Facts, SubF, Lead, Tail, E1, E2>
where
    F: 'out
        + super::node::FamilySlot<
            TAG,
            Record = super::node::AstSubBase<
                super::node::LocatedBase<F, Flags, Facts>,
                SubF,
                Lead,
                Tail,
            >,
        >,
    SubF: 'out
        + super::node::FamilySlot<
            SUB_TAG,
            Record = super::node::AstRecord<
                super::node::AstRecord<
                    super::node::AstSubBase<
                        super::node::LocatedBase<F, Flags, Facts>,
                        SubF,
                        Lead,
                        Tail,
                    >,
                    E1,
                >,
                E2,
            >,
        >,
{
    type Rec<F, SubF, Flags, Facts, Lead, Tail, E1, E2> = super::node::AstRecord<
        super::node::AstRecord<
            super::node::AstSubBase<super::node::LocatedBase<F, Flags, Facts>, SubF, Lead, Tail>,
            E1,
        >,
        E2,
    >;
    const {
        assert!(
            !needs_drop::<Rec<F, SubF, Flags, Facts, Lead, Tail, E1, E2>>(),
            "arena objects are not destroyed"
        );
    }
    // SAFETY: caller guarantees live unrewound `'out` arena.
    let raw = unsafe {
        (*arena).allocate(
            size_of::<Rec<F, SubF, Flags, Facts, Lead, Tail, E1, E2>>(),
            align_of::<Rec<F, SubF, Flags, Facts, Lead, Tail, E1, E2>>(),
        )?
    };
    let ptr = raw.cast::<Rec<F, SubF, Flags, Facts, Lead, Tail, E1, E2>>();
    // SAFETY: fresh aligned `'out` storage; both `TAG` and `SUB_TAG` match `Rec`.
    unsafe {
        ptr.write(super::node::AstRecord::new_sealed(
            super::node::AstRecord::new_sealed(
                super::node::AstSubBase::new_sealed(
                    super::node::LocatedBase::new_sealed(
                        super::node::KindTag::from_raw(TAG),
                        flags,
                        location,
                        facts,
                    ),
                    lead,
                    super::node::KindTag::from_raw(SUB_TAG),
                    tail,
                ),
                e1,
            ),
            e2,
        ));
        Ok(super::node::FamilyDraft::from_ptr(NonNull::new_unchecked(
            ptr,
        )))
    }
}

impl<'id, T: 'id> std::ops::Deref for ArenaNode<'id, T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        self.as_ref()
    }
}

const _: () = assert!(size_of::<ArenaNode<'static, u8>>() == size_of::<*mut u8>());
const _: () = assert!(size_of::<Option<ArenaNode<'static, u8>>>() == size_of::<*mut u8>());

impl<T> super::zeroed::Zeroed for Option<ArenaNode<'_, T>> {
    const ZEROED: Self = None;
}

/// A heap-pinned record pairing a `Cell<*const I>` metadata link into a
/// co-lived monotonic arena with a `'static` owned payload `P`.
/// Because `P: 'static` and `Cell<*const I>` has no drop glue, dropping
/// `CoRecord<I, P>` can never observe any `'tu` borrow.
#[repr(C)]
pub struct CoRecord<I, P: 'static> {
    guard: std::cell::Cell<*const I>,
    pub data: P,
}

type PoolBrand<'tu, P, I> = PhantomData<(&'tu P, &'tu I, fn(&'tu ()) -> &'tu ())>;
/// Handle to a heap-pinned `CoRecord<I, P>` belonging to a `with_co_arena`
/// scope `'tu`. `Copy`, pointer-sized (`Option<CoHandle>` is also 8 bytes).
#[repr(transparent)]
pub struct CoHandle<'tu, I, P: 'static> {
    ptr: NonNull<CoRecord<I, P>>,
    _scope: PoolBrand<'tu, P, I>,
}

impl<I, P: 'static> Clone for CoHandle<'_, I, P> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<I, P: 'static> Copy for CoHandle<'_, I, P> {}

impl<I, P: 'static> PartialEq for CoHandle<'_, I, P> {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        self.ptr == other.ptr
    }
}
impl<I, P: 'static> Eq for CoHandle<'_, I, P> {}

impl<'tu, I: 'tu, P: 'static> CoHandle<'tu, I, P> {
    #[inline(always)]
    pub const fn data(self) -> &'tu P {
        // SAFETY: the CoRecord is heap-pinned inside `MonotonicOwnedVec` for
        // the entire `'tu` scope and never mutably borrowed after publication.
        unsafe { &(*self.ptr.as_ptr()).data }
    }

    #[inline(always)]
    pub fn guard(self) -> Option<&'tu I> {
        // SAFETY: `set_guard` only writes `None` or `&'tu I`, which remains
        // live and immutable (outside interior cells) for all of `'tu`.
        unsafe { (*self.ptr.as_ptr()).guard.get().as_ref() }
    }

    #[inline(always)]
    pub fn set_guard(self, guard: Option<&'tu I>) {
        let ptr = match guard {
            Some(value) => ptr::from_ref(value),
            None => ptr::null(),
        };
        // SAFETY: `self.ptr` is live and shareable for `'tu`, and `guard` is a
        // `Cell<*const I>` supporting interior writes through shared access.
        unsafe { (*self.ptr.as_ptr()).guard.set(ptr) };
    }

    #[inline(always)]
    pub const fn as_ptr(self) -> *const CoRecord<I, P> {
        self.ptr.as_ptr().cast_const()
    }
}

impl<'tu, I: 'tu, P: 'static> std::ops::Deref for CoHandle<'tu, I, P> {
    type Target = P;
    #[inline(always)]
    fn deref(&self) -> &P {
        self.data()
    }
}

/// Append-only heap pool of `CoRecord<I, P>` sharing invariant lifetime `'tu`
/// with a co-lived `MonotonicArena<'tu>`.
pub struct CoPool<'tu, I, P: 'static> {
    pool: &'tu super::owned::MonotonicOwnedVec<CoRecord<I, P>>,
    _scope: BrandedRef<'tu, I>,
}

impl<I, P: 'static> Clone for CoPool<'_, I, P> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<I, P: 'static> Copy for CoPool<'_, I, P> {}

impl<'tu, I: 'tu, P: 'static> CoPool<'tu, I, P> {
    /// Borrows a standalone `MonotonicOwnedVec<CoRecord<I, P>>` as a `CoPool`
    /// for `'tu`. Sound because `P: 'static` and `Cell<*const I>` has no drop
    /// glue, so dropping the pool after `'tu` ends cannot observe any `'tu` guard.
    ///
    /// The borrow is exclusive and the pool hands out handles only to the
    /// records it pushes, so a guard stored under scope `'tu` is read only
    /// within `'tu` (finding S-A9). A second scope over the same vector while
    /// the first is live is rejected:
    ///
    /// ```compile_fail,E0499
    /// use urc_memory::arena_h::{CoPool, CoRecord};
    /// use urc_memory::owned::MonotonicOwnedVec;
    /// let mut records = MonotonicOwnedVec::<CoRecord<u64, u32>>::new();
    /// let long = CoPool::<u64, u32>::from_owned(&mut records);
    /// let first = long.try_push_leaking_on_oom(|| Ok::<_, urc_memory::BadAlloc>(1)).unwrap();
    /// let short = CoPool::<u64, u32>::from_owned(&mut records);
    /// let _ = (first.guard(), short.len());
    /// ```
    ///
    /// and a later scope cannot reach an earlier scope's records:
    ///
    /// ```compile_fail,E0599
    /// use urc_memory::arena_h::{CoPool, CoRecord};
    /// use urc_memory::owned::MonotonicOwnedVec;
    /// let mut records = MonotonicOwnedVec::<CoRecord<u64, u32>>::new();
    /// let _ = CoPool::<u64, u32>::from_owned(&mut records)
    ///     .try_push_leaking_on_oom(|| Ok::<_, urc_memory::BadAlloc>(1));
    /// let again = CoPool::<u64, u32>::from_owned(&mut records);
    /// let _ = again.get(0);
    /// ```
    #[inline(always)]
    pub fn from_owned(pool: &'tu mut super::owned::MonotonicOwnedVec<CoRecord<I, P>>) -> Self {
        Self {
            pool,
            _scope: PhantomData,
        }
    }

    /// Allocates `CoRecord { guard: null, data: build()? }` in one `Owned`
    /// heap request and appends it, preserving C++ OOM leak semantics if
    /// vector growth fails.
    #[inline(always)]
    pub fn try_push_leaking_on_oom<E: From<BadAlloc>>(
        self,
        build: impl FnOnce() -> Result<P, E>,
    ) -> Result<CoHandle<'tu, I, P>, E> {
        let owned = super::owned::Owned::try_new_with(|| -> Result<_, E> {
            Ok(CoRecord {
                guard: std::cell::Cell::new(ptr::null()),
                data: build()?,
            })
        })?;
        let record = self.pool.push_leaking_on_oom(owned).map_err(E::from)?;
        Ok(CoHandle {
            ptr: NonNull::from(record),
            _scope: PhantomData,
        })
    }

    #[inline(always)]
    pub fn len(self) -> usize {
        self.pool.len()
    }

    #[inline(always)]
    pub fn is_empty(self) -> bool {
        self.pool.is_empty()
    }
}

/// Runs `f` with a co-lived monotonic arena and append-only `CoRecord<I, P>`
/// heap pool sharing the exact same invariant scope lifetime `'tu`.
///
/// On return (or unwind), all `'tu` handles and references have ended; the
/// pool drops first (running only `'static` `P::drop`), then the arena frees
/// its slabs (running no destructors).
#[inline(always)]
pub fn with_co_arena<I, P: 'static, R>(
    f: impl for<'tu> FnOnce(MonotonicArena<'tu>, CoPool<'tu, I, P>) -> R,
) -> R {
    let mut arena = MonotonicArenaStorage::new();
    let pool = super::owned::MonotonicOwnedVec::<CoRecord<I, P>>::new();
    let arena_handle = arena.monotonic();
    let pool_handle = CoPool {
        pool: &pool,
        _scope: PhantomData,
    };
    f(arena_handle, pool_handle)
}

const _: () = assert!(size_of::<CoHandle<'static, u8, u64>>() == size_of::<*const ()>());
const _: () = assert!(size_of::<Option<CoHandle<'static, u8, u64>>>() == size_of::<*const ()>());

#[path = "arena/monotonic.rs"]
mod monotonic;

#[path = "arena/records.rs"]
mod records;

#[path = "arena/discard.rs"]
mod discard;

#[cfg(test)]
#[path = "arena/allocate_array_reentry_tests.rs"]
mod allocate_array_reentry_tests;

#[cfg(test)]
#[path = "arena/ext_tag_tests.rs"]
mod ext_tag_tests;

#[cfg(test)]
#[path = "arena/graph_of_tests.rs"]
mod graph_of_tests;

#[cfg(test)]
#[path = "arena/monotonic_arena_tests.rs"]
mod monotonic_arena_tests;

#[cfg(test)]
#[path = "arena/draft_copy_tests.rs"]
mod draft_copy_tests;
