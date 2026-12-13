// SPDX-License-Identifier: Apache-2.0
//! Unstable introsort over byte strings (spec2 section 3): the permutation
//! and comparisons of `sort::sort`. Strings move only as whole values, so
//! each keeps its own storage (a heap buffer and its capacity travel with
//! their content, inline strings stay inline) and nothing is requested or
//! released.

use super::byte_string::ByteString;

pub fn sort(v: &mut [ByteString], mut less: impl FnMut(&ByteString, &ByteString) -> bool) {
    super::sort_move::sort_by_exchanges(v, &mut less);
}
