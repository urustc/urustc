//! A pointer-sized nullable unique owner, as in std::unique_ptr<T>. Option of
//! the existing raw-pointer Owned has no null niche and would change records
//! and vector allocation sizes. Moves transfer this owner without moving T.

use super::owned::Owned;
use std::ptr;

#[repr(transparent)]
pub struct NullableOwned<T> {
    pointer: *mut T,
}

// SAFETY: this is the sole owner of its T, as Option<Box> is; moving or
// sharing the owner moves or shares T.
unsafe impl<T: Send> Send for NullableOwned<T> {}
// SAFETY: as above; safe code reads T through a shared owner and nothing more.
unsafe impl<T: Sync> Sync for NullableOwned<T> {}

impl<T> Default for NullableOwned<T> {
    fn default() -> Self {
        Self {
            pointer: ptr::null_mut(),
        }
    }
}

impl<T> NullableOwned<T> {
    pub fn as_ptr(&self) -> *mut T {
        self.pointer
    }

    pub fn is_null(&self) -> bool {
        self.pointer.is_null()
    }

    pub fn get(&self) -> Option<&T> {
        // SAFETY: A nonnull pointer owns an initialized T from Owned. The
        // shared borrow keeps this owner alive and prevents reset until the
        // returned reference expires, with no writes through this access.
        unsafe { self.pointer.as_ref() }
    }

    pub fn get_mut(&mut self) -> Option<&mut T> {
        // SAFETY: A nonnull pointer owns an initialized T from Owned. The
        // exclusive borrow of this sole owner excludes reset, drop and every
        // other safe access to T until the returned reference expires.
        unsafe { self.pointer.as_mut() }
    }

    pub fn reset(&mut self, value: Option<Owned<T>>) {
        let replacement = Self {
            pointer: value.map_or(ptr::null_mut(), Owned::into_raw),
        };
        // Publish the replacement before destroying the previous pointee.
        drop(std::mem::replace(self, replacement));
    }

    pub fn take(&mut self) -> Option<Owned<T>> {
        let pointer = std::mem::replace(&mut self.pointer, ptr::null_mut());
        if pointer.is_null() {
            None
        } else {
            // SAFETY: only Owned::into_raw publishes a nonnull pointer here,
            // transferring its one allocation and initialized T to this owner.
            // Taking clears `self.pointer` to null first so ownership transfers
            // once without double-drop or aliasing.
            Some(unsafe { Owned::from_raw(pointer) })
        }
    }
}

impl<T> Drop for NullableOwned<T> {
    fn drop(&mut self) {
        if !self.pointer.is_null() {
            // SAFETY: only Owned::into_raw publishes a nonnull pointer here,
            // transferring its one allocation and initialized T to this owner.
            // No copying or independent deletion is exposed; caller raw accesses
            // must end before reset/drop. Reconstituting once releases T and
            // its exact Layout through the existing Owned destructor.
            drop(unsafe { Owned::from_raw(self.pointer) });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::NullableOwned;
    use crate::owned::Owned;
    use std::cell::Cell;

    struct Tracked<'a> {
        value: u32,
        drops: &'a Cell<u32>,
    }

    impl Drop for Tracked<'_> {
        fn drop(&mut self) {
            self.drops.set(self.drops.get() + 1);
        }
    }

    #[test]
    fn take_transfers_ownership_and_clears_slot() {
        let drops = Cell::new(0);
        let mut slot = NullableOwned::<Tracked<'_>>::default();
        assert!(slot.is_null());
        assert!(slot.take().is_none());

        let owned = Owned::try_new_with::<crate::BadAlloc>(|| {
            Ok(Tracked {
                value: 42,
                drops: &drops,
            })
        })
        .unwrap();
        slot.reset(Some(owned));
        assert!(!slot.is_null());
        assert_eq!(slot.get().unwrap().value, 42);
        slot.get_mut().unwrap().value = 99;

        let taken = slot.take().unwrap();
        assert!(slot.is_null());
        assert!(slot.get().is_none());
        assert!(slot.take().is_none());
        assert_eq!(drops.get(), 0);
        assert_eq!(taken.get().value, 99);

        // Dropping the emptied slot must not drop the taken object.
        drop(slot);
        assert_eq!(drops.get(), 0);

        // Dropping the taken Owned drops the object exactly once.
        drop(taken);
        assert_eq!(drops.get(), 1);
    }
}
