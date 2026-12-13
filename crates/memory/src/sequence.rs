// SPDX-License-Identifier: Apache-2.0
//! Range construction, assignment and end insertion of trivially copied
//! vectors (spec2 section 5). Each leaves the vector unchanged and returns
//! `BadAlloc` when its one request fails.

use super::BadAlloc;
use super::vector;

/// A new vector holding `items`, with capacity exactly `items.len()`: one
/// request when the length is non-zero, none otherwise.
pub fn copy<T: Copy>(items: &[T]) -> Result<Vec<T>, BadAlloc> {
    let mut values = Vec::new();
    values
        .try_reserve_exact(items.len())
        .map_err(|_| BadAlloc)?;
    values.extend_from_slice(items);
    Ok(values)
}

/// Replaces the contents with `items`. Storage too small is replaced by an
/// exact-capacity copy (the old block is released after the new request);
/// otherwise the contents are overwritten in place and the capacity is kept.
pub fn assign<T: Copy>(values: &mut Vec<T>, items: &[T]) -> Result<(), BadAlloc> {
    vector::assign_copy(values, items)
}

/// Appends `items`. Without room the capacity becomes len + max(len, added),
/// requested exactly; the old block is released after the new request.
pub fn insert<T: Copy>(values: &mut Vec<T>, items: &[T]) -> Result<(), BadAlloc> {
    vector::insert_copy(values, items)
}
