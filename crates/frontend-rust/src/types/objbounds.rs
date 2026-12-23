//! What an object meeting one of its own traits owes (PA45 audit):
//! rustc's `confirm_object_candidate` nests, for the goal's trait and
//! its supertraits, the trait's `Self` outlives bounds of the object
//! (`trait A: 'static`; `traits/object/issue-44454-1`) and each
//! associated type's declared bounds of the object's value for it
//! (`dyn Setup<From = T>` with `type From: Copy` copies no `T` that is
//! not `Copy`: `issue-27675-unchecked-bounds`). The type checker proves
//! the value's bounds as the goal commits ([`Body::object_member_bounds`]);
//! the region checks replay what the use's proof records
//! ([`Cx::object_outlives_needs`]).

use super::Cx;
use super::adt::IMPL_BUILTINS;
use super::body::Body;
use super::declregions::{RNode, components};
use super::generics::SIZED_BOUND;
use super::infer::T;
use super::solve::Outcome;
use super::traits::TraitRef;
use super::ty::{Region, TyId};
use crate::syntax::NodeId;

impl Cx<'_> {
    /// Trait `def` and the traits its supertrait bounds reach.
    fn trait_closure(&self, def: u32) -> Vec<u32> {
        let mut out = vec![def];
        let mut at = 0;
        while at < out.len() {
            for p in self.out.traits.supers_of(out[at]) {
                if !out.contains(&p.tref.def) {
                    out.push(p.tref.def);
                }
            }
            at += 1;
        }
        out
    }

    /// The values object `ty` has for the associated types of the traits
    /// `closure`: the declaration, its trait's application (`Self` the
    /// object) and the value.
    fn object_values(&mut self, ty: TyId, closure: &[u32]) -> Vec<(u32, TraitRef, TyId)> {
        let refs = self.out.object_refs(ty);
        let mut out = Vec::new();
        for r in refs.iter() {
            let Some(&owner) = self.out.traits.assoc_of.get(&r.def) else {
                continue;
            };
            if !closure.contains(&self.out.traits.decls[owner as usize].def) {
                continue;
            }
            let items = self.out.types.list(r.targs).to_vec();
            let Some((&value, app)) = items.split_last() else {
                continue;
            };
            let targs = self.out.types.intern_list(app);
            let app = TraitRef {
                def: self.out.traits.decls[owner as usize].def,
                args: r.args,
                targs,
            };
            out.push((r.def, app, value));
        }
        out
    }

    /// Records what object `ty` meeting trait `def` under its lifetime
    /// arguments `regions` needs of regions: the object outlives each
    /// `Self` bound of the trait and its supertraits, and its value for
    /// an associated type of theirs each lifetime bound of that type's
    /// declaration (`type F: 'static`).
    pub(super) fn object_outlives_needs(&mut self, def: u32, ty: TyId, regions: &[Region]) {
        let space = regions.iter().map(|&r| Some(r)).collect();
        let bounds = self.supertrait_self_outlives(vec![(def, space)]);
        let mut pairs = Vec::new();
        for r in bounds {
            components(&self.out.types, ty, 0, RNode::Region(r), &mut pairs);
        }
        if !self.out.traits.assoc_outlives.is_empty() {
            let closure = self.trait_closure(def);
            for (decl, app, value) in self.object_values(ty, &closure) {
                let Some(bounds) = self.out.traits.assoc_outlives.get(&decl).cloned() else {
                    continue;
                };
                let space = self.instantiate_regions(app.args, None);
                for b in bounds {
                    let b = match b.as_bound() {
                        Some((0, k)) => match space.get(k as usize) {
                            Some(&r) => r,
                            None => continue,
                        },
                        Some(_) => continue,
                        None => b,
                    };
                    components(&self.out.types, value, 0, RNode::Region(b), &mut pairs);
                }
            }
        }
        for (long, short) in pairs {
            self.need(long, short);
        }
    }
}

impl Body<'_, '_> {
    /// Whether object `s`'s values for the associated types of trait
    /// `def` and its supertraits meet their declarations' built-in
    /// bounds, as `s` meets `def` at `node`; their trait bounds become
    /// goals at `node`, whose equalities' failure is the object's own
    /// (PA23 `members/direct-equality-reject`).
    pub(super) fn object_member_bounds(&mut self, node: NodeId, s: TyId, def: u32) -> Outcome {
        let closure = self.cx.trait_closure(def);
        for (decl, app, value) in self.cx.object_values(s, &closure) {
            let bits = (self.cx.out.records.assoc_bits.get(&decl).copied()).unwrap_or(SIZED_BOUND);
            if bits & SIZED_BOUND != 0 && (self.cx.tail_unsized(value) || self.relaxed_param(value))
            {
                return Outcome::Failed;
            }
            let traits = bits & IMPL_BUILTINS;
            if traits != 0
                && !(self.cx.out.records).implements_aliased(
                    &self.cx.out.types,
                    value,
                    traits,
                    &self.aliases,
                )
            {
                return Outcome::Failed;
            }
            let preds: Vec<TraitRef> = (self.cx.out.traits.preds_of(decl).iter())
                .map(|p| p.tref)
                .collect();
            if preds.is_empty() {
                continue;
            }
            let targs: Vec<T> = (self.cx.out.types.list(app.targs).iter())
                .map(|&t| T::canon(t))
                .collect();
            let regions = self.cx.instantiate_regions(app.args, None);
            let from = self.inf.projections.len();
            self.push_goals_at(node, &preds, &targs, &regions);
            for p in &mut self.inf.projections[from..] {
                p.quantified |= p.equality;
            }
        }
        Outcome::Proved
    }
}
