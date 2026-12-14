// SPDX-License-Identifier: Apache-2.0
//! Clean-room tests for `sort::sort`, `sort_move::sort`, `string_sort::sort`
//! and `heap::{push_heap, pop_heap}` (spec2 sections 2 and 3).
//!
//! The reference is a literal model of the spec text: slots hold
//! `Option<Item>`, taking an element out leaves `None` (a placeholder), every
//! move must land in a placeholder, and the comparator panics if it ever
//! sees one. Each implementation must produce the model's final arrangement
//! and the model's exact comparison sequence.
use urc_common::compat::byte_string::ByteString;
use urc_common::compat::probe_allocator::ProbeAllocator;
use urc_common::compat::{heap, sort, sort_move, string_sort};

#[path = "../../memory/tests/cleanroom_algo_common/mod.rs"]
pub mod cleanroom_algo_common;
use cleanroom_algo_common::{MIRI, NONE, Recorder, Rng, shapes, watch};

#[global_allocator]
static ALLOCATOR: ProbeAllocator<Recorder> = ProbeAllocator::new();

/// (key, id): the comparator reads only the key; the id tracks identity.
type Item = (u32, u32);

struct Model {
    slots: Vec<Option<Item>>,
    log: Vec<(u32, u32)>,
    key_less: fn(u32, u32) -> bool,
    heap_used: bool,
}

impl Model {
    fn new(items: &[Item], key_less: fn(u32, u32) -> bool) -> Self {
        Self {
            slots: items.iter().copied().map(Some).collect(),
            log: Vec::new(),
            key_less,
            heap_used: false,
        }
    }
    fn get(&self, i: usize) -> Item {
        self.slots[i].expect("the comparator or a move read a placeholder")
    }
    fn take(&mut self, i: usize) -> Item {
        self.slots[i].take().expect("took from a placeholder")
    }
    fn put(&mut self, i: usize, x: Item) {
        assert!(self.slots[i].is_none(), "a move overwrote a live element");
        self.slots[i] = Some(x);
    }
    fn mv(&mut self, to: usize, from: usize) {
        let x = self.take(from);
        self.put(to, x);
    }
    fn exchange(&mut self, i: usize, j: usize) {
        assert!(self.slots[i].is_some() && self.slots[j].is_some());
        self.slots.swap(i, j);
    }
    fn less(&mut self, x: Item, y: Item) -> bool {
        self.log.push((x.1, y.1));
        (self.key_less)(x.0, y.0)
    }
    fn result(&self) -> Vec<Item> {
        self.slots
            .iter()
            .map(|slot| slot.expect("placeholder left behind"))
            .collect()
    }

    // spec2 2.2
    fn sort(&mut self) {
        let n = self.slots.len();
        if n == 0 {
            return;
        }
        let mut log2 = 0;
        while (n >> (log2 + 1)) != 0 {
            log2 += 1;
        }
        self.introsort_loop(0, n, 2 * log2);
        if n <= 16 {
            self.guarded_insertion_sort(0, n);
        } else {
            self.guarded_insertion_sort(0, 16);
            for i in 16..n {
                self.unguarded_insertion(i);
            }
        }
    }
    fn introsort_loop(&mut self, f: usize, mut l: usize, mut budget: usize) {
        while l - f > 16 {
            if budget == 0 {
                self.heap_used = true;
                self.heap_sort(f, l);
                return;
            }
            budget -= 1;
            let m = f + (l - f) / 2;
            let (a, b, c) = (f + 1, m, l - 1);
            let (va, vb, vc) = (self.get(a), self.get(b), self.get(c));
            let chosen = if self.less(va, vb) {
                if self.less(vb, vc) {
                    b
                } else if self.less(va, vc) {
                    c
                } else {
                    a
                }
            } else if self.less(va, vc) {
                a
            } else if self.less(vb, vc) {
                c
            } else {
                b
            };
            self.exchange(chosen, f);
            let mut i = f + 1;
            let mut j = l;
            let cut = loop {
                while {
                    let (x, p) = (self.get(i), self.get(f));
                    self.less(x, p)
                } {
                    i += 1;
                }
                j -= 1;
                while {
                    let (p, x) = (self.get(f), self.get(j));
                    self.less(p, x)
                } {
                    j -= 1;
                }
                if i >= j {
                    break i;
                }
                self.exchange(i, j);
                i += 1;
            };
            self.introsort_loop(cut, l, budget);
            l = cut;
        }
    }
    fn guarded_insertion_sort(&mut self, f: usize, l: usize) {
        for i in f + 1..l {
            let (x, first) = (self.get(i), self.get(f));
            if self.less(x, first) {
                let x = self.take(i);
                let mut k = i;
                while k > f {
                    self.mv(k, k - 1);
                    k -= 1;
                }
                self.put(f, x);
            } else {
                self.unguarded_insertion(i);
            }
        }
    }
    fn unguarded_insertion(&mut self, i: usize) {
        let x = self.take(i);
        let mut k = i;
        loop {
            let before = self.get(k - 1);
            if !self.less(x, before) {
                break;
            }
            self.mv(k, k - 1);
            k -= 1;
        }
        self.put(k, x);
    }

