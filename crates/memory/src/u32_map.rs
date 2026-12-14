// SPDX-License-Identifier: Apache-2.0
//! `UnorderedU32Map`, and the unique-key chained hash table that it,
//! `IntegerMap`, `PointerSet` and `UnorderedSet` share. The table follows the
//! bucket policy of the pinned C++ library's `std::unordered_*` containers with
//! maximum load factor 1.
//!
//! State: one singly linked list of every node, starting at `head`; an array
//! of bucket entries (absent until the first insertion); the element count;
//! and the growth threshold. A bucket entry is empty (null), the head marker
//! (the bucket's first node is the list head), or the node just before the
//! bucket's first node in the list. The nodes of one bucket are adjacent in
//! the list. A node's bucket is its stored hash modulo the bucket count.
//!
//! Table invariant (H), relied on by every unsafe block in this file: `head`
//! and every `next` link are null or a live node allocated through `Owned` and
//! owned by exactly one table, each reached once along the list; every bucket
//! entry is null, the marker (never dereferenced) or a live node of this list.
//! Table code reads and writes `next` links through raw places and borrows
//! keys only, except where it hands a value to the caller.
//!
//! Placement (P): each node lies in the run of the bucket of its stored hash
//! under the current bucket count. Linking and rehashing always place nodes
//! so. It holds whenever `stored_hash` is a pure function of the stored key;
//! only `erase` depends on it for memory safety, and `erase` exists only for
//! `u32` keys, whose stored hash is the key value. The entry point that takes
//! a caller's hash, `insert_absent`, exists only for set and pointer-set
//! tables, which never erase.
//!
//! Linking a new node never hashes its key again: it reuses the lookup's
//! bucket, or takes the hash already in hand modulo the bucket count after a
//! growth. Rehashing hashes every stored key, and linking into an empty
//! bucket hashes the old list head, whose bucket entry is re-pointed.

use super::pointer_set::Address;
use super::unordered_set::{Cached, SetKey};
use super::{BadAlloc, byte_string::StringError, owned::Owned, prime_rehash::PRIMES};
use std::marker::PhantomData;
use std::ptr::null_mut;

/// A table node: the list link, then the key, then the value, in C layout.
#[repr(C)]
pub(crate) struct Node<K, V> {
    next: *mut Node<K, V>,
    key: K,
    value: V,
}

impl<K, V> Node<K, V> {
    pub(crate) fn new(key: K, value: V) -> Self {
        Self {
            next: null_mut(),
            key,
            value,
        }
    }
}

/// The hash by which a stored key selects its bucket: computed from the key,
/// or read from a hash cached beside it.
pub(crate) trait TableKey {
    fn stored_hash(&self) -> u64;
}

/// An integer key whose hash is its value, zero-extended to 64 bits.
#[repr(transparent)]
pub(crate) struct IntKey<K>(pub(crate) K);

impl<K: Copy + Into<u64>> TableKey for IntKey<K> {
    fn stored_hash(&self) -> u64 {
        self.0.into()
    }
}

/// The head marker: a bucket entry meaning "the bucket's first node is the
/// list head". Address 1 is never a node address (nodes are 8-aligned); it is
/// compared by identity only.
fn marker<K, V>() -> *mut Node<K, V> {
    std::ptr::without_provenance_mut(1)
}

fn bucket_index(hash: u64, buckets: usize) -> usize {
    (hash % buckets as u64) as usize
}

/// The bucket count chosen for a growth `target`: the first prime of the
/// table not below it (excluding the final sentinel, which is taken only when
/// none qualifies), and the next threshold: that prime, or `usize::MAX` for
/// the largest one.
fn bucket_policy(target: usize) -> (usize, usize) {
    let sentinel = PRIMES.len() - 1;
    let candidates = &PRIMES[..sentinel];
    let index = candidates.partition_point(|&prime| prime < target);
    if index == candidates.len() {
        (PRIMES[sentinel], PRIMES[sentinel])
    } else if index + 1 == candidates.len() {
        (candidates[index], usize::MAX)
    } else {
        (candidates[index], candidates[index])
    }
}

/// The shared hash table: 48 bytes.
pub(crate) struct Table<K, V> {
    buckets: Vec<*mut Node<K, V>>,
    head: *mut Node<K, V>,
    count: usize,
    threshold: usize,
}

const _: () = assert!(std::mem::size_of::<Table<IntKey<u32>, u32>>() == 6 * size_of::<usize>());

impl<K, V> Table<K, V> {
    pub(crate) fn new() -> Self {
        Self {
            buckets: Vec::new(),
            head: null_mut(),
            count: 0,
            threshold: 0,
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.count
    }

    /// The entries in list order.
    pub(crate) fn iter(&self) -> Iter<'_, K, V> {
        Iter {
            node: self.head,
            _table: PhantomData,
        }
    }
}

