//! Fixed-size, calloc-backed storage for copy-only probe rows. Swapping an
//! allocation through a shared owner is allowed at the original reentrant
//! growth point, but no slice may survive the swap.
use super::BadAlloc;
use std::{cell::Cell, ffi::c_void, marker::PhantomData, mem::size_of, ptr, slice};

// SAFETY: these declarations are the pinned host C allocator ABI. They
// provide storage only and do not call a reference compiler implementation.
unsafe extern "C" {
    fn calloc(count: usize, size: usize) -> *mut c_void;
    fn free(storage: *mut c_void);
}

/// Original ZeroedAllocator allocation request. The returned bytes have not
/// been interpreted as a T; callers may forward the original pointer to free.
#[inline(always)]
pub fn allocate_zeroed<T>(count: usize) -> Result<*mut T, BadAlloc> {
    // SAFETY: calloc checks multiplication overflow and returns null on
    // failure. No typed value or reference is formed from the zeroed bytes.
    let storage = unsafe {
        // The source can observe allocation failure even for unused rows.
        std::hint::black_box(calloc as unsafe extern "C" fn(usize, usize) -> *mut c_void)(
            if count == 0 { 1 } else { count },
            size_of::<T>(),
        )
    };
    if storage.is_null() {
        return Err(BadAlloc);
    }
    Ok(storage.cast())
}

/// # Safety
/// The storage is null or a live uniquely owned calloc allocation. End all
/// accesses to it before releasing it once.
#[inline(always)]
pub unsafe fn release_zeroed<T>(storage: *mut T) {
    // SAFETY: ownership and allocation origin are set by the caller. The
    // pinned allocator accepts null, as in the original empty vector case.
    unsafe { free(storage.cast()) };
}

/// The stateless C++ allocator adaptor for the same calloc storage.
pub struct ZeroedAllocator<T> {
    value_type: PhantomData<T>,
}

impl<T> Default for ZeroedAllocator<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> ZeroedAllocator<T> {
    pub fn new() -> Self {
        Self {
            value_type: PhantomData,
        }
    }

    pub fn from_other<U>(_: &ZeroedAllocator<U>) -> Self {
        Self {
            value_type: PhantomData,
        }
    }

    pub fn allocate(&self, count: usize) -> Result<*mut T, BadAlloc> {
        allocate_zeroed(count)
    }

    /// # Safety
    /// storage must be null or a live, uniquely owned calloc allocation, released
    /// exactly once. No references/accesses may survive its release.
    pub unsafe fn deallocate(&self, storage: *mut T, _: usize) {
        // SAFETY: caller supplies the original allocation or null with no live
        // aliases; free accepts null and needs no count or Rust Layout.
        unsafe { release_zeroed(storage) };
    }

    // Value-initialization is intentionally a no-op: the calloc bytes remain.
    pub fn construct<U>(&self, _: *mut U) {}

    /// # Safety
    /// place must be aligned writable storage for U with no conflicting
    /// references. The constructor must implement the source forwarded
    /// arguments' U construction; existing values are not destroyed here.
    pub unsafe fn construct_with<U>(&self, place: *mut U, constructor: impl FnOnce() -> U) {
        // SAFETY: caller guarantees aligned, exclusive storage; ptr::write is
        // placement construction and does not drop the previous bytes.
        unsafe { ptr::write(place, constructor()) };
    }
}

/// Non-generic raw calloc buffer carrying the sole `Drop` impl so
/// `ZeroedSlots<T, HAS_EMPTY>` never triggers dropck on lifetimes inside `T: Copy`.
struct RawZeroedSlots<const HAS_EMPTY: bool> {
    pointer: Cell<*mut u8>,
    count: Cell<usize>,
}

impl<const HAS_EMPTY: bool> Drop for RawZeroedSlots<HAS_EMPTY> {
    fn drop(&mut self) {
        // The default empty state holds a dangling pointer aligned for the
        // row type, which this non-generic owner cannot name; it is the only
        // state with a zero count (`PowerOfTwoZeroedSlots` allocates at least
        // one slot, and `ZeroedSlots::new(0)` on a `HAS_EMPTY` owner is
        // excluded by its contract).
        let storage = if HAS_EMPTY && self.count.get() == 0 {
            ptr::null_mut()
        } else {
            self.pointer.get()
        };
        // SAFETY: drop consumes this owner; no access survives. This is the
        // unique original allocation, or null for the default empty state.
        unsafe { release_zeroed(storage) };
    }
}

/// The two source owners use the same pointer-and-count layout. Only the
/// lookup owner has a default (no allocation) state, used during ordered drop.
///
/// Invariant in `T`: a shared borrow lends windows whose `Cell`s store rows,
/// so a covariant `T` would let a borrow at a supertype store a row the
/// declared type reads back too long.
///
/// ```
/// use urc_memory::zeroed_slots::PowerOfTwoZeroedSlots;
/// let x = 5u64;
/// let table: PowerOfTwoZeroedSlots<Option<&u64>, false> =
///     PowerOfTwoZeroedSlots::new_power_of_two(4).unwrap();
/// table.probe_window().set_at(2, Some(&x));
/// assert_eq!(table.probe_window().copy_at(2), Some(&5));
/// ```
///
/// A table of `'static` rows no longer takes a shorter one:
///
/// ```compile_fail,E0597
/// use urc_memory::zeroed_slots::PowerOfTwoZeroedSlots;
/// fn store<'s>(t: &PowerOfTwoZeroedSlots<Option<&'s u64>, false>, r: &'s u64) {
///     t.probe_window().set_at(0, Some(r));
/// }
/// let table: PowerOfTwoZeroedSlots<Option<&'static u64>, false> =
///     PowerOfTwoZeroedSlots::new_power_of_two(4).unwrap();
/// {
///     let b = Box::new(0x2e0_u64);
///     store(&table, &b);
/// }
/// let leaked: &'static u64 = table.probe_window().copy_at(0).unwrap();
/// println!("{leaked}");
/// ```
pub struct ZeroedSlots<T: Copy, const HAS_EMPTY: bool> {
    raw: RawZeroedSlots<HAS_EMPTY>,
    _elem: PhantomData<*mut T>,
}

impl<T: Copy> Default for ZeroedSlots<T, true> {
    /// The empty state: no allocation, and a dangling pointer aligned for
    /// `T`, so the zero-length row slices formed from it are valid.
    fn default() -> Self {
        Self {
            raw: RawZeroedSlots {
                pointer: Cell::new(ptr::NonNull::<T>::dangling().as_ptr().cast::<u8>()),
                count: Cell::new(0),
            },
            _elem: PhantomData,
        }
    }
}

impl<T: Copy, const HAS_EMPTY: bool> ZeroedSlots<T, HAS_EMPTY> {
    /// # Safety
    /// T is nonzero-sized, its alignment is supported by calloc and its
    /// all-zero bytes form a valid T. That applies to all allocated slots.
    /// A `HAS_EMPTY` owner takes a non-zero `count`: its zero count names
    /// the unallocated default state, and a zero-count allocation would leak.
    pub unsafe fn new(count: usize) -> Result<Self, BadAlloc> {
        if count > isize::MAX as usize / size_of::<T>() {
            return Err(BadAlloc);
        }
        Ok(Self {
            raw: RawZeroedSlots {
                pointer: Cell::new(allocate_zeroed::<T>(count)?.cast::<u8>()),
                count: Cell::new(count),
            },
            _elem: PhantomData,
        })
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.raw.count.get()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Check the table mask once and lend a bounded view of the initialized cells.
    #[inline(always)]
    pub fn copy_window(&self, mask: usize) -> CopySlotWindow<'_, T> {
        assert!(mask < self.raw.count.get(), "mask outside its slot storage");
        CopySlotWindow {
            first: self.raw.pointer.get().cast::<Cell<T>>(),
            mask,
            borrow: std::marker::PhantomData,
        }
    }

    /// Only the address leaves. End all accesses through it before this
    /// allocation is replaced or freed.
    #[inline(always)]
    pub fn as_ptr(&self) -> *const T {
        self.raw.pointer.get().cast::<T>()
    }

