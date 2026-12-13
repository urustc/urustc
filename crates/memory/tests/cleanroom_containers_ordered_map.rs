// SPDX-License-Identifier: Apache-2.0
//! Clean-room tests for `compat::ordered_map` (spec2 section 8): tree shape
//! against a textbook reference, comparison sequences, node request timing,
//! copy order and copy failure cleanup, cursors, erasure, and destruction
//! order.

mod cleanroom_containers_trace;

use cleanroom_containers_trace::{
    Allocator, Event, Fail, Mark, Rel, Req, Rng, mark, trace, trace_failing,
};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::hint::black_box;
use urc_memory::BadAlloc;
use urc_memory::ordered_map::{MapCursor, OrderedMap};

#[global_allocator]
static ALLOCATOR: Allocator = Allocator::new();

// ---------------------------------------------------------------------------
// Reference: Cormen et al., 3rd ed., RB-INSERT / RB-DELETE with a sentinel.

const NIL: usize = 0;

#[derive(Clone, Copy)]
struct RefNode {
    key: u32,
    red: bool,
    p: usize,
    l: usize,
    r: usize,
}

struct Reference {
    n: Vec<RefNode>,
    root: usize,
}

impl Reference {
    fn new() -> Self {
        let nil = RefNode {
            key: 0,
            red: false,
            p: NIL,
            l: NIL,
            r: NIL,
        };
        Self {
            n: vec![nil],
            root: NIL,
        }
    }

    fn left_rotate(&mut self, x: usize) {
        let y = self.n[x].r;
        self.n[x].r = self.n[y].l;
        if self.n[y].l != NIL {
            let yl = self.n[y].l;
            self.n[yl].p = x;
        }
        self.n[y].p = self.n[x].p;
        let xp = self.n[x].p;
        if xp == NIL {
            self.root = y;
        } else if x == self.n[xp].l {
            self.n[xp].l = y;
        } else {
            self.n[xp].r = y;
        }
        self.n[y].l = x;
        self.n[x].p = y;
    }

    fn right_rotate(&mut self, x: usize) {
        let y = self.n[x].l;
        self.n[x].l = self.n[y].r;
        if self.n[y].r != NIL {
            let yr = self.n[y].r;
            self.n[yr].p = x;
        }
        self.n[y].p = self.n[x].p;
        let xp = self.n[x].p;
        if xp == NIL {
            self.root = y;
        } else if x == self.n[xp].r {
            self.n[xp].r = y;
        } else {
            self.n[xp].l = y;
        }
        self.n[y].r = x;
        self.n[x].p = y;
    }

    fn find(&self, key: u32) -> usize {
        let mut x = self.root;
        while x != NIL && self.n[x].key != key {
            x = if key < self.n[x].key {
                self.n[x].l
            } else {
                self.n[x].r
            };
        }
        x
    }

    fn insert(&mut self, key: u32) -> bool {
        if self.find(key) != NIL {
            return false;
        }
        let z = self.n.len();
        self.n.push(RefNode {
            key,
            red: true,
            p: NIL,
            l: NIL,
            r: NIL,
        });
        let (mut y, mut x) = (NIL, self.root);
        while x != NIL {
            y = x;
            x = if key < self.n[x].key {
                self.n[x].l
            } else {
                self.n[x].r
            };
        }
        self.n[z].p = y;
        if y == NIL {
            self.root = z;
        } else if key < self.n[y].key {
            self.n[y].l = z;
        } else {
            self.n[y].r = z;
        }
        let mut z = z;
        while self.n[self.n[z].p].red {
            let zp = self.n[z].p;
            let zpp = self.n[zp].p;
            if zp == self.n[zpp].l {
                let y = self.n[zpp].r;
                if self.n[y].red {
                    self.n[zp].red = false;
                    self.n[y].red = false;
                    self.n[zpp].red = true;
                    z = zpp;
                } else {
                    if z == self.n[zp].r {
                        z = zp;
                        self.left_rotate(z);
                    }
                    let zp = self.n[z].p;
                    let zpp = self.n[zp].p;
                    self.n[zp].red = false;
                    self.n[zpp].red = true;
                    self.right_rotate(zpp);
                }
            } else {
                let y = self.n[zpp].l;
                if self.n[y].red {
                    self.n[zp].red = false;
                    self.n[y].red = false;
                    self.n[zpp].red = true;
                    z = zpp;
                } else {
                    if z == self.n[zp].l {
                        z = zp;
                        self.right_rotate(z);
                    }
                    let zp = self.n[z].p;
                    let zpp = self.n[zp].p;
                    self.n[zp].red = false;
                    self.n[zpp].red = true;
                    self.left_rotate(zpp);
                }
            }
        }
        let root = self.root;
        self.n[root].red = false;
        true
    }

    fn transplant(&mut self, u: usize, v: usize) {
        let up = self.n[u].p;
        if up == NIL {
            self.root = v;
        } else if u == self.n[up].l {
            self.n[up].l = v;
        } else {
            self.n[up].r = v;
        }
        self.n[v].p = up;
    }

