//! Pointer-and-count arena views with the pinned array layout.

use super::node::{Child, Node, OptChild, OptRef, RefNode};
use super::{CppDefault, zeroed::Zeroed};
use std::{cell::Cell, marker::PhantomData, mem::MaybeUninit, ptr::NonNull};

/// An array handle with the C++ `syntax::Slice<T>` layout: a pointer and a count.
///
/// Invariant: every value that safe code can reach meets the conditions of
/// [`Slice::from_raw_parts`]. The fields are private, so a value comes from
/// that constructor, from [`Slice::none`] or `Zeroed::ZEROED` (null and 0),
/// or from copying another value. `CppDefault` hands out uninitialised
/// storage, as the C++ default-initialisation does; such a member must be
/// assigned before it is read at all.
#[repr(C)]
pub struct Slice<T> {
    data: *mut T,
    size: u32,
}

// A C++ Slice copies its pointer and count even when T itself cannot be copied.
// Rust's derive would impose an extra T: Copy/Clone bound.
impl<T> Copy for Slice<T> {}
impl<T> Clone for Slice<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Slice<T> {
    /// A handle over `size` elements starting at `data`.
    ///
    /// # Safety
    ///
    /// The safe readers ([`Slice::iter`], [`Slice::as_slice`], [`Slice::get`])
    /// form `&T` to the elements. From the time safe code can read this value
    /// or a copy of it until the last use of any copy, the caller guarantees:
    ///
    /// - `size == 0` (then `data` may be null or anything), or `data` points
    ///   to `size` consecutive, properly aligned `T` in storage that stays
    ///   allocated and in place for as long as this value or any copy of it is
    ///   used: an arena array, or a local of the function that makes the
    ///   value, when no copy of the value outlives that local;
    /// - those elements are initialised before any safe method reads them;
    /// - nothing writes an element through a raw pointer while a reference
    ///   obtained from a safe method is live (elements with `Cell` or `Link`
    ///   fields may change through those fields).
    ///
    /// Unsafe code may form the handle before it fills the elements, or patch
    /// the count or the pointer of a handle it owns, when no safe method reads
    /// the elements of the value, or of a copy, in between.
    #[inline(always)]
    pub const unsafe fn from_raw_parts(data: *mut T, size: u32) -> Self {
        Self { data, size }
    }

    /// The empty handle (null and 0), the value a zeroed C++ member holds.
    #[inline(always)]
    pub const fn none() -> Self {
        Self {
            data: std::ptr::null_mut(),
            size: 0,
        }
    }

    /// The same pointer with another count.
    ///
    /// # Safety
    ///
    /// As [`Slice::from_raw_parts`] with `self.as_ptr()` and `size`. A count
    /// no larger than the current one keeps a handle that met them.
    #[inline(always)]
    pub const unsafe fn with_len(self, size: u32) -> Self {
        Self {
            data: self.data,
            size,
        }
    }

    /// The element count (C++ `size`).
    #[inline(always)]
    pub const fn len(&self) -> u32 {
        self.size
    }

    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The element pointer (C++ `data`, `begin()`); null in an empty handle
    /// that was never given an array.
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut T {
        self.data
    }

    pub fn begin(&self) -> *mut T {
        self.data
    }

    pub fn end(&self) -> *mut T {
        // Raw wrapping arithmetic retains null + zero without asserting Rust
        // allocation provenance. Dereferencing still requires live arena data.
        self.data.wrapping_add(self.size as usize)
    }

    // Return the C++ lvalue's address, allowing aliases without manufacturing
    // an exclusive Rust reference. Bounds/lifetime apply at the eventual access.
    pub fn at(&self, index: u32) -> *mut T {
        self.data.wrapping_add(index as usize)
    }

    pub fn empty(&self) -> bool {
        self.size == 0
    }

    /// Keep the original allocation and move only the pointer and count.
    /// An empty suffix keeps its source's end identity.
    #[inline]
    pub fn suffix(self, start: u32) -> Option<Self> {
        if start > self.size {
            return None;
        }
        Some(Self {
            data: self.data.wrapping_add(start as usize),
            size: self.size - start,
        })
    }

    /// The elements in order, as the C++ range-for visits them: one pointer
    /// comparison per step and no other test, so hot functions may use it.
    #[inline(always)]
    pub fn iter(&self) -> SliceIter<'_, T> {
        self.read_view().iter()
    }

    /// A contiguous borrow. Tests the count because an empty handle may be null.
    pub fn as_slice(&self) -> &[T] {
        self.read_view().into_slice()
    }

    /// The element at `index`, or `None` past the end.
    pub fn get(&self, index: u32) -> Option<&T> {
        self.read_view().get(index)
    }

    #[inline(always)]
    fn read_view(&self) -> ReadView<'_, T> {
        ReadView {
            slice: *self,
            _borrow: PhantomData,
        }
    }
}

// A remembered pointer and count for a borrow of the owner. Its only
// constructors take that borrow from a Slice or StableSliceCell, whose unsafe
// constructors and writes guarantee the array stays valid and shareable.
struct ReadView<'a, T> {
    slice: Slice<T>,
    _borrow: PhantomData<&'a T>,
}

impl<'a, T> ReadView<'a, T> {
    #[inline(always)]
    fn iter(self) -> SliceIter<'a, T> {
        const { assert!(size_of::<T>() != 0, "Slice of a zero-sized type") };
        SliceIter {
            cur: self.slice.data,
            end: self.slice.data.wrapping_add(self.slice.size as usize),
            _elements: PhantomData,
        }
    }

    #[inline]
    fn into_slice(self) -> &'a [T] {
        if self.slice.size == 0 {
            return &[];
        }
        // SAFETY: a nonempty view's initialized elements remain live and
        // shareable for the borrow of the owner that produced it.
        unsafe { std::slice::from_raw_parts(self.slice.data, self.slice.size as usize) }
    }

    #[inline]
    fn get(self, index: u32) -> Option<&'a T> {
        if index >= self.slice.size {
            return None;
        }
        // SAFETY: index is within this view's initialized, shareable elements,
        // which remain live for the borrow of the owner that produced it.
        Some(unsafe { &*self.slice.data.add(index as usize) })
    }
}

/// Iterator over the elements of a [`Slice`] (see [`Slice::iter`]).
pub struct SliceIter<'a, T> {
    cur: *const T,
    end: *const T,
    _elements: PhantomData<&'a T>,
}

impl<'a, T> Iterator for SliceIter<'a, T> {
    type Item = &'a T;

    #[inline(always)]
    fn next(&mut self) -> Option<&'a T> {
        if self.cur == self.end {
            return None;
        }
        // SAFETY: `cur` lies in `[data, data + size)` of the view,
        // whose invariant guarantees initialised elements that
        // outlive `'a` and are not written through a raw pointer while the
        // reference lives; the step stays within or one past the array.
        unsafe {
            let item = &*self.cur;
            self.cur = self.cur.add(1);
            Some(item)
        }
    }

    #[inline(always)]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = (self.end.addr() - self.cur.addr()) / size_of::<T>();
        (n, Some(n))
    }
}

impl<T> DoubleEndedIterator for SliceIter<'_, T> {
    #[inline(always)]
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.cur == self.end {
            return None;
        }
        // SAFETY: as in `next`: `end - 1` lies in `[data, data + size)` of
        // the view.
        unsafe {
            self.end = self.end.sub(1);
            Some(&*self.end)
        }
    }
}

impl<T> ExactSizeIterator for SliceIter<'_, T> {}
impl<T> std::iter::FusedIterator for SliceIter<'_, T> {}

impl<T> Clone for SliceIter<'_, T> {
    fn clone(&self) -> Self {
        Self {
            cur: self.cur,
            end: self.end,
            _elements: PhantomData,
        }
    }
}

impl<'a, T> IntoIterator for &'a Slice<T> {
    type Item = &'a T;
    type IntoIter = SliceIter<'a, T>;

    #[inline(always)]
    fn into_iter(self) -> SliceIter<'a, T> {
        self.iter()
    }
}

impl<T> CppDefault for Slice<T> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

// A zeroed C++ Slice: no elements. (Leaves lane: the member-wise zero value
// records build their own from; see compat::zeroed.)
impl<T> Zeroed for Slice<T> {
    const ZEROED: Self = Self::none();
}

/// A replaceable array handle whose past arrays remain readable. Readers
/// snapshot the current handle once and borrow the array, not the stored
/// handle. Replacement does not invalidate an already borrowed view.
#[repr(transparent)]
pub struct StableSliceCell<T>(Cell<Slice<T>>);

// A zeroed cell holds no array (step K, item D: the member-wise zero value
// of a record with such a member).
impl<T> Zeroed for StableSliceCell<T> {
    const ZEROED: Self = Self::none();
}

impl<T> StableSliceCell<T> {
    #[inline(always)]
    pub const fn none() -> Self {
        Self(Cell::new(Slice::none()))
    }

    /// # Safety
    /// `slice` must satisfy the conditions of [`StableSliceCell::set`] for
    /// every owner into which this cell is placed.
    #[inline(always)]
    pub const unsafe fn new(slice: Slice<T>) -> Self {
        Self(Cell::new(slice))
    }

    /// # Safety
    /// This array must fulfill [`Slice::from_raw_parts`]'s contract for as
    /// long as the cell can be read, even after replacement. Previous arrays
    /// stay allocated and at the same address for that entire period, and
    /// cannot be written through raw pointers while borrowed references live.
    #[inline(always)]
    pub unsafe fn set(&self, slice: Slice<T>) {
        self.0.set(slice);
    }

    /// The cell's own address. Writing through it requires `set`'s contract.
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut Slice<T> {
        self.0.as_ptr()
    }

    /// The current raw pointer and count, without lending a reference.
    #[inline(always)]
    pub fn parts(&self) -> (*mut T, u32) {
        let slice = self.0.get();
        (slice.data, slice.size)
    }

    #[inline(always)]
    pub fn len(&self) -> u32 {
        self.0.get().len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline(always)]
    pub fn begin(&self) -> *mut T {
        self.0.get().begin()
    }

    #[inline(always)]
    pub fn end(&self) -> *mut T {
        self.0.get().end()
    }

    #[inline(always)]
    pub fn at(&self, index: u32) -> *mut T {
        self.0.get().at(index)
    }

    #[inline(always)]
    pub fn empty(&self) -> bool {
        self.0.get().empty()
    }

    #[inline(always)]
    fn read_view(&self) -> ReadView<'_, T> {
        ReadView {
            slice: self.0.get(),
            _borrow: PhantomData,
        }
    }

    #[inline(always)]
    pub fn iter(&self) -> SliceIter<'_, T> {
        self.read_view().iter()
    }

    pub fn as_slice(&self) -> &[T] {
        self.read_view().into_slice()
    }

    pub fn get(&self, index: u32) -> Option<&T> {
        self.read_view().get(index)
    }
}

// ---------------------------------------------------------------------------
// List members (lane `fields`, risk R1).
//
// A `Slice` is a pointer and a count with no lifetime, and it is `Copy`: a
// copy taken from a record could be kept past the tree and still be read with
// the safe `iter`. A list *member* of a syntax record is therefore one of the
// types below instead. They have the `Slice`'s layout (one `Slice`, so every
// record keeps its C++ size), but they are neither `Copy` nor `Clone`, their
// only safe constructor is the empty list, and every safe reader borrows the
// holder: the elements can be read only for as long as the record that holds
// the list is borrowed. Unsafe code that wants the plain handle (a function
// parameter or a local view, as the C++ passes a `Slice` by value) takes it
// with the unsafe `slice`, whose contract is `Slice::from_raw_parts`'s.
//
// `Slice` itself stays for function parameters and locals: a view the caller
// built (from a list member through `slice`, from an arena array, or over a
// local array), under the promise of `Slice::from_raw_parts` that no copy of
// it is read after its storage ends.

/// A list member of a syntax record whose elements are plain records (C++
/// `syntax::Slice<T>` as a member): read through a borrow of the holder.
#[repr(transparent)]
pub struct ListLink<T>(Slice<T>);

impl<T> ListLink<T> {
    /// The empty list (null and 0).
    #[inline(always)]
    pub const fn none() -> Self {
        Self(Slice::none())
    }

    /// A member holding `list`.
    ///
    /// # Safety
    /// `list` meets the conditions of [`Slice::from_raw_parts`] for as long as
    /// safe code can read the record this member is placed in (the elements
    /// are initialised before safe code reads them), and its elements are
    /// written only through their own cells, links and slots meanwhile.
    /// The elements keep clause 4 of "linked nodes" (`compat::node`).
    #[inline(always)]
    pub const unsafe fn new(list: Slice<T>) -> Self {
        Self(list)
    }

    /// The list as the C++ value handle, for a parameter or a local view.
    ///
    /// # Safety
    /// As [`Slice::from_raw_parts`]: no copy of the result is read after the
    /// record that holds this member stops being readable.
    #[inline(always)]
    pub const unsafe fn slice(&self) -> Slice<T> {
        self.0
    }

    /// The member's handle in place, for a callee that takes the C++
    /// `const Slice&` of the member (no copy of the handle).
    ///
    /// # Safety
    /// As [`ListLink::slice`], for the handle read through the reference.
    #[inline(always)]
    pub const unsafe fn slice_ref(&self) -> &Slice<T> {
        &self.0
    }

    /// The member's own address, as C++ `&record->list`: a read through it
    /// copies the handle, with [`ListLink::slice`]'s contract.
    #[inline(always)]
    pub const fn slice_ptr(&self) -> *const Slice<T> {
        &raw const self.0
    }

    /// The element count (C++ `size`).
    #[inline(always)]
    pub fn len(&self) -> u32 {
        self.0.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The element pointer (C++ `data`, `begin()`).
    #[inline(always)]
    pub fn as_ptr(&self) -> *mut T {
        self.0.as_ptr()
    }

    #[inline(always)]
    pub fn begin(&self) -> *mut T {
        self.0.begin()
    }

    #[inline(always)]
    pub fn end(&self) -> *mut T {
        self.0.end()
    }

    /// The address of element `index`, computed without reading it.
    #[inline(always)]
    pub fn at(&self, index: u32) -> *mut T {
        self.0.at(index)
    }

    #[inline(always)]
    pub fn empty(&self) -> bool {
        self.0.empty()
    }

    /// The elements in order (see [`Slice::iter`]): no test but the end.
    #[inline(always)]
    pub fn iter(&self) -> SliceIter<'_, T> {
        self.0.iter()
    }

    /// The elements as a Rust slice; tests the count (see [`Slice::as_slice`]).
    pub fn as_slice(&self) -> &[T] {
        self.0.as_slice()
    }

    /// The element at `index`, or `None` past the end (bounds-tested).
    pub fn get(&self, index: u32) -> Option<&T> {
        self.0.get(index)
    }
}

impl<T> ListLink<T> {
    /// The list by value at the borrow of the holder (C++ the `Slice` copied
    /// out of the member), for a function written for list members that
    /// also takes a [`ListLinkCell`]'s list ([`ListLinkCell::view`]).
    #[inline(always)]
    pub fn view(&self) -> ArenaSlice<'_, T> {
        ArenaSlice::from_list_link(self)
    }
}

impl<'a, T> IntoIterator for &'a ListLink<T> {
    type Item = &'a T;
    type IntoIter = SliceIter<'a, T>;

    #[inline(always)]
    fn into_iter(self) -> SliceIter<'a, T> {
        self.iter()
    }
}

/// A list member of a syntax record whose elements are links to child nodes
/// that are always there (C++ `syntax::Slice<Node*>` as a member, every
/// element dereferenced untested).
///
/// The elements are stored as the C++ pointers; the raw readers (`at`,
/// `as_ptr`, `begin`, `end`) address them as `*mut E`, the safe readers as
/// [`Child<E>`], which has the pointer's layout.
#[repr(transparent)]
pub struct ChildList<E>(Slice<Child<E>>);

impl<E> ChildList<E> {
    /// The empty list (null and 0).
    #[inline(always)]
    pub const fn none() -> Self {
        Self(Slice::none())
    }

    /// A member holding `list`.
    ///
    /// # Safety
    /// As [`ListLink::new`], and every element is a nonnull linked node (see
    /// `compat::node`) with provenance over its whole record, by the time and
    /// for as long as safe code can read the holder.
    #[inline(always)]
    pub const unsafe fn new(list: Slice<*mut E>) -> Self {
        // SAFETY: Child<E> is a transparent *mut E; the caller's contract.
        Self(unsafe { Slice::from_raw_parts(list.as_ptr().cast(), list.len()) })
    }

    /// The list as the C++ value handle, for a parameter or a local view.
    ///
    /// # Safety
    /// No copy of the result is read after the record that holds this member
    /// stops being readable (the contract of [`ListLink::slice`]).
    #[inline(always)]
    pub const unsafe fn slice(&self) -> Slice<*mut E> {
        // SAFETY: the caller's contract; the cast is layout-preserving.
        unsafe { Slice::from_raw_parts(self.0.as_ptr().cast(), self.0.len()) }
    }

    /// The member's own address as the C++ handle's, as C++ `&record->list`:
    /// a read through it copies the handle, with `slice`'s contract.
    #[inline(always)]
    pub const fn slice_ptr(&self) -> *const Slice<*mut E> {
        (&raw const self.0).cast()
    }

    #[inline(always)]
    pub fn len(&self) -> u32 {
        self.0.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline(always)]
    pub fn as_ptr(&self) -> *mut *mut E {
        self.0.as_ptr().cast()
    }

    #[inline(always)]
    pub fn begin(&self) -> *mut *mut E {
        self.0.begin().cast()
    }

    #[inline(always)]
    pub fn end(&self) -> *mut *mut E {
        self.0.end().cast()
    }

    #[inline(always)]
    pub fn at(&self, index: u32) -> *mut *mut E {
        self.0.at(index).cast()
    }

    #[inline(always)]
    pub fn empty(&self) -> bool {
        self.0.empty()
    }

    /// The children in order: `for x in list.iter() { x.get() }`.
    #[inline(always)]
    pub fn iter(&self) -> SliceIter<'_, Child<E>> {
        self.0.iter()
    }

    /// The children as a Rust slice; tests the count.
    pub fn as_slice(&self) -> &[Child<E>] {
        self.0.as_slice()
    }

    /// The child link at `index`, or `None` past the end (bounds-tested).
    pub fn get(&self, index: u32) -> Option<&Child<E>> {
        self.0.get(index)
    }
}

impl<'a, E> IntoIterator for &'a ChildList<E> {
    type Item = &'a Child<E>;
    type IntoIter = SliceIter<'a, Child<E>>;

    #[inline(always)]
    fn into_iter(self) -> SliceIter<'a, Child<E>> {
        self.iter()
    }
}

/// As [`ChildList`], for a list whose elements may be null (read through
/// [`OptChild<E>`]).
#[repr(transparent)]
pub struct OptChildList<E>(Slice<OptChild<E>>);

impl<E> OptChildList<E> {
    /// The empty list (null and 0).
    #[inline(always)]
    pub const fn none() -> Self {
        Self(Slice::none())
    }

    /// A member holding `list`.
    ///
    /// # Safety
    /// As [`ListLink::new`], and every element is null or a linked node (see
    /// `compat::node`) with provenance over its whole record, by the time and
    /// for as long as safe code can read the holder.
    #[inline(always)]
    pub const unsafe fn new(list: Slice<*mut E>) -> Self {
        // SAFETY: OptChild<E> is a transparent *mut E; the caller's contract.
        Self(unsafe { Slice::from_raw_parts(list.as_ptr().cast(), list.len()) })
    }