    // spec2 2.3, positions relative to base
    fn sift(&mut self, base: usize, mut h: usize, len: usize, x: Item) {
        let top = h;
        while h < (len - 1) / 2 {
            let mut r = 2 * h + 2;
            let (right, left) = (self.get(base + r), self.get(base + r - 1));
            if self.less(right, left) {
                r -= 1;
            }
            self.mv(base + h, base + r);
            h = r;
        }
        if len.is_multiple_of(2) && h == (len - 2) / 2 {
            self.mv(base + h, base + len - 1);
            h = len - 1;
        }
        self.ascend(base, h, top, x);
    }
    fn ascend(&mut self, base: usize, mut h: usize, top: usize, x: Item) {
        while h > top {
            let parent = (h - 1) / 2;
            let above = self.get(base + parent);
            if !self.less(above, x) {
                break;
            }
            self.mv(base + h, base + parent);
            h = parent;
        }
        self.put(base + h, x);
    }
    fn heap_sort(&mut self, f: usize, l: usize) {
        let len = l - f;
        if len < 2 {
            return;
        }
        let mut p = (len - 2) / 2;
        loop {
            let x = self.take(f + p);
            self.sift(f, p, len, x);
            if p == 0 {
                break;
            }
            p -= 1;
        }
        for e in (1..len).rev() {
            let x = self.take(f + e);
            self.mv(f + e, f);
            self.sift(f, 0, e, x);
        }
    }
    fn push_heap(&mut self) {
        let n = self.slots.len();
        let x = self.take(n - 1);
        self.ascend(0, n - 1, 0, x);
    }
    fn pop_heap(&mut self) {
        let n = self.slots.len();
        if n <= 1 {
            return;
        }
        let x = self.take(n - 1);
        self.mv(n - 1, 0);
        self.sift(0, 0, n - 1, x);
    }
}

fn items(keys: &[u32]) -> Vec<Item> {
    keys.iter()
        .enumerate()
        .map(|(id, &key)| (key, id as u32))
        .collect()
}

fn key_lt(a: u32, b: u32) -> bool {
    a < b
}
fn key_gt(a: u32, b: u32) -> bool {
    a > b
}

/// Runs the model and every implementation on `keys`, checking the final
/// arrangement, the comparison sequence and sortedness. Returns whether the
/// model took the heap fallback.
fn check_all(keys: &[u32], key_less: fn(u32, u32) -> bool) -> bool {
    let input = items(keys);
    let mut model = Model::new(&input, key_less);
    model.sort();
    let expected = model.result();
    for pair in expected.windows(2) {
        assert!(!key_less(pair[1].0, pair[0].0), "model output not sorted");
    }
    let mut ids: Vec<u32> = expected.iter().map(|item| item.1).collect();
    ids.sort_unstable();
    assert!(ids.iter().enumerate().all(|(i, &id)| i as u32 == id));

    // sort::sort over copied values.
    let mut copied = input.clone();
    let mut log = Vec::new();
    sort::sort(&mut copied, |a: Item, b: Item| {
        log.push((a.1, b.1));
        key_less(a.0, b.0)
    });
    assert_eq!(copied, expected, "sort::sort arrangement, keys {keys:?}");
    assert_eq!(log, model.log, "sort::sort comparisons, keys {keys:?}");

    // sort_move::sort over owners whose payload must travel with them.
    let mut owned: Vec<Owner> = input
        .iter()
        .map(|&(key, id)| Owner {
            key,
            id,
            payload: Some(Box::new(id)),
        })
        .collect();
    let mut log = Vec::new();
    sort_move::sort(&mut owned, |a, b| {
        assert!(
            a.id != PLACEHOLDER && b.id != PLACEHOLDER,
            "comparator saw a placeholder"
        );
        log.push((a.id, b.id));
        key_less(a.key, b.key)
    });
    let moved: Vec<Item> = owned.iter().map(|o| (o.key, o.id)).collect();
    assert_eq!(moved, expected, "sort_move::sort arrangement");
    assert_eq!(log, model.log, "sort_move::sort comparisons");
    assert!(owned.iter().all(|o| o.payload.as_deref() == Some(&o.id)));

    // string_sort::sort over byte strings (key, then id, then padding).
    let mut strings: Vec<ByteString> = input.iter().map(|&(key, id)| string_of(key, id)).collect();
    let mut log = Vec::new();
    string_sort::sort(&mut strings, |a, b| {
        let (ka, ia) = parse(a);
        let (kb, ib) = parse(b);
        log.push((ia, ib));
        key_less(ka, kb)
    });
    let sorted: Vec<Item> = strings.iter().map(parse).collect();
    assert_eq!(sorted, expected, "string_sort::sort arrangement");
    assert_eq!(log, model.log, "string_sort::sort comparisons");
    model.heap_used
}

