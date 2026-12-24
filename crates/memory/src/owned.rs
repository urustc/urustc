//! Fallible new/delete ownership. Moving an owner never borrows its pointee;
//! cached raw identities survive container relocation just as unique_ptr does.

use super::BadAlloc;
use std::alloc::{Layout, alloc, dealloc};

pub struct Owned<T> {
    pointer: *mut T,
}

// SAFETY: this is the sole owner of its T, as Box is; moving or sharing the
// owner moves or shares T.
unsafe impl<T: Send> Send for Owned<T> {}
// SAFETY: as above; safe code reads T through a shared owner and nothing more.
unsafe impl<T: Sync> Sync for Owned<T> {}

impl<T> Owned<T> {
    pub fn try_new_with<E: From<BadAlloc>>(
        constructor: impl FnOnce() -> Result<T, E>,
    ) -> Result<Self, E> {
        assert!(std::mem::size_of::<T>() != 0);
        let layout = Layout::new::<T>();
        // SAFETY: nonzero Layout::new matches T's size/alignment. The raw
        // allocation is uniquely owned by the guard until initialized below.
        let pointer = unsafe { alloc(layout) }.cast::<T>();
        if pointer.is_null() {
            return Err(BadAlloc.into());
        }
        struct Storage<T>(*mut T);
        impl<T> Drop for Storage<T> {
            fn drop(&mut self) {
                // SAFETY: this guard owns the nonnull uninitialized allocation
                // and never drops T. Layout matches the original allocation.
                unsafe { dealloc(self.0.cast(), Layout::new::<T>()) };
            }
        }
        let storage = Storage(pointer);
        let value = constructor()?;
        // SAFETY: pointer is aligned, uniquely owned, and has room for T. No
        // reference or initialized value exists there before this single write.
        unsafe { pointer.write(value) };
        std::mem::forget(storage);
        Ok(Self { pointer })
    }

    pub fn as_ptr(&self) -> *mut T {
        self.pointer
    }

    pub fn get(&self) -> &T {
        // SAFETY: successful construction initialized one T in this owner's
        // allocation, which lives until drop. The shared borrow of the owner
        // excludes drop and get_mut for the reference's lifetime.
        unsafe { &*self.pointer }
    }

    pub fn get_mut(&mut self) -> &mut T {
        // SAFETY: as in get; the exclusive borrow of the sole owner excludes
        // every other safe access to T for the reference's lifetime.
        unsafe { &mut *self.pointer }
    }

    pub fn into_raw(self) -> *mut T {
        let pointer = self.pointer;
        std::mem::forget(self);
        pointer
    }

    /// # Safety
    /// pointer must have come from into_raw for this T and not have been
    /// freed or reconstructed since. All conflicting borrows must have ended.
    pub unsafe fn from_raw(pointer: *mut T) -> Self {
        Self { pointer }
    }
}

impl<T> Drop for Owned<T> {
    fn drop(&mut self) {
        // SAFETY: successful construction initialized exactly one T in this
        // owned allocation. Raw users must end every borrow/access before
        // owner destruction. No owner copy or independent deletion is possible.
        unsafe {
            std::ptr::drop_in_place(self.pointer);
            dealloc(self.pointer.cast(), Layout::new::<T>());
        }
    }
}

/// Append-only collection of heap-allocated `Owned<T>` records with exact
/// `Vec<Owned<T>>` layout (24 bytes). Because entries are heap-pinned and
/// never removed or mutably borrowed until this pool drops, references lent
/// by `push` and `get` stay valid across subsequent `push` reallocations.
#[repr(transparent)]
pub struct MonotonicOwnedVec<T>(std::cell::UnsafeCell<Vec<Owned<T>>>);

const _: () = assert!(size_of::<MonotonicOwnedVec<u64>>() == size_of::<Vec<Owned<u64>>>());

impl<T> MonotonicOwnedVec<T> {
    #[inline(always)]
    pub const fn new() -> Self {
        Self(std::cell::UnsafeCell::new(Vec::new()))
    }

    /// Appends a heap-owned record and returns a shared reference to it that
    /// remains valid until this pool is dropped.
    #[inline(always)]
    pub fn push(&self, value: Owned<T>) -> Result<&T, BadAlloc> {
        let ptr = value.as_ptr();
        // SAFETY: this pool never exposes `&Vec` or `&mut Vec` across any
        // external code. Pushing moves only the pointer word and invokes at
        // most the global allocator, leaving every existing heap-allocated T
        // stationary and unborrowed by the Vec buffer.
        unsafe {
            super::vector::push(&mut *self.0.get(), value)?;
            Ok(&*ptr)
        }
    }