    /// # Safety
    /// End the slice's use before any call that can swap this storage. If
    /// an owning probe relies on additional row invariants, stores through
    /// these Cells must preserve them.
    #[inline(always)]
    pub unsafe fn slots(&self) -> &[Cell<T>] {
        self.cells()
    }

    /// Walk rows in allocation order without lending references to the values.
    #[inline(always)]
    pub fn copied_rows(&self) -> impl ExactSizeIterator<Item = T> + '_ {
        self.cells().iter().map(Cell::get)
    }

    #[inline(always)]
    fn cells(&self) -> &[Cell<T>] {
        // SAFETY: new provides count valid Ts. The borrow keeps this owner
        // live and swap requires every such borrow to have ended. The default
        // pointer is dangling, aligned for T and only used with a zero count.
        // Cell<T> preserves T's layout and handles interior writes.
        unsafe {
            std::slice::from_raw_parts(
                self.raw.pointer.get().cast::<Cell<T>>(),
                self.raw.count.get(),
            )
        }
    }

    /// # Safety
    /// No borrow from either allocation, including a copy window, remains
    /// live across the swap.
    #[inline(always)]
    pub unsafe fn swap(&self, other: &Self) {
        self.raw
            .pointer
            .set(other.raw.pointer.replace(self.raw.pointer.get()));
        self.raw
            .count
            .set(other.raw.count.replace(self.raw.count.get()));
    }
}

/// A temporary view of initialized cells in one allocation. The mask
/// constrains every demand. A borrowed Cell cannot outlive the view.
pub struct CopySlotWindow<'a, T: Copy> {
    first: *const Cell<T>,
    mask: usize,
    borrow: std::marker::PhantomData<&'a Cell<T>>,
}

impl<T: Copy> CopySlotWindow<'_, T> {
    #[inline(always)]
    pub fn copy_at(&self, index: usize) -> T {
        self.cell_at(index).get()
    }

    /// Lend the initialized row at the masked index. The returned Cell
    /// borrows this view and supports in-place writes without an exclusive
    /// reference to the allocation.
    #[inline(always)]
    pub fn cell_at(&self, index: usize) -> &Cell<T> {
        // SAFETY: the masked index is at most mask, which creation checked
        // against the initialized extent. The owner outlives this view, and
        // swap's contract excludes replacing its allocation while the view
        // is live. Cell permits other shared borrows and interior writes.
        unsafe { &*self.first.add(index & self.mask) }
    }
}

/// Marker for `Copy` types whose all-zero byte pattern is a valid value and
/// whose alignment is supported by `calloc` (`<= align_of::<u128>()`).
///
/// Sealed inside `cppgm-memory`: callers compose `PairSlot`/`TripleSlot` over
/// standard scalars, raw pointers, and `Option` handles without writing any
/// external `unsafe impl`.
///
/// # Safety
/// Every all-zero byte sequence of length `size_of::<Self>()` must be a valid
/// bit pattern for `Self`, `size_of::<Self>() > 0`, and
/// `align_of::<Self>() <= align_of::<u128>()`.
pub unsafe trait ZeroBytes: Copy {}

macro_rules! impl_zero_bytes_scalar {
    ($($t:ty),* $(,)?) => {$(
        // SAFETY: all-zero bytes are a valid scalar value with size > 0 and align <= 16.
        unsafe impl ZeroBytes for $t {}
    )*};
}

impl_zero_bytes_scalar!(u8, i8, u16, i16, u32, i32, u64, i64, usize, isize, bool);

// SAFETY: null pointer is all-zero bytes; size is pointer width, align <= 16.
unsafe impl<T> ZeroBytes for *const T {}
// SAFETY: null pointer is all-zero bytes; size is pointer width, align <= 16.
unsafe impl<T> ZeroBytes for *mut T {}
// SAFETY: `None` of `Option<NonNull<T>>` has the null-pointer (all-zero) representation.
unsafe impl<T> ZeroBytes for Option<ptr::NonNull<T>> {}
// SAFETY: `None` of `Option<&T>` has the null-pointer (all-zero) representation.
unsafe impl<T> ZeroBytes for Option<&T> {}
// SAFETY: `ArenaNode` is `#[repr(transparent)]` over `NonNull<T>`, so `None` is all-zero.
unsafe impl<'a, T: 'a> ZeroBytes for Option<super::arena_h::ArenaNode<'a, T>> {}
// SAFETY: `GraphRef` is `#[repr(transparent)]` over `NonNull<T>`, so `None` is all-zero.
unsafe impl<'a, T: 'a> ZeroBytes for Option<super::derived::GraphRef<'a, T>> {}

/// Two-field `#[repr(C)]` calloc-safe slot row (e.g. `{ hash, ptr }` or `{ key, entry }`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PairSlot<A: Copy, B: Copy> {
    pub first: A,
    pub second: B,
}

impl<A: Copy, B: Copy> PairSlot<A, B> {
    #[inline(always)]
    pub const fn new(first: A, second: B) -> Self {
        Self { first, second }
    }
}

// SAFETY: both fields accept all-zero bytes (padding bytes are unrestricted) and
// both have align <= 16, so `PairSlot<A, B>` satisfies `ZeroBytes`.
unsafe impl<A: ZeroBytes, B: ZeroBytes> ZeroBytes for PairSlot<A, B> {}

/// Three-field `#[repr(C)]` calloc-safe slot row (e.g. `{ key, entry, epoch }`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TripleSlot<A: Copy, B: Copy, C: Copy> {
    pub first: A,
    pub second: B,
    pub third: C,
}

impl<A: Copy, B: Copy, C: Copy> TripleSlot<A, B, C> {
    #[inline(always)]
    pub const fn new(first: A, second: B, third: C) -> Self {
        Self {
            first,
            second,
            third,
        }
    }
}

// SAFETY: all three fields accept all-zero bytes and have align <= 16.
unsafe impl<A: ZeroBytes, B: ZeroBytes, C: ZeroBytes> ZeroBytes for TripleSlot<A, B, C> {}

// SAFETY: 4-element arrays of `ZeroBytes` accept all-zero bytes with size > 0 and align <= 16.
unsafe impl<T: ZeroBytes> ZeroBytes for [T; 4] {}

/// Four-field `#[repr(C)]` calloc-safe slot row (e.g. `OverloadSlot`, `MemberSlot`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuadSlot<A: Copy, B: Copy, C: Copy, D: Copy> {
    pub first: A,
    pub second: B,
    pub third: C,
    pub fourth: D,
}

impl<A: Copy, B: Copy, C: Copy, D: Copy> QuadSlot<A, B, C, D> {
    #[inline(always)]
    pub const fn new(first: A, second: B, third: C, fourth: D) -> Self {
        Self {
            first,
            second,
            third,
            fourth,
        }
    }
}

// SAFETY: all four fields accept all-zero bytes and have align <= 16.
unsafe impl<A: ZeroBytes, B: ZeroBytes, C: ZeroBytes, D: ZeroBytes> ZeroBytes
    for QuadSlot<A, B, C, D>
{
}

/// Sealed occupancy predicate for open-addressed `PowerOfTwoZeroedSlots` rows.
///
/// Checking occupancy via [`Self::ptr_is_occupied`] inspects only the tag word
/// of a slot without copying empty 32–48 byte rows.
///
/// # Safety
/// `ptr_is_occupied(p)` must read only initialized fields within `*p`, must
/// agree with `(*p).is_occupied()`, and must execute no user callbacks or
/// interior mutations.
pub unsafe trait SlotOccupancy: ZeroBytes {
    fn is_occupied(&self) -> bool;

    /// # Safety
    /// `ptr` must point to an initialized `Self` readable for the duration of
    /// this call.
    unsafe fn ptr_is_occupied(ptr: *const Self) -> bool;
}

/// Sealed marker for [`SlotOccupancy`] rows containing only scalars and raw
/// pointers (no Rust references), hashed by a receiver-free [`PureSlotHash`].
/// Such a hash can still reach the owning table (through a `thread_local!`),
/// so [`PowerOfTwoZeroedSlots::grow_rehash_pure`] does not rely on this for
/// soundness.
///
/// # Safety
/// `Self` must contain no borrowed references or interior-mutable handles that
/// could reach the owning `PowerOfTwoZeroedSlots` from a pure `fn(&Self)`.
pub unsafe trait PureSlotOccupancy: SlotOccupancy {}

