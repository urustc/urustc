// SPDX-License-Identifier: Apache-2.0

//! The unique-key hash map: growth, chain order, lookup modes, duplicates
//! and the state after each refused request.
use crate::recorder::{Event, echo_from_now, record, record_with, trace};
use std::cell::Cell;
use std::os::unix::process::ExitStatusExt;
use std::process::Command;
use urc_driver::compat::byte_string::{ByteString, StringError};
use urc_driver::compat::hash_map::{MapKey, PathKey, UnorderedMap};

thread_local! {
    static HASHES: Cell<usize> = const { Cell::new(0) };
    static EQUALS: Cell<usize> = const { Cell::new(0) };
    // The address of the probe view, or 0 when not checked.
    static PROBE: Cell<usize> = const { Cell::new(0) };
    static PROBE_FIRST: Cell<bool> = const { Cell::new(true) };
}

fn reset_counts() {
    HASHES.set(0);
    PROBE_HASHES.set(0);
    EQUALS.set(0);
    PROBE.set(0);
    PROBE_FIRST.set(true);
}

fn note_equal(left: usize, right: usize) {
    EQUALS.set(EQUALS.get() + 1);
    let probe = PROBE.get();
    if probe != 0 && (left != probe || right == probe) {
        PROBE_FIRST.set(false);
    }
}

/// A 16-byte key hashed by its first word, like the file-identity key, so
/// every lookup in a nonempty map is hashed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Identity {
    hash: u64,
    id: u64,
}

impl MapKey for Identity {
    type View = Identity;
    const SMALL: usize = 0;
    fn view(&self) -> &Identity {
        self
    }
    fn key_hash(view: &Identity) -> u64 {
        HASHES.set(HASHES.get() + 1);
        view.hash
    }
    fn key_equal(left: &Identity, right: &Identity) -> bool {
        note_equal(left as *const _ as usize, right as *const _ as usize);
        left == right
    }
    fn copy_key(view: &Identity) -> Result<Self, StringError> {
        Ok(*view)
    }
}

/// A path key that counts its hash and equality calls.
struct Counted(PathKey);

impl MapKey for Counted {
    type View = [u8];
    const SMALL: usize = 20;
    fn view(&self) -> &[u8] {
        self.0.view()
    }
    fn key_hash(view: &[u8]) -> u64 {
        HASHES.set(HASHES.get() + 1);
        PathKey::key_hash(view)
    }
    fn key_equal(left: &[u8], right: &[u8]) -> bool {
        note_equal(left.as_ptr() as usize, right.as_ptr() as usize);
        PathKey::key_equal(left, right)
    }
    fn copy_key(view: &[u8]) -> Result<Self, StringError> {
        PathKey::copy_key(view).map(Counted)
    }
}

thread_local! {
    static PROBE_HASHES: Cell<usize> = const { Cell::new(0) };
}

/// The hash of both test keys below: pairs of values share a hash, so
/// buckets hold runs with equal and with different hashes.
fn paired_hash(value: u64) -> u64 {
    value >> 1
}

/// An 8-byte key whose records do not store the hash, like u64, but whose
/// hash is not the key itself. Hashes of the probe are counted separately.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Unstored(u64);

impl MapKey for Unstored {
    type View = Unstored;
    const SMALL: usize = 0;
    const STORES_HASH: bool = false;
    fn view(&self) -> &Unstored {
        self
    }
    fn key_hash(view: &Unstored) -> u64 {
        HASHES.set(HASHES.get() + 1);
        if view as *const _ as usize == PROBE.get() {
            PROBE_HASHES.set(PROBE_HASHES.get() + 1);
        }
        paired_hash(view.0)
    }
    fn key_equal(left: &Unstored, right: &Unstored) -> bool {
        note_equal(left as *const _ as usize, right as *const _ as usize);
        left == right
    }
    fn copy_key(view: &Unstored) -> Result<Self, StringError> {
        Ok(*view)
    }
}

fn is_allocation<T>(result: &Result<T, StringError>) -> bool {
    matches!(result, Err(StringError::Allocation(_)))
}

/// The keys whose entry records `events` release, in order, given each
/// record's address from its request.
fn released_keys(owners: &[(usize, u64)], events: &[Event], record: usize) -> Vec<u64> {
    events
        .iter()
        .filter(|event| event.kind == b'-' && event.size == record)
        .map(|event| {
            owners
                .iter()
                .find(|(address, _)| *address == event.address)
                .expect("a released record that was not requested")
                .1
        })
        .collect()
}

/// Insert `key` with value `key * 10`, returning its record's address.
fn insert(map: &mut UnorderedMap<u64, u32>, key: u64) -> usize {
    let (result, events) = record(None, || map.emplace(&key, key as u32 * 10));
    result.unwrap();
    assert_eq!(events[0].kind, b'+');
    assert_eq!(events[0].size, 24);
    events[0].address
}

