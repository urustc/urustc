//! The index of a crate's bindings by scope, namespace and name.
//!
//! Every client of the library binds thousands of its names before the
//! first of its own, so an entry is one word of an open-addressing table:
//! the binding it is for holds the key. A binding is replaced, never
//! removed.

use super::{Binding, binding_key};

/// Positions in a list of bindings, by [`binding_key`].
#[derive(Default)]
pub struct BindingIndex {
    /// `(hash32 << 32) | (position + 1)` per slot, 0 when empty; none or a
    /// power of two, at most half of them taken.
    slots: Vec<u64>,
    taken: usize,
}

#[inline]
fn hash(key: u64) -> u64 {
    let h = key.wrapping_mul(0xf135_7aea_2e62_a9c5);
    (h ^ (h >> 32)) << 32
}

impl BindingIndex {
    /// The slot of `key`, whose hash is `tag`: its position in `bindings`,
    /// or the free slot it would take. (The table is not full.)
    #[inline]
    fn find(&self, bindings: &[Binding], key: u64, tag: u64) -> Result<u32, usize> {
        let mask = self.slots.len() - 1;
        let mut slot = (tag >> 32) as usize & mask;
        loop {
            let entry = self.slots[slot];
            if entry == 0 {
                return Err(slot);
            }
            if (entry ^ tag) >> 32 == 0 {
                let at = entry as u32 - 1;
                let b = &bindings[at as usize];
                if binding_key(b.scope, b.ns, b.name) == key {
                    return Ok(at);
                }
            }
            slot = (slot + 1) & mask;
        }
    }

    /// The position in `bindings` of the binding of `key`.
    #[inline]
    pub fn get(&self, bindings: &[Binding], key: u64) -> Option<u32> {
        if self.slots.is_empty() {
            return None;
        }
        self.find(bindings, key, hash(key)).ok()
    }

    /// The position in `bindings` of the binding of `key`; without one, the
    /// next binding will be `key`'s.
    #[inline]
    pub fn get_or_next(&mut self, bindings: &[Binding], key: u64) -> Option<u32> {
        if (self.taken + 1) * 2 > self.slots.len() {
            self.reserve(1);
        }
        let tag = hash(key);
        match self.find(bindings, key, tag) {
            Ok(at) => Some(at),
            Err(slot) => {
                self.slots[slot] = tag | (bindings.len() as u64 + 1);
                self.taken += 1;
                None
            }
        }
    }

    /// Makes room for `more` bindings.
    #[cold]
    pub fn reserve(&mut self, more: usize) {
        let size = ((self.taken + more) * 2).next_power_of_two().max(64);
        if size <= self.slots.len() {
            return;
        }
        let mut slots = vec![0; size];
        for &entry in self.slots.iter().filter(|&&entry| entry != 0) {
            let mut slot = (entry >> 32) as usize & (size - 1);
            while slots[slot] != 0 {
                slot = (slot + 1) & (size - 1);
            }
            slots[slot] = entry;
        }
        self.slots = slots;
    }
}
