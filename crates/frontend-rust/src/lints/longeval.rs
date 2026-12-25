//! `long_running_const_eval`: how long a hosted unit's constant
//! evaluation may take. rustc counts the turns of loops and the calls,
//! and at two million asks the lint, denied by default, at the item being
//! evaluated: one that allows it goes on for as long as it takes, as the
//! crates Cargo builds with their lints capped do. No program is meant to
//! make [`ENDLESS`] of them, so there an allowed evaluation ends too. (A
//! course unit's evaluation has a fixed number of steps.)

use super::{Level, Lint, chain_level};
use crate::expand::State;
use crate::names::{Crate, NONE};
use crate::syntax::NodeId;

/// The loop turns and calls an evaluation makes before the lint is asked.
pub const TURNS: u64 = 2_000_000;
/// Those after which it is taken for one that never ends, whatever the
/// lint's level: about a minute of evaluation.
const ENDLESS: u64 = 1 << 26;
pub const MESSAGE: &str = "constant evaluation is taking a long time";
pub const RUNAWAY: &str =
    "constant evaluation does not end within its limit of loop turns and calls";

/// Up to how many turns the evaluation of `root`, a unit's number and
/// node, goes on after `turns`, or why it stops at `at`, the loop or call
/// about to take another. (An evaluation of another crate's body, of no
/// file here, is under the crate's own outermost levels.)
#[cold]
pub fn allowance(
    k: &Crate,
    state: &State,
    root: Option<(u32, NodeId)>,
    at: (u32, NodeId),
    turns: u64,
) -> Result<u64, &'static str> {
    if turns >= ENDLESS {
        return Err(RUNAWAY);
    }
    let Some((file, root)) = root else {
        return Ok(ENDLESS);
    };
    let offset = |(file, node): (u32, NodeId)| {
        (k.files.get(file as usize)).map(|source| source.ast.node(node).span.lo)
    };
    let lo = offset((file, root));
    let link = lo.map_or(NONE, |lo| state.link_around(k, file, lo));
    let levels = state.outer_levels(k, lo.map(|_| k.crate_of_file(file)));
    match chain_level(k, state, link, Lint::LongRunningConstEval, levels) {
        Level::Deny | Level::Forbid => return Err(MESSAGE),
        Level::Warn => {
            if let Some(lo) = lo
                && let constant = state.physical(file, lo)
                && (state.long_constants.borrow_mut())
                    .insert(constant, ())
                    .is_none()
            {
                let (file, offset) = match offset(at) {
                    Some(lo) => state.physical(at.0, lo),
                    None => constant,
                };
                crate::diagnostics::locate(&state.files, (file, offset), Some((file, offset)));
                crate::diagnostics::warning_in(
                    Lint::LongRunningConstEval.name(),
                    file,
                    offset,
                    MESSAGE,
                );
            }
        }
        Level::Allow | Level::Expect => {}
    }
    Ok(ENDLESS)
}
