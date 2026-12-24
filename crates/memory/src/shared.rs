// SPDX-License-Identifier: Apache-2.0
//! Reference-counted owners with the request sequences of the two C++
//! shared-owner constructions:
//!
//! * `Shared<T>` models `std::shared_ptr<T>(new T)`: the object is requested
//!   first and built, then a separate 24-byte control block is requested. The
//!   value is the object pointer and the control pointer, both null when empty.
//! * `InplaceShared<T>` models `std::make_shared<T>()`: one request holds the
//!   counts and then T. The value is a single non-null pointer.
//!
//! The counts are atomic, so owners on several threads may share an object that
//! those threads may use.

use super::BadAlloc;
use super::owned::Owned;
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicI32, Ordering, fence};

/// Counts one more owner. The caller is an owner, so the count is positive
/// and the object stays live meanwhile.
fn retain(strong: &AtomicI32) {
    let count = strong.fetch_add(1, Ordering::Relaxed);
    if count <= 0 || count == i32::MAX {
        std::process::abort();
    }
}

/// Counts one owner less; whether it was the last. Everything the other
/// owners did with the object then happened before this returns.
fn release(strong: &AtomicI32) -> bool {
    let last = strong.fetch_sub(1, Ordering::Release) == 1;
    if last {
        fence(Ordering::Acquire);
    }
    last
}

/// The control block of `Shared<T>`, laid out as the C++ one: a dispatch
/// word, the strong count, the weak count and the object pointer.
#[repr(C)]
struct Control {
    /// The C++ dispatch-table word. It is never read, so it is left unwritten.
    _dispatch: MaybeUninit<usize>,
    strong: AtomicI32,
    /// Starts at 1 and never changes, so it is never read.
    _weak: i32,
    /// The owned object, recorded as in the C++ block; drops use the owner's
    /// own copy of the pointer.
    _object: *mut u8,
}

const _: () = assert!(std::mem::size_of::<Control>() == crate::host_layout(16, 24));
const _: () = assert!(std::mem::align_of::<Control>() == size_of::<usize>());

/// Invariant: either both pointers are null, or `control` came from
/// `Owned::<Control>::into_raw`, is live, and its strong count includes this
/// owner, and `object` came from `Owned::into_raw` and holds a live T. Every owner sharing a control
/// block has the same object pointer.
pub struct Shared<T> {
    // A const pointer keeps the owner covariant in T, like PhantomData<T>.
    object: *const T,
    control: *mut Control,
    _owns: PhantomData<T>,
}

// SAFETY: owners on several threads read one T, so T is Sync, and the last of
// them drops it, so T is Send; the count is atomic. The object is reached
// mutably only by the sole owner.
unsafe impl<T: Send + Sync> Send for Shared<T> {}
// SAFETY: as for Send; a shared owner gives out only &T and further owners.
unsafe impl<T: Send + Sync> Sync for Shared<T> {}

impl<T> Default for Shared<T> {
    fn default() -> Self {
        Self {
            object: std::ptr::null(),
            control: std::ptr::null_mut(),
            _owns: PhantomData,
        }
    }
}

impl<T> Shared<T> {
    /// Requests T's storage, runs `constructor` (releasing the storage if it
    /// fails), then requests the control block. If that request fails, the
    /// new object is dropped and its storage released.
    pub fn try_new_with<E: From<BadAlloc>>(
        constructor: impl FnOnce() -> Result<T, E>,
    ) -> Result<Self, E> {
        let object = Owned::try_new_with(constructor)?;
        let control = Owned::try_new_with(|| {
            Ok::<_, BadAlloc>(Control {
                _dispatch: MaybeUninit::uninit(),
                strong: AtomicI32::new(1),
                _weak: 1,
                _object: object.as_ptr().cast(),
            })
        });
        let Ok(control) = control else {
            drop(object);
            return Err(BadAlloc.into());
        };
        Ok(Self {
            object: object.into_raw().cast_const(),
            control: control.into_raw(),
            _owns: PhantomData,
        })
    }

    fn control(&self) -> Option<&Control> {
        // SAFETY: by the type invariant a non-null control block is live
        // while this owner is. Its count is only changed as an atomic.
        unsafe { self.control.as_ref() }
    }

    pub fn as_ptr(&self) -> *mut T {
        self.object.cast_mut()
    }

    pub fn is_null(&self) -> bool {
        self.object.is_null()
    }

    /// Releases this owner's share, as Drop does, and leaves it empty.
    pub fn reset(&mut self) {
        drop(std::mem::take(self));
    }

    pub fn get(&self) -> Option<&T> {
        // SAFETY: a non-null object is live while any owner is; this borrow
        // keeps this owner alive. Safe code reaches the object mutably only
        // through get_mut, which requires this to be the sole owner.
        unsafe { self.object.as_ref() }
    }