    /// The list as the C++ value handle, for a parameter or a local view.
    ///
    /// # Safety
    /// No copy of the result is read after the record that holds this member
    /// stops being readable (the contract of [`ListLink::slice`]).
    #[inline(always)]
    pub const unsafe fn slice(&self) -> Slice<*mut E> {
        // SAFETY: the caller's contract; the cast is layout-preserving.
        unsafe { Slice::from_raw_parts(self.0.as_ptr().cast(), self.0.len()) }
    }

    /// The member's own address as the C++ handle's, as C++ `&record->list`:
    /// a read through it copies the handle, with `slice`'s contract.
    #[inline(always)]
    pub const fn slice_ptr(&self) -> *const Slice<*mut E> {
        (&raw const self.0).cast()
    }

    #[inline(always)]
    pub fn len(&self) -> u32 {
        self.0.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline(always)]
    pub fn as_ptr(&self) -> *mut *mut E {
        self.0.as_ptr().cast()
    }

    #[inline(always)]
    pub fn begin(&self) -> *mut *mut E {
        self.0.begin().cast()
    }

    #[inline(always)]
    pub fn end(&self) -> *mut *mut E {
        self.0.end().cast()
    }

    #[inline(always)]
    pub fn at(&self, index: u32) -> *mut *mut E {
        self.0.at(index).cast()
    }

    #[inline(always)]
    pub fn empty(&self) -> bool {
        self.0.empty()
    }

    /// The child links in order: `for x in list.iter() { x.get() }`.
    #[inline(always)]
    pub fn iter(&self) -> SliceIter<'_, OptChild<E>> {
        self.0.iter()
    }

    /// The child links as a Rust slice; tests the count.
    pub fn as_slice(&self) -> &[OptChild<E>] {
        self.0.as_slice()
    }

    /// The child links as a zero-cost slice of `Option<Node<'_, E>>`.
    #[inline(always)]
    pub fn as_nodes(&self) -> &[Option<Node<'_, E>>] {
        opt_child_slice_as_nodes(self.as_slice())
    }

    /// The child link at `index`, or `None` past the end (bounds-tested).
    pub fn get(&self, index: u32) -> Option<&OptChild<E>> {
        self.0.get(index)
    }
}

/// Zero-cost view of `&'a [OptChild<E>]` as `&'a [Option<Node<'a, E>>]`.
#[inline(always)]
pub fn opt_child_slice_as_nodes<'a, E>(slice: &'a [OptChild<E>]) -> &'a [Option<Node<'a, E>>] {
    const {
        assert!(
            size_of::<OptChild<E>>() == size_of::<Option<Node<'_, E>>>()
                && align_of::<OptChild<E>>() == align_of::<Option<Node<'_, E>>>()
        );
    }
    // SAFETY: `OptChild<E>` is `#[repr(transparent)]` over `*mut E` (no `Cell`)
    // holding null or a linked `E` node valid for `'a` with whole-record
    // provenance, matching the exact nullable-pointer niche layout of
    // `Option<Node<'a, E>>`.
    unsafe { std::slice::from_raw_parts(slice.as_ptr().cast::<Option<Node<'a, E>>>(), slice.len()) }
}

impl<'a, E> IntoIterator for &'a OptChildList<E> {
    type Item = &'a OptChild<E>;
    type IntoIter = SliceIter<'a, OptChild<E>>;

    #[inline(always)]
    fn into_iter(self) -> SliceIter<'a, OptChild<E>> {
        self.iter()
    }
}

/// A list member of nullable non-polymorphic AST record links (`OptRef<E>`),
/// matching [`OptChildList`] layout and methods.
#[repr(transparent)]
pub struct OptRefList<E>(ListLink<OptRef<E>>);

impl<E> OptRefList<E> {
    #[inline(always)]
    pub const fn none() -> Self {
        Self(ListLink::none())
    }

    /// Wrap a raw nullable-pointer list.
    ///
    /// # Safety
    /// Every non-null element addresses a live immutable `E` outliving every
    /// safe read of the enclosing record.
    #[inline(always)]
    pub const unsafe fn new(list: Slice<*mut E>) -> Self {
        // SAFETY: OptRef<E> is a transparent *mut E; caller certifies elements.
        Self(unsafe { ListLink::new(Slice::from_raw_parts(list.as_ptr().cast(), list.len())) })
    }

    /// The list as the C++ value handle, for a parameter or a local view.
    ///
    /// # Safety
    /// No copy of the result is read after the enclosing record stops being readable.
    #[inline(always)]
    pub const unsafe fn slice(&self) -> Slice<*mut E> {
        // SAFETY: layout-preserving cast under caller's lifetime contract.
        unsafe {
            let s = self.0.slice();
            Slice::from_raw_parts(s.as_ptr().cast(), s.len())
        }
    }

    #[inline(always)]
    pub const fn slice_ptr(&self) -> *const Slice<*mut E> {
        (&raw const self.0).cast()
    }

    #[inline(always)]
    pub fn len(&self) -> u32 {
        self.0.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline(always)]
    pub fn as_ptr(&self) -> *mut *mut E {
        self.0.as_ptr().cast()
    }

    #[inline(always)]
    pub fn begin(&self) -> *mut *mut E {
        self.0.begin().cast()
    }

    #[inline(always)]
    pub fn end(&self) -> *mut *mut E {
        self.0.end().cast()
    }

    #[inline(always)]
    pub fn at(&self, index: u32) -> *mut *mut E {
        self.0.at(index).cast()
    }

    #[inline(always)]
    pub fn empty(&self) -> bool {
        self.0.empty()
    }

    #[inline(always)]
    pub fn iter(&self) -> SliceIter<'_, OptRef<E>> {
        self.0.iter()
    }

    pub fn as_slice(&self) -> &[OptRef<E>] {
        self.0.as_slice()
    }

    pub fn get(&self, index: u32) -> Option<&OptRef<E>> {
        self.0.get(index)
    }

    /// Borrow the `index`-th entry directly as `Option<RefNode<'_, E>>`.
    pub fn get_node(&self, index: u32) -> Option<RefNode<'_, E>> {
        self.get(index).and_then(OptRef::get)
    }
}

impl<E> Zeroed for OptRefList<E> {
    const ZEROED: Self = Self::none();
}

impl<E> CppDefault for OptRefList<E> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<'a, E> IntoIterator for &'a OptRefList<E> {
    type Item = &'a OptRef<E>;
    type IntoIter = SliceIter<'a, OptRef<E>>;

    #[inline(always)]
    fn into_iter(self) -> SliceIter<'a, OptRef<E>> {
        self.iter()
    }
}

const _: () = assert!(size_of::<OptRefList<u8>>() == size_of::<Slice<*mut u8>>());

/// An immutable arena-lived `Slice<T>` branded with lifetime `'out`.
///
/// Safe to pass into `DraftVal::set_list`, `set_opt_child_list`, `set_opt_ref_list`,
/// `set_child_list`, `set_located_child_list`, and `set_paired`.
#[repr(transparent)]
pub struct ArenaSlice<'out, T> {
    slice: Slice<T>,
    _scope: PhantomData<&'out [T]>,
}

impl<T> Copy for ArenaSlice<'_, T> {}
impl<T> Clone for ArenaSlice<'_, T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<'out, T> ArenaSlice<'out, T> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self {
            slice: Slice::none(),
            _scope: PhantomData,
        }
    }

    /// # Safety
    /// If `size != 0`, `data` points to `size` initialized immutable `T` elements
    /// living for `'out`.
    #[inline(always)]
    pub const unsafe fn from_raw_parts(data: *mut T, size: u32) -> Self {
        Self {
            // SAFETY: caller guarantees valid range for `'out`.
            slice: unsafe { Slice::from_raw_parts(data, size) },
            _scope: PhantomData,
        }
    }

    #[inline(always)]
    pub fn from_slice(items: &'out [T]) -> Self {
        let len = super::node::expect_u32_len(items.len());
        if len == 0 {
            Self::empty()
        } else {
            // SAFETY: `items` is a live immutable slice for `'out`.
            unsafe { Self::from_raw_parts(items.as_ptr().cast_mut(), len) }
        }
    }

    /// Borrow a slice of `'t`-branded [`DraftVal<'t, T>`] elements (`'t: 'out`,
    /// e.g. a stack-local `SmallList` or array whose links live for `'t`) as an
    /// [`ArenaSlice<'out, T>`].
    ///
    /// The view lives only for the borrow `'out`, which is all a shared borrow
    /// of a draft vouches for: a draft nested in a record copy may carry links
    /// of the copy's scope under a longer brand (see the nested-draft rule on
    /// [`DraftCopy`](super::node::DraftCopy)), and those outlive any borrow of it.
    #[inline(always)]
    pub fn from_draft_slice<'t: 'out>(items: &'out [super::node::DraftVal<'t, T>]) -> Self {
        let len = super::node::expect_u32_len(items.len());
        if len == 0 {
            Self::empty()
        } else {
            // SAFETY: `DraftVal<'t, T>` is `#[repr(transparent)]` over `T`,
            // every link inside each element outlives `'t: 'out`, and `items`
            // is a live immutable slice for `'out`.
            unsafe { Self::from_raw_parts(items.as_ptr().cast::<T>().cast_mut(), len) }
        }
    }

    /// Borrow a single `'t`-branded [`DraftVal<'t, T>`] (`'t: 'out`) as a
    /// 1-element [`ArenaSlice<'out, T>`].
    #[inline(always)]
    pub fn from_draft_ref<'t: 'out>(item: &'out super::node::DraftVal<'t, T>) -> Self {
        Self::from_draft_slice(std::slice::from_ref(item))
    }

    /// Checked suffix sub-view preserving the `'out` lifetime.
    #[inline(always)]
    pub fn suffix(self, start: u32) -> Option<Self> {
        self.slice.suffix(start).map(|slice| Self {
            slice,
            _scope: PhantomData,
        })
    }

    #[inline(always)]
    pub fn from_list_link<'src: 'out>(link: &'src ListLink<T>) -> Self {
        // SAFETY: `link`'s storage lives for `'src: 'out`.
        let raw = unsafe { link.slice() };
        Self {
            slice: raw,
            _scope: PhantomData,
        }
    }

    /// The list a [`ListLinkCell`] holds now, at the holder's lifetime: by
    /// the cell's `set` contract that array stays allocated for `'src` even if
    /// the member is replaced.
    #[inline(always)]
    pub fn from_list_link_cell<'src: 'out>(link: &'src ListLinkCell<T>) -> Self {
        // SAFETY: the cell's current array stays allocated for `'src: 'out`.
        let raw = unsafe { link.slice() };
        Self {
            slice: raw,
            _scope: PhantomData,
        }
    }

    #[inline(always)]
    pub fn from_opt_child_list<'src: 'out, E>(
        link: &'src OptChildList<E>,
    ) -> ArenaSlice<'out, OptChild<E>> {
        // SAFETY: `link`'s storage lives for `'src: 'out` and `OptChild<E>` is transparent `*mut E`.
        let raw = unsafe { link.slice() };
        // SAFETY: layout-preserving cast of live `'src: 'out` slice.
        unsafe { ArenaSlice::from_raw_parts(raw.as_ptr().cast(), raw.len()) }
    }

    #[inline(always)]
    pub fn from_opt_child_list_cell<'src: 'out, E>(
        link: &'src OptChildListCell<E>,
    ) -> ArenaSlice<'out, OptChild<E>> {
        // SAFETY: `link`'s current array stays allocated for `'src: 'out`.
        let raw = unsafe { link.slice() };
        // SAFETY: layout-preserving cast of live `'src: 'out` slice.
        unsafe { ArenaSlice::from_raw_parts(raw.as_ptr().cast(), raw.len()) }
    }

    #[inline(always)]
    pub fn from_opt_ref_list<'src: 'out, E>(
        link: &'src OptRefList<E>,
    ) -> ArenaSlice<'out, OptRef<E>> {
        // SAFETY: `link`'s storage lives for `'src: 'out` and `OptRef<E>` is transparent `*mut E`.
        let raw = unsafe { link.slice() };
        // SAFETY: layout-preserving cast of live `'src: 'out` slice.
        unsafe { ArenaSlice::from_raw_parts(raw.as_ptr().cast(), raw.len()) }
    }

    #[inline(always)]
    pub fn from_child_list<'src: 'out, E>(link: &'src ChildList<E>) -> ArenaSlice<'out, Child<E>> {
        // SAFETY: `link`'s storage lives for `'src: 'out` and `Child<E>` is transparent `NonNull<E>`.
        let raw = unsafe { link.slice() };
        // SAFETY: layout-preserving cast of live `'src: 'out` slice.
        unsafe { ArenaSlice::from_raw_parts(raw.as_ptr().cast(), raw.len()) }
    }

    #[inline(always)]
    pub fn from_located_child_list<'src: 'out, E>(
        link: &'src LocatedChildList<E>,
    ) -> ArenaSlice<'out, Child<E>> {
        // SAFETY: `link`'s storage lives for `'src: 'out`.
        let raw = unsafe { link.as_slice() };
        // SAFETY: layout-preserving cast of live `'src: 'out` slice.
        unsafe { ArenaSlice::from_raw_parts(raw.as_ptr().cast(), raw.len()) }
    }

    /// The lifetime-free `Slice<T>` inside, for leaf setters that store it in
    /// a record of brand `'id` (with `'out: 'id`). Not public: `Slice`'s
    /// readers are safe, so a copy handed to safe code would outlive `'out`
    /// (finding S-A8):
    ///
    /// ```compile_fail,E0624
    /// use urc_memory::arena_slice::ArenaSlice;
    /// let escaped = {
    ///     let local = vec![1u64, 2, 3];
    ///     ArenaSlice::from_slice(&local).as_raw_slice()
    /// };
    /// let _ = escaped.as_slice();
    /// ```
    #[inline(always)]
    pub(crate) const fn as_raw_slice(self) -> Slice<T> {
        self.slice
    }

    /// The element pointer (C++ `data`), for identity comparisons.
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut T {
        self.slice.as_ptr()
    }

    #[inline(always)]
    pub const fn len(self) -> u32 {
        self.slice.len()
    }

    #[inline(always)]
    pub const fn is_empty(self) -> bool {
        self.slice.len() == 0
    }

    #[inline(always)]
    pub fn as_slice(self) -> &'out [T] {
        if self.slice.empty() {
            &[]
        } else {
            // SAFETY: `ArenaSlice<'out, T>` guarantees `self.slice` addresses
            // `len()` initialized immutable elements living for `'out`.
            unsafe { std::slice::from_raw_parts(self.slice.as_ptr(), self.slice.len() as usize) }
        }
    }

    /// The elements in order, as [`ListLink::iter`] walks a member's: no
    /// test but the end.
    #[inline(always)]
    pub fn iter(self) -> SliceIter<'out, T> {
        ReadView {
            slice: self.slice,
            _borrow: PhantomData,
        }
        .iter()
    }
}

impl<'out, E> ArenaSlice<'out, OptChild<E>> {
    /// Zero-cost view of this arena-lived child list as `&'out [Option<Node<'out, E>>]`.
    #[inline(always)]
    pub fn as_nodes(self) -> &'out [Option<Node<'out, E>>] {
        opt_child_slice_as_nodes(self.as_slice())
    }

    /// Borrow a slice of `'out`-lived `Option<Node<'out, E>>` as an
    /// [`ArenaSlice<'out, OptChild<E>>`] with zero allocation and zero copying.
    #[inline(always)]
    pub fn from_opt_nodes(nodes: &'out [Option<Node<'out, E>>]) -> Self {
        const {
            assert!(
                size_of::<OptChild<E>>() == size_of::<Option<Node<'_, E>>>()
                    && align_of::<OptChild<E>>() == align_of::<Option<Node<'_, E>>>()
            );
        }
        let len = super::node::expect_u32_len(nodes.len());
        if len == 0 {
            Self::empty()
        } else {
            // SAFETY: `Option<Node<'out, E>>` has the exact nullable-pointer
            // representation of `OptChild<E>` (`*mut E`), and `nodes` is a live
            // immutable slice of linked `'out` children.
            unsafe { Self::from_raw_parts(nodes.as_ptr().cast::<OptChild<E>>().cast_mut(), len) }
        }
    }
}

/// A list member of child links that the analysis replaces after the node is
/// published (C++ `mutable syntax::Slice<Node*>`, `CallExpr::arguments`).
///
/// Every reader reads the member where it is called, as the C++ reads the
/// mutable member; `iter` reads it once and walks the array it read. A
/// replaced array stays allocated with the tree, so an iteration that began
/// before a `set` stays valid.
#[repr(transparent)]
pub struct OptChildListCell<E>(StableSliceCell<OptChild<E>>);

impl<E> OptChildListCell<E> {
    /// The empty list (null and 0).
    #[inline(always)]
    pub const fn none() -> Self {
        Self(StableSliceCell::none())
    }

    /// A member holding `list`.
    ///
    /// # Safety
    /// As [`OptChildListCell::set`].
    #[inline(always)]
    pub const unsafe fn new(list: Slice<*mut E>) -> Self {
        // SAFETY: OptChild<E> is a transparent *mut E; the caller's contract.
        Self(unsafe {
            StableSliceCell::new(Slice::from_raw_parts(list.as_ptr().cast(), list.len()))
        })
    }

    /// Replaces the list.
    ///
    /// # Safety
    /// As [`OptChildList::new`] for `list`; besides, the array this member held
    /// before stays allocated, in place and unchanged for as long as safe code
    /// can read the holder (an arena array of the tree does).
    #[inline(always)]
    pub unsafe fn set(&self, list: Slice<*mut E>) {
        // SAFETY: OptChild<E> is a transparent *mut E; the caller's contract.
        unsafe {
            self.0
                .set(Slice::from_raw_parts(list.as_ptr().cast(), list.len()))
        };
    }

    /// The list as the C++ value handle, for a parameter or a local view.
    ///
    /// # Safety
    /// No copy of the result is read after the record that holds this member
    /// stops being readable (the contract of [`ListLink::slice`]).
    #[inline(always)]
    pub unsafe fn slice(&self) -> Slice<*mut E> {
        let (ptr, len) = self.0.parts();
        // SAFETY: the caller's contract; the cast is layout-preserving.
        unsafe { Slice::from_raw_parts(ptr.cast(), len) }
    }

    /// The member's own address as the C++ handle's, as C++ `&record->list`:
    /// a read through it copies the handle, with `slice`'s contract, and a
    /// write through it is `set`, with `set`'s.
    #[inline(always)]
    pub const fn slice_ptr(&self) -> *mut Slice<*mut E> {
        self.0.as_ptr().cast()
    }

    #[inline(always)]
    pub fn len(&self) -> u32 {
        self.0.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline(always)]
    pub fn as_ptr(&self) -> *mut *mut E {
        self.0.parts().0.cast()
    }

    #[inline(always)]
    pub fn begin(&self) -> *mut *mut E {
        self.0.begin().cast()
    }

    #[inline(always)]
    pub fn end(&self) -> *mut *mut E {
        self.0.end().cast()
    }

    #[inline(always)]
    pub fn at(&self, index: u32) -> *mut *mut E {
        self.0.at(index).cast()
    }

    #[inline(always)]
    pub fn empty(&self) -> bool {
        self.0.empty()
    }

    /// The child links of the list the member holds now, in order.
    #[inline(always)]
    pub fn iter(&self) -> SliceIter<'_, OptChild<E>> {
        self.0.iter()
    }
}

