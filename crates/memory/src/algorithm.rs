// SPDX-License-Identifier: Apache-2.0
//! Merges, stable partition and binary searches over trivially copied values
//! (spec2 section 4), with the comparison and predicate sequences and the
//! scratch requests of the pinned C++ algorithms. The scratch rule and the
//! three merge procedures here are shared with `stable_sort`.
//!
//! Scratch storage is never initialized as a whole: every slot is written
//! (by copying a run into it) before it is read, so it is handled as
//! `MaybeUninit` and read only through the initialized views those copies
//! return.
use std::mem::MaybeUninit;

/// A scratch block acquired by the temporary-buffer rule of spec2 4.1. It is
/// released once, with its original layout, when dropped.
pub(crate) struct Scratch<T> {
    block: Vec<T>,
    size: usize,
}

impl<T> Scratch<T> {
    /// Requests `wanted` elements (capped at PMAX / size_of T) as one block,
    /// and after each failed request ⌈s/2⌉ of them, until one succeeds or a
    /// request for a single element fails. The size obtained may be 0.
    pub(crate) fn acquire(wanted: usize) -> Self {
        let mut size = wanted.min(isize::MAX as usize / size_of::<T>().max(1));
        let mut block = Vec::new();
        while size > 0 {
            if block.try_reserve_exact(size).is_ok() {
                break;
            }
            size = if size == 1 { 0 } else { size.div_ceil(2) };
        }
        Self { block, size }
    }

    /// The obtained slots, none of them initialized.
    pub(crate) fn slots(&mut self) -> &mut [MaybeUninit<T>] {
        &mut self.block.spare_capacity_mut()[..self.size]
    }
}

/// Buffered two-run merge of the sorted runs v[..k] and v[k..] (spec2 4.3).
/// The shorter run (run 1 on a tie) is copied into `buffer`, which must hold
/// it. Run 1 merges forward from the front; run 2 merges backward from the
/// back. An element of run 2 goes first only when it precedes its rival.
pub(crate) fn merge_buffered<T: Copy, F: Fn(&T, &T) -> bool>(
    v: &mut [T],
    k: usize,
    buffer: &mut [MaybeUninit<T>],
    less: &F,
) {
    let len = v.len();
    let second = v[k..].len();
    if k <= second {
        let staged: &[T] = buffer[..k].write_copy_of_slice(&v[..k]);
        let base = v.as_mut_ptr();
        let mut taken = 0;
        let mut next = k;
        let mut out = 0;
        // SAFETY: inside the loop taken < k = staged.len() and k <= next <
        // len, and out = taken + (next - k) < next, so every read and write
        // is inside `staged` or `v`. The output never overtakes the unread
        // part of run 2, and run 1 is read from the buffer. `base` is derived
        // from the exclusive borrow `v`, which is not otherwise used while
        // these accesses and the comparator's borrows happen.
        unsafe {
            while taken < k && next < len {
                let head = base.add(next);
                let held = staged.get_unchecked(taken);
                if less(&*head, held) {
                    *base.add(out) = *head;
                    next += 1;
                } else {
                    *base.add(out) = *held;
                    taken += 1;
                }
                out += 1;
            }
        }
        // When run 2 ran out, the rest of the buffer completes the range;
        // when the buffer ran out, run 2's remainder is already in place.
        v[out..out + (k - taken)].copy_from_slice(&staged[taken..]);
    } else {
        if second == 0 {
            return;
        }
        let staged: &[T] = buffer[..second].write_copy_of_slice(&v[k..]);
        let base = v.as_mut_ptr();
        let mut first_end = k;
        let mut staged_end = second;
        let mut out = len;
        // SAFETY: here k > second >= 1. At the top of each step out =
        // first_end + staged_end with 1 <= first_end <= k and 1 <= staged_end
        // <= second, so after the decrement out < len and the reads at
        // first_end - 1 (in `v`) and staged_end - 1 (in `staged`) are in
        // range. The loop leaves as soon as either count reaches 0. `base` is
        // derived from the exclusive borrow `v`, which is not otherwise used
        // while these accesses and the comparator's borrows happen.
        unsafe {
            loop {
                out -= 1;
                let last = base.add(first_end - 1);
                let held = staged.get_unchecked(staged_end - 1);
                if less(held, &*last) {
                    *base.add(out) = *last;
                    first_end -= 1;
                    if first_end == 0 {
                        break;
                    }
                } else {
                    *base.add(out) = *held;
                    staged_end -= 1;
                    if staged_end == 0 {
                        return;
                    }
                }
            }
        }
        // Run 1 ran out: the remaining buffer prefix goes to the front.
        v[..staged_end].copy_from_slice(&staged[..staged_end]);
    }
}