const PATH: &[u8] = b"/usr/include/stdio.h";

#[test]
fn example_one_chain_order_and_clear() {
    let mut map = UnorderedMap::<u64, u32>::new();
    let mut owners = Vec::new();
    let (result, events) = record(None, || map.emplace(&1, 10));
    result.unwrap();
    assert_eq!(trace(&events), ["+24/8", "+104/8"]);
    owners.push((events[0].address, 1));
    for key in [14, 2] {
        let (result, events) = record(None, || map.emplace(&key, key as u32 * 10));
        result.unwrap();
        assert_eq!(trace(&events), ["+24/8"]);
        owners.push((events[0].address, key));
    }
    let (result, events) = record(None, || map.emplace(&14, 999));
    result.unwrap();
    assert!(events.is_empty());
    assert_eq!(map.find(&14), Some(140));
    assert_eq!(map.size(), 3);

    let ((), events) = record(None, || map.clear());
    assert_eq!(trace(&events), ["-24/8", "-24/8", "-24/8"]);
    assert_eq!(released_keys(&owners, &events, 24), [2, 14, 1]);
    assert_eq!(map.size(), 0);
    assert_eq!(map.find(&1), None);

    // N = 13 and T = 13 survive clear: 13 entries fit, the 14th grows.
    for key in 100..113 {
        let (result, events) = record(None, || map.emplace(&key, 0));
        result.unwrap();
        assert_eq!(trace(&events), ["+24/8"]);
    }
    let (result, events) = record(None, || map.emplace(&113, 0));
    result.unwrap();
    assert_eq!(trace(&events), ["+24/8", "+232/8", "-104/8"]);
}

#[test]
fn example_two_rebuild_reverses_the_chain() {
    // Before growth each key opens a bucket and goes to the front.
    let mut map = UnorderedMap::<u64, u32>::new();
    let owners: Vec<_> = (0..13).map(|key| (insert(&mut map, key), key)).collect();
    let ((), events) = record(None, move || drop(map));
    let mut expected = vec!["-24/8"; 13];
    expected.push("-104/8");
    assert_eq!(trace(&events), expected);
    assert_eq!(
        released_keys(&owners, &events, 24),
        (0..13).rev().collect::<Vec<_>>()
    );

    let mut map = UnorderedMap::<u64, u32>::new();
    let mut owners: Vec<_> = (0..13).map(|key| (insert(&mut map, key), key)).collect();
    let (result, events) = record(None, || map.emplace(&13, 130));
    result.unwrap();
    assert_eq!(trace(&events), ["+24/8", "+232/8", "-104/8"]);
    owners.push((events[0].address, 13));
    for key in 0..14 {
        assert_eq!(map.find(&key), Some(key as u32 * 10));
    }
    let ((), events) = record(None, move || drop(map));
    let mut expected = vec!["-24/8"; 14];
    expected.push("-232/8");
    assert_eq!(trace(&events), expected);
    let mut order = vec![13];
    order.extend(0..13);
    assert_eq!(released_keys(&owners, &events, 24), order);
}

#[test]
fn rebuild_groups_buckets_in_reverse_first_appearance() {
    // 13 buckets: keys 1, 14 and 27 share bucket 1; 2 and 15 share bucket 2.
    // Inserted 1, 14, 2, 27, 15 the chain is [15, 2, 27, 14, 1]. Rebuilt for 29
    // buckets (1, 2, 14, 15 and 27 are all distinct there) each entry opens a
    // bucket, so the chain reverses: [1, 14, 27, 2, 15]; key 40 (bucket 11)
    // then goes to the front.
    let mut map = UnorderedMap::<u64, u32>::new();
    let mut owners = Vec::new();
    for key in [1, 14, 2, 27, 15] {
        owners.push((insert(&mut map, key), key));
    }
    for key in [3, 4, 5, 6, 7, 8, 9, 10] {
        owners.push((insert(&mut map, key), key));
    }
    // Chain now: [10, 9, ..., 3, 15, 2, 27, 14, 1].
    let (result, events) = record(None, || map.emplace(&40, 400));
    result.unwrap();
    assert_eq!(trace(&events), ["+24/8", "+232/8", "-104/8"]);
    owners.push((events[0].address, 40));
    let ((), events) = record(None, move || drop(map));
    assert_eq!(
        released_keys(&owners, &events, 24),
        [40, 1, 14, 27, 2, 15, 3, 4, 5, 6, 7, 8, 9, 10]
    );

    // A bucket's run is newest first, and a rebuild reverses it. With 29
    // buckets, 0, 29 and 58 share bucket 0 and 1 and 30 share bucket 1;
    // 0, 1711 and 3422 share bucket 0 both for 29 and for 59 buckets.
    let build = |keys: &[u64]| {
        let mut map = UnorderedMap::<u64, u32>::new();
        let owners: Vec<_> = keys
            .iter()
            .map(|&key| (insert(&mut map, key), key))
            .collect();
        let ((), events) = record(None, move || drop(map));
        released_keys(&owners, &events, 24)
    };
    let position = |keys: &[u64], key| keys.iter().position(|&k| k == key).unwrap();
    let mut keys: Vec<u64> = (100..114).collect();
    keys.extend([0, 29, 1, 58, 30]);
    let order = build(&keys);
    assert_eq!(position(&order, 29), position(&order, 58) + 1);
    assert_eq!(position(&order, 0), position(&order, 29) + 1);
    assert_eq!(position(&order, 1), position(&order, 30) + 1);

    let mut keys: Vec<u64> = (100..114).collect();
    keys.extend([0, 1711, 3422]);
    let order = build(&keys);
    assert_eq!(position(&order, 1711), position(&order, 3422) + 1);
    assert_eq!(position(&order, 0), position(&order, 1711) + 1);
    // 13 more keys make 30 entries: the 30th insertion rebuilds for 59.
    keys.extend(200..213);
    let order = build(&keys);
    assert_eq!(position(&order, 1711), position(&order, 0) + 1);
    assert_eq!(position(&order, 3422), position(&order, 1711) + 1);
}