    /// Appends a heap-owned record, preserving C++ `emplace_back(new T(...))`
    /// OOM semantics where a failed vector growth leaks the raw allocation.
    #[inline(always)]
    pub fn push_leaking_on_oom(&self, value: Owned<T>) -> Result<&T, BadAlloc> {
        // SAFETY: same as `push`: no other reference to the Vec header exists,
        // and growth invokes at most the global allocator.
        let vec = unsafe { &mut *self.0.get() };
        if let Err(error) = super::vector::reserve_one(vec) {
            std::mem::forget(value);
            return Err(error);
        }
        let ptr = value.as_ptr();
        vec.push(value);
        // SAFETY: the heap-allocated T stays live, unmoved, and shareable for
        // the lifetime of `&self`.
        Ok(unsafe { &*ptr })
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        // SAFETY: no mutable reference to the Vec header is live outside push.
        unsafe { (*self.0.get()).len() }
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline(always)]
    pub fn get(&self, index: usize) -> Option<&T> {
        // SAFETY: no mutable reference to the Vec header is live; the pointer
        // is copied out before the temporary Vec header read ends, and the
        // heap-allocated T lives until this pool drops.
        let ptr = unsafe { (&*self.0.get()).get(index).map(Owned::as_ptr)? };
        // SAFETY: the heap-allocated T stays live, unmoved, and shareable for
        // the lifetime of `&self`.
        Some(unsafe { &*ptr })
    }
}

impl<T> Default for MonotonicOwnedVec<T> {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod monotonic_owned_vec_tests {
    use super::{MonotonicOwnedVec, Owned};

    #[test]
    fn references_survive_vector_reallocation() {
        let pool = MonotonicOwnedVec::<u64>::new();
        let first = pool
            .push(Owned::try_new_with(|| Ok::<_, crate::BadAlloc>(100)).unwrap())
            .unwrap();
        let mut refs = vec![first];
        for i in 1..64u64 {
            let r = pool
                .push(Owned::try_new_with(|| Ok::<_, crate::BadAlloc>(100 + i)).unwrap())
                .unwrap();
            refs.push(r);
        }
        assert_eq!(pool.len(), 64);
        assert_eq!(*first, 100);
        for (i, r) in refs.iter().enumerate() {
            assert_eq!(**r, 100 + i as u64);
            assert_eq!(pool.get(i), Some(*r));
        }
        assert_eq!(pool.get(64), None);
    }
}

pub mod probe_allocator {
    //! Validation-only global allocator for the fault-injecting probes under
    //! `crates/driver/examples/`. Its one `GlobalAlloc` implementation forwards every
    //! admitted request to `System` with the caller's layout; each probe supplies
    //! only a safe [`AllocationPolicy`] that counts, records or refuses requests.
    //! The compiler and tools never install it. It lives in the library rather
    //! than beside the probes because validation scripts copy probe sources into
    //! standalone crates, where a relative module path would not resolve.
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::marker::PhantomData;

    /// Safe hooks that [`ProbeAllocator`] consults around each `System` request.
    /// They receive layouts and pointer values only, never access to storage.
    pub trait AllocationPolicy {
        /// Runs first for every allocation request, including those made by the
        /// default `alloc_zeroed` and `realloc`. Returning false refuses it: the
        /// allocator returns null without asking `System`.
        fn allocate(layout: Layout) -> bool;

        /// Runs after `System` answers an admitted request, with its result
        /// (null when `System` itself failed).
        fn allocated(_layout: Layout, _pointer: *mut u8) {}

        /// Runs before each release, while `pointer` is still allocated.
        fn deallocate(_pointer: *mut u8, _layout: Layout) {}
    }

    /// `System` storage governed by policy `P`, for a probe's
    /// `#[global_allocator]` static.
    pub struct ProbeAllocator<P>(PhantomData<fn() -> P>);

    impl<P> Default for ProbeAllocator<P> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl<P> ProbeAllocator<P> {
        pub const fn new() -> Self {
            Self(PhantomData)
        }
    }

    /// Aborts when dropped. Armed around a policy hook, it turns a panic that
    /// would unwind out of the global allocator into a process abort.
    struct AbortOnUnwind;

    impl Drop for AbortOnUnwind {
        #[inline]
        fn drop(&mut self) {
            std::process::abort();
        }
    }

    #[inline]
    fn without_unwind<R>(hook: impl FnOnce() -> R) -> R {
        let guard = AbortOnUnwind;
        let result = hook();
        std::mem::forget(guard);
        result
    }

    // SAFETY: every non-null pointer `alloc` returns comes from `System.alloc`
    // with the caller's layout, and `dealloc` gives that pointer and layout back
    // to `System` unchanged. A refused request returns null, which `GlobalAlloc`
    // allows for failure and which transfers no storage. The policy hooks are safe
    // code that see only layouts and pointer values, and `without_unwind` aborts
    // instead of letting one unwind out of the allocator. `alloc_zeroed` and
    // `realloc` keep the trait's defaults, which use only these two methods.
    unsafe impl<P: AllocationPolicy> GlobalAlloc for ProbeAllocator<P> {
        /// # Safety
        /// GlobalAlloc's contract: layout has nonzero size. The result is null or
        /// a fresh System block for that layout.
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            if !without_unwind(|| P::allocate(layout)) {
                return std::ptr::null_mut();
            }
            // SAFETY: the GlobalAlloc caller supplies a layout of nonzero size.
            let pointer = unsafe { System.alloc(layout) };
            without_unwind(|| P::allocated(layout, pointer));
            pointer
        }

        /// # Safety
        /// GlobalAlloc's contract: pointer is a live block this allocator
        /// returned for layout, released once.
        unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
            without_unwind(|| P::deallocate(pointer, layout));
            // SAFETY: the GlobalAlloc caller passes, once, a block this allocator
            // returned together with the layout it was requested with; every such
            // block came from `System.alloc` with that same layout.
            unsafe { System.dealloc(pointer, layout) }
        }
    }
}
