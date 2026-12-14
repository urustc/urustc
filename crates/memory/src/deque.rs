// SPDX-License-Identifier: Apache-2.0
//! A double-ended queue of fixed-size blocks with the geometry, request order
//! and destruction order of the pinned C++ library's `std::deque`.
//!
//! Each block holds `BLOCK` elements and is one request; a map of block
//! pointers is another. Map slots `start..=finish` hold live blocks. `first`
//! is the front element's offset in the start block and `last` the offset one
//! past the back element in the finish block, with `last <= BLOCK - 1`: filling
//! a block's final slot always appends a fresh, empty finish block. Elements
//! never move, so the pointers handed out stay valid until their element is
//! removed or the deque is dropped.
//!
//! Invariant (M): the map is a `Vec` whose length stays 0; its capacity is the
//! slot count. Slots `start..=finish` hold live block pointers written since
//! the map was obtained, and no other slot is ever read, so the map is never
//! filled. Elements occupy exactly the positions from (start, first) up to,
//! but not including, (finish, last).

use super::{BadAlloc, RuntimeError, byte_string::StringError};
use std::alloc::{Layout, alloc, dealloc};
use std::ptr;

/// Slots of the first map; its block goes in slot `(8 - 1) / 2`.
const INITIAL_SLOTS: usize = 8;
const INITIAL_SLOT: usize = (INITIAL_SLOTS - 1) / 2;

pub struct Deque<T> {
    map: Vec<*mut T>,
    start: usize,
    finish: usize,
    first: usize,
    last: usize,
}

const _: () = assert!(std::mem::size_of::<Deque<u64>>() == 7 * size_of::<usize>());
const _: () = assert!(std::mem::size_of::<Deque<[u8; 600]>>() == 7 * size_of::<usize>());

/// A C++ length error carrying `message`, or the allocation error from
/// building that message.
fn length_error(message: &[u8]) -> StringError {
    match RuntimeError::new(message) {
        Ok(error) => StringError::Length(error),
        Err(error) => StringError::Allocation(error),
    }
}

impl<T> Deque<T> {
    /// Elements per block: `512 / size_of T`, or 1 for elements of 512 bytes
    /// or more. Zero-sized elements are rejected at compile time.
    const BLOCK: usize = {
        let size = std::mem::size_of::<T>();
        assert!(size != 0, "Deque does not support zero-sized elements");
        if size < 512 { 512 / size } else { 1 }
    };

    const BLOCK_LAYOUT: Layout = match Layout::array::<T>(Self::BLOCK) {
        Ok(layout) => layout,
        Err(_) => panic!("Deque block layout overflows"),
    };

    /// Requests one uninitialized block.
    fn allocate_block() -> Result<*mut T, BadAlloc> {
        // SAFETY: BLOCK_LAYOUT has nonzero size, because T is not zero-sized
        // and BLOCK is at least 1.
        let block = unsafe { alloc(Self::BLOCK_LAYOUT) }.cast::<T>();
        if block.is_null() {
            Err(BadAlloc)
        } else {
            Ok(block)
        }
    }

    /// Releases a block without dropping anything in it.
    ///
    /// # Safety
    /// `block` came from `allocate_block`, is released once, and holds no
    /// live element.
    unsafe fn release_block(block: *mut T) {
        // SAFETY: the caller passes a live block from allocate_block, which
        // requested it with BLOCK_LAYOUT.
        unsafe { dealloc(block.cast(), Self::BLOCK_LAYOUT) }
    }

    /// The block in map slot `slot`.
    ///
    /// # Safety
    /// `start <= slot <= finish`, so map slot `slot` holds a block pointer
    /// written since the map was obtained.
    unsafe fn block(&self, slot: usize) -> *mut T {
        debug_assert!(self.start <= slot && slot <= self.finish);
        // SAFETY: by (M), slot lies inside the map's allocation and holds a
        // block pointer written since the map was obtained. The read goes
        // through the Vec's buffer pointer without forming a reference.
        unsafe { self.map.as_ptr().add(slot).read() }
    }

    pub fn new() -> Result<Self, BadAlloc> {
        let mut map = Vec::new();
        map.try_reserve_exact(INITIAL_SLOTS).map_err(|_| BadAlloc)?;
        // On failure the map is released as it goes out of scope.
        let block = Self::allocate_block()?;
        map.spare_capacity_mut()[INITIAL_SLOT].write(block);
        Ok(Self {
            map,
            start: INITIAL_SLOT,
            finish: INITIAL_SLOT,
            first: 0,
            last: 0,
        })
    }

    pub fn max_size(&self) -> usize {
        isize::MAX as usize / std::mem::size_of::<T>()
    }

    pub fn empty(&self) -> bool {
        self.start == self.finish && self.first == self.last
    }

    pub fn size(&self) -> usize {
        (self.finish - self.start) * Self::BLOCK + self.last - self.first
    }