#[test]
fn bucket_counts_follow_the_growth_table() {
    const TABLE: [(u64, usize); 18] = [
        (1, 13),
        (14, 29),
        (30, 59),
        (60, 127),
        (128, 257),
        (258, 541),
        (542, 1109),
        (1110, 2357),
        (2358, 5087),
        (5088, 10273),
        (10274, 20753),
        (20754, 42043),
        (42044, 85229),
        (85230, 172933),
        (172934, 351061),
        (351062, 712697),
        (712698, 1447153),
        (1447154, 2938679),
    ];
    let mut map = UnorderedMap::<u64, u32>::new();
    let last = TABLE[TABLE.len() - 1].0;
    let mut growth = Vec::new();
    for number in 1..=last {
        // An odd multiplier keeps the keys distinct and spreads them.
        let key = number.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let (result, events) = record_with(None, 24, || map.emplace(&key, 0));
        result.unwrap();
        if !events.is_empty() {
            growth.push((number, trace(&events)));
        }
    }
    let mut previous = 0;
    let expected: Vec<_> = TABLE
        .iter()
        .map(|&(number, count)| {
            let mut events = vec![format!("+{}/8", count * 8)];
            if previous != 0 {
                events.push(format!("-{}/8", previous * 8));
            }
            previous = count;
            (number, events)
        })
        .collect();
    assert_eq!(growth, expected);
    assert_eq!(map.size(), last as usize);
}

#[test]
fn string_keys_grow_at_the_same_insertions() {
    let mut map = UnorderedMap::<PathKey, u32>::new();
    let mut growth = Vec::new();
    for number in 1..=130u32 {
        let key = format!("k{number}");
        let (result, events) = record(None, || map.emplace(key.as_bytes(), number));
        result.unwrap();
        let text = trace(&events);
        if text.len() > 1 {
            growth.push((number, text));
        }
    }
    assert_eq!(
        growth,
        [
            (1, vec!["+56/8", "+104/8"]),
            (14, vec!["+56/8", "+232/8", "-104/8"]),
            (30, vec!["+56/8", "+472/8", "-232/8"]),
            (60, vec!["+56/8", "+1016/8", "-472/8"]),
            (128, vec!["+56/8", "+2056/8", "-1016/8"]),
        ]
        .map(|(number, events)| (
            number,
            events
                .iter()
                .map(|event| event.to_string())
                .collect::<Vec<_>>()
        ))
    );
    for number in 1..=130u32 {
        assert_eq!(map.find(format!("k{number}").as_bytes()), Some(number));
    }
    assert_eq!(map.find(b"k0"), None);
    assert_eq!(map.find(b"k131"), None);
}

#[test]
fn clear_keeps_the_buckets_and_threshold() {
    let mut map = UnorderedMap::<u64, u32>::new();
    for key in 0..14 {
        insert(&mut map, key);
    }
    let ((), events) = record(None, || map.clear());
    assert_eq!(trace(&events), vec!["-24/8"; 14]);
    assert_eq!(map.size(), 0);
    for key in 1000..1029 {
        let (result, events) = record(None, || map.emplace(&key, 0));
        result.unwrap();
        assert_eq!(trace(&events), ["+24/8"]);
    }
    let (result, events) = record(None, || map.emplace(&1029, 0));
    result.unwrap();
    assert_eq!(trace(&events), ["+24/8", "+472/8", "-232/8"]);

    // A key with heap storage is released before its record.
    let mut map = UnorderedMap::<PathKey, u32>::new();
    map.emplace(PATH, 1).unwrap();
    let ((), events) = record(None, || map.clear());
    assert_eq!(trace(&events), ["-21/1", "-56/8"]);
    let ((), events) = record(None, || map.clear());
    assert!(events.is_empty());
    let (result, events) = record(None, || map.emplace(PATH, 2));
    result.unwrap();
    assert_eq!(trace(&events), ["+56/8", "+21/1"]);
    assert_eq!(map.find(PATH), Some(2));

    // An empty map releases nothing and has no bucket array.
    let map = UnorderedMap::<PathKey, u32>::new();
    let ((), events) = record(None, move || drop(map));
    assert!(events.is_empty());
}

