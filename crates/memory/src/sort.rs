// SPDX-License-Identifier: Apache-2.0
//! Unstable introsort over trivially copied values (spec2 section 2): the
//! comparisons, in their order, and the element moves of the pinned C++
//! `std::sort`, so equivalent elements end where that algorithm puts them.
//!
//! The comparator contract (spec2 0.1) is that `less` is a strict weak
//! ordering of keys that do not change during the call. For such a comparator
//! the partition and insertion scans stop inside the slice by themselves, as
//! in the C++. Any other comparator is undefined behavior in C++; here the
//! scans test the slice end (the partition scans once per group of four
//! positions, and at each step near the end; the insertion at each step), and
//! a scan about to leave the slice panics ([`invalid_ordering`]) with the
//! slice holding a permutation of its elements. The test never fires for a
//! valid comparator, and the groups compare the same elements in the same
//! order as one-step scans, so the comparisons and moves are unchanged. Every
//! scan is bounded by the slice and every partition shortens its range, so no
//! comparator answer makes the sort run forever. A panic raised by the
//! comparator itself leaves a permutation too, except inside an insertion,
//! where the element being inserted may be left as a copy of its neighbour,
//! as in the C++.
use super::heap::sift;

/// A comparator answer would have moved a scan out of its slice: `less` is
/// not a strict weak ordering of fixed keys.
#[cold]
#[inline(never)]
fn invalid_ordering() -> ! {
    panic!("sort comparator is not a strict weak ordering")
}

/// Ranges of at most this many elements are left to the final insertion pass.
const THRESHOLD: usize = 16;

pub fn sort<T: Copy>(v: &mut [T], mut less: impl FnMut(T, T) -> bool) {
    let n = v.len();
    if n == 0 {
        return;
    }
    introsort_loop(v, 2 * n.ilog2() as usize, &mut less);
    if n > THRESHOLD {
        insertion_sort(&mut v[..THRESHOLD], &mut less);
        for hole in THRESHOLD..n {
            let x = v[hole];
            unguarded_insert(v, hole, x, &mut less);
        }
    } else {
        insertion_sort(v, &mut less);
    }
}

/// Partitions ranges longer than THRESHOLD, the right part recursively first,
/// until each is short or, once its depth budget is spent, heap-sorted.
fn introsort_loop<T: Copy, F: FnMut(T, T) -> bool>(
    mut v: &mut [T],
    mut budget: usize,
    less: &mut F,
) {
    while v.len() > THRESHOLD {
        if budget == 0 {
            heap_sort(v, less);
            return;
        }
        budget -= 1;
        let cut = partition(v, less);
        let whole = v;
        let (left, right) = whole.split_at_mut(cut);
        introsort_loop(right, budget, less);
        v = left;
    }
}

