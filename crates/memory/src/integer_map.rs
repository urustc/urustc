// SPDX-License-Identifier: Apache-2.0
//! An integer-keyed hash map (`std::unordered_map<uint32_t or uint64_t, V>`)
//! on the shared table of `u32_map`: the hash is the key zero-extended to 64
//! bits, no hash is cached, and a node is the link, the key and the value in C
//! layout.

use super::BadAlloc;
use super::u32_map::{IntKey, Table};

pub struct IntegerMap<V, K = u32> {
    table: Table<IntKey<K>, V>,
}

const _: () = assert!(std::mem::size_of::<IntegerMap<Vec<u64>, u64>>() == 6 * size_of::<usize>());
const _: () = assert!(std::mem::size_of::<IntegerMap<u32>>() == 6 * size_of::<usize>());

impl<V: Default, K: Copy + Eq + Into<u64>> Default for IntegerMap<V, K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<V: Default, K: Copy + Eq + Into<u64>> IntegerMap<V, K> {
    pub fn new() -> Self {
        Self {
            table: Table::new(),
        }
    }

    pub fn subscript(&mut self, key: K) -> Result<&mut V, BadAlloc> {
        self.table
            .find_or_insert(IntKey(key), |stored| stored.0 == key, || Ok(V::default()))
            .map(|(value, _)| value)
    }
}