#[test]
fn example_three_string_keys() {
    let mut map = UnorderedMap::<PathKey, i32>::new();
    let ((), events) = record(None, || map.emplace_static(b"alignas", 7));
    assert_eq!(trace(&events), ["+56/8", "+104/8"]);
    let (result, events) = record(None, || map.emplace(PATH, 8));
    result.unwrap();
    assert_eq!(trace(&events), ["+56/8", "+21/1"]);
    let ((), events) = record(None, || map.emplace_static(b"alignas", 9));
    assert!(events.is_empty());
    assert_eq!(map.find(b"alignas"), Some(7));
    assert_eq!(map.find(PATH), Some(8));
    assert_eq!(map.find(b"align"), None);
    assert_eq!(map.find(b"alignas\0"), None);
    assert_eq!(map.find(b""), None);
    map.emplace(b"", 10).unwrap();
    assert_eq!(map.find(b""), Some(10));
    let ((), events) = record(None, move || drop(map));
    let text = trace(&events);
    assert_eq!(text.len(), 5);
    assert_eq!(text.iter().filter(|event| *event == "-56/8").count(), 3);
    let key = text.iter().position(|event| event == "-21/1").unwrap();
    assert_eq!(text[key + 1], "-56/8");
    assert_eq!(text[4], "-104/8");
}

#[test]
fn entry_records_and_map_sizes() {
    fn first_request<K: MapKey, V: Copy>(key: &K::View, value: V) -> String {
        let mut map = UnorderedMap::<K, V>::new();
        let (result, events) = record(None, || map.emplace(key, value));
        result.unwrap();
        events[0].text()
    }
    let identity = Identity { hash: 3, id: 3 };
    assert_eq!(first_request::<PathKey, u32>(b"k", 1), "+56/8");
    assert_eq!(first_request::<PathKey, i32>(b"k", 1), "+56/8");
    assert_eq!(
        first_request::<PathKey, *const u8>(b"k", std::ptr::null()),
        "+56/8"
    );
    assert_eq!(
        first_request::<PathKey, *mut u8>(b"k", std::ptr::null_mut()),
        "+56/8"
    );
    assert_eq!(first_request::<PathKey, ()>(b"k", ()), "+48/8");
    assert_eq!(
        first_request::<Identity, *mut u8>(&identity, std::ptr::null_mut()),
        "+40/8"
    );
    assert_eq!(first_request::<Identity, ()>(&identity, ()), "+32/8");
    assert_eq!(first_request::<u64, u32>(&5, 1), "+24/8");
    assert_eq!(std::mem::size_of::<UnorderedMap<PathKey, i32>>(), 48);
    assert_eq!(std::mem::size_of::<UnorderedMap<PathKey, ()>>(), 48);
    assert_eq!(std::mem::size_of::<UnorderedMap<Identity, *mut u8>>(), 48);
    assert_eq!(std::mem::size_of::<UnorderedMap<u64, u32>>(), 48);
    assert_eq!(std::mem::align_of::<UnorderedMap<u64, u32>>(), 8);
}

