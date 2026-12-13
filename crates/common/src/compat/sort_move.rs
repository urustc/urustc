// SPDX-License-Identifier: Apache-2.0
//! Unstable introsort over owning values (spec2 section 3): exactly the
//! comparisons and the resulting permutation of `sort::sort`, with every
//! element moved as a whole value.
//!
//! The hole-and-held-value moves of spec2 2.2 and 2.3 are expressed as
//! exchanges: the held value travels in the hole's slot instead of beside the
//! slice, and the comparator reads it there. Each comparison sees the same
//! two values as in the hole formulation, every slot ends with the value the
//! hole formulation puts there, and no value is created, copied or dropped.
//! So no placeholder is ever needed, and nothing is requested or released.
//! The scans are bounds-checked: this path is cold.

pub fn sort<T: Default>(v: &mut [T], mut less: impl FnMut(&T, &T) -> bool) {
    sort_by_exchanges(v, &mut less);
}

/// The section 2 introsort over any element type, moving elements only by
/// exchanges and rotations. `string_sort` shares it.
pub fn sort_by_exchanges<T, F: FnMut(&T, &T) -> bool>(v: &mut [T], less: &mut F) {
    let n = v.len();
    if n == 0 {
        return;
    }
    introsort_loop(v, 2 * n.ilog2() as usize, less);
    if n > THRESHOLD {
        insertion_sort(&mut v[..THRESHOLD], less);
        for hole in THRESHOLD..n {
            unguarded_insert(v, hole, less);
        }
    } else {
        insertion_sort(v, less);
    }
}

const THRESHOLD: usize = 16;

fn introsort_loop<T, F: FnMut(&T, &T) -> bool>(mut v: &mut [T], mut budget: usize, less: &mut F) {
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

/// Median of v[1], v[mid] and v[len - 1] exchanged into v[0], then the
/// unguarded partition of v[1..] around it (spec2 2.2 steps 2 and 3).
fn partition<T, F: FnMut(&T, &T) -> bool>(v: &mut [T], less: &mut F) -> usize {
    let len = v.len();
    let mid = len / 2;
    let last = len - 1;
    let chosen = if less(&v[1], &v[mid]) {
        if less(&v[mid], &v[last]) {
            mid
        } else if less(&v[1], &v[last]) {
            last
        } else {
            1
        }
    } else if less(&v[1], &v[last]) {
        1
    } else if less(&v[mid], &v[last]) {
        last
    } else {
        mid
    };
    v.swap(0, chosen);
    let mut i = 1;
    let mut j = len;
    loop {
        while less(&v[i], &v[0]) {
            i += 1;
        }
        j -= 1;
        while less(&v[0], &v[j]) {
            j -= 1;
        }
        if i >= j {
            return i;
        }
        v.swap(i, j);
        i += 1;
    }
}

/// Guarded insertion sort: an element that precedes v[0] goes to the front
/// (the run before it shifts one place right); any other is inserted by the
/// unguarded scan.
fn insertion_sort<T, F: FnMut(&T, &T) -> bool>(v: &mut [T], less: &mut F) {
    for hole in 1..v.len() {
        if less(&v[hole], &v[0]) {
            v[..=hole].rotate_right(1);
        } else {
            unguarded_insert(v, hole, less);
        }
    }
}

/// The value at `hole` moves down past every element it precedes. It stays
/// in the hole's slot, so each comparison is `less(held, v[hole - 1])`.
fn unguarded_insert<T, F: FnMut(&T, &T) -> bool>(v: &mut [T], mut hole: usize, less: &mut F) {
    while less(&v[hole], &v[hole - 1]) {
        v.swap(hole - 1, hole);
        hole -= 1;
    }
}

/// The spec2 2.3 sift with the held value kept in the hole's slot.
fn sift<T, F: FnMut(&T, &T) -> bool>(v: &mut [T], mut hole: usize, less: &mut F) {
    let top = hole;
    let len = v.len();
    loop {
        let mut child = 2 * hole + 2;
        if child >= len {
            break;
        }
        if less(&v[child], &v[child - 1]) {
            child -= 1;
        }
        v.swap(hole, child);
        hole = child;
    }
    if 2 * hole + 2 == len {
        v.swap(hole, len - 1);
        hole = len - 1;
    }
    while hole > top {
        let parent = (hole - 1) / 2;
        if !less(&v[parent], &v[hole]) {
            break;
        }
        v.swap(hole, parent);
        hole = parent;
    }
}

fn heap_sort<T, F: FnMut(&T, &T) -> bool>(v: &mut [T], less: &mut F) {
    let len = v.len();
    if len < 2 {
        return;
    }
    for parent in (0..=(len - 2) / 2).rev() {
        sift(v, parent, less);
    }
    for end in (1..len).rev() {
        v.swap(0, end);
        sift(&mut v[..end], 0, less);
    }
}
