// SPDX-License-Identifier: Apache-2.0
//! Stable merge sort (spec2 4.2 and 4.4): the comparisons, element moves and
//! scratch requests of the pinned C++ `std::stable_sort`.
//!
//! One scratch block of ⌈n/2⌉ elements is requested (halving after each
//! failed request). With the whole block the two halves are merge-sorted
//! through it and merged; with none the sort works in place; with part of it
//! the sort recurses until the pieces fit. The scratch is never initialized
//! as a whole: each merge pass writes every slot of its range before the next
//! pass reads it.
use super::algorithm::{Scratch, merge_adaptive, merge_buffered, merge_without_buffer};
use super::sort::insertion_sort;
use std::mem::MaybeUninit;

/// Block length of the chunked insertion sort that starts a buffered merge
/// sort.
const CHUNK: usize = 7;
/// Ranges shorter than this are insertion-sorted by the in-place sort.
const INSERTION_LIMIT: usize = 15;

pub fn stable_sort<T: Copy>(v: &mut [T], less: impl Fn(&T, &T) -> bool) {
    let n = v.len();
    if n == 0 {
        return;
    }
    let half = n.div_ceil(2);
    let mut scratch = Scratch::acquire(half);
    let buffer = scratch.slots();
    if buffer.len() == half {
        let (left, right) = v.split_at_mut(half);
        merge_sort_with_buffer(left, buffer, &less);
        merge_sort_with_buffer(right, buffer, &less);
        merge_buffered(v, half, buffer, &less);
    } else if buffer.is_empty() {
        inplace_sort(v, &less);
    } else {
        bounded_sort(v, buffer, &less);
    }
}

/// Sort without scratch: insertion sort below 15 elements, otherwise both
/// halves (split at ⌊L/2⌋) and a bufferless merge.
fn inplace_sort<T: Copy, F: Fn(&T, &T) -> bool>(v: &mut [T], less: &F) {
    if v.len() < INSERTION_LIMIT {
        insertion_sort(v, &mut |a, b| less(&a, &b));
        return;
    }
    let middle = v.len() / 2;
    let (left, right) = v.split_at_mut(middle);
    inplace_sort(left, less);
    inplace_sort(right, less);
    merge_without_buffer(v, middle, less);
}

/// Sort with a buffer shorter than half the range: split at ⌈L/2⌉, recurse
/// while the halves do not fit, and merge with the bounded-buffer merge.
fn bounded_sort<T: Copy, F: Fn(&T, &T) -> bool>(
    v: &mut [T],
    buffer: &mut [MaybeUninit<T>],
    less: &F,
) {
    let middle = v.len().div_ceil(2);
    let (left, right) = v.split_at_mut(middle);
    if middle > buffer.len() {
        bounded_sort(left, buffer, less);
        bounded_sort(right, buffer, less);
        merge_adaptive(v, middle, buffer, less);
    } else {
        merge_sort_with_buffer(left, buffer, less);
        merge_sort_with_buffer(right, buffer, less);
        merge_buffered(v, middle, buffer, less);
    }
}

/// Buffered merge sort of `v` through at least v.len() scratch slots:
/// insertion-sorted blocks of 7, then pairs of merge passes (into the
/// scratch, then back) with the run length doubling after each pass.
fn merge_sort_with_buffer<T: Copy, F: Fn(&T, &T) -> bool>(
    v: &mut [T],
    buffer: &mut [MaybeUninit<T>],
    less: &F,
) {
    let len = v.len();
    let buffer = &mut buffer[..len];
    for chunk in v.chunks_mut(CHUNK) {
        insertion_sort(chunk, &mut |a, b| less(&a, &b));
    }
    let mut step = CHUNK;
    while step < len {
        // SAFETY: `buffer` has exactly len slots and is a separate borrow
        // from `v`, so its pointer is valid for len writes that overlap no
        // element of `v`.
        unsafe { merge_pass(v, buffer.as_mut_ptr().cast::<T>(), step, less) };
        step *= 2;
        // SAFETY: the merge pass just wrote every one of the len slots.
        let staged: &[T] = unsafe { buffer.assume_init_ref() };
        // SAFETY: `v` has len elements and is a separate borrow from
        // `buffer`, so its pointer is valid for len writes that overlap no
        // slot of `staged`.
        unsafe { merge_pass(staged, v.as_mut_ptr(), step, less) };
        step *= 2;
    }
}