type FailedInsertion<K, V> = (BadAlloc, Owned<Node<K, V>>);
impl<K: TableKey, V> Table<K, V> {
    /// Bucket lookup: the node of `hash`'s bucket whose key satisfies
    /// `matches` (or null), and that bucket's index (none without an array).
    /// Walking on, it takes the stored hash of each next node only after
    /// testing the current one.
    fn find_node(
        &self,
        hash: u64,
        mut matches: impl FnMut(&K) -> bool,
    ) -> (*mut Node<K, V>, Option<usize>) {
        let buckets = self.buckets.len();
        if buckets == 0 {
            return (null_mut(), None);
        }
        let bucket = bucket_index(hash, buckets);
        let entry = self.buckets[bucket];
        if entry.is_null() {
            return (null_mut(), Some(bucket));
        }
        // SAFETY: a non-empty entry is the marker (the bucket starts at the
        // live head) or a live node whose successor starts the bucket; every
        // node reached along the list is live (H). Only keys are borrowed.
        unsafe {
            let mut node = if entry == marker() {
                self.head
            } else {
                (*entry).next
            };
            loop {
                if matches(&(*node).key) {
                    return (node, Some(bucket));
                }
                let next = (*node).next;
                if next.is_null() || bucket_index((*next).key.stored_hash(), buckets) != bucket {
                    return (null_mut(), Some(bucket));
                }
                node = next;
            }
        }
    }

    pub(crate) fn get(&self, hash: u64, matches: impl FnMut(&K) -> bool) -> Option<&V> {
        let (node, _) = self.find_node(hash, matches);
        // SAFETY: node is null or a live node of this table, borrowed with it.
        (!node.is_null()).then(|| unsafe { &(*node).value })
    }

    pub(crate) fn get_mut(&mut self, hash: u64, matches: impl FnMut(&K) -> bool) -> Option<&mut V> {
        let (node, _) = self.find_node(hash, matches);
        // SAFETY: node is null or a live node of this table, borrowed mutably
        // with it.
        (!node.is_null()).then(|| unsafe { &mut (*node).value })
    }

    /// Bucket lookup for a set: found, or missed with the bucket index the
    /// lookup computed (none without an array).
    pub(crate) fn probe(&self, hash: u64, matches: impl FnMut(&K) -> bool) -> Probe {
        match self.find_node(hash, matches) {
            (node, _) if !node.is_null() => Probe::Found,
            (_, bucket) => Probe::Missed(bucket),
        }
    }

    /// Whether any node on the whole list satisfies `matches`, scanning from
    /// the head without hashing.
    pub(crate) fn scan(&self, mut matches: impl FnMut(&K) -> bool) -> bool {
        let mut node = self.head;
        while !node.is_null() {
            // SAFETY: node is a live node of this table (H); only its key is
            // borrowed.
            unsafe {
                if matches(&(*node).key) {
                    return true;
                }
                node = (*node).next;
            }
        }
        false
    }

    /// Bucket lookup by `key`'s hash, then on a miss: request a node holding
    /// `key` and `make_value()`, run the growth check, and link the node at
    /// the start of the lookup's bucket, recomputed from the same hash only
    /// after a growth. Returns the stored value and whether it was inserted.
    pub(crate) fn find_or_insert<E: From<BadAlloc>>(
        &mut self,
        key: K,
        matches: impl FnMut(&K) -> bool,
        make_value: impl FnOnce() -> Result<V, E>,
    ) -> Result<(&mut V, bool), E> {
        let hash = key.stored_hash();
        let (found, bucket) = self.find_node(hash, matches);
        if !found.is_null() {
            // SAFETY: found is a live node of this table, borrowed mutably with
            // it.
            return Ok((unsafe { &mut (*found).value }, false));
        }
        let node = Owned::try_new_with(|| Ok::<_, E>(Node::new(key, make_value()?)))?;
        // The node holds the key whose hash chose the bucket (P).
        match self.insert_located(node, hash, bucket) {
            Ok(value) => Ok((value, true)),
            Err((error, node)) => {
                drop(node);
                Err(error.into())
            }
        }
    }

    /// Runs the growth check for `node`, which is absent from the table and
    /// whose key hashes to `hash`, then links it at the start of `bucket`, the
    /// index the lookup computed, or at `hash mod B` after a growth or when
    /// the lookup computed none. The new key is not hashed again. On a failed
    /// bucket request the table is unchanged and the node is handed back.
    fn insert_located(
        &mut self,
        node: Owned<Node<K, V>>,
        hash: u64,
        bucket: Option<usize>,
    ) -> Result<&mut V, FailedInsertion<K, V>> {
        let bucket = match (self.reserve_one(), bucket) {
            (Ok(false), Some(bucket)) => bucket,
            (Ok(_), _) => bucket_index(hash, self.buckets.len()),
            (Err(error), _) => return Err((error, node)),
        };
        Ok(self.link_at(node, bucket))
    }