// Lane syntax-forms: the readers OptChildList has, for the list a cell holds
// (BracedInitList::elements became one). Each reads the member once and lends
// the array it read for the borrow of the holder: by set's contract that
// array stays allocated, in place and unchanged for as long as safe code can
// read the holder, even after the member is replaced.
impl<E> OptChildListCell<E> {
    /// The child links of the list the member holds now, as a Rust slice;
    /// tests the count (see [`Slice::as_slice`]).
    pub fn as_slice(&self) -> &[OptChild<E>] {
        self.0.as_slice()
    }

    /// The child links of the list the member holds now as a zero-cost slice of
    /// `Option<Node<'_, E>>`.
    #[inline(always)]
    pub fn as_nodes(&self) -> &[Option<Node<'_, E>>] {
        opt_child_slice_as_nodes(self.as_slice())
    }

    /// The child link at `index` of the list the member holds now, or `None`
    /// past its end (bounds-tested).
    pub fn get(&self, index: u32) -> Option<&OptChild<E>> {
        self.0.get(index)
    }
}

/// A list member of a syntax record whose elements are plain records, which
/// is replaced after the record is published ([`ListLink`] for a late member:
/// C++ `ParameterDeclaration::specifiers` of a C identifier-list parameter,
/// written when the function definition's parameter declarations are read).
///
/// The same layout as [`ListLink`] (one `Slice`) and the same safe readers.
/// Every reader reads the member where it is called, as the C++ reads the
/// member; `iter`, `as_slice` and `get` read it once and lend the array they
/// read for the borrow of the holder. A replaced array stays allocated with
/// the tree (`set`'s contract), so a view taken before a replacement stays
/// valid. There is no `slice_ref`: a reference to the stored handle would
/// alias a later store.
///
/// Safe code stores only through a [`LateRecord`](super::node::LateRecord)
/// token (`fill_list`), which the record's publication makes at the record's
/// own brand, or into a draft (`set_list_cell`).
///
/// Neither `Copy` nor `Clone`:
///
/// ```compile_fail,E0277
/// use urc_memory::arena_slice::ListLinkCell;
/// fn twice(list: &ListLinkCell<u64>) -> ListLinkCell<u64> {
///     <ListLinkCell<u64> as Clone>::clone(list)
/// }
/// ```
///
/// A store is unsafe outside its token:
///
/// ```compile_fail,E0133
/// use urc_memory::arena_slice::{ListLinkCell, Slice};
/// fn store(list: &ListLinkCell<u64>, items: Slice<u64>) {
///     list.set(items);
/// }
/// ```
///
/// A [`view`](ListLinkCell::view) does not outlive the holder:
///
/// ```compile_fail,E0515
/// use urc_memory::arena_slice::{ArenaSlice, ListLinkCell};
/// fn keep() -> ArenaSlice<'static, u64> {
///     let list = ListLinkCell::<u64>::none();
///     list.view()
/// }
/// ```
///
/// Nor shared across threads:
///
/// ```compile_fail,E0277
/// use urc_memory::arena_slice::ListLinkCell;
/// fn shared<T: Sync>(_: &T) {}
/// fn away(list: &ListLinkCell<u64>) {
///     shared(list);
/// }
/// ```
#[repr(transparent)]
pub struct ListLinkCell<T>(StableSliceCell<T>);

const _: () = assert!(
    size_of::<ListLinkCell<u64>>() == size_of::<ListLink<u64>>()
        && align_of::<ListLinkCell<u64>>() == align_of::<ListLink<u64>>()
);

impl<T> ListLinkCell<T> {
    /// The empty list (null and 0).
    #[inline(always)]
    pub const fn none() -> Self {
        Self(StableSliceCell::none())
    }

    /// A member holding `list`.
    ///
    /// # Safety
    /// As [`ListLinkCell::set`].
    #[inline(always)]
    pub const unsafe fn new(list: Slice<T>) -> Self {
        // SAFETY: the caller's contract, which includes StableSliceCell's.
        Self(unsafe { StableSliceCell::new(list) })
    }

    /// Replaces the list.
    ///
    /// # Safety
    /// As [`ListLink::new`] for `list`; besides, the array this member held
    /// before stays allocated, in place and unchanged for as long as safe code
    /// can read the holder (an arena array of the tree does).
    #[inline(always)]
    pub unsafe fn set(&self, list: Slice<T>) {
        // SAFETY: the caller's contract, which includes StableSliceCell::set's.
        unsafe { self.0.set(list) };
    }

    /// The list as the C++ value handle, for a parameter or a local view.
    ///
    /// # Safety
    /// As [`ListLink::slice`]: no copy of the result is read after the record
    /// that holds this member stops being readable.
    #[inline(always)]
    pub unsafe fn slice(&self) -> Slice<T> {
        let (ptr, len) = self.0.parts();
        // SAFETY: the caller's contract; the parts are the stored handle's.
        unsafe { Slice::from_raw_parts(ptr, len) }
    }

    /// The member's own address, as C++ `&record->list`: a read through it
    /// copies the handle, with `slice`'s contract, and a write through it is
    /// `set`, with `set`'s.
    #[inline(always)]
    pub const fn slice_ptr(&self) -> *mut Slice<T> {
        self.0.as_ptr()
    }

    /// The element count (C++ `size`).
    #[inline(always)]
    pub fn len(&self) -> u32 {
        self.0.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The element pointer (C++ `data`, `begin()`).
    #[inline(always)]
    pub fn as_ptr(&self) -> *mut T {
        self.0.parts().0
    }

    #[inline(always)]
    pub fn begin(&self) -> *mut T {
        self.0.begin()
    }

    #[inline(always)]
    pub fn end(&self) -> *mut T {
        self.0.end()
    }

    /// The address of element `index`, computed without reading it.
    #[inline(always)]
    pub fn at(&self, index: u32) -> *mut T {
        self.0.at(index)
    }

    #[inline(always)]
    pub fn empty(&self) -> bool {
        self.0.empty()
    }

    /// The elements of the list the member holds now, in order (see
    /// [`Slice::iter`]): no test but the end.
    #[inline(always)]
    pub fn iter(&self) -> SliceIter<'_, T> {
        self.0.iter()
    }

    /// The elements of the list the member holds now, as a Rust slice; tests
    /// the count (see [`Slice::as_slice`]).
    pub fn as_slice(&self) -> &[T] {
        self.0.as_slice()
    }

    /// The element at `index` of the list the member holds now, or `None`
    /// past its end (bounds-tested).
    pub fn get(&self, index: u32) -> Option<&T> {
        self.0.get(index)
    }
}

impl<T> ListLinkCell<T> {
    /// The list the member holds now, by value at the borrow of the holder
    /// (C++ the `Slice` copied out of the member), for a function written
    /// for list members: [`ListLink::view`] gives the same for a plain
    /// member. By `set`'s contract the array stays allocated for the
    /// borrow, also after the member is replaced.
    #[inline(always)]
    pub fn view(&self) -> ArenaSlice<'_, T> {
        ArenaSlice::from_list_link_cell(self)
    }
}

impl<'a, T> IntoIterator for &'a ListLinkCell<T> {
    type Item = &'a T;
    type IntoIter = SliceIter<'a, T>;

    #[inline(always)]
    fn into_iter(self) -> SliceIter<'a, T> {
        self.iter()
    }
}

/// A pointer member of a syntax record to an arena array whose length another
/// member gives, which the analysis may replace after the node is published
/// (C++ `const Identifier** designators` of `BracedInitList`, which the
/// analyzer's whole-list assignment rewrites).
///
/// The elements are read through the raw pointer `get` returns, as the C++
/// indexes the array: those reads stay unsafe. What the type carries is that
/// only unsafe code stores a pointer (`new` and `set`), so the readers of a
/// record reached through a node handle may rely on their contract. It has
/// the pointer's layout.
#[repr(transparent)]
pub struct ArrayLinkCell<T>(Cell<*mut T>);

impl<T> ArrayLinkCell<T> {
    /// A null member (no array).
    #[inline(always)]
    pub const fn null() -> Self {
        Self(Cell::new(std::ptr::null_mut()))
    }

    /// A member holding `array`.
    ///
    /// # Safety
    /// As [`ArrayLinkCell::set`].
    #[inline(always)]
    pub const unsafe fn new(array: *mut T) -> Self {
        Self(Cell::new(array))
    }

    /// The array (C++ the member's value); null for none.
    #[inline(always)]
    pub fn get(&self) -> *mut T {
        self.0.get()
    }

    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.0.get().is_null()
    }

    /// Replaces the array.
    ///
    /// # Safety
    /// `array` is null or addresses as many initialised elements as the
    /// holder's record documents (for `BracedInitList::designators`, one per
    /// element of `elements`), in storage that stays allocated and in place
    /// for as long as safe code can read the holder; the array held before
    /// stays allocated as long (an arena array of the tree does).
    #[inline(always)]
    pub unsafe fn set(&self, array: *mut T) {
        self.0.set(array);
    }
}

impl<T> Zeroed for ArrayLinkCell<T> {
    const ZEROED: Self = Self::null();
}

// C++ default-initialization leaves a pointer member indeterminate.
impl<T> CppDefault for ArrayLinkCell<T> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const _: () = assert!(size_of::<ArrayLinkCell<*const u8>>() == size_of::<*mut *const u8>());

/// The elements of a [`PairedOptChildListCell`], for reading only.
///
/// An [`OptChildListCell<E>`] that is not one to the rest of the leaf: not a
/// [`CopyLink`](super::node::CopyLink), and no setter or reader that takes an
/// `OptChildListCell` projection names it. The pair's designator array is as
/// long as the elements it was installed with, so the elements may only change
/// together with it ([`PairedOptChildListCell::set_pair`] and the paired
/// setters): a member copy or a list setter that replaced them alone would
/// leave a longer list over a shorter designator array.
///
/// ```compile_fail,E0277
/// use urc_memory::arena_slice::PairedOptChildListCell;
/// use urc_memory::node::{DraftCopy, LinkCopy};
/// struct R { p: PairedOptChildListCell<u64, u16> }
/// impl DraftCopy for R {
///     fn copy_plain(_: &Self) -> Self { R { p: PairedOptChildListCell::empty() } }
///     fn copy_links(links: &mut LinkCopy<'_, Self>) {
///         links.link(|r| &r.p.elements);
///     }
/// }
/// ```
///
/// ```compile_fail,E0308
/// use urc_memory::arena_slice::{ArenaSlice, PairedOptChildListCell};
/// use urc_memory::node::DraftVal;
/// struct R { p: PairedOptChildListCell<u64, u16> }
/// let mut d = DraftVal::new(R { p: PairedOptChildListCell::empty() });
/// d.set_opt_child_list_cell(|r| &r.p.elements, ArenaSlice::empty());
/// ```
#[repr(transparent)]
pub struct PairedElements<E>(OptChildListCell<E>);

impl<E> PairedElements<E> {
    #[inline(always)]
    pub fn len(&self) -> u32 {
        self.0.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline(always)]
    pub fn as_ptr(&self) -> *mut *mut E {
        self.0.as_ptr()
    }

    #[inline(always)]
    pub fn begin(&self) -> *mut *mut E {
        self.0.begin()
    }

    #[inline(always)]
    pub fn end(&self) -> *mut *mut E {
        self.0.end()
    }

    #[inline(always)]
    pub fn at(&self, index: u32) -> *mut *mut E {
        self.0.at(index)
    }

    #[inline(always)]
    pub fn empty(&self) -> bool {
        self.0.empty()
    }

    /// The child links of the list, in order.
    #[inline(always)]
    pub fn iter(&self) -> SliceIter<'_, OptChild<E>> {
        self.0.iter()
    }

    /// The child links of the list as a Rust slice (see
    /// [`OptChildListCell::as_slice`]).
    #[inline(always)]
    pub fn as_slice(&self) -> &[OptChild<E>] {
        self.0.as_slice()
    }

    /// The children as optional nodes (see [`OptChildListCell::as_nodes`]).
    #[inline(always)]
    pub fn as_nodes(&self) -> &[Option<Node<'_, E>>] {
        self.0.as_nodes()
    }

    /// The child link at `index` (see [`OptChildListCell::get`]).
    #[inline(always)]
    pub fn get(&self, index: u32) -> Option<&OptChild<E>> {
        self.0.get(index)
    }
}

/// Read-only field view of [`PairedOptChildListCell`] exposed via `Deref` (no
/// `DerefMut`), keeping `elements`, `trailing_comma`, and `has_c_designators`
/// readable at their exact C++ offsets while sealing `designators` mutations.
/// `elements` is a [`PairedElements`]: neither a member copy nor a list setter
/// names it, so the leaf replaces it only together with `designators`.
#[repr(C)]
pub struct PairedOptChildListHead<E, D> {
    pub elements: PairedElements<E>,
    pub trailing_comma: Cell<bool>,
    pub has_c_designators: Cell<bool>,
    designators: ArrayLinkCell<D>,
}

/// Paired `OptChildListCell<E>` + two `Cell<bool>` flags + optional parallel
/// `ArrayLinkCell<D>` (exact 32-byte layout of C++ `BracedInitList`'s
/// `elements`, `trailing_comma`, `has_c_designators`, `designators`).
///
/// Pairing guarantees that whenever `designators` is non-null it has at least
/// `elements.len()` initialized `D` entries, so safe readers can index it
/// without raw pointer arithmetic.
#[repr(transparent)]
pub struct PairedOptChildListCell<E, D>(PairedOptChildListHead<E, D>);

impl<E, D> std::ops::Deref for PairedOptChildListCell<E, D> {
    type Target = PairedOptChildListHead<E, D>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<E, D> PairedOptChildListCell<E, D> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self(PairedOptChildListHead {
            elements: PairedElements(OptChildListCell::none()),
            trailing_comma: Cell::new(false),
            has_c_designators: Cell::new(false),
            designators: ArrayLinkCell::null(),
        })
    }

    #[inline(always)]
    pub fn elements(&self) -> &PairedElements<E> {
        &self.0.elements
    }

    #[inline(always)]
    pub fn elements_len(&self) -> u32 {
        self.0.elements.len()
    }

    #[inline(always)]
    pub fn designators_raw(&self) -> *mut D {
        self.0.designators.get()
    }

    #[inline(always)]
    pub fn has_designators(&self) -> bool {
        !self.0.designators.is_null()
    }

    #[inline(always)]
    pub fn designators_slice(&self) -> Option<&[D]> {
        let ptr = self.0.designators.get();
        if ptr.is_null() {
            return None;
        }
        let len = self.0.elements.len() as usize;
        if len == 0 {
            return Some(&[]);
        }
        // SAFETY: `set_pair` / `set_designators` guarantee a non-null array
        // holds at least `elements.len()` initialized `D` entries that stay
        // allocated and immutable for as long as safe code can read `&self`.
        Some(unsafe { std::slice::from_raw_parts(ptr, len) })
    }

    /// Replace both `elements` and `designators` atomically.
    ///
    /// # Safety
    /// `elements` satisfies `OptChildListCell::set`, and `designators` is null
    /// or satisfies `ArrayLinkCell::set` with at least `elements.len()` entries.
    #[inline(always)]
    pub unsafe fn set_pair(&self, elements: Slice<*mut E>, designators: *mut D) {
        // SAFETY: caller certifies both slices and length coupling.
        unsafe {
            self.0.elements.0.set(elements);
            self.0.designators.set(designators);
        }
    }

    /// Replace `elements` while clearing `designators` to null (always length-safe).
    ///
    /// # Safety
    /// `elements` satisfies `OptChildListCell::set`.
    #[inline(always)]
    pub unsafe fn set_elements_only(&self, elements: Slice<*mut E>) {
        // SAFETY: clearing `designators` preserves the length invariant.
        unsafe {
            self.0.designators.set(std::ptr::null_mut());
            self.0.elements.0.set(elements);
        }
    }

    /// Replace `designators` for the current `elements.len()`.
    ///
    /// # Safety
    /// `designators` is null or holds at least `self.elements.len()` initialized
    /// `D` entries staying live and immutable for the holder's lifetime.
    #[inline(always)]
    pub unsafe fn set_designators(&self, designators: *mut D) {
        // SAFETY: caller guarantees `designators` matches `elements.len()`.
        unsafe { self.0.designators.set(designators) };
    }
}

impl<E, D> Zeroed for PairedOptChildListCell<E, D> {
    const ZEROED: Self = Self::empty();
}

impl<E, D> CppDefault for PairedOptChildListCell<E, D> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const _: () = assert!(
    size_of::<PairedOptChildListCell<u8, *const u8>>() == 4 * size_of::<usize>()
        && align_of::<PairedOptChildListCell<u8, *const u8>>() == size_of::<usize>()
);

/// Compact 16-byte `#[repr(C)]` arena-owned slice of `&T` references paired
/// with an inline 4-byte `aux` field (e.g., `Type::hash`, `TemplateHead::ordinal`,
/// `FunctionTemplateFacts::depth`), an optional tagged single `&Extra` mode
/// (e.g., `Type` subobject designation), an optional tagged linked
/// `Node<'_, Extra2>` mode (e.g., `Type` runtime array bound `Node<'_, Expr>`),
/// or an opaque raw payload when `len == 0`.
///
/// Bit 31 of `len` (`PACKED_REF_EXTRA_TAG`) marks an `&Extra` target; bit 30
/// (`PACKED_REF_EXTRA2_TAG`) marks a linked `Node<'_, Extra2>` target;
/// otherwise `len` (`< 2^30`) is the number of initialized `&T` elements at
/// `data`. Neither `Copy` nor `Clone`: arena-backed targets can only be written
/// via [`crate::arena_h::ArenaNode`] or [`crate::node::DraftVal`] setters,
/// tying the target lifetime to the stationary `'id` holder.
///
/// Invariant in `T`, `Extra` and `Extra2`: the setters store through a shared
/// projection to this field, so a covariant marker would let a projection name
/// the field at a supertype (`&'s U` for a declared `&'static U`) and store
/// targets that the declared type then reads back too long. `aux` is a plain
/// public field and keeps a plain field's variance.
///
/// ```
/// use urc_memory::arena_slice::PackedRefSlice;
/// use urc_memory::node::DraftVal;
/// struct Rec<'a> {
///     params: PackedRefSlice<&'a u64, u32>,
/// }
/// let x = 7u64;
/// let inner: [&u64; 1] = [&x];
/// let outer: [&&u64; 1] = [&inner[0]];
/// let mut draft = DraftVal::new(Rec { params: PackedRefSlice::empty(0) });
/// draft.set_ref_slice(|r| &r.params, &outer);
/// assert_eq!(**draft.params.as_ref_slice()[0], 7);
/// ```
///
/// A field declared with `'static` elements no longer accepts shorter ones
/// (S-I-A3):
///
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::PackedRefSlice;
/// use urc_memory::node::DraftVal;
/// struct Rec {
///     params: PackedRefSlice<&'static u64, u32>,
/// }
/// let leaked: &'static u64 = {
///     let short = Box::new(0x5eed_u64);
///     let inner: [&u64; 1] = [&*short];
///     let outer: [&&u64; 1] = [&inner[0]];
///     let mut draft = DraftVal::new(Rec { params: PackedRefSlice::empty(0) });
///     draft.set_ref_slice(|r| &r.params, &outer);
///     *draft.params.as_ref_slice()[0]
/// };
/// println!("{leaked}");
/// ```
#[repr(C)]
pub struct PackedRefSlice<T, Aux = u32, Extra = (), Extra2 = ()> {
    data: Cell<*const u8>,
    len: Cell<u32>,
    pub aux: Aux,
    _marker: PhantomData<(*mut *const T, *mut Extra, *mut Extra2)>,
}

