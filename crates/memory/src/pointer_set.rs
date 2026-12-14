// SPDX-License-Identifier: Apache-2.0
//! A pointer-keyed hash set (`std::unordered_set<const T*>`) on the shared
//! table of `u32_map`. The hash is the address; keys are compared by address
//! and never dereferenced, and the set does not own what they point to. A
//! node is the link and the pointer: 16 bytes.

use super::u32_map::{Node, Probe, Table, TableKey};
use super::{BadAlloc, owned::Owned};

/// A stored address.
#[repr(transparent)]
pub(crate) struct Address<T>(*const T);

impl<T> TableKey for Address<T> {
    fn stored_hash(&self) -> u64 {
        self.0.addr() as u64
    }
}

pub struct PointerSet<T> {
    table: Table<Address<T>, ()>,
}

const _: () = assert!(std::mem::size_of::<PointerSet<u8>>() == 6 * size_of::<usize>());
const _: () = assert!(std::mem::size_of::<Node<Address<u8>, ()>>() == 2 * size_of::<usize>());

impl<T> Default for PointerSet<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> PointerSet<T> {
    pub fn new() -> Self {
        Self {
            table: Table::new(),
        }
    }

    /// An empty set reports a key absent at once; otherwise the bucket
    /// lookup decides.
    fn locate(&self, key: *const T) -> Probe {
        if self.table.len() == 0 {
            Probe::Missed(None)
        } else {
            self.table
                .probe(key.addr() as u64, |stored| stored.0 == key)
        }
    }

    pub fn contains(&self, key: *const T) -> bool {
        matches!(self.locate(key), Probe::Found)
    }

    pub fn insert(&mut self, key: *const T) -> Result<(), BadAlloc> {
        let Probe::Missed(bucket) = self.locate(key) else {
            return Ok(());
        };
        let node = Owned::try_new_with(|| Ok::<_, BadAlloc>(Node::new(Address(key), ())))?;
        self.table
            .insert_absent(node, key.addr() as u64, bucket)
            .map_err(|(error, node)| {
                drop(node);
                error
            })
    }
}
