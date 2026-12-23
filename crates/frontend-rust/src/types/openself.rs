//! The trait view's early choice of a projection's unknown `Self`: a
//! signature a call instantiates normalizes before its arguments, so
//! `C::I` of `fn f<C: A>(r: &C, i: C::I)` takes the header of `A`'s only
//! implementation, whose lifetimes `C` then has (rustc leaves `C` to the
//! first argument; both accept and lower the call alike). No input but
//! projections naming `C` leaves it open: the projections decide nothing
//! (`receive(1)` for `fn receive<S: Source>(item: S::Item)`).

use super::body::{Body, PFact};
use super::elab::signature_of;
use super::infer::{Projection, T, View};
use super::ty::{List, Region, Subst, TyId, TyKind};
use crate::names::{DefKind, NONE, Ns};
use crate::syntax::NodeId;

impl Body<'_, '_> {
    /// The semantic view's callee item of call `node` when its path `path`,
    /// a free function's, left projections of its signature open, pushed
    /// since `from`: the item's signature is the `signature` the call
    /// instantiated. A projection whose `Self` is an unknown type argument
    /// of the callee, named by an input itself, and whose trait has one
    /// implementation for its other arguments and no assumption is decided
    /// here: the header under fresh
    /// `inference` regions at the call is the argument, and its definition
    /// under them the projection's value.
    pub(super) fn open_call_item(
        &mut self,
        (node, path): (NodeId, NodeId),
        from: usize,
        callee: T,
        signature: T,
    ) -> Option<T> {
        if !self.cx.semantics || self.inf.probing() || self.inf.projections.len() <= from {
            return None;
        }
        let View::FnItem(def, _, targs) = self.view(callee) else {
            return None;
        };
        if self.cx.reference(self.file, path, Ns::Value) != Some(def)
            || self.cx.k.defs[def as usize].kind != DefKind::Function
            || self.is_member(def)
        {
            return None;
        }
        // Known type arguments normalize the signature at the path.
        let args: Vec<T> = (0..self.inf.child_count(targs, &self.cx.out.types))
            .map(|at| self.inf.child(targs, &self.cx.out.types, at))
            .collect();
        if !args.iter().any(|&t| self.has_vars(t)) {
            return None;
        }
        let open = self.projections_in(from..self.inf.projections.len(), signature);
        if open.is_empty() {
            return None;
        }
        let named = self.input_vars(signature);
        for at in open {
            let p = self.inf.projections[at].clone();
            let given = p.targs.first().is_some_and(
                |&own| matches!(self.view(own), View::Var(v) if named.binary_search(&v).is_ok()),
            );
            if given && let Some(imp) = self.only_header(&p) {
                self.take_header(node, at, &p, imp);
            }
        }
        let item = self.inf.fn_item(def, signature, List::EMPTY, &args);
        self.retype(path, item);
        let bounds = (self.facts.iter_mut().rev())
            .take_while(|(at, _)| *at == path.index())
            .find(|(_, fact)| matches!(fact, PFact::Bounds(_)));
        if let Some((_, fact)) = bounds {
            *fact = PFact::Bounds(item);
        }
        self.sem.site.open_calls.insert(node.index(), ());
        self.sem.site.chosen_calls.insert(node.index(), ());
        self.sem.site.chosen_items.push(item);
        Some(item)
    }

    /// Interns the declared signature of the generic free function
    /// `callee` a call opens, over the function's own parameters and the
    /// call's late-bound regions, the first `first`: the reference opens
    /// the declaration before its type arguments. A projection in it is
    /// normalized first, so no such row is listed, nor does the generic view
    /// list one of a single lifetime
    /// (`student.tests/pa20/listing-rows/opened.txt`).
    pub(super) fn open_template(&mut self, callee: T, first: u32) {
        let View::FnItem(def, ..) = self.view(callee) else {
            return;
        };
        if self.inf.probing()
            || !self.has_vars(callee)
            || self.cx.k.defs[def as usize].kind != DefKind::Function
            || self.is_member(def)
        {
            return;
        }
        let types = &self.cx.out.types;
        let declared = signature_of(types, self.cx.out.def_ty[def as usize]);
        let count = self.inf.binders(T::canon(declared), types);
        if types.has_projections(declared) || (count == 1 && self.cx.generic_semantics) {
            return;
        }
        let regions: Vec<Region> = (0..count).map(|k| Region::var(first + k)).collect();
        self.instantiate_late(T::canon(declared), &regions);
    }

    /// Whether `def` is a member of a trait or an implementation, whose
    /// path normalizes its signature.
    fn is_member(&self, def: u32) -> bool {
        let traits = &self.cx.out.traits;
        traits.member_of.contains_key(&def)
            || traits.impl_member.contains_key(&def)
            || self.cx.out.inherent.members.contains_key(&def)
    }

    /// The unknowns the inputs of `signature` name, sorted.
    fn input_vars(&mut self, signature: T) -> Vec<u32> {
        let mut vars = Vec::new();
        if let View::Function { params, .. } = self.view(signature) {
            for at in 0..self.inf.child_count(params, &self.cx.out.types) {
                let input = self.inf.child(params, &self.cx.out.types, at);
                self.unbound_vars(input, &mut vars);
            }
        }
        vars.sort_unstable();
        vars
    }

    /// The only implementation of `p`'s trait that its application, its
    /// `Self` unknown, meets, when no assumption of the trait may.
    fn only_header(&mut self, p: &Projection) -> Option<u32> {
        let own = p.targs.first().copied()?;
        if p.equality || p.goal_at != NONE || !matches!(self.view(own), View::Var(_)) {
            return None;
        }
        if self.inf.is_own_projection_var(own) || self.env().iter().any(|a| a.def == p.owner) {
            return None;
        }
        let targs = p.targs[..self.trait_part(p)].to_vec();
        let mut only = None;
        for imp in self.goal_candidates(p.owner, None) {
            self.inf.probe();
            let meets = self.match_impl(imp, &targs).is_some();
            self.inf.rollback();
            if meets && only.replace(imp).is_some() {
                return None;
            }
        }
        only
    }

    /// Gives projection `at` the header and definition of `imp`.
    fn take_header(&mut self, node: NodeId, at: usize, p: &Projection, imp: u32) {
        let traits = &self.cx.out.traits;
        let own = &traits.impls[imp as usize];
        let definition = own.assoc.iter().find(|m| m.0 == p.def);
        let Some(&template) = definition.and_then(|m| traits.assoc_ty.get(&m.1)) else {
            return;
        };
        let count = self.cx.impl_lifetime_count(own.self_def);
        let regions: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(node, "inference"))
            .collect();
        let nt = self.trait_part(p);
        let Some(mut vars) = self.match_impl_under(imp, &p.targs[..nt], Some(&regions)) else {
            return;
        };
        vars.extend_from_slice(&p.targs[nt..]);
        let items: Option<Vec<TyId>> = p.targs.iter().map(|&t| self.complete(t)).collect();
        let types = &mut self.cx.out.types;
        if let Some(items) = items {
            let targs = types.intern_list(&items);
            types.intern(TyKind::Projection {
                def: p.def,
                owner: p.owner,
                args: p.args,
                targs,
            });
        }
        let template = types.subst(
            template,
            Subst {
                regions: Some(&regions),
                types: &[],
            },
        );
        let value = self.inf.instantiate(types, template, &vars);
        if self.inf.unify(p.var, value, &self.cx.out.types).is_ok() {
            self.inf.projections[at].done = true;
        }
    }
}