#[test]
fn small_and_hashed_lookups_agree() {
    let keys: Vec<Vec<u8>> = (0..40)
        .map(|index| format!("/usr/include/header-{index}.h").into_bytes())
        .collect();
    let mut small = UnorderedMap::<Counted, u32>::new();
    let mut large = UnorderedMap::<Counted, u32>::new();
    for (index, key) in keys.iter().enumerate().take(30) {
        if index < 20 {
            reset_counts();
            small.emplace(key, index as u32).unwrap();
            assert_eq!(HASHES.get(), 1, "one hash per insertion");
        }
        reset_counts();
        large.emplace(key, index as u32).unwrap();
        assert_eq!(HASHES.get(), 1, "one hash per insertion");
    }
    assert_eq!((small.size(), large.size()), (20, 30));
    for (index, key) in keys.iter().enumerate() {
        reset_counts();
        PROBE.set(key.as_ptr() as usize);
        let found = small.find(key);
        assert_eq!(HASHES.get(), 0, "a small-mode find computes no hash");
        assert_eq!(found, (index < 20).then_some(index as u32));
        assert!(EQUALS.get() >= 1);
        assert!(PROBE_FIRST.get(), "the probe is the first argument");
        reset_counts();
        PROBE.set(key.as_ptr() as usize);
        let found = large.find(key);
        assert_eq!(HASHES.get(), 1, "a hashed-mode find hashes once");
        assert_eq!(found, (index < 30).then_some(index as u32));
        // In hashed mode only equal stored hashes reach a key comparison.
        assert!(EQUALS.get() <= 1);
        assert!(PROBE_FIRST.get(), "the probe is the first argument");
    }
    // A duplicate in small mode is found by the scan with no hash.
    reset_counts();
    let (result, events) = record(None, || small.emplace(&keys[3], 99));
    result.unwrap();
    assert!(events.is_empty());
    assert_eq!(HASHES.get(), 0);
    assert_eq!(small.find(&keys[3]), Some(3));
    // The 21st insertion scans the 20 entries, then hashes once.
    reset_counts();
    small.emplace(&keys[20], 20).unwrap();
    assert_eq!(HASHES.get(), 1);
    assert_eq!(EQUALS.get(), 20);
    // Now 21 entries: lookups are hashed.
    reset_counts();
    assert_eq!(small.find(&keys[0]), Some(0));
    assert_eq!(HASHES.get(), 1);
    // The 22nd insertion's lookup is hashed: still one hash in all.
    reset_counts();
    small.emplace(&keys[21], 21).unwrap();
    assert_eq!(HASHES.get(), 1);
    for (index, key) in keys.iter().enumerate() {
        assert_eq!(small.find(key), (index < 22).then_some(index as u32));
    }
}

#[test]
fn stored_hashes_are_compared_before_keys() {
    let mut map = UnorderedMap::<Identity, u32>::new();
    reset_counts();
    assert_eq!(map.find(&Identity { hash: 1, id: 1 }), None);
    assert_eq!(HASHES.get(), 0, "an empty map is searched without a hash");
    map.emplace(&Identity { hash: 1, id: 1 }, 10).unwrap();
    assert_eq!((HASHES.get(), EQUALS.get()), (1, 0));
    let lookup = |key: Identity| {
        reset_counts();
        PROBE.set(&key as *const _ as usize);
        let found = map.find(&key);
        assert!(PROBE_FIRST.get());
        (found, HASHES.get(), EQUALS.get())
    };
    // Same bucket (14 mod 13 = 1), different stored hash: no comparison.
    assert_eq!(lookup(Identity { hash: 14, id: 2 }), (None, 1, 0));
    // Same hash, different key: one comparison.
    assert_eq!(lookup(Identity { hash: 1, id: 3 }), (None, 1, 1));
    // Empty bucket.
    assert_eq!(lookup(Identity { hash: 2, id: 1 }), (None, 1, 0));
    assert_eq!(lookup(Identity { hash: 1, id: 1 }), (Some(10), 1, 1));
    map.emplace(&Identity { hash: 14, id: 2 }, 20).unwrap();
    let lookup = |key: Identity| {
        reset_counts();
        PROBE.set(&key as *const _ as usize);
        let found = map.find(&key);
        assert!(PROBE_FIRST.get());
        (found, HASHES.get(), EQUALS.get())
    };
    // The chain is [14, 1]: the entry for 14 is skipped by its hash.
    assert_eq!(lookup(Identity { hash: 1, id: 1 }), (Some(10), 1, 1));
    assert_eq!(lookup(Identity { hash: 14, id: 2 }), (Some(20), 1, 1));
    assert_eq!(lookup(Identity { hash: 27, id: 9 }), (None, 1, 0));
    map.clear();
    reset_counts();
    assert_eq!(map.find(&Identity { hash: 1, id: 1 }), None);
    assert_eq!(HASHES.get(), 0, "a cleared map is searched without a hash");
}

#[test]
fn present_keys_cause_no_requests() {
    let mut map = UnorderedMap::<PathKey, u32>::new();
    map.emplace(PATH, 1).unwrap();
    let (result, events) = record(None, || map.emplace(PATH, 2));
    result.unwrap();
    assert!(events.is_empty());
    let (result, events) = record(None, || map.emplace_or_existing(PATH, 3));
    assert_eq!(result.unwrap(), Some(1));
    assert!(events.is_empty());
    let owned = PathKey(ByteString::from_bytes(PATH).unwrap());
    let (result, events) = record(None, || map.emplace_owned(owned, 4));
    result.unwrap();
    assert_eq!(trace(&events), ["-21/1"], "the passed key is dropped");
    let ((), events) = record(None, || map.emplace_static(PATH, 5));
    assert!(events.is_empty());
    assert_eq!(map.find(PATH), Some(1));
    assert_eq!(map.size(), 1);

    let mut map = UnorderedMap::<u64, u32>::new();
    assert_eq!(map.emplace_or_existing(&7, 70).unwrap(), None);
    let (result, events) = record(None, || map.emplace_or_existing(&7, 71));
    assert_eq!(result.unwrap(), Some(70));
    assert!(events.is_empty());
    assert_eq!(map.find(&7), Some(70));

    // A moved-in key is not copied.
    let mut map = UnorderedMap::<PathKey, u32>::new();
    map.emplace(b"first", 0).unwrap();
    let owned = PathKey(ByteString::from_bytes(PATH).unwrap());
    let (result, events) = record(None, || map.emplace_owned(owned, 6));
    result.unwrap();
    assert_eq!(trace(&events), ["+56/8"]);
    assert_eq!(map.find(PATH), Some(6));
}