// SAFETY: `PairSlot<u64, u32>` reads only its `u64` key word (`!= 0`).
unsafe impl SlotOccupancy for PairSlot<u64, u32> {
    #[inline(always)]
    fn is_occupied(&self) -> bool {
        self.first != 0
    }
    #[inline(always)]
    unsafe fn ptr_is_occupied(ptr: *const Self) -> bool {
        // SAFETY: caller guarantees `ptr` points to an initialized `Self`.
        unsafe { (*ptr).first != 0 }
    }
}
// SAFETY: `PairSlot<u64, u32>` holds only plain integer scalars.
unsafe impl PureSlotOccupancy for PairSlot<u64, u32> {}

// SAFETY: `PairSlot<u32, *const T>` reads only its pointer field (`!is_null()`).
unsafe impl<T> SlotOccupancy for PairSlot<u32, *const T> {
    #[inline(always)]
    fn is_occupied(&self) -> bool {
        !self.second.is_null()
    }
    #[inline(always)]
    unsafe fn ptr_is_occupied(ptr: *const Self) -> bool {
        // SAFETY: caller guarantees `ptr` points to an initialized `Self`.
        unsafe { !(*ptr).second.is_null() }
    }
}
// SAFETY: `PairSlot<u32, *const T>` holds only an integer and a raw pointer;
// safe `fn(&Self)` cannot dereference `*const T`.
unsafe impl<T> PureSlotOccupancy for PairSlot<u32, *const T> {}

// SAFETY: `PairSlot<u32, Option<T>>` reads only its `Option<T>` tag word
// (`Option<T>: ZeroBytes` is sealed and `is_some` executes no user code).
unsafe impl<T> SlotOccupancy for PairSlot<u32, Option<T>>
where
    Option<T>: ZeroBytes,
{
    #[inline(always)]
    fn is_occupied(&self) -> bool {
        self.second.is_some()
    }
    #[inline(always)]
    unsafe fn ptr_is_occupied(ptr: *const Self) -> bool {
        // SAFETY: caller guarantees `ptr` points to an initialized `Self`.
        unsafe { (*ptr).second.is_some() }
    }
}

// SAFETY: `QuadSlot<Option<&T>, B, C, D>` reads only its `Option<&T>` tag word.
unsafe impl<T, B: ZeroBytes, C: ZeroBytes, D: ZeroBytes> SlotOccupancy
    for QuadSlot<Option<&T>, B, C, D>
{
    #[inline(always)]
    fn is_occupied(&self) -> bool {
        self.first.is_some()
    }
    #[inline(always)]
    unsafe fn ptr_is_occupied(ptr: *const Self) -> bool {
        // SAFETY: caller guarantees `ptr` points to an initialized `Self`.
        unsafe { (*ptr).first.is_some() }
    }
}

/// Power-of-two `calloc`-backed slot storage whose mask (`len - 1`) is
/// maintained as a private invariant.
///
/// When `HAS_EMPTY == false`, `len()` is always a non-zero power of two, so
/// [`Self::probe_window`] requires zero runtime checks. Once non-empty, the
/// table stays so: growth only ever installs another non-zero power-of-two
/// buffer.
///
/// Growth takes `&self`, as probes do, and frees the old buffer. So a
/// [`ProbeWindow`] keeps no address: each access reads the buffer the table
/// holds at that moment and copies one row in or out, and no reference into
/// the rows leaves the table. A growth scan that calls user code (a `rehash`
/// or hash callback, which may re-enter `self` and grow it) reads the buffer
/// and its length afresh after every call.
///
/// A growth while a window is live is a borrow error under `&mut self`; the
/// owners of these tables (name lookup, the type table) reach them only
/// through `&self`, so the guarantee is carried by the window instead:
///
/// ```
/// use urc_memory::zeroed_slots::PowerOfTwoZeroedSlots;
/// let table = PowerOfTwoZeroedSlots::<u64, false>::new_power_of_two(4).unwrap();
/// let window = table.probe_window();
/// window.set_at(1, 7);
/// table.grow_to(8, |row, next| next.cell_at(row as usize).set(row)).unwrap();
/// // The window reads the new buffer, where row 7 went to slot 7.
/// assert_eq!(window.copy_at(7), 7);
/// assert_eq!(window.copy_at(1), 0);
/// ```
///
/// User code that mutates the table re-entrantly during a growth (a hash
/// or `rehash` callback reaching it through a `thread_local!`) gives
/// unspecified but memory-safe results: the scan goes on over whatever buffer
/// the table then holds, so rows can be lost or moved twice. A growth whose
/// destination fills up (re-entrant insertions, or a rebuild to fewer slots
/// than there are rows) panics instead of probing forever; checking for that
/// costs nothing while the length does not change.
///
/// A window lends no row reference that could outlive a growth:
///
/// ```compile_fail,E0599
/// use urc_memory::zeroed_slots::PowerOfTwoZeroedSlots;
/// let table = PowerOfTwoZeroedSlots::<u64, false>::new_power_of_two(4).unwrap();
/// let cell = table.probe_window().cell_at(1);
/// ```
pub struct PowerOfTwoZeroedSlots<T: ZeroBytes, const HAS_EMPTY: bool> {
    inner: ZeroedSlots<T, HAS_EMPTY>,
}

impl<T: ZeroBytes> Default for PowerOfTwoZeroedSlots<T, true> {
    #[inline(always)]
    fn default() -> Self {
        Self {
            inner: ZeroedSlots::default(),
        }
    }
}

impl<T: ZeroBytes, const HAS_EMPTY: bool> PowerOfTwoZeroedSlots<T, HAS_EMPTY> {
    /// Allocate `count` zeroed slots (`count` must be a non-zero power of two).
    #[inline]
    pub fn new_power_of_two(count: usize) -> Result<Self, BadAlloc> {
        const {
            assert!(size_of::<T>() > 0, "ZeroedSlots requires non-zero-sized T");
            assert!(
                std::mem::align_of::<T>() <= std::mem::align_of::<u128>(),
                "ZeroedSlots requires calloc-supported alignment"
            );
        }
        assert!(count.is_power_of_two(), "slot count must be a power of two");
        // SAFETY: `T: ZeroBytes` guarantees non-zero size, calloc alignment,
        // and valid all-zero representation.
        let inner = unsafe { ZeroedSlots::new(count)? };
        Ok(Self { inner })
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    #[inline(always)]
    pub fn mask(&self) -> usize {
        self.inner.len().wrapping_sub(1)
    }

    /// A probe window, or `None` while the table is empty (only a
    /// `HAS_EMPTY` table before its first growth).
    #[inline(always)]
    pub fn try_probe_window(&self) -> Option<ProbeWindow<'_, T, HAS_EMPTY>> {
        if self.inner.is_empty() {
            return None;
        }
        Some(ProbeWindow { table: self })
    }

