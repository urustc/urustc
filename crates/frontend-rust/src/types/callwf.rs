//! What a declared callable bound `F: Fn(A) -> B` needs at its
//! declaration (rustc's well-formedness of the clause): its inputs,
//! the arguments its trait is applied to, and its output, the value of
//! `FnOnce::Output`. `F: FnOnce(&'a T)` alone needs `T: 'a`, and `F:
//! FnOnce(S<T>)` what `S` declares of `T`, as `F: Take<..>` does.
//!
//! The inputs are one argument, a tuple: where one names a lifetime the
//! bound's own binder binds, none of them is checked.

use super::callable::Callable;
use super::declproof::{escapes_deep, shift_out};
use super::declregions::{ARGUMENT_LIFETIME, RNode, local_node};
use super::elab::{NominalUse, applications};
use super::quantified::REQUIRED;
use super::traits::TraitRef;
use super::ty::{Region, TyId, TyKind};
use super::{Cx, TResult};
use crate::names::{FxMap, NONE, node_key};
use crate::syntax::{Kind, NodeId};

impl Cx<'_> {
    /// Adds the owners whose callable bounds need something of lifetimes,
    /// or name projections that may, and the traits with callable
    /// supertraits.
    pub(super) fn callable_need_owners(&mut self, owners: &mut Vec<u32>) {
        let mark = self.out.types.mark();
        let mut pairs = Vec::new();
        let types = &self.out.types;
        // One on a type of its own is proved, or its subject well-formed.
        let owned = |c: &&Callable| !matches!(types.kind(c.subject), TyKind::Param { .. });
        let on_types = self
            .callables
            .iter()
            .filter(|(_, b)| b.iter().any(|c| owned(&c)));
        owners.extend(on_types.map(|(&owner, _)| owner));
        let bounded: Vec<(u32, TyId)> = (self.callables.iter())
            .flat_map(|(&owner, bounds)| bounds.iter().map(move |c| (owner, c.sig)))
            .collect();
        owners.extend_from_slice(&self.callable_supers.traits);
        for (owner, sig) in bounded {
            self.callable_pairs(sig, &mut pairs);
            if !pairs.is_empty()
                || self.out.types.has_projections(sig)
                || !self.callable_nominals(sig).is_empty()
            {
                owners.push(owner);
                pairs.clear();
            }
        }
        self.out.types.rollback(mark);
    }

    /// Checks what the aggregates `owner`'s own callable bounds name declare
    /// of their arguments, each at its bound (`F: Fn(S<T>)` for `struct S<T:
    /// A>`).
    pub(super) fn callable_bounds_formed(&mut self, owner: u32) -> TResult<()> {
        let file = self.k.defs[owner as usize].file;
        if file == NONE {
            return Ok(());
        }
        for c in self.declared_callables(owner) {
            let uses = self.callable_nominals(c.sig);
            self.owner_uses_hold(owner, file, NodeId::from_index(c.bound as u32), &uses)?;
        }
        Ok(())
    }

    /// The callable bounds `owner` declares, a trait's supertraits among
    /// them.
    fn declared_callables(&mut self, owner: u32) -> Vec<Callable> {
        let mut bounds = self.callables.get(&owner).cloned().unwrap_or_default();
        if self.callable_supers.traits.contains(&owner) {
            bounds.extend(self.supertrait_bounds(owner));
        }
        bounds
    }

    /// The aggregate applications callable signature `sig` names, as its
    /// owner writes them. One that names a lifetime of the signature's
    /// binder is not checked.
    fn callable_nominals(&mut self, sig: TyId) -> Vec<NominalUse> {
        let mut found = Vec::new();
        for item in self.callable_items(sig) {
            if !escapes_deep(&self.out.types, item, 1) {
                let item = shift_out(&mut self.out.types, item, 1);
                found.extend(applications(&self.out.types, &[item], 0));
                continue;
            }
            for mut u in applications(&self.out.types, &[item], 0) {
                let own = |r: &Region| r.as_bound().is_some_and(|(d, _)| d == 0);
                let types = &mut self.out.types;
                if u.binders > 0
                    || u.regions.iter().any(own)
                    || u.targs.iter().any(|&t| escapes_deep(types, t, 1))
                {
                    continue;
                }
                for t in &mut u.targs {
                    *t = shift_out(types, *t, 1);
                }
                for r in &mut u.regions {
                    if let Some((d, k)) = r.as_bound() {
                        *r = Region::bound(d - 1, k);
                    }
                }
                found.push(u);
            }
        }
        found
    }

    /// Records what `owner`'s own callable bounds need, each at its bound.
    pub(super) fn callable_bound_needs(&mut self, owner: u32) {
        let file = self.k.defs[owner as usize].file;
        if file == NONE {
            return;
        }
        let saved = self.proofs.site;
        let mut pairs = Vec::new();
        for c in self.declared_callables(owner) {
            self.wf_pairs(c.subject, 0, &mut pairs);
            self.proofs.site = (file, c.bound as u32, REQUIRED);
            for (long, short) in pairs.drain(..) {
                self.need(long, short);
            }
            self.callable_pairs(c.sig, &mut pairs);
            self.proofs.site.2 = ARGUMENT_LIFETIME;
            for (long, short) in pairs.drain(..) {
                self.need(long, short);
            }
        }
        self.proofs.site = saved;
    }

    /// Trait `owner`'s callable supertraits (`trait Reader<T>: Fn(Held<T>)`)
    /// under its own parameters, at the first bound that writes one.
    fn supertrait_bounds(&mut self, owner: u32) -> Vec<Callable> {
        let Some(&t) = self.out.traits.of_def.get(&owner) else {
            return Vec::new();
        };
        let written = self.self_bounds(owner);
        let first = (written.iter()).find(|&&(f, b)| self.callable_trait_of(f, b).is_some());
        let Some(&(file, bound)) = first else {
            return Vec::new();
        };
        let lifetimes = self.out.traits.decls[t as usize].lifetimes;
        let regions: Vec<u32> = (0..lifetimes).map(|i| Region::bound(0, i).raw()).collect();
        let terms: Vec<TyId> = self.params_of(owner).iter().map(|p| p.term).collect();
        let own = TraitRef {
            def: owner,
            args: self.out.types.intern_list(&regions),
            targs: self.out.types.intern_list(&terms),
        };
        // A closure computed here names types that roll back with this
        // check: it is not kept.
        let kept: Option<FxMap<u32, ()>> =
            (!self.out.object_closures.contains_key(&owner)).then(|| {
                self.out
                    .object_closures
                    .keys()
                    .map(|&def| (def, ()))
                    .collect()
            });
        let mut bounds = self.supers_callables(&[own]);
        if let Some(kept) = kept {
            (self.out.object_closures).retain(|def, _| kept.contains_key(def));
        }
        for c in &mut bounds {
            c.bound = node_key(file, bound.index());
        }
        bounds
    }

    /// The outlives pairs callable signature `sig` needs.
    fn callable_pairs(&mut self, sig: TyId, out: &mut Vec<(RNode, RNode)>) {
        for item in self.callable_items(sig) {
            self.wf_pairs(item, 1, out);
        }
        out.retain(|&(long, short)| !local_node(long) && !local_node(short));
    }

    /// The types of callable signature `sig` that are checked where a bound
    /// declares it, a binder down.
    fn callable_items(&self, sig: TyId) -> Vec<TyId> {
        let TyKind::Function { params, result, .. } = self.out.types.kind(sig) else {
            return Vec::new();
        };
        let mut items = match self.inputs_escape(sig) {
            true => Vec::new(),
            false => self.out.types.list(params).to_vec(),
        };
        items.push(result);
        items
    }

    /// Whether an input of callable signature `sig` names a lifetime of
    /// the signature's binder.
    fn inputs_escape(&self, sig: TyId) -> bool {
        let types = &self.out.types;
        match types.kind(sig) {
            TyKind::Function { params, .. } => {
                (types.list(params).iter()).any(|&p| escapes_deep(types, p, 1))
            }
            _ => false,
        }
    }

    /// Whether projection `root`, written in bound `bound` of `owner`, is
    /// checked where the bound is declared: any but an input of a callable
    /// bound whose inputs name its binder's lifetimes.
    pub(super) fn bound_root_checked(&self, owner: u32, bound: NodeId, root: NodeId) -> bool {
        let file = self.k.defs[owner as usize].file;
        let key = node_key(file, bound.index());
        let bounds = self.callables.get(&owner).map_or(&[][..], Vec::as_slice);
        let Some(c) = bounds.iter().find(|c| c.bound == key) else {
            return true;
        };
        if !self.inputs_escape(c.sig) {
            return true;
        }
        let ast = &self.k.files[file as usize].ast;
        let Kind::Bound { value, .. } = ast.node(bound).kind else {
            return true;
        };
        let last = match ast.node(value).kind {
            Kind::Path { segments, .. } => ast.list(segments).last().copied(),
            _ => Some(value.index()),
        };
        match last.map(|s| ast.node(NodeId::from_index(s)).kind) {
            Some(Kind::Applied {
                output: Some(output),
                ..
            }) => ast.node(output).span.lo <= ast.node(root).span.lo,
            _ => false,
        }
    }
}
