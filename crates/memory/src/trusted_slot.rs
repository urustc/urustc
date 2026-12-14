// SPDX-License-Identifier: Apache-2.0
//! Copy-only member access with a holder-specific write contract.

use super::storage_slot::StorageSlot;

/// An immutable copyable record whose caller establishes a holder-specific
/// validity invariant before it can enter a trusted container. Reading this
/// wrapper copies the original value and does not lend any of its targets.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct TrustedValue<T: Copy>(T);

impl<T: Copy> TrustedValue<T> {
    /// # Safety
    /// value meets the invariant its intended container requires, for as
    /// long as every published copy can be observed there.
    #[inline(always)]
    pub unsafe fn new(value: T) -> Self {
        Self(value)
    }

    #[inline(always)]
    pub fn get(self) -> T {
        self.0
    }
}

/// A member of a re-entered record whose value the record's safe methods
/// trust without a check: an address they dereference or a callback they
/// call. Reading it is safe; storing is unsafe, so that trust rests on the
/// writers' contracts (with a safe Slot::set, any safe caller could plant a
/// dangling address or a stale callback context). The field is private, and
/// the type hands out no `&mut` to its contents.
///
/// Safe clients can move an entire holder through an exclusive reference.
/// A holder whose readers rely on a value must keep such access private and
/// exclude whole-slot exchange as well as writes that bypass set.
#[repr(transparent)]
pub struct TrustedSlot<T>(StorageSlot<T>);

impl<T> TrustedSlot<T> {
    /// # Safety
    /// value satisfies the invariant the record's readers rely on (as the
    /// record documents) for as long as it stays stored.
    #[inline(always)]
    pub const unsafe fn new(value: T) -> Self {
        Self(StorageSlot::new(value))
    }

    /// The contents' address, as StorageSlot::raw: a dereference is unsafe, and
    /// a write through it carries set's contract.
    #[inline(always)]
    pub const fn raw(&self) -> *mut T {
        self.0.raw()
    }
}

impl<T: Copy> TrustedSlot<T> {
    /// The value (StorageSlot::get).
    #[inline(always)]
    pub fn get(&self) -> T {
        self.0.get()
    }

    /// Stores value (StorageSlot::set).
    ///
    /// # Safety
    /// value satisfies the invariant the record's readers rely on (as the
    /// record documents) for as long as it stays stored.
    #[inline(always)]
    pub unsafe fn set(&self, value: T) {
        self.0.set(value)
    }
}

/// Stack-linked LIFO chain of `Copy` frames (1 word = 8 bytes).
///
/// Frames live strictly on the stack of [`Self::with_frame`] and unlink in
/// reverse order via a non-escaping RAII guard, making `mem::forget` leaks and
/// dangling frame links impossible in safe code.
#[repr(transparent)]
pub struct ScopedChain<T: Copy>(std::cell::Cell<*const ScopedChainFrame<T>>);

struct ScopedChainFrame<T: Copy> {
    previous: *const Self,
    value: T,
}

impl<T: Copy> ScopedChain<T> {
    #[inline(always)]
    pub const fn new() -> Self {
        Self(std::cell::Cell::new(std::ptr::null()))
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.0.get().is_null()
    }

    #[inline(always)]
    pub fn top(&self) -> Option<T> {
        let head = self.0.get();
        if head.is_null() {
            None
        } else {
            // SAFETY: every non-null head was installed by an active
            // `with_frame` on this thread and remains live until that call
            // returns or unwinds.
            Some(unsafe { (*head).value })
        }
    }

    /// Push `value` onto the chain for the dynamic extent of `body`.
    #[inline(always)]
    pub fn with_frame<R>(&self, value: T, body: impl FnOnce() -> R) -> R {
        struct Unlink<'a, T: Copy> {
            head: &'a std::cell::Cell<*const ScopedChainFrame<T>>,
            previous: *const ScopedChainFrame<T>,
        }
        impl<T: Copy> Drop for Unlink<'_, T> {
            #[inline(always)]
            fn drop(&mut self) {
                self.head.set(self.previous);
            }
        }
        let previous = self.0.get();
        let frame = ScopedChainFrame { previous, value };
        let _guard = Unlink {
            head: &self.0,
            previous,
        };
        self.0.set(&raw const frame);
        body()
    }

    /// Walk frames from innermost to outermost, copying each `T` out before
    /// invoking `f`, returning the first `Some`.
    #[inline(always)]
    pub fn find_map<R>(&self, mut f: impl FnMut(T) -> Option<R>) -> Option<R> {
        let mut cursor = self.0.get();
        while !cursor.is_null() {
            // SAFETY: `cursor` points into an active `with_frame` stack frame;
            // we copy both `value` and `previous` before invoking `f`, so no
            // reference spans user code.
            let (value, previous) = unsafe { ((*cursor).value, (*cursor).previous) };
            if let Some(found) = f(value) {
                return Some(found);
            }
            cursor = previous;
        }
        None
    }

    /// Whether any active frame satisfies `pred`.
    #[inline(always)]
    pub fn any(&self, mut pred: impl FnMut(T) -> bool) -> bool {
        self.find_map(|v| pred(v).then_some(())).is_some()
    }
}

impl<T: Copy> Default for ScopedChain<T> {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

/// Stack-linked LIFO chain of frames carrying a `Copy` header `H`, a borrowed
/// slice `&[E]` living on the pushing frame's stack, and a mutable `Cell<S>`
/// slot (1 word = 8 bytes, zero heap allocation).
///
/// Mirrors C++ stack-linked contexts (e.g. `DeductionDefaultContext`) whose
/// borrowed slice lives only for the pushing call frame and whose mutable
/// cache cell may be updated after a potentially reentrant query completes.
#[repr(transparent)]
pub struct ScopedCellSliceChain<H: Copy, E: Copy, S: Copy>(
    std::cell::Cell<*const ScopedCellSliceFrame<H, E, S>>,
);

struct ScopedCellSliceFrame<H: Copy, E: Copy, S: Copy> {
    previous: *const Self,
    id: u32,
    header: H,
    slice_ptr: *const E,
    slice_len: usize,
    slot: std::cell::Cell<S>,
}

impl<H: Copy, E: Copy, S: Copy> ScopedCellSliceChain<H, E, S> {
    #[inline(always)]
    pub const fn new() -> Self {
        Self(std::cell::Cell::new(std::ptr::null()))
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.0.get().is_null()
    }

    /// Push a stack-resident frame holding `(header, slice, initial_slot)` for
    /// the dynamic extent of `body`, unlinking unconditionally on return or
    /// unwind.
    #[inline(always)]
    pub fn with_frame<R>(
        &self,
        header: H,
        slice: &[E],
        initial_slot: S,
        body: impl FnOnce() -> R,
    ) -> R {
        struct Unlink<'a, H: Copy, E: Copy, S: Copy> {
            head: &'a std::cell::Cell<*const ScopedCellSliceFrame<H, E, S>>,
            previous: *const ScopedCellSliceFrame<H, E, S>,
        }
        impl<H: Copy, E: Copy, S: Copy> Drop for Unlink<'_, H, E, S> {
            #[inline(always)]
            fn drop(&mut self) {
                self.head.set(self.previous);
            }
        }
        let previous = self.0.get();
        let id = if previous.is_null() {
            1
        } else {
            // SAFETY: `previous` is non-null and points to a live enclosing
            // `with_frame` stack frame on this thread.
            match unsafe { (*previous).id }.checked_add(1) {
                Some(id) => id,
                None => scoped_chain_depth_overflow(),
            }
        };
        let frame = ScopedCellSliceFrame {
            previous,
            id,
            header,
            slice_ptr: slice.as_ptr(),
            slice_len: slice.len(),
            slot: std::cell::Cell::new(initial_slot),
        };
        let _guard = Unlink {
            head: &self.0,
            previous,
        };
        self.0.set(&raw const frame);
        body()
    }

    /// Walk frames from innermost to outermost, invoking `f(frame_id, header,
    /// slice, slot_value)` until `f` returns `Some`. Reentrant `with_frame`,
    /// `find_map`, and `set_slot` calls inside `f` are sound because no
    /// reference to any frame record spans `f`.
    #[inline(always)]
    pub fn find_map<R>(&self, mut f: impl FnMut(u32, H, &[E], S) -> Option<R>) -> Option<R> {
        let mut cursor = self.0.get();
        while !cursor.is_null() {
            // SAFETY: `cursor` points to a live enclosing `with_frame` stack
            // frame whose borrowed `slice` remains valid and immutable for the
            // entire extent of that `with_frame` call. Every frame field is
            // copied out before calling `f`, so no reference to the frame
            // record spans `f`.
            let (id, header, slice, slot_val, previous) = unsafe {
                let frame = &*cursor;
                let slice = std::slice::from_raw_parts(frame.slice_ptr, frame.slice_len);
                (
                    frame.id,
                    frame.header,
                    slice,
                    frame.slot.get(),
                    frame.previous,
                )
            };
            if let Some(value) = f(id, header, slice, slot_val) {
                return Some(value);
            }
            cursor = previous;
        }
        None
    }

    /// Update the mutable `Cell<S>` slot of the active frame identified by
    /// `frame_id`. Returns `true` if the frame was found and updated.
    #[inline(always)]
    pub fn set_slot(&self, frame_id: u32, value: S) -> bool {
        let mut cursor = self.0.get();
        while !cursor.is_null() {
            // SAFETY: `cursor` points to a live enclosing `with_frame` stack
            // frame; `slot` is an interior-mutable `Cell<S>`.
            let frame = unsafe { &*cursor };
            if frame.id == frame_id {
                frame.slot.set(value);
                return true;
            }
            cursor = frame.previous;
        }
        false
    }

    /// Read the current `Cell<S>` slot of the active frame identified by
    /// `frame_id`.
    #[inline(always)]
    pub fn get_slot(&self, frame_id: u32) -> Option<S> {
        let mut cursor = self.0.get();
        while !cursor.is_null() {
            // SAFETY: `cursor` points to a live enclosing `with_frame` stack
            // frame; reading `Cell<S>` copies by value.
            let frame = unsafe { &*cursor };
            if frame.id == frame_id {
                return Some(frame.slot.get());
            }
            cursor = frame.previous;
        }
        None
    }
}