    /// The growth check for one more element, made once the new node exists
    /// and before it is linked. Returns whether the table was rehashed. On a
    /// failed bucket request the table, including its threshold, is
    /// unchanged.
    fn reserve_one(&mut self) -> Result<bool, BadAlloc> {
        let wanted = self.count + 1;
        if wanted <= self.threshold {
            return Ok(false);
        }
        let current = self.buckets.len().max(1);
        let need = if self.threshold == 0 {
            wanted.max(11)
        } else {
            wanted
        };
        if need < current {
            self.threshold = current;
            return Ok(false);
        }
        let (buckets, threshold) = bucket_policy((need + 1).max(2 * current));
        self.rehash(buckets)?;
        self.threshold = threshold;
        Ok(true)
    }

    /// Moves every node into a new array of `buckets` empty entries, walking
    /// the old list from the head, and then releases the old array.
    fn rehash(&mut self, buckets: usize) -> Result<(), BadAlloc> {
        let mut entries: Vec<*mut Node<K, V>> = Vec::new();
        entries.try_reserve_exact(buckets).map_err(|_| BadAlloc)?;
        entries.resize(buckets, null_mut());
        let mut node = std::mem::replace(&mut self.head, null_mut());
        let mut previous_first = 0;
        while !node.is_null() {
            // SAFETY: node is a live node of the old list (H), and each is
            // relinked once into the new list; every entry written is the
            // marker or a node already on the new list.
            unsafe {
                let next = (*node).next;
                let bucket = bucket_index((*node).key.stored_hash(), buckets);
                let entry = entries[bucket];
                if entry.is_null() {
                    (*node).next = self.head;
                    self.head = node;
                    entries[bucket] = marker();
                    if !(*node).next.is_null() {
                        entries[previous_first] = node;
                    }
                    previous_first = bucket;
                } else if entry == marker() {
                    (*node).next = self.head;
                    self.head = node;
                } else {
                    (*node).next = (*entry).next;
                    (*entry).next = node;
                }
                node = next;
            }
        }
        self.buckets = entries;
        Ok(())
    }

    /// Links `node` at the start of `bucket` and counts it; an empty bucket
    /// re-points the old head's bucket, the only stored hash taken here. It
    /// panics, before taking the node, for a bucket outside the array. For
    /// `u32` tables every caller passes the bucket of the node's stored hash
    /// under the current bucket count, which keeps placement (P).
    fn link_at(&mut self, node: Owned<Node<K, V>>, bucket: usize) -> &mut V {
        let buckets = self.buckets.len();
        let entry = self.buckets[bucket];
        let node = node.into_raw();
        // SAFETY: node is fresh and owned by this table from here on; entry
        // and head are null, the marker or live nodes (H), and the marker is
        // never dereferenced.
        unsafe {
            if !entry.is_null() {
                if entry == marker() {
                    (*node).next = self.head;
                    self.head = node;
                } else {
                    (*node).next = (*entry).next;
                    (*entry).next = node;
                }
            } else {
                (*node).next = self.head;
                if !self.head.is_null() {
                    let head_bucket = bucket_index((*self.head).key.stored_hash(), buckets);
                    self.buckets[head_bucket] = node;
                }
                self.head = node;
                self.buckets[bucket] = marker();
            }
            self.count += 1;
            &mut (*node).value
        }
    }
}

impl<V> Table<IntKey<u32>, V> {
    /// Removes the node with `key`, if any. Only `u32` keys erase: their
    /// stored hash is a pure function of the key, so placement (P) holds and
    /// every entry that points at the erased node is the one repaired here.
    pub(crate) fn erase(&mut self, key: u32) {
        let buckets = self.buckets.len();
        if buckets == 0 {
            return;
        }
        let bucket = bucket_index(u64::from(key), buckets);
        let entry = self.buckets[bucket];
        if entry.is_null() {
            return;
        }
        // SAFETY: as in find_node for the walk. By (P), the only entries that
        // can point at the matched node are its own bucket's (when it is that
        // bucket's first) and the entry of the bucket its successor starts;
        // both are repaired and the node unlinked before it is destroyed, once.
        unsafe {
            let mut previous = entry;
            let mut first = true;
            let mut node = if entry == marker() {
                self.head
            } else {
                (*entry).next
            };
            loop {
                let next = (*node).next;
                let next_bucket =
                    (!next.is_null()).then(|| bucket_index((*next).key.stored_hash(), buckets));
                if (*node).key.0 == key {
                    if first && next_bucket != Some(bucket) {
                        self.buckets[bucket] = null_mut();
                    }
                    if let Some(next_bucket) = next_bucket
                        && next_bucket != bucket
                    {
                        self.buckets[next_bucket] = previous;
                    }
                    if previous == marker() {
                        self.head = next;
                    } else {
                        (*previous).next = next;
                    }
                    self.count -= 1;
                    drop(Owned::from_raw(node));
                    return;
                }
                if next_bucket != Some(bucket) {
                    return;
                }
                previous = node;
                first = false;
                node = next;
            }
        }
    }
}