/// Moves the median of v[1], v[mid] and v[len - 1] to v[0] and partitions
/// v[1..] around it. Returns the cut: everything before it does not follow
/// the pivot, and everything from it on does not precede the pivot.
fn partition<T: Copy, F: FnMut(T, T) -> bool>(v: &mut [T], less: &mut F) -> usize {
    let len = v.len();
    let mid = len / 2;
    let (a, b, c) = (v[1], v[mid], v[len - 1]);
    let chosen = if less(a, b) {
        if less(b, c) {
            mid
        } else if less(a, c) {
            len - 1
        } else {
            1
        }
    } else if less(a, c) {
        1
    } else if less(b, c) {
        len - 1
    } else {
        mid
    };
    v.swap(0, chosen);
    let pivot = v[0];
    let base = v.as_mut_ptr();
    let mut i = 1;
    let mut j = len;
    // SAFETY: 1 <= i < len and 0 <= j < len at every access, whatever the
    // comparator answers. The forward scan reads a group i..i + 4 only when
    // len - i >= 4 and a single position i only while i < len, and panics
    // instead of moving i to len; after an exchange at i < j < len it
    // restarts at i + 1 <= j. j starts at len; each outer step lowers it by
    // one before the backward scan (to len - 1, or to at least 1 after an
    // exchange, since then j > i >= 1). The backward scan reads a group
    // j - 3..=j only when j >= 4 (so j - 4 >= 0 after it), then single
    // positions j, lowering j only while j > 0 and panicking at 0. So every
    // read and the exchange (at i < j) are inside `v`, and a panic leaves `v`
    // a permutation. (For a
    // valid comparator the median-of-three pivot and the exchanged pair stop
    // every scan inside, as in the C++, and the tests never fire.) The scans
    // compare the same elements in the same order as one-step scans; the
    // groups only space out the end tests. `base` is derived from the
    // exclusive borrow `v`, which is not otherwise used meanwhile; T is Copy
    // and the comparator receives copies.
    unsafe {
        loop {
            'forward: {
                while len - i >= 4 {
                    if !less(*base.add(i), pivot) {
                        break 'forward;
                    }
                    if !less(*base.add(i + 1), pivot) {
                        i += 1;
                        break 'forward;
                    }
                    if !less(*base.add(i + 2), pivot) {
                        i += 2;
                        break 'forward;
                    }
                    if !less(*base.add(i + 3), pivot) {
                        i += 3;
                        break 'forward;
                    }
                    i += 4;
                }
                while i < len {
                    if !less(*base.add(i), pivot) {
                        break 'forward;
                    }
                    i += 1;
                }
                invalid_ordering();
            }
            j -= 1;
            'backward: {
                while j >= 4 {
                    if !less(pivot, *base.add(j)) {
                        break 'backward;
                    }
                    if !less(pivot, *base.add(j - 1)) {
                        j -= 1;
                        break 'backward;
                    }
                    if !less(pivot, *base.add(j - 2)) {
                        j -= 2;
                        break 'backward;
                    }
                    if !less(pivot, *base.add(j - 3)) {
                        j -= 3;
                        break 'backward;
                    }
                    j -= 4;
                }
                loop {
                    if !less(pivot, *base.add(j)) {
                        break 'backward;
                    }
                    if j == 0 {
                        invalid_ordering();
                    }
                    j -= 1;
                }
            }
            if i >= j {
                return i;
            }
            std::ptr::swap(base.add(i), base.add(j));
            i += 1;
        }
    }
}

/// Guarded insertion sort (spec2 2.2), also used by the stable sort.
pub(crate) fn insertion_sort<T: Copy, F: FnMut(T, T) -> bool>(v: &mut [T], less: &mut F) {
    for hole in 1..v.len() {
        let x = v[hole];
        if less(x, v[0]) {
            v.copy_within(0..hole, 1);
            v[0] = x;
        } else {
            unguarded_insert(v, hole, x, less);
        }
    }
}

/// Inserts `x`, taken from position `hole`, into the sorted run before it,
/// shifting each element that `x` precedes one place right. For a valid
/// comparator an earlier element that `x` does not precede exists, so the
/// scan stops by itself: in a guarded insertion sort v[0] was just found not
/// to follow x, and in the tail pass v[0] is a minimum of the whole slice.
/// A comparator that would move the hole below index 0 is not a strict weak
/// ordering, and the scan panics there instead.
fn unguarded_insert<T: Copy, F: FnMut(T, T) -> bool>(
    v: &mut [T],
    mut hole: usize,
    x: T,
    less: &mut F,
) {
    assert!(
        hole.wrapping_sub(1) < v.len().wrapping_sub(1),
        "insertion hole outside its range"
    );
    let base = v.as_mut_ptr();
    // SAFETY: 1 <= hole < v.len() was asserted, and the hole only moves down
    // by one after a read at hole - 1; when it reaches 0, x is stored there
    // and the scan panics before reading below it. So every read (at hole - 1)
    // and store (at hole) is inside `v`, and a panic leaves `v` a permutation.
    // `base` is derived from the exclusive borrow `v`, which is not otherwise
    // used meanwhile; T is Copy.
    unsafe {
        loop {
            let before = *base.add(hole - 1);
            if !less(x, before) {
                break;
            }
            *base.add(hole) = before;
            hole -= 1;
            if hole == 0 {
                *base = x;
                invalid_ordering();
            }
        }
        *base.add(hole) = x;
    }
}

