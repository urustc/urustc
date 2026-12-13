// SPDX-License-Identifier: Apache-2.0
//! Clean-room tests for `stable_sort`, `stable_sort_vectors` and the
//! `algorithm` items (spec2 section 4): exact arrangements, comparison and
//! predicate sequences against a literal model of the spec text, and the
//! exact scratch requests (with injected failures) of spec2 4.1.
use std::cell::{Cell, RefCell};
use urc_memory::owned::probe_allocator::ProbeAllocator;
use urc_memory::{algorithm, stable_sort};

pub mod cleanroom_algo_common;
use cleanroom_algo_common::{Event, MIRI, NONE, Recorder, Rng, shapes, watch};

#[global_allocator]
static ALLOCATOR: ProbeAllocator<Recorder> = ProbeAllocator::new();

/// (key, id): comparisons read only the key.
type Item = (u32, u32);

fn items(keys: &[u32]) -> Vec<Item> {
    keys.iter()
        .enumerate()
        .map(|(id, &key)| (key, id as u32))
        .collect()
}

/// The sizes the temporary-buffer rule tries for `wanted` elements when the
/// first `refusals` requests fail, and the size obtained.
fn attempts(wanted: usize, refusals: usize) -> (Vec<usize>, usize) {
    let mut tried = Vec::new();
    let mut size = wanted;
    while size > 0 {
        tried.push(size);
        if tried.len() > refusals {
            return (tried, size);
        }
        size = if size == 1 { 0 } else { size.div_ceil(2) };
    }
    (tried, 0)
}

/// The exact events of one scratch acquisition and release.
fn scratch_events(wanted: usize, refusals: usize, size: usize, align: usize) -> Vec<Event> {
    let (tried, obtained) = attempts(wanted, refusals);
    let mut events: Vec<Event> = tried[..tried.len() - usize::from(obtained > 0)]
        .iter()
        .map(|&s| Event::Refused(s * size, align))
        .collect();
    if obtained > 0 {
        events.push(Event::Got(obtained * size, align));
        events.push(Event::Released(obtained * size, align));
    }
    events
}

/// A literal model of spec2 4.2 to 4.6. Scratch slots are `None` until
/// written; every merge or pass that copies into the scratch clears it first,
/// so a read of a slot the same step did not write fails.
struct Model {
    v: Vec<Item>,
    scratch: Vec<Option<Item>>,
    log: Vec<(u32, u32)>,
}

impl Model {
    fn new(v: &[Item], scratch_size: usize) -> Self {
        Self {
            v: v.to_vec(),
            scratch: vec![None; scratch_size],
            log: Vec::new(),
        }
    }
    fn less(&mut self, x: Item, y: Item) -> bool {
        self.log.push((x.1, y.1));
        x.0 < y.0
    }
    fn size(&self) -> usize {
        self.scratch.len()
    }
    fn clear_scratch(&mut self) {
        self.scratch.fill(None);
    }
    fn read(&self, i: usize) -> Item {
        self.scratch[i].expect("scratch slot read before it was written")
    }