    /// The object, only while this is its sole strong owner.
    pub fn get_mut(&mut self) -> Option<&mut T> {
        // Acquire: the owners there were have finished with the object.
        if self.control()?.strong.load(Ordering::Acquire) != 1 {
            return None;
        }
        // SAFETY: the object is live, and no other owner exists, so the
        // exclusive borrow of this one excludes every other safe access.
        unsafe { self.object.cast_mut().as_mut() }
    }
}

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        if let Some(control) = self.control() {
            retain(&control.strong);
        }
        Self {
            object: self.object,
            control: self.control,
            _owns: PhantomData,
        }
    }
}

impl<T> Drop for Shared<T> {
    /// The last owner drops the object, releases its storage, and then
    /// releases the control block.
    fn drop(&mut self) {
        let Some(control) = self.control() else {
            return;
        };
        if !release(&control.strong) {
            return;
        }
        // SAFETY: this was the last strong owner, so nothing else reaches
        // the object or the control block. Both came from Owned::into_raw,
        // for T and for Control, and neither has been reconstructed since.
        // The object goes first: its drop and release, then the block's.
        unsafe {
            drop(Owned::from_raw(self.object.cast_mut()));
            drop(Owned::from_raw(self.control));
        }
    }
}

/// The single block of `InplaceShared<T>`, laid out as the C++ one: a
/// dispatch word, the strong count, the weak count, then T at its alignment.
/// A 40-byte T gives a 56-byte block.
#[repr(C)]
struct Inplace<T> {
    /// The C++ dispatch-table word. It is never read, so it is left unwritten.
    _dispatch: MaybeUninit<usize>,
    strong: AtomicI32,
    /// Starts at 1 and never changes, so it is never read.
    _weak: i32,
    value: T,
}

/// Invariant: `block` came from `Owned::<Inplace<T>>::into_raw`, is live,
/// and its strong count includes this owner.
pub struct InplaceShared<T> {
    block: NonNull<Inplace<T>>,
    _owns: PhantomData<T>,
}

// SAFETY: as for Shared: T may be read from and dropped on any owner's
// thread, and the count is atomic.
unsafe impl<T: Send + Sync> Send for InplaceShared<T> {}
// SAFETY: as for Send; a shared owner gives out only &T and further owners.
unsafe impl<T: Send + Sync> Sync for InplaceShared<T> {}

impl<T> InplaceShared<T> {
    /// Requests the block, then runs `constructor`; if it fails, the block
    /// is released.
    pub fn try_new_with<E: From<BadAlloc>>(
        constructor: impl FnOnce() -> Result<T, E>,
    ) -> Result<Self, E> {
        let block = Owned::try_new_with(|| {
            Ok::<_, E>(Inplace {
                _dispatch: MaybeUninit::uninit(),
                strong: AtomicI32::new(1),
                _weak: 1,
                value: constructor()?,
            })
        })?;
        // into_raw never returns null for a successfully built owner.
        let block = NonNull::new(block.into_raw()).unwrap_or_else(|| std::process::abort());
        Ok(Self {
            block,
            _owns: PhantomData,
        })
    }

    fn inner(&self) -> &Inplace<T> {
        // SAFETY: by the type invariant the block is live and initialized
        // while this owner is. The count is only changed as an atomic,
        // and the value is reached only through shared references.
        unsafe { self.block.as_ref() }
    }
}

impl<T> std::ops::Deref for InplaceShared<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.inner().value
    }
}

impl<T> Clone for InplaceShared<T> {
    fn clone(&self) -> Self {
        retain(&self.inner().strong);
        Self {
            block: self.block,
            _owns: PhantomData,
        }
    }
}

impl<T> Drop for InplaceShared<T> {
    /// The last owner drops T and then releases the block.
    fn drop(&mut self) {
        if !release(&self.inner().strong) {
            return;
        }
        // SAFETY: this was the last owner, so nothing else reaches the
        // block, which came from Owned::into_raw for Inplace<T> and has not
        // been reconstructed since.
        drop(unsafe { Owned::from_raw(self.block.as_ptr()) });
    }
}

const _: () = assert!(std::mem::size_of::<InplaceShared<[u64; 5]>>() == size_of::<usize>());
const _: () = assert!(std::mem::size_of::<Option<InplaceShared<[u64; 5]>>>() == size_of::<usize>());
const _: () = assert!(std::mem::size_of::<Inplace<[u64; 5]>>() == 56);
const _: () = assert!(std::mem::size_of::<Shared<[u64; 5]>>() == 2 * size_of::<usize>());