/// Merges each window of two runs of length `step` from `source` into the
/// same positions at `out`. The last window may hold one short run, or a
/// short second run.
///
/// # Safety
/// `out` is valid for `source.len()` writes and overlaps no element of
/// `source`.
unsafe fn merge_pass<T: Copy, F: Fn(&T, &T) -> bool>(
    source: &[T],
    out: *mut T,
    step: usize,
    less: &F,
) {
    let len = source.len();
    let mut start = 0;
    while start < len {
        let middle = start + step.min(len - start);
        let end = middle + step.min(len - middle);
        // SAFETY: end <= len, so out + start is valid for the end - start
        // writes of this window and overlaps neither run (caller contract).
        unsafe {
            merge_runs(
                &source[start..middle],
                &source[middle..end],
                out.add(start),
                less,
            )
        };
        start = end;
    }
}

/// Stable merge of run `a` then run `b` into `out`: b's head goes first only
/// when it precedes a's head; then the remainder is copied.
///
/// # Safety
/// `out` is valid for `a.len() + b.len()` writes and overlaps neither run.
unsafe fn merge_runs<T: Copy, F: Fn(&T, &T) -> bool>(a: &[T], b: &[T], mut out: *mut T, less: &F) {
    let mut i = 0;
    let mut j = 0;
    while i < a.len() && j < b.len() {
        let item = if less(&b[j], &a[i]) {
            j += 1;
            b[j - 1]
        } else {
            i += 1;
            a[i - 1]
        };
        // SAFETY: out is the caller's pointer advanced by i + j - 1 places,
        // below a.len() + b.len().
        unsafe {
            out.write(item);
            out = out.add(1);
        }
    }
    let (rest_a, rest_b) = (&a[i..], &b[j..]);
    // SAFETY: rest_a.len() + rest_b.len() slots remain valid at out, and
    // neither run overlaps them.
    unsafe {
        std::ptr::copy_nonoverlapping(rest_a.as_ptr(), out, rest_a.len());
        std::ptr::copy_nonoverlapping(rest_b.as_ptr(), out.add(rest_a.len()), rest_b.len());
    }
}

/// A vector's three words, moved as an opaque bit copy. Being `MaybeUninit`,
/// a copy carries every byte, pointer provenance included.
#[derive(Clone, Copy)]
#[repr(transparent)]
struct VectorBits(MaybeUninit<[usize; 3]>);

/// # Safety
/// less must not panic, may only read the vectors it is given and must be a
/// strict weak ordering. Every vector owns its storage exclusively, and the
/// slice is not otherwise accessed during the call.
pub unsafe fn stable_sort_vectors<T>(v: &mut [Vec<T>], less: impl Fn(&Vec<T>, &Vec<T>) -> bool) {
    const {
        assert!(size_of::<Vec<T>>() == size_of::<VectorBits>());
        assert!(align_of::<Vec<T>>() == align_of::<VectorBits>());
    }
    let len = v.len();
    // SAFETY: VectorBits has the size and alignment of Vec<T> (asserted
    // above) and accepts any bytes, so the exclusive borrow of len vectors
    // can be viewed as len VectorBits; `v` is not used while the view lives.
    let bits: &mut [VectorBits] =
        unsafe { std::slice::from_raw_parts_mut(v.as_mut_ptr().cast::<VectorBits>(), len) };
    stable_sort(bits, |a, b| {
        // SAFETY: the sort only compares bit copies of the caller's vectors,
        // taken from the slice, from scratch slots it wrote, or held aside.
        // Each is a valid Vec<T> whose storage stays owned by the slice for
        // the whole call; the comparator only reads through these shared
        // borrows, so no copy is mutated or dropped. When the sort returns
        // the slice holds each original vector exactly once (a
        // permutation), and the comparator cannot panic out midway.
        unsafe {
            less(
                &*std::ptr::from_ref(a).cast::<Vec<T>>(),
                &*std::ptr::from_ref(b).cast::<Vec<T>>(),
            )
        }
    });
}

/// A row whose first word is the sole group sort key. Payload never takes part
/// in comparisons.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct U32Keyed<T> {
    pub key: u32,
    pub payload: T,
}

