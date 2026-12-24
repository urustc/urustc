//! `unsafe_op_in_unsafe_fn`: an unsafe operation in an unsafe function's
//! body (or one of its closures) outside an explicit `unsafe` block, warn
//! by default in edition 2024; and `ffi_unwind_calls`, allow by default:
//! a call that can let a foreign unwind into a body that can unwind.
//! Typing records the uses in order
//! ([`crate::types::foreign::UnsafeLint`]); each is reported at its
//! node's levels: the function's (its lint parents and its body's inner
//! attributes included), then each attributed node from the body down to
//! the operation. A nested item is a body of its own, whose levels start
//! from its lint parent whatever unsafe block surrounds it.

use super::patterns::{node_levels, parents};
use super::{LResult, Lint, LintError, Linter};
use crate::names::FxMap;
use crate::syntax::NodeId;
use crate::types::foreign::{BodyLint, UnsafeLint};

const UNSAFE_OP: &str = "unsafe operation in unsafe function requires an explicit unsafe block";
const BESIDE_LATE: &str =
    "lifetime arguments for a function that also has late-bound lifetime parameters";
const FFI_FOREIGN: &str = "call to foreign function with FFI-unwind ABI";
const FFI_POINTER: &str = "call to function pointer with FFI-unwind ABI";

/// The parents of the latest reported body's nodes, reused while its
/// uses are reported.
#[derive(Default)]
pub struct Bodies {
    body: Option<((u32, u32), FxMap<u32, u32>)>,
}

/// Reports one use of `kind` at its levels: a warning, or the error
/// under `deny`.
pub fn report(
    linter: &mut Linter<'_>,
    bodies: &mut Bodies,
    kind: BodyLint,
    lint: &UnsafeLint,
) -> LResult<()> {
    let (code, message) = match kind {
        BodyLint::UnsafeOp => (Lint::UnsafeOpInUnsafeFn, UNSAFE_OP),
        BodyLint::FfiUnwind(true) => (Lint::FfiUnwindCalls, FFI_FOREIGN),
        BodyLint::FfiUnwind(false) => (Lint::FfiUnwindCalls, FFI_POINTER),
    };
    let levels = site_levels(linter, bodies, lint)?;
    linter.report(
        &levels,
        code,
        LintError::new(lint.file, lint.offset, message),
    )
}

/// Reports `late_bound_lifetime_arguments` at the first lifetime argument
/// of a use whose function also has late-bound lifetimes: which of the
/// two an argument stands for is not settled.
pub fn lifetimes_beside_late(
    linter: &mut Linter<'_>,
    bodies: &mut Bodies,
    site: &UnsafeLint,
) -> LResult<()> {
    let levels = site_levels(linter, bodies, site)?;
    linter.report(
        &levels,
        Lint::LateBoundLifetimeArguments,
        LintError::new(site.file, site.offset, BESIDE_LATE),
    )
}

/// The levels at a body node: its definition's, then each attributed node
/// from the body down (a deprecated declaration's use shares them).
pub fn site_levels(
    linter: &mut Linter<'_>,
    bodies: &mut Bodies,
    lint: &UnsafeLint,
) -> LResult<super::Levels> {
    let key = (lint.file, lint.root);
    let root = NodeId::from_index(lint.root);
    if bodies.body.as_ref().is_none_or(|b| b.0 != key) {
        let ast = &linter.k.files[lint.file as usize].ast;
        bodies.body = Some((key, parents(ast, root)));
    }
    let parent = &bodies.body.as_ref().expect("the use's body").1;
    node_levels(
        linter,
        lint.def,
        lint.file,
        (root, parent),
        NodeId::from_index(lint.node),
    )
}