    fn delete(&mut self, key: u32) -> bool {
        let z = self.find(key);
        if z == NIL {
            return false;
        }
        let mut y = z;
        let mut y_red = self.n[y].red;
        let x;
        if self.n[z].l == NIL {
            x = self.n[z].r;
            self.transplant(z, x);
        } else if self.n[z].r == NIL {
            x = self.n[z].l;
            self.transplant(z, x);
        } else {
            y = self.n[z].r;
            while self.n[y].l != NIL {
                y = self.n[y].l;
            }
            y_red = self.n[y].red;
            x = self.n[y].r;
            if self.n[y].p == z {
                self.n[x].p = y;
            } else {
                self.transplant(y, x);
                self.n[y].r = self.n[z].r;
                let yr = self.n[y].r;
                self.n[yr].p = y;
            }
            self.transplant(z, y);
            self.n[y].l = self.n[z].l;
            let yl = self.n[y].l;
            self.n[yl].p = y;
            self.n[y].red = self.n[z].red;
        }
        if !y_red {
            self.delete_fixup(x);
        }
        true
    }

    fn delete_fixup(&mut self, mut x: usize) {
        while x != self.root && !self.n[x].red {
            let xp = self.n[x].p;
            if x == self.n[xp].l {
                let mut w = self.n[xp].r;
                if self.n[w].red {
                    self.n[w].red = false;
                    self.n[xp].red = true;
                    self.left_rotate(xp);
                    w = self.n[self.n[x].p].r;
                }
                let (wl, wr) = (self.n[w].l, self.n[w].r);
                if !self.n[wl].red && !self.n[wr].red {
                    self.n[w].red = true;
                    x = self.n[x].p;
                } else {
                    if !self.n[wr].red {
                        self.n[wl].red = false;
                        self.n[w].red = true;
                        self.right_rotate(w);
                        w = self.n[self.n[x].p].r;
                    }
                    let xp = self.n[x].p;
                    self.n[w].red = self.n[xp].red;
                    self.n[xp].red = false;
                    let wr = self.n[w].r;
                    self.n[wr].red = false;
                    self.left_rotate(xp);
                    x = self.root;
                }
            } else {
                let mut w = self.n[xp].l;
                if self.n[w].red {
                    self.n[w].red = false;
                    self.n[xp].red = true;
                    self.right_rotate(xp);
                    w = self.n[self.n[x].p].l;
                }
                let (wl, wr) = (self.n[w].l, self.n[w].r);
                if !self.n[wr].red && !self.n[wl].red {
                    self.n[w].red = true;
                    x = self.n[x].p;
                } else {
                    if !self.n[wl].red {
                        self.n[wr].red = false;
                        self.n[w].red = true;
                        self.left_rotate(w);
                        w = self.n[self.n[x].p].l;
                    }
                    let xp = self.n[x].p;
                    self.n[w].red = self.n[xp].red;
                    self.n[xp].red = false;
                    let wl = self.n[w].l;
                    self.n[wl].red = false;
                    self.right_rotate(xp);
                    x = self.root;
                }
            }
        }
        self.n[x].red = false;
    }

    /// Keys in the order "node, right subtree, left subtree".
    fn copy_order(&self) -> Vec<u32> {
        fn walk(reference: &Reference, node: usize, out: &mut Vec<u32>) {
            if node != NIL {
                out.push(reference.n[node].key);
                walk(reference, reference.n[node].r, out);
                walk(reference, reference.n[node].l, out);
            }
        }
        let mut out = Vec::new();
        walk(self, self.root, &mut out);
        out
    }

    fn max(&self) -> Option<u32> {
        let mut x = self.root;
        if x == NIL {
            return None;
        }
        while self.n[x].r != NIL {
            x = self.n[x].r;
        }
        Some(self.n[x].key)
    }
}

fn copy_order<V: Copy>(map: &OrderedMap<u32, V>) -> Vec<u32> {
    let order = RefCell::new(Vec::new());
    let copy = map
        .copy_with(|key, value| {
            order.borrow_mut().push(*key);
            Ok::<_, BadAlloc>((*key, *value))
        })
        .unwrap();
    // The copy has the same shape: copying it again visits the same order.
    let again = RefCell::new(Vec::new());
    copy.copy_with(|key, value| {
        again.borrow_mut().push(*key);
        Ok::<_, BadAlloc>((*key, *value))
    })
    .unwrap();
    assert_eq!(*order.borrow(), *again.borrow());
    assert_eq!(copy.len(), map.len());
    order.into_inner()
}

fn entries<V: Copy>(map: &OrderedMap<u32, V>) -> Vec<(u32, V)> {
    let mut out = Vec::new();
    map.try_for_each_entry(|key, value| {
        out.push((*key, *value));
        Ok::<(), ()>(())
    })
    .unwrap();
    out
}

// ---------------------------------------------------------------------------

