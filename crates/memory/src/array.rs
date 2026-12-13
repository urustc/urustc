//! C++ fixed-array ownership: contiguous logical elements, reverse destruction.
//! Rust arrays destroy elements from first to last. ManuallyDrop retains the
//! original layout and indexing while this owner supplies the source drop order.
use std::mem::{ManuallyDrop, MaybeUninit};
use std::ops::{Deref, DerefMut};

#[repr(transparent)]
pub struct CppArray<T, const N: usize> {
    elements: ManuallyDrop<[T; N]>,
}
impl<T, const N: usize> CppArray<T, N> {
    pub fn new(elements: [T; N]) -> Self {
        Self {
            elements: ManuallyDrop::new(elements),
        }
    }
}
impl<T, const N: usize> Deref for CppArray<T, N> {
    type Target = [T; N];
    fn deref(&self) -> &Self::Target {
        &self.elements
    }
}
impl<T, const N: usize> DerefMut for CppArray<T, N> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.elements
    }
}
impl<T, const N: usize> Drop for CppArray<T, N> {
    fn drop(&mut self) {
        let elements = self.elements.as_mut_ptr();
        for i in (0..N).rev() {
            // SAFETY: new transfers exactly N initialized elements into the
            // sole non-Copy owner. Deref borrows cannot outlive this destruction.
            // Every element is dropped once, in reverse index order; ManuallyDrop
            // prevents a second automatic array drop. Pinned uses have nonthrowing
            // destructors. An unexpected panic can leak the unvisited prefix,
            // but cannot reobserve or double-drop the already destroyed suffix.
            // Derive the element pointer before any destruction; never reborrow
            // the array after a destructor may have invalidated its element.
            unsafe {
                std::ptr::drop_in_place(elements.add(i));
            }
        }
    }
}

/// A fixed C-layout record whose published prefix is initialized. Unused
/// slots keep their bytes when the published length is cleared.
#[repr(C)]
pub struct CopyPrefix<T: Copy, const N: usize> {
    len: u32,
    slots: [MaybeUninit<T>; N],
}

impl<T: Copy, const N: usize> CopyPrefix<T, N> {
    pub const fn new() -> Self {
        const {
            assert!(N <= u32::MAX as usize);
        }
        Self {
            len: 0,
            slots: [MaybeUninit::uninit(); N],
        }
    }

    pub fn len(&self) -> u32 {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    pub fn push(&mut self, value: T) {
        self.slots[self.len as usize].write(value);
        self.len = self.len.wrapping_add(1);
    }

    pub fn as_slice(&self) -> &[T] {
        // SAFETY: push and set_written initialize all slots before publishing
        // their count. Clearing never extends the visible prefix.
        unsafe { self.slots[..self.len as usize].assume_init_ref() }
    }

    pub fn as_mut_slice(&mut self) -> &mut [T] {
        // SAFETY: as in as_slice. This exclusive borrow cannot alter len
        // or deinitialize any element of the prefix.
        unsafe { self.slots[..self.len as usize].assume_init_mut() }
    }

    pub fn write_slots(&mut self, values: [T; N]) {
        self.slots = values.map(MaybeUninit::new);
    }

    pub fn set_written(&mut self, values: [T; N], used: u32) {
        assert!((used as usize) <= N);
        self.write_slots(values);
        self.len = used;
    }

    /// Observation of the physical fields without asserting that the
    /// inactive tail is initialized. Mainly used by layout probes.
    pub fn slots(&self) -> &[MaybeUninit<T>; N] {
        &self.slots
    }
}

impl<T: Copy, const N: usize> Default for CopyPrefix<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod prefix_tests {
    use super::CopyPrefix;

    #[test]
    fn publishes_only_written_slots() {
        let mut parts = CopyPrefix::<u32, 2>::new();
        assert!(parts.is_empty());
        parts.write_slots([3, 5]);
        assert!(parts.as_slice().is_empty());
        parts.push(8);
        assert_eq!(parts.as_slice(), &[8]);
        parts.push(13);
        parts.as_mut_slice()[1] = 21;
        assert_eq!(parts.as_slice(), &[8, 21]);
        parts.clear();
        assert!(parts.as_mut_slice().is_empty());
        parts.set_written([34, 55], 1);
        assert_eq!(parts.len(), 1);
        assert_eq!(parts.as_slice(), &[34]);
    }
}