    /// Reallocate to `new_count` (must be a non-zero power of two), run
    /// `rehash` over every row of the current table targeting the new private
    /// window, then atomically swap the new buffer in and free the old one.
    ///
    /// `rehash` may re-enter `self` and grow it; the scan then goes on over
    /// the rows of the buffer `self` holds after the call.
    #[inline(never)]
    pub fn grow_to(
        &self,
        new_count: usize,
        mut rehash: impl FnMut(T, &CopySlotWindow<'_, T>),
    ) -> Result<(), BadAlloc> {
        let next = Self::new_power_of_two(new_count)?;
        {
            let next_window = CopySlotWindow {
                first: next.inner.as_ptr().cast::<Cell<T>>(),
                mask: new_count - 1,
                borrow: PhantomData,
            };
            let mut i = 0;
            while i < self.inner.len() {
                // SAFETY: `i` is below the length of the buffer `self.inner`
                // holds now, read by the loop test with no user code since,
                // and the pointer is read afresh from `self.inner`, so it
                // addresses that live buffer even if `rehash` re-entered and
                // grew `self`. The copy ends before `rehash` runs.
                let row = unsafe { (*self.inner.as_ptr().cast::<Cell<T>>().add(i)).get() };
                rehash(row, &next_window);
                i += 1;
            }
        }
        // SAFETY: `next_window` has ended; no borrow of `next` or `self` is
        // live during the swap.
        unsafe { self.inner.swap(&next.inner) };
        Ok(())
    }

    /// Double the current slot count (or allocate `min_count` when empty),
    /// preserving the exact C++ allocation request on growth.
    #[inline(never)]
    pub fn grow_double(
        &self,
        min_count: usize,
        rehash: impl FnMut(T, &CopySlotWindow<'_, T>),
    ) -> Result<(), BadAlloc> {
        let current = self.inner.len();
        let new_count = if current == 0 {
            min_count
        } else {
            current.checked_mul(2).ok_or(BadAlloc)?
        };
        self.grow_to(new_count, rehash)
    }
}

impl<T: ZeroBytes> PowerOfTwoZeroedSlots<T, false> {
    /// Zero-check probe window (the table is non-empty because
    /// `HAS_EMPTY == false`).
    #[inline(always)]
    pub fn probe_window(&self) -> ProbeWindow<'_, T, false> {
        debug_assert!(!self.inner.is_empty() && self.inner.len().is_power_of_two());
        ProbeWindow { table: self }
    }
}

/// A probe view of a non-empty [`PowerOfTwoZeroedSlots`] table. Every access
/// masks its index by the table's current length and copies one row out of,
/// or into, the buffer the table holds at that moment. It keeps no address
/// and lends no reference into the rows, so a growth of the table through
/// `&self` while the view is live leaves it reading the new buffer, never a
/// freed one.
pub struct ProbeWindow<'a, T: ZeroBytes, const HAS_EMPTY: bool> {
    table: &'a PowerOfTwoZeroedSlots<T, HAS_EMPTY>,
}

impl<T: ZeroBytes, const HAS_EMPTY: bool> ProbeWindow<'_, T, HAS_EMPTY> {
    /// The current row at `index & mask`.
    #[inline(always)]
    fn row(&self, index: usize) -> *const Cell<T> {
        let slots = &self.table.inner;
        let masked = index & slots.len().wrapping_sub(1);
        // SAFETY: a window exists only for a non-empty table (`probe_window`
        // on a `HAS_EMPTY == false` table, which is never empty, or a
        // checked `try_probe_window`), and a table once non-empty only ever
        // installs non-empty power-of-two buffers. So the length read here
        // is a power of two, `masked` is below it, and the pointer read from
        // the same `self.inner` addresses that live buffer.
        unsafe { slots.as_ptr().cast::<Cell<T>>().add(masked) }
    }

    /// Copy the row at the masked index.
    #[inline(always)]
    pub fn copy_at(&self, index: usize) -> T {
        // SAFETY: `row` addresses an initialized row of the live buffer; no
        // user code runs before the copy ends, and rows are only ever
        // accessed through `Cell`, so the shared borrow conflicts with none.
        unsafe { (*self.row(index)).get() }
    }

    /// Store `value` into the row at the masked index.
    #[inline(always)]
    pub fn set_at(&self, index: usize, value: T) {
        // SAFETY: as `copy_at`; the store goes through `Cell`, and a growth
        // scan that reads the buffer as `&[T]` runs no user code that could
        // reach this window.
        unsafe { (*self.row(index)).set(value) }
    }
}

impl<T: SlotOccupancy, const HAS_EMPTY: bool> PowerOfTwoZeroedSlots<T, HAS_EMPTY> {
    /// Reallocate to `new_count` (must be a non-zero power of two), probe-insert
    /// every occupied row into the private new buffer using `initial_index`,
    /// swap it in, and return the count of rehashed rows.
    ///
    /// Empty slots inspect only their tag word without copying `T` or reloading
    /// `self`; the private destination buffer is written as `&mut [T]` with a
    /// single power-of-two mask.
    ///
    /// `initial_index` may re-enter `self` and grow it; the scan then goes on
    /// over the rows of the buffer `self` holds after the call.
    #[inline(never)]
    pub fn grow_rehash(
        &self,
        new_count: usize,
        initial_index: impl FnMut(&T) -> usize,
    ) -> Result<u32, BadAlloc> {
        let next = Self::new_power_of_two(new_count)?;
        // SAFETY: `next` is a freshly allocated, zero-initialized, private
        // buffer of `new_count` valid `T` values (`T: ZeroBytes`), exclusively
        // owned by this stack frame until the swap below.
        let dst = unsafe {
            slice::from_raw_parts_mut(next.inner.raw.pointer.get().cast::<T>(), new_count)
        };
        let count = self.rehash_occupied_into(dst, initial_index);
        // SAFETY: `dst` borrow of `next` has ended; no borrow of `self` is live.
        unsafe { self.inner.swap(&next.inner) };
        Ok(count)
    }

    /// Probe-insert every occupied row of the buffer `self` holds into the
    /// private power-of-two buffer `dst`, and return how many rows moved.
    ///
    /// `initial_index` may re-enter `self` and grow it, so the scan reads the
    /// buffer and its length afresh after every call and goes on over the rows
    /// of the buffer `self` then holds. `dst` comes in as a `&mut` parameter
    /// so the optimizer knows that its stores leave `self` alone: when the
    /// inlined `initial_index` stores nothing, the re-reads fold into one
    /// read before the loop. Not inlined, so that the parameter keeps that
    /// guarantee.
    ///
    /// While the length stays at most `dst.len()`, every probe finds an empty
    /// slot: a row found at scan position `p` follows at most `p` moved rows,
    /// and `p < len <= dst.len()` (a same-length replacement keeps that
    /// bound, since the position only advances). A rebuild to fewer slots,
    /// or a re-entrant change of the length, continues in
    /// [`Self::rehash_rows_checked`], which panics instead of probing a full
    /// `dst` forever.
    #[inline(never)]
    fn rehash_occupied_into(&self, dst: &mut [T], initial_index: impl FnMut(&T) -> usize) -> u32 {
        if self.inner.len() > dst.len() {
            return self.rehash_rows_checked(dst, initial_index, 0, 0);
        }
        self.rehash_rows::<false>(dst, initial_index, 0, 0)
    }

    /// [`Self::rehash_rows`] with a full-destination check before each probe.
    #[cold]
    #[inline(never)]
    fn rehash_rows_checked(
        &self,
        dst: &mut [T],
        initial_index: impl FnMut(&T) -> usize,
        scanned: usize,
        count: u32,
    ) -> u32 {
        self.rehash_rows::<true>(dst, initial_index, scanned, count)
    }

    /// The scan of [`Self::rehash_occupied_into`] from scan position
    /// `scanned` with `count` rows already moved. Unless `CHECKED`, the
    /// caller guarantees `count <= scanned` and `self.inner.len() <=
    /// dst.len()`, and a length change hands the rest of the scan to
    /// [`Self::rehash_rows_checked`].
    #[inline(always)]
    fn rehash_rows<const CHECKED: bool>(
        &self,
        dst: &mut [T],
        mut initial_index: impl FnMut(&T) -> usize,
        scanned: usize,
        mut count: u32,
    ) -> u32 {
        let mask = dst.len().wrapping_sub(1);
        let mut rows = self.inner.as_ptr().cast::<Cell<T>>();
        let mut len = self.inner.len();
        let start = scanned.min(len);
        // SAFETY: `rows..rows + len` is the live buffer `self.inner` holds,
        // and `start <= len`.
        let (mut next, mut end) = unsafe { (rows.add(start), rows.add(len)) };
        loop {
            let row = loop {
                if next == end {
                    return count;
                }
                let slot = next;
                // SAFETY: `slot < end` points to an initialized row of the
                // buffer `self.inner` has held since `rows` and `len` were read.
                let occupied = unsafe { T::ptr_is_occupied(slot.cast::<T>()) };
                // SAFETY: `slot < end`, so one past it is at most `end`.
                next = unsafe { next.add(1) };
                if occupied {
                    // SAFETY: as above; the copy ends before `initial_index` runs.
                    break unsafe { (*slot).get() };
                }
            };
            // SAFETY: `rows <= next <= end` lie in (or one past) the buffer,
            // still live: no user code has run since they were derived.
            let scanned = unsafe { next.offset_from(rows) } as usize;
            let mut idx = initial_index(&row) & mask;
            if CHECKED && count as usize >= dst.len() {
                growth_destination_full();
            }
            loop {
                // SAFETY: `dst.len()` is a power of two, so `idx <= mask < dst.len()`.
                let target = unsafe { dst.get_unchecked_mut(idx) };
                if !target.is_occupied() {
                    *target = row;
                    break;
                }
                idx = idx.wrapping_add(1) & mask;
            }
            count = count.wrapping_add(1);
            // Read `self.inner` afresh: `initial_index` may have re-entered
            // `self` and grown it, freeing the buffer at `rows`.
            let now = self.inner.len();
            if !CHECKED && now != len {
                return self.rehash_rows_checked(dst, initial_index, scanned, count);
            }
            len = now;
            rows = self.inner.as_ptr().cast::<Cell<T>>();
            // Unless `CHECKED`, `len` is unchanged and `scanned <= len` already.
            let scanned = if CHECKED { scanned.min(len) } else { scanned };
            // SAFETY: `scanned <= len`, the length of the buffer at `rows`.
            (next, end) = unsafe { (rows.add(scanned), rows.add(len)) };
        }
    }
}