impl<H: Copy, E: Copy, S: Copy> Default for ScopedCellSliceChain<H, E, S> {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

const _: () = assert!(
    std::mem::size_of::<ScopedCellSliceChain<u64, u64, u64>>() == size_of::<usize>()
        && std::mem::align_of::<ScopedCellSliceChain<u64, u64, u64>>() == size_of::<usize>()
);

/// Stack-resident mutable frame slot (1 word = 8 bytes, zero heap allocation).
///
/// Mirrors C++ `T* current_` patterns (e.g. `Analyzer::body_`) where active
/// frames live on the Rust call stack inside [`Self::with_frame`] and may be
/// temporarily cleared/restored by RAII scopes. Reads (`top`) and updates
/// (`update_top`) copy `T` by value through the raw `UnsafeCell` pointer, so
/// no Rust reference into the stack slot ever spans user code.
#[repr(transparent)]
pub struct ScopedMutSlot<T: Copy>(std::cell::Cell<*mut T>);

impl<T: Copy> ScopedMutSlot<T> {
    #[inline(always)]
    pub const fn new() -> Self {
        Self(std::cell::Cell::new(std::ptr::null_mut()))
    }

    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.0.get().is_null()
    }

    #[inline(always)]
    fn active_ptr(&self) -> Option<*mut T> {
        let p = self.0.get();
        if p.is_null() {
            return None;
        }
        if p == borrowed_sentinel::<T>() {
            scoped_mut_slot_reentered();
        }
        Some(p)
    }

    #[inline(always)]
    pub fn raw_ptr(&self) -> *mut T {
        let p = self.0.get();
        if p == borrowed_sentinel::<T>() {
            scoped_mut_slot_reentered();
        }
        p
    }

    /// Clear the active slot to null. Clearing cannot introduce a dangling pointer.
    #[inline(always)]
    pub fn clear(&self) {
        self.0.set(std::ptr::null_mut());
    }

    /// Install a raw frame pointer.
    ///
    /// # Safety
    /// `ptr` is null or points to a live, initialized, `UnsafeCell`-backed `T`
    /// that remains live and unmoved until replaced or cleared.
    #[inline(always)]
    pub unsafe fn set_raw(&self, ptr: *mut T) {
        self.0.set(ptr);
    }

    /// Replace the active raw frame pointer, returning the previous pointer.
    ///
    /// # Safety
    /// Same contract as [`Self::set_raw`].
    #[inline(always)]
    pub unsafe fn replace_raw(&self, ptr: *mut T) -> *mut T {
        self.0.replace(ptr)
    }

    /// Copy out the currently active frame, if any.
    #[inline(always)]
    pub fn top(&self) -> Option<T> {
        let p = self.active_ptr()?;
        // SAFETY: every non-null pointer installed by `with_frame` or
        // `set_raw` points to a live initialized `UnsafeCell<T>` on an
        // enclosing frame; copying by value retains no reference.
        Some(unsafe { p.read() })
    }

    /// Copy the active frame out, apply `f` to the copy, and write it back.
    /// Panics if `f` reentrantly changes the active slot.
    #[inline(always)]
    pub fn update_top<R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        let p = self.active_ptr()?;
        // SAFETY: `p` points to a live initialized `UnsafeCell<T>`; we copy
        // by value before invoking `f` so no reference spans `f`.
        let mut copy = unsafe { p.read() };
        let out = f(&mut copy);
        if self.0.get() != p {
            scoped_mut_slot_reentered();
        }
        // SAFETY: `self.0` still holds `p`, which remains live on an enclosing
        // frame; writing back through the `UnsafeCell` pointer aliases no ref.
        unsafe { p.write(copy) };
        Some(out)
    }

    /// Borrow the active top frame read-only without copying `T`, returning
    /// `None` if null. Panics if `f` reentrantly accesses the same frame.
    #[inline(always)]
    pub fn with_top_ref<R>(&self, f: impl FnOnce(&T) -> R) -> Option<R> {
        struct Unborrow<'a, T: Copy> {
            slot: &'a std::cell::Cell<*mut T>,
            saved: *mut T,
        }
        impl<T: Copy> Drop for Unborrow<'_, T> {
            #[inline(always)]
            fn drop(&mut self) {
                self.slot.set(self.saved);
            }
        }
        let p = self.active_ptr()?;
        self.0.set(borrowed_sentinel::<T>());
        let _guard = Unborrow {
            slot: &self.0,
            saved: p,
        };
        // SAFETY: `p` points to a live initialized `UnsafeCell<T>` installed by
        // an enclosing `with_frame` / `set_raw`; replacing the slot with the
        // sentinel excludes any aliasing write to `*p` while `&*p` is live.
        Some(f(unsafe { &*p }))
    }

    /// Borrow the active top frame mutably without copying `T`, returning
    /// `None` if null. Panics if `f` reentrantly accesses the same frame.
    #[inline(always)]
    pub fn with_top_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        struct Unborrow<'a, T: Copy> {
            slot: &'a std::cell::Cell<*mut T>,
            saved: *mut T,
        }
        impl<T: Copy> Drop for Unborrow<'_, T> {
            #[inline(always)]
            fn drop(&mut self) {
                self.slot.set(self.saved);
            }
        }
        let p = self.active_ptr()?;
        self.0.set(borrowed_sentinel::<T>());
        let _guard = Unborrow {
            slot: &self.0,
            saved: p,
        };
        // SAFETY: `p` points to a live initialized `UnsafeCell<T>` installed by
        // an enclosing `with_frame` / `set_raw`; replacing the slot with the
        // sentinel excludes all aliasing borrows of `*p` for the extent of `f`.
        Some(f(unsafe { &mut *p }))
    }

    /// Read a single `Copy` field from the active top frame without copying
    /// the entire `T`. Returns `None` if null.
    #[inline(always)]
    pub fn read_field<F: Copy>(&self, proj: impl for<'h> FnOnce(&'h T) -> &'h F) -> Option<F> {
        self.with_top_ref(|frame| *proj(frame))
    }

    /// Write a single field of the active top frame without copying `T`.
    /// Returns `true` if a frame was active, `false` if null.
    #[inline(always)]
    pub fn write_field<F>(
        &self,
        proj: impl for<'h> FnOnce(&'h mut T) -> &'h mut F,
        value: F,
    ) -> bool {
        self.with_top_mut(|frame| *proj(frame) = value).is_some()
    }

    /// Mutate a single field of the active top frame in place without copying `T`.
    /// Returns `None` if null.
    #[inline(always)]
    pub fn modify_field<F, R>(
        &self,
        proj: impl for<'h> FnOnce(&'h mut T) -> &'h mut F,
        f: impl FnOnce(&mut F) -> R,
    ) -> Option<R> {
        self.with_top_mut(|frame| f(proj(frame)))
    }

    /// Push a stack-resident `value` as the active frame for the extent of `body`.
    #[inline(always)]
    pub fn with_frame<R>(&self, value: T, body: impl FnOnce() -> R) -> R {
        struct Restore<'a, T: Copy> {
            slot: &'a std::cell::Cell<*mut T>,
            saved: *mut T,
        }
        impl<T: Copy> Drop for Restore<'_, T> {
            #[inline(always)]
            fn drop(&mut self) {
                self.slot.set(self.saved);
            }
        }
        let cell = std::cell::UnsafeCell::new(value);
        let saved = self.0.replace(cell.get());
        let _guard = Restore {
            slot: &self.0,
            saved,
        };
        body()
    }

    /// Push a stack-resident `value` as the active frame for the extent of
    /// `body`, returning `(body(), final_value)` after restoring the previous slot.
    #[inline(always)]
    pub fn with_frame_out<R>(&self, value: T, body: impl FnOnce() -> R) -> (R, T) {
        struct Restore<'a, T: Copy> {
            slot: &'a std::cell::Cell<*mut T>,
            saved: *mut T,
        }
        impl<T: Copy> Drop for Restore<'_, T> {
            #[inline(always)]
            fn drop(&mut self) {
                self.slot.set(self.saved);
            }
        }
        let cell = std::cell::UnsafeCell::new(value);
        let saved = self.0.replace(cell.get());
        let guard = Restore {
            slot: &self.0,
            saved,
        };
        let out = body();
        drop(guard);
        (out, cell.into_inner())
    }

    /// Temporarily clear this slot to null for the extent of `body`, restoring
    /// the prior active frame on normal return or unwind.
    #[inline(always)]
    pub fn with_cleared<R>(&self, body: impl FnOnce() -> R) -> R {
        struct Restore<'a, T: Copy> {
            slot: &'a std::cell::Cell<*mut T>,
            saved: *mut T,
        }
        impl<T: Copy> Drop for Restore<'_, T> {
            #[inline(always)]
            fn drop(&mut self) {
                self.slot.set(self.saved);
            }
        }
        let saved = self.0.replace(std::ptr::null_mut());
        let _guard = Restore {
            slot: &self.0,
            saved,
        };
        body()
    }

    /// Push `make()` as the active frame only when the slot is currently null.
    #[inline(always)]
    pub fn with_frame_if_null<R>(&self, make: impl FnOnce() -> T, body: impl FnOnce() -> R) -> R {
        struct Restore<'a, T: Copy> {
            slot: &'a std::cell::Cell<*mut T>,
            saved: *mut T,
        }
        impl<T: Copy> Drop for Restore<'_, T> {
            #[inline(always)]
            fn drop(&mut self) {
                self.slot.set(self.saved);
            }
        }
        let saved = self.0.get();
        let cell = std::cell::UnsafeCell::new(std::mem::MaybeUninit::<T>::uninit());
        let _guard = if saved.is_null() {
            // SAFETY: `cell` is unaliased on this stack frame; writing through
            // `cell.get().cast::<T>()` initializes it without creating a `&mut`
            // reference, preserving `UnsafeCell` shared-read-write provenance.
            unsafe { cell.get().cast::<T>().write(make()) };
            self.0.set(cell.get().cast::<T>());
            Some(Restore {
                slot: &self.0,
                saved,
            })
        } else {
            None
        };
        body()
    }

    /// Push `value` when `Some` and invoke `body()` from a single call site,
    /// returning `(result, final_value)` with no duplicated closure codegen.
    #[inline(always)]
    pub fn with_optional_frame_out<R>(
        &self,
        value: Option<T>,
        body: impl FnOnce() -> R,
    ) -> (R, Option<T>) {
        struct Restore<'a, T: Copy> {
            slot: &'a std::cell::Cell<*mut T>,
            saved: *mut T,
        }
        impl<T: Copy> Drop for Restore<'_, T> {
            #[inline(always)]
            fn drop(&mut self) {
                self.slot.set(self.saved);
            }
        }
        let cell = std::cell::UnsafeCell::new(std::mem::MaybeUninit::<T>::uninit());
        let has = value.is_some();
        let _guard = if let Some(val) = value {
            // SAFETY: `cell` is unaliased on this stack frame; writing through
            // `cell.get().cast::<T>()` initializes it without creating `&mut`,
            // preserving `UnsafeCell` shared-read-write provenance.
            unsafe { cell.get().cast::<T>().write(val) };
            let saved = self.0.replace(cell.get().cast::<T>());
            Some(Restore {
                slot: &self.0,
                saved,
            })
        } else {
            None
        };
        let result = body();
        drop(_guard);
        let final_val = if has {
            // SAFETY: `_guard` has restored `self.0`, so `cell` is uniquely
            // owned and initialized whenever `has` is true.
            Some(unsafe { cell.get().cast::<T>().read() })
        } else {
            None
        };
        (result, final_val)
    }
}