    fn stable_sort(&mut self) {
        let n = self.v.len();
        if n == 0 {
            return;
        }
        let h = n.div_ceil(2);
        if self.size() == h {
            self.merge_sort_with_buffer(0, h);
            self.merge_sort_with_buffer(h, n);
            self.merge_buffered(0, h, n);
        } else if self.size() == 0 {
            self.inplace(0, n);
        } else {
            self.bounded(0, n);
        }
    }
    fn insertion(&mut self, f: usize, l: usize) {
        for i in f + 1..l {
            let x = self.v[i];
            if self.less(x, self.v[f]) {
                for k in (f + 1..=i).rev() {
                    self.v[k] = self.v[k - 1];
                }
                self.v[f] = x;
            } else {
                let mut k = i;
                while self.less(x, self.v[k - 1]) {
                    self.v[k] = self.v[k - 1];
                    k -= 1;
                }
                self.v[k] = x;
            }
        }
    }
    fn inplace(&mut self, f: usize, l: usize) {
        if l - f < 15 {
            self.insertion(f, l);
            return;
        }
        let m = f + (l - f) / 2;
        self.inplace(f, m);
        self.inplace(m, l);
        self.merge_without_buffer(f, m, l);
    }
    fn bounded(&mut self, f: usize, l: usize) {
        let m = f + (l - f).div_ceil(2);
        if m - f > self.size() {
            self.bounded(f, m);
            self.bounded(m, l);
            self.merge_adaptive(f, m, l);
        } else {
            self.merge_sort_with_buffer(f, m);
            self.merge_sort_with_buffer(m, l);
            self.merge_buffered(f, m, l);
        }
    }
    fn merge_sort_with_buffer(&mut self, f: usize, l: usize) {
        let len = l - f;
        assert!(len <= self.size());
        let mut p = f;
        while p < l {
            let end = (p + 7).min(l);
            self.insertion(p, end);
            p = end;
        }
        let mut s = 7;
        while s < len {
            // v -> scratch
            self.clear_scratch();
            let source: Vec<Item> = self.v[f..l].to_vec();
            let merged = self.pass(&source, s);
            for (i, x) in merged.into_iter().enumerate() {
                self.scratch[i] = Some(x);
            }
            s *= 2;
            // scratch -> v
            let source: Vec<Item> = (0..len).map(|i| self.read(i)).collect();
            let merged = self.pass(&source, s);
            self.v[f..l].copy_from_slice(&merged);
            s *= 2;
        }
    }
    fn pass(&mut self, source: &[Item], s: usize) -> Vec<Item> {
        let len = source.len();
        let mut out = Vec::new();
        let mut p = 0;
        while p < len {
            let mid = (p + s).min(len);
            let end = (p + 2 * s).min(len);
            let (mut i, mut j) = (p, mid);
            while i < mid && j < end {
                if self.less(source[j], source[i]) {
                    out.push(source[j]);
                    j += 1;
                } else {
                    out.push(source[i]);
                    i += 1;
                }
            }
            out.extend_from_slice(&source[i..mid]);
            out.extend_from_slice(&source[j..end]);
            p = end;
        }
        out
    }
    fn merge_buffered(&mut self, f: usize, m: usize, l: usize) {
        let (l1, l2) = (m - f, l - m);
        self.clear_scratch();
        if l1 <= l2 {
            assert!(l1 <= self.size());
            for i in 0..l1 {
                self.scratch[i] = Some(self.v[f + i]);
            }
            let (mut b, mut j, mut out) = (0, m, f);
            while b < l1 && j < l {
                let (head, held) = (self.v[j], self.read(b));
                if self.less(head, held) {
                    self.v[out] = head;
                    j += 1;
                } else {
                    self.v[out] = held;
                    b += 1;
                }
                out += 1;
            }
            while b < l1 {
                self.v[out] = self.read(b);
                out += 1;
                b += 1;
            }
        } else {
            assert!(l2 <= self.size());
            for i in 0..l2 {
                self.scratch[i] = Some(self.v[m + i]);
            }
            if l2 == 0 {
                return;
            }
            let (mut a, mut b, mut out) = (m, l2, l);
            loop {
                let (held, last) = (self.read(b - 1), self.v[a - 1]);
                out -= 1;
                if self.less(held, last) {
                    self.v[out] = last;
                    a -= 1;
                    if a == f {
                        for i in 0..b {
                            self.v[f + i] = self.read(i);
                        }
                        return;
                    }
                } else {
                    self.v[out] = held;
                    b -= 1;
                    if b == 0 {
                        return;
                    }
                }
            }
        }
    }
    fn lower_bound(&mut self, f: usize, l: usize, value: Item) -> usize {
        let (mut first, mut len) = (f, l - f);
        while len > 0 {
            let half = len / 2;
            let mid = first + half;
            if self.less(self.v[mid], value) {
                first = mid + 1;
                len -= half + 1;
            } else {
                len = half;
            }
        }
        first
    }
    fn upper_bound(&mut self, f: usize, l: usize, value: Item) -> usize {
        let (mut first, mut len) = (f, l - f);
        while len > 0 {
            let half = len / 2;
            let mid = first + half;
            if self.less(value, self.v[mid]) {
                len = half;
            } else {
                first = mid + 1;
                len -= half + 1;
            }
        }
        first
    }
    fn cuts(&mut self, f: usize, m: usize, l: usize) -> (usize, usize) {
        let (l1, l2) = (m - f, l - m);
        if l1 > l2 {
            let c1 = f + l1 / 2;
            (c1, self.lower_bound(m, l, self.v[c1]))
        } else {
            let c2 = m + l2 / 2;
            (self.upper_bound(f, m, self.v[c2]), c2)
        }
    }
    fn merge_adaptive(&mut self, f: usize, m: usize, l: usize) {
        let (l1, l2) = (m - f, l - m);
        if l1 <= self.size() || l2 <= self.size() {
            self.merge_buffered(f, m, l);
            return;
        }
        let (c1, c2) = self.cuts(f, m, l);
        self.v[c1..c2].rotate_left(m - c1);
        let middle = c1 + (c2 - m);
        self.merge_adaptive(f, c1, middle);
        self.merge_adaptive(middle, c2, l);
    }
    fn merge_without_buffer(&mut self, f: usize, m: usize, l: usize) {
        let (l1, l2) = (m - f, l - m);
        if l1 == 0 || l2 == 0 {
            return;
        }
        if l1 + l2 == 2 {
            if self.less(self.v[f + 1], self.v[f]) {
                self.v.swap(f, f + 1);
            }
            return;
        }
        let (c1, c2) = self.cuts(f, m, l);
        self.v[c1..c2].rotate_left(m - c1);
        let middle = c1 + (c2 - m);
        self.merge_without_buffer(f, c1, middle);
        self.merge_without_buffer(middle, c2, l);
    }
    fn inplace_merge(&mut self, middle: usize) {
        let n = self.v.len();
        if middle == 0 || middle == n {
            return;
        }
        let wanted = middle.min(n - middle);
        if self.size() == wanted {
            self.merge_buffered(0, middle, n);
        } else if self.size() == 0 {
            self.merge_without_buffer(0, middle, n);
        } else {
            self.merge_adaptive(0, middle, n);
        }
    }
}