#[cold]
#[inline(never)]
fn growth_destination_full() -> ! {
    panic!(
        "slot table growth: the destination is full (a rebuild to fewer slots, or re-entrant insertions)"
    );
}

/// Stateless hash function for [`PureSlotOccupancy`] rows. `initial_index`
/// takes no receiver and is statically inlined with zero indirect call
/// overhead. It is still user code, which can reach a table through a
/// `thread_local!`; a growth that calls it reads the table afresh after each
/// call.
pub trait PureSlotHash<T: PureSlotOccupancy> {
    fn initial_index(row: &T) -> usize;
}

/// Stateless hash function for non-zero `u64` keys in [`MonotonicKeyedEntries`].
pub trait KeyHash64 {
    fn hash_key(key: u64) -> usize;
}

struct KeySlotHash<H: KeyHash64>(PhantomData<H>);

impl<H: KeyHash64> PureSlotHash<PairSlot<u64, u32>> for KeySlotHash<H> {
    #[inline(always)]
    fn initial_index(row: &PairSlot<u64, u32>) -> usize {
        H::hash_key(row.first)
    }
}

impl<T: PureSlotOccupancy, const HAS_EMPTY: bool> PowerOfTwoZeroedSlots<T, HAS_EMPTY> {
    /// Reallocate to `new_count` and rehash occupied rows with a stateless
    /// [`PureSlotHash`], which inlines directly into the loop.
    ///
    /// `H::initial_index` may still reach `self` (through a `thread_local!`)
    /// and grow it; the scan then goes on over the rows of the buffer `self`
    /// holds after the call.
    #[inline(never)]
    pub fn grow_rehash_pure<H: PureSlotHash<T>>(&self, new_count: usize) -> Result<u32, BadAlloc> {
        let next = Self::new_power_of_two(new_count)?;
        // SAFETY: `next` is a freshly allocated, private, zero-initialized
        // buffer of `new_count` valid `T` values.
        let dst = unsafe {
            slice::from_raw_parts_mut(next.inner.raw.pointer.get().cast::<T>(), new_count)
        };
        let count = self.rehash_occupied_into(dst, H::initial_index);
        // SAFETY: the `dst` borrow has ended; no borrow of `self` is live.
        unsafe { self.inner.swap(&next.inner) };
        Ok(count)
    }
}

impl<B: ZeroBytes, const HAS_EMPTY: bool> PowerOfTwoZeroedSlots<PairSlot<u32, B>, HAS_EMPTY>
where
    PairSlot<u32, B>: SlotOccupancy,
{
    /// Reallocate to `new_count` and rehash occupied rows solely by their
    /// stored `u32` hash (`row.first as usize`). Executes no user callback, so
    /// `self` cannot be re-entered regardless of `B` (including `Option<&'g T>`).
    /// A rebuild to fewer slots than the table has panics if the occupied rows
    /// do not fit, instead of probing a full buffer forever.
    #[inline(never)]
    pub fn grow_rehash_by_first(&self, new_count: usize) -> Result<u32, BadAlloc> {
        let next = Self::new_power_of_two(new_count)?;
        let old_len = self.inner.len();
        let old_ptr = self.inner.as_ptr().cast::<PairSlot<u32, B>>();
        let count = {
            // SAFETY: `next` is a freshly allocated, private, zero-initialized
            // buffer of `new_count` valid `PairSlot<u32, B>` values.
            let dst = unsafe {
                slice::from_raw_parts_mut(
                    next.inner.raw.pointer.get().cast::<PairSlot<u32, B>>(),
                    new_count,
                )
            };
            // SAFETY: `old_ptr` points to `old_len` initialized rows in
            // `self.inner` (or, for an empty default table, is dangling,
            // aligned for the row type, with `old_len == 0`); no user callback
            // runs during this scan, so `self` cannot be mutated or re-entered.
            let src = unsafe { slice::from_raw_parts(old_ptr, old_len) };
            if old_len <= new_count {
                Self::rehash_by_first_into::<false>(src, dst)
            } else {
                Self::rehash_by_first_into::<true>(src, dst)
            }
        };
        // SAFETY: `src` and `dst` borrows have ended; no borrow of `self` is live.
        unsafe { self.inner.swap(&next.inner) };
        Ok(count)
    }

    /// Unless `CHECKED`, `src.len() <= dst.len()`: a row at position `p`
    /// follows at most `p < dst.len()` moved rows, so every probe finds an
    /// empty slot.
    #[inline(always)]
    fn rehash_by_first_into<const CHECKED: bool>(
        src: &[PairSlot<u32, B>],
        dst: &mut [PairSlot<u32, B>],
    ) -> u32 {
        let mask = dst.len().wrapping_sub(1);
        let mut count = 0u32;
        for row in src {
            if !row.is_occupied() {
                continue;
            }
            if CHECKED && count as usize >= dst.len() {
                growth_destination_full();
            }
            let mut idx = row.first as usize & mask;
            loop {
                // SAFETY: `dst.len()` is a power of two, so `idx <= mask < dst.len()`.
                let target = unsafe { dst.get_unchecked_mut(idx) };
                if !target.is_occupied() {
                    *target = *row;
                    break;
                }
                idx = idx.wrapping_add(1) & mask;
            }
            count = count.wrapping_add(1);
        }
        count
    }
}

/// Open-addressed `u64 -> u32` slot table paired with a monotonic `Vec<V>` of
/// `Copy` entries.
///
/// Field order (`entries` before `slots`) preserves C++ reverse-declaration
/// destruction order (entries vector drops before slots buffer). Because
/// `entries` only grows and every index written into `slots` comes from a
/// successful `entries.push`, lookups read `entries` without a runtime bounds
/// check.
///
/// A [`KeyHash64`] that mutates the table re-entrantly (through a
/// `thread_local!`) gives unspecified but memory-safe results: keys can be
/// lost from the slots (their entries stay), so lookups can miss them, and a
/// growth panics if re-entrant insertions fill its destination. Every entry
/// index a lookup returns still names a pushed entry.
pub struct MonotonicKeyedEntries<V: Copy> {
    entries: crate::storage_slot::StorageSlot<Vec<V>>,
    slots: PowerOfTwoZeroedSlots<PairSlot<u64, u32>, false>,
}

/// Verified handle to an existing entry inside a specific
/// [`MonotonicKeyedEntries`] instance. Because `MonotonicKeyedEntries` only
/// grows its backing `Vec<V>`, `index < entries.len()` holds for the entire
/// lifetime `'a` even across reallocations, allowing check-free reads and writes
/// that are tied to their owning table instance.
pub struct EntryRef<'a, V: Copy> {
    table: &'a MonotonicKeyedEntries<V>,
    index: u32,
}

impl<V: Copy> Clone for EntryRef<'_, V> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<V: Copy> Copy for EntryRef<'_, V> {}