#[test]
fn random_insertions_and_erasures_keep_the_textbook_shape() {
    let mut rng = Rng(0xDEAD_BEEF_CAFE_F00D);
    let rounds = if cfg!(miri) { 300 } else { 4000 };
    let mut map: OrderedMap<u32, u64> = OrderedMap::new();
    let mut reference = Reference::new();
    let mut model: BTreeMap<u32, u64> = BTreeMap::new();
    let mut addresses: BTreeMap<u32, *const u64> = BTreeMap::new();
    for round in 0..rounds {
        let key = rng.below(160) as u32;
        let value = rng.next();
        let present = model.contains_key(&key);
        let operation = rng.below(16);
        match operation {
            0..=10 => {
                let inserted = match operation {
                    0 => {
                        *map.subscript_default(key).unwrap() = value;
                        true
                    }
                    1 => map.emplace_with(key, || Ok::<_, BadAlloc>(value)).unwrap(),
                    2 => {
                        map.insert(key, value, false).unwrap();
                        true
                    }
                    3 => {
                        map.insert_end_with(key, || Ok::<_, BadAlloc>(value))
                            .unwrap();
                        true
                    }
                    4 => {
                        map.insert_unique_copy(&key, || Ok::<_, BadAlloc>(key))
                            .unwrap();
                        true
                    }
                    5 => map
                        .insert_set_copy(&key, || Ok::<_, BadAlloc>(key), rng.below(2) == 0)
                        .unwrap(),
                    6 => {
                        map.emplace_owned(key, value).unwrap();
                        true
                    }
                    7 => {
                        map.insert_unique_owned(key, value).unwrap();
                        true
                    }
                    8 => {
                        let cursor = map.emplace_cursor(key, value).unwrap();
                        {
                            // SAFETY: emplace_cursor has just returned cursor and the
                            // map has not changed since, so it names a live entry.
                            let hoisted = unsafe { map.cursor_entry(cursor) };
                            assert_eq!(hoisted.unwrap().0, key)
                        };
                        true
                    }
                    9 => map
                        .emplace_copy(&key, || Ok::<_, BadAlloc>((key, value)))
                        .unwrap(),
                    _ => {
                        let (stored, inserted) = map
                            .emplace_copy_entry(&key, || Ok::<_, BadAlloc>((key, value)))
                            .unwrap();
                        if inserted {
                            assert_eq!(*stored, value);
                        }
                        inserted
                    }
                };
                // Several insertion paths do not report the outcome.
                if matches!(operation, 1 | 5 | 9 | 10) {
                    assert_eq!(inserted, !present);
                }
                if !present {
                    // subscript_default leaves V::default() before assignment
                    // and insert_unique_copy / insert_set_copy store it.
                    let stored = if matches!(operation, 4 | 5) { 0 } else { value };
                    model.insert(key, stored);
                    assert!(reference.insert(key));
                    addresses.insert(key, map.find_ref(&key).unwrap() as *const u64);
                } else if operation == 0 {
                    model.insert(key, value);
                }
            }
            11 => {
                map.erase_key(&key);
                assert_eq!(reference.delete(key), present);
                model.remove(&key);
                addresses.remove(&key);
            }
            12 => {
                let cursor = map.find_cursor(&key);
                assert_eq!(cursor.is_end(), !present);
                if present {
                    let expected_next = model.range(key + 1..).next().map(|(k, _)| *k);
                    // SAFETY: the cursor names a live entry; no reference into
                    // it is used afterwards.
                    let next = unsafe { map.erase_cursor(cursor) };
                    // SAFETY: next is end or a live entry.
                    let next = unsafe { map.cursor_entry(next) }.map(|e| e.0);
                    assert_eq!(next, expected_next);
                    assert!(reference.delete(key));
                    model.remove(&key);
                    addresses.remove(&key);
                }
            }
            13 => {
                let first = map.pop_first_key();
                assert_eq!(first, model.keys().next().copied());
                if let Some(first) = first {
                    assert!(reference.delete(first));
                    model.remove(&first);
                    addresses.remove(&first);
                }
            }
            14 => {
                if let Some(stored) = map.find_mut(&key) {
                    *stored = value;
                    model.insert(key, value);
                } else {
                    assert!(!present);
                }
            }
            _ => {
                map.for_each_value_mut(|stored| *stored = stored.wrapping_add(1));
                for stored in model.values_mut() {
                    *stored = stored.wrapping_add(1);
                }
            }
        }
        assert_eq!(map.len(), model.len());
        assert_eq!(map.is_empty(), model.is_empty());
        assert_eq!(copy_order(&map), reference.copy_order(), "round {round}");
        if round % 16 == 0 {
            assert_eq!(
                entries(&map),
                model.iter().map(|(k, v)| (*k, *v)).collect::<Vec<_>>()
            );
            for (key, address) in &addresses {
                assert_eq!(map.find_ref(key).unwrap() as *const u64, *address);
            }
            {
                // SAFETY: end is a valid cursor of this map.
                let hoisted =
                    unsafe { map.cursor_entry(map.previous_cursor(map.find_cursor(&u32::MAX))) };
                assert_eq!(hoisted.map(|entry| entry.0), reference.max())
            };
        }
    }
}

// ---------------------------------------------------------------------------
// Comparison sequences (spec2 8.2).

