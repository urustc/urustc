// SPDX-License-Identifier: Apache-2.0
//! A hash set (`std::unordered_set<std::string>` / `<int>`) on the shared
//! table of `u32_map`. A node is the link, the key and the key's cache (the
//! cached hash for strings, nothing for integers), in C layout. Lookups in a
//! table of at most `SetKey::SMALL` elements scan the whole list without
//! hashing first.

use super::byte_hash::hash_bytes;
use super::byte_string::{ByteString, StringError};
use super::owned::Owned;
use super::u32_map::{Node, Probe, Table, TableKey};

pub trait SetKey: Sized {
    type View: ?Sized;
    type Cache;
    const SMALL: usize;
    fn view(&self) -> &Self::View;
    fn key_hash(view: &Self::View) -> u64;
    fn key_equal(left: &Self::View, right: &Self::View) -> bool;
    fn copy_key(view: &Self::View) -> Result<Self, StringError>;
    fn cache(hash: u64) -> Self::Cache;
    fn hash(&self, cached: &Self::Cache) -> u64;
    fn hash_matches(hash: u64, cached: &Self::Cache) -> bool;
}

impl SetKey for ByteString {
    type View = [u8];
    type Cache = u64;
    const SMALL: usize = 20;
    fn view(&self) -> &[u8] {
        self.as_bytes()
    }
    fn key_hash(view: &[u8]) -> u64 {
        hash_bytes(view)
    }
    fn key_equal(left: &[u8], right: &[u8]) -> bool {
        left == right
    }
    fn copy_key(view: &[u8]) -> Result<Self, StringError> {
        ByteString::from_bytes(view)
    }
    fn cache(hash: u64) -> u64 {
        hash
    }
    fn hash(&self, cached: &u64) -> u64 {
        *cached
    }
    fn hash_matches(hash: u64, cached: &u64) -> bool {
        hash == *cached
    }
}

impl SetKey for i32 {
    type View = i32;
    type Cache = ();
    const SMALL: usize = 0;
    fn view(&self) -> &i32 {
        self
    }
    fn key_hash(view: &i32) -> u64 {
        i64::from(*view) as u64
    }
    fn key_equal(left: &i32, right: &i32) -> bool {
        left == right
    }
    fn copy_key(view: &i32) -> Result<Self, StringError> {
        Ok(*view)
    }
    fn cache(_hash: u64) {}
    fn hash(&self, _cached: &()) -> u64 {
        Self::key_hash(self)
    }
    fn hash_matches(_hash: u64, _cached: &()) -> bool {
        true
    }
}

/// A stored key with its cache.
#[repr(C)]
pub(crate) struct Cached<K: SetKey> {
    key: K,
    cache: K::Cache,
}

impl<K: SetKey> TableKey for Cached<K> {
    fn stored_hash(&self) -> u64 {
        self.key.hash(&self.cache)
    }
}

pub struct UnorderedSet<K: SetKey> {
    table: Table<Cached<K>, ()>,
}

const _: () = assert!(std::mem::size_of::<UnorderedSet<ByteString>>() == 6 * size_of::<usize>());
const _: () = assert!(std::mem::size_of::<UnorderedSet<i32>>() == 6 * size_of::<usize>());
const _: () =
    assert!(std::mem::size_of::<Node<Cached<ByteString>, ()>>() == crate::host_layout(40, 48));
const _: () = assert!(std::mem::size_of::<Node<Cached<i32>, ()>>() == 2 * size_of::<usize>());

/// The result of locating a key.
enum Located {
    Present,
    /// Absent, with the key's hash and the bucket index the lookup computed,
    /// if it ran the bucket path.
    Absent(u64, Option<usize>),
}

impl<K: SetKey> Default for UnorderedSet<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: SetKey> UnorderedSet<K> {
    pub fn new() -> Self {
        Self {
            table: Table::new(),
        }
    }

    /// A small table is scanned first, comparing keys only, so a hit computes
    /// no hash. Otherwise, or on a small-table miss, the key is hashed; a
    /// small table then reports it absent, and a larger one does a bucket
    /// lookup. Equality calls take the query first and the stored key second.
    fn locate(&self, key: &K::View) -> Located {
        let small = self.table.len() <= K::SMALL;
        if small
            && self
                .table
                .scan(|stored| K::key_equal(key, stored.key.view()))
        {
            return Located::Present;
        }
        let hash = K::key_hash(key);
        if small {
            return Located::Absent(hash, None);
        }
        match self.table.probe(hash, |stored| {
            K::hash_matches(hash, &stored.cache) && K::key_equal(key, stored.key.view())
        }) {
            Probe::Found => Located::Present,
            Probe::Missed(bucket) => Located::Absent(hash, bucket),
        }
    }

    pub fn contains(&self, key: &K::View) -> bool {
        matches!(self.locate(key), Located::Present)
    }

    pub fn insert(&mut self, key: &K::View) -> Result<(), StringError> {
        self.insert_new(key).map(|_| ())
    }

    /// Requests a node and copies the key into it, after the node request.
    fn build(key: &K::View, hash: u64) -> Result<Owned<Node<Cached<K>, ()>>, StringError> {
        Owned::try_new_with(|| {
            let key = K::copy_key(key)?;
            Ok(Node::new(
                Cached {
                    key,
                    cache: K::cache(hash),
                },
                (),
            ))
        })
    }

    pub fn insert_new(&mut self, key: &K::View) -> Result<bool, StringError> {
        let Located::Absent(hash, bucket) = self.locate(key) else {
            return Ok(false);
        };
        let node = Self::build(key, hash)?;
        match self.table.insert_absent(node, hash, bucket) {
            Ok(()) => Ok(true),
            Err((error, node)) => {
                drop(node);
                Err(StringError::Allocation(error))
            }
        }
    }

    /// `insert` for a static initializer with no handler: a failure
    /// terminates. A failed node request has nothing to release; a failed key
    /// copy has released the node storage already (the `Owned` rule); a failed
    /// bucket array leaves the pending node and its key unreleased.
    pub fn insert_or_terminate(&mut self, key: &K::View, terminate: fn(StringError) -> !) {
        let Located::Absent(hash, bucket) = self.locate(key) else {
            return;
        };
        let node = match Self::build(key, hash) {
            Ok(node) => node,
            Err(error) => terminate(error),
        };
        if let Err((error, _pending)) = self.table.insert_absent(node, hash, bucket) {
            terminate(StringError::Allocation(error));
        }
    }
}