fn stable_reference(input: &[Item]) -> Vec<Item> {
    let mut expected = input.to_vec();
    expected.sort_by_key(|item| item.0); // std's sort_by_key is stable
    expected
}

/// Runs `stable_sort` on `keys` with the first `refusals` scratch requests
/// failing; checks the arrangement, comparisons and requests.
fn check_stable(keys: &[u32], refusals: usize) {
    let input = items(keys);
    let n = input.len();
    let wanted = n.div_ceil(2);
    let obtained = if n == 0 {
        0
    } else {
        attempts(wanted, refusals).1
    };
    let mut model = Model::new(&input, obtained);
    model.stable_sort();
    assert_eq!(
        model.v,
        stable_reference(&input),
        "model is not the stable order"
    );

    let mut real = input.clone();
    let log = RefCell::new(Vec::with_capacity(model.log.len() + 1));
    let ((), events) = watch(0..refusals, || {
        stable_sort::stable_sort(&mut real, |a, b| {
            log.borrow_mut().push((a.1, b.1));
            a.0 < b.0
        })
    });
    assert_eq!(real, model.v, "arrangement for n={n} refusals={refusals}");
    assert_eq!(
        *log.borrow(),
        model.log,
        "comparisons for n={n} refusals={refusals}"
    );
    let expected = if n == 0 {
        Vec::new()
    } else {
        scratch_events(wanted, refusals, size_of::<Item>(), align_of::<Item>())
    };
    assert_eq!(events, expected, "requests for n={n} refusals={refusals}");
}

#[test]
fn stable_sort_matches_the_model_for_every_length_to_300() {
    let mut rng = Rng::new(11);
    for n in 0..=if MIRI { 48 } else { 300 } {
        let refusal_counts: &[usize] = if n < 40 {
            &[0, 1, 2, 3, 64]
        } else {
            &[0, 1, 64]
        };
        for keys in shapes(n, &mut rng) {
            for &refusals in refusal_counts {
                check_stable(&keys, refusals);
            }
        }
    }
}

#[test]
fn stable_sort_bounded_paths_on_larger_inputs() {
    let mut rng = Rng::new(12);
    let lengths: &[usize] = if MIRI {
        &[301]
    } else {
        &[301, 500, 1000, 2049, 5000]
    };
    for &n in lengths {
        for keys in shapes(n, &mut rng)
            .into_iter()
            .take(if MIRI { 1 } else { 4 })
        {
            for refusals in [0, 1, 2, 3, 5, 8, 20] {
                check_stable(&keys, refusals);
            }
        }
    }
}

