//! Translation of dev/src/support/pointer_map.h.

use super::bad_alloc::BadAlloc;
use std::ffi::c_void;

// Keys are nonnull; null marks an empty slot, as in the frozen header.
pub struct PointerMap {
    slots_: Vec<Slot>,
    written_: Vec<u32>,
    count_: usize,
}

#[derive(Clone, Copy)]
struct Slot {
    key: u64,
    value: u32,
}

impl Default for PointerMap {
    fn default() -> Self {
        Self::new()
    }
}

impl PointerMap {
    #[allow(non_upper_case_globals)]
    pub const kMissing: u32 = 0xffffffff;

    pub fn new() -> Self {
        Self {
            slots_: Vec::new(),
            written_: Vec::new(),
            count_: 0,
        }
    }

    #[inline(always)]
    pub fn find(&self, key: *const c_void) -> u32 {
        self.find_bits(key.addr() as u64)
    }

    /// Pool handles carry 64 bits even when the host has 32-bit pointers.
    #[inline(always)]
    pub fn find_bits(&self, key: u64) -> u32 {
        if self.slots_.is_empty() {
            return Self::kMissing;
        }
        let slot = &self.slots_[self.position_of(key)];
        if slot.key == key {
            slot.value
        } else {
            Self::kMissing
        }
    }

    pub fn set(&mut self, key: *const c_void, value: u32) -> Result<(), BadAlloc> {
        self.set_bits(key.addr() as u64, value)
    }

    pub fn set_bits(&mut self, key: u64, value: u32) -> Result<(), BadAlloc> {
        if self.count_.wrapping_add(1).wrapping_mul(2) > self.slots_.len() {
            self.grow()?;
        }
        let position = self.position_of(key);
        let slot = &mut self.slots_[position];
        if slot.key == 0 {
            slot.key = key;
            self.count_ = self.count_.wrapping_add(1);
            // Pinned std::vector::push_back grows 0 -> 1, then doubles, into
            // a new block that is filled before the old one is released; a
            // Vec reserve would instead resize the old block in place.
            super::vector::push(&mut self.written_, position as u32)?;
        }
        slot.value = value;
        Ok(())
    }

    pub fn clear(&mut self) {
        for &position in &self.written_ {
            self.slots_[position as usize] = Slot { key: 0, value: 0 };
        }
        self.written_.clear();
        self.count_ = 0;
    }

    pub fn size(&self) -> usize {
        self.count_
    }

    #[inline(always)]
    fn hash_of(key: u64) -> usize {
        let mut bits = key;
        bits ^= bits >> 33;
        bits = bits.wrapping_mul(0xff51afd7ed558ccd);
        bits ^= bits >> 33;
        bits as usize
    }

    #[inline(always)]
    fn position_of(&self, key: u64) -> usize {
        let mask = self.slots_.len() - 1;
        let mut position = Self::hash_of(key) & mask;
        while self.slots_[position].key != 0 && self.slots_[position].key != key {
            position = position.wrapping_add(1) & mask;
        }
        position
    }

    fn grow(&mut self) -> Result<(), BadAlloc> {
        let mut old = Vec::new();
        std::mem::swap(&mut old, &mut self.slots_);
        let size = if old.is_empty() {
            64
        } else {
            old.len().wrapping_mul(2)
        };
        self.slots_.try_reserve_exact(size).map_err(|_| BadAlloc)?;
        self.slots_.resize(size, Slot { key: 0, value: 0 });
        self.written_.clear();
        for slot in old {
            if slot.key == 0 {
                continue;
            }
            let position = self.position_of(slot.key);
            self.slots_[position] = slot;
            super::vector::push(&mut self.written_, position as u32)?;
        }
        Ok(())
    }
}

// Preserve the source's implicit reverse member destruction order.
impl Drop for PointerMap {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.written_));
        drop(std::mem::take(&mut self.slots_));
    }
}
