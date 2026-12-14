// SPDX-License-Identifier: Apache-2.0
//! Clean-room tests for the hash containers (spec2 section 9):
//! `UnorderedU32Map`, `IntegerMap`, `PointerSet` and `UnorderedSet`. A model
//! transcribed from the spec's list-and-bucket rules checks the list order
//! after every insertion, erasure and rehash; request traces check node and
//! bucket-array requests, growth points and failure handling.

#[path = "../../memory/tests/cleanroom_containers_trace/mod.rs"]
mod cleanroom_containers_trace;

use cleanroom_containers_trace::{
    Allocator, Event, Fail, Mark, Rel, Req, Rng, mark, trace, trace_failing,
};
use std::cell::RefCell;
use std::collections::BTreeMap;
use urc_common::compat::BadAlloc;
use urc_common::compat::byte_string::{ByteString, StringError};
use urc_common::compat::hash_map::{MapKey, PathKey};
use urc_common::compat::integer_map::IntegerMap;
use urc_common::compat::pointer_set::PointerSet;
use urc_common::compat::prime_rehash::PRIMES;
use urc_common::compat::u32_map::UnorderedU32Map;
use urc_common::compat::unordered_set::{SetKey, StaticSetInsert, UnorderedSet};

#[global_allocator]
static ALLOCATOR: Allocator = Allocator::new();

// ---------------------------------------------------------------------------
// The model: nodes are (id, hash) in list order.

#[derive(Clone, Copy, PartialEq, Debug)]
enum Entry {
    Empty,
    Marker,
    After(u64),
}

#[derive(Default)]
struct Model {
    list: Vec<(u64, u64)>,
    entries: Vec<Entry>,
    threshold: usize,
}

impl Model {
    fn bucket(&self, hash: u64) -> usize {
        (hash % self.entries.len() as u64) as usize
    }

    fn position(&self, id: u64) -> usize {
        self.list.iter().position(|&(node, _)| node == id).unwrap()
    }

    fn contains(&self, id: u64) -> bool {
        self.list.iter().any(|&(node, _)| node == id)
    }

    /// The growth check; returns the new bucket count after a rehash.
    fn reserve(&mut self) -> Option<usize> {
        let wanted = self.list.len() + 1;
        if wanted <= self.threshold {
            return None;
        }
        let current = self.entries.len().max(1);
        let need = if self.threshold == 0 {
            wanted.max(11)
        } else {
            wanted
        };
        if need < current {
            self.threshold = current;
            return None;
        }
        let target = (need + 1).max(2 * current);
        let last = PRIMES.len() - 2;
        let index = (0..=last).find(|&i| PRIMES[i] >= target).unwrap();
        let buckets = PRIMES[index];
        self.threshold = if index == last { usize::MAX } else { buckets };
        self.rehash(buckets);
        Some(buckets)
    }

    fn rehash(&mut self, buckets: usize) {
        let old = std::mem::take(&mut self.list);
        self.entries = vec![Entry::Empty; buckets];
        let mut previous_first = 0;
        for (id, hash) in old {
            let bucket = self.bucket(hash);
            match self.entries[bucket] {
                Entry::Empty => {
                    self.list.insert(0, (id, hash));
                    self.entries[bucket] = Entry::Marker;
                    if self.list.len() > 1 {
                        self.entries[previous_first] = Entry::After(id);
                    }
                    previous_first = bucket;
                }
                Entry::Marker => self.list.insert(0, (id, hash)),
                Entry::After(before) => {
                    let at = self.position(before) + 1;
                    self.list.insert(at, (id, hash));
                }
            }
        }
    }

    fn link(&mut self, id: u64, hash: u64) {
        let bucket = self.bucket(hash);
        match self.entries[bucket] {
            Entry::Marker => self.list.insert(0, (id, hash)),
            Entry::After(before) => {
                let at = self.position(before) + 1;
                self.list.insert(at, (id, hash));
            }
            Entry::Empty => {
                if let Some(&(_, head_hash)) = self.list.first() {
                    let head_bucket = self.bucket(head_hash);
                    self.entries[head_bucket] = Entry::After(id);
                }
                self.list.insert(0, (id, hash));
                self.entries[bucket] = Entry::Marker;
            }
        }
    }