/// Sort groups by their leading key, descending, without breaking a group.
/// Empty groups have no key. Real relocation groups have one or more rows.
pub fn stable_sort_groups_descending<T>(groups: &mut [Vec<U32Keyed<T>>]) {
    // SAFETY: the exclusive borrow covers the owned vectors for the whole
    // sort. The comparator borrows the first row, compares only integer keys
    // (or the absent key for an empty group), and cannot panic or view the
    // slice. That is a strict weak ordering, including ties.
    unsafe {
        stable_sort_vectors(groups, |a, b| {
            a.first().map(|x| x.key) > b.first().map(|x| x.key)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algorithm::{merge_adaptive, merge_without_buffer};

    #[test]
    fn retained_group_sort_is_stable_and_keeps_each_allocation() {
        let mut groups: Vec<_> = (0..73)
            .map(|group| {
                if group == 30 {
                    return Vec::new();
                }
                vec![
                    U32Keyed {
                        key: group % 9,
                        payload: group,
                    },
                    U32Keyed {
                        key: 999,
                        payload: group,
                    },
                ]
            })
            .collect();
        let mut expected: Vec<_> = groups
            .iter()
            .map(|rows| (rows.first().map(|row| row.key), rows.as_ptr(), rows.len()))
            .collect();
        expected.sort_by_key(|row| std::cmp::Reverse(row.0));
        stable_sort_groups_descending(&mut groups);
        for (group, (key, start, len)) in groups.iter().zip(expected) {
            assert_eq!(group.as_ptr(), start, "the original vector moved");
            assert_eq!(group.len(), len);
            assert_eq!(group.first().map(|row| row.key), key);
            if len != 0 {
                assert_eq!(group[0].payload, group[1].payload);
            }
        }
    }

    /// The scratch-shortage paths that an allocation failure selects (no
    /// buffer: the in-place sort and bufferless merge; part of a buffer: the
    /// bounded sort and adaptive merge), driven directly with comparators that
    /// are not orderings: every index stays inside (Miri), and the slice ends
    /// as a permutation, whether the sort returns or panics.
    #[test]
    fn short_scratch_paths_with_invalid_comparators_stay_inside() {
        use std::cell::Cell;
        use std::panic::{AssertUnwindSafe, catch_unwind};
        let state = Cell::new(0x9e37_79b9_7f4a_7c15u64);
        let rnd = || {
            let mut x = state.get();
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            state.set(x);
            x
        };
        let calls = Cell::new(0u32);
        let less = |mode: u32, a: &u64, b: &u64| -> bool {
            calls.set(calls.get() + 1);
            match mode {
                0 => true,
                1 => rnd() & 1 == 0,
                2 => calls.get() % 3 != 1,
                _ => a < b,
            }
        };
        for len in 0..if cfg!(miri) { 34u64 } else { 48 } {
            for mode in 0..4 {
                let orig: Vec<u64> = (0..len).map(|k| (k * 7919) % 13).collect();
                let mut runs: Vec<Vec<u64>> = Vec::new();
                let mut v = orig.clone();
                let _ = catch_unwind(AssertUnwindSafe(|| {
                    inplace_sort(&mut v, &|a: &u64, b: &u64| less(mode, a, b))
                }));
                runs.push(v);
                let half = (len as usize).div_ceil(2);
                for size in [1, 2, 3, half / 2, half.saturating_sub(1)] {
                    if size == 0 || size >= half {
                        continue;
                    }
                    let mut buffer = vec![MaybeUninit::<u64>::uninit(); size];
                    let mut v = orig.clone();
                    let _ = catch_unwind(AssertUnwindSafe(|| {
                        bounded_sort(&mut v, &mut buffer, &|a: &u64, b: &u64| less(mode, a, b))
                    }));
                    runs.push(v);
                    let mut m = orig.clone();
                    let k = m.len() / 3;
                    merge_adaptive(&mut m, k, &mut buffer, &|a: &u64, b: &u64| less(mode, a, b));
                    runs.push(m);
                }
                let mut m = orig.clone();
                let k = m.len() / 2;
                merge_without_buffer(&mut m, k, &|a: &u64, b: &u64| less(mode, a, b));
                runs.push(m);
                let mut sorted_orig = orig.clone();
                sorted_orig.sort_unstable();
                for mut run in runs {
                    run.sort_unstable();
                    assert_eq!(
                        run, sorted_orig,
                        "not a permutation (length {len}, mode {mode})"
                    );
                }
            }
        }
    }
}