impl<'a, V: Copy> EntryRef<'a, V> {
    #[inline(always)]
    pub fn index(self) -> u32 {
        self.index
    }

    #[inline(always)]
    pub fn get(self) -> V {
        // SAFETY: `EntryRef` is constructed exclusively by `self.table` with an
        // index minted by `self.table.entries.push`, and `self.table.entries`
        // never shrinks. Re-reading `entries.raw()` handles intervening growth.
        unsafe {
            let vec = &*self.table.entries.raw();
            debug_assert!((self.index as usize) < vec.len());
            *vec.as_ptr().add(self.index as usize)
        }
    }

    #[inline(always)]
    pub fn set(self, value: V) {
        // SAFETY: as `get`; no other reference into `entries` is live during
        // this leaf write of a `Copy` value.
        unsafe {
            let vec = &mut *self.table.entries.raw();
            debug_assert!((self.index as usize) < vec.len());
            *vec.as_mut_ptr().add(self.index as usize) = value;
        }
    }
}

impl<V: Copy> MonotonicKeyedEntries<V> {
    /// Allocate an empty entry vector and a power-of-two `calloc` slot table.
    #[inline]
    pub fn new(initial_slots: usize) -> Result<Self, BadAlloc> {
        let slots = PowerOfTwoZeroedSlots::new_power_of_two(initial_slots)?;
        Ok(Self {
            entries: crate::storage_slot::StorageSlot::new(Vec::new()),
            slots,
        })
    }

    #[inline(always)]
    pub fn slots_len(&self) -> usize {
        self.slots.len()
    }

    #[inline(always)]
    pub fn entries_len(&self) -> usize {
        self.entries.len()
    }

    #[inline]
    pub fn reserve_entries(&self, count: usize) -> Result<(), BadAlloc> {
        self.entries.reserve_move(count)
    }

    /// Double the slot table capacity, rehashing occupied keys via `H`.
    #[inline(never)]
    pub fn grow<H: KeyHash64>(&self) -> Result<(), BadAlloc> {
        let new_len = self.slots.len().wrapping_mul(2);
        self.slots.grow_rehash_pure::<KeySlotHash<H>>(new_len)?;
        Ok(())
    }

    /// Look up `key` (must be non-zero) and return its entry index, if present.
    ///
    /// The user's hash runs before the probe reads the table's mask.
    #[inline(always)]
    pub fn find_index<H: KeyHash64>(&self, key: u64) -> Option<u32> {
        debug_assert!(key != 0);
        let hash = H::hash_key(key);
        let slots = self.slots.probe_window();
        let mask = self.slots.mask();
        let mut index = hash & mask;
        loop {
            let slot = slots.copy_at(index);
            if slot.first == 0 {
                return None;
            }
            if slot.first == key {
                return Some(slot.second);
            }
            index = index.wrapping_add(1) & mask;
        }
    }

    /// Look up `key` (must be non-zero) and return `(entry_index, entry)` with
    /// zero runtime bounds check on the monotonic entry storage.
    #[inline(always)]
    pub fn find_entry<H: KeyHash64>(&self, key: u64) -> Option<(u32, V)> {
        let entry_index = self.find_index::<H>(key)?;
        // SAFETY: `entry_index` came from `self.slots`, which only ever stores
        // indices minted by `self.entries.push` on this same monotonic instance
        // (and `self.entries` never shrinks). No mutable borrow of `self.entries`
        // is live, and the `Copy` read ends immediately.
        let value = unsafe {
            let vec = &*self.entries.raw();
            debug_assert!((entry_index as usize) < vec.len());
            *vec.as_ptr().add(entry_index as usize)
        };
        Some((entry_index, value))
    }

    /// Look up `key` (must be non-zero) and return its copied `V` with zero
    /// runtime bounds check.
    #[inline(always)]
    pub fn find<H: KeyHash64>(&self, key: u64) -> Option<V> {
        self.find_entry::<H>(key).map(|(_, v)| v)
    }

    /// Look up `key` (must be non-zero), growing the slot table when load
    /// exceeds 50% and inserting `default` into `entries` on miss. Returns
    /// `(entry_index, inserted)`.
    ///
    /// The user's hash runs after the growth check and before the probe
    /// reads the table's mask.
    #[inline]
    pub fn get_or_insert<H: KeyHash64>(
        &self,
        key: u64,
        count_before: u32,
        default: V,
    ) -> Result<(u32, bool), BadAlloc> {
        debug_assert!(key != 0);
        if count_before.wrapping_add(1).wrapping_mul(2) as usize > self.slots.len() {
            self.grow::<H>()?;
        }
        let hash = H::hash_key(key);
        let mask = self.slots.mask();
        let mut index = hash & mask;
        {
            let slots = self.slots.probe_window();
            loop {
                let stored = slots.copy_at(index);
                if stored.first == 0 {
                    break;
                }
                if stored.first == key {
                    return Ok((stored.second, false));
                }
                index = index.wrapping_add(1) & mask;
            }
        }
        let entry_index = self.entries.len() as u32;
        self.entries.push(default)?;
        self.slots
            .probe_window()
            .set_at(index, PairSlot::new(key, entry_index));
        Ok((entry_index, true))
    }

    /// Look up `key` (must be non-zero), growing the slot table when load
    /// exceeds 50% and inserting `default` into `entries` on miss. Returns
    /// `(entry_ref, inserted)` with check-free entry access bound to `self`.
    #[inline]
    pub fn get_or_insert_ref<H: KeyHash64>(
        &self,
        key: u64,
        count_before: u32,
        default: V,
    ) -> Result<(EntryRef<'_, V>, bool), BadAlloc> {
        let (index, inserted) = self.get_or_insert::<H>(key, count_before, default)?;
        Ok((EntryRef { table: self, index }, inserted))
    }

    /// Look up `key` (must be non-zero) and return a verified [`EntryRef`]
    /// bound to `self`, if present.
    #[inline(always)]
    pub fn find_ref<H: KeyHash64>(&self, key: u64) -> Option<EntryRef<'_, V>> {
        let index = self.find_index::<H>(key)?;
        Some(EntryRef { table: self, index })
    }

    #[inline(always)]
    pub fn at(&self, index: u32) -> V {
        self.entries.at(index as usize)
    }

    #[inline(always)]
    pub fn set_at(&self, index: u32, value: V) {
        self.entries.set_at(index as usize, value);
    }
}

#[cfg(test)]
mod power_of_two_tests {
    use super::{
        KeyHash64, MonotonicKeyedEntries, PairSlot, PowerOfTwoZeroedSlots, PureSlotHash, QuadSlot,
        TripleSlot,
    };

    struct IdentityFirst;
    impl PureSlotHash<PairSlot<u64, u32>> for IdentityFirst {
        #[inline(always)]
        fn initial_index(row: &PairSlot<u64, u32>) -> usize {
            row.first as usize
        }
    }

    struct MixTest;
    impl KeyHash64 for MixTest {
        #[inline(always)]
        fn hash_key(k: u64) -> usize {
            k.wrapping_mul(0x9E37_79B9_7F4A_7C15) as usize
        }
    }