const PLACEHOLDER: u32 = u32::MAX;

#[derive(Debug)]
struct Owner {
    key: u32,
    id: u32,
    payload: Option<Box<u32>>,
}

impl Default for Owner {
    fn default() -> Self {
        Owner {
            key: 0,
            id: PLACEHOLDER,
            payload: None,
        }
    }
}

/// Strings for odd ids are long enough to live on the heap.
fn string_of(key: u32, id: u32) -> ByteString {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&key.to_be_bytes());
    bytes.extend_from_slice(&id.to_be_bytes());
    if id % 2 == 1 {
        bytes.extend_from_slice(b"-padding-to-the-heap");
    }
    ByteString::from_bytes(&bytes).unwrap()
}

fn parse(s: &ByteString) -> Item {
    let b = s.as_bytes();
    (
        u32::from_be_bytes(b[0..4].try_into().unwrap()),
        u32::from_be_bytes(b[4..8].try_into().unwrap()),
    )
}

#[test]
fn every_length_to_40_matches_the_model() {
    let mut rng = Rng::new(1);
    for n in 0..=40 {
        for _round in 0..if MIRI { 1 } else { 20 } {
            for keys in shapes(n, &mut rng) {
                check_all(&keys, key_lt);
                if !MIRI {
                    check_all(&keys, key_gt);
                }
            }
        }
    }
}

#[test]
fn larger_inputs_match_the_model() {
    let mut rng = Rng::new(2);
    let lengths: &[usize] = if MIRI {
        &[41, 100, 257]
    } else {
        &[
            41, 47, 63, 64, 65, 100, 127, 128, 129, 200, 257, 500, 1000, 1023, 4096,
        ]
    };
    for &n in lengths {
        for _round in 0..if MIRI { 1 } else { 3 } {
            for keys in shapes(n, &mut rng) {
                check_all(&keys, key_lt);
            }
        }
    }
}

/// McIlroy's adversary: keys are fixed lazily so that the sort keeps
/// partitioning badly; replaying the frozen keys forces the same path, which
/// exhausts the depth budget.
fn adversary_keys(n: usize) -> Vec<u32> {
    use std::cell::{Cell, RefCell};
    let gas = n as u32;
    let values = RefCell::new(vec![gas; n]);
    let solid = Cell::new(0u32);
    let candidate = Cell::new(u32::MAX);
    let mut ids: Vec<u32> = (0..n as u32).collect();
    sort::sort(&mut ids, |x, y| {
        let mut values = values.borrow_mut();
        let (xu, yu) = (x as usize, y as usize);
        if values[xu] == gas && values[yu] == gas {
            let frozen = if x == candidate.get() { xu } else { yu };
            values[frozen] = solid.get();
            solid.set(solid.get() + 1);
        }
        if values[xu] == gas {
            candidate.set(x);
        } else if values[yu] == gas {
            candidate.set(y);
        }
        values[xu] < values[yu]
    });
    values.into_inner()
}

#[test]
fn adversarial_inputs_take_the_heap_fallback_and_match_the_model() {
    let lengths: &[usize] = if MIRI {
        &[17, 100, 300]
    } else {
        &[17, 40, 100, 300, 1000, 3000]
    };
    for &n in lengths {
        let keys = adversary_keys(n);
        let heap_used = check_all(&keys, key_lt);
        if n >= 100 {
            assert!(
                heap_used,
                "the adversary input of {n} did not exhaust the budget"
            );
        }
    }
}

