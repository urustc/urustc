// SPDX-License-Identifier: Apache-2.0
//! Binary heap maintenance over trivially copied values, ordered by the
//! caller's `less`, and the sift procedure that the introsort heap fallback
//! shares (spec2 2.3). Heap order means `less(v[parent], v[child])` is false
//! for every edge; the children of position h are 2h+1 and 2h+2. Callers pass
//! `a > b` to keep a min-heap.
//!
//! Every index the loops use is bounded by the slice length through index
//! arithmetic alone, whatever the comparator returns, so the loops carry no
//! bound test in release builds; debug-assertion builds check the hole.

/// Moves the hole at `hole` up toward `top` while its parent precedes `x`,
/// then stores `x` in the hole. The `hole > top` test comes first, so the
/// comparator is not called once the hole reaches `top`.
///
/// # Safety
/// `hole < v.len()`, so the hole and every parent above it index inside
/// `v`.
unsafe fn ascend<T: Copy>(
    v: &mut [T],
    mut hole: usize,
    top: usize,
    x: T,
    less: &mut impl FnMut(T, T) -> bool,
) {
    debug_assert!(hole < v.len(), "heap hole outside its range");
    let base = v.as_mut_ptr();
    // SAFETY: hole < v.len() on entry (caller contract), and every step moves
    // the hole to parent = (hole - 1) / 2, which is below the current hole,
    // so each read of the parent and each store into the hole stays inside
    // `v`. `base` is derived from the exclusive borrow `v`, which is not
    // otherwise used while these accesses happen; T is Copy, so the moves
    // are copies.
    unsafe {
        while hole > top {
            let parent = (hole - 1) / 2;
            let above = *base.add(parent);
            if !less(above, x) {
                break;
            }
            *base.add(hole) = above;
            hole = parent;
        }
        *base.add(hole) = x;
    }
}

/// Sift of spec2 2.3 over the whole of `v` (its length is L): the hole at
/// `hole` descends to a leaf, always taking the right child unless it
/// precedes the left one, takes a lone left child, then ascends to the
/// original hole position while the parent precedes `x`, and receives `x`.
///
/// # Safety
/// `hole < v.len()`, so the hole and every child that the descent tests
/// against `v.len()` index inside `v`.
pub(crate) unsafe fn sift<T: Copy>(
    v: &mut [T],
    mut hole: usize,
    x: T,
    less: &mut impl FnMut(T, T) -> bool,
) {
    debug_assert!(hole < v.len(), "heap hole outside its range");
    let top = hole;
    let len = v.len();
    let base = v.as_mut_ptr();
    // SAFETY: the descent runs only while right = 2 * hole + 2 < len, so the
    // right child, the left child (right - 1) and the hole (below both) are
    // inside `v`. The lone-child step runs only when 2 * hole + 2 == len, so
    // the hole and its left child len - 1 are inside `v`. `base` is derived
    // from the exclusive borrow `v`, which is not otherwise used meanwhile;
    // T is Copy, so the moves are copies. For a sized T, len is at most
    // isize::MAX, so 2 * hole + 2 cannot wrap; for a zero-sized T every
    // access is a zero-byte access.
    unsafe {
        loop {
            let mut child = 2 * hole + 2;
            if child >= len {
                break;
            }
            if less(*base.add(child), *base.add(child - 1)) {
                child -= 1;
            }
            *base.add(hole) = *base.add(child);
            hole = child;
        }
        if 2 * hole + 2 == len {
            *base.add(hole) = *base.add(len - 1);
            hole = len - 1;
        }
    }
    // SAFETY: the hole is either the caller's (below len by contract) or a
    // child position, which the descent kept below len.
    unsafe { ascend(v, hole, top, x, less) };
}

/// std::push_heap: the new element is the last one. The slice must not be
/// empty (indexing panics on an empty slice).
pub fn push_heap<T: Copy>(values: &mut [T], mut less: impl FnMut(T, T) -> bool) {
    let last = values.len().wrapping_sub(1);
    let x = values[last];
    // SAFETY: the indexing above succeeded, so last < values.len().
    unsafe { ascend(values, last, 0, x, &mut less) };
}

/// std::pop_heap: moves the root to the end and restores the heap over the
/// first n - 1 elements. Slices of length 0 or 1 are left alone.
pub fn pop_heap<T: Copy>(values: &mut [T], mut less: impl FnMut(T, T) -> bool) {
    let n = values.len();
    if n <= 1 {
        return;
    }
    let x = values[n - 1];
    values[n - 1] = values[0];
    // SAFETY: n >= 2, so the hole 0 is inside the n - 1 elements sifted.
    unsafe { sift(&mut values[..n - 1], 0, x, &mut less) };
}