/// Heap sort of spec2 2.3: build by sifting every parent from the last one
/// down to the root, then repeatedly move the root to the end.
fn heap_sort<T: Copy, F: FnMut(T, T) -> bool>(v: &mut [T], less: &mut F) {
    let len = v.len();
    if len < 2 {
        return;
    }
    for parent in (0..=(len - 2) / 2).rev() {
        let x = v[parent];
        // SAFETY: parent <= (len - 2) / 2 < len.
        unsafe { sift(v, parent, x, less) };
    }
    for end in (1..len).rev() {
        let x = v[end];
        v[end] = v[0];
        // SAFETY: end >= 1, so the hole 0 is inside the first end elements.
        unsafe { sift(&mut v[..end], 0, x, less) };
    }
}

/// A byte range in a frame. Keep the original compact record and signed
/// displacement, and compare only offsets when sorting its index.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteRangeLayout {
    pub offset: i32,
    pub bytes: u32,
    pub align: u32,
}

/// An index vector whose entries always name initialized rows in the same
/// borrowed owner. It has the C++ pointer/vector footprint.
#[repr(C)]
pub struct ByteRangeOrder<'a> {
    rows: &'a Vec<ByteRangeLayout>,
    by_offset: Vec<u32>,
}

impl<'a> ByteRangeOrder<'a> {
    pub fn with_slots(
        rows: &'a Vec<ByteRangeLayout>,
        count: usize,
    ) -> Result<Self, crate::bad_alloc::BadAlloc> {
        assert!(count <= rows.len());
        let mut order = Self {
            rows,
            by_offset: Vec::new(),
        };
        crate::vector::resize(&mut order.by_offset, count, 0)?;
        Ok(order)
    }

    pub fn order_by_offset(&mut self) {
        let mut k = 0u32;
        while (k as usize) < self.by_offset.len() {
            self.by_offset[k as usize] = k;
            k = k.wrapping_add(1);
        }
        // The strict ordering is fixed by the stored signed offsets,
        // with equal offsets left to the original unstable sort.
        sort(&mut self.by_offset, |x, y| {
            self.rows[x as usize].offset < self.rows[y as usize].offset
        });
    }

    pub fn rows(&self) -> &'a Vec<ByteRangeLayout> {
        self.rows
    }

    pub fn indices(&self) -> &Vec<u32> {
        &self.by_offset
    }

    /// Last row whose offset is no greater than disp, together with its rank.
    /// Containment is tested by the caller only against this row.
    #[inline(always)]
    pub fn predecessor(&self, disp: i32) -> Option<(usize, &ByteRangeLayout)> {
        let mut lo = 0u32;
        let mut hi = self.by_offset.len() as u32;
        // SAFETY: mid stays below hi <= by_offset.len(). The private order
        // stores only original in-range row ids; only its own sort permutes
        // them. The owned row vector stays immutable while borrowed.
        unsafe {
            while lo < hi {
                let mid = lo.wrapping_add(hi) / 2;
                let row = *self.by_offset.get_unchecked(mid as usize);
                if self.rows.get_unchecked(row as usize).offset <= disp {
                    lo = mid.wrapping_add(1);
                } else {
                    hi = mid;
                }
            }
            if lo == 0 {
                return None;
            }
            let rank = lo.wrapping_sub(1) as usize;
            let row = *self.by_offset.get_unchecked(rank);
            Some((rank, self.rows.get_unchecked(row as usize)))
        }
    }
}