#[test]
fn scratch_requests_follow_the_measured_cpp_example() {
    // 101 ints request 51 elements (204 bytes) and after a failed attempt
    // 26 (104 bytes).
    let mut values: Vec<i32> = (0..101).rev().collect();
    let ((), events) = watch(0..1, || stable_sort::stable_sort(&mut values, |a, b| a < b));
    assert_eq!(
        events,
        vec![
            Event::Refused(204, 4),
            Event::Got(104, 4),
            Event::Released(104, 4)
        ]
    );
    assert!(values.windows(2).all(|w| w[0] <= w[1]));
    // Every attempt failing: h, ⌈h/2⌉, ..., 1, then the in-place sort.
    let mut values: Vec<i32> = (0..101).rev().collect();
    let ((), events) = watch(0..usize::MAX, || {
        stable_sort::stable_sort(&mut values, |a, b| a < b)
    });
    let sizes: Vec<Event> = [51, 26, 13, 7, 4, 2, 1]
        .iter()
        .map(|&s| Event::Refused(s * 4, 4))
        .collect();
    assert_eq!(events, sizes);
    assert!(values.windows(2).all(|w| w[0] <= w[1]));
}

#[test]
fn stable_sort_of_wide_records() {
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Wide {
        key: u8,
        id: u32,
        fill: [u64; 4],
    }
    let mut rng = Rng::new(13);
    for n in [0usize, 1, 2, 7, 8, 14, 15, 16, 29, 100, 333] {
        for refusals in [0, 1, 4, 64] {
            let input: Vec<Wide> = (0..n)
                .map(|id| Wide {
                    key: rng.below(4) as u8,
                    id: id as u32,
                    fill: [id as u64; 4],
                })
                .collect();
            let mut real = input.clone();
            let ((), events) = watch(0..refusals, || {
                stable_sort::stable_sort(&mut real, |a, b| a.key < b.key)
            });
            let mut expected = input.clone();
            expected.sort_by_key(|w| w.key);
            assert_eq!(real, expected);
            if n > 0 {
                assert_eq!(
                    events,
                    scratch_events(n.div_ceil(2), refusals, size_of::<Wide>(), 8)
                );
            } else {
                assert!(events.is_empty());
            }
        }
    }
}

#[test]
fn stable_sort_vectors_moves_owners_and_requests_one_scratch_block() {
    let mut rng = Rng::new(14);
    for n in [0, 1, 2, 3, 10, 15, 16, 31, 100, 257] {
        for refusals in [0, 1, 3, 64] {
            // Each group holds (key, id) in storage of its own capacity.
            let mut groups: Vec<Vec<u64>> = (0..n)
                .map(|id| {
                    let mut group = Vec::with_capacity(2 + id % 3);
                    group.push(rng.below(5));
                    group.push(id as u64);
                    group
                })
                .collect();
            let before: Vec<(u64, *const u64, usize)> = groups
                .iter()
                .map(|g| (g[1], g.as_ptr(), g.capacity()))
                .collect();
            let mut expected: Vec<(u64, u64)> = groups.iter().map(|g| (g[0], g[1])).collect();
            // Descending by first element, stable.
            expected.sort_by_key(|a| std::cmp::Reverse(a.0));
            let ((), events) = watch(0..refusals, || {
                // SAFETY: the comparator reads two initialized scalars and
                // cannot panic; every group owns its storage.
                unsafe { stable_sort::stable_sort_vectors(&mut groups, |a, b| a[0] > b[0]) }
            });
            let got: Vec<(u64, u64)> = groups.iter().map(|g| (g[0], g[1])).collect();
            assert_eq!(got, expected);
            for g in &groups {
                let (_, pointer, capacity) = before[g[1] as usize];
                assert_eq!((g.as_ptr(), g.capacity()), (pointer, capacity));
            }
            if n > 0 {
                assert_eq!(events, scratch_events(n.div_ceil(2), refusals, 24, 8));
            } else {
                assert!(events.is_empty());
            }
        }
    }
}

#[test]
fn inplace_merge_matches_the_model_with_every_buffer_outcome() {
    let mut rng = Rng::new(15);
    for n in 0..=if MIRI { 40 } else { 120usize } {
        for _round in 0..if MIRI { 1 } else { 4 } {
            for middle in [0, 1, n / 3, n / 2, n.saturating_sub(1), n] {
                if middle > n {
                    continue;
                }
                let range = [2u64, 3, 50][rng.below(3) as usize];
                let mut keys: Vec<u32> = (0..n).map(|_| rng.below(range) as u32).collect();
                keys[..middle].sort_unstable();
                keys[middle..].sort_unstable();
                let input = items(&keys);
                for refusals in [0, 1, 2, 64] {
                    let wanted = middle.min(n - middle);
                    let trivial = middle == 0 || middle == n;
                    let obtained = if trivial {
                        0
                    } else {
                        attempts(wanted, refusals).1
                    };
                    let mut model = Model::new(&input, obtained);
                    model.inplace_merge(middle);
                    assert_eq!(model.v, stable_reference(&input));
                    let mut real = input.clone();
                    let log = RefCell::new(Vec::with_capacity(model.log.len() + 1));
                    let ((), events) = watch(0..refusals, || {
                        algorithm::inplace_merge(&mut real, middle, |a, b| {
                            log.borrow_mut().push((a.1, b.1));
                            a.0 < b.0
                        })
                    });
                    assert_eq!(real, model.v);
                    assert_eq!(*log.borrow(), model.log);
                    let expected = if trivial {
                        Vec::new()
                    } else {
                        scratch_events(wanted, refusals, 8, 4)
                    };
                    assert_eq!(events, expected);
                }
            }
        }
    }
}