#[test]
fn refusing_each_request_of_a_first_string_insertion() {
    type Attempt = fn(&mut UnorderedMap<PathKey, u32>, &[u8]) -> Result<(), StringError>;
    let attempts: [Attempt; 2] = [
        |map, key| map.emplace(key, 5),
        |map, key| {
            map.emplace_or_existing(key, 5)
                .map(|existing| assert_eq!(existing, None))
        },
    ];
    let long: [(Option<usize>, &[&str]); 3] = [
        (Some(0), &["!56/8"]),
        (Some(1), &["+56/8", "!21/1", "-56/8"]),
        (Some(2), &["+56/8", "+21/1", "!104/8", "-21/1", "-56/8"]),
    ];
    let short: [(Option<usize>, &[&str]); 2] = [
        (Some(0), &["!56/8"]),
        (Some(1), &["+56/8", "!104/8", "-56/8"]),
    ];
    for attempt in attempts {
        for (key, cases, success) in [
            (PATH, &long[..], &["+56/8", "+21/1", "+104/8"][..]),
            (&b"stdio.h"[..], &short[..], &["+56/8", "+104/8"][..]),
        ] {
            let mut map = UnorderedMap::<PathKey, u32>::new();
            for &(refuse, expected) in cases {
                let (result, events) = record(refuse, || attempt(&mut map, key));
                assert!(is_allocation(&result));
                assert_eq!(trace(&events), expected);
                assert_eq!(map.size(), 0);
                assert_eq!(map.find(key), None);
            }
            // Growth is tried again, with the need raised to 11.
            let (result, events) = record(None, || attempt(&mut map, key));
            result.unwrap();
            assert_eq!(trace(&events), success);
            assert_eq!(map.find(key), Some(5));
        }
    }
}

#[test]
fn refusing_each_request_of_an_owned_key_insertion() {
    let cases: [(usize, &[&str]); 2] = [
        (0, &["!56/8", "-21/1"]),
        (1, &["+56/8", "!104/8", "-21/1", "-56/8"]),
    ];
    let mut map = UnorderedMap::<PathKey, u32>::new();
    for (refuse, expected) in cases {
        let owned = PathKey(ByteString::from_bytes(PATH).unwrap());
        let (result, events) = record(Some(refuse), || map.emplace_owned(owned, 5));
        assert!(is_allocation(&result));
        assert_eq!(trace(&events), expected);
        assert_eq!(map.size(), 0);
        assert_eq!(map.find(PATH), None);
    }
    let owned = PathKey(ByteString::from_bytes(PATH).unwrap());
    let (result, events) = record(None, || map.emplace_owned(owned, 5));
    result.unwrap();
    assert_eq!(trace(&events), ["+56/8", "+104/8"]);
    assert_eq!(map.find(PATH), Some(5));
}