impl ScopedMutSlot<u64> {
    /// Bitwise-OR `bits` into the active `u64` frame if one is installed.
    #[inline(always)]
    pub fn bitor_top(&self, bits: u64) {
        let _ = self.update_top(|v| *v |= bits);
    }
}

impl<T: Copy> Default for ScopedMutSlot<T> {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

static SCOPED_STACK_BORROWED: u8 = 0;

#[inline(always)]
fn borrowed_sentinel<T>() -> *mut T {
    (&raw const SCOPED_STACK_BORROWED).cast::<T>().cast_mut()
}

#[cold]
#[inline(never)]
fn scoped_mut_slot_reentered() -> ! {
    panic!("ScopedMutSlot reentered while borrowed")
}

#[cold]
#[inline(never)]
fn scoped_mut_chain_reentered() -> ! {
    panic!("ScopedMutChain reentered while borrowed")
}

#[cold]
#[inline(never)]
fn scoped_stack_chain_reentered() -> ! {
    panic!("ScopedStackChain frame reentered while borrowed")
}

#[cold]
#[inline(never)]
fn scoped_stack_slot_reentered() -> ! {
    panic!("ScopedStackSlot::with_top_mut reentered")
}

struct ScopedMutChainFrame<T: Copy> {
    previous: *const Self,
    value: std::cell::UnsafeCell<T>,
}

struct RestoreMutChain<'a, T: Copy> {
    head: &'a std::cell::Cell<*const ScopedMutChainFrame<T>>,
    saved: *const ScopedMutChainFrame<T>,
}

impl<T: Copy> Drop for RestoreMutChain<'_, T> {
    #[inline(always)]
    fn drop(&mut self) {
        self.head.set(self.saved);
    }
}

/// 8-byte stack-linked LIFO chain of mutable `Copy` frames (zero heap allocation).
///
/// Extends [`ScopedMutSlot`] with parent links (`enclosing`, `for_each_frame`,
/// `for_each_field`) and isolated frames (`with_isolated_frame`), while
/// supporting zero-copy sentinel-guarded field reads/writes (`read_field`,
/// `write_field`, `modify_field`, `with_top_ref`, `with_top_mut`).
#[repr(transparent)]
pub struct ScopedMutChain<T: Copy>(std::cell::Cell<*const ScopedMutChainFrame<T>>);

