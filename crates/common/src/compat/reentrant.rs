//! Compiler-specific member adapters built on the shared memory leaf.

pub use urc_memory::storage_slot::reentrant::*;

use super::storage_slot::StorageSlot;

#[repr(transparent)]
pub struct Slot<T>(StorageSlot<T>);

impl<T> Slot<T> {
    #[inline(always)]
    pub const fn new(value: T) -> Self {
        Self(StorageSlot::new(value))
    }

    /// The member's address. Dereferencing it must exclude any conflicting
    /// access by the compiler, including reentry into this member.
    #[inline(always)]
    pub const fn raw(&self) -> *mut T {
        self.0.raw()
    }

    #[inline(always)]
    pub fn get_mut(&mut self) -> &mut T {
        self.0.get_mut()
    }
}

impl<T> std::ops::Deref for Slot<T> {
    type Target = StorageSlot<T>;

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: super::zeroed::Zeroed> super::zeroed::Zeroed for Slot<T> {
    const ZEROED: Self = Self::new(T::ZEROED);
}