    /// Inserts if absent; returns whether it inserted and any new bucket
    /// count.
    fn insert(&mut self, id: u64, hash: u64) -> (bool, Option<usize>) {
        if self.contains(id) {
            return (false, None);
        }
        let rehashed = self.reserve();
        self.link(id, hash);
        (true, rehashed)
    }

    fn erase(&mut self, id: u64, hash: u64) {
        if self.entries.is_empty() {
            return;
        }
        let bucket = self.bucket(hash);
        let entry = self.entries[bucket];
        let mut index = match entry {
            Entry::Empty => return,
            Entry::Marker => 0,
            Entry::After(before) => self.position(before) + 1,
        };
        let mut previous = entry;
        let mut first = true;
        loop {
            let (node, _) = self.list[index];
            let next_bucket = self.list.get(index + 1).map(|&(_, h)| self.bucket(h));
            if node == id {
                if first && next_bucket != Some(bucket) {
                    self.entries[bucket] = Entry::Empty;
                }
                if let Some(next_bucket) = next_bucket
                    && next_bucket != bucket
                {
                    self.entries[next_bucket] = previous;
                }
                self.list.remove(index);
                return;
            }
            if next_bucket != Some(bucket) {
                return;
            }
            previous = Entry::After(node);
            first = false;
            index += 1;
        }
    }

    fn ids(&self) -> Vec<u64> {
        self.list.iter().map(|&(id, _)| id).collect()
    }
}

/// The requests of an insertion that the model reports.
fn insertion_events(
    node: Event,
    extra: &[Event],
    old_buckets: usize,
    rehashed: Option<usize>,
) -> Vec<Event> {
    let mut events = vec![node];
    events.extend_from_slice(extra);
    if let Some(buckets) = rehashed {
        events.push(Req(buckets * 8, 8));
        if old_buckets != 0 {
            events.push(Rel(old_buckets * 8, 8));
        }
    }
    events
}

fn u32_keys<V>(map: &UnorderedU32Map<V>) -> Vec<u64> {
    map.iter().map(|(key, _)| u64::from(key)).collect()
}

// ---------------------------------------------------------------------------

#[test]
fn bucket_counts_grow_13_29_59_127_at_the_specified_insertions() {
    let mut map: UnorderedU32Map<u32> = UnorderedU32Map::new();
    let mut model = Model::default();
    let mut growth = Vec::new();
    for key in 0..1000u32 {
        let old = model.entries.len();
        let (_, rehashed) = model.insert(u64::from(key), u64::from(key));
        let (_, events) = trace(|| *map.subscript(key).unwrap() = key + 1);
        assert_eq!(
            events,
            insertion_events(Req(16, 8), &[], old, rehashed),
            "key {key}"
        );
        if let Some(buckets) = rehashed {
            growth.push((key + 1, buckets));
        }
    }
    assert_eq!(growth[..4], [(1, 13), (14, 29), (30, 59), (60, 127)]);
    assert!(growth.windows(2).all(|pair| pair[0].1 < pair[1].1));
    assert_eq!(u32_keys(&map), model.ids());
    for key in 0..1000u32 {
        assert_eq!(map.find(&key), Some(key + 1));
    }
    assert_eq!(map.find(&1000), None);
    let buckets = model.entries.len();
    let (_, events) = trace(|| drop(map));
    let mut expected = vec![Rel(16, 8); 1000];
    expected.push(Rel(buckets * 8, 8));
    assert_eq!(events, expected);
}

