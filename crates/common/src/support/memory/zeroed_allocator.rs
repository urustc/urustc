//! Translation of dev/src/support/memory/zeroed_allocator.h.

pub use crate::compat::zeroed_slots::ZeroedAllocator;

// rebind<U>::other is ZeroedAllocator<U>; from_other retains the empty state.
pub fn allocator_equal<T, U>(_: &ZeroedAllocator<T>, _: &ZeroedAllocator<U>) -> bool {
    true
}

pub fn allocator_not_equal<T, U>(_: &ZeroedAllocator<T>, _: &ZeroedAllocator<U>) -> bool {
    false
}