pub(crate) const PACKED_REF_EXTRA_TAG: u32 = 0x8000_0000;
pub(crate) const PACKED_REF_EXTRA2_TAG: u32 = 0x4000_0000;
const PACKED_REF_LEN_MASK: u32 = 0x3fff_ffff;

impl<T, Aux, Extra, Extra2> PackedRefSlice<T, Aux, Extra, Extra2> {
    #[inline(always)]
    pub const fn empty(aux: Aux) -> Self {
        Self {
            data: Cell::new(std::ptr::null()),
            len: Cell::new(0),
            aux,
            _marker: PhantomData,
        }
    }

    /// Construct with `len == 0` and an opaque raw pointer payload (never
    /// dereferenced by [`Self::as_ref_slice`], [`Self::as_extra`], or
    /// [`Self::as_extra2_node`]).
    #[inline(always)]
    pub const fn with_raw_payload(payload: *const u8, aux: Aux) -> Self {
        Self {
            data: Cell::new(payload),
            len: Cell::new(0),
            aux,
            _marker: PhantomData,
        }
    }

    #[inline(always)]
    pub fn len(&self) -> u32 {
        self.len.get() & PACKED_REF_LEN_MASK
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline(always)]
    pub fn has_extra(&self) -> bool {
        (self.len.get() & PACKED_REF_EXTRA_TAG) != 0
    }

    #[inline(always)]
    pub fn has_extra2(&self) -> bool {
        (self.len.get() & PACKED_REF_EXTRA2_TAG) != 0
    }

    #[inline(always)]
    pub fn raw_payload(&self) -> *const u8 {
        self.data.get()
    }

    #[inline(always)]
    pub fn as_ptr(&self) -> *const *const T {
        self.data.get().cast()
    }

    /// Store an opaque raw payload with `len == 0` (clears any slice/extra tag).
    #[inline(always)]
    pub fn set_raw_payload(&self, payload: *const u8) {
        self.len.set(0);
        self.data.set(payload);
    }

    /// Borrow the stored `&T` slice (`&[]` when empty or holding an `Extra`,
    /// `Extra2`, or opaque payload).
    #[inline(always)]
    pub fn as_ref_slice(&self) -> &[&T] {
        let count = self.len.get() & PACKED_REF_LEN_MASK;
        if count == 0 {
            return &[];
        }
        // SAFETY: a nonzero masked length (`1..PACKED_REF_EXTRA2_TAG`) is
        // written exclusively by `set_raw_slice` / `ArenaNode::set_ref_slice` /
        // `DraftVal::set_ref_slice` with `count` initialized `&T` elements
        // living at least as long as this stationary holder.
        unsafe { std::slice::from_raw_parts(self.data.get().cast::<&T>(), count as usize) }
    }

    /// Borrow the stored `&Extra`, if set in extra mode.
    #[inline(always)]
    pub fn as_extra(&self) -> Option<&Extra> {
        if (self.len.get() & PACKED_REF_EXTRA_TAG) == 0 {
            return None;
        }
        // SAFETY: `PACKED_REF_EXTRA_TAG` is written exclusively by
        // `set_raw_extra` / `ArenaNode::set_ref_extra` /
        // `DraftVal::set_ref_extra` with a non-null live `&Extra` valid for at
        // least this stationary holder's lifetime.
        Some(unsafe { &*self.data.get().cast::<Extra>() })
    }

    /// Borrow the stored linked `Node<'_, Extra2>`, if set in extra2 mode.
    #[inline(always)]
    pub fn as_extra2_node(&self) -> Option<Node<'_, Extra2>> {
        if (self.len.get() & PACKED_REF_EXTRA2_TAG) == 0 {
            return None;
        }
        // SAFETY: `PACKED_REF_EXTRA2_TAG` is written exclusively by
        // `set_raw_extra2` / `ArenaNode::set_ref_extra2_node` /
        // `DraftVal::set_ref_extra2_node` with a non-null linked `Extra2` node
        // (carrying whole-record provenance) valid for at least this stationary
        // holder's lifetime.
        Some(unsafe { Node::from_ptr(self.data.get().cast::<Extra2>()) })
    }

    /// # Safety
    /// If `len != 0`, `ptr` must address `len` (`< 2^30`) initialized `&T`
    /// pointers whose array and pointees stay live and immutable (outside
    /// interior cells) for at least as long as this holder is readable.
    #[inline(always)]
    pub unsafe fn set_raw_slice(&self, ptr: *const *const T, len: u32) {
        if len >= PACKED_REF_EXTRA2_TAG {
            super::node::slice_len_overflow();
        }
        self.data.set(ptr.cast::<u8>());
        self.len.set(len);
    }

    /// # Safety
    /// `extra` must be non-null and address a live, shareable `Extra` valid for
    /// at least as long as this holder is readable.
    #[inline(always)]
    pub unsafe fn set_raw_extra(&self, extra: *const Extra) {
        debug_assert!(!extra.is_null());
        self.data.set(extra.cast::<u8>());
        self.len.set(PACKED_REF_EXTRA_TAG);
    }

    /// # Safety
    /// `extra2` must be non-null and address a live linked `Extra2` node (with
    /// provenance over its whole allocated record) valid for at least as long
    /// as this holder is readable.
    #[inline(always)]
    pub unsafe fn set_raw_extra2(&self, extra2: *const Extra2) {
        debug_assert!(!extra2.is_null());
        self.data.set(extra2.cast::<u8>());
        self.len.set(PACKED_REF_EXTRA2_TAG);
    }
}

const _: () = {
    assert!(
        size_of::<PackedRefSlice<u64, u32, u64>>() == crate::host_layout(12, 16)
            && std::mem::align_of::<PackedRefSlice<u64, u32, u64>>() == size_of::<usize>()
    );
    assert!(
        size_of::<PackedRefSlice<u64, u32, u64, u32>>() == crate::host_layout(12, 16)
            && std::mem::align_of::<PackedRefSlice<u64, u32, u64, u32>>() == size_of::<usize>()
    );
};

/// 8-byte `#[repr(C)]` header immediately followed in the same arena
/// allocation by `count * width` initialized payload bytes (matching C++
/// `StringLiteralValue` layout: `count: u32`, `aux_a: A`, `width: u8`,
/// `aux_b: B`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountedByteHeader<A, B> {
    pub count: u32,
    pub aux_a: A,
    pub width: u8,
    pub aux_b: B,
}

const _: () = assert!(
    size_of::<CountedByteHeader<u8, bool>>() == 8 && align_of::<CountedByteHeader<u8, bool>>() == 4
);

type CountedByteTypes<A, B> = PhantomData<(fn(A) -> A, fn(B) -> B)>;
/// Nullable 8-byte link to an arena-allocated [`CountedByteHeader<A, B>`]
/// immediately followed in the same allocation by `count * width` initialized
/// bytes.
///
/// Neither `Copy` nor `Clone`, so safe code cannot smuggle a handle past the
/// enclosing record's arena lifetime or forge a non-null pointer.
///
/// Invariant in `A` and `B` (the zero-sized `fn(A) -> A`, `fn(B) -> B`
/// markers): a [`DraftCopy`](crate::node::DraftCopy) copy writes the link
/// through a shared projection ([`LinkCopy::link`](crate::node::LinkCopy::link)),
/// which must name the member at exactly its declared type; a covariant
/// header type would let it name a link to `&'static` header members at a
/// shorter type and store a link to shorter ones (pinned in
/// [`CopyLink`](crate::node::CopyLink)'s variance table).
#[repr(transparent)]
pub struct CountedByteLink<A, B>(*const CountedByteHeader<A, B>, CountedByteTypes<A, B>);

const _: () = assert!(
    size_of::<CountedByteLink<u8, bool>>() == size_of::<usize>()
        && align_of::<CountedByteLink<u8, bool>>() == size_of::<usize>()
);

impl<A, B> CountedByteLink<A, B> {
    #[inline(always)]
    pub const fn null() -> Self {
        Self(std::ptr::null(), PhantomData)
    }

    #[inline(always)]
    pub const fn is_null(&self) -> bool {
        self.0.is_null()
    }

    #[inline(always)]
    pub const fn as_ptr(&self) -> *const CountedByteHeader<A, B> {
        self.0
    }

    /// Wrap a raw pointer to a header-plus-tail arena allocation.
    ///
    /// # Safety
    /// `ptr` is either null, or points (with provenance covering the whole
    /// header-plus-tail allocation) to a live, immutable arena allocation
    /// containing an initialized `CountedByteHeader<A, B>` immediately
    /// followed by `hdr.count as usize * hdr.width as usize` initialized
    /// bytes, valid for at least the containing record's lifetime.
    #[inline(always)]
    pub const unsafe fn from_raw(ptr: *const CountedByteHeader<A, B>) -> Self {
        Self(ptr, PhantomData)
    }

    /// Borrow the header and its trailing `count * width` byte slice, or
    /// `None` when null.
    #[inline(always)]
    pub fn get(&self) -> Option<(&CountedByteHeader<A, B>, &[u8])> {
        if self.0.is_null() {
            return None;
        }
        // SAFETY: `from_raw`'s contract guarantees a non-null `self.0`
        // addresses an initialized, immutable `CountedByteHeader<A, B>` valid
        // for at least `&self`.
        let hdr = unsafe { &*self.0 };
        let Some(len) = (hdr.count as usize).checked_mul(hdr.width as usize) else {
            super::node::slice_len_overflow()
        };
        if len == 0 {
            return Some((hdr, &[]));
        }
        // SAFETY: `from_raw`'s contract guarantees `self.0` carries provenance
        // over the full header-plus-tail allocation containing `len`
        // initialized immutable bytes immediately after the header, valid for
        // at least `&self`.
        let tail = unsafe { std::slice::from_raw_parts(self.0.add(1).cast::<u8>(), len) };
        Some((hdr, tail))
    }
}

impl<A, B> CppDefault for CountedByteLink<A, B> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

type CountedByteBorrow<'t, A, B> =
    PhantomData<(&'t CountedByteHeader<A, B>, fn(A) -> A, fn(B) -> B)>;
/// A shared handle to an arena record that is a [`CountedByteHeader<A, B>`]
/// immediately followed by `count * width` bytes, readable and never written
/// for `'t`: what [`DraftVal::set_counted_bytes`](crate::node::DraftVal::set_counted_bytes)
/// links (a C string literal's value). It keeps the provenance of the whole
/// record, which a `&CountedByteHeader` would not, and is `Copy` as a shared
/// reference is. Invariant in `A` and `B`, as [`CountedByteLink`] is.
#[repr(transparent)]
pub struct CountedBytes<'t, A, B>(
    NonNull<CountedByteHeader<A, B>>,
    CountedByteBorrow<'t, A, B>,
);

impl<A, B> Clone for CountedBytes<'_, A, B> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<A, B> Copy for CountedBytes<'_, A, B> {}

impl<A, B> CountedBytes<'_, A, B> {
    #[inline(always)]
    pub const fn as_ptr(self) -> *const CountedByteHeader<A, B> {
        self.0.as_ptr()
    }
}

impl<'id> super::arena_h::MonotonicArena<'id> {
    /// Allocate one header followed by its byte payload. Build the header
    /// after allocation, in the order of C++'s string literal value write.
    #[inline(always)]
    pub fn copy_counted_bytes<A: Copy + 'id, B: Copy + 'id>(
        self,
        bytes: &[u8],
        header: impl FnOnce() -> CountedByteHeader<A, B>,
    ) -> Result<CountedBytes<'id, A, B>, super::BadAlloc> {
        let size = size_of::<CountedByteHeader<A, B>>()
            .checked_add(bytes.len())
            .ok_or(super::BadAlloc)?;
        let storage = self.allocate(size, align_of::<CountedByteHeader<A, B>>())?;
        let record = NonNull::new(storage.cast::<CountedByteHeader<A, B>>())
            .expect("arena allocation is non-null");
        let header = header();
        assert_eq!(
            (header.count as usize).checked_mul(header.width as usize),
            Some(bytes.len()),
            "encoded string byte count mismatch"
        );
        // SAFETY: fresh aligned storage holds exactly the header and the
        // checked byte count. Monotonic allocation excludes overlap with
        // bytes and keeps this entire record live through 'id. Publish only
        // its immutable handle, retaining the allocation's full provenance.
        unsafe {
            record.as_ptr().write(header);
            std::ptr::copy_nonoverlapping(
                bytes.as_ptr(),
                record.as_ptr().add(1).cast(),
                bytes.len(),
            );
        }
        Ok(CountedBytes(record, PhantomData))
    }
}

type BrandedSlice<'id, T> = PhantomData<(&'id [T], fn(&'id ()) -> &'id ())>;
/// Invariant `'id`-branded handle to a monotonic-arena slice of `T` elements
/// (typically `Link<U>` or `Copy` records). Invariance in `'id` ensures that
/// interior-mutable [`Link<U>`] slots inside this slice can only be written
/// with targets living at least as long as `'id`.
#[repr(C)]
pub struct ArenaCellSlice<'id, T> {
    data: *const T,
    len: u32,
    _brand: BrandedSlice<'id, T>,
}

impl<T> Clone for ArenaCellSlice<'_, T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for ArenaCellSlice<'_, T> {}

impl<'id, T> ArenaCellSlice<'id, T> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self {
            data: std::ptr::null(),
            len: 0,
            _brand: PhantomData,
        }
    }

    /// Wrap an `'id`-lived slice of `Copy` (interior-mutability-free) elements
    /// as an [`ArenaCellSlice<'id, T>`].
    #[inline(always)]
    pub fn from_copy_slice(slice: &'id [T]) -> Self
    where
        T: Copy,
    {
        Self {
            data: slice.as_ptr(),
            len: super::node::expect_u32_len(slice.len()),
            _brand: PhantomData,
        }
    }

    /// # Safety
    /// If `len != 0`, `data` points to `len` initialized `T` elements allocated
    /// directly in the `'id` monotonic arena (never a shorter- or longer-lived
    /// allocation when `T` contains interior-mutable links).
    #[inline(always)]
    pub const unsafe fn from_raw_parts(data: *const T, len: u32) -> Self {
        Self {
            data,
            len,
            _brand: PhantomData,
        }
    }

    #[inline(always)]
    pub const fn len(self) -> u32 {
        self.len
    }

    #[inline(always)]
    pub const fn is_empty(self) -> bool {
        self.len == 0
    }

    #[inline(always)]
    pub const fn as_ptr(self) -> *const T {
        self.data
    }

    /// Shorten this slice to its first `len` elements while preserving
    /// `self.data` (keeping any non-null empty sentinel pointer when `len == 0`).
    #[inline(always)]
    pub fn prefix(self, len: u32) -> Self {
        if len > self.len {
            super::node::index_out_of_bounds();
        }
        Self {
            data: self.data,
            len,
            _brand: PhantomData,
        }
    }

    #[inline(always)]
    pub fn as_slice(self) -> &'id [T] {
        if self.len == 0 {
            &[]
        } else {
            // SAFETY: `from_raw_parts` guarantees `len` initialized elements
            // live in the `'id` monotonic arena.
            unsafe { std::slice::from_raw_parts(self.data, self.len as usize) }
        }
    }
}