#[test]
fn random_u32_operations_follow_the_list_model() {
    let mut rng = Rng(0x0123_4567_89AB_CDEF);
    let rounds = if cfg!(miri) { 400 } else { 6000 };
    let mut map: UnorderedU32Map<u64> = UnorderedU32Map::new();
    let mut model = Model::default();
    let mut values: BTreeMap<u32, u64> = BTreeMap::new();
    for _ in 0..rounds {
        // Keys that share buckets: multiples of the early bucket counts.
        let key = match rng.below(4) {
            0 => rng.below(40) as u32 * 13,
            1 => rng.below(40) as u32 * 29,
            2 => rng.below(60) as u32 * 59 + 1,
            _ => rng.below(300) as u32,
        };
        let value = rng.next();
        match rng.below(10) {
            0..=2 => {
                let old = model.entries.len();
                let (inserted, rehashed) = model.insert(u64::from(key), u64::from(key));
                let (_, events) = trace(|| *map.subscript(key).unwrap() = value);
                let expected = if inserted {
                    insertion_events(Req(24, 8), &[], old, rehashed)
                } else {
                    vec![]
                };
                assert_eq!(events, expected);
                values.insert(key, value);
            }
            3..=5 => {
                let (inserted, _) = model.insert(u64::from(key), u64::from(key));
                let (stored, fresh) = map.emplace(key, value).unwrap();
                assert_eq!(fresh, inserted);
                if inserted {
                    assert_eq!(*stored, value);
                    values.insert(key, value);
                } else {
                    assert_eq!(*stored, values[&key]);
                }
            }
            6..=8 => {
                model.erase(u64::from(key), u64::from(key));
                let present = values.remove(&key).is_some();
                let (_, events) = trace(|| map.erase(key));
                assert_eq!(events, if present { vec![Rel(24, 8)] } else { vec![] });
            }
            _ => {
                if let Some(stored) = map.find_mut(&key) {
                    *stored = value;
                    values.insert(key, value);
                } else {
                    assert!(!values.contains_key(&key));
                }
            }
        }
        assert_eq!(u32_keys(&map), model.ids());
        assert_eq!(map.find(&key), values.get(&key).copied());
    }
    let listed: BTreeMap<u32, u64> = map.iter().map(|(key, value)| (key, *value)).collect();
    assert_eq!(listed, values);
}

#[test]
fn erasing_without_an_array_or_entry_does_nothing() {
    let mut map: UnorderedU32Map = UnorderedU32Map::new();
    let (_, events) = trace(|| map.erase(5));
    assert_eq!(events, []);
    assert_eq!(map.find(&5), None);
    assert_eq!(map.iter().count(), 0);
    *map.subscript(1).unwrap() = 10;
    // Empty bucket, and an absent key in an occupied bucket.
    let (_, events) = trace(|| {
        map.erase(2);
        map.erase(14);
    });
    assert_eq!(events, []);
    // Erasing the only node empties its bucket; the map stays usable.
    map.erase(1);
    assert_eq!(map.iter().count(), 0);
    *map.subscript(27).unwrap() = 3;
    // 1 shares 27's bucket, whose entry is the head marker: 1 becomes the
    // list head.
    *map.subscript(1).unwrap() = 4;
    assert_eq!(
        map.iter().map(|(k, v)| (k, *v)).collect::<Vec<_>>(),
        [(1, 4), (27, 3)]
    );
}

/// A value that marks its drop.
struct Noted(u64);

impl Drop for Noted {
    fn drop(&mut self) {
        mark(self.0);
    }
}

#[test]
fn emplace_hits_drop_the_passed_value_without_requests() {
    let mut map: UnorderedU32Map<Noted> = UnorderedU32Map::new();
    let (_, events) = trace(|| assert!(map.emplace(7, Noted(1)).unwrap().1));
    assert_eq!(events, [Req(24, 8), Req(104, 8)]);
    let (_, events) = trace(|| {
        let (stored, inserted) = map.emplace(7, Noted(2)).unwrap();
        assert!(!inserted);
        assert_eq!(stored.0, 1);
    });
    assert_eq!(events, [Mark(2)]);
    let (_, events) = trace(|| map.erase(7));
    assert_eq!(events, [Mark(1), Rel(24, 8)]);
    let (_, events) = trace(|| drop(map));
    assert_eq!(events, [Rel(104, 8)]);
}

#[test]
fn failed_requests_keep_the_table_and_its_threshold() {
    let mut map: UnorderedU32Map = UnorderedU32Map::new();
    let (result, events) = trace_failing(0, || map.subscript(1).map(|_| ()));
    assert!(matches!(result, Err(StringError::Allocation(_))));
    assert_eq!(events, [Fail(16, 8)]);
    let (result, events) = trace_failing(1, || map.subscript(1).map(|_| ()));
    assert!(matches!(result, Err(StringError::Allocation(_))));
    assert_eq!(events, [Req(16, 8), Fail(104, 8), Rel(16, 8)]);
    let (result, events) = trace_failing(1, || map.emplace(1, 5).map(|_| ()));
    assert_eq!(result, Err(BadAlloc));
    assert_eq!(events, [Req(16, 8), Fail(104, 8), Rel(16, 8)]);
    assert_eq!(map.iter().count(), 0);
    let (_, events) = trace(|| *map.subscript(1).unwrap() = 1);
    assert_eq!(events, [Req(16, 8), Req(104, 8)]);
    for key in 2..=13 {
        *map.subscript(key).unwrap() = key;
    }
    let (result, events) = trace_failing(1, || map.subscript(14).map(|_| ()));
    assert!(result.is_err());
    assert_eq!(events, [Req(16, 8), Fail(232, 8), Rel(16, 8)]);
    assert_eq!(map.iter().count(), 13);
    let (_, events) = trace(|| *map.subscript(14).unwrap() = 14);
    assert_eq!(events, [Req(16, 8), Req(232, 8), Rel(104, 8)]);
    for key in 1..=14 {
        assert_eq!(map.find(&key), Some(key));
    }
}