impl<T: Copy> ScopedMutChain<T> {
    #[inline(always)]
    pub const fn new() -> Self {
        Self(std::cell::Cell::new(std::ptr::null()))
    }

    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.0.get().is_null()
    }

    #[inline(always)]
    fn head_checked(&self) -> Option<*const ScopedMutChainFrame<T>> {
        let head = self.0.get();
        if head.is_null() {
            return None;
        }
        if head == borrowed_sentinel::<ScopedMutChainFrame<T>>().cast_const() {
            scoped_mut_chain_reentered();
        }
        Some(head)
    }

    /// Copy out the active top frame, if any.
    #[inline(always)]
    pub fn top(&self) -> Option<T> {
        let head = self.head_checked()?;
        // SAFETY: `head` points to a live active `ScopedMutChainFrame<T>`;
        // reading its `UnsafeCell<T>` by value retains no reference.
        Some(unsafe { std::cell::UnsafeCell::raw_get(&raw const (*head).value).read() })
    }

    /// Copy out the parent (enclosing) frame of the active top frame, if any.
    #[inline(always)]
    pub fn enclosing(&self) -> Option<T> {
        let head = self.head_checked()?;
        // SAFETY: `head` points to a live active `ScopedMutChainFrame<T>`.
        let prev = unsafe { (*head).previous };
        if prev.is_null() {
            None
        } else {
            // SAFETY: `prev` points to a live enclosing `ScopedMutChainFrame<T>`
            // on an active stack frame; copying by value retains no reference.
            Some(unsafe { std::cell::UnsafeCell::raw_get(&raw const (*prev).value).read() })
        }
    }

    /// Read a single `Copy` field from the enclosing (parent) frame without
    /// copying `T`. Returns `None` if fewer than 2 linked frames are active.
    #[inline(always)]
    pub fn enclosing_field<F: Copy>(&self, proj: impl for<'h> FnOnce(&'h T) -> &'h F) -> Option<F> {
        let head = self.head_checked()?;
        // SAFETY: `head` points to a live active `ScopedMutChainFrame<T>`.
        let prev = unsafe { (*head).previous };
        if prev.is_null() {
            return None;
        }
        self.0
            .set(borrowed_sentinel::<ScopedMutChainFrame<T>>().cast_const());
        let _guard = RestoreMutChain {
            head: &self.0,
            saved: head,
        };
        // SAFETY: `prev` points to a live enclosing `ScopedMutChainFrame<T>`.
        let val_ptr = unsafe { std::cell::UnsafeCell::raw_get(&raw const (*prev).value) };
        // SAFETY: installing the sentinel prevents reentrant writes while
        // `&*val_ptr` is live, and `F: Copy` leaves by value.
        Some(*proj(unsafe { &*val_ptr }))
    }

    /// Copy the active top frame out, apply `f`, and write it back.
    /// Panics if `f` reentrantly changes the active top frame.
    #[inline(always)]
    pub fn update_top<R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        let head = self.head_checked()?;
        // SAFETY: `head` points to a live active `ScopedMutChainFrame<T>`.
        let val_ptr = unsafe { std::cell::UnsafeCell::raw_get(&raw const (*head).value) };
        // SAFETY: copying out before `f` ensures no reference spans `f`.
        let mut copy = unsafe { val_ptr.read() };
        let out = f(&mut copy);
        if self.0.get() != head {
            scoped_mut_chain_reentered();
        }
        // SAFETY: `self.0` still holds `head`, which remains live on an
        // enclosing stack frame; writing through `UnsafeCell` aliases no ref.
        unsafe { val_ptr.write(copy) };
        Some(out)
    }

    /// Borrow the active top frame read-only without copying `T`.
    #[inline(always)]
    pub fn with_top_ref<R>(&self, f: impl FnOnce(&T) -> R) -> Option<R> {
        let head = self.head_checked()?;
        self.0
            .set(borrowed_sentinel::<ScopedMutChainFrame<T>>().cast_const());
        let _guard = RestoreMutChain {
            head: &self.0,
            saved: head,
        };
        // SAFETY: `head` points to a live active `ScopedMutChainFrame<T>`.
        let val_ptr = unsafe { std::cell::UnsafeCell::raw_get(&raw const (*head).value) };
        // SAFETY: installing the sentinel prevents any aliasing write while `&*val_ptr` is live.
        Some(f(unsafe { &*val_ptr }))
    }

    /// Borrow the active top frame mutably without copying `T`.
    #[inline(always)]
    pub fn with_top_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        let head = self.head_checked()?;
        self.0
            .set(borrowed_sentinel::<ScopedMutChainFrame<T>>().cast_const());
        let _guard = RestoreMutChain {
            head: &self.0,
            saved: head,
        };
        // SAFETY: `head` points to a live active `ScopedMutChainFrame<T>`.
        let val_ptr = unsafe { std::cell::UnsafeCell::raw_get(&raw const (*head).value) };
        // SAFETY: installing the sentinel excludes all aliasing borrows of `*val_ptr`.
        Some(f(unsafe { &mut *val_ptr }))
    }

    /// Read a single `Copy` field from the active top frame without copying `T`.
    #[inline(always)]
    pub fn read_field<F: Copy>(&self, proj: impl for<'h> FnOnce(&'h T) -> &'h F) -> Option<F> {
        self.with_top_ref(|frame| *proj(frame))
    }

    /// Write a single field of the active top frame without copying `T`.
    #[inline(always)]
    pub fn write_field<F>(
        &self,
        proj: impl for<'h> FnOnce(&'h mut T) -> &'h mut F,
        value: F,
    ) -> bool {
        self.with_top_mut(|frame| *proj(frame) = value).is_some()
    }

    /// Mutate a single field of the active top frame in place without copying `T`.
    #[inline(always)]
    pub fn modify_field<F, R>(
        &self,
        proj: impl for<'h> FnOnce(&'h mut T) -> &'h mut F,
        f: impl FnOnce(&mut F) -> R,
    ) -> Option<R> {
        self.with_top_mut(|frame| f(proj(frame)))
    }

    /// Push a linked frame (`previous = current`) for the extent of `body`,
    /// returning `(body(), final_value)` after restoring the previous head.
    #[inline(always)]
    pub fn with_frame_out<R>(&self, value: T, body: impl FnOnce() -> R) -> (R, T) {
        let previous = self.0.get();
        if previous == borrowed_sentinel::<ScopedMutChainFrame<T>>().cast_const() {
            scoped_mut_chain_reentered();
        }
        let frame = ScopedMutChainFrame {
            previous,
            value: std::cell::UnsafeCell::new(value),
        };
        let guard = RestoreMutChain {
            head: &self.0,
            saved: previous,
        };
        self.0.set(&raw const frame);
        let out = body();
        drop(guard);
        (out, frame.value.into_inner())
    }

    /// Push a linked frame (`previous = current`) for the extent of `body`.
    #[inline(always)]
    pub fn with_frame<R>(&self, value: T, body: impl FnOnce() -> R) -> R {
        self.with_frame_out(value, body).0
    }

    /// Push an isolated root frame (`previous = null`) for the extent of `body`,
    /// returning `(body(), final_value)` and restoring the prior head on drop.
    #[inline(always)]
    pub fn with_isolated_frame_out<R>(&self, value: T, body: impl FnOnce() -> R) -> (R, T) {
        let saved = self.0.get();
        let frame = ScopedMutChainFrame {
            previous: std::ptr::null(),
            value: std::cell::UnsafeCell::new(value),
        };
        let guard = RestoreMutChain {
            head: &self.0,
            saved,
        };
        self.0.set(&raw const frame);
        let out = body();
        drop(guard);
        (out, frame.value.into_inner())
    }

    /// Push an isolated root frame (`previous = null`) for the extent of `body`,
    /// restoring the prior head on normal return or unwind.
    #[inline(always)]
    pub fn with_isolated_frame<R>(&self, value: T, body: impl FnOnce() -> R) -> R {
        self.with_isolated_frame_out(value, body).0
    }

    /// Push `make()` as an active frame only when the chain is currently null,
    /// invoking `body` from a single call site (no duplicated monomorphization).
    #[inline(always)]
    pub fn with_frame_if_null<R>(&self, make: impl FnOnce() -> T, body: impl FnOnce() -> R) -> R {
        let slot =
            std::cell::UnsafeCell::new(std::mem::MaybeUninit::<ScopedMutChainFrame<T>>::uninit());
        let _guard = if self.0.get().is_null() {
            let value = make();
            let saved = self.0.get();
            if saved == borrowed_sentinel::<ScopedMutChainFrame<T>>().cast_const() {
                scoped_mut_chain_reentered();
            }
            let frame_ptr = slot.get().cast::<ScopedMutChainFrame<T>>();
            // SAFETY: `slot` is unaliased on this stack frame; writing through
            // `slot.get()` initializes it without creating `&mut`, preserving
            // `UnsafeCell` shared-read-write provenance over the whole frame.
            unsafe {
                frame_ptr.write(ScopedMutChainFrame {
                    previous: saved,
                    value: std::cell::UnsafeCell::new(value),
                });
            }
            self.0.set(frame_ptr.cast_const());
            Some(RestoreMutChain {
                head: &self.0,
                saved,
            })
        } else {
            None
        };
        body()
    }

    /// Push `value` onto the chain when `Some(value)` and invoke `body(pushed)`
    /// from a single call site (no duplicated closure monomorphization).
    #[inline(always)]
    pub fn with_optional_frame<R>(&self, value: Option<T>, body: impl FnOnce(bool) -> R) -> R {
        let slot =
            std::cell::UnsafeCell::new(std::mem::MaybeUninit::<ScopedMutChainFrame<T>>::uninit());
        let pushed = value.is_some();
        let _guard = if let Some(value) = value {
            let saved = self.0.get();
            if saved == borrowed_sentinel::<ScopedMutChainFrame<T>>().cast_const() {
                scoped_mut_chain_reentered();
            }
            let frame_ptr = slot.get().cast::<ScopedMutChainFrame<T>>();
            // SAFETY: `slot` is unaliased on this stack frame; writing through
            // `slot.get()` initializes it without creating `&mut`, preserving
            // `UnsafeCell` shared-read-write provenance over the whole frame.
            unsafe {
                frame_ptr.write(ScopedMutChainFrame {
                    previous: saved,
                    value: std::cell::UnsafeCell::new(value),
                });
            }
            self.0.set(frame_ptr.cast_const());
            Some(RestoreMutChain {
                head: &self.0,
                saved,
            })
        } else {
            None
        };
        body(pushed)
    }

    /// Temporarily clear the chain head to null for the extent of `body`,
    /// restoring the prior active chain on normal return or unwind.
    #[inline(always)]
    pub fn with_cleared<R>(&self, body: impl FnOnce() -> R) -> R {
        let saved = self.0.replace(std::ptr::null());
        let _guard = RestoreMutChain {
            head: &self.0,
            saved,
        };
        body()
    }

    /// Walk linked frames from innermost to outermost, copying each `T` out
    /// before invoking `f`. Stops early on `ControlFlow::Break(r)`.
    #[inline(always)]
    pub fn for_each_frame<R>(&self, mut f: impl FnMut(T) -> std::ops::ControlFlow<R>) -> Option<R> {
        let mut cursor = self.head_checked()?;
        while !cursor.is_null() {
            // SAFETY: `cursor` points to a live enclosing `ScopedMutChainFrame<T>`;
            // both `value` and `previous` leave by copy before invoking `f`, so
            // no reference to any frame spans `f`.
            let (value, previous) = unsafe {
                (
                    std::cell::UnsafeCell::raw_get(&raw const (*cursor).value).read(),
                    (*cursor).previous,
                )
            };
            if let std::ops::ControlFlow::Break(found) = f(value) {
                return Some(found);
            }
            cursor = previous;
        }
        None
    }

    /// Walk linked frames from innermost to outermost, projecting only a single
    /// `Copy` field per frame without copying `T`. Stops early on
    /// `ControlFlow::Break(r)`.
    #[inline(always)]
    pub fn for_each_field<F: Copy, R>(
        &self,
        mut proj: impl for<'h> FnMut(&'h T) -> &'h F,
        mut f: impl FnMut(F) -> std::ops::ControlFlow<R>,
    ) -> Option<R> {
        let mut cursor = self.head_checked()?;
        while !cursor.is_null() {
            let saved = self
                .0
                .replace(borrowed_sentinel::<ScopedMutChainFrame<T>>().cast_const());
            let guard = RestoreMutChain {
                head: &self.0,
                saved,
            };
            // SAFETY: `cursor` points to a live enclosing `ScopedMutChainFrame<T>`;
            // guarding `self.0` with the sentinel excludes reentrant writes while
            // `&*val_ptr` is live, and both `field_val` and `previous` are copied
            // out before dropping `guard` and invoking `f`.
            let (field_val, previous) = unsafe {
                let val_ptr = std::cell::UnsafeCell::raw_get(&raw const (*cursor).value);
                (*proj(&*val_ptr), (*cursor).previous)
            };
            drop(guard);
            if let std::ops::ControlFlow::Break(found) = f(field_val) {
                return Some(found);
            }
            cursor = previous;
        }
        None
    }
}