#[test]
fn refused_growth_of_a_full_map_changes_nothing() {
    // 29 entries reach T = 29; the 30th insertion needs 59 buckets. The maps
    // hold more than SMALL entries, so these lookups are hashed.
    let fill = || {
        let mut map = UnorderedMap::<PathKey, u32>::new();
        let mut owners = Vec::new();
        for number in 0..29u64 {
            let key = format!("entry-{number}");
            let (result, events) = record(None, || map.emplace(key.as_bytes(), number as u32));
            result.unwrap();
            owners.push((events[0].address, number));
        }
        (map, owners)
    };
    // The keys in release order, and the release trace.
    let release = |map: UnorderedMap<PathKey, u32>, owners: &[(usize, u64)]| {
        let ((), events) = record(None, move || drop(map));
        (released_keys(owners, &events, 56), trace(&events))
    };
    let (map, owners) = fill();
    let reference = release(map, &owners);
    let mut expected_releases = vec!["-56/8"; 29];
    expected_releases.push("-232/8");
    assert_eq!(reference.1, expected_releases);
    let cases: [(usize, &[&str]); 3] = [
        (0, &["!56/8"]),
        (1, &["+56/8", "!21/1", "-56/8"]),
        (2, &["+56/8", "+21/1", "!472/8", "-21/1", "-56/8"]),
    ];
    for (refuse, expected) in cases {
        let (mut map, owners) = fill();
        let (result, events) = record(Some(refuse), || map.emplace(PATH, 99));
        assert!(is_allocation(&result));
        assert_eq!(trace(&events), expected);
        assert_eq!(map.size(), 29);
        assert_eq!(map.find(PATH), None);
        for number in 0..29u32 {
            assert_eq!(map.find(format!("entry-{number}").as_bytes()), Some(number));
        }
        // Chain order and bucket count are unchanged.
        assert_eq!(release(map, &owners), reference);
    }
    // Owned keys: the record or the array refused.
    let cases: [(usize, &[&str]); 2] = [
        (0, &["!56/8", "-21/1"]),
        (1, &["+56/8", "!472/8", "-21/1", "-56/8"]),
    ];
    for (refuse, expected) in cases {
        let (mut map, owners) = fill();
        let owned = PathKey(ByteString::from_bytes(PATH).unwrap());
        let (result, events) = record(Some(refuse), || map.emplace_owned(owned, 99));
        assert!(is_allocation(&result));
        assert_eq!(trace(&events), expected);
        assert_eq!(map.size(), 29);
        assert_eq!(map.find(PATH), None);
        assert_eq!(release(map, &owners), reference);
    }
}

#[test]
fn refused_growth_keeps_the_chain_order() {
    let mut map = UnorderedMap::<u64, u32>::new();
    let owners: Vec<_> = (0..13).map(|key| (insert(&mut map, key), key)).collect();
    for (refuse, expected) in [(0, &["!24/8"][..]), (1, &["+24/8", "!232/8", "-24/8"][..])] {
        let (result, events) = record(Some(refuse), || map.emplace(&13, 130));
        assert!(is_allocation(&result));
        assert_eq!(trace(&events), expected);
        assert_eq!(map.size(), 13);
        assert_eq!(map.find(&13), None);
        for key in 0..13 {
            assert_eq!(map.find(&key), Some(key as u32 * 10));
        }
    }
    let ((), events) = record(None, move || drop(map));
    let mut expected = vec!["-24/8"; 13];
    expected.push("-104/8");
    assert_eq!(trace(&events), expected);
    assert_eq!(
        released_keys(&owners, &events, 24),
        (0..13).rev().collect::<Vec<_>>()
    );
}

#[test]
fn example_four_refused_bucket_array() {
    let mut map = UnorderedMap::<Identity, ()>::new();
    let key = Identity { hash: 5, id: 5 };
    let (result, events) = record(Some(1), || map.emplace(&key, ()));
    assert!(is_allocation(&result));
    assert_eq!(trace(&events), ["+32/8", "!104/8", "-32/8"]);
    assert_eq!(map.size(), 0);
    assert_eq!(map.find(&key), None);
    let (result, events) = record(None, || map.emplace(&key, ()));
    result.unwrap();
    assert_eq!(trace(&events), ["+32/8", "+104/8"]);
    assert_eq!(map.find(&key), Some(()));
}

/// The signal terminate raises.
const SIGABRT: i32 = 6;

/// The child side of `emplace_static_terminates_on_failure`: terminate ends
/// it with SIGABRT, which the parent observes as the child's exit status.
fn terminate_in_child(refuse: usize) {
    let mut map = UnorderedMap::<PathKey, i32>::new();
    eprintln!("BEGIN");
    echo_from_now(refuse);
    map.emplace_static(PATH, 1);
    std::process::exit(0);
}

#[test]
fn emplace_static_terminates_on_failure() {
    if let Ok(refuse) = std::env::var("COMPAT_STATIC_REFUSE") {
        terminate_in_child(refuse.parse().unwrap());
    }
    // Only a failed key copy releases the record before terminating.
    let cases = [
        (0, "!56/8\n"),
        (1, "+56/8\n!21/1\n-56/8\n"),
        (2, "+56/8\n+21/1\n!104/8\n"),
    ];
    for (refuse, events) in cases {
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "map::emplace_static_terminates_on_failure",
                "--nocapture",
                "--test-threads=1",
            ])
            .env("COMPAT_STATIC_REFUSE", refuse.to_string())
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        let (_, report) = stderr.split_once("BEGIN\n").unwrap();
        assert_eq!(
            report,
            format!(
                "{events}terminate called after throwing an instance of 'std::bad_alloc'\n  what():  std::bad_alloc\n"
            )
        );
        assert_eq!(output.status.signal(), Some(SIGABRT));
    }
}