    pub fn push_back(&mut self, value: T) -> Result<(), StringError> {
        self.emplace_back(|| value).map(|_| ())
    }

    pub fn emplace_back(&mut self, make_value: impl FnOnce() -> T) -> Result<*mut T, StringError> {
        if self.last != Self::BLOCK - 1 {
            let value = make_value();
            // SAFETY: finish is an active slot, and last < BLOCK - 1 names a
            // position inside its block that holds no element (M).
            let element = unsafe {
                let element = self.block(self.finish).add(self.last);
                element.write(value);
                element
            };
            self.last += 1;
            return Ok(element);
        }
        self.emplace_back_at_block_end(make_value)
    }

    pub fn emplace_back_index(
        &mut self,
        make_value: impl FnOnce() -> T,
    ) -> Result<usize, StringError> {
        self.emplace_back(make_value)?;
        Ok(self.size() - 1)
    }

    /// `emplace_back` when the element fills the finish block's final slot,
    /// so that a fresh finish block is appended.
    fn emplace_back_at_block_end(
        &mut self,
        make_value: impl FnOnce() -> T,
    ) -> Result<*mut T, StringError> {
        if self.size() == self.max_size() {
            return Err(length_error(
                b"cannot create std::deque larger than max_size()",
            ));
        }
        if self.finish == self.map.capacity() - 1 {
            self.grow_map().map_err(StringError::Allocation)?;
        }
        let block = Self::allocate_block().map_err(StringError::Allocation)?;
        let value = make_value();
        // SAFETY: finish is an active slot and last == BLOCK - 1 is its
        // block's final position, which holds no element (M).
        let element = unsafe {
            let element = self.block(self.finish).add(Self::BLOCK - 1);
            element.write(value);
            element
        };
        // finish + 1 is a map slot: grow_map ran when finish was the last one.
        self.map.spare_capacity_mut()[self.finish + 1].write(block);
        self.finish += 1;
        self.last = 0;
        Ok(element)
    }

    /// Makes room for one more block after `finish`: re-centres the active
    /// slots when the map has more than twice the slots needed, and otherwise
    /// moves them into a map of `slots + max(slots, 1) + 2` slots, releasing
    /// the old map after the new request.
    fn grow_map(&mut self) -> Result<(), BadAlloc> {
        let slots = self.map.capacity();
        let active = self.finish - self.start + 1;
        let needed = active + 1;
        let start = if slots > 2 * needed {
            let start = (slots - needed) / 2;
            self.map
                .spare_capacity_mut()
                .copy_within(self.start..=self.finish, start);
            start
        } else {
            let new_slots = slots + slots.max(1) + 2;
            let mut map = Vec::new();
            map.try_reserve_exact(new_slots).map_err(|_| BadAlloc)?;
            let start = (new_slots - needed) / 2;
            map.spare_capacity_mut()[start..start + active]
                .copy_from_slice(&self.map.spare_capacity_mut()[self.start..=self.finish]);
            self.map = map;
            start
        };
        self.start = start;
        self.finish = start + active - 1;
        Ok(())
    }

    fn element_opt(&self, index: usize) -> Option<*mut T> {
        if index >= self.size() {
            return None;
        }
        let offset = self.first + index;
        // SAFETY: index < size, so first + index < (finish - start) * BLOCK +
        // last with last < BLOCK: the slot lies in start..=finish and the
        // offset inside its block.
        Some(unsafe {
            self.block(self.start + offset / Self::BLOCK)
                .add(offset % Self::BLOCK)
        })
    }

    pub fn element(&self, index: usize) -> *mut T {
        assert!(index < self.size(), "Deque index out of range");
        let offset = self.first + index;
        // SAFETY: index < size, so first + index < (finish - start) * BLOCK +
        // last with last < BLOCK: the slot lies in start..=finish and the
        // offset inside its block.
        unsafe {
            self.block(self.start + offset / Self::BLOCK)
                .add(offset % Self::BLOCK)
        }
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        let element = self.element_opt(index)?;
        // SAFETY: `element_opt` checked `index < self.size()`, so `element`
        // points to an initialized live element; `&self` keeps it stationary
        // and prevents mutation for the returned borrow.
        Some(unsafe { &*element })
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        let element = self.element_opt(index)?;
        // SAFETY: `element_opt` checked `index < self.size()`, so `element`
        // points to an initialized live element; `&mut self` excludes all
        // other accesses to the deque and its blocks for the returned borrow.
        Some(unsafe { &mut *element })
    }

    pub fn at(&self, index: usize) -> &T {
        let element = self.element(index);
        // SAFETY: element checks the index against the live range. The
        // shared borrow keeps that element in place for the returned borrow.
        unsafe { &*element }
    }

    pub fn at_mut(&mut self, index: usize) -> &mut T {
        match self.get_mut(index) {
            Some(element) => element,
            None => crate::node::index_out_of_bounds(),
        }
    }