impl<T: Copy> Default for ScopedMutChain<T> {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

const _: () = assert!(
    std::mem::size_of::<ScopedMutChain<u64>>() == size_of::<usize>()
        && std::mem::align_of::<ScopedMutChain<u64>>() == size_of::<usize>()
);

struct ScopedStackChainFrame<T> {
    previous: *const Self,
    id: std::num::NonZeroU32,
    borrowed: std::cell::Cell<bool>,
    value: std::cell::UnsafeCell<T>,
}

struct UnlinkStackChain<'a, T> {
    head: &'a std::cell::Cell<*const ScopedStackChainFrame<T>>,
    previous: *const ScopedStackChainFrame<T>,
}

impl<T> Drop for UnlinkStackChain<'_, T> {
    #[inline(always)]
    fn drop(&mut self) {
        self.head.set(self.previous);
    }
}

struct UnborrowStackChainFrame {
    borrowed: *const std::cell::Cell<bool>,
}

impl Drop for UnborrowStackChainFrame {
    #[inline(always)]
    fn drop(&mut self) {
        // SAFETY: `borrowed` addresses the `Cell<bool>` field of a live
        // enclosing `ScopedStackChainFrame`, disjoint from its `value` field.
        unsafe { (*self.borrowed).set(false) };
    }
}

/// 8-byte stack-linked LIFO chain of `!Copy` frames addressed by `NonZeroU32`
/// frame tokens with per-frame `borrowed: Cell<bool>` RAII guards (zero heap
/// allocation).
///
/// Multiple distinct active frames may be borrowed simultaneously (and nested
/// `with_frame` pushes work cleanly while an outer frame is borrowed); attempting
/// to reentrantly borrow the same frame panics cleanly.
#[repr(transparent)]
pub struct ScopedStackChain<T>(std::cell::Cell<*const ScopedStackChainFrame<T>>);

impl<T> ScopedStackChain<T> {
    #[inline(always)]
    pub const fn new() -> Self {
        Self(std::cell::Cell::new(std::ptr::null()))
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.0.get().is_null()
    }

    /// Return the token of the innermost active frame, if any.
    #[inline(always)]
    pub fn top_id(&self) -> Option<std::num::NonZeroU32> {
        let head = self.0.get();
        if head.is_null() {
            None
        } else {
            // SAFETY: `head` points to a live enclosing frame; raw field
            // projection reads only `id`, disjoint from `value`.
            Some(unsafe { (*head).id })
        }
    }

    /// Push a stack-resident `!Copy` frame for `body(id)`, returning
    /// `(body(id), final_value)` after unlinking on return.
    #[inline(always)]
    pub fn with_frame_out<R>(
        &self,
        val: T,
        body: impl FnOnce(std::num::NonZeroU32) -> R,
    ) -> (R, T) {
        let previous = self.0.get();
        let id = if previous.is_null() {
            std::num::NonZeroU32::MIN
        } else {
            // SAFETY: `previous` points to a live active frame; raw field
            // projection reads only `id`, disjoint from `value`.
            let prev_id = unsafe { (*previous).id };
            match prev_id.checked_add(1) {
                Some(id) => id,
                None => scoped_chain_depth_overflow(),
            }
        };
        let frame = ScopedStackChainFrame {
            previous,
            id,
            borrowed: std::cell::Cell::new(false),
            value: std::cell::UnsafeCell::new(val),
        };
        let guard = UnlinkStackChain {
            head: &self.0,
            previous,
        };
        self.0.set(&raw const frame);
        let out = body(id);
        drop(guard);
        (out, frame.value.into_inner())
    }

    /// Push a stack-resident `!Copy` frame for `body(id)`, dropping `val`
    /// after unlinking on normal return or unwind.
    #[inline(always)]
    pub fn with_frame<R>(&self, val: T, body: impl FnOnce(std::num::NonZeroU32) -> R) -> R {
        self.with_frame_out(val, body).0
    }

    /// # Safety
    /// `frame` points to a live active `ScopedStackChainFrame<T>` on an
    /// enclosing stack frame on this thread.
    #[inline(always)]
    unsafe fn borrow_frame_mut<R>(
        frame: *const ScopedStackChainFrame<T>,
        f: impl FnOnce(&mut T) -> R,
    ) -> R {
        // SAFETY: raw field projections touch `borrowed` and `value` separately
        // so walking or checking other fields never retags an active `&mut T`.
        let borrowed_ptr = unsafe { &raw const (*frame).borrowed };
        // SAFETY: `borrowed` is a `Cell<bool>` disjoint from `value`.
        if unsafe { (*borrowed_ptr).get() } {
            scoped_stack_chain_reentered();
        }
        // SAFETY: same as above.
        unsafe { (*borrowed_ptr).set(true) };
        let _guard = UnborrowStackChainFrame {
            borrowed: borrowed_ptr,
        };
        // SAFETY: `frame` is a live active `ScopedStackChainFrame<T>`.
        let value_ptr = unsafe { std::cell::UnsafeCell::raw_get(&raw const (*frame).value) };
        // SAFETY: `borrowed == true` excludes all aliasing references to
        // `(*frame).value` for the dynamic extent of `f`.
        f(unsafe { &mut *value_ptr })
    }

    /// # Safety
    /// Same contract as [`Self::borrow_frame_mut`].
    #[inline(always)]
    unsafe fn borrow_frame_ref<R>(
        frame: *const ScopedStackChainFrame<T>,
        f: impl FnOnce(&T) -> R,
    ) -> R {
        // SAFETY: raw field projections keep `borrowed` disjoint from `value`.
        let borrowed_ptr = unsafe { &raw const (*frame).borrowed };
        // SAFETY: `borrowed` is a `Cell<bool>` disjoint from `value`.
        if unsafe { (*borrowed_ptr).get() } {
            scoped_stack_chain_reentered();
        }
        // SAFETY: same as above.
        unsafe { (*borrowed_ptr).set(true) };
        let _guard = UnborrowStackChainFrame {
            borrowed: borrowed_ptr,
        };
        // SAFETY: `frame` is a live active `ScopedStackChainFrame<T>`.
        let value_ptr = unsafe { std::cell::UnsafeCell::raw_get(&raw const (*frame).value) };
        // SAFETY: `borrowed == true` excludes any conflicting mutable borrow
        // of `(*frame).value` for the dynamic extent of `f`.
        f(unsafe { &*value_ptr })
    }

    #[inline(always)]
    fn find_frame(&self, id: std::num::NonZeroU32) -> Option<*const ScopedStackChainFrame<T>> {
        let mut cursor = self.0.get();
        while !cursor.is_null() {
            // SAFETY: `cursor` points to a live active frame; raw field
            // projections read only `id` and `previous`, never retagging `value`.
            let (frame_id, previous) = unsafe { ((*cursor).id, (*cursor).previous) };
            if frame_id == id {
                return Some(cursor);
            }
            cursor = previous;
        }
        None
    }