/// The result of a set's bucket lookup.
pub(crate) enum Probe {
    Found,
    /// Absent; the bucket index the lookup computed, if it computed one.
    Missed(Option<usize>),
}

impl<K: SetKey> Table<Cached<K>, ()> {
    /// Inserts `node`, which a lookup with `hash` (and, when it ran the bucket
    /// path, `bucket`) found absent: the growth check, then linking without
    /// hashing the new key again. Set tables have no `erase`, so a `hash` that
    /// differs from the node's stored hash affects only later lookups, never
    /// memory safety. On a failed bucket request the node is handed back.
    pub(crate) fn insert_absent(
        &mut self,
        node: Owned<Node<Cached<K>, ()>>,
        hash: u64,
        bucket: Option<usize>,
    ) -> Result<(), FailedInsertion<Cached<K>, ()>> {
        self.insert_located(node, hash, bucket).map(|_| ())
    }
}

impl<T> Table<Address<T>, ()> {
    /// As for string and integer sets: pointer sets have no `erase` either.
    pub(crate) fn insert_absent(
        &mut self,
        node: Owned<Node<Address<T>, ()>>,
        hash: u64,
        bucket: Option<usize>,
    ) -> Result<(), FailedInsertion<Address<T>, ()>> {
        self.insert_located(node, hash, bucket).map(|_| ())
    }
}

impl<K, V> Drop for Table<K, V> {
    /// Destroys and releases the nodes in list order; the bucket array is
    /// released afterwards with the field.
    fn drop(&mut self) {
        let mut node = self.head;
        while !node.is_null() {
            // SAFETY: node is a live node owned by this table (H); its link is
            // read before it is destroyed, once.
            unsafe {
                let next = (*node).next;
                drop(Owned::from_raw(node));
                node = next;
            }
        }
    }
}

/// The entries of a table in list order.
pub(crate) struct Iter<'a, K, V> {
    node: *mut Node<K, V>,
    _table: PhantomData<&'a Table<K, V>>,
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        if self.node.is_null() {
            return None;
        }
        // SAFETY: node is a live node of a table borrowed shared for 'a (H),
        // so it is neither mutated nor freed while the references live.
        unsafe {
            let node = self.node;
            self.node = (*node).next;
            Some((&(*node).key, &(*node).value))
        }
    }
}

// ---------------------------------------------------------------------------

pub struct UnorderedU32Map<V = u32> {
    table: Table<IntKey<u32>, V>,
}

const _: () = assert!(std::mem::size_of::<UnorderedU32Map>() == 6 * size_of::<usize>());
const _: () = assert!(std::mem::size_of::<Node<IntKey<u32>, u32>>() == crate::host_layout(12, 16));

impl<V> Default for UnorderedU32Map<V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<V> UnorderedU32Map<V> {
    pub fn new() -> Self {
        Self {
            table: Table::new(),
        }
    }

    pub fn find(&self, key: &u32) -> Option<V>
    where
        V: Copy,
    {
        let key = *key;
        self.table
            .get(u64::from(key), |stored| stored.0 == key)
            .copied()
    }

    pub fn find_mut(&mut self, key: &u32) -> Option<&mut V> {
        let key = *key;
        self.table.get_mut(u64::from(key), |stored| stored.0 == key)
    }

    pub fn iter(&self) -> impl Iterator<Item = (u32, &V)> + '_ {
        self.table.iter().map(|(key, value)| (key.0, value))
    }

    pub fn erase(&mut self, key: u32) {
        self.table.erase(key);
    }

    pub fn subscript(&mut self, key: u32) -> Result<&mut V, StringError>
    where
        V: Default,
    {
        match self.table.find_or_insert(
            IntKey(key),
            |stored| stored.0 == key,
            || Ok::<_, BadAlloc>(V::default()),
        ) {
            Ok((value, _)) => Ok(value),
            Err(error) => Err(StringError::Allocation(error)),
        }
    }

    pub fn emplace(&mut self, key: u32, value: V) -> Result<(&mut V, bool), BadAlloc> {
        self.table
            .find_or_insert(IntKey(key), |stored| stored.0 == key, move || Ok(value))
    }
}