/// A literal model of spec2 4.5's stable partition with buffer size S.
fn partition_model(
    v: &mut [Item],
    pred: &dyn Fn(&Item) -> bool,
    log: &mut Vec<u32>,
    size: usize,
) -> usize {
    fn test(x: &Item, pred: &dyn Fn(&Item) -> bool, log: &mut Vec<u32>) -> bool {
        log.push(x.1);
        pred(x)
    }
    fn part(
        v: &mut [Item],
        f: usize,
        l: usize,
        pred: &dyn Fn(&Item) -> bool,
        log: &mut Vec<u32>,
        size: usize,
    ) -> usize {
        let len = l - f;
        if len == 1 {
            return 0;
        }
        if len <= size {
            let mut buffer = vec![v[f]];
            let mut out = f;
            for i in f + 1..l {
                let x = v[i];
                if test(&x, pred, log) {
                    v[out] = x;
                    out += 1;
                } else {
                    buffer.push(x);
                }
            }
            v[out..l].copy_from_slice(&buffer);
            return out - f;
        }
        let m = f + len / 2;
        let a = f + part(v, f, m, pred, log, size);
        let mut r = m;
        while r < l && test(&v[r], pred, log) {
            r += 1;
        }
        if r != l {
            r += part(v, r, l, pred, log, size);
        }
        v[a..r].rotate_left(m - a);
        a + (r - m) - f
    }
    let n = v.len();
    let mut f = 0;
    while f < n && test(&v[f], pred, log) {
        f += 1;
    }
    if f == n {
        return n;
    }
    f + part(v, f, n, pred, log, size)
}

#[test]
fn stable_partition_matches_the_model_and_tests_each_element_once() {
    let mut rng = Rng::new(16);
    for n in 0..=if MIRI { 40 } else { 200 } {
        for _round in 0..if MIRI { 1 } else { 3 } {
            let range = [1u64, 2, 3, 10][rng.below(4) as usize];
            let keys: Vec<u32> = (0..n).map(|_| rng.below(range) as u32).collect();
            let input = items(&keys);
            for threshold in [0u32, 1, 2, 5] {
                let pred = |x: &Item| x.0 < threshold;
                let first_fail = input.iter().position(|x| !pred(x));
                for refusals in [0, 1, 2, 3, 64] {
                    let obtained = match first_fail {
                        None => 0,
                        Some(f) => attempts(n - f, refusals).1,
                    };
                    let mut expected = input.clone();
                    let mut expected_log = Vec::new();
                    let expected_count =
                        partition_model(&mut expected, &pred, &mut expected_log, obtained);
                    let mut reference: Vec<Item> =
                        input.iter().copied().filter(|x| pred(x)).collect();
                    reference.extend(input.iter().copied().filter(|x| !pred(x)));
                    assert_eq!(expected, reference, "model is not the stable partition");

                    let mut real = input.clone();
                    let log = RefCell::new(Vec::with_capacity(n + 1));
                    let (count, events) = watch(0..refusals, || {
                        algorithm::stable_partition(&mut real, |x| {
                            log.borrow_mut().push(x.1);
                            pred(x)
                        })
                    });
                    assert_eq!(count, expected_count);
                    assert_eq!(real, expected);
                    assert_eq!(*log.borrow(), expected_log);
                    let mut tested = log.borrow().clone();
                    tested.sort_unstable();
                    assert!(
                        tested.iter().enumerate().all(|(i, &id)| i as u32 == id),
                        "each element tested once"
                    );
                    let expected_events = match first_fail {
                        None => Vec::new(),
                        Some(f) => scratch_events(n - f, refusals, 8, 4),
                    };
                    assert_eq!(events, expected_events);
                }
            }
        }
    }
}