#[test]
fn integer_maps_hash_the_zero_extended_key() {
    let mut map: IntegerMap<Vec<u64>, u64> = IntegerMap::new();
    let (_, events) = trace(|| map.subscript(1 << 40).unwrap().push(1));
    assert_eq!(events, [Req(40, 8), Req(104, 8), Req(32, 8)]);
    let (_, events) = trace(|| assert_eq!(map.subscript(1 << 40).unwrap(), &[1]));
    assert_eq!(events, []);
    let mut model = Model::default();
    model.insert(1 << 40, 1 << 40);
    for key in 0..40u64 {
        let key = key * 13 + (1 << 33);
        let old = model.entries.len();
        let (_, rehashed) = model.insert(key, key);
        let (_, events) = trace(|| {
            map.subscript(key).unwrap();
        });
        assert_eq!(events, insertion_events(Req(40, 8), &[], old, rehashed));
    }
    for key in 0..40u64 {
        assert!(map.subscript(key * 13 + (1 << 33)).unwrap().is_empty());
    }
    let mut small: IntegerMap<u32> = IntegerMap::new();
    let (_, events) = trace(|| *small.subscript(3).unwrap() += 1);
    assert_eq!(events, [Req(16, 8), Req(104, 8)]);
    *small.subscript(3).unwrap() += 1;
    assert_eq!(*small.subscript(3).unwrap(), 2);
    let (result, events) = trace_failing(0, || small.subscript(4).map(|_| ()));
    assert_eq!(result, Err(BadAlloc));
    assert_eq!(events, [Fail(16, 8)]);
}

#[test]
fn pointer_sets_compare_addresses() {
    let items = [0u64; 64];
    let mut set: PointerSet<u64> = PointerSet::new();
    assert!(!set.contains(&items[0]));
    let (_, events) = trace(|| set.insert(&items[0]).unwrap());
    assert_eq!(events, [Req(16, 8), Req(104, 8)]);
    let (_, events) = trace(|| set.insert(&items[0]).unwrap());
    assert_eq!(events, []);
    let mut model = Model::default();
    model.insert(0, (&items[0] as *const u64).addr() as u64);
    for (index, item) in items.iter().enumerate().skip(1) {
        let address = (item as *const u64).addr() as u64;
        let old = model.entries.len();
        let (_, rehashed) = model.insert(index as u64, address);
        let (_, events) = trace(|| set.insert(item).unwrap());
        assert_eq!(events, insertion_events(Req(16, 8), &[], old, rehashed));
    }
    assert!(items.iter().all(|item| set.contains(item)));
    let other = 0u64;
    assert!(!set.contains(&other));
    assert!(!set.contains(std::ptr::null()));
    let (result, events) = trace_failing(0, || set.insert(&other));
    assert_eq!(result, Err(BadAlloc));
    assert_eq!(events, [Fail(16, 8)]);
    assert!(!set.contains(&other));
}

fn long_key(id: usize) -> Vec<u8> {
    let mut key = format!("key-{id:03}-").into_bytes();
    key.resize(16 + id, b'a' + (id % 26) as u8);
    key
}

fn string_hash(bytes: &[u8]) -> u64 {
    PathKey::key_hash(bytes)
}

