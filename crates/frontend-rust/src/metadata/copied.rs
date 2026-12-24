//! Which of a provider's concrete functions an optimized client compiles
//! again for its direct calls ([`super::HEAD_COPIED`]), so that its
//! optimizer sees their bodies. The provider's own procedure stays: a
//! function pointer or a vtable takes its address, and an unoptimized
//! client calls it.
//!
//! `#[inline(always)]` and `#[inline]` ask for it, `#[inline(never)]`
//! refuses it. Without a hint, a function is copied when it is small enough
//! that its call costs about what its body does ([`small`]).
//!
//! A `#[cold]` function is meant to stay out of the way of the code around
//! its call, and is copied only when no call is left in it. The usual one is
//! empty: its call marks a rare path, and would cost more there than
//! anything it stands for, since every value that lives across it goes to
//! memory.

use crate::bodies::{Bodies, Rvalue};
use crate::lints::linkage::{HINT_ALWAYS, HINT_COLD, HINT_INLINE, HINT_NEVER};
use crate::types::ty::{TyKind, Types};

/// The most values and blocks an unhinted function's body has.
const VALUES: usize = 24;
const BLOCKS: usize = 8;
/// The most calls it makes, when it is not cold.
const CALLS: usize = 3;

/// Whether clients compile body `at` for their direct calls of its
/// function, whose attributes give `hints`.
pub(super) fn copied(types: &Types, b: &Bodies, at: usize, hints: u8) -> bool {
    let has = |hint| hints & hint != 0;
    if has(HINT_NEVER) || has(HINT_ALWAYS) {
        return !has(HINT_NEVER);
    }
    match has(HINT_COLD) {
        true => small(types, b, at, 0),
        false => has(HINT_INLINE) || small(types, b, at, CALLS),
    }
}

/// Whether the work a client would repeat for body `at` is small: a few
/// values and blocks, and `most` calls. A call that passes a function or a closure
/// brings the helper that takes it, and all it calls, into the client,
/// however short the call is.
fn small(types: &Types, b: &Bodies, at: usize, most: usize) -> bool {
    let [_, values, _, blocks, _] = b.ranges(at);
    if values.len() > VALUES || blocks.len() > BLOCKS {
        return false;
    }
    let callable = |&value: &u32| {
        matches!(
            types.kind(b.values[values.start + value as usize].ty),
            TyKind::FnItem { .. } | TyKind::Closure { .. } | TyKind::Function { .. }
        )
    };
    let mut calls = 0;
    b.values[values.clone()].iter().all(|v| {
        let Rvalue::Call { args, .. } = v.rvalue else {
            return true;
        };
        calls += 1;
        let first = args as usize + 1;
        let passed = &b.args[first..first + b.args[args as usize] as usize];
        calls <= most && !passed.iter().any(callable)
    })
}