impl<'id, T: 'id> ArenaCellSlice<'id, super::arena_link::Link<T>> {
    /// Safely store an optional AST [`Node<'t, T>`] (`'t: 'id`) into slot `index`.
    #[inline(always)]
    pub fn set_node<'t: 'id>(self, index: usize, target: Option<Node<'t, T>>) {
        let Some(slot) = self.as_slice().get(index) else {
            super::node::index_out_of_bounds()
        };
        let target_ptr = target.map_or(std::ptr::null_mut(), Node::as_ptr);
        // SAFETY: `self` is an invariant `'id` arena slice and `target` lives
        // for `'t: 'id` with whole-node provenance.
        unsafe { slot.set(target_ptr) };
    }

    /// Safely store an optional `&'t T` (`'t: 'id`) into slot `index`.
    #[inline(always)]
    pub fn set_ref<'t: 'id>(self, index: usize, target: Option<&'t T>)
    where
        T: super::arena_link::LinkTarget<Reach = super::arena_link::reach::Narrow>,
    {
        let Some(slot) = self.as_slice().get(index) else {
            super::node::index_out_of_bounds()
        };
        let target_ptr = target.map_or(std::ptr::null(), std::ptr::from_ref);
        // SAFETY: `self` is an invariant `'id` arena slice and `target` lives
        // for `'t: 'id`.
        unsafe { slot.set(target_ptr) };
    }

    /// Safely store an optional non-polymorphic AST [`RefNode<'t, T>`] (`'t: 'id`)
    /// into slot `index`.
    #[inline(always)]
    pub fn set_ref_node<'t: 'id>(self, index: usize, target: Option<RefNode<'t, T>>)
    where
        T: super::arena_link::LinkTarget<Reach = super::arena_link::reach::Narrow>,
    {
        let Some(slot) = self.as_slice().get(index) else {
            super::node::index_out_of_bounds()
        };
        let target_ptr = target.map_or(std::ptr::null_mut(), RefNode::as_ptr);
        // SAFETY: `self` is an invariant `'id` arena slice and `target` lives
        // for `'t: 'id`.
        unsafe { slot.set(target_ptr) };
    }

    /// Safely store an optional whole-record [`GraphRef<'t, T>`] (`'t: 'id`)
    /// into slot `index`.
    #[inline(always)]
    pub fn set_graph<'t: 'id>(self, index: usize, target: Option<super::derived::GraphRef<'t, T>>) {
        let Some(slot) = self.as_slice().get(index) else {
            super::node::index_out_of_bounds()
        };
        let target_ptr = target.map_or(std::ptr::null_mut(), super::derived::GraphRef::as_ptr);
        // SAFETY: `self` is an invariant `'id` arena slice and `target` lives
        // for `'t: 'id` with whole-record provenance.
        unsafe { slot.set(target_ptr) };
    }

    /// Safely store an optional stationary [`ArenaNode<'t, T>`] (`'t: 'id`)
    /// into slot `index`.
    #[inline(always)]
    pub fn set_arena_node<'t: 'id>(
        self,
        index: usize,
        target: Option<super::arena_h::ArenaNode<'t, T>>,
    ) {
        let Some(slot) = self.as_slice().get(index) else {
            super::node::index_out_of_bounds()
        };
        let target_ptr = target.map_or(std::ptr::null_mut(), super::arena_h::ArenaNode::as_ptr);
        // SAFETY: `self` is an invariant `'id` arena slice and `target` lives
        // for `'t: 'id` with whole-record provenance.
        unsafe { slot.set(target_ptr) };
    }

    /// Copy slot `src_index` from a live `'t`-borrowed `Link<T>` slice (`'t: 'id`)
    /// into slot `dst_index`, preserving full stored pointer provenance (AST,
    /// `GraphRef`, or plain ref).
    #[inline(always)]
    pub fn copy_from<'t: 'id>(
        self,
        dst_index: usize,
        src: &'t [super::arena_link::Link<T>],
        src_index: usize,
    ) {
        let Some(dst_slot) = self.as_slice().get(dst_index) else {
            super::node::index_out_of_bounds()
        };
        let Some(src_slot) = src.get(src_index) else {
            super::node::index_out_of_bounds()
        };
        let src_ptr = src_slot.ptr();
        // SAFETY: `src` is borrowed for `'t: 'id`, so every non-null target stored in
        // `src[src_index]` meets `Link::set`'s contract for at least `'id`;
        // `self` is an invariant `'id` arena slice.
        unsafe { dst_slot.set(src_ptr) };
    }
}

/// View a slice of `Option<&'t T>` whose elements are all `Some` as `&[&'t T]`
/// with zero allocation, returning `None` if any element is `None`.
#[inline]
pub fn all_some_refs<'s, 't, T>(slice: &'s [Option<&'t T>]) -> Option<&'s [&'t T]> {
    const {
        assert!(
            size_of::<Option<&T>>() == size_of::<&T>()
                && align_of::<Option<&T>>() == align_of::<&T>()
        );
    }
    if slice.iter().any(Option::is_none) {
        return None;
    }
    // SAFETY: every element was verified to be `Some(&'t T)`, and `Option<&'t T>`
    // has the guaranteed null-pointer niche layout identical to `&'t T`.
    Some(unsafe { std::slice::from_raw_parts(slice.as_ptr().cast::<&'t T>(), slice.len()) })
}

/// View `&[&'t T]` as `&[Option<&'t T>]` with zero allocation and zero checks.
#[inline(always)]
pub fn refs_as_opt_refs<'s, 't, T>(slice: &'s [&'t T]) -> &'s [Option<&'t T>] {
    const {
        assert!(
            size_of::<Option<&T>>() == size_of::<&T>()
                && align_of::<Option<&T>>() == align_of::<&T>()
        );
    }
    // SAFETY: `Option<&'t T>` has the guaranteed null-pointer niche layout
    // identical to `&'t T`, so every `&'t T` bit pattern is a valid `Some(&'t T)`.
    unsafe { std::slice::from_raw_parts(slice.as_ptr().cast::<Option<&'t T>>(), slice.len()) }
}

/// 40-byte `#[repr(C)]` group pairing a [`PackedRefSlice<P, Aux>`] (bytes 0..16)
/// with three parallel arena-allocated arrays `a`, `b`, `c` (bytes 16..40) of
/// matching length `primary.len()` (exact C++ `TemplateHead` prefix layout:
/// `parameters` + `defaults` + `default_values` + `default_scopes`).
///
/// Neither `Copy` nor `Clone`: arrays are installed only through
/// [`crate::arena_h::ArenaNode`] / [`crate::arena_h::InArena`] publishers (or
/// `unsafe` raw setters), guaranteeing every non-null `a`, `b`, or `c` holds at
/// least `primary.len()` initialized elements of brand `'id`, live until `'id`
/// ends.
///
/// Invariant in `P` through its [`PackedRefSlice<P, Aux>`] (and in `A`, `B`,
/// `C` through their cells).
///
/// ```compile_fail,E0597
/// use urc_memory::arena_h::MonotonicArenaStorage;
/// use urc_memory::arena_slice::ParallelLinkGroup3;
/// struct Rec {
///     g: ParallelLinkGroup3<&'static u64, u32, u8, u8, u8>,
/// }
/// let mut storage = MonotonicArenaStorage::new();
/// let leaked: &'static u64;
/// {
///     let short = Box::new(0x9a_u64);
///     let inner: [&u64; 1] = [&*short];
///     let outer: [&&u64; 1] = [&inner[0]];
///     let arena = storage.monotonic();
///     let node = arena.alloc_node(Rec { g: ParallelLinkGroup3::empty(0) }).unwrap();
///     node.init_parallel_group3(|r| &r.g, &outer, None, None, None);
///     leaked = *node.as_ref().g.primary()[0];
/// }
/// println!("{leaked}");
/// ```
#[repr(C)]
pub struct ParallelLinkGroup3<P, Aux, A, B, C> {
    primary: PackedRefSlice<P, Aux>,
    a: Cell<*const A>,
    b: Cell<*const B>,
    c: Cell<*const C>,
}

impl<P, Aux, A, B, C> ParallelLinkGroup3<P, Aux, A, B, C> {
    #[inline(always)]
    pub const fn empty(aux: Aux) -> Self {
        Self {
            primary: PackedRefSlice::empty(aux),
            a: Cell::new(std::ptr::null()),
            b: Cell::new(std::ptr::null()),
            c: Cell::new(std::ptr::null()),
        }
    }

    #[inline(always)]
    pub fn len(&self) -> u32 {
        self.primary.len()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.primary.is_empty()
    }

    #[inline(always)]
    pub fn aux(&self) -> &Aux {
        &self.primary.aux
    }

    #[inline(always)]
    pub fn primary(&self) -> &[&P] {
        self.primary.as_ref_slice()
    }

    #[inline(always)]
    pub fn primary_ptr(&self) -> *const *const P {
        self.primary.as_ptr()
    }

    #[inline(always)]
    pub fn a_ptr(&self) -> *const A {
        self.a.get()
    }

    #[inline(always)]
    pub fn b_ptr(&self) -> *const B {
        self.b.get()
    }

    #[inline(always)]
    pub fn c_ptr(&self) -> *const C {
        self.c.get()
    }

    #[inline(always)]
    pub fn slice_a(&self) -> &[A] {
        let len = self.primary.len() as usize;
        let ptr = self.a.get();
        if ptr.is_null() || len == 0 {
            return &[];
        }
        // SAFETY: `set_raw` and monotonic-arena publishers guarantee a non-null
        // `a` addresses at least `primary.len()` initialized `A` elements living
        // at least as long as this stationary holder.
        unsafe { std::slice::from_raw_parts(ptr, len) }
    }

    #[inline(always)]
    pub fn slice_b(&self) -> &[B] {
        let len = self.primary.len() as usize;
        let ptr = self.b.get();
        if ptr.is_null() || len == 0 {
            return &[];
        }
        // SAFETY: `set_raw` and monotonic-arena publishers guarantee a non-null
        // `b` addresses at least `primary.len()` initialized `B` elements living
        // at least as long as this stationary holder.
        unsafe { std::slice::from_raw_parts(ptr, len) }
    }

    #[inline(always)]
    pub fn slice_c(&self) -> &[C] {
        let len = self.primary.len() as usize;
        let ptr = self.c.get();
        if ptr.is_null() || len == 0 {
            return &[];
        }
        // SAFETY: `set_raw` and monotonic-arena publishers guarantee a non-null
        // `c` addresses at least `primary.len()` initialized `C` elements living
        // at least as long as this stationary holder.
        unsafe { std::slice::from_raw_parts(ptr, len) }
    }

    /// Atomically install `primary` (`len < 2^31`) together with its three
    /// parallel arena arrays `a`, `b`, `c`.
    ///
    /// # Safety
    /// - `(primary, len)` satisfies [`PackedRefSlice::set_raw_slice`].
    /// - Each of `a`, `b`, `c` is either null or addresses at least `len`
    ///   initialized elements allocated directly in the same monotonic arena
    ///   lifetime as this stationary holder.
    #[inline(always)]
    pub unsafe fn set_raw(
        &self,
        primary: *const *const P,
        len: u32,
        a: *const A,
        b: *const B,
        c: *const C,
    ) {
        self.a.set(a);
        self.b.set(b);
        self.c.set(c);
        // SAFETY: caller certifies `primary` and `len`, plus parallel lengths.
        unsafe { self.primary.set_raw_slice(primary, len) };
    }

    /// Replace only `primary` while keeping existing `a`, `b`, `c` arrays.
    ///
    /// # Safety
    /// `(primary, len)` satisfies [`PackedRefSlice::set_raw_slice`], and every
    /// currently non-null `a`, `b`, `c` array has at least `len` initialized
    /// elements.
    #[inline(always)]
    pub unsafe fn set_raw_primary(&self, primary: *const *const P, len: u32) {
        // SAFETY: caller certifies `primary`, `len`, and existing parallel bounds.
        unsafe { self.primary.set_raw_slice(primary, len) };
    }
}

impl<P, Aux, A, B, C> CppDefault for ParallelLinkGroup3<P, Aux, A, B, C> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const _: () = {
    type G = ParallelLinkGroup3<u64, Cell<u32>, u64, u64, u64>;
    assert!(size_of::<G>() == crate::host_layout(24, 40) && align_of::<G>() == size_of::<usize>());
    assert!(std::mem::offset_of!(G, primary) == 0);
    assert!(std::mem::offset_of!(G, a) == crate::host_layout(12, 16));
    assert!(std::mem::offset_of!(G, b) == crate::host_layout(16, 24));
    assert!(std::mem::offset_of!(G, c) == crate::host_layout(20, 32));
};

type SliceTag<T, Aux> = PhantomData<(*const T, fn(Aux) -> Aux)>;
/// Compact 16-byte `#[repr(C)]` arena-owned slice of `T` paired with an inline
/// 4-byte `aux` field (e.g., `FunctionEntity::default_arguments` + `vtable_slot`,
/// `ConstraintPredicate::type_constraints` + `location`).
///
/// Neither `Copy` nor `Clone`: slices can only be published via
/// [`crate::arena_h::ArenaNode`] publishers (or `unsafe` raw setters), tying
/// the slice lifetime to the stationary `'id` holder.
///
/// Invariant in `T` (the `Cell`) and in `Aux` (the zero-sized `fn(Aux) -> Aux`
/// marker): a [`DraftCopy`](crate::node::DraftCopy) copy writes the whole
/// slice, `aux` included, through a shared projection
/// ([`LinkCopy::link`](crate::node::LinkCopy::link)), which must name the
/// member at exactly its declared type; a covariant `Aux` would let it name a
/// `&'static` `aux` at a shorter type and store a shorter one (pinned in
/// [`CopyLink`](crate::node::CopyLink)'s variance table).
#[repr(C)]
pub struct PackedCellSlice<T, Aux = ()> {
    data: Cell<*const T>,
    len: Cell<u32>,
    pub aux: Aux,
    _marker: SliceTag<T, Aux>,
}

impl<T, Aux> PackedCellSlice<T, Aux> {
    #[inline(always)]
    pub const fn empty(aux: Aux) -> Self {
        Self {
            data: Cell::new(std::ptr::null()),
            len: Cell::new(0),
            aux,
            _marker: PhantomData,
        }
    }

    #[inline(always)]
    pub fn len(&self) -> u32 {
        self.len.get()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.data.get().is_null()
    }

    #[inline(always)]
    pub fn as_ptr(&self) -> *const T {
        self.data.get()
    }

    #[inline(always)]
    pub fn as_mut_ptr(&self) -> *mut T {
        self.data.get().cast_mut()
    }

    #[inline(always)]
    pub fn clear(&self) {
        self.data.set(std::ptr::null());
        self.len.set(0);
    }

    /// Borrow the slice as `None` when `data` is null and `Some(&[T])` when set.
    #[inline(always)]
    pub fn as_opt_slice(&self) -> Option<&[T]> {
        let ptr = self.data.get();
        if ptr.is_null() {
            return None;
        }
        let len = self.len.get() as usize;
        if len == 0 {
            return Some(&[]);
        }
        // SAFETY: non-null `ptr` with `len > 0` was installed by `set_raw` /
        // `ArenaNode::set_packed_cell_slice` with `len` initialized `T`
        // elements living at least as long as this stationary holder.
        Some(unsafe { std::slice::from_raw_parts(ptr, len) })
    }

    /// Borrow the slice (`&[]` when null or empty).
    #[inline(always)]
    pub fn as_slice(&self) -> &[T] {
        let len = self.len.get() as usize;
        if len == 0 {
            return &[];
        }
        // SAFETY: `len > 0` guarantees `data` is non-null and addresses `len`
        // initialized `T` elements living at least as long as this holder.
        unsafe { std::slice::from_raw_parts(self.data.get(), len) }
    }

    /// # Safety
    /// Either `ptr` is null and `len == 0`, or `ptr` addresses `len`
    /// initialized `T` elements in the same monotonic arena lifetime as this
    /// holder (never mutated through raw pointers while borrowed).
    #[inline(always)]
    pub unsafe fn set_raw(&self, ptr: *const T, len: u32) {
        self.data.set(ptr);
        self.len.set(len);
    }
}

impl<T, Aux> CppDefault for PackedCellSlice<T, Aux> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const _: () = assert!(
    size_of::<PackedCellSlice<u64, Cell<u32>>>() == crate::host_layout(12, 16)
        && std::mem::align_of::<PackedCellSlice<u64, Cell<u32>>>() == size_of::<usize>()
);

// Empty lists, the value a zeroed C++ member holds.
impl<T> Zeroed for ListLink<T> {
    const ZEROED: Self = Self::none();
}
impl<E> Zeroed for ChildList<E> {
    const ZEROED: Self = Self::none();
}
impl<E> Zeroed for OptChildList<E> {
    const ZEROED: Self = Self::none();
}
impl<E> Zeroed for OptChildListCell<E> {
    const ZEROED: Self = Self::none();
}
impl<T> Zeroed for ListLinkCell<T> {
    const ZEROED: Self = Self::none();
}

// C++ default-initialization leaves a list member indeterminate.
impl<T> CppDefault for ListLink<T> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl<T> CppDefault for ListLinkCell<T> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl<E> CppDefault for ChildList<E> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl<E> CppDefault for OptChildList<E> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl<E> CppDefault for OptChildListCell<E> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

// Every list member has the layout of the C++ Slice it holds.
const _: () = assert!(size_of::<ListLink<u64>>() == size_of::<Slice<u64>>());
const _: () = assert!(size_of::<ChildList<u8>>() == size_of::<Slice<*mut u8>>());
const _: () = assert!(size_of::<OptChildList<u8>>() == size_of::<Slice<*mut u8>>());
const _: () = assert!(size_of::<OptChildListCell<u8>>() == size_of::<Slice<*mut u8>>());
const _: () = assert!(align_of::<OptChildListCell<u8>>() == align_of::<Slice<*mut u8>>());

/// A linked child list whose closing location occupies the ordinary Slice's
/// tail padding on 64-bit targets. Not Copy: safe traversal borrows the owner.
#[repr(C)]
pub struct LocatedChildList<E> {
    data: Cell<*mut *mut E>,
    size: Cell<u32>,
    pub closing_location: u32,
}

#[repr(C)]
struct LocatedListLayout<E> {
    data: *mut *mut E,
    size: u32,
    closing_location: u32,
}

const _: () = {
    type List = LocatedChildList<()>;
    type Prior = LocatedListLayout<()>;
    assert!(size_of::<List>() == size_of::<Prior>());
    assert!(align_of::<List>() == align_of::<Prior>());
    assert!(std::mem::offset_of!(List, data) == std::mem::offset_of!(Prior, data));
    assert!(std::mem::offset_of!(List, size) == std::mem::offset_of!(Prior, size));
    assert!(
        std::mem::offset_of!(List, closing_location)
            == std::mem::offset_of!(Prior, closing_location)
    );
    assert!(size_of::<*const ()>() == 4 || size_of::<List>() == size_of::<Slice<*mut ()>>());
};

impl<E> LocatedChildList<E> {
    #[inline(always)]
    pub const fn none() -> Self {
        Self {
            data: Cell::new(std::ptr::null_mut()),
            size: Cell::new(0),
            closing_location: 0,
        }
    }

    pub fn as_ptr(&self) -> *mut *mut E {
        self.data.get()
    }

    pub fn begin(&self) -> *mut *mut E {
        self.data.get()
    }

    pub fn end(&self) -> *mut *mut E {
        self.data.get().wrapping_add(self.size.get() as usize)
    }

    pub fn at(&self, index: u32) -> *mut *mut E {
        self.data.get().wrapping_add(index as usize)
    }

    pub fn len(&self) -> u32 {
        self.size.get()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn empty(&self) -> bool {
        self.size.get() == 0
    }

    /// The child array as the original non-owning C++ Slice value.
    ///
    /// # Safety
    /// Neither this value nor a copy of it may be read after the holder
    /// ceases to be readable, as for [`ListLink::slice`].
    pub unsafe fn as_slice(&self) -> Slice<*mut E> {
        // SAFETY: assign / set_slice initialize the array under the linked-child
        // contract. The caller bounds this detached C++ view to the same lifetime.
        unsafe { Slice::from_raw_parts(self.data.get(), self.size.get()) }
    }

    /// Replaces the child array while keeping `closing_location` intact.
    ///
    /// # Safety
    /// `slice` meets the nonnull linked-child invariant of [`ChildList::new`],
    /// and any previously installed array stays allocated, in place, and
    /// unchanged for as long as safe code can read this holder (as arena arrays
    /// do).
    #[inline(always)]
    pub unsafe fn set_slice(&self, slice: Slice<*mut E>) {
        self.data.set(slice.as_ptr());
        self.size.set(slice.len());
    }

    /// Install the array without reading the old pointer, count or location.
    ///
    /// # Safety
    /// this points to unique writable aligned storage for this record.
    /// The view meets the nonnull linked-child invariant of [`ChildList::new`].
    /// Its elements and nodes outlive every safe read of the new list.
    pub unsafe fn assign(this: *mut Self, view: Slice<*mut E>) -> *mut Self {
        // SAFETY: unique writable storage from the caller. Write only the pointer
        // and count, in that order, without claiming the partial record.
        unsafe {
            std::ptr::addr_of_mut!((*this).data).write(Cell::new(view.as_ptr()));
            std::ptr::addr_of_mut!((*this).size).write(Cell::new(view.len()));
        }
        this
    }

    fn children(&self) -> &[Child<E>] {
        let len = self.size.get() as usize;
        if len == 0 {
            &[]
        } else {
            // SAFETY: assign / set_slice guarantee the array and the linked
            // children remain allocated, in place, and unchanged through this
            // borrow even if `set_slice` later replaces the handle. `Child<E>`
            // has the original pointer layout.
            unsafe { std::slice::from_raw_parts(self.data.get().cast(), len) }
        }
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = Node<'_, E>> {
        self.children().iter().map(Child::get)
    }
}

impl<E> CppDefault for LocatedChildList<E> {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        super::initialized_fields::write_uninit_field_at::<
            Self,
            u32,
            { std::mem::offset_of!(LocatedChildList<()>, closing_location) },
        >(&mut storage, |v| &v.closing_location, MaybeUninit::new(0));
        storage
    }
}

/// An arena pointer and u32 count for a list of nullable shared records.
/// The adjacent u32 source field occupies the last four bytes, so the owner
/// can retain its original layout without inserting padding between fields.
#[repr(C)]
pub struct NullableArenaArrayRecord<T> {
    data: Cell<*const *const T>,
    count: Cell<u32>,
    extra: Cell<u32>,
}

impl<T> NullableArenaArrayRecord<T> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self {
            data: Cell::new(std::ptr::null()),
            count: Cell::new(0),
            extra: Cell::new(0),
        }
    }

    /// # Safety
    /// A nonnull pointer holds count initialized, nullable record identities.
    /// The array is immutable and stays live as long as this holder, and each
    /// nonnull record is live and shareable for at least as long. All
    /// previously published arrays stay live until outstanding loans end.
    /// Null is permitted only with zero count.
    #[inline(always)]
    pub unsafe fn publish(&self, data: *const *const T, count: u32) {
        self.data.set(data);
        self.count.set(count);
    }

    #[inline(always)]
    pub fn as_ptr(&self) -> *const *const T {
        self.data.get()
    }

    #[inline(always)]
    pub fn count(&self) -> u32 {
        self.count.get()
    }

    #[inline(always)]
    pub fn extra(&self) -> &Cell<u32> {
        &self.extra
    }

    /// None represents a null array identity, distinct from a nonnull empty list.
    pub fn records(&self) -> Option<&[Option<&T>]> {
        let data = self.data.get();
        if data.is_null() {
            return None;
        }
        // SAFETY: publish requires the initialized, immutable arena array
        // to outlive the borrow, with valid nullable shared record pointers.
        // Option<&T> has the nullable pointer representation.
        Some(unsafe { std::slice::from_raw_parts(data.cast(), self.count.get() as usize) })
    }
}

// The shared layout of a source pointer followed by two 32-bit fields.
const _: () = {
    type Record = NullableArenaArrayRecord<u8>;
    assert!(std::mem::offset_of!(Record, data) == 0);
    assert!(std::mem::offset_of!(Record, count) == std::mem::size_of::<usize>());
    assert!(std::mem::offset_of!(Record, extra) == std::mem::size_of::<usize>() + 4);
};

impl<T> Zeroed for NullableArenaArrayRecord<T> {
    const ZEROED: Self = Self::empty();
}

impl<T> CppDefault for NullableArenaArrayRecord<T> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

/// Selects one record's byte range. Selecting is separate from lending, so
/// callers can wait until the arm that actually needs the bytes.
pub trait RecordRanges {
    type Range;

    fn spelling_range(&self, range: Self::Range) -> (*const u8, u32);
}

/// The current producer record. The record and its spelling expire together.
#[derive(Clone, Copy)]
pub struct CurrentSpelling<'a, T: RecordRanges>(&'a T);