#[test]
fn string_sets_request_node_then_key_and_drop_in_list_order() {
    let keys: Vec<Vec<u8>> = (0..40).map(long_key).collect();
    let mut set: UnorderedSet<ByteString> = UnorderedSet::new();
    let mut model = Model::default();
    for (id, key) in keys.iter().enumerate() {
        let old = model.entries.len();
        let (_, rehashed) = model.insert(id as u64, string_hash(key));
        let (inserted, events) = trace(|| set.insert_new(key).unwrap());
        assert!(inserted);
        assert_eq!(
            events,
            insertion_events(Req(48, 8), &[Req(key.len() + 1, 1)], old, rehashed),
            "key {id}"
        );
        if id == 0 {
            assert_eq!(rehashed, Some(13));
        }
        if id == 13 {
            assert_eq!(rehashed, Some(29));
        }
    }
    for key in &keys {
        let (inserted, events) = trace(|| set.insert_new(key).unwrap());
        assert!(!inserted);
        assert_eq!(events, []);
        assert!(set.contains(key));
    }
    assert!(!set.contains(b"absent"));
    assert!(!set.contains(&long_key(40)));
    let buckets = model.entries.len();
    let (_, events) = trace(|| drop(set));
    let mut expected: Vec<Event> = model
        .ids()
        .into_iter()
        .flat_map(|id| [Rel(keys[id as usize].len() + 1, 1), Rel(48, 8)])
        .collect();
    expected.push(Rel(buckets * 8, 8));
    assert_eq!(events, expected);
}

#[test]
fn string_set_lookups_cross_the_small_table_boundary() {
    let mut set: UnorderedSet<ByteString> = UnorderedSet::new();
    let words: Vec<Vec<u8>> = (0..30).map(|i| format!("w{i}").into_bytes()).collect();
    for (count, word) in words.iter().enumerate() {
        for (index, other) in words.iter().enumerate() {
            assert_eq!(set.contains(other), index < count);
        }
        set.insert(word).unwrap();
        let (_, events) = trace(|| set.insert(word).unwrap());
        assert_eq!(events, []);
    }
    // Short keys need no second request.
    let mut set: UnorderedSet<ByteString> = UnorderedSet::new();
    let (_, events) = trace(|| set.insert(b"and_eq").unwrap());
    assert_eq!(events, [Req(48, 8), Req(104, 8)]);
}

#[test]
fn string_set_failures_release_what_they_requested() {
    let key = long_key(10);
    let mut set: UnorderedSet<ByteString> = UnorderedSet::new();
    let (result, events) = trace_failing(0, || set.insert_new(&key));
    assert!(matches!(result, Err(StringError::Allocation(_))));
    assert_eq!(events, [Fail(48, 8)]);
    let (result, events) = trace_failing(1, || set.insert_new(&key));
    assert!(matches!(result, Err(StringError::Allocation(_))));
    assert_eq!(events, [Req(48, 8), Fail(27, 1), Rel(48, 8)]);
    let (result, events) = trace_failing(2, || set.insert(&key));
    assert!(matches!(result, Err(StringError::Allocation(_))));
    assert_eq!(
        events,
        [Req(48, 8), Req(27, 1), Fail(104, 8), Rel(27, 1), Rel(48, 8)]
    );
    assert!(!set.contains(&key));
    let (_, events) = trace(|| set.insert(&key).unwrap());
    assert_eq!(events, [Req(48, 8), Req(27, 1), Req(104, 8)]);
    assert!(set.contains(&key));
}

#[test]
fn integer_sets_use_the_sign_extended_hash() {
    let mut set: UnorderedSet<i32> = UnorderedSet::new();
    let (_, events) = trace(|| set.insert(&-1).unwrap());
    assert_eq!(events, [Req(16, 8), Req(104, 8)]);
    let mut model = Model::default();
    model.insert(u64::MAX, u64::MAX);
    for code in [
        39, 34, 63, 92, 97, 98, 102, 110, 114, 116, 118, -14, -27, 13, 26,
    ] {
        let old = model.entries.len();
        let (_, rehashed) = model.insert(code as i64 as u64, code as i64 as u64);
        let (inserted, events) = trace(|| set.insert_new(&code).unwrap());
        assert!(inserted);
        assert_eq!(events, insertion_events(Req(16, 8), &[], old, rehashed));
    }
    assert!(set.contains(&-14) && set.contains(&118) && !set.contains(&40));
    assert!(!set.insert_new(&-1).unwrap());
    assert_eq!(<i32 as SetKey>::key_hash(&-2), (-2i64) as u64);
}

// A key type that logs the trait calls, like the existing lookup trace.

