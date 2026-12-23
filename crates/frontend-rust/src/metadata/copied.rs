//! Which of a provider's concrete functions an optimized client compiles
//! again for its direct calls ([`super::HEAD_COPIED`], PA46), so that its
//! optimizer sees their bodies. The provider's own procedure stays: a
//! function pointer or a vtable takes its address, and an unoptimized
//! client calls it.
//!
//! `#[inline]` asks for it, `#[inline(never)]` and `#[cold]` refuse it.
//! Without a hint, a function is copied when it is small enough that its
//! call costs about what its body does ([`small`]).

use crate::bodies::{Bodies, Rvalue};
use crate::lints::linkage::{HINT_ALWAYS, HINT_COLD, HINT_INLINE, HINT_NEVER};
use crate::types::ty::{TyKind, Types};

/// The most values and blocks an unhinted function's body has.
const VALUES: usize = 24;
const BLOCKS: usize = 8;
/// The most calls it makes.
const CALLS: usize = 3;

/// Whether clients compile body `at` for their direct calls of its
/// function, whose attributes give `hints`.
pub(super) fn copied(types: &Types, b: &Bodies, at: usize, hints: u8) -> bool {
    if hints & (HINT_NEVER | HINT_COLD) != 0 {
        return false;
    }
    hints & (HINT_INLINE | HINT_ALWAYS) != 0 || small(types, b, at)
}

/// Whether the work a client would repeat for body `at` is small: a few
/// values, blocks and calls. A call that passes a function or a closure
/// brings the helper that takes it, and all it calls, into the client,
/// however short the call is.
fn small(types: &Types, b: &Bodies, at: usize) -> bool {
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
        calls <= CALLS && !passed.iter().any(callable)
    })
}