#[test]
fn sorts_make_no_requests_and_strings_keep_their_storage() {
    let mut rng = Rng::new(3);
    let lengths: &[usize] = if MIRI {
        &[0, 1, 17, 100]
    } else {
        &[0, 1, 5, 16, 17, 100, 1000]
    };
    for &n in lengths {
        let keys: Vec<u32> = (0..n).map(|_| rng.below(10) as u32).collect();
        let input = items(&keys);

        let mut copied = input.clone();
        let ((), events) = watch(NONE, || sort::sort(&mut copied, |a, b| a.0 < b.0));
        assert!(events.is_empty(), "sort::sort made requests: {events:?}");

        let mut owned: Vec<Owner> = input
            .iter()
            .map(|&(key, id)| Owner {
                key,
                id,
                payload: Some(Box::new(id)),
            })
            .collect();
        let ((), events) = watch(NONE, || sort_move::sort(&mut owned, |a, b| a.key < b.key));
        assert!(
            events.is_empty(),
            "sort_move::sort made requests: {events:?}"
        );

        let mut strings: Vec<ByteString> =
            input.iter().map(|&(key, id)| string_of(key, id)).collect();
        let before: Vec<(u32, usize, *const u8)> = strings
            .iter()
            .map(|s| (parse(s).1, s.capacity(), s.storage_pointer()))
            .collect();
        let ((), events) = watch(NONE, || {
            string_sort::sort(&mut strings, |a, b| a.as_bytes()[..4] < b.as_bytes()[..4])
        });
        assert!(
            events.is_empty(),
            "string_sort::sort made requests: {events:?}"
        );
        for s in &strings {
            let id = parse(s).1;
            let (_, capacity, pointer) = before[id as usize];
            assert_eq!(s.capacity(), capacity, "capacity travels with its content");
            if id % 2 == 1 {
                assert_eq!(
                    s.storage_pointer(),
                    pointer,
                    "a heap buffer travels with its content"
                );
            }
        }
    }
}

#[test]
fn lexicographic_chain_comparator_matches_the_model() {
    // Keys packed as (major << 8 | minor); the comparator is a `<`/`!=`
    // chain, a strict weak ordering equivalent to comparing (major, minor).
    fn chain(a: u32, b: u32) -> bool {
        if (a >> 8) != (b >> 8) {
            return (a >> 8) < (b >> 8);
        }
        (a & 0xff) < (b & 0xff)
    }
    let mut rng = Rng::new(4);
    for n in [0, 3, 16, 17, 33, 90, 400] {
        for _round in 0..if MIRI { 2 } else { 10 } {
            let keys: Vec<u32> = (0..n)
                .map(|_| ((rng.below(3) as u32) << 8) | rng.below(3) as u32)
                .collect();
            check_all(&keys, chain);
        }
    }
}

#[test]
fn heap_operations_match_the_model() {
    let mut rng = Rng::new(5);
    for round in 0..if MIRI { 20 } else { 300 } {
        let range = [1, 2, 3, 10, 1000][round % 5];
        let mut model = Model::new(&[], key_gt);
        let mut real: Vec<Item> = Vec::new();
        let mut next_id = 0;
        let mut popped_model = Vec::new();
        let mut popped_real = Vec::new();
        for _step in 0..200 {
            if rng.below(3) != 0 || real.is_empty() {
                let item = (rng.below(range) as u32, next_id);
                next_id += 1;
                model.slots.push(Some(item));
                model.push_heap();
                real.push(item);
                let mut log = Vec::new();
                heap::push_heap(&mut real, |a: Item, b: Item| {
                    log.push((a.1, b.1));
                    a.0 > b.0
                });
                assert_eq!(log, model.log);
            } else {
                model.pop_heap();
                popped_model.push(model.slots.pop().unwrap().unwrap());
                let mut log = Vec::new();
                heap::pop_heap(&mut real, |a: Item, b: Item| {
                    log.push((a.1, b.1));
                    a.0 > b.0
                });
                assert_eq!(log, model.log);
                popped_real.push(real.pop().unwrap());
            }
            model.log.clear();
            assert_eq!(real, model.result());
            // Heap order under `a > b`: no parent key exceeds a child's.
            for child in 1..real.len() {
                assert!(real[(child - 1) / 2].0 <= real[child].0);
            }
        }
        // Ties come out in the order the right-child tie rule gives, which
        // the model fixes.
        assert_eq!(popped_real, popped_model);
    }
}

#[test]
fn heap_tie_rule_takes_the_right_child() {
    // Three equal keys: popping moves the root out; the hole's two children
    // tie, so the right child (position 2) moves up.
    let mut v: Vec<Item> = vec![(5, 0), (5, 1), (5, 2), (5, 3)];
    heap::pop_heap(&mut v, |a, b| a.0 > b.0);
    // x = (5,3) held; root to the end; hole 0 in length 3 has two children
    // (1 and 2), less(v[2], v[1]) is false, so v[2] moves up; the hole at 2
    // is a leaf; the ascent stops at once (equal keys).
    assert_eq!(v, vec![(5, 2), (5, 1), (5, 3), (5, 0)]);
}

#[test]
fn short_heaps_pop_as_no_ops() {
    let mut empty: Vec<Item> = Vec::new();
    heap::pop_heap(&mut empty, |a, b| a.0 > b.0);
    let mut one = vec![(1, 0)];
    heap::pop_heap(&mut one, |_, _| panic!("no comparison for one element"));
    assert_eq!(one, vec![(1, 0)]);
}

#[test]
#[should_panic]
fn push_heap_on_an_empty_slice_panics() {
    let mut empty: Vec<Item> = Vec::new();
    heap::push_heap(&mut empty, |a, b| a.0 > b.0);
}