#[test]
fn searches_probe_by_halving() {
    let mut rng = Rng::new(17);
    for n in 0..=if MIRI { 24 } else { 70 } {
        let mut keys: Vec<u32> = (0..n).map(|_| rng.below(8) as u32).collect();
        keys.sort_unstable();
        for value in 0..9u32 {
            // Model of the halving probe sequence.
            let model = |go_right: &dyn Fn(u32) -> bool| {
                let (mut first, mut len, mut probes) = (0usize, n, Vec::new());
                while len > 0 {
                    let half = len / 2;
                    let mid = first + half;
                    probes.push(mid);
                    if go_right(keys[mid]) {
                        first = mid + 1;
                        len -= half + 1;
                    } else {
                        len = half;
                    }
                }
                (first, probes)
            };
            let (lower, lower_probes) = model(&|k| k < value);
            let probes = RefCell::new(Vec::new());
            let found = algorithm::lower_bound(&keys, &value, &|k: &u32, v: &u32| {
                probes
                    .borrow_mut()
                    .push((k as *const u32 as usize - keys.as_ptr() as usize) / 4);
                k < v
            });
            assert_eq!(found, lower);
            assert_eq!(found, keys.partition_point(|&k| k < value));
            assert_eq!(*probes.borrow(), lower_probes);

            let (upper, upper_probes) = model(&|k| !(value < k));
            probes.borrow_mut().clear();
            let found = algorithm::upper_bound(&keys, &value, &|v: &u32, k: &u32| {
                probes
                    .borrow_mut()
                    .push((k as *const u32 as usize - keys.as_ptr() as usize) / 4);
                v < k
            });
            assert_eq!(found, upper);
            assert_eq!(found, keys.partition_point(|&k| k <= value));
            assert_eq!(*probes.borrow(), upper_probes);

            // binary_search: lower-bound probes with `<`, then one `<` test
            // only when the index is inside the slice.
            LT_CALLS.with(|calls| calls.set(0));
            let wrapped: Vec<Counted> = keys.iter().map(|&k| Counted(k)).collect();
            let present = algorithm::binary_search(&wrapped, &Counted(value));
            assert_eq!(present, keys.contains(&value));
            let extra = usize::from(lower < n);
            assert_eq!(LT_CALLS.with(Cell::get), lower_probes.len() + extra);
        }
    }
}

thread_local! {
    static LT_CALLS: Cell<usize> = const { Cell::new(0) };
}

/// An Ord wrapper that counts `<` tests and refuses any other comparison.
#[derive(Debug, PartialEq, Eq)]
struct Counted(u32);

impl PartialOrd for Counted {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
    fn lt(&self, other: &Self) -> bool {
        LT_CALLS.with(|calls| calls.set(calls.get() + 1));
        self.0 < other.0
    }
}

impl Ord for Counted {
    fn cmp(&self, _other: &Self) -> std::cmp::Ordering {
        panic!("binary_search must use `<` only");
    }
}

#[test]
fn unique_matches_the_model() {
    let mut rng = Rng::new(18);
    for n in 0..=60 {
        for range in [1u64, 2, 3, 6] {
            let values: Vec<u32> = (0..n).map(|_| rng.below(range) as u32).collect();
            // Model of spec2 4.6.
            let mut expected = values.clone();
            let expected_len = match (1..n).find(|&i| expected[i - 1] == expected[i]) {
                None => n,
                Some(second) => {
                    let mut write = second - 1;
                    for read in second + 1..n {
                        if expected[write] != expected[read] {
                            write += 1;
                            expected[write] = expected[read];
                        }
                    }
                    write + 1
                }
            };
            let mut real = values.clone();
            let (len, events) = watch(NONE, || algorithm::unique(&mut real));
            assert!(events.is_empty());
            assert_eq!(len, expected_len);
            assert_eq!(real, expected, "including the elements past the length");
            let mut dedup = values.clone();
            dedup.dedup();
            assert_eq!(&real[..len], &dedup[..]);
        }
    }
}

#[test]
fn searches_and_merges_make_no_requests_beyond_scratch() {
    let keys: Vec<u32> = (0..1000).map(|i| i / 3).collect();
    let ((), events) = watch(NONE, || {
        for value in 0..if MIRI { 40 } else { 400 } {
            let _ = algorithm::lower_bound(&keys, &value, &|a: &u32, b: &u32| a < b);
            let _ = algorithm::upper_bound(&keys, &value, &|a: &u32, b: &u32| a < b);
            let _ = algorithm::binary_search(&keys, &value);
        }
    });
    assert!(events.is_empty());
}