/// Cut points of spec2 4.3 for merging v[..k] with v[k..]: the longer run is
/// halved and the other is searched for the halving element.
fn cuts<T, F: Fn(&T, &T) -> bool>(v: &[T], k: usize, less: &F) -> (usize, usize) {
    let first = k;
    let second = v.len() - k;
    if first > second {
        let cut1 = first / 2;
        (cut1, k + lower_bound(&v[k..], &v[cut1], less))
    } else {
        let cut2 = k + second / 2;
        (upper_bound(&v[..k], &v[cut2], less), cut2)
    }
}

/// Brings range[mid..] before range[..mid] (spec2 4.3): through the buffer
/// as the right piece when the left is longer and the right fits, else as
/// the left piece when it fits, else in place.
fn rotate_adaptive<T: Copy>(range: &mut [T], mid: usize, buffer: &mut [MaybeUninit<T>]) {
    let left = mid;
    let right = range.len() - mid;
    if left > right && right <= buffer.len() {
        if right > 0 {
            let staged: &[T] = buffer[..right].write_copy_of_slice(&range[mid..]);
            range.copy_within(..mid, right);
            range[..right].copy_from_slice(staged);
        }
    } else if left <= buffer.len() {
        if left > 0 {
            let staged: &[T] = buffer[..left].write_copy_of_slice(&range[..mid]);
            range.copy_within(mid.., 0);
            range[right..].copy_from_slice(staged);
        }
    } else {
        range.rotate_left(mid);
    }
}

/// Bounded-buffer merge of v[..k] and v[k..] with whatever buffer was
/// obtained (spec2 4.3): the buffered merge once either run fits, otherwise
/// cut, rotate and merge both sides, the left one first.
pub(crate) fn merge_adaptive<T: Copy, F: Fn(&T, &T) -> bool>(
    v: &mut [T],
    k: usize,
    buffer: &mut [MaybeUninit<T>],
    less: &F,
) {
    let second = v[k..].len();
    if k <= buffer.len() || second <= buffer.len() {
        merge_buffered(v, k, buffer, less);
        return;
    }
    let (cut1, cut2) = cuts(v, k, less);
    rotate_adaptive(&mut v[cut1..cut2], k - cut1, buffer);
    let middle = cut1 + (cut2 - k);
    let (left, right) = v.split_at_mut(middle);
    merge_adaptive(left, cut1, buffer, less);
    merge_adaptive(right, cut2 - middle, buffer, less);
}

/// Bufferless merge of v[..k] and v[k..] (spec2 4.3).
pub(crate) fn merge_without_buffer<T: Copy, F: Fn(&T, &T) -> bool>(
    v: &mut [T],
    k: usize,
    less: &F,
) {
    let second = v[k..].len();
    if k == 0 || second == 0 {
        return;
    }
    if k + second == 2 {
        if less(&v[1], &v[0]) {
            v.swap(0, 1);
        }
        return;
    }
    let (cut1, cut2) = cuts(v, k, less);
    v[cut1..cut2].rotate_left(k - cut1);
    let middle = cut1 + (cut2 - k);
    let (left, right) = v.split_at_mut(middle);
    merge_without_buffer(left, cut1, less);
    merge_without_buffer(right, cut2 - middle, less);
}

/// std::inplace_merge of the sorted runs values[..middle] and
/// values[middle..].
pub fn inplace_merge<T: Copy>(values: &mut [T], middle: usize, less: impl Fn(&T, &T) -> bool) {
    let second = values[middle..].len();
    if middle == 0 || second == 0 {
        return;
    }
    let wanted = middle.min(second);
    let mut scratch = Scratch::acquire(wanted);
    let buffer = scratch.slots();
    if buffer.len() == wanted {
        merge_buffered(values, middle, buffer, &less);
    } else if buffer.is_empty() {
        merge_without_buffer(values, middle, &less);
    } else {
        merge_adaptive(values, middle, buffer, &less);
    }
}