impl<'a, T: RecordRanges> CurrentSpelling<'a, T> {
    /// # Safety
    /// Any range that the record returns for this loan is either empty or
    /// readable, initialized, immutable bytes in one allocation until 'a
    /// ends. No operation, including producer demand or motion and writing
    /// to the destination, may invalidate those bytes during this loan.
    #[inline]
    pub unsafe fn new(record: &'a T) -> Self {
        Self(record)
    }

    #[inline]
    pub fn record(&self) -> &'a T {
        self.0
    }

    #[inline]
    pub fn bytes(&self, range: T::Range) -> &'a [u8] {
        let (ptr, length) = self.0.spelling_range(range);
        if length == 0 {
            return &[];
        }
        // SAFETY: new binds every nonempty reported range for the life
        // of this record loan. No reference is formed for an empty range.
        unsafe { std::slice::from_raw_parts(ptr, length as usize) }
    }
}

/// A cursor may reuse the record object returned by each call.
pub trait SpellingCursor {
    type Record: Copy + RecordRanges<Range = ()>;
    type Failure;

    fn next_record(&mut self) -> Result<&Self::Record, Self::Failure>;
}

/// Exclusive cursor loan for byte storage independent of the current record.
pub struct RetainedTokens<'a, C: SpellingCursor + ?Sized> {
    input: &'a mut C,
}

impl<'a, C: SpellingCursor + ?Sized> RetainedTokens<'a, C> {
    /// # Safety
    /// Each nonempty range selected from a copied successful record is
    /// readable, initialized, immutable bytes in one allocation for 'a.
    /// Neither another demand, including one that fails, nor dropping this
    /// cursor loan may invalidate those bytes.
    pub unsafe fn new(input: &'a mut C) -> Self {
        Self { input }
    }

    pub fn demand(&mut self) -> Result<RetainedSpelling<'a, C::Record>, C::Failure> {
        Ok(RetainedSpelling {
            record: *self.input.next_record()?,
            spelling_lifetime: std::marker::PhantomData,
        })
    }
}

/// An independent record copy whose byte storage survives later demands.
#[derive(Clone, Copy)]
pub struct RetainedSpelling<'a, T: Copy + RecordRanges<Range = ()>> {
    record: T,
    spelling_lifetime: std::marker::PhantomData<&'a [u8]>,
}

impl<'a, T: Copy + RecordRanges<Range = ()>> RetainedSpelling<'a, T> {
    pub fn record(&self) -> &T {
        &self.record
    }

    pub fn spelling(&self) -> &'a [u8] {
        let (ptr, length) = self.record.spelling_range(());
        if length == 0 {
            return b"";
        }
        // SAFETY: RetainedTokens::new requires the bytes of each copied
        // record to survive repeated demands and the end of its loan.
        unsafe { std::slice::from_raw_parts(ptr, length as usize) }
    }
}

/// Single-token lookahead cursor over a stationary [`SpellingCursor`],
/// occupying 24 bytes for trait objects (`*mut C` + `Option<NonNull<Record>>`).
///
/// Centralizes the producer lookahead slot and current/sequence demand loans
/// so callers (`PostTokenSource`) keep exact C++ record layout with zero raw
/// pointer manipulation on their hot paths.
pub struct LookaheadCursor<'a, C: SpellingCursor + ?Sized> {
    input: *mut C,
    lookahead: Option<std::ptr::NonNull<C::Record>>,
    _marker: PhantomData<&'a mut C>,
}

/// One demanded token from a [`LookaheadCursor`].
pub struct LookaheadDemand<'s, 'a, C: SpellingCursor + ?Sized> {
    cursor: &'s mut LookaheadCursor<'a, C>,
    current: std::ptr::NonNull<C::Record>,
}

/// Multi-token sequence (e.g. adjacent string literals) retaining the first
/// token's copied metadata while advancing through subsequent tokens.
pub struct LookaheadSequence<'s, 'a, C: SpellingCursor + ?Sized> {
    cursor: &'s mut LookaheadCursor<'a, C>,
    current: std::ptr::NonNull<C::Record>,
}

/// Scoped view of the current record demanded from a [`LookaheadCursor`].
pub struct LookaheadRecord<'s, T: RecordRanges<Range = ()>>(&'s T);

impl<T: RecordRanges<Range = ()>> Clone for LookaheadRecord<'_, T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: RecordRanges<Range = ()>> Copy for LookaheadRecord<'_, T> {}

impl<'s, T: RecordRanges<Range = ()>> LookaheadRecord<'s, T> {
    #[inline(always)]
    pub fn record(self) -> &'s T {
        self.0
    }

    #[inline(always)]
    pub fn bytes(self) -> &'s [u8] {
        // SAFETY: LookaheadCursor admission guarantees the current demanded
        // record's spelling range is live and immutable until the next demand.
        unsafe { CurrentSpelling::new(self.0) }.bytes(())
    }
}

impl<'s, Kind: Copy, Id> LookaheadRecord<'s, RawTokenRecord<Kind, Id>> {
    #[inline(always)]
    pub fn identifier(self, is_identifier: bool) -> Option<&'s Id> {
        if !is_identifier {
            return None;
        }
        // SAFETY: LookaheadCursor admission guarantees a non-null identifier
        // slot on an identifier-kind token addresses a live immutable `Id`.
        unsafe { self.0.identifier.as_ref() }
    }
}

impl<'a, C: SpellingCursor + ?Sized> LookaheadCursor<'a, C> {
    /// Wrap a stationary raw cursor pointer.
    ///
    /// # Safety
    /// `input` must remain live, stationary, and exclusively accessed via this
    /// cursor for `'a`. Each successful `next_record` yields a record whose
    /// spelling range (and tagged identifier, if `RawTokenRecord`) remains
    /// readable and immutable until the next `next_record` call.
    #[inline(always)]
    pub unsafe fn from_raw(input: *mut C) -> Self {
        Self {
            input,
            lookahead: None,
            _marker: PhantomData,
        }
    }

    /// Wrap an exclusively borrowed cursor.
    ///
    /// # Safety
    /// Same producer record validity contract as [`Self::from_raw`].
    #[inline(always)]
    pub unsafe fn new(input: &'a mut C) -> Self {
        // SAFETY: exclusive `&'a mut C` satisfies liveness and exclusivity.
        unsafe { Self::from_raw(input) }
    }

    #[inline(always)]
    fn pull_skipping<E>(
        &mut self,
        mut skip: impl FnMut(&C::Record) -> bool,
        map_err: fn(C::Failure) -> E,
    ) -> Result<std::ptr::NonNull<C::Record>, E> {
        loop {
            // SAFETY: admission keeps `self.input` live, stationary, and
            // exclusively controlled; no prior record borrow is active here.
            let record = match unsafe { (&mut *self.input).next_record() } {
                Ok(record) => record,
                Err(err) => return Err(map_err(err)),
            };
            if !skip(record) {
                return Ok(std::ptr::NonNull::from(record));
            }
        }
    }

    /// Pull the next non-skipped record (or consume the saved lookahead).
    #[inline(always)]
    pub fn demand_skipping<E>(
        &mut self,
        skip: impl FnMut(&C::Record) -> bool,
        map_err: fn(C::Failure) -> E,
    ) -> Result<LookaheadDemand<'_, 'a, C>, E> {
        let current = match self.lookahead.take() {
            Some(saved) => saved,
            None => self.pull_skipping(skip, map_err)?,
        };
        Ok(LookaheadDemand {
            cursor: self,
            current,
        })
    }
}

impl<'s, 'a, C: SpellingCursor + ?Sized> LookaheadDemand<'s, 'a, C> {
    #[inline(always)]
    pub fn read(&self) -> LookaheadRecord<'_, C::Record> {
        // SAFETY: `self.current` is the live current or saved lookahead record,
        // and this shared borrow excludes advancing the cursor.
        LookaheadRecord(unsafe { self.current.as_ref() })
    }

    #[inline(always)]
    pub fn into_sequence(self) -> LookaheadSequence<'s, 'a, C> {
        LookaheadSequence {
            cursor: self.cursor,
            current: self.current,
        }
    }
}

impl<'s, 'a, C: SpellingCursor + ?Sized> LookaheadSequence<'s, 'a, C> {
    #[inline(always)]
    pub fn read(&self) -> LookaheadRecord<'_, C::Record> {
        // SAFETY: `self.current` was published by this cursor and remains live
        // until the next `advance_skipping`.
        LookaheadRecord(unsafe { self.current.as_ref() })
    }

    /// Pull the next non-skipped record. Consumes the sequence: a failed pull
    /// has already called `next_record`, which ends the current record's
    /// validity, so only a successful pull returns a readable sequence.
    ///
    /// ```
    /// use urc_memory::arena_slice::{LookaheadCursor, RecordRanges, SpellingCursor};
    /// #[derive(Clone, Copy)]
    /// struct Rec(&'static [u8]);
    /// impl RecordRanges for Rec {
    ///     type Range = ();
    ///     fn spelling_range(&self, (): ()) -> (*const u8, u32) {
    ///         (self.0.as_ptr(), self.0.len() as u32)
    ///     }
    /// }
    /// struct P(Rec, u32);
    /// impl SpellingCursor for P {
    ///     type Record = Rec;
    ///     type Failure = ();
    ///     fn next_record(&mut self) -> Result<&Rec, ()> {
    ///         self.1 += 1;
    ///         if self.1 > 2 {
    ///             return Err(());
    ///         }
    ///         self.0 = Rec(if self.1 == 1 { b"first" } else { b"second" });
    ///         Ok(&self.0)
    ///     }
    /// }
    /// let mut p = P(Rec(b""), 0);
    /// // SAFETY: `p` is exclusively lent and every spelling is 'static.
    /// let mut look = unsafe { LookaheadCursor::new(&mut p) };
    /// let seq = look.demand_skipping(|_| false, |e| e).unwrap().into_sequence();
    /// let seq = seq.advance_skipping(|_| false, |e| e).unwrap();
    /// assert_eq!(seq.read().bytes(), b"second");
    /// assert!(seq.advance_skipping(|_| false, |e| e).is_err());
    /// ```
    ///
    /// After an `Err` nothing is left to read (S-I-A2):
    ///
    /// ```compile_fail,E0382
    /// use urc_memory::arena_slice::{LookaheadCursor, RecordRanges, SpellingCursor};
    /// #[derive(Clone, Copy)]
    /// struct Rec(&'static [u8]);
    /// impl RecordRanges for Rec {
    ///     type Range = ();
    ///     fn spelling_range(&self, (): ()) -> (*const u8, u32) {
    ///         (self.0.as_ptr(), self.0.len() as u32)
    ///     }
    /// }
    /// struct P(Rec, u32);
    /// impl SpellingCursor for P {
    ///     type Record = Rec;
    ///     type Failure = ();
    ///     fn next_record(&mut self) -> Result<&Rec, ()> {
    ///         self.1 += 1;
    ///         if self.1 > 2 {
    ///             return Err(());
    ///         }
    ///         self.0 = Rec(if self.1 == 1 { b"first" } else { b"second" });
    ///         Ok(&self.0)
    ///     }
    /// }
    /// let mut p = P(Rec(b""), 0);
    /// // SAFETY: `p` is exclusively lent and every spelling is 'static.
    /// let mut look = unsafe { LookaheadCursor::new(&mut p) };
    /// let seq = look.demand_skipping(|_| false, |e| e).unwrap().into_sequence();
    /// let seq = seq.advance_skipping(|_| false, |e| e).unwrap();
    /// assert!(seq.advance_skipping(|_| false, |e| e).is_err());
    /// let _stale = seq.read();
    /// ```
    #[inline(always)]
    pub fn advance_skipping<E>(
        mut self,
        skip: impl FnMut(&C::Record) -> bool,
        map_err: fn(C::Failure) -> E,
    ) -> Result<Self, E> {
        self.current = self.cursor.pull_skipping(skip, map_err)?;
        Ok(self)
    }

    #[inline(always)]
    pub fn retain_lookahead(self) {
        self.cursor.lookahead = Some(self.current);
    }
}

/// Safe lexer protocol whose producer directly lends token
/// metadata alongside its live spelling slice `&[u8]` with zero raw pointers.
pub trait SafeSourceLexerToken {
    type Token;
    type Failure;

    fn next_source_token(&mut self) -> Result<(&Self::Token, &[u8]), Self::Failure>;
    fn next_source_token_retaining_comments(
        &mut self,
    ) -> Result<(&Self::Token, &[u8]), Self::Failure>;
}

/// Safe borrowed source-lexed token pairing metadata `&'lex T` with its live
/// spelling bytes `&'lex [u8]`.
pub struct SafeLexedToken<'lex, T> {
    token: &'lex T,
    bytes: &'lex [u8],
}

impl<T> Clone for SafeLexedToken<'_, T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for SafeLexedToken<'_, T> {}

impl<'lex, T> SafeLexedToken<'lex, T> {
    #[inline(always)]
    pub const fn new(token: &'lex T, bytes: &'lex [u8]) -> Self {
        Self { token, bytes }
    }

    #[inline(always)]
    pub const fn token(self) -> &'lex T {
        self.token
    }

    #[inline(always)]
    pub const fn bytes(self) -> &'lex [u8] {
        self.bytes
    }
}

impl<T> std::ops::Deref for SafeLexedToken<'_, T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        self.token
    }
}

#[inline(always)]
pub fn next_source_safe<L: SafeSourceLexerToken>(
    lexer: &mut L,
) -> Result<SafeLexedToken<'_, L::Token>, L::Failure> {
    let (token, bytes) = lexer.next_source_token()?;
    Ok(SafeLexedToken::new(token, bytes))
}

#[inline(always)]
pub fn next_source_retaining_comments_safe<L: SafeSourceLexerToken>(
    lexer: &mut L,
) -> Result<SafeLexedToken<'_, L::Token>, L::Failure> {
    let (token, bytes) = lexer.next_source_token_retaining_comments()?;
    Ok(SafeLexedToken::new(token, bytes))
}

/// Safe twin of [`RecordRanges`] returning a borrowed `&'a [u8]` slice directly
/// from a lifetime-branded token record (zero raw pointers).
pub trait SafeRecordRanges<'a> {
    type Range;

    fn spelling_bytes(&self, range: Self::Range) -> &'a [u8];
}

/// Safe twin of [`CurrentSpelling`] requiring zero `unsafe` at construction.
pub struct SafeCurrentSpelling<'a, T>(&'a T);

impl<T> Clone for SafeCurrentSpelling<'_, T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for SafeCurrentSpelling<'_, T> {}

impl<'a, T> SafeCurrentSpelling<'a, T> {
    #[inline(always)]
    pub const fn new(record: &'a T) -> Self {
        Self(record)
    }

    #[inline(always)]
    pub const fn record(self) -> &'a T {
        self.0
    }

    #[inline(always)]
    pub fn bytes(self, range: T::Range) -> &'a [u8]
    where
        T: SafeRecordRanges<'a>,
    {
        self.0.spelling_bytes(range)
    }
}

/// Zero-copy borrowed view of one demanded token from a [`SafeSpellingCursor`]:
/// metadata `&'s Meta`, live spelling `&'s [u8]`, and optional interned
/// identifier `Option<&'s Id>`.
pub struct SafeTokenRef<'s, Meta, Id> {
    pub meta: &'s Meta,
    pub bytes: &'s [u8],
    pub identifier: Option<&'s Id>,
}

impl<Meta, Id> Clone for SafeTokenRef<'_, Meta, Id> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<Meta, Id> Copy for SafeTokenRef<'_, Meta, Id> {}

impl<'s, Meta, Id> SafeTokenRef<'s, Meta, Id> {
    #[inline(always)]
    pub const fn new(meta: &'s Meta, bytes: &'s [u8], identifier: Option<&'s Id>) -> Self {
        Self {
            meta,
            bytes,
            identifier,
        }
    }

    #[inline(always)]
    pub const fn record(self) -> &'s Meta {
        self.meta
    }

    #[inline(always)]
    pub const fn bytes(self) -> &'s [u8] {
        self.bytes
    }

    #[inline(always)]
    pub const fn identifier(self) -> Option<&'s Id> {
        self.identifier
    }

    /// Address of the underlying metadata slot (used by `PostStringDemand` to
    /// detect whether a producer reused the same stationary current-token slot).
    #[inline(always)]
    pub fn meta_addr(self) -> usize {
        std::ptr::from_ref(self.meta).addr()
    }
}

/// Dyn-compatible, 100% safe pull cursor whose current token remains readable
/// via [`Self::current_token`] until the next [`Self::next_token`] call.
pub trait SafeSpellingCursor {
    type Meta;
    type Id;
    type Failure;

    fn next_token(&mut self) -> Result<SafeTokenRef<'_, Self::Meta, Self::Id>, Self::Failure>;
    fn current_token(&self) -> Option<SafeTokenRef<'_, Self::Meta, Self::Id>>;
}

/// Zero-`unsafe`, 24-byte (for `dyn SafeSpellingCursor`) single-token lookahead
/// cursor matching [`LookaheadCursor`]'s exact size and demand/sequence API.
pub struct SafeLookaheadCursor<'a, C: SafeSpellingCursor + ?Sized> {
    input: &'a mut C,
    has_lookahead: bool,
}

const _: () = assert!(
    size_of::<
        SafeLookaheadCursor<'static, dyn SafeSpellingCursor<Meta = u32, Id = u32, Failure = ()>>,
    >() == 3 * size_of::<usize>()
);

/// One demanded token from a [`SafeLookaheadCursor`].
pub struct SafeLookaheadDemand<'s, 'a, C: SafeSpellingCursor + ?Sized> {
    cursor: &'s mut SafeLookaheadCursor<'a, C>,
}

/// Multi-token sequence (e.g. adjacent string literals) over a [`SafeLookaheadCursor`].
pub struct SafeLookaheadSequence<'s, 'a, C: SafeSpellingCursor + ?Sized> {
    cursor: &'s mut SafeLookaheadCursor<'a, C>,
}

impl<'a, C: SafeSpellingCursor + ?Sized> SafeLookaheadCursor<'a, C> {
    #[inline(always)]
    pub fn new(input: &'a mut C) -> Self {
        Self {
            input,
            has_lookahead: false,
        }
    }