#[cfg(test)]
mod byte_range_tests {
    use super::{ByteRangeLayout, ByteRangeOrder};
    #[test]
    fn predecessor_lends_the_original_row() {
        let rows = vec![
            ByteRangeLayout {
                offset: -8,
                bytes: 4,
                align: 4,
            },
            ByteRangeLayout {
                offset: -24,
                bytes: 16,
                align: 8,
            },
            ByteRangeLayout {
                offset: -4,
                bytes: 0,
                align: 1,
            },
        ];
        let mut order = ByteRangeOrder::with_slots(&rows, rows.len()).unwrap();
        order.order_by_offset();
        assert_eq!(order.indices(), &[1, 0, 2]);
        assert!(order.predecessor(-25).is_none());
        for (disp, selected) in [(-24, 1), (-9, 1), (-8, 0), (-4, 2), (0, 2)] {
            let (rank, row) = order.predecessor(disp).unwrap();
            assert_eq!(order.indices()[rank], selected);
            assert!(std::ptr::eq(row, &rows[selected as usize]));
        }
        let empty = ByteRangeOrder::with_slots(&rows, 0).unwrap();
        assert!(empty.predecessor(0).is_none());
    }
    #[test]
    fn large_order_keeps_equal_keys_and_dense_row_ids() {
        let rows: Vec<_> = (0..93)
            .map(|i| ByteRangeLayout {
                offset: ((i * 45) % 17) - 50,
                bytes: i as u32,
                align: 4,
            })
            .collect();
        let mut order = ByteRangeOrder::with_slots(&rows, rows.len()).unwrap();
        order.order_by_offset();
        let indices = order.indices();
        assert!(
            indices
                .windows(2)
                .all(|pair| rows[pair[0] as usize].offset <= rows[pair[1] as usize].offset)
        );
        let mut sorted = indices.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..93).collect::<Vec<_>>());
        for disp in -55..=-28 {
            let expected = rows.iter().map(|f| f.offset).filter(|&x| x <= disp).max();
            assert_eq!(order.predecessor(disp).map(|(_, row)| row.offset), expected);
        }
    }
}

#[cfg(test)]
mod order_tests {
    use super::sort;
    use std::cell::{Cell, RefCell};
    use std::panic::{AssertUnwindSafe, catch_unwind};

    /// The algorithm as it was before the slice-end tests (plain indexing,
    /// one-step scans), kept as the reference for the comparison sequence
    /// and the order of equivalent elements.
    fn reference_sort<T: Copy>(v: &mut [T], less: &mut impl FnMut(T, T) -> bool) {
        let n = v.len();
        if n == 0 {
            return;
        }
        reference_introsort(v, 2 * n.ilog2() as usize, less);
        if n > 16 {
            reference_insertion(&mut v[..16], less);
            for hole in 16..n {
                let x = v[hole];
                reference_insert(v, hole, x, less);
            }
        } else {
            reference_insertion(v, less);
        }
    }
    fn reference_introsort<T: Copy>(
        mut v: &mut [T],
        mut budget: usize,
        less: &mut impl FnMut(T, T) -> bool,
    ) {
        while v.len() > 16 {
            if budget == 0 {
                super::heap_sort(v, less);
                return;
            }
            budget -= 1;
            let len = v.len();
            let mid = len / 2;
            let (a, b, c) = (v[1], v[mid], v[len - 1]);
            let chosen = if less(a, b) {
                if less(b, c) {
                    mid
                } else if less(a, c) {
                    len - 1
                } else {
                    1
                }
            } else if less(a, c) {
                1
            } else if less(b, c) {
                len - 1
            } else {
                mid
            };
            v.swap(0, chosen);
            let pivot = v[0];
            let (mut i, mut j) = (1, len);
            let cut = loop {
                while less(v[i], pivot) {
                    i += 1;
                }
                j -= 1;
                while less(pivot, v[j]) {
                    j -= 1;
                }
                if i >= j {
                    break i;
                }
                v.swap(i, j);
                i += 1;
            };
            let (left, right) = v.split_at_mut(cut);
            reference_introsort(right, budget, less);
            v = left;
        }
    }
    fn reference_insertion<T: Copy>(v: &mut [T], less: &mut impl FnMut(T, T) -> bool) {
        for hole in 1..v.len() {
            let x = v[hole];
            if less(x, v[0]) {
                v.copy_within(0..hole, 1);
                v[0] = x;
            } else {
                reference_insert(v, hole, x, less);
            }
        }
    }
    fn reference_insert<T: Copy>(
        v: &mut [T],
        mut hole: usize,
        x: T,
        less: &mut impl FnMut(T, T) -> bool,
    ) {
        while less(x, v[hole - 1]) {
            v[hole] = v[hole - 1];
            hole -= 1;
        }
        v[hole] = x;
    }