thread_local! {
    static CALLS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn log(call: String) {
    CALLS.with(|calls| calls.borrow_mut().push(call));
}

fn calls(body: impl FnOnce()) -> Vec<String> {
    CALLS.with(|calls| calls.borrow_mut().clear());
    body();
    CALLS.with(|calls| std::mem::take(&mut *calls.borrow_mut()))
}

struct Logged(u32);

impl SetKey for Logged {
    type View = u32;
    type Cache = u64;
    const SMALL: usize = 2;
    fn view(&self) -> &u32 {
        &self.0
    }
    fn key_hash(view: &u32) -> u64 {
        log(format!("key_hash {view}"));
        u64::from(*view)
    }
    fn key_equal(left: &u32, right: &u32) -> bool {
        log(format!("key_equal {left} {right}"));
        left == right
    }
    fn copy_key(view: &u32) -> Result<Self, StringError> {
        log(format!("copy_key {view}"));
        Ok(Logged(*view))
    }
    fn cache(hash: u64) -> u64 {
        log(format!("cache {hash}"));
        hash
    }
    fn hash(&self, cached: &u64) -> u64 {
        *cached
    }
    fn hash_matches(hash: u64, cached: &u64) -> bool {
        log(format!("hash_matches {hash} {cached}"));
        hash == *cached
    }
}

#[test]
fn small_tables_scan_without_hashing_and_large_ones_hash_once() {
    let mut set: UnorderedSet<Logged> = UnorderedSet::new();
    assert_eq!(
        calls(|| set.insert(&5).unwrap()),
        ["key_hash 5", "copy_key 5", "cache 5"]
    );
    assert_eq!(calls(|| assert!(set.contains(&5))), ["key_equal 5 5"]);
    assert_eq!(
        calls(|| set.insert(&18).unwrap()),
        ["key_equal 18 5", "key_hash 18", "copy_key 18", "cache 18"]
    );
    // List: 18 then 5 (18 and 5 share bucket 5 of 13: 18 goes first).
    assert_eq!(
        calls(|| assert!(set.contains(&5))),
        ["key_equal 5 18", "key_equal 5 5"]
    );
    assert_eq!(
        calls(|| assert!(!set.contains(&7))),
        ["key_equal 7 18", "key_equal 7 5", "key_hash 7"]
    );
    set.insert(&31).unwrap();
    // Three elements exceed SMALL: hash, then the bucket walk.
    assert_eq!(
        calls(|| assert!(set.contains(&5))),
        [
            "key_hash 5",
            "hash_matches 5 31",
            "hash_matches 5 18",
            "hash_matches 5 5",
            "key_equal 5 5"
        ]
    );
    assert_eq!(calls(|| assert!(!set.contains(&6))), ["key_hash 6"]);
    assert_eq!(
        calls(|| assert!(!set.insert_new(&31).unwrap())),
        ["key_hash 31", "hash_matches 31 31", "key_equal 31 31"]
    );
}

/// An uncached key whose hash, equality and copy calls are logged in the
/// trace notation of the addendum: `Hk`, `Ea:b`, `Ck`.
struct Uncached(i32);

impl SetKey for Uncached {
    type View = i32;
    type Cache = ();
    const SMALL: usize = 0;
    fn view(&self) -> &i32 {
        &self.0
    }
    fn key_hash(view: &i32) -> u64 {
        log(format!("H{view}"));
        i64::from(*view) as u64
    }
    fn key_equal(left: &i32, right: &i32) -> bool {
        log(format!("E{left}:{right}"));
        left == right
    }
    fn copy_key(view: &i32) -> Result<Self, StringError> {
        log(format!("C{view}"));
        Ok(Uncached(*view))
    }
    fn cache(_hash: u64) {}
    fn hash(&self, _cached: &()) -> u64 {
        Self::key_hash(&self.0)
    }
    fn hash_matches(_hash: u64, _cached: &()) -> bool {
        true
    }
}

#[test]
fn linking_never_hashes_the_new_key_again() {
    let mut set: UnorderedSet<Uncached> = UnorderedSet::new();
    // The empty table hashes the query only; the first growth has no stored
    // key to rehash.
    assert_eq!(calls(|| set.insert(&0).unwrap()), ["H0", "C0"]);
    // Each key goes to an empty bucket of 13: linking hashes only the old
    // list head, whose bucket entry is re-pointed.
    for key in 1..=12 {
        let expected = [
            format!("H{key}"),
            format!("C{key}"),
            format!("H{}", key - 1),
        ];
        assert_eq!(calls(|| set.insert(&key).unwrap()), expected);
    }
    // The 14th insertion grows to 29 buckets. Lookup in bucket 0 (list 12, ..,
    // 0), the copy, the rehash of every stored key in list order, then the
    // new key's bucket 13 is empty: the new head 0 is hashed, the new key is
    // not.
    let mut expected = vec!["H13".to_string(), "E13:0".to_string(), "C13".to_string()];
    expected.extend((0..=12).rev().map(|key| format!("H{key}")));
    expected.push("H0".to_string());
    assert_eq!(calls(|| set.insert(&13).unwrap()), expected);
    // No growth: 42 shares bucket 13 with the head 13; the walk hashes the
    // next stored key after the equality call, and linking at the head
    // marker hashes nothing.
    assert_eq!(
        calls(|| set.insert(&42).unwrap()),
        ["H42", "E42:13", "H0", "C42"]
    );
    assert_eq!(
        calls(|| assert!(!set.insert_new(&13).unwrap())),
        ["H13", "E13:42", "H13", "E13:13"]
    );
    // Absent lookups: -1 hashes to 2^64 - 1 (sign extension).
    for key in [-1, 26, 71] {
        assert_eq!(
            calls(|| assert!(!set.contains(&key))),
            expected_probe(key, &set_order()),
            "{key}"
        );
    }
}

/// The list order after `linking_never_hashes_the_new_key_again`'s inserts.
fn set_order() -> Vec<i32> {
    let mut order = vec![42, 13];
    order.extend(0..=12);
    order
}

/// The calls of an absent lookup of `key` in a 29-bucket set listing `order`
/// (identity hashes, sign-extended).
fn expected_probe(key: i32, order: &[i32]) -> Vec<String> {
    let bucket = |k: i32| (i64::from(k) as u64 % 29) as usize;
    let target = bucket(key);
    let mut calls = vec![format!("H{key}")];
    let Some(start) = order.iter().position(|&k| bucket(k) == target) else {
        return calls;
    };
    for (index, &stored) in order.iter().enumerate().skip(start) {
        calls.push(format!("E{key}:{stored}"));
        match order.get(index + 1) {
            Some(&next) => {
                calls.push(format!("H{next}"));
                if bucket(next) != target {
                    break;
                }
            }
            None => break,
        }
    }
    calls
}

// insert_static failures: run in a child process, which aborts.

const STATIC_CASE: &str = "CLEANROOM_STATIC_CASE";
const BAD_ALLOC_MESSAGE: &str =
    "terminate called after throwing an instance of 'std::bad_alloc'\n  what():  std::bad_alloc\n";

fn run_static_case(case: &str) {
    let key = long_key(10);
    let mut set: UnorderedSet<ByteString> = UnorderedSet::new();
    let refuse_at = match case {
        "node" => 0,
        "copy" => 1,
        _ => 2,
    };
    trace_failing(refuse_at, || set.insert_static(&key));
    unreachable!("insert_static returned after a refused request");
}

#[test]
fn insert_static_failures_release_and_terminate_in_order() {
    use std::os::unix::process::ExitStatusExt;
    if let Ok(case) = std::env::var(STATIC_CASE) {
        run_static_case(&case);
    }
    if cfg!(miri) {
        return;
    }
    let cases = [
        // Nothing to release.
        ("node", "Fail(48, 8)\n"),
        // The node storage is released before the message.
        ("copy", "Req(48, 8)\nFail(27, 1)\nRel(48, 8)\n"),
        // The pending node and its key stay unreleased.
        ("buckets", "Req(48, 8)\nReq(27, 1)\nFail(104, 8)\n"),
    ];
    for (case, events) in cases {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "insert_static_failures_release_and_terminate_in_order",
                "--exact",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(STATIC_CASE, case)
            .env("CLEANROOM_TRACE_ECHO", "1")
            .output()
            .unwrap();
        assert_eq!(
            output.status.signal(),
            Some(6),
            "{case}: {:?}",
            output.status
        );
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert_eq!(stderr, format!("{events}{BAD_ALLOC_MESSAGE}"), "{case}");
    }
    // Without failures the static insertion behaves as insert.
    let key = long_key(10);
    let mut set: UnorderedSet<ByteString> = UnorderedSet::new();
    let (_, events) = trace(|| {
        set.insert_static(&key);
        set.insert_static(&key);
    });
    assert_eq!(events, [Req(48, 8), Req(27, 1), Req(104, 8)]);
    assert!(set.contains(&key));
}