    #[inline(always)]
    fn pull_skipping<E>(
        &mut self,
        mut skip: impl FnMut(SafeTokenRef<'_, C::Meta, C::Id>) -> bool,
        map_err: fn(C::Failure) -> E,
    ) -> Result<(), E> {
        loop {
            let token = match self.input.next_token() {
                Ok(token) => token,
                Err(err) => return Err(map_err(err)),
            };
            if !skip(token) {
                return Ok(());
            }
        }
    }

    /// Pull the next non-skipped token (or consume the saved lookahead token).
    #[inline(always)]
    pub fn demand_skipping<E>(
        &mut self,
        skip: impl FnMut(SafeTokenRef<'_, C::Meta, C::Id>) -> bool,
        map_err: fn(C::Failure) -> E,
    ) -> Result<SafeLookaheadDemand<'_, 'a, C>, E> {
        if self.has_lookahead {
            self.has_lookahead = false;
        } else {
            self.pull_skipping(skip, map_err)?;
        }
        Ok(SafeLookaheadDemand { cursor: self })
    }
}

impl<'s, 'a, C: SafeSpellingCursor + ?Sized> SafeLookaheadDemand<'s, 'a, C> {
    #[inline(always)]
    pub fn read(&self) -> SafeTokenRef<'_, C::Meta, C::Id> {
        match self.cursor.input.current_token() {
            Some(tok) => tok,
            None => crate::node::unexpected_none(),
        }
    }

    #[inline(always)]
    pub fn into_sequence(self) -> SafeLookaheadSequence<'s, 'a, C> {
        SafeLookaheadSequence {
            cursor: self.cursor,
        }
    }
}

impl<'s, 'a, C: SafeSpellingCursor + ?Sized> SafeLookaheadSequence<'s, 'a, C> {
    #[inline(always)]
    pub fn read(&self) -> SafeTokenRef<'_, C::Meta, C::Id> {
        match self.cursor.input.current_token() {
            Some(tok) => tok,
            None => crate::node::unexpected_none(),
        }
    }

    #[inline(always)]
    pub fn advance_skipping<E>(
        &mut self,
        skip: impl FnMut(SafeTokenRef<'_, C::Meta, C::Id>) -> bool,
        map_err: fn(C::Failure) -> E,
    ) -> Result<(), E> {
        self.cursor.pull_skipping(skip, map_err)
    }

    #[inline(always)]
    pub fn retain_lookahead(self) {
        self.cursor.has_lookahead = true;
    }
}

impl<T> Slice<T> {
    /// A checked subrange of this original allocation. A zero-length
    /// range keeps its exact source address, just like an empty suffix.
    #[inline]
    pub fn subrange(self, begin: u32, end: u32) -> Option<Self> {
        if begin > end || end > self.size {
            return None;
        }
        Some(Self {
            data: self.data.wrapping_add(begin as usize),
            size: end - begin,
        })
    }
}

/// Compact 16-byte borrowed byte slice `(ptr: NonNull<u8>, len: u32)` with
/// `Option<CompactBytes<'a>>` niche-optimized to 16 bytes (matching C++
/// `TokenSpelling` / `(const char*, uint32_t)` layout).
#[repr(C)]
pub struct CompactBytes<'a> {
    ptr: std::ptr::NonNull<u8>,
    len: u32,
    _borrow: PhantomData<&'a [u8]>,
}

impl Clone for CompactBytes<'_> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for CompactBytes<'_> {}

impl<'a> CompactBytes<'a> {
    #[inline(always)]
    pub const fn new(bytes: &'a [u8]) -> Self {
        debug_assert!(bytes.len() <= u32::MAX as usize);
        Self {
            // SAFETY: Rust slice pointers are always nonnull and aligned.
            ptr: unsafe { std::ptr::NonNull::new_unchecked(bytes.as_ptr().cast_mut()) },
            len: bytes.len() as u32,
            _borrow: PhantomData,
        }
    }

    #[inline(always)]
    pub const fn as_ptr(self) -> *const u8 {
        self.ptr.as_ptr().cast_const()
    }

    #[inline(always)]
    pub const fn len(self) -> u32 {
        self.len
    }

    #[inline(always)]
    pub const fn is_empty(self) -> bool {
        self.len == 0
    }

    #[inline(always)]
    pub const fn bytes(self) -> &'a [u8] {
        // SAFETY: `ptr` and `len` came directly from `&'a [u8]`, so `ptr` is
        // nonnull, valid for `len` initialized immutable bytes for `'a`.
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len as usize) }
    }
}

const _: () = assert!(size_of::<CompactBytes<'static>>() == 2 * size_of::<usize>());
const _: () = assert!(size_of::<Option<CompactBytes<'static>>>() == 2 * size_of::<usize>());

/// A `Copy` header `H` packed immediately before `(len: u32, ptr: Option<NonNull<u8>>)`
/// for `'a`. When `H` is 12 bytes (align 4), total size is 24 bytes (align 8)
/// with `len` at offset 12 and `ptr` at offset 16 (matching C++ `PPToken`).
/// When `ptr` is `None`, `len` stores an arbitrary count and `bytes()` is empty.
#[repr(C)]
pub struct PackedBytes<'a, H> {
    pub head: H,
    len: u32,
    ptr: Option<std::ptr::NonNull<u8>>,
    _borrow: PhantomData<&'a [u8]>,
}

impl<H: Copy> Clone for PackedBytes<'_, H> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<H: Copy> Copy for PackedBytes<'_, H> {}

impl<'a, H> PackedBytes<'a, H> {
    #[inline(always)]
    pub const fn new(head: H, bytes: &'a [u8]) -> Self {
        debug_assert!(bytes.len() <= u32::MAX as usize);
        Self {
            head,
            len: bytes.len() as u32,
            // SAFETY: Rust slice pointers are always nonnull and aligned.
            ptr: Some(unsafe { std::ptr::NonNull::new_unchecked(bytes.as_ptr().cast_mut()) }),
            _borrow: PhantomData,
        }
    }

    #[inline(always)]
    pub const fn new_count(head: H, count: u32) -> Self {
        Self {
            head,
            len: count,
            ptr: None,
            _borrow: PhantomData,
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
    pub const fn as_ptr(&self) -> *const u8 {
        match self.ptr {
            Some(ptr) => ptr.as_ptr().cast_const(),
            None => std::ptr::null(),
        }
    }

    #[inline(always)]
    pub const fn bytes(&self) -> &'a [u8] {
        match self.ptr {
            // SAFETY: when `ptr` is `Some`, `(ptr, len)` came directly from `&'a [u8]`.
            Some(ptr) => unsafe { std::slice::from_raw_parts(ptr.as_ptr(), self.len as usize) },
            None => b"",
        }
    }

    #[inline(always)]
    pub fn set_bytes(&mut self, bytes: &'a [u8]) {
        debug_assert!(bytes.len() <= u32::MAX as usize);
        self.len = bytes.len() as u32;
        // SAFETY: Rust slice pointers are always nonnull and aligned.
        self.ptr = Some(unsafe { std::ptr::NonNull::new_unchecked(bytes.as_ptr().cast_mut()) });
    }
}

/// Lifetime-erased, non-`Copy` twin of `PackedBytes<'a, H>` placed directly
/// into an `'a` monotonic arena via `EraseInArena`.
#[repr(C)]
pub struct StoredPackedBytes<H> {
    head: H,
    len: u32,
    ptr: Option<std::ptr::NonNull<u8>>,
}

impl<H: Copy> StoredPackedBytes<H> {
    #[inline(always)]
    pub const fn unpack(&self) -> PackedBytes<'_, H> {
        PackedBytes {
            head: self.head,
            len: self.len,
            ptr: self.ptr,
            _borrow: PhantomData,
        }
    }

    #[inline(always)]
    pub const fn head(&self) -> H {
        self.head
    }

    #[inline(always)]
    pub const fn bytes(&self) -> &[u8] {
        self.unpack().bytes()
    }
}

// SAFETY: `PackedBytes<'a, H>` and `StoredPackedBytes<H>` are both `#[repr(C)]`
// with identical `(H, u32, Option<NonNull<u8>>)` layout; `H: Copy + 'static`
// guarantees no drop glue, and `StoredPackedBytes` is `!Copy` with private fields.
unsafe impl<'a, H: Copy + 'static> super::arena_h::EraseInArena<'a> for PackedBytes<'a, H> {
    type Stored = StoredPackedBytes<H>;
}

/// Packed token record combining a `PackedBytes<'a, H>`, an optional borrowed
/// identifier `Option<&'a I>`, and a `Copy` tail `Tail`.
#[repr(C)]
pub struct PackedTokenRecord<'a, H, I, Tail> {
    pub span: PackedBytes<'a, H>,
    pub identifier: Option<&'a I>,
    pub tail: Tail,
}

impl<H: Copy, I, Tail: Copy> Clone for PackedTokenRecord<'_, H, I, Tail> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<H: Copy, I, Tail: Copy> Copy for PackedTokenRecord<'_, H, I, Tail> {}

/// 12-byte scalar header matching offsets 0..12 of [`RawTokenRecord`].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PackedFlatHead<Kind> {
    pub kind: Kind,
    pub flags: u8,
    pub punctuator: u8,
    pub spelling_flags: u8,
    pub begin: u32,
    pub end: u32,
}

/// 8-byte scalar tail matching offsets 32..40 of [`RawTokenRecord`].
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PackedFlatTail {
    pub hide_set: u32,
    pub origin: u32,
}

/// Non-owning 40-byte flat C++ token layout (`PPToken`) sharing the exact
/// representation of `PackedTokenRecord<'a, PackedFlatHead<Kind>, Id, PackedFlatTail>`.
#[repr(C)]
pub struct RawTokenRecord<Kind, Id> {
    pub kind: Kind,
    pub flags: u8,
    pub punctuator: u8,
    pub spelling_flags: u8,
    pub begin: u32,
    pub end: u32,
    pub length: u32,
    pub spelling: *const u8,
    pub identifier: *mut Id,
    pub hide_set: u32,
    pub origin: u32,
}

impl<Kind: Copy, Id> Clone for RawTokenRecord<Kind, Id> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<Kind: Copy, Id> Copy for RawTokenRecord<Kind, Id> {}

impl<Kind: Copy, Id> RecordRanges for RawTokenRecord<Kind, Id> {
    type Range = ();

    #[inline(always)]
    fn spelling_range(&self, (): ()) -> (*const u8, u32) {
        (self.spelling, self.length)
    }
}

/// A lexer's own current token (the C++ lexer's `token_` member), lent
/// together with its spelling.
///
/// A finished token's spelling lies in the source image or in the lexer's
/// scratch buffer, which the lexer itself owns, so the record cannot hold a
/// Rust borrow of it. The slot keeps the record private. The only writer of
/// `spelling` and `length` is [`publish`](Self::publish), which takes the
/// spelling as a slice borrowed for as long as the returned [`LexedToken`]
/// lives, together with the slot's own exclusive loan: nothing can rewrite
/// the record or the spelling bytes while the token is lent. `identifier`
/// has no writer and stays null.
///
/// ```
/// use urc_memory::arena_slice::LexerTokenSlot;
/// let source = b"int x;".to_vec();
/// let mut scratch = Vec::new();
/// let mut slot = LexerTokenSlot::<u8, ()>::new(0);
/// slot.set_head(7, 0, 0, 3);
/// *slot.spelling_flags_mut() |= 2;
/// let lexed = slot.publish(&source[0..3]);
/// assert_eq!(lexed.bytes(), b"int");
/// assert_eq!((lexed.kind, lexed.spelling_flags, lexed.length), (7, 2, 3));
/// assert_eq!(lexed.as_packed_ref().span.bytes(), b"int");
/// scratch.extend_from_slice(b"x");
/// let lexed = slot.publish(&scratch);
/// assert_eq!(lexed.bytes(), b"x");
/// assert!(lexed.as_packed_ref().identifier.is_none());
/// assert_eq!(slot.record().length, 1);
/// ```
///
/// The token cannot outlive its spelling,
///
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::LexerTokenSlot;
/// let mut slot = LexerTokenSlot::<u8, ()>::new(0);
/// let lexed = {
///     let scratch = b"tmp".to_vec();
///     slot.publish(&scratch)
/// };
/// let _ = lexed.bytes();
/// ```
///
/// the spelling cannot change while the token is lent,
///
/// ```compile_fail,E0502
/// use urc_memory::arena_slice::LexerTokenSlot;
/// let mut slot = LexerTokenSlot::<u8, ()>::new(0);
/// let mut scratch = b"ab".to_vec();
/// let lexed = slot.publish(&scratch);
/// scratch.clear();
/// let _ = lexed.bytes();
/// ```
///
/// the slot can neither publish again nor change while the token is lent,
///
/// ```compile_fail,E0499
/// use urc_memory::arena_slice::LexerTokenSlot;
/// let mut slot = LexerTokenSlot::<u8, ()>::new(0);
/// let first = slot.publish(b"a");
/// let _second = slot.publish(b"b");
/// let _ = first.bytes();
/// ```
///
/// ```compile_fail,E0499
/// use urc_memory::arena_slice::LexerTokenSlot;
/// let mut slot = LexerTokenSlot::<u8, ()>::new(0);
/// let lexed = slot.publish(b"a");
/// slot.set_head(1, 0, 0, 0);
/// let _ = lexed.bytes();
/// ```
///
/// a token cannot be made except by publishing,
///
/// ```compile_fail,E0423
/// use urc_memory::arena_slice::{LexedToken, RawTokenRecord};
/// fn forge<'a>(record: &'a RawTokenRecord<u8, ()>) -> LexedToken<'a, u8, ()> {
///     LexedToken(record)
/// }
/// ```
///
/// and nothing outside the slot writes the record's spelling or identifier.
///
/// ```compile_fail,E0616
/// use urc_memory::arena_slice::LexerTokenSlot;
/// let mut slot = LexerTokenSlot::<u8, ()>::new(0);
/// slot.0.identifier = std::ptr::NonNull::dangling().as_ptr();
/// ```
///
/// ```compile_fail,E0594
/// use urc_memory::arena_slice::LexerTokenSlot;
/// let slot = LexerTokenSlot::<u8, ()>::new(0);
/// slot.record().spelling = std::ptr::null();
/// ```
#[repr(transparent)]
pub struct LexerTokenSlot<Kind, Id>(RawTokenRecord<Kind, Id>);

impl<Kind: Copy, Id> LexerTokenSlot<Kind, Id> {
    /// An unpublished token: every field zero, no spelling, no identifier.
    #[inline(always)]
    pub const fn new(kind: Kind) -> Self {
        Self(RawTokenRecord {
            kind,
            flags: 0,
            punctuator: 0,
            spelling_flags: 0,
            begin: 0,
            end: 0,
            length: 0,
            spelling: std::ptr::null(),
            identifier: std::ptr::null_mut(),
            hide_set: 0,
            origin: 0,
        })
    }

    /// The current record. Its spelling pointer is inert here: only a lent
    /// [`LexedToken`] reads through it.
    #[inline(always)]
    pub const fn record(&self) -> &RawTokenRecord<Kind, Id> {
        &self.0
    }

    #[inline(always)]
    pub fn set_head(&mut self, kind: Kind, punctuator: u8, begin: u32, end: u32) {
        self.0.kind = kind;
        self.0.punctuator = punctuator;
        self.0.begin = begin;
        self.0.end = end;
    }

    #[inline(always)]
    pub fn spelling_flags_mut(&mut self) -> &mut u8 {
        &mut self.0.spelling_flags
    }

    /// Publish `spelling` as the token's spelling (its `u32` length as the
    /// C++ assignment converts it) and lend the token while both the
    /// spelling and the slot stay borrowed.
    #[inline(always)]
    pub fn publish<'l>(&'l mut self, spelling: &'l [u8]) -> LexedToken<'l, Kind, Id> {
        self.0.spelling = spelling.as_ptr();
        self.0.length = spelling.len() as u32;
        LexedToken(&self.0)
    }
}

/// A token lent by [`LexerTokenSlot::publish`]. The record and its spelling
/// expire together.
pub struct LexedToken<'l, Kind, Id>(&'l RawTokenRecord<Kind, Id>);

impl<Kind, Id> Clone for LexedToken<'_, Kind, Id> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<Kind, Id> Copy for LexedToken<'_, Kind, Id> {}