#[test]
fn key_types_that_do_not_store_the_hash() {
    const {
        assert!(!<u64 as MapKey>::STORES_HASH);
    }
    const {
        assert!(<PathKey as MapKey>::STORES_HASH);
    }
    const {
        assert!(<Identity as MapKey>::STORES_HASH);
    }
    // The record is the link and the key/value pair only.
    let mut map = UnorderedMap::<Unstored, u32>::new();
    let (result, events) = record(None, || map.emplace(&Unstored(1), 10));
    result.unwrap();
    assert_eq!(trace(&events), ["+24/8", "+104/8"]);
    let mut set = UnorderedMap::<Unstored, ()>::new();
    let (result, events) = record(None, || set.emplace(&Unstored(1), ()));
    result.unwrap();
    assert_eq!(trace(&events), ["+16/8", "+104/8"]);
    let mut map = UnorderedMap::<Unstored, *mut u8>::new();
    let (result, events) = record(None, || map.emplace(&Unstored(1), std::ptr::null_mut()));
    result.unwrap();
    assert_eq!(trace(&events), ["+24/8", "+104/8"]);
}

#[test]
fn unstored_hashes_give_the_same_results_and_order() {
    // The same keys and hashes in a map that stores them and one that does
    // not: the same lookups, growth and chain order.
    let keys: Vec<u64> = (0..70).map(|index| (index * 37) % 101).collect();
    let mut stored = UnorderedMap::<Identity, u32>::new();
    let mut unstored = UnorderedMap::<Unstored, u32>::new();
    let mut stored_owners = Vec::new();
    let mut unstored_owners = Vec::new();
    let mut stored_growth = Vec::new();
    let mut unstored_growth = Vec::new();
    for (number, &key) in keys.iter().enumerate() {
        let identity = Identity {
            hash: paired_hash(key),
            id: key,
        };
        let (result, events) = record(None, || stored.emplace(&identity, key as u32));
        result.unwrap();
        stored_owners.push((events[0].address, key));
        if events.len() > 1 {
            stored_growth.push((number, trace(&events[1..])));
        }
        reset_counts();
        let probe = Unstored(key);
        PROBE.set(&probe as *const _ as usize);
        let (result, events) = record(None, || unstored.emplace(&probe, key as u32));
        result.unwrap();
        assert_eq!(
            PROBE_HASHES.get(),
            1,
            "the probe is hashed once per insertion"
        );
        assert_eq!(events[0].text(), "+24/8");
        unstored_owners.push((events[0].address, key));
        if events.len() > 1 {
            unstored_growth.push((number, trace(&events[1..])));
        }
    }
    assert_eq!(stored_growth, unstored_growth);
    assert_eq!(unstored_growth.len(), 4);
    for value in 0..120u64 {
        let identity = Identity {
            hash: paired_hash(value),
            id: value,
        };
        reset_counts();
        let probe = Unstored(value);
        PROBE.set(&probe as *const _ as usize);
        let found = unstored.find(&probe);
        assert_eq!(PROBE_HASHES.get(), 1, "the probe is hashed once per find");
        assert!(PROBE_FIRST.get());
        assert_eq!(found, stored.find(&identity));
        assert_eq!(found, keys.contains(&value).then_some(value as u32));
    }
    let ((), events) = record(None, move || drop(stored));
    let stored_order = released_keys(&stored_owners, &events, 40);
    let ((), events) = record(None, move || drop(unstored));
    let unstored_order = released_keys(&unstored_owners, &events, 24);
    assert_eq!(stored_order, unstored_order);
    assert_eq!(unstored_order.len(), keys.len());
}

#[test]
fn unstored_runs_compare_every_key() {
    // 13 buckets: hashes 1 and 14 share bucket 1. Values 2 and 3 hash to 1,
    // value 28 to 14. With no stored hash, every entry of the run reaches a
    // key comparison.
    let mut map = UnorderedMap::<Unstored, u32>::new();
    for value in [2, 28] {
        map.emplace(&Unstored(value), value as u32).unwrap();
    }
    // The chain is [28, 2].
    let lookup = |value: u64| {
        reset_counts();
        let probe = Unstored(value);
        PROBE.set(&probe as *const _ as usize);
        let found = map.find(&probe);
        assert!(PROBE_FIRST.get());
        (found, PROBE_HASHES.get(), EQUALS.get())
    };
    assert_eq!(lookup(2), (Some(2), 1, 2));
    assert_eq!(lookup(28), (Some(28), 1, 1));
    assert_eq!(lookup(3), (None, 1, 2));
    assert_eq!(lookup(4), (None, 1, 0));
    // The stored-hash map skips the entry with the other hash.
    let mut map = UnorderedMap::<Identity, u32>::new();
    for value in [2u64, 28] {
        let key = Identity {
            hash: paired_hash(value),
            id: value,
        };
        map.emplace(&key, value as u32).unwrap();
    }
    reset_counts();
    let key = Identity { hash: 1, id: 2 };
    assert_eq!(map.find(&key), Some(2));
    assert_eq!(EQUALS.get(), 1);
}
