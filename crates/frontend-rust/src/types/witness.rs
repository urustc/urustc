//! What a generated body's suspensions hold, and the auto trait goals
//! that wait for it.
//!
//! A future is `Send` when its captures are and everything one of its
//! suspensions holds is (rustc's `mir_coroutine_witnesses`): an `Rc` live
//! across an `.await` makes it `!Send`, one dropped before does not. What
//! is live is known once BodyIR is built and its destruction planned
//! ([`crate::frames::witnesses`]), after typing. A goal whose proof met a
//! generated body without its witnesses holds until then, as one that met
//! a closure before its captures ([`super::capture::Owed`]), and is proved
//! again with them by the same solver, under the same assumptions
//! (rustc's `check_coroutine_obligations`).

use super::autotraits::Leak;
use super::traits::TraitRef;
use super::ty::{List, TyId};
use super::{Cx, TResult, Typed};
use crate::expand::Expanded;

/// A goal that waits for witnesses, and what its body assumes.
pub struct Waiting {
    pub goal: Leak,
    pub env: Vec<TraitRef>,
}

/// The waiting goals of a crate, with the context that proves them.
pub struct Held<'a> {
    cx: Cx<'a>,
}

impl<'a> Held<'a> {
    /// Keeps `cx`, its records moved to the crate's [`Typed`], when goals
    /// wait.
    pub(super) fn of(cx: Cx<'_>, expanded: &'a Expanded) -> Option<Held<'a>> {
        // (The deprecation reports end with typing, and borrow from it.)
        let owed = &cx.closure_owed;
        (!owed.held.is_empty() || !owed.results.is_empty()).then(|| Held {
            cx: Cx {
                k: &expanded.krate,
                expansion: &expanded.state,
                deprecated: None,
                ..cx
            },
        })
    }

    /// Proves the waiting goals, now that the crate's generated bodies
    /// state their witnesses in `typed`: the first failure, by position.
    pub fn check(mut self, typed: &mut Typed) -> TResult<()> {
        let cx = &mut self.cx;
        std::mem::swap(&mut cx.out, typed);
        cx.out.swap_records();
        // Proofs of the types BodyIR and the later phases interned since
        // start afresh.
        cx.auto_frontiers = Default::default();
        cx.proofs = Default::default();
        let checked = cx.check_held();
        cx.out.swap_records();
        std::mem::swap(&mut cx.out, typed);
        checked
    }
}

impl Cx<'_> {
    /// [`Held::check`]'s proofs.
    fn check_held(&mut self) -> TResult<()> {
        let mut first: Option<((u32, u32), super::TypeError)> = None;
        let results = std::mem::take(&mut self.closure_owed.results);
        if let (Some(e), _) = self.keep_results(results)? {
            first = Some(((e.file, e.offset), e));
        }
        for Waiting { goal: g, env } in std::mem::take(&mut self.closure_owed.held) {
            if !self.holds_settled(&g, &env)? {
                let at = (g.error.file, g.error.offset);
                if first.as_ref().is_none_or(|&(f, _)| at < f) {
                    first = Some((at, g.error));
                }
            }
        }
        first.map_or(Ok(()), |(_, error)| Err(error))
    }

    /// The components of closure `id` under `targs` in an auto trait's
    /// proof: its environment's fields, and what the suspensions of a
    /// generated body hold. One that is not stated yet holds for now (a
    /// wait, not settled).
    pub(super) fn closure_components(&mut self, id: u32, targs: List) -> Vec<TyId> {
        let types = &mut self.out.types;
        let shape = types.closures[id as usize];
        let mut parts = Vec::new();
        let mut stated = shape.copy_fields;
        if stated {
            let fields = types.closure_fields(id, targs);
            parts.extend_from_slice(types.list(fields));
        }
        if stated && shape.generated.is_some() {
            match types.closure_witnesses(id, targs) {
                Some(held) => parts.extend_from_slice(types.list(held)),
                None => stated = false,
            }
        }
        self.closure_owed.waits += u32::from(!stated);
        parts
    }
}

/// Takes the records the rest of compilation reads from `cx`.
pub(super) fn release(cx: &mut Cx<'_>) -> Typed {
    let out = Typed::hollow(cx.k, cx.platform());
    let mut out = std::mem::replace(&mut cx.out, out);
    // The records are the typed crate's from here on; the placeholder
    // they replace is the next ones under construction.
    out.swap_records();
    out.refs = std::mem::take(&mut cx.refs);
    out
}