    #[test]
    fn probe_and_grow_pass_miri() {
        let table =
            PowerOfTwoZeroedSlots::<PairSlot<u64, u32>, false>::new_power_of_two(4).unwrap();
        {
            let w = table.probe_window();
            w.set_at(1, PairSlot::new(42, 7));
            w.set_at(3, PairSlot::new(99, 11));
        }
        let moved = table.grow_rehash_pure::<IdentityFirst>(8).unwrap();
        assert_eq!(moved, 2);
        assert_eq!(table.len(), 8);
        assert_eq!(table.probe_window().copy_at(42).second, 7);
        assert_eq!(table.probe_window().copy_at(99).second, 11);

        let ref_a = 101u64;
        let ref_b = 202u64;
        let ref_table =
            PowerOfTwoZeroedSlots::<PairSlot<u32, Option<&u64>>, false>::new_power_of_two(4)
                .unwrap();
        {
            let w = ref_table.probe_window();
            w.set_at(0, PairSlot::new(5, Some(&ref_a)));
            w.set_at(2, PairSlot::new(13, Some(&ref_b)));
        }
        assert_eq!(ref_table.grow_rehash_by_first(8).unwrap(), 2);
        assert_eq!(ref_table.probe_window().copy_at(5).second, Some(&101u64));
        assert_eq!(ref_table.probe_window().copy_at(6).second, Some(&202u64));

        let mut arena_storage = super::super::arena_h::MonotonicArenaStorage::new();
        let arena = arena_storage.monotonic();
        let node_a = arena.alloc_node(303u64).unwrap();
        let node_b = arena.alloc_node(404u64).unwrap();
        let node_table = PowerOfTwoZeroedSlots::<
            PairSlot<u32, Option<super::super::arena_h::ArenaNode<'_, u64>>>,
            false,
        >::new_power_of_two(4)
        .unwrap();
        {
            let w = node_table.probe_window();
            w.set_at(0, PairSlot::new(5, Some(node_a)));
            w.set_at(2, PairSlot::new(13, Some(node_b)));
        }
        assert_eq!(node_table.grow_rehash_by_first(8).unwrap(), 2);
        assert!(node_table.probe_window().copy_at(5).second == Some(node_a));
        assert!(node_table.probe_window().copy_at(6).second == Some(node_b));
        assert_eq!(
            *node_table
                .probe_window()
                .copy_at(5)
                .second
                .unwrap()
                .as_ref(),
            303u64
        );
        assert_eq!(
            *node_table
                .probe_window()
                .copy_at(6)
                .second
                .unwrap()
                .as_ref(),
            404u64
        );
        assert_eq!(
            node_table
                .grow_rehash(16, |row| row.first as usize)
                .unwrap(),
            2
        );
        assert!(node_table.probe_window().copy_at(5).second == Some(node_a));
        assert!(node_table.probe_window().copy_at(13).second == Some(node_b));

        let tag_a = 10u32;
        let tag_b = 20u32;
        let quads =
            PowerOfTwoZeroedSlots::<QuadSlot<Option<&u32>, u32, u32, u64>, false>::new_power_of_two(
                4,
            )
            .unwrap();
        {
            let w = quads.probe_window();
            w.set_at(0, QuadSlot::new(Some(&tag_a), 1, 2, 100));
            w.set_at(2, QuadSlot::new(Some(&tag_b), 3, 4, 200));
        }
        let qmoved = quads.grow_rehash(8, |row| row.second as usize).unwrap();
        assert_eq!(qmoved, 2);
        assert_eq!(quads.probe_window().copy_at(1).fourth, 100);
        assert_eq!(quads.probe_window().copy_at(3).fourth, 200);

        let entries = MonotonicKeyedEntries::<[u64; 2]>::new(4).unwrap();
        let mut count = 0u32;
        for i in 1..=12u64 {
            let (idx, inserted) = entries
                .get_or_insert::<MixTest>(i * 17, count, [i, i * 3])
                .unwrap();
            assert!(inserted);
            assert_eq!(idx, count);
            count += 1;
        }
        for i in 1..=12u64 {
            assert_eq!(entries.find::<MixTest>(i * 17), Some([i, i * 3]));
            let (idx, val) = entries.find_entry::<MixTest>(i * 17).unwrap();
            assert_eq!(val, [i, i * 3]);
            let handle = entries.find_ref::<MixTest>(i * 17).unwrap();
            assert_eq!(handle.index(), idx);
            assert_eq!(handle.get(), [i, i * 3]);
            handle.set([i, i * 5]);
            assert_eq!(entries.find::<MixTest>(i * 17), Some([i, i * 5]));
        }
        let first_ref = entries.find_ref::<MixTest>(17).unwrap();
        for i in 13..=40u64 {
            let (eref, inserted) = entries
                .get_or_insert_ref::<MixTest>(i * 17, count, [i, i * 7])
                .unwrap();
            assert!(inserted);
            assert_eq!(eref.get(), [i, i * 7]);
            count += 1;
        }
        assert_eq!(first_ref.get(), [1, 5]);
        first_ref.set([1, 99]);
        assert_eq!(entries.find::<MixTest>(17), Some([1, 99]));
        assert_eq!(entries.find::<MixTest>(9999), None);

        let opt = PowerOfTwoZeroedSlots::<TripleSlot<u64, u32, u32>, true>::default();
        assert!(opt.try_probe_window().is_none());
        opt.grow_double(4, |_, _| {}).unwrap();
        let w = opt.try_probe_window().unwrap();
        w.set_at(5, TripleSlot::new(1, 2, 3));
        assert_eq!(w.copy_at(1).third, 3);
    }

    type Row = PairSlot<u64, u32>;

    struct IdentityKey;
    impl KeyHash64 for IdentityKey {
        fn hash_key(k: u64) -> usize {
            k as usize
        }
    }