    /// Borrow the active frame identified by `id` mutably, returning `None` if
    /// no active frame carries `id`. Panics if `id` is already borrowed.
    #[inline(always)]
    pub fn with_id_mut<R>(
        &self,
        id: std::num::NonZeroU32,
        f: impl FnOnce(&mut T) -> R,
    ) -> Option<R> {
        let frame = self.find_frame(id)?;
        // SAFETY: `find_frame` returned a live active frame on this thread.
        Some(unsafe { Self::borrow_frame_mut(frame, f) })
    }

    /// Borrow the active frame identified by `id` read-only (guarded by the
    /// same per-frame `borrowed` bit), returning `None` if absent.
    #[inline(always)]
    pub fn with_id_ref<R>(&self, id: std::num::NonZeroU32, f: impl FnOnce(&T) -> R) -> Option<R> {
        let frame = self.find_frame(id)?;
        // SAFETY: `find_frame` returned a live active frame on this thread.
        Some(unsafe { Self::borrow_frame_ref(frame, f) })
    }

    /// Borrow the innermost active frame mutably, returning `None` if empty.
    #[inline(always)]
    pub fn with_top_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        let head = self.0.get();
        if head.is_null() {
            return None;
        }
        // SAFETY: `head` points to a live active frame on this thread.
        Some(unsafe { Self::borrow_frame_mut(head, f) })
    }
}

impl<T> Default for ScopedStackChain<T> {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

const _: () = assert!(
    std::mem::size_of::<ScopedStackChain<Vec<u64>>>() == size_of::<usize>()
        && std::mem::align_of::<ScopedStackChain<Vec<u64>>>() == size_of::<usize>()
);

/// 8-byte stack-resident mutable frame slot for `!Copy` values (e.g.
/// `SmallList` / `Vec` frames such as `Analyzer::ordering_template_defaults_`).
///
/// Frames live strictly on the Rust call stack of [`Self::with_frame`] /
/// [`Self::with_frame_out`] and restore on return or unwind via a non-escaping
/// RAII guard. [`Self::with_top_mut`] replaces the active pointer with a
/// distinct static sentinel (`SCOPED_STACK_BORROWED`) while lending `&mut T`,
/// guaranteeing aliasing-free exclusive access under strict provenance (nested
/// `with_frame` pushes a disjoint frame cleanly; direct reentrant
/// `with_top_mut` panics).
#[repr(transparent)]
pub struct ScopedStackSlot<T>(std::cell::Cell<*mut T>);

impl<T> ScopedStackSlot<T> {
    #[inline(always)]
    pub const fn new() -> Self {
        Self(std::cell::Cell::new(std::ptr::null_mut()))
    }

    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.0.get().is_null()
    }

    /// Push a stack-resident `value` as the active frame for `body`, returning
    /// `(body(), final_value)` after restoring the previous active frame.
    #[inline(always)]
    pub fn with_frame_out<R>(&self, value: T, body: impl FnOnce() -> R) -> (R, T) {
        struct Restore<'a, T> {
            slot: &'a std::cell::Cell<*mut T>,
            saved: *mut T,
        }
        impl<T> Drop for Restore<'_, T> {
            #[inline(always)]
            fn drop(&mut self) {
                self.slot.set(self.saved);
            }
        }
        let cell = std::cell::UnsafeCell::new(value);
        let saved = self.0.replace(cell.get());
        let guard = Restore {
            slot: &self.0,
            saved,
        };
        let out = body();
        drop(guard);
        (out, cell.into_inner())
    }

    /// Push a stack-resident `value` as the active frame for `body`, dropping
    /// `value` after restoring the previous active frame.
    #[inline(always)]
    pub fn with_frame<R>(&self, value: T, body: impl FnOnce() -> R) -> R {
        self.with_frame_out(value, body).0
    }

    /// Temporarily clear this slot to null for the extent of `body`, restoring
    /// the prior active frame on normal return or unwind.
    #[inline(always)]
    pub fn with_cleared<R>(&self, body: impl FnOnce() -> R) -> R {
        struct Restore<'a, T> {
            slot: &'a std::cell::Cell<*mut T>,
            saved: *mut T,
        }
        impl<T> Drop for Restore<'_, T> {
            #[inline(always)]
            fn drop(&mut self) {
                self.slot.set(self.saved);
            }
        }
        let saved = self.0.replace(std::ptr::null_mut());
        let _guard = Restore {
            slot: &self.0,
            saved,
        };
        body()
    }

    /// Borrow the active top frame exclusively for the duration of `f`,
    /// returning `None` if null. Panics if `f` reentrantly calls `with_top_mut`
    /// on the same active frame.
    #[inline(always)]
    pub fn with_top_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        struct Unborrow<'a, T> {
            slot: &'a std::cell::Cell<*mut T>,
            saved: *mut T,
        }
        impl<T> Drop for Unborrow<'_, T> {
            #[inline(always)]
            fn drop(&mut self) {
                self.slot.set(self.saved);
            }
        }
        let ptr = self.0.get();
        if ptr.is_null() {
            return None;
        }
        let sentinel = borrowed_sentinel::<T>();
        if ptr == sentinel {
            scoped_stack_slot_reentered();
        }
        self.0.set(sentinel);
        let _guard = Unborrow {
            slot: &self.0,
            saved: ptr,
        };
        // SAFETY: `ptr` points to a live initialized `UnsafeCell<T>` installed
        // by an enclosing `with_frame` / `with_frame_out`; replacing the cell
        // with `sentinel` for the extent of `f` excludes all aliasing borrows
        // of this frame (even if `f` pushes a nested frame or unwinds).
        Some(f(unsafe { &mut *ptr }))
    }
}

impl<T> Default for ScopedStackSlot<T> {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

const _: () = assert!(
    std::mem::size_of::<ScopedStackSlot<Vec<u64>>>() == size_of::<usize>()
        && std::mem::align_of::<ScopedStackSlot<Vec<u64>>>() == size_of::<usize>()
);

#[cold]
#[inline(never)]
fn scoped_chain_depth_overflow() -> ! {
    panic!("scoped chain depth overflow")
}

#[cfg(test)]
mod scoped_chain_tests {
    use super::{ScopedChain, ScopedMutSlot};

    #[test]
    fn nested_frames_and_unwind_pass_miri() {
        let chain = ScopedChain::<u32>::new();
        assert!(chain.is_empty());
        let out = chain.with_frame(10, || {
            assert_eq!(chain.top(), Some(10));
            chain.with_frame(20, || {
                assert!(chain.any(|x| x == 10));
                assert!(chain.any(|x| x == 20));
                assert!(!chain.any(|x| x == 30));
                chain.find_map(|x| (x == 10).then_some(x + 1))
            })
        });
        assert_eq!(out, Some(11));
        assert!(chain.is_empty());
    }

    #[test]
    fn scoped_mut_slot_passes_miri() {
        let slot = ScopedMutSlot::<(u32, bool)>::new();
        assert!(slot.is_null());
        assert_eq!(slot.top(), None);
        let r = slot.with_frame((7, false), || {
            assert_eq!(slot.top(), Some((7, false)));
            slot.update_top(|v| v.1 = true);
            assert_eq!(slot.top(), Some((7, true)));
            slot.with_frame_if_null(|| (99, false), || assert_eq!(slot.top(), Some((7, true))));
            let saved = slot.raw_ptr();
            slot.clear();
            assert!(slot.is_null());
            slot.with_frame_if_null(|| (42, false), || assert_eq!(slot.top(), Some((42, false))));
            // SAFETY: `saved` is still live in this `with_frame`.
            unsafe { slot.set_raw(saved) };
            slot.with_cleared(|| {
                assert!(slot.is_null());
                slot.with_frame_if_null(
                    || (55, false),
                    || assert_eq!(slot.top(), Some((55, false))),
                );
            });
            slot.top()
        });
        assert_eq!(r, Some((7, true)));
        assert!(slot.is_null());

        // with_frame_out + bitor_top + unwind safety.
        let bits = ScopedMutSlot::<u64>::new();
        bits.bitor_top(0x1);
        assert!(bits.is_null());
        let (res, final_mask) = bits.with_frame_out(0u64, || {
            bits.bitor_top(0x2);
            bits.with_cleared(|| {
                bits.bitor_top(0x8);
            });
            bits.bitor_top(0x4);
            99u32
        });
        assert_eq!(res, 99);
        assert_eq!(final_mask, 0x6);
        assert!(bits.is_null());
    }