    fn inputs() -> Vec<Vec<(u32, u32)>> {
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut rnd = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut all = Vec::new();
        let lengths: Vec<u32> = if cfg!(miri) {
            (0..36).chain([61, 100]).collect()
        } else {
            (0..80).chain([100, 157, 300, 1000]).collect()
        };
        for len in lengths {
            for keys in [2u64, 7, 1000] {
                all.push((0..len).map(|k| ((rnd() % keys) as u32, k)).collect());
            }
            all.push((0..len).map(|k| (k, k)).collect());
            all.push((0..len).map(|k| (len - k, k)).collect());
            all.push((0..len).map(|k| (k % 5, k)).collect());
        }
        all
    }

    /// For a valid comparator the comparisons, in order, and the final order
    /// (equivalent elements included) are exactly the original algorithm's.
    #[test]
    fn valid_comparators_keep_the_original_sequence() {
        for input in inputs() {
            let log = RefCell::new(Vec::new());
            let mut expected = input.clone();
            reference_sort(&mut expected, &mut |a: (u32, u32), b: (u32, u32)| {
                log.borrow_mut().push((a.1, b.1));
                a.0 < b.0
            });
            let expected_log = log.take();
            let mut got = input.clone();
            sort(&mut got, |a, b| {
                log.borrow_mut().push((a.1, b.1));
                a.0 < b.0
            });
            assert_eq!(got, expected, "order differs for length {}", input.len());
            assert_eq!(
                log.take(),
                expected_log,
                "comparisons differ for length {}",
                input.len()
            );
        }
    }

    /// Comparators that are not strict weak orderings: the sort stays inside
    /// the slice and either returns some permutation or panics with the
    /// slice still a permutation.
    #[test]
    fn invalid_comparators_stay_inside_and_keep_a_permutation() {
        let state = Cell::new(0x2545_f491_4f6c_dd1du64);
        let rnd = || {
            let mut x = state.get();
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            state.set(x);
            x
        };
        let mut panics = 0;
        for len in 0..if cfg!(miri) { 40u64 } else { 70 } {
            for mode in 0..4 {
                let orig: Vec<u64> = (0..len).map(|k| (k * 7919) % 31).collect();
                let mut v = orig.clone();
                let calls = Cell::new(0u32);
                let r = catch_unwind(AssertUnwindSafe(|| match mode {
                    0 => sort(&mut v, |_, _| true),
                    1 => sort(&mut v, |_, _| rnd() & 1 == 0),
                    2 => sort(&mut v, |a, b| a <= b),
                    _ => sort(&mut v, |a, b| {
                        calls.set(calls.get() + 1);
                        if calls.get() < 40 { a < b } else { true }
                    }),
                }));
                panics += r.is_err() as u32;
                let (mut a, mut b) = (orig, v);
                a.sort_unstable();
                b.sort_unstable();
                assert_eq!(a, b, "not a permutation (length {len}, mode {mode})");
            }
        }
        assert!(panics > 0);
    }
}