/// The first index whose element `value` does not follow: the first i with
/// `!less(v[i], value)`, found by halving.
pub fn lower_bound<T, U: ?Sized>(v: &[T], value: &U, less: &impl Fn(&T, &U) -> bool) -> usize {
    let mut first = 0;
    let mut len = v.len();
    while len > 0 {
        let half = len / 2;
        let mid = first + half;
        debug_assert!(mid < v.len());
        // SAFETY: first + len <= v.len() throughout: it starts equal, a step
        // right keeps the sum and a step left lowers len. mid = first + half
        // with half < len, so mid < v.len().
        let probe = unsafe { v.get_unchecked(mid) };
        if less(probe, value) {
            first = mid + 1;
            len -= half + 1;
        } else {
            len = half;
        }
    }
    first
}

/// The first index whose element `value` precedes: the first i with
/// `less(value, v[i])`, found by halving.
pub fn upper_bound<T>(v: &[T], value: &T, less: &impl Fn(&T, &T) -> bool) -> usize {
    let mut first = 0;
    let mut len = v.len();
    while len > 0 {
        let half = len / 2;
        let mid = first + half;
        debug_assert!(mid < v.len());
        // SAFETY: as in lower_bound, first + len <= v.len() throughout and
        // mid < first + len.
        let probe = unsafe { v.get_unchecked(mid) };
        if less(value, probe) {
            len = half;
        } else {
            first = mid + 1;
            len -= half + 1;
        }
    }
    first
}

/// std::stable_partition: the elements for which `pred` holds move before
/// the others, both groups keeping their order. Returns their count. `pred`
/// is called exactly once per element.
pub fn stable_partition<T: Copy>(v: &mut [T], pred: impl Fn(&T) -> bool) -> usize {
    let Some(first) = v.iter().position(|item| !pred(item)) else {
        return v.len();
    };
    let rest = &mut v[first..];
    let mut scratch = Scratch::acquire(rest.len());
    first + partition_adaptive(rest, scratch.slots(), &pred)
}

/// Partition of a range whose first element is known to fail `pred` (it is
/// not tested again), with whatever buffer was obtained (spec2 4.5).
fn partition_adaptive<T: Copy, P: Fn(&T) -> bool>(
    v: &mut [T],
    buffer: &mut [MaybeUninit<T>],
    pred: &P,
) -> usize {
    let len = v.len();
    if len == 1 {
        return 0;
    }
    if len <= buffer.len() {
        let base = v.as_mut_ptr();
        let parked_base = buffer.as_mut_ptr().cast::<T>();
        let mut kept = 0;
        let mut parked = 1;
        // SAFETY: len <= buffer.len(). At the top of each step kept + parked
        // = i with parked >= 1, so kept < i < len (a passing element moves to
        // a slot already read) and parked < len (the next buffer slot). At
        // the end kept + parked = len, every buffer slot below parked has
        // been written, and the copy fills exactly v[kept..len] from it.
        // `base` and `parked_base` come from the exclusive borrows `v` and
        // `buffer`, which are disjoint and not otherwise used meanwhile.
        unsafe {
            parked_base.write(*base);
            for i in 1..len {
                let item = base.add(i);
                if pred(&*item) {
                    *base.add(kept) = *item;
                    kept += 1;
                } else {
                    parked_base.add(parked).write(*item);
                    parked += 1;
                }
            }
            std::ptr::copy_nonoverlapping(parked_base, base.add(kept), parked);
        }
        return kept;
    }
    let middle = len / 2;
    let left_split = partition_adaptive(&mut v[..middle], buffer, pred);
    let mut right_split = middle
        + v[middle..]
            .iter()
            .position(|item| !pred(item))
            .unwrap_or(len - middle);
    if right_split != len {
        right_split += partition_adaptive(&mut v[right_split..], buffer, pred);
    }
    v[left_split..right_split].rotate_left(middle - left_split);
    left_split + (right_split - middle)
}

/// Whether `value` is present in the sorted `values`: the lower-bound
/// halving with `<`, then one test that the found element is not above it.
pub fn binary_search<T: Ord>(values: &[T], value: &T) -> bool {
    let index = lower_bound(values, value, &|item: &T, value: &T| item < value);
    index < values.len() && !(value < &values[index])
}

/// std::unique: collapses each run of equal adjacent elements to its first
/// element and returns the new length. The caller truncates; elements past
/// the returned length are left as the procedure leaves them.
pub fn unique<T: Copy + PartialEq>(values: &mut [T]) -> usize {
    let n = values.len();
    let Some(mut write) = values.windows(2).position(|pair| pair[0] == pair[1]) else {
        return n;
    };
    for read in write + 2..n {
        if values[write] != values[read] {
            write += 1;
            values[write] = values[read];
        }
    }
    write + 1
}