impl<'l, Kind: Copy, Id> LexedToken<'l, Kind, Id> {
    #[inline(always)]
    pub const fn token(self) -> &'l RawTokenRecord<Kind, Id> {
        self.0
    }

    #[inline(always)]
    pub const fn bytes(self) -> &'l [u8] {
        // SAFETY: only `LexerTokenSlot::publish` makes a `LexedToken<'l>`.
        // It wrote `(spelling, length)` from a `&'l [u8]` (a prefix of it if
        // the `u32` length truncated) and holds the slot's exclusive loan for
        // `'l`, so neither the pair nor the bytes can change during `'l`.
        unsafe { std::slice::from_raw_parts(self.0.spelling, self.0.length as usize) }
    }

    /// Zero-cost view of the lent token as a `PackedTokenRecord<'l, ...>`.
    #[inline(always)]
    pub fn as_packed_ref(
        self,
    ) -> &'l PackedTokenRecord<'l, PackedFlatHead<Kind>, Id, PackedFlatTail> {
        type Packed<'p, K, I> = PackedTokenRecord<'p, PackedFlatHead<K>, I, PackedFlatTail>;
        const {
            assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1);
            assert!(
                size_of::<Packed<'l, Kind, Id>>() == size_of::<RawTokenRecord<Kind, Id>>()
                    && align_of::<Packed<'l, Kind, Id>>() == align_of::<RawTokenRecord<Kind, Id>>()
            );
            assert!(
                std::mem::offset_of!(RawTokenRecord<Kind, Id>, length)
                    == std::mem::offset_of!(Packed<'l, Kind, Id>, span)
                        + std::mem::offset_of!(PackedBytes<'l, PackedFlatHead<Kind>>, len)
            );
            assert!(
                std::mem::offset_of!(RawTokenRecord<Kind, Id>, spelling)
                    == std::mem::offset_of!(Packed<'l, Kind, Id>, span)
                        + std::mem::offset_of!(PackedBytes<'l, PackedFlatHead<Kind>>, ptr)
            );
            assert!(
                std::mem::offset_of!(RawTokenRecord<Kind, Id>, identifier)
                    == std::mem::offset_of!(Packed<'l, Kind, Id>, identifier)
            );
            assert!(
                std::mem::offset_of!(RawTokenRecord<Kind, Id>, hide_set)
                    == std::mem::offset_of!(Packed<'l, Kind, Id>, tail)
                        + std::mem::offset_of!(PackedFlatTail, hide_set)
            );
            assert!(
                std::mem::offset_of!(RawTokenRecord<Kind, Id>, origin)
                    == std::mem::offset_of!(Packed<'l, Kind, Id>, tail)
                        + std::mem::offset_of!(PackedFlatTail, origin)
            );
        }
        // SAFETY: the compile-time assertions above give both types one size,
        // alignment and field layout; the head fields are `#[repr(C)]` with
        // the same types in the same order. `(spelling,
        // length)` is a live immutable `&'l [u8]` (see `bytes`), nonnull as
        // every slice pointer is, and `identifier` is null because
        // `LexerTokenSlot` never writes it, so it reads as `None`.
        unsafe {
            &*std::ptr::from_ref(self.0).cast::<PackedTokenRecord<
                'l,
                PackedFlatHead<Kind>,
                Id,
                PackedFlatTail,
            >>()
        }
    }
}

impl<Kind, Id> std::ops::Deref for LexedToken<'_, Kind, Id> {
    type Target = RawTokenRecord<Kind, Id>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        self.0
    }
}

impl<'a, Kind: Copy, Id> PackedTokenRecord<'a, PackedFlatHead<Kind>, Id, PackedFlatTail> {
    /// Zero-cost view of this packed token as its layout-identical C++ flat
    /// raw token record (`&RawTokenRecord<Kind, Id>`).
    #[inline(always)]
    pub const fn as_raw_ref(&self) -> &RawTokenRecord<Kind, Id> {
        const {
            assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1);
            assert!(
                size_of::<Self>() == size_of::<RawTokenRecord<Kind, Id>>()
                    && align_of::<Self>() == align_of::<RawTokenRecord<Kind, Id>>()
            );
            assert!(
                std::mem::offset_of!(RawTokenRecord<Kind, Id>, length)
                    == std::mem::offset_of!(Self, span)
                        + std::mem::offset_of!(PackedBytes<'a, PackedFlatHead<Kind>>, len)
            );
            assert!(
                std::mem::offset_of!(RawTokenRecord<Kind, Id>, spelling)
                    == std::mem::offset_of!(Self, span)
                        + std::mem::offset_of!(PackedBytes<'a, PackedFlatHead<Kind>>, ptr)
            );
            assert!(
                std::mem::offset_of!(RawTokenRecord<Kind, Id>, identifier)
                    == std::mem::offset_of!(Self, identifier)
            );
            assert!(
                std::mem::offset_of!(RawTokenRecord<Kind, Id>, hide_set)
                    == std::mem::offset_of!(Self, tail)
                        + std::mem::offset_of!(PackedFlatTail, hide_set)
            );
            assert!(
                std::mem::offset_of!(RawTokenRecord<Kind, Id>, origin)
                    == std::mem::offset_of!(Self, tail)
                        + std::mem::offset_of!(PackedFlatTail, origin)
            );
        }
        // SAFETY: compile-time assertions above guarantee identical size,
        // alignment, and every field offset. `Option<NonNull<u8>>` has the
        // exact nullable pointer representation of `*const u8`, and
        // `Option<&'a Id>` has the exact nullable pointer representation of
        // `*mut Id`. Reading the resulting `&RawTokenRecord` copies pointers
        // without creating conflicting references.
        unsafe { &*std::ptr::from_ref(self).cast::<RawTokenRecord<Kind, Id>>() }
    }

    /// Copy the 12-byte header (with `flags`) and 8-byte tail (zero `hide_set`,
    /// preserving `origin`) from a lexed raw token before calling `intern`,
    /// avoiding spilling header fields across the call while keeping `self`
    /// completely initialized with an empty spelling and `None` identifier.
    #[inline(always)]
    pub fn write_lexed_head(&mut self, raw: &RawTokenRecord<Kind, Id>, flags: u8) {
        self.span = PackedBytes::new(
            PackedFlatHead {
                kind: raw.kind,
                flags,
                punctuator: raw.punctuator,
                spelling_flags: raw.spelling_flags,
                begin: raw.begin,
                end: raw.end,
            },
            b"",
        );
        self.identifier = None;
        self.tail = PackedFlatTail {
            hide_set: 0,
            origin: raw.origin,
        };
    }

    /// Stabilize a non-identifier lent token into `self`: a spelling inside
    /// `source: &'a [u8]` is stored as that part of `source` (one range test
    /// on the address, no slice panic path); any other spelling (the lexer's
    /// scratch) goes through the single fallback call `copy_dirty`.
    #[inline(always)]
    pub fn write_lexed_token_in_source<E>(
        &mut self,
        lexed: LexedToken<'_, Kind, Id>,
        flags: u8,
        source: &'a [u8],
        copy_dirty: impl FnOnce(&[u8]) -> Result<&'a [u8], E>,
    ) -> Result<(), E> {
        let record = *lexed.token();
        let bytes = lexed.bytes();
        let offset = bytes.as_ptr().addr().wrapping_sub(source.as_ptr().addr());
        if let Some(spelling) = source
            .get(offset..)
            .and_then(|tail| tail.get(..bytes.len()))
        {
            self.span = PackedBytes::new(
                PackedFlatHead {
                    kind: record.kind,
                    flags,
                    punctuator: record.punctuator,
                    spelling_flags: record.spelling_flags,
                    begin: record.begin,
                    end: record.end,
                },
                spelling,
            );
            self.identifier = None;
            self.tail = PackedFlatTail {
                hide_set: 0,
                origin: record.origin,
            };
            return Ok(());
        }
        std::hint::cold_path();
        self.write_lexed_head(&record, flags);
        let spelling = copy_dirty(bytes)?;
        self.span.set_bytes(spelling);
        Ok(())
    }
}

/// Lifetime-erased, non-`Copy` twin of `PackedTokenRecord<'a, H, I, Tail>`
/// stored directly inside a monotonic `'a` arena.
#[repr(C)]
pub struct StoredTokenRecord<H, I, Tail> {
    span: StoredPackedBytes<H>,
    identifier: *const I,
    tail: Tail,
}

impl<H: Copy, I, Tail: Copy> StoredTokenRecord<H, I, Tail> {
    #[inline(always)]
    pub const fn unpack(&self) -> PackedTokenRecord<'_, H, I, Tail> {
        PackedTokenRecord {
            span: self.span.unpack(),
            // SAFETY: constructed only from `Option<&'a I>` placed inside the
            // `'a` monotonic arena; this non-Copy record cannot outlive `'a`.
            identifier: unsafe { self.identifier.as_ref() },
            tail: self.tail,
        }
    }

    #[inline(always)]
    pub const fn tail(&self) -> Tail {
        self.tail
    }
}

// SAFETY: `Option<&'a I>` has the exact nullable pointer layout of `*const I`,
// `PackedBytes` matches `StoredPackedBytes`, and `H`/`Tail` are `Copy + 'static`
// (no drop glue). `StoredTokenRecord` is `!Copy` with private fields.
unsafe impl<'a, H: Copy + 'static, I: 'a, Tail: Copy + 'static> super::arena_h::EraseInArena<'a>
    for PackedTokenRecord<'a, H, I, Tail>
{
    type Stored = StoredTokenRecord<H, I, Tail>;
}

type TripleBorrow<'a, N, B, P, U> = PhantomData<(&'a N, &'a [B], &'a [P], &'a [U])>;
/// Lifetime-carrying draft for an arena-stored record with one required link
/// (`&'a N`), a primary slice (`&'a [B]`), and two equal-length paired slices
/// (`&'a [P]`, `&'a [U]`) interleaved with metadata `M1`, `M2`, `M3` to keep
/// the exact C++ `MacroDefinition` field order and 56-byte layout.
#[repr(C)]
pub struct PackedLinkedTriple<'a, N, M1, B, M2, P, U, M3> {
    name: std::ptr::NonNull<N>,
    pub meta1: M1,
    body: std::ptr::NonNull<B>,
    body_len: u32,
    pub meta2: M2,
    params: std::ptr::NonNull<P>,
    uses: std::ptr::NonNull<U>,
    param_len: u16,
    pub meta3: M3,
    _borrow: TripleBorrow<'a, N, B, P, U>,
}

impl<N, M1: Copy, B, M2: Copy, P, U, M3: Copy> Clone
    for PackedLinkedTriple<'_, N, M1, B, M2, P, U, M3>
{
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<N, M1: Copy, B, M2: Copy, P, U, M3: Copy> Copy
    for PackedLinkedTriple<'_, N, M1, B, M2, P, U, M3>
{
}

impl<'a, N, M1, B, M2, P, U, M3> PackedLinkedTriple<'a, N, M1, B, M2, P, U, M3> {
    #[inline(always)]
    pub fn new(
        name: &'a N,
        meta1: M1,
        body: &'a [B],
        meta2: M2,
        params: &'a [P],
        uses: &'a [U],
        meta3: M3,
    ) -> Self {
        if params.len() != uses.len()
            || body.len() > u32::MAX as usize
            || params.len() > u16::MAX as usize
        {
            super::node::slice_len_overflow();
        }
        Self {
            name: std::ptr::NonNull::from(name),
            meta1,
            // SAFETY: slice pointers are always nonnull and properly aligned.
            body: unsafe { std::ptr::NonNull::new_unchecked(body.as_ptr().cast_mut()) },
            body_len: body.len() as u32,
            meta2,
            // SAFETY: slice pointers are always nonnull and properly aligned.
            params: unsafe { std::ptr::NonNull::new_unchecked(params.as_ptr().cast_mut()) },
            // SAFETY: slice pointers are always nonnull and properly aligned.
            uses: unsafe { std::ptr::NonNull::new_unchecked(uses.as_ptr().cast_mut()) },
            param_len: params.len() as u16,
            meta3,
            _borrow: PhantomData,
        }
    }
}

/// Lifetime-erased, non-`Copy` twin of `PackedLinkedTriple`, stored directly
/// inside a monotonic `'a` arena.
#[repr(C)]
pub struct StoredLinkedTriple<N, M1, B, M2, P, U, M3> {
    name: std::ptr::NonNull<N>,
    pub meta1: M1,
    body: std::ptr::NonNull<B>,
    body_len: u32,
    pub meta2: M2,
    params: std::ptr::NonNull<P>,
    uses: std::ptr::NonNull<U>,
    param_len: u16,
    pub meta3: M3,
}

impl<N, M1, B, M2, P, U, M3> StoredLinkedTriple<N, M1, B, M2, P, U, M3> {
    #[inline(always)]
    pub const fn name(&self) -> &N {
        // SAFETY: placed in the `'a` monotonic arena from a live `&'a N`.
        unsafe { self.name.as_ref() }
    }

    #[inline(always)]
    pub const fn body(&self) -> &[B] {
        // SAFETY: placed in the `'a` monotonic arena from a live `&'a [B]`
        // (with nonnull aligned pointer even when empty).
        unsafe { std::slice::from_raw_parts(self.body.as_ptr(), self.body_len as usize) }
    }

    #[inline(always)]
    pub const fn body_len(&self) -> u32 {
        self.body_len
    }

    #[inline(always)]
    pub const fn params(&self) -> &[P] {
        // SAFETY: placed in the `'a` monotonic arena from a live `&'a [P]`.
        unsafe { std::slice::from_raw_parts(self.params.as_ptr(), self.param_len as usize) }
    }

    #[inline(always)]
    pub const fn uses(&self) -> &[U] {
        // SAFETY: placed in the `'a` monotonic arena from a live `&'a [U]`.
        unsafe { std::slice::from_raw_parts(self.uses.as_ptr(), self.param_len as usize) }
    }

    #[inline(always)]
    pub const fn param_len(&self) -> u16 {
        self.param_len
    }
}

// SAFETY: `PackedLinkedTriple` and `StoredLinkedTriple` are `#[repr(C)]` with
// identical field layouts; `M1`/`M2`/`M3: Copy + 'static` guarantee no drop
// glue, and `StoredLinkedTriple` is `!Copy` with private pointer fields.
unsafe impl<
    'a,
    N: 'a,
    M1: Copy + 'static,
    B: 'a,
    M2: Copy + 'static,
    P: 'a,
    U: 'a,
    M3: Copy + 'static,
> super::arena_h::EraseInArena<'a> for PackedLinkedTriple<'a, N, M1, B, M2, P, U, M3>
{
    type Stored = StoredLinkedTriple<N, M1, B, M2, P, U, M3>;
}

const EITHER_SLICE_EMPTY: u8 = 0;
const EITHER_SLICE_LEFT: u8 = 1;
const EITHER_SLICE_RIGHT: u8 = 2;

/// Compact 16-byte `#[repr(C)]` tagged either-slice draft (`Empty` / `&'id [A]` / `&'id [B]`).
///
/// Erases directly into [`EitherSlice<A, B>`] inside a monotonic `'id` arena
/// via [`super::arena_h::EraseInArena`].
#[repr(C)]
pub struct EitherSliceDraft<'id, A, B> {
    data: *const (),
    len: u32,
    tag: u8,
    _pad: [u8; 3],
    _borrow: PhantomData<(&'id [A], &'id [B])>,
}

impl<A, B> Clone for EitherSliceDraft<'_, A, B> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<A, B> Copy for EitherSliceDraft<'_, A, B> {}

impl<A, B> Default for EitherSliceDraft<'_, A, B> {
    #[inline(always)]
    fn default() -> Self {
        Self::empty()
    }
}

impl<A, B> Zeroed for EitherSliceDraft<'_, A, B> {
    const ZEROED: Self = Self::empty();
}

impl<A, B> CppDefault for EitherSliceDraft<'_, A, B> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<'id, A, B> EitherSliceDraft<'id, A, B> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self {
            data: std::ptr::null(),
            len: 0,
            tag: EITHER_SLICE_EMPTY,
            _pad: [0; 3],
            _borrow: PhantomData,
        }
    }

    #[inline(always)]
    pub fn from_left(slice: &'id [A]) -> Self {
        let len = super::node::expect_u32_len(slice.len());
        Self {
            data: if len == 0 {
                std::ptr::null()
            } else {
                slice.as_ptr().cast()
            },
            len,
            tag: EITHER_SLICE_LEFT,
            _pad: [0; 3],
            _borrow: PhantomData,
        }
    }

    #[inline(always)]
    pub fn from_right(slice: &'id [B]) -> Self {
        let len = super::node::expect_u32_len(slice.len());
        Self {
            data: if len == 0 {
                std::ptr::null()
            } else {
                slice.as_ptr().cast()
            },
            len,
            tag: EITHER_SLICE_RIGHT,
            _pad: [0; 3],
            _borrow: PhantomData,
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
    pub fn as_left(&self) -> Option<&'id [A]> {
        if self.tag != EITHER_SLICE_LEFT {
            return None;
        }
        if self.len == 0 {
            return Some(&[]);
        }
        // SAFETY: `EITHER_SLICE_LEFT` with `len > 0` was constructed by
        // `from_left` from a live `&'id [A]` of length `len`.
        Some(unsafe { std::slice::from_raw_parts(self.data.cast::<A>(), self.len as usize) })
    }

    #[inline(always)]
    pub(crate) const fn into_raw_parts(self) -> (*const (), u32, u8) {
        (self.data, self.len, self.tag)
    }

    #[inline(always)]
    pub fn as_right(&self) -> Option<&'id [B]> {
        if self.tag != EITHER_SLICE_RIGHT {
            return None;
        }
        if self.len == 0 {
            return Some(&[]);
        }
        // SAFETY: `EITHER_SLICE_RIGHT` with `len > 0` was constructed by
        // `from_right` from a live `&'id [B]` of length `len`.
        Some(unsafe { std::slice::from_raw_parts(self.data.cast::<B>(), self.len as usize) })
    }
}

/// Lifetime-erased, non-`Copy`, interior-mutable twin of [`EitherSliceDraft`]
/// stored directly inside a monotonic `'id` arena.
///
/// Invariant in `A` and `B`: the setters store through a shared projection
/// to this field, so a covariant marker would let the projection name the
/// field at a supertype and store elements the declared type reads back too
/// long.
///
/// ```
/// use urc_memory::arena_slice::{EitherSlice, EitherSliceDraft};
/// use urc_memory::node::DraftVal;
/// struct Rec<'a> {
///     e: EitherSlice<&'a u64, ()>,
/// }
/// let x = 3u64;
/// let elems: [&u64; 1] = [&x];
/// let mut draft = DraftVal::new(Rec { e: EitherSlice::empty() });
/// draft.set_either_slice(|r| &r.e, EitherSliceDraft::from_left(&elems));
/// assert_eq!(*draft.e.as_left().unwrap()[0], 3);
/// ```
///
/// A field declared with `'static` elements no longer accepts shorter ones
/// (S-I-A4):
///
/// ```compile_fail,E0597
/// use urc_memory::arena_slice::{EitherSlice, EitherSliceDraft};
/// use urc_memory::node::DraftVal;
/// struct Rec {
///     e: EitherSlice<&'static u64, ()>,
/// }
/// let leaked: &'static u64 = {
///     let short = Box::new(0xfee1_u64);
///     let elems: [&u64; 1] = [&*short];
///     let mut draft = DraftVal::new(Rec { e: EitherSlice::empty() });
///     draft.set_either_slice(|r| &r.e, EitherSliceDraft::from_left(&elems));
///     draft.e.as_left().unwrap()[0]
/// };
/// println!("{leaked}");
/// ```
#[repr(C)]
pub struct EitherSlice<A, B> {
    data: Cell<*const ()>,
    len: Cell<u32>,
    tag: Cell<u8>,
    _pad: [u8; 3],
    _types: PhantomData<(*mut A, *mut B)>,
}

impl<A, B> Default for EitherSlice<A, B> {
    #[inline(always)]
    fn default() -> Self {
        Self::empty()
    }
}

impl<A, B> Zeroed for EitherSlice<A, B> {
    const ZEROED: Self = Self::empty();
}

impl<A, B> CppDefault for EitherSlice<A, B> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<A, B> EitherSlice<A, B> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self {
            data: Cell::new(std::ptr::null()),
            len: Cell::new(0),
            tag: Cell::new(EITHER_SLICE_EMPTY),
            _pad: [0; 3],
            _types: PhantomData,
        }
    }

    #[inline(always)]
    pub fn clear(&self) {
        self.data.set(std::ptr::null());
        self.len.set(0);
        self.tag.set(EITHER_SLICE_EMPTY);
    }

    /// # Safety
    /// `(data, len, tag)` must come from an [`EitherSliceDraft`] whose target
    /// slice lives at least as long as this stationary holder can be read.
    #[inline(always)]
    pub(crate) unsafe fn set_raw(&self, data: *const (), len: u32, tag: u8) {
        self.data.set(data);
        self.len.set(len);
        self.tag.set(tag);
    }

    /// # Safety
    /// Same contract as [`Self::set_raw`], constructing an `EitherSlice` value
    /// for placement inside a branded draft or arena record.
    #[inline(always)]
    pub(crate) const unsafe fn from_raw(data: *const (), len: u32, tag: u8) -> Self {
        Self {
            data: Cell::new(data),
            len: Cell::new(len),
            tag: Cell::new(tag),
            _pad: [0; 3],
            _types: PhantomData,
        }
    }

    #[inline(always)]
    pub fn to_draft(&self) -> EitherSliceDraft<'_, A, B> {
        EitherSliceDraft {
            data: self.data.get(),
            len: self.len.get(),
            tag: self.tag.get(),
            _pad: self._pad,
            _borrow: PhantomData,
        }
    }

    #[inline(always)]
    pub fn len(&self) -> u32 {
        self.len.get()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len.get() == 0
    }

    #[inline(always)]
    pub fn as_left(&self) -> Option<&[A]> {
        self.to_draft().as_left()
    }

    #[inline(always)]
    pub fn as_right(&self) -> Option<&[B]> {
        self.to_draft().as_right()
    }
}

// SAFETY: `EitherSliceDraft<'id, A, B>` and `EitherSlice<A, B>` have identical
// 16-byte `#[repr(C)]` layout, `EitherSlice` has no drop glue and is `!Copy`
// with private fields, and every accessor binds borrows to `&self`.
unsafe impl<'id, A: 'id, B: 'id> super::arena_h::EraseInArena<'id> for EitherSliceDraft<'id, A, B> {
    type Stored = EitherSlice<A, B>;
}

const _: () = {
    assert!(
        size_of::<EitherSliceDraft<'static, u32, u64>>() == crate::host_layout(12, 16)
            && align_of::<EitherSliceDraft<'static, u32, u64>>() == size_of::<usize>()
    );
    assert!(
        size_of::<EitherSlice<u32, u64>>() == crate::host_layout(12, 16)
            && align_of::<EitherSlice<u32, u64>>() == size_of::<usize>()
    );
};

#[cfg(test)]
mod counted_bytes_tests;

#[cfg(test)]
mod paired_cell_tests;

#[cfg(test)]
mod suffix_tests;

#[cfg(test)]
mod list_link_cell_tests;

#[cfg(test)]
mod packed_record_tests;
