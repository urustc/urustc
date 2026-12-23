//! Trait aliases (`#![feature(trait_alias)]`, PA21 `assoc-bounds/
//! alias`): `trait BC = B + C;` is a trait without members whose bounds
//! (and `where Self: ..` clauses) are its supertraits. A bound naming it
//! assumes it, so its supertraits elaborate as any trait's; a goal
//! naming it holds where each of its bounds holds for the goal's `Self`
//! (rustc expands the alias at its uses), in a body's solver and in a
//! declaration's proofs. Nothing implements an alias.
//!
//! The reference's profile (probes `/tmp/l131/A/probes/al*.rs`, `g.rs`
//! variants): an alias with no parameters whose bounds are trait paths
//! (arguments, associated equalities, `Copy`, `Sized`); a lifetime
//! bound, a `for<..>` bound, an alias bound or a parameter is "trait alias
//! contract expansion is not implemented for all consumers and export"
//! at the item.

use super::infer::T;
use super::solve::Outcome;
use super::traits::TraitRef;
use super::{Cx, TResult, TypeError};
use crate::names::Ns;
use crate::syntax::{ItemKind, Kind, NodeId};

const UNSUPPORTED: &str =
    "trait alias contract expansion is not implemented for all consumers and export";
/// An opaque type's bound naming an alias (`-> impl X`), at its path.
pub(super) const OPAQUE_ALIAS: &str = "trait aliases require a complete clause consumer";
/// A supertrait naming an alias (`trait Y: X {}`), at its path.
const SUPER_ALIAS: &str = "trait alias clauses require a closed canonical graph";

impl Cx<'_> {
    /// Links alias `def`'s declaration `at` to its `Self` (the next
    /// definition: an alias's `Self` lists no members).
    pub(super) fn link_alias_self(&mut self, def: u32, at: u32) {
        let self_def = def + 1;
        self.out.traits.decls[at as usize].self_def = self_def;
        self.out.traits.of_self.insert(self_def, at);
    }

    /// Rejects an alias outside the profile, at its item.
    pub(super) fn check_trait_alias(&self, def: u32) -> TResult<()> {
        let (file, node, item) = self.item_of(def);
        let ItemKind::Trait { bounds, .. } = item.kind else {
            return Ok(());
        };
        let ast = &self.k.files[file as usize].ast;
        let mut supported = ast.list(item.generics).is_empty();
        for &raw in ast.list(bounds) {
            let Kind::Bound {
                value,
                has_binder,
                maybe,
                ..
            } = ast.node(NodeId::from_index(raw)).kind
            else {
                continue;
            };
            let alias = self
                .reference(file, value, Ns::Type)
                .is_some_and(|d| self.is_trait_alias(d));
            if self.is_lifetime(file, value) || has_binder || alias && !maybe {
                supported = false;
            }
        }
        match supported {
            true => Ok(()),
            false => Err(TypeError::new(file, self.span(file, node).lo, UNSUPPORTED)),
        }
    }

    /// Rejects trait `def`'s supertrait naming an alias, at its path.
    pub(super) fn check_alias_supertraits(&self, def: u32) -> TResult<()> {
        let (file, _, item) = self.item_of(def);
        let ItemKind::Trait { bounds, .. } = item.kind else {
            return Ok(());
        };
        let ast = &self.k.files[file as usize].ast;
        for &raw in ast.list(bounds) {
            if let Kind::Bound {
                value,
                maybe: false,
                ..
            } = ast.node(NodeId::from_index(raw)).kind
                && self
                    .reference(file, value, Ns::Type)
                    .is_some_and(|d| self.is_trait_alias(d))
            {
                return Err(TypeError::new(file, self.span(file, value).lo, SUPER_ALIAS));
            }
        }
        Ok(())
    }

    /// Alias `def`'s bounds as predicates over its `Self` (its own
    /// `Self: Alias` excluded).
    pub(super) fn alias_bounds(&self, def: u32) -> Vec<TraitRef> {
        self.out
            .traits
            .preds_of(def)
            .iter()
            .map(|p| p.tref)
            .filter(|p| p.def != def)
            .collect()
    }

    /// Whether alias goal `trait_def` over `raw` holds under `env`: each
    /// of its bounds over the goal's `Self` does.
    pub(super) fn alias_proves(
        &mut self,
        env: &[TraitRef],
        trait_def: u32,
        raw: &[super::ty::TyId],
        depth: u32,
        (file, node): (u32, NodeId),
    ) -> TResult<bool> {
        for p in self.alias_bounds(trait_def) {
            let goal = self.instantiate_pred(p, raw, None);
            if !self.proves(env, p.def, &goal, &[], depth + 1, file, node)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

impl super::body::Body<'_, '_> {
    /// Selects alias goal `trait_def` over `targs`: its bounds over the
    /// goal's `Self`, probed, then (when committed) pushed as the goal's
    /// own goals at its node. A committed goal's equalities are its
    /// pushed goals' to report (`incompatible types`, as the expanded
    /// bounds of the reference's alias).
    pub(super) fn select_alias(
        &mut self,
        trait_def: u32,
        targs: &[T],
        depth: u32,
        commit: Option<super::solve::Commit>,
    ) -> TResult<Outcome> {
        let bounds = self.cx.alias_bounds(trait_def);
        let mut outcome = Outcome::Proved;
        self.inf.probe();
        for p in &bounds {
            let equality = self.cx.out.traits.is_equality(p.def);
            if equality && commit.is_some() {
                continue;
            }
            let items: Vec<super::ty::TyId> = self.cx.out.types.list(p.targs).to_vec();
            let goal: Vec<T> = items
                .into_iter()
                .map(|t| self.inf.instantiate(&mut self.cx.out.types, t, targs))
                .collect();
            let held = match equality {
                true => Ok(self.equality_outcome(p, &goal)),
                false => self.select_goal(p.def, &goal, depth + 1, None),
            };
            outcome = match held {
                Ok(held) => outcome.and(held),
                Err(error) => {
                    self.inf.rollback();
                    return Err(error);
                }
            };
            if outcome == Outcome::Failed {
                break;
            }
        }
        self.inf.rollback();
        if let (Some(c), true) = (commit, outcome != Outcome::Failed) {
            self.push_goals_as(c.node, &bounds, targs, false, None);
            return Ok(Outcome::Proved);
        }
        Ok(outcome)
    }
}
