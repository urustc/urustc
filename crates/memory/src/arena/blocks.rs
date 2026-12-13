//! Translation of dev/src/support/memory/arena.cpp.

use super::BadAlloc;
use super::arena_h::{Arena, Block, Mark};
use std::alloc::{Layout, alloc, dealloc};
use std::mem::{align_of, size_of};

const FIRST_BLOCK_SIZE: usize = 16 * 1024;
const MAX_BLOCK_GROWTH: usize = 8 * 1024 * 1024;

impl Drop for Arena {
    fn drop(&mut self) {
        while !self.head_.is_null() {
            // SAFETY: head_ is an exclusively owned live block created by
            // allocate_slow. Read its link/size before freeing, using the exact
            // allocation layout. Arena elements have no destructors to run.
            unsafe {
                let next = (*self.head_).next;
                let layout =
                    Layout::from_size_align_unchecked((*self.head_).size, align_of::<u128>());
                dealloc(self.head_.cast::<u8>(), layout);
                self.head_ = next;
            }
        }
    }
}

impl Arena {
    #[cold]
    #[inline(never)]
    pub(super) fn allocate_slow(
        &mut self,
        size: usize,
        alignment: usize,
    ) -> Result<*mut u8, BadAlloc> {
        assert!(
            !self.is_discard_locked(),
            "cannot allocate permanent arena object during active DiscardScope"
        );
        let mut block_size = if self.bytes_reserved_ == 0 {
            FIRST_BLOCK_SIZE
        } else {
            self.bytes_reserved_
        };
        if block_size > MAX_BLOCK_GROWTH {
            block_size = MAX_BLOCK_GROWTH;
        }
        let Some(needed) = size_of::<Block>()
            .checked_add(size)
            .and_then(|n| n.checked_add(alignment))
        else {
            std::hint::cold_path();
            return Err(BadAlloc);
        };
        if block_size < needed {
            block_size = needed;
        }
        let Ok(layout) = Layout::from_size_align(block_size, align_of::<u128>()) else {
            std::hint::cold_path();
            return Err(BadAlloc);
        };
        // SAFETY: layout is nonzero and valid. Allocation has malloc-equivalent
        // alignment on the pinned host; null is checked before any access.
        let block = unsafe { alloc(layout).cast::<Block>() };
        if block.is_null() {
            return Err(BadAlloc);
        }
        // SAFETY: fresh storage fits and aligns Block and contains no live
        // references. All cursor arithmetic stays in this allocation, whose
        // ownership is transferred to head_ until rewind or Drop frees it.
        unsafe {
            block.write(Block {
                next: self.head_,
                size: block_size,
            });
            self.head_ = block;
            self.bytes_reserved_ = self.bytes_reserved_.wrapping_add(block_size);
            self.next_ = block.add(1).cast::<u8>();
            self.limit_ = block.cast::<u8>().add(block_size);
        }
        self.allocate(size, alignment)
    }

    /// # Safety
    /// mark must come from this arena and remain reachable (no rewind past it).
    /// No references into later allocations may remain, and later raw pointers
    /// must never be dereferenced, including those in the retained block's tail.
    pub unsafe fn rewind(&mut self, mark: &Mark) {
        while self.head_ != mark.head {
            // SAFETY: caller guarantees mark is reachable in this arena's live
            // block chain and that discarded allocations are no longer used.
            // Read metadata before freeing with the original allocation layout.
            unsafe {
                let next = (*self.head_).next;
                self.bytes_reserved_ = self.bytes_reserved_.wrapping_sub((*self.head_).size);
                let layout =
                    Layout::from_size_align_unchecked((*self.head_).size, align_of::<u128>());
                dealloc(self.head_.cast::<u8>(), layout);
                self.head_ = next;
            }
        }
        self.next_ = mark.next;
        self.limit_ = mark.limit;
    }
}