thread_local! {
    static COMPARISONS: RefCell<Vec<(u32, u32)>> = const { RefCell::new(Vec::new()) };
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct C(u32);

impl PartialOrd for C {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for C {
    fn cmp(&self, other: &Self) -> Ordering {
        COMPARISONS.with(|log| log.borrow_mut().push((self.0, other.0)));
        self.0.cmp(&other.0)
    }
}

fn compared(body: impl FnOnce()) -> Vec<(u32, u32)> {
    COMPARISONS.with(|log| log.borrow_mut().clear());
    body();
    COMPARISONS.with(|log| std::mem::take(&mut *log.borrow_mut()))
}

/// 4(2(1, 3), 6(5, 7)).
fn seven() -> OrderedMap<C, u32> {
    let mut map = OrderedMap::new();
    for key in [4, 2, 6, 1, 3, 5, 7] {
        map.insert(C(key), key * 10, false).unwrap();
    }
    map
}

#[test]
fn searches_make_the_specified_comparisons() {
    let map = seven();
    // Lower bound: node < query per level, then query < bound.
    assert_eq!(
        compared(|| assert_eq!(map.find(&C(5)), Some(50))),
        [(4, 5), (6, 5), (5, 5), (5, 5)]
    );
    assert_eq!(
        compared(|| assert_eq!(map.find_ref(&C(8)), None)),
        [(4, 8), (6, 8), (7, 8)]
    );
    assert_eq!(
        compared(|| assert_eq!(map.lower_bound_key(&C(0)), Some(C(1)))),
        [(4, 0), (2, 0), (1, 0)]
    );
    // Upper bound: query < node per level.
    let mut upper = None;
    let log = compared(|| upper = Some(map.upper_bound_cursor(&C(3))));
    assert_eq!(log, [(3, 4), (3, 2), (3, 3)]);
    {
        // SAFETY: the cursor is a live entry of this map.
        let hoisted = unsafe { map.cursor_entry(upper.unwrap()) };
        assert_eq!(hoisted.unwrap().0, C(4))
    };

    let mut map = map;
    // Insertion descent stops at the equal key.
    assert_eq!(
        compared(|| assert!(!map.emplace_with(C(5), || Ok::<_, BadAlloc>(0)).unwrap())),
        [(5, 4), (4, 5), (5, 6), (5, 5), (5, 5)]
    );
    // Unique descent: query < node per level, then candidate < query.
    assert_eq!(
        compared(|| map
            .insert_unique_copy(&C(5), || Ok::<_, BadAlloc>(C(5)))
            .unwrap()),
        [(5, 4), (5, 6), (5, 5), (5, 5)]
    );
    assert_eq!(
        compared(|| assert!(
            !map.insert_set_copy(&C(1), || Ok::<_, BadAlloc>(C(1)), false)
                .unwrap()
        )),
        [(1, 4), (1, 2), (1, 1), (1, 1)]
    );
    // Descending only left: no candidate, no final comparison.
    assert_eq!(
        compared(|| assert!(
            map.insert_set_copy(&C(0), || Ok::<_, BadAlloc>(C(0)), false)
                .unwrap()
        )),
        [(0, 4), (0, 2), (0, 1)]
    );
    // End hint: one comparison with the maximum.
    assert_eq!(
        compared(|| map.insert_end_with(C(8), || Ok::<_, BadAlloc>(80)).unwrap()),
        [(7, 8)]
    );
    // End hint miss: then the insertion descent (here to a vacant link).
    assert_eq!(
        compared(|| map.insert_end_with(C(9), || Ok::<_, BadAlloc>(90)).unwrap()),
        [(8, 9)]
    );
    let log = compared(|| map.insert_end_with(C(3), || Ok::<_, BadAlloc>(0)).unwrap());
    assert_eq!(log[0], (9, 3));
    assert_eq!(*log.last().unwrap(), (3, 3));
    // find_ref_by: order(stored) per level, then order(bound).
    let seen = RefCell::new(Vec::new());
    let found = map.find_ref_by(|stored| {
        seen.borrow_mut().push(stored.0);
        stored.0.cmp(&6)
    });
    assert_eq!(found, Some(&60));
    let path = seen.into_inner();
    assert_eq!(*path.last().unwrap(), 6);
    assert_eq!(map.find_ref_by(|stored| stored.0.cmp(&100)), None);
    assert_eq!(map.find_ref_by(|stored| (stored.0 * 2).cmp(&9)), None);
}

// ---------------------------------------------------------------------------
// Request timing (spec2 8.3).

/// A value that marks its construction and destruction.
struct Noted(u64);

impl Noted {
    fn new(id: u64) -> Self {
        mark(id);
        Noted(id)
    }
}

impl Drop for Noted {
    fn drop(&mut self) {
        mark(1000 + self.0);
    }
}

#[test]
fn node_first_operations_request_before_searching() {
    let mut map: OrderedMap<u64, u64> = OrderedMap::new();
    let (inserted, events) = trace(|| map.emplace_with(7, || Ok::<_, BadAlloc>(70)).unwrap());
    assert!(inserted);
    assert_eq!(events, [Req(48, 8)]);
    let (inserted, events) = trace(|| map.emplace_with(7, || Ok::<_, BadAlloc>(71)).unwrap());
    assert!(!inserted);
    assert_eq!(events, [Req(48, 8), Rel(48, 8)]);
    assert_eq!(map.find(&7), Some(70));
    let (_, events) = trace(|| map.insert(7, 72, false).unwrap());
    assert_eq!(events, [Req(48, 8), Rel(48, 8)]);
    let (_, events) = trace(|| map.emplace_owned(7, 73).unwrap());
    assert_eq!(events, [Req(48, 8), Rel(48, 8)]);
    let (cursor, events) = trace(|| map.emplace_cursor(7, 74).unwrap());
    assert_eq!(events, [Req(48, 8), Rel(48, 8)]);
    {
        // SAFETY: emplace_cursor has just returned cursor and the map has not
        // changed since, so it names a live entry of map.
        let hoisted = unsafe { map.cursor_entry(cursor) };
        assert_eq!(hoisted, Some((7, &70)))
    };
    let ((value, inserted), events) = trace(|| {
        let (value, inserted) = map.emplace_owned_entry(7, 75).unwrap();
        (*value, inserted)
    });
    assert_eq!(
        (value, inserted, events),
        (70, false, vec![Req(48, 8), Rel(48, 8)])
    );
    let (inserted, events) = trace(|| map.emplace_copy(&7, || Ok::<_, BadAlloc>((7, 76))).unwrap());
    assert!(!inserted);
    assert_eq!(events, [Req(48, 8), Rel(48, 8)]);
    assert_eq!(map.find(&7), Some(70));
}

#[test]
fn search_first_operations_request_only_on_a_miss() {
    let mut map: OrderedMap<u64, u64> = OrderedMap::new();
    let (_, events) = trace(|| *map.subscript_default(3).unwrap() = 30);
    assert_eq!(events, [Req(48, 8)]);
    let (_, events) = trace(|| *map.subscript_default(3).unwrap() += 1);
    assert_eq!(events, []);
    assert_eq!(map.find(&3), Some(31));
    let mut called = false;
    let (_, events) = trace(|| {
        map.insert_end_with(3, || {
            called = true;
            Ok::<_, BadAlloc>(0)
        })
        .unwrap()
    });
    assert_eq!(events, []);
    assert!(!called);
    let (_, events) = trace(|| map.insert_end_with(9, || Ok::<_, BadAlloc>(90)).unwrap());
    assert_eq!(events, [Req(48, 8)]);
    let (_, events) = trace(|| map.insert_unique_copy(&3, || Ok::<_, BadAlloc>(3)).unwrap());
    assert_eq!(events, []);
    let (_, events) = trace(|| map.insert_unique_owned(3, 0).unwrap());
    assert_eq!(events, []);
    let (inserted, events) = trace(|| {
        map.insert_set_copy(&5, || Ok::<_, BadAlloc>(5), false)
            .unwrap()
    });
    assert!(inserted);
    assert_eq!(events, [Req(48, 8)]);
    let (inserted, events) = trace(|| {
        map.insert_set_copy(&9, || Ok::<_, BadAlloc>(9), true)
            .unwrap()
    });
    assert!(!inserted);
    assert_eq!(events, []);
    let (_, events) = trace(|| map.insert(3, 33, true).unwrap());
    assert_eq!(events, []);
    assert_eq!(map.find(&3), Some(33));
    let (_, events) = trace(|| map.insert(4, 44, true).unwrap());
    assert_eq!(events, [Req(48, 8)]);
    let (value, events) = trace(|| *map.subscript_copy(&4, || Ok::<_, BadAlloc>(4)).unwrap());
    assert_eq!((value, events), (44, vec![]));
    assert_eq!(entries_u64(&map), [(3, 33), (4, 44), (5, 0), (9, 90)]);
}

fn entries_u64(map: &OrderedMap<u64, u64>) -> Vec<(u64, u64)> {
    let mut out = Vec::new();
    map.try_for_each_entry(|key, value| {
        out.push((*key, *value));
        Ok::<(), ()>(())
    })
    .unwrap();
    out
}

#[test]
fn overwriting_builds_the_new_value_before_dropping_the_old() {
    let mut map: OrderedMap<u64, Noted> = OrderedMap::new();
    map.insert_with(1, || Ok::<_, BadAlloc>(Noted::new(1)), false)
        .unwrap();
    let (_, events) = trace(|| {
        map.insert_with(1, || Ok::<_, BadAlloc>(Noted::new(2)), true)
            .unwrap()
    });
    assert_eq!(events, [Mark(2), Mark(1001)]);
    assert_eq!(map.find_ref(&1).unwrap().0, 2);
    // Without overwrite the node is built first, then dropped with its value.
    let (_, events) = trace(|| {
        map.insert_with(1, || Ok::<_, BadAlloc>(Noted::new(3)), false)
            .unwrap()
    });
    assert_eq!(events, [Req(48, 8), Mark(3), Mark(1003), Rel(48, 8)]);
    let (_, events) = trace(|| drop(map));
    assert_eq!(events, [Mark(1002), Rel(48, 8)]);
}

#[test]
fn failures_release_the_node_and_leave_the_map_unchanged() {
    let mut map: OrderedMap<u64, u64> = OrderedMap::new();
    map.insert(1, 10, false).unwrap();
    let mut called = false;
    let (result, events) = trace_failing(0, || {
        map.emplace_with(2, || {
            called = true;
            Ok::<_, BadAlloc>(20)
        })
    });
    assert_eq!(result, Err(BadAlloc));
    assert!(!called);
    assert_eq!(events, [Fail(48, 8)]);
    // A constructor that fails at run time: the node is requested first and
    // released after the failure.
    let (result, events) = trace(|| map.emplace_with(2, || black_box(Err::<u64, _>(BadAlloc))));
    assert_eq!(result, Err(BadAlloc));
    assert_eq!(events, [Req(48, 8), Rel(48, 8)]);
    let (result, events) = trace(|| {
        map.subscript_copy(&2, || black_box(Err::<u64, _>(BadAlloc)))
            .map(|_| ())
    });
    assert_eq!(result, Err(BadAlloc));
    assert_eq!(events, [Req(48, 8), Rel(48, 8)]);
    // A constructor the optimizer can see always fails: with nothing
    // observable between them, the request and its release may be removed
    // together (Rust allows this for the global allocator), so either
    // sequence is correct.
    let (result, events) = trace(|| map.emplace_with(2, || Err::<u64, _>(BadAlloc)));
    assert_eq!(result, Err(BadAlloc));
    assert!(
        events.is_empty() || events == [Req(48, 8), Rel(48, 8)],
        "{events:?}"
    );
    let (result, events) = trace(|| {
        map.subscript_copy(&2, || Err::<u64, _>(BadAlloc))
            .map(|_| ())
    });
    assert_eq!(result, Err(BadAlloc));
    assert!(
        events.is_empty() || events == [Req(48, 8), Rel(48, 8)],
        "{events:?}"
    );
    let (result, events) = trace_failing(0, || map.subscript_default(2).map(|_| ()));
    assert_eq!(result, Err(BadAlloc));
    assert_eq!(events, [Fail(48, 8)]);
    let (result, events) = trace_failing(0, || map.insert_unique_owned(2, 20));
    assert_eq!(result, Err(BadAlloc));
    assert_eq!(events, [Fail(48, 8)]);
    assert_eq!(entries_u64(&map), [(1, 10)]);
}

/// A key whose copy can fail: it requests exactly its length.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Key(Vec<u8>);

impl Key {
    fn new(id: u8) -> Self {
        Key(vec![id; 20 + id as usize])
    }
    fn copy(&self) -> Result<Self, BadAlloc> {
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(self.0.len())
            .map_err(|_| BadAlloc)?;
        bytes.extend_from_slice(&self.0);
        Ok(Key(bytes))
    }
    fn size(id: u32) -> usize {
        20 + id as usize
    }
}

const KEY_NODE: usize = 64;

/// The nine-key map and its reference shape.
fn nine() -> (OrderedMap<Key, u32>, Reference) {
    let mut map = OrderedMap::new();
    let mut reference = Reference::new();
    for id in [5u8, 3, 8, 1, 4, 7, 9, 2, 6] {
        assert!(
            map.emplace_owned_entry(Key::new(id), u32::from(id))
                .unwrap()
                .1
        );
        assert!(reference.insert(u32::from(id)));
    }
    (map, reference)
}

#[test]
fn copy_requests_node_then_key_in_node_right_left_order() {
    let (map, reference) = nine();
    let (copy, events) = trace(|| {
        map.copy_with(|key, value| Ok::<_, BadAlloc>((key.copy()?, *value)))
            .unwrap()
    });
    let mut expected = Vec::new();
    for id in reference.copy_order() {
        expected.push(Req(KEY_NODE, 8));
        expected.push(Req(Key::size(id), 1));
    }
    assert_eq!(events, expected);
    let mut keys = Vec::new();
    copy.try_for_each_key(|key| {
        keys.push(key.0[0]);
        Ok::<(), ()>(())
    })
    .unwrap();
    assert_eq!(keys, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
    // Destruction: key then node, in descending key order.
    let (_, events) = trace(|| drop(copy));
    let expected: Vec<Event> = (1..=9u32)
        .rev()
        .flat_map(|id| [Rel(Key::size(id), 1), Rel(KEY_NODE, 8)])
        .collect();
    assert_eq!(events, expected);
    let mut map = map;
    let (_, events) = trace(|| map.clear());
    assert_eq!(events, expected);
    assert!(map.is_empty());
    assert_eq!(map.len(), 0);
}

/// A copy under construction, for the expected failure cleanup.
struct Partial {
    id: u32,
    left: Option<Box<Partial>>,
    right: Option<Box<Partial>>,
}

struct CopySim<'a> {
    reference: &'a Reference,
    refuse_at: usize,
    requests: usize,
    events: Vec<Event>,
}

impl CopySim<'_> {
    fn request(&mut self, size: usize, align: usize) -> bool {
        let index = self.requests;
        self.requests += 1;
        if index == self.refuse_at {
            self.events.push(Fail(size, align));
            false
        } else {
            self.events.push(Req(size, align));
            true
        }
    }

    fn clone_node(&mut self, node: usize) -> Option<Box<Partial>> {
        let id = self.reference.n[node].key;
        if !self.request(KEY_NODE, 8) {
            return None;
        }
        if !self.request(Key::size(id), 1) {
            self.events.push(Rel(KEY_NODE, 8));
            return None;
        }
        Some(Box::new(Partial {
            id,
            left: None,
            right: None,
        }))
    }

    fn destroy(&mut self, partial: Option<Box<Partial>>) {
        if let Some(partial) = partial {
            let Partial { id, left, right } = *partial;
            self.destroy(right);
            self.events.push(Rel(Key::size(id), 1));
            self.events.push(Rel(KEY_NODE, 8));
            self.destroy(left);
        }
    }

    /// The spec's procedure: node, right subtree, then the left spine with
    /// each spine node's right subtree; a failing level destroys what it
    /// attached, after the failing inner level cleaned up.
    fn copy(&mut self, node: usize) -> Option<Box<Partial>> {
        let mut top = self.clone_node(node)?;
        let n = self.reference.n[node];
        if n.r != NIL {
            match self.copy(n.r) {
                Some(right) => top.right = Some(right),
                None => {
                    self.destroy(Some(top));
                    return None;
                }
            }
        }
        // Collect the spine, then attach in order, failing as the spec says.
        let mut spine = Vec::new();
        let mut next = n.l;
        while next != NIL {
            spine.push(next);
            next = self.reference.n[next].l;
        }
        let mut copies: Vec<Box<Partial>> = Vec::new();
        let mut failed = false;
        for &x in &spine {
            let Some(mut copy) = self.clone_node(x) else {
                failed = true;
                break;
            };
            let xr = self.reference.n[x].r;
            if xr != NIL {
                match self.copy(xr) {
                    Some(right) => copy.right = Some(right),
                    None => {
                        copies.push(copy);
                        failed = true;
                        break;
                    }
                }
            }
            copies.push(copy);
        }
        // Link the spine copies under top.
        let mut chain: Option<Box<Partial>> = None;
        while let Some(mut copy) = copies.pop() {
            copy.left = chain;
            chain = Some(copy);
        }
        top.left = chain;
        if failed {
            self.destroy(Some(top));
            return None;
        }
        Some(top)
    }
}

#[test]
fn copy_failures_destroy_the_partial_copy_innermost_first() {
    let (map, reference) = nine();
    for refuse_at in 0..18 {
        let mut sim = CopySim {
            reference: &reference,
            refuse_at,
            requests: 0,
            events: Vec::new(),
        };
        assert!(sim.copy(reference.root).is_none());
        let (result, events) = trace_failing(refuse_at, || {
            map.copy_with(|key, value| Ok::<_, BadAlloc>((key.copy()?, *value)))
                .map(|_| ())
        });
        assert_eq!(result, Err(BadAlloc));
        assert_eq!(events, sim.events, "refusing request {refuse_at}");
    }
    // A failing closure releases its node too.
    let mut calls = 0;
    let (result, events) = trace(|| {
        map.copy_with(|key, value| {
            calls += 1;
            if calls == 4 {
                Err(BadAlloc)
            } else {
                Ok((key.copy()?, *value))
            }
        })
        .map(|_| ())
    });
    assert_eq!(result, Err(BadAlloc));
    let mut sim = CopySim {
        reference: &reference,
        refuse_at: 7,
        requests: 0,
        events: Vec::new(),
    };
    assert!(sim.copy(reference.root).is_none());
    // The closure failure takes the place of the fourth key request.
    let expected: Vec<Event> = sim
        .events
        .into_iter()
        .filter(|event| !matches!(event, Fail(..)))
        .collect();
    assert_eq!(events, expected);
    // The source is intact.
    let mut keys = Vec::new();
    map.try_for_each_key(|key| {
        keys.push(key.0[0]);
        Ok::<(), ()>(())
    })
    .unwrap();
    assert_eq!(keys, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
    assert_eq!(
        OrderedMap::<Key, u32>::new()
            .copy_with(|k, v| Ok::<_, BadAlloc>((k.copy()?, *v)))
            .unwrap()
            .len(),
        0
    );
}

#[test]
fn erasing_drops_key_then_value_then_releases_the_node() {
    let mut map: OrderedMap<Key, Vec<u8>> = OrderedMap::new();
    for id in 1..=5u8 {
        map.emplace_owned(Key::new(id), vec![0; 100 + id as usize])
            .unwrap();
    }
    // A duplicate owned emplace builds the node, then destroys it whole.
    let key = Key::new(3);
    let value = vec![0u8; 7];
    let (_, events) = trace(|| map.emplace_owned(key, value).unwrap());
    assert_eq!(events, [Req(80, 8), Rel(23, 1), Rel(7, 1), Rel(80, 8)]);
    let (_, events) = trace(|| map.erase_key(&Key::new(3)));
    // The probe key itself is built and dropped inside the trace.
    assert_eq!(
        events,
        [Req(23, 1), Rel(23, 1), Rel(103, 1), Rel(80, 8), Rel(23, 1)]
    );
    let (next_length, events) = trace(|| {
        let cursor = map.lower_bound_cursor(&Key(Vec::new()));
        // SAFETY: the cursor names a live entry; nothing refers into it.
        let next = unsafe { map.erase_cursor(cursor) };
        // SAFETY: next names the live entry for key 2.
        unsafe { (*map.cursor_value_mut(next)).len() }
    });
    assert_eq!(next_length, 102);
    assert_eq!(events, [Rel(21, 1), Rel(101, 1), Rel(80, 8)]);
    let (_, events) = trace(|| drop(map));
    assert_eq!(
        events,
        [
            Rel(25, 1),
            Rel(105, 1),
            Rel(80, 8),
            Rel(24, 1),
            Rel(104, 1),
            Rel(80, 8),
            Rel(22, 1),
            Rel(102, 1),
            Rel(80, 8),
        ]
    );
}

#[test]
fn cursors_walk_bound_and_erase() {
    let mut map: OrderedMap<u32, u32> = OrderedMap::new();
    for key in (10..=100).step_by(10) {
        map.insert_end_with(key, || Ok::<_, BadAlloc>(key * 2))
            .unwrap();
    }
    // SAFETY: every cursor used in this block is end or a live entry.
    unsafe {
        let key_of = |cursor| map.cursor_entry(cursor).map(|entry| entry.0);
        assert_eq!(key_of(map.lower_bound_cursor(&25)), Some(30));
        assert_eq!(key_of(map.lower_bound_cursor(&30)), Some(30));
        assert_eq!(key_of(map.lower_bound_cursor(&101)), None);
        assert_eq!(key_of(map.upper_bound_cursor(&30)), Some(40));
        assert_eq!(key_of(map.upper_bound_cursor(&100)), None);
        assert!(map.find_cursor(&35).is_end());
        let end: MapCursor<u32, u32> = map.find_cursor(&35);
        assert_eq!(key_of(map.previous_cursor(end)), Some(100));
        let first = map.find_cursor(&10);
        assert!(map.previous_cursor(first).is_end());
        let last = map.find_cursor(&100);
        assert!(map.next_cursor(last).is_end());
        let mut walked = Vec::new();
        let mut cursor = first;
        while !cursor.is_end() {
            walked.push(key_of(cursor).unwrap());
            cursor = map.next_cursor(cursor);
        }
        assert_eq!(walked, (10..=100).step_by(10).collect::<Vec<_>>());
        let mut back = Vec::new();
        let mut cursor = map.previous_cursor(end);
        while !cursor.is_end() {
            back.push(key_of(cursor).unwrap());
            cursor = map.previous_cursor(cursor);
        }
        walked.reverse();
        assert_eq!(back, walked);
    }
    let fifty = map.find_cursor(&50);
    // SAFETY: fifty is a live entry; the pointer is used while it lives.
    let value = unsafe { map.cursor_value_mut(fifty) };
    for key in 101..400 {
        map.insert(key, key, false).unwrap();
    }
    for key in (101..400).step_by(2) {
        map.erase_key(&key);
    }
    // SAFETY: the entry for 50 is still live and nothing else accesses it.
    unsafe {
        assert_eq!(*value, 100);
        *value = 5;
    }
    assert_eq!(map.find(&50), Some(5));
    // SAFETY: fifty is live; no reference into it is used afterwards.
    let next = unsafe { map.erase_cursor(fifty) };
    // SAFETY: next is the cursor erase_cursor returned, a live entry or end.
    let next = unsafe { map.cursor_entry(next) }.map(|entry| entry.0);
    assert_eq!(next, Some(60));
    assert_eq!(map.lower_bound_key(&41), Some(60));
    let mut popped = Vec::new();
    while let Some(key) = map.pop_first_key() {
        popped.push(key);
        if popped.len() == 5 {
            break;
        }
    }
    assert_eq!(popped, [10, 20, 30, 40, 60]);
    map.clear();
    assert!(map.pop_first_key().is_none());
    assert!(map.is_empty());
    {
        // SAFETY: end is valid for an empty map.
        let hoisted = unsafe { map.previous_cursor(map.find_cursor(&1)) };
        assert!(hoisted.is_end())
    };
    map.insert(1, 1, false).unwrap();
    assert_eq!(map.len(), 1);
    let default: OrderedMap<u32, u32> = OrderedMap::default();
    assert!(default.is_empty());
}

#[test]
fn visitors_stop_at_the_first_error() {
    let mut map: OrderedMap<u32, u32> = OrderedMap::new();
    for key in [5, 1, 4, 2, 3] {
        map.insert(key, key * 10, false).unwrap();
    }
    let mut seen = Vec::new();
    let result = map.try_for_each_key(|key| {
        seen.push(*key);
        if *key == 3 { Err(*key) } else { Ok(()) }
    });
    assert_eq!((result, seen), (Err(3), vec![1, 2, 3]));
    let mut seen = Vec::new();
    let result = map.try_for_each_entry(|key, value| {
        seen.push((*key, *value));
        if *key == 2 { Err(()) } else { Ok(()) }
    });
    assert_eq!((result, seen), (Err(()), vec![(1, 10), (2, 20)]));
    let mut order = Vec::new();
    map.for_each_value_mut(|value| {
        order.push(*value);
        *value += 1;
    });
    assert_eq!(order, [10, 20, 30, 40, 50]);
    assert_eq!(map.find(&4), Some(41));
}

#[test]
fn layout_and_value_requests() {
    // Node sizes follow the C layout: 32-byte header, key, value.
    let mut wide: OrderedMap<u8, [u64; 3]> = OrderedMap::new();
    let (_, events) = trace(|| wide.insert(1, [0; 3], false).unwrap());
    assert_eq!(events, [Req(64, 8)]);
    #[derive(Clone, Copy, Default)]
    #[repr(align(32))]
    struct Wide([u8; 32]);
    let mut aligned: OrderedMap<u8, Wide> = OrderedMap::new();
    let (_, events) = trace(|| *aligned.subscript_default(1).unwrap() = Wide([1; 32]));
    assert_eq!(events, [Req(96, 32)]);
    assert_eq!(aligned.find(&1).unwrap().0, [1; 32]);
    let mut small: OrderedMap<u8, u8> = OrderedMap::new();
    let (_, events) = trace(|| small.insert(1, 1, false).unwrap());
    assert_eq!(events, [Req(40, 8)]);
    let mut set: OrderedMap<u32, ()> = OrderedMap::new();
    let (_, events) = trace(|| {
        set.insert_set_copy(&1, || Ok::<_, BadAlloc>(1), false)
            .unwrap()
    });
    assert_eq!(events, [Req(40, 8)]);
}

#[test]
fn interval_keeps_completed_split_and_outer_sentinel() {
    let mut map = OrderedMap::new();
    map.emplace_cursor(0u64, 7u32).unwrap();
    map.emplace_cursor(6, 9).unwrap();
    map.emplace_cursor(20, 0).unwrap();

    let (failed, events) = trace_failing(1, || map.interval_after_splits(2, 10).map(drop));
    assert!(failed.is_err());
    assert_eq!(
        events
            .iter()
            .filter(|event| matches!(event, Req(..)))
            .count(),
        1
    );
    assert_eq!(map.lower_bound_view(&2).entry(), Some((2, &7)));
    assert_eq!(map.lower_bound_view(&10).entry(), Some((20, &0)));

    let mut interval = map.interval_after_splits(2, 20).unwrap();
    let start = interval.begin();
    assert_eq!(start.entry(), Some((2, &7)));
    assert_eq!(start.next().entry(), Some((6, &9)));
    interval.erase_between();
    interval.set_begin(7);
    interval.finish(|left, right| left == right);
    assert_eq!(map.lower_bound_view(&1).entry(), Some((20, &0)));
    assert_eq!(map.upper_bound_view(&20).previous().entry(), Some((20, &0)));
}