    thread_local! {
        static ROWS: PowerOfTwoZeroedSlots<Row, false> =
            PowerOfTwoZeroedSlots::new_power_of_two(4).unwrap();
        static KEYED: MonotonicKeyedEntries<u64> = MonotonicKeyedEntries::new(4).unwrap();
        static REENTER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    fn reenter_once() -> bool {
        REENTER.with(|r| r.replace(false))
    }

    /// A receiver-free hash that still reaches `ROWS` and grows it once.
    struct GrowsRows;
    impl PureSlotHash<Row> for GrowsRows {
        fn initial_index(row: &Row) -> usize {
            if reenter_once() {
                ROWS.with(|t| t.grow_rehash_pure::<IdentityFirst>(16).unwrap());
            }
            row.first as usize
        }
    }

    /// A receiver-free hash that reaches `ROWS` and rebuilds it smaller, once.
    struct ShrinksRows;
    impl PureSlotHash<Row> for ShrinksRows {
        fn initial_index(row: &Row) -> usize {
            if reenter_once() {
                ROWS.with(|t| t.grow_rehash_pure::<IdentityFirst>(2).unwrap());
            }
            row.first as usize
        }
    }

    /// A receiver-free hash that reaches `ROWS`, grows it to 16 slots and
    /// fills 12 more of them, once: more rows than an 8-slot destination holds.
    struct FillsRows;
    impl PureSlotHash<Row> for FillsRows {
        fn initial_index(row: &Row) -> usize {
            if reenter_once() {
                ROWS.with(|t| {
                    t.grow_rehash_pure::<IdentityFirst>(16).unwrap();
                    for k in 3..15 {
                        t.probe_window().set_at(k, PairSlot::new(k as u64, 0));
                    }
                });
            }
            row.first as usize
        }
    }

    /// A receiver-free key hash that still reaches `KEYED` and grows it once.
    struct GrowsKeyed;
    impl KeyHash64 for GrowsKeyed {
        fn hash_key(k: u64) -> usize {
            if reenter_once() {
                KEYED.with(|t| t.grow::<IdentityKey>().unwrap());
            }
            k as usize
        }
    }

    #[test]
    fn a_window_reads_the_buffer_a_growth_installed() {
        // Z01: a growth through `&self` while a window is live frees the
        // buffer the window was made on; the window reads the new one.
        let table = PowerOfTwoZeroedSlots::<u64, false>::new_power_of_two(4).unwrap();
        let window = table.probe_window();
        window.set_at(1, 0x11);
        window.set_at(2, 0x6);
        table
            .grow_to(8, |row, next| next.cell_at(row as usize).set(row))
            .unwrap();
        assert_eq!(table.len(), 8);
        assert_eq!(window.copy_at(0x11), 0x11);
        assert_eq!(window.copy_at(6), 6);
        assert_eq!(window.copy_at(2), 0);
        window.set_at(15, 0xdead);
        assert_eq!(table.probe_window().copy_at(7), 0xdead);
        let opt = PowerOfTwoZeroedSlots::<u64, true>::default();
        opt.grow_double(2, |_, _| {}).unwrap();
        let w = opt.try_probe_window().unwrap();
        opt.grow_double(2, |_, _| {}).unwrap();
        w.set_at(3, 9);
        assert_eq!(opt.try_probe_window().unwrap().copy_at(7), 9);
    }

    #[test]
    fn grow_to_scans_the_buffer_a_reentrant_regrow_left() {
        // Z02: `rehash` regrows the same table up and back down, which can
        // hand the outer scan's old address back to a new buffer. The scan
        // reads the buffer and its length afresh for every row.
        let table = PowerOfTwoZeroedSlots::<u64, false>::new_power_of_two(4).unwrap();
        for i in 0..4 {
            table.probe_window().set_at(i, 0x100 + i as u64);
        }
        let mut rows = Vec::new();
        table
            .grow_to(8, |row, next| {
                rows.push(row);
                if row != 0 {
                    next.cell_at(row as usize).set(row);
                }
                if rows.len() == 1 {
                    for _ in 0..3 {
                        table.grow_to(8, |_, _| {}).unwrap();
                        table.grow_to(4, |_, _| {}).unwrap();
                    }
                }
            })
            .unwrap();
        // The first row came from the original buffer; the other three from
        // the zeroed buffer the re-entrant growth left.
        assert_eq!(rows, [0x100, 0, 0, 0]);
        assert_eq!(table.len(), 8);
        assert_eq!(table.probe_window().copy_at(0x100), 0x100);
    }

    #[test]
    fn grow_rehash_pure_scans_the_buffer_a_reentrant_hash_left() {
        // Z03: a receiver-free hash reaches the table through a thread local
        // and grows it during the outer scan, freeing the buffer it scans.
        ROWS.with(|t| {
            for i in 0..3 {
                t.probe_window()
                    .set_at(i, PairSlot::new(i as u64 + 1, i as u32));
            }
            REENTER.with(|r| r.set(true));
            // The inner growth moves keys 1..=3 to slots 1..=3 of a 16-slot
            // buffer; the outer scan rehashes key 1 from the old buffer and
            // then keys 1..=3 again from the new one.
            assert_eq!(t.grow_rehash_pure::<GrowsRows>(8).unwrap(), 4);
            assert_eq!(t.len(), 8);
            let w = t.probe_window();
            let keys: Vec<u64> = (0..8).map(|i| w.copy_at(i).first).collect();
            assert_eq!(keys, [0, 1, 1, 2, 3, 0, 0, 0]);
        });
    }

    #[test]
    fn grow_rehash_pure_stops_at_the_end_of_a_buffer_a_reentrant_hash_shrank() {
        // The hash rebuilds the table with 2 slots while the outer scan has
        // passed 3 rows of the old 4: the scan position is clamped to the new
        // length and the scan ends without reading past the 2-slot buffer.
        ROWS.with(|t| {
            t.probe_window().set_at(2, PairSlot::new(5, 50));
            t.probe_window().set_at(3, PairSlot::new(6, 60));
            REENTER.with(|r| r.set(true));
            assert_eq!(t.grow_rehash_pure::<ShrinksRows>(8).unwrap(), 1);
            assert_eq!(t.len(), 8);
            let w = t.probe_window();
            let keys: Vec<u64> = (0..8).map(|i| w.copy_at(i).first).collect();
            assert_eq!(keys, [0, 0, 0, 0, 0, 5, 0, 0]);
        });
    }

    #[test]
    #[should_panic(expected = "the destination is full")]
    fn grow_rehash_pure_panics_when_reentrant_rows_overfill_the_destination() {
        // A re-entrant hash grows the table past the outer destination and
        // fills it: the scan goes on in its checked form and panics rather
        // than probe a full destination forever.
        ROWS.with(|t| {
            t.probe_window().set_at(1, PairSlot::new(1, 0));
            t.probe_window().set_at(2, PairSlot::new(2, 0));
            REENTER.with(|r| r.set(true));
            let _ = t.grow_rehash_pure::<FillsRows>(8);
        });
    }

    #[test]
    #[should_panic(expected = "the destination is full")]
    fn rebuild_to_fewer_slots_than_rows_panics() {
        let t = PowerOfTwoZeroedSlots::<Row, false>::new_power_of_two(8).unwrap();
        for k in 1..4 {
            t.probe_window().set_at(k, PairSlot::new(k as u64, 0));
        }
        let _ = t.grow_rehash_pure::<IdentityFirst>(2);
    }

    #[test]
    #[should_panic(expected = "the destination is full")]
    fn rebuild_by_first_to_fewer_slots_than_rows_panics() {
        static ROW: u64 = 1;
        let t =
            PowerOfTwoZeroedSlots::<PairSlot<u32, *const u64>, false>::new_power_of_two(8).unwrap();
        for k in 1..4 {
            t.probe_window().set_at(k, PairSlot::new(k as u32, &ROW));
        }
        let _ = t.grow_rehash_by_first(2);
    }

    #[test]
    fn rebuilds_to_fewer_slots_that_fit_still_move_every_row() {
        static ROW: u64 = 1;
        let t =
            PowerOfTwoZeroedSlots::<PairSlot<u32, *const u64>, false>::new_power_of_two(8).unwrap();
        t.probe_window().set_at(5, PairSlot::new(5, &ROW));
        t.probe_window().set_at(6, PairSlot::new(6, &ROW));
        assert_eq!(t.grow_rehash_by_first(2).unwrap(), 2);
        let u = PowerOfTwoZeroedSlots::<Row, false>::new_power_of_two(8).unwrap();
        u.probe_window().set_at(5, PairSlot::new(5, 50));
        u.probe_window().set_at(6, PairSlot::new(6, 60));
        assert_eq!(u.grow_rehash_pure::<IdentityFirst>(2).unwrap(), 2);
        let w = u.probe_window();
        assert_eq!((w.copy_at(0).first, w.copy_at(1).first), (6, 5));
    }

    #[test]
    fn keyed_entries_hash_before_reading_the_table() {
        // Z04: the user's key hash grows the table. `find` builds its window
        // after the hash, and `get_or_insert` reads the mask after it, so the
        // new key lands where the grown table's probe looks for it.
        KEYED.with(|t| {
            t.get_or_insert::<IdentityKey>(1, 0, 0xaaaa).unwrap();
            REENTER.with(|r| r.set(true));
            assert_eq!(t.find::<GrowsKeyed>(1), Some(0xaaaa));
            assert_eq!(t.slots_len(), 8);
            REENTER.with(|r| r.set(true));
            let (index, inserted) = t.get_or_insert::<GrowsKeyed>(13, 1, 0xbbbb).unwrap();
            assert!(inserted);
            assert_eq!(index, 1);
            assert_eq!(t.slots_len(), 16);
            assert_eq!(t.find::<IdentityKey>(13), Some(0xbbbb));
            assert_eq!(t.find::<IdentityKey>(1), Some(0xaaaa));
        });
    }
}

#[cfg(test)]
mod default_state_tests {
    use super::{PairSlot, PowerOfTwoZeroedSlots, ZeroedSlots};

    #[derive(Clone, Copy)]
    #[repr(align(64))]
    struct Wide(#[allow(dead_code)] u8);

    #[test]
    fn default_tables_lend_aligned_empty_rows() {
        // H4b-F1: the default empty state's pointer is aligned for the row
        // type, so the zero-length row slices formed from it are valid.
        let words: ZeroedSlots<u64, true> = ZeroedSlots::default();
        assert_eq!(words.copied_rows().count(), 0);
        assert!(words.as_ptr().is_aligned());
        let wide: ZeroedSlots<Wide, true> = ZeroedSlots::default();
        assert_eq!(wide.copied_rows().len(), 0);
        assert!(wide.as_ptr().is_aligned());
        let pairs: PowerOfTwoZeroedSlots<PairSlot<u32, *const u64>, true> =
            PowerOfTwoZeroedSlots::default();
        assert!(pairs.try_probe_window().is_none());
        assert_eq!(pairs.grow_rehash_by_first(4).unwrap(), 0);
        assert_eq!(pairs.len(), 4);
        let window = pairs.try_probe_window().unwrap();
        static ROW: u64 = 7;
        window.set_at(6, PairSlot::new(6, &ROW));
        assert_eq!(pairs.grow_rehash_by_first(8).unwrap(), 1);
        assert_eq!(pairs.try_probe_window().unwrap().copy_at(6).first, 6);
    }
}