    pub fn pop_back(&mut self) {
        assert!(!self.empty(), "Deque::pop_back on an empty deque");
        if self.last == 0 {
            // SAFETY: a nonempty deque with last == 0 has finish > start, and
            // its finish block holds no element; it leaves the active slots
            // below.
            unsafe { Self::release_block(self.block(self.finish)) };
            self.finish -= 1;
            self.last = Self::BLOCK;
        }
        self.last -= 1;
        // SAFETY: (finish, last) held the live back element, which the
        // positions no longer include, so it is dropped once.
        unsafe { ptr::drop_in_place(self.block(self.finish).add(self.last)) };
    }

    pub fn front(&self) -> T
    where
        T: Copy,
    {
        assert!(!self.empty(), "Deque::front on an empty deque");
        // SAFETY: a nonempty deque holds its front element at (start, first).
        unsafe { self.block(self.start).add(self.first).read() }
    }

    pub fn pop_front(&mut self) {
        assert!(!self.empty(), "Deque::pop_front on an empty deque");
        // SAFETY: start is an active slot and (start, first) holds the live
        // front element.
        let (block, element) = unsafe {
            let block = self.block(self.start);
            (block, block.add(self.first))
        };
        if self.first != Self::BLOCK - 1 {
            self.first += 1;
            // SAFETY: the positions no longer include the old front element,
            // so it is dropped once.
            unsafe { ptr::drop_in_place(element) };
        } else {
            // A front element in a block's final slot leaves a later block
            // (finish > start), which becomes the start block.
            self.start += 1;
            self.first = 0;
            // SAFETY: the old front element was the last live one in its
            // block, which has left the active slots: drop the element once,
            // then release the now empty block once.
            unsafe {
                ptr::drop_in_place(element);
                Self::release_block(block);
            }
        }
    }
}

impl<T> Drop for Deque<T> {
    /// Drops the elements of the interior blocks, then those of the start
    /// block, then those of the finish block; then releases the blocks from
    /// start to finish and finally the map.
    fn drop(&mut self) {
        let (start, finish) = (self.start, self.finish);
        if std::mem::needs_drop::<T>() {
            // SAFETY: by (M), every slot named lies in start..=finish, and the
            // ranges dropped are exactly the live elements, each once.
            unsafe {
                for slot in start + 1..finish {
                    ptr::drop_in_place(ptr::slice_from_raw_parts_mut(
                        self.block(slot),
                        Self::BLOCK,
                    ));
                }
                if start != finish {
                    ptr::drop_in_place(ptr::slice_from_raw_parts_mut(
                        self.block(start).add(self.first),
                        Self::BLOCK - self.first,
                    ));
                    ptr::drop_in_place(ptr::slice_from_raw_parts_mut(
                        self.block(finish),
                        self.last,
                    ));
                } else {
                    ptr::drop_in_place(ptr::slice_from_raw_parts_mut(
                        self.block(start).add(self.first),
                        self.last - self.first,
                    ));
                }
            }
        }
        for slot in start..=finish {
            // SAFETY: each active slot holds a live block whose elements were
            // dropped above; each block is released once.
            unsafe { Self::release_block(self.block(slot)) };
        }
        // The map itself is released when the field is dropped.
    }
}

#[cfg(test)]
mod tests {
    use super::Deque;

    #[test]
    fn get_get_mut_at_mut_and_emplace_back_index_across_blocks() {
        let mut dq = Deque::<u64>::new().unwrap();
        assert_eq!(dq.get(0), None);
        assert_eq!(dq.get_mut(0), None);

        // Push across multiple 512-byte blocks (64 u64s/block -> 150 crosses 3 blocks).
        for i in 0..150u64 {
            let idx = dq.emplace_back_index(|| i * 10).unwrap();
            assert_eq!(idx, i as usize);
        }
        assert_eq!(dq.size(), 150);
        assert_eq!(dq.get(0), Some(&0));
        assert_eq!(dq.get(64), Some(&640));
        assert_eq!(dq.get(149), Some(&1490));
        assert_eq!(dq.get(150), None);

        *dq.get_mut(64).unwrap() = 6400;
        *dq.at_mut(149) = 14900;
        assert_eq!(dq.at(64), &6400);
        assert_eq!(dq.at(149), &14900);
        assert_eq!(dq.get_mut(150), None);

        // Pop across the first block boundary, then push and mutate again.
        for _ in 0..70 {
            dq.pop_front();
        }
        assert_eq!(dq.size(), 80);
        assert_eq!(dq.get(0), Some(&700));
        let new_idx = dq.emplace_back_index(|| 9999).unwrap();
        assert_eq!(new_idx, 80);
        assert_eq!(dq.at(80), &9999);
        *dq.at_mut(80) += 1;
        assert_eq!(dq.get(80), Some(&10000));
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn at_mut_oob_panics() {
        let mut dq = Deque::<u32>::new().unwrap();
        dq.push_back(7).unwrap();
        let _ = dq.at_mut(1);
    }
}