    #[test]
    fn scoped_stack_slot_passes_miri() {
        use super::ScopedStackSlot;

        let slot = ScopedStackSlot::<Vec<u32>>::new();
        assert!(slot.is_null());
        assert!(slot.with_top_mut(|v| v.len()).is_none());

        let (ret, outer_vec) = slot.with_frame_out(vec![1, 2], || {
            assert!(!slot.is_null());
            assert_eq!(
                slot.with_top_mut(|v| {
                    v.push(3);
                    // Nested `with_frame` inside `with_top_mut` pushes a disjoint frame cleanly.
                    slot.with_frame(vec![100], || {
                        assert_eq!(
                            slot.with_top_mut(|inner| {
                                inner.push(200);
                                inner.len()
                            }),
                            Some(2)
                        );
                    });
                    // `with_cleared` inside `with_top_mut` temporarily masks the frame cleanly.
                    slot.with_cleared(|| {
                        assert!(slot.is_null());
                        assert!(slot.with_top_mut(|_| 0).is_none());
                    });
                    v.len()
                }),
                Some(3)
            );
            // Direct reentrant `with_top_mut` must panic cleanly and restore state on unwind.
            let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = slot.with_top_mut(|_| {
                    let _ = slot.with_top_mut(|_| ());
                });
            }))
            .is_err();
            assert!(panicked);
            // Slot remains valid and usable after caught unwind!
            assert_eq!(
                slot.with_top_mut(|v| {
                    v.push(4);
                    v.len()
                }),
                Some(4)
            );
            42
        });
        assert_eq!(ret, 42);
        assert_eq!(outer_vec, vec![1, 2, 3, 4]);
        assert!(slot.is_null());

        // Panic unwinding out of `with_frame` restores outer slot cleanly.
        slot.with_frame(vec![9], || {
            let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                slot.with_frame(vec![10], || {
                    let _ = slot.with_top_mut(|v| {
                        v.push(11);
                        panic!("unwind");
                    });
                });
            }))
            .is_err();
            assert!(panicked);
            assert_eq!(slot.with_top_mut(|v| v.clone()), Some(vec![9]));
        });
        assert!(slot.is_null());

        // ZST payload never collides with static `SCOPED_STACK_BORROWED` sentinel.
        let zst = ScopedStackSlot::<()>::new();
        zst.with_frame((), || {
            assert_eq!(zst.with_top_mut(|_| 7), Some(7));
            let reentered = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = zst.with_top_mut(|_| {
                    let _ = zst.with_top_mut(|_| ());
                });
            }))
            .is_err();
            assert!(reentered);
            assert_eq!(zst.with_top_mut(|_| 8), Some(8));
        });
        assert!(zst.is_null());
    }

    #[test]
    fn scoped_cell_slice_chain_nested_update_and_unwind() {
        use super::ScopedCellSliceChain;

        let chain = ScopedCellSliceChain::<u32, u64, Option<u32>>::new();
        assert!(chain.is_empty());
        let outer_elems = [10u64, 20, 30];
        let res = chain.with_frame(1, &outer_elems, None, || {
            assert!(!chain.is_empty());
            let inner_elems = [40u64, 50];
            chain.with_frame(2, &inner_elems, None, || {
                // Find outer frame, read its slice and slot, then update its slot after find_map.
                let found = chain.find_map(|id, hdr, slice, slot| {
                    (hdr == 1).then(|| (id, slice.to_vec(), slot))
                });
                let (id, copied, slot) = found.unwrap();
                assert_eq!(copied, vec![10, 20, 30]);
                assert_eq!(slot, None);
                assert!(chain.set_slot(id, Some(99)));
                assert_eq!(chain.get_slot(id), Some(Some(99)));

                // Reentrant push, nested find_map, and set_slot inside find_map are sound.
                let nested = chain.find_map(|cur_id, hdr, _, _| {
                    if hdr == 2 {
                        chain.with_frame(3, &[77], Some(5), || {
                            assert!(chain.set_slot(cur_id, Some(42)));
                            chain.find_map(|_, h, s, v| (h == 3).then_some((s[0], v)))
                        })
                    } else {
                        None
                    }
                });
                assert_eq!(nested, Some((77, Some(5))));
                assert_eq!(chain.get_slot(2), Some(Some(42)));
            });
            // After inner frame drops, outer frame still holds updated slot value.
            let found = chain.find_map(|id, hdr, slice, slot| Some((id, hdr, slice.len(), slot)));
            assert_eq!(found, Some((1, 1, 3, Some(99))));
            // Panic unwind unlinks inner frame cleanly.
            let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                chain.with_frame(4, &[7], Some(8), || {
                    panic!("unwind");
                });
            }))
            .is_err();
            assert!(panicked);
            chain.find_map(|_, hdr, _, slot| Some((hdr, slot)))
        });
        assert_eq!(res, Some((1, Some(99))));
        assert!(chain.is_empty());
    }

    #[test]
    fn scoped_mut_slot_field_access_passes_miri() {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        struct Body {
            depth: u32,
            saw_return: bool,
            flags: u64,
        }

        let slot = ScopedMutSlot::<Body>::new();
        assert_eq!(slot.read_field(|b| &b.depth), None);
        assert!(!slot.write_field(|b| &mut b.saw_return, true));
        assert_eq!(slot.modify_field(|b| &mut b.depth, |d| *d += 1), None);

        let (ret, final_body) = slot.with_frame_out(
            Body {
                depth: 1,
                saw_return: false,
                flags: 0,
            },
            || {
                assert_eq!(slot.read_field(|b| &b.depth), Some(1));
                assert!(slot.write_field(|b| &mut b.saw_return, true));
                assert_eq!(
                    slot.modify_field(
                        |b| &mut b.depth,
                        |d| {
                            *d += 4;
                            *d
                        }
                    ),
                    Some(5)
                );
                assert_eq!(
                    slot.with_top_mut(|b| {
                        b.flags |= 0xA5;
                        // Nested disjoint frame inside `with_top_mut` works cleanly.
                        slot.with_frame(
                            Body {
                                depth: 99,
                                saw_return: false,
                                flags: 0,
                            },
                            || {
                                assert_eq!(slot.read_field(|inner| &inner.depth), Some(99));
                                assert!(slot.write_field(|inner| &mut inner.depth, 100));
                                assert_eq!(slot.read_field(|inner| &inner.depth), Some(100));
                            },
                        );
                        // `with_cleared` inside `with_top_mut` masks cleanly.
                        slot.with_cleared(|| {
                            assert!(slot.is_null());
                            assert_eq!(slot.read_field(|inner| &inner.depth), None);
                        });
                        b.flags
                    }),
                    Some(0xA5)
                );
                // Reentrant access while borrowed panics and recovers cleanly on unwind.
                let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let _ = slot.with_top_ref(|_| {
                        let _ = slot.write_field(|b| &mut b.saw_return, false);
                    });
                }))
                .is_err();
                assert!(panicked);
                let panicked2 = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let _ = slot.with_top_mut(|_| {
                        let _ = slot.top();
                    });
                }))
                .is_err();
                assert!(panicked2);
                assert_eq!(slot.read_field(|b| &b.saw_return), Some(true));
                77u32
            },
        );
        assert_eq!(ret, 77);
        assert_eq!(
            final_body,
            Body {
                depth: 5,
                saw_return: true,
                flags: 0xA5,
            }
        );
        assert!(slot.is_null());

        let (r0, out0) = slot.with_optional_frame_out(None, || {
            assert!(slot.is_null());
            11u32
        });
        assert_eq!((r0, out0), (11, None));
        let (r1, out1) = slot.with_optional_frame_out(
            Some(Body {
                depth: 3,
                saw_return: false,
                flags: 1,
            }),
            || {
                assert!(slot.write_field(|b| &mut b.depth, 9));
                12u32
            },
        );
        assert_eq!(r1, 12);
        assert_eq!(
            out1,
            Some(Body {
                depth: 9,
                saw_return: false,
                flags: 1,
            })
        );
        assert!(slot.is_null());

        let vslot = crate::storage_slot::StorageSlot::new(Vec::<u64>::new());
        vslot.reserve_len(12).unwrap();
        assert_eq!(vslot.len(), 0);
        for i in 0..12u64 {
            vslot.push(i * 3).unwrap();
        }
        assert_eq!(vslot.len(), 12);
        assert_eq!(vslot.at(11), 33);
    }

    #[test]
    fn scoped_mut_chain_all_ops_and_unwind_pass_miri() {
        use super::ScopedMutChain;
        use std::ops::ControlFlow;

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        struct Frame {
            id: u32,
            flag: bool,
            bits: u64,
        }

        let chain = ScopedMutChain::<Frame>::new();
        assert!(chain.is_null());
        assert_eq!(chain.top(), None);
        assert_eq!(chain.enclosing(), None);
        assert_eq!(chain.read_field(|f| &f.id), None);
        assert!(!chain.write_field(|f| &mut f.flag, true));
        assert_eq!(chain.modify_field(|f| &mut f.bits, |b| *b |= 1), None);
        assert_eq!(
            chain.for_each_frame(|_| ControlFlow::<u32>::Continue(())),
            None
        );

        let (_, outer) = chain.with_frame_out(
            Frame {
                id: 1,
                flag: false,
                bits: 0x10,
            },
            || {
                assert_eq!(chain.enclosing(), None);
                assert_eq!(chain.enclosing_field(|f| &f.id), None);
                assert!(chain.write_field(|f| &mut f.flag, true));
                // with_frame_if_null is a no-op when non-null.
                chain.with_frame_if_null(
                    || panic!("must not construct when non-null"),
                    || assert_eq!(chain.read_field(|f| &f.id), Some(1)),
                );

                let (_, mid) = chain.with_frame_out(
                    Frame {
                        id: 2,
                        flag: false,
                        bits: 0x20,
                    },
                    || {
                        assert_eq!(chain.enclosing().map(|f| f.id), Some(1));
                        assert_eq!(chain.enclosing_field(|f| &f.flag), Some(true));
                        assert_eq!(
                            chain.modify_field(
                                |f| &mut f.bits,
                                |b| {
                                    *b |= 0x04;
                                    *b
                                }
                            ),
                            Some(0x24)
                        );
                        chain.with_frame(
                            Frame {
                                id: 3,
                                flag: true,
                                bits: 0x30,
                            },
                            || {
                                // Walk full chain via for_each_frame & for_each_field.
                                let mut seen = Vec::new();
                                let stop = chain.for_each_frame(|f| {
                                    seen.push(f.id);
                                    ControlFlow::<u32>::Continue(())
                                });
                                assert_eq!(stop, None);
                                assert_eq!(seen, vec![3, 2, 1]);

                                let mut fields = Vec::new();
                                let found = chain.for_each_field(
                                    |f| &f.bits,
                                    |b| {
                                        fields.push(b);
                                        // Reentrant read/write inside `f` is sound!
                                        let _ = chain.read_field(|top| &top.id);
                                        if b == 0x24 {
                                            ControlFlow::Break(b)
                                        } else {
                                            ControlFlow::Continue(())
                                        }
                                    },
                                );
                                assert_eq!(found, Some(0x24));
                                assert_eq!(fields, vec![0x30, 0x24]);

                                // Isolated frame disconnects parent chain then restores on return.
                                let (_, iso) = chain.with_isolated_frame_out(
                                    Frame {
                                        id: 99,
                                        flag: false,
                                        bits: 0,
                                    },
                                    || {
                                        assert_eq!(chain.read_field(|f| &f.id), Some(99));
                                        assert_eq!(chain.enclosing(), None);
                                        assert_eq!(
                                            chain.for_each_field(|f| &f.id, ControlFlow::Break),
                                            Some(99)
                                        );
                                        assert!(chain.write_field(|f| &mut f.flag, true));
                                    },
                                );
                                assert!(iso.flag);
                                assert_eq!(chain.read_field(|f| &f.id), Some(3));
                                assert_eq!(chain.enclosing_field(|f| &f.id), Some(2));

                                // with_cleared + with_frame_if_null pushes when cleared.
                                chain.with_cleared(|| {
                                    assert!(chain.is_null());
                                    chain.with_frame_if_null(
                                        || Frame {
                                            id: 77,
                                            flag: true,
                                            bits: 7,
                                        },
                                        || {
                                            assert_eq!(chain.read_field(|f| &f.id), Some(77));
                                            assert_eq!(chain.enclosing(), None);
                                            assert!(chain.write_field(|f| &mut f.bits, 88));
                                            assert_eq!(chain.read_field(|f| &f.bits), Some(88));
                                        },
                                    );
                                    assert!(chain.is_null());
                                });
                                assert_eq!(chain.read_field(|f| &f.id), Some(3));
                            },
                        );

                        // Reentrant `with_frame` or `read_field` inside `with_top_mut` panics cleanly.
                        let reentered_frame =
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                let _ = chain.with_top_mut(|_| {
                                    chain.with_frame(
                                        Frame {
                                            id: 0,
                                            flag: false,
                                            bits: 0,
                                        },
                                        || (),
                                    );
                                });
                            }))
                            .is_err();
                        assert!(reentered_frame);
                        let reentered_proj =
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                let _ = chain.for_each_field(
                                    |f| {
                                        let _ = chain.write_field(|t| &mut t.flag, true);
                                        &f.id
                                    },
                                    |_| ControlFlow::<()>::Continue(()),
                                );
                            }))
                            .is_err();
                        assert!(reentered_proj);
                        assert_eq!(chain.read_field(|f| &f.id), Some(2));
                    },
                );
                assert_eq!(mid.bits, 0x24);
                chain.update_top(|f| f.bits |= 0x01);
            },
        );
        assert_eq!(
            outer,
            Frame {
                id: 1,
                flag: true,
                bits: 0x11,
            }
        );
        assert!(chain.is_null());

        // `with_optional_frame` pushes only for `Some` and restores cleanly.
        let r_none = chain.with_optional_frame(None, |pushed| {
            assert!(!pushed);
            assert!(chain.is_null());
            7u32
        });
        assert_eq!(r_none, 7);
        let r_some = chain.with_optional_frame(
            Some(Frame {
                id: 42,
                flag: true,
                bits: 9,
            }),
            |pushed| {
                assert!(pushed);
                assert_eq!(chain.read_field(|f| &f.id), Some(42));
                chain.write_field(|f| &mut f.bits, 99);
                assert_eq!(chain.read_field(|f| &f.bits), Some(99));
                8u32
            },
        );
        assert_eq!(r_some, 8);
        assert!(chain.is_null());

        // Panic unwind restores chain cleanly.
        chain.with_frame(
            Frame {
                id: 10,
                flag: false,
                bits: 0,
            },
            || {
                let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    chain.with_isolated_frame(
                        Frame {
                            id: 20,
                            flag: false,
                            bits: 0,
                        },
                        || panic!("unwind"),
                    );
                }))
                .is_err();
                assert!(unwound);
                assert_eq!(chain.read_field(|f| &f.id), Some(10));
            },
        );
        assert!(chain.is_null());
    }

    #[test]
    fn scoped_stack_chain_disjoint_borrows_and_unwind_pass_miri() {
        use super::ScopedStackChain;
        use std::num::NonZeroU32;

        let chain = ScopedStackChain::<Vec<u32>>::new();
        assert!(chain.is_empty());
        assert_eq!(chain.top_id(), None);
        assert_eq!(chain.with_id_mut(NonZeroU32::MIN, |v| v.len()), None);

        let (ret, outer_vec) = chain.with_frame_out(vec![1], |id1| {
            assert_eq!(chain.top_id(), Some(id1));
            let (_, inner_vec) = chain.with_frame_out(vec![10], |id2| {
                assert_ne!(id1, id2);
                assert_eq!(chain.top_id(), Some(id2));

                // Simultaneous mutable borrows of disjoint active frames in BOTH orders!
                let sum = chain.with_id_mut(id2, |v2| {
                    v2.push(20);
                    let outer_sum = chain
                        .with_id_mut(id1, |v1| {
                            v1.push(2);
                            // Push a third nested frame while BOTH id1 and id2 are borrowed!
                            chain.with_frame(vec![100], |id3| {
                                assert_eq!(
                                    chain.with_id_mut(id3, |v3| {
                                        v3.push(200);
                                        v3.iter().sum::<u32>()
                                    }),
                                    Some(300)
                                );
                                // Reentering borrowed id1 or id2 from inside id3 panics cleanly!
                                assert!(
                                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                        let _ = chain.with_id_mut(id1, |_| ());
                                    }))
                                    .is_err()
                                );
                                assert!(
                                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                        let _ = chain.with_id_ref(id2, |_| ());
                                    }))
                                    .is_err()
                                );
                            });
                            v1.iter().sum::<u32>()
                        })
                        .unwrap();
                    outer_sum + v2.iter().sum::<u32>()
                });
                assert_eq!(sum, Some(33));

                // Reverse order: borrow outer id1, then inner id2.
                assert_eq!(
                    chain.with_id_mut(id1, |v1| {
                        v1.push(3);
                        chain.with_top_mut(|v2| {
                            v2.push(30);
                            v2.len()
                        })
                    }),
                    Some(Some(3))
                );
                assert_eq!(
                    chain.with_id_ref(id2, |v| v.clone()),
                    Some(vec![10, 20, 30])
                );
            });
            assert_eq!(inner_vec, vec![10, 20, 30]);
            // Stale id2 is gone after inner frame unlinks.
            assert_eq!(
                chain.with_id_mut(NonZeroU32::new(2).unwrap(), |v| v.len()),
                None
            );

            // Panic unwind unlinks frame and clears borrow bit cleanly.
            let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = chain.with_id_mut(id1, |v1| {
                    v1.push(4);
                    chain.with_frame(vec![99], |id_tmp| {
                        let _ = chain.with_id_mut(id_tmp, |vt| {
                            vt.push(100);
                            panic!("unwind");
                        });
                    });
                });
            }))
            .is_err();
            assert!(unwound);
            assert_eq!(chain.top_id(), Some(id1));
            assert_eq!(
                chain.with_id_ref(id1, |v| v.clone()),
                Some(vec![1, 2, 3, 4])
            );
            55u32
        });
        assert_eq!(ret, 55);
        assert_eq!(outer_vec, vec![1, 2, 3, 4]);
        assert!(chain.is_empty());
    }
}
