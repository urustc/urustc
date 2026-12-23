//! The semantic views' uses of functions whose headers normalize their
//! written signatures (PA20 `contracts/equations`).
//!
//! A header projection that a declared equality decides has the equality's
//! value in the function's type (`fn v<T: A>(x: <T::Out as B>::Out)` is
//! `fn(u8)` under `type Out: B<Out = u8>`). A use without lifetimes
//! instantiates the written signature all the same, before the normal one,
//! with the arguments of the trait that states the equality normalized
//! wherever the signature names them: `v::<u8>` lists `<u8 as A>::Out` and
//! `<<u8 as A>::Out as B>::Out` for `A`'s, but `<u16 as B>::Out` where `B`'s
//! supertrait `C<Out = u8>` decides it.

use super::TResult;
use super::body::Body;
use super::infer::{Projection, T, View};
use super::ty::{List, Subst, TyId, TyKind};
use crate::names::{DefKind, FxMap, NONE};

/// Whether projection `p` is a use's own equality bound without
/// lifetimes, listed with the use's item
/// ([`Body::list_use_equalities`]).
fn listed_with_item(p: &Projection) -> bool {
    p.value != NONE && !p.condition && p.args == List::EMPTY
}

/// Whether projection `p` is one that the definition of a use's equality
/// bound without lifetimes names ([`Body::list_equality_steps`]).
fn definition_step(p: &Projection) -> bool {
    p.equated && !p.equality && p.args == List::EMPTY
}

/// The types [`Body::list_equality_steps`] lists.
#[derive(Default)]
pub(super) struct EqualitySteps {
    /// Each with the equality, by its projection's index.
    types: Vec<(u32, TyId)>,
    /// The equality of each projection its definitions brought.
    roots: FxMap<u32, u32>,
}

impl Body<'_, '_> {
    /// Lists the projections of function item type `item`'s equality
    /// bounds after it (`t(x)` for `fn t<X: It<I = u8>>(x: X)` lists
    /// `t::<U>`, then `<U as It>::I`).
    pub(super) fn list_use_equalities(&mut self, item: TyId) {
        let TyKind::FnItem { def, targs, .. } = self.cx.out.types.kind(item) else {
            return;
        };
        let owner = self.cx.pred_owner(def);
        if !self.cx.has_use_preds(owner) {
            return;
        }
        let args = self.cx.out.types.list(targs).to_vec();
        for p in self.cx.use_preds(owner) {
            if p.args != List::EMPTY || !self.cx.out.traits.is_equality(p.def) {
                continue;
            }
            let under = Subst {
                regions: None,
                types: &args,
            };
            let mut inputs = self.cx.out.types.list(p.targs).to_vec();
            let value = inputs.pop();
            for input in &mut inputs {
                *input = self.cx.out.types.subst(*input, under);
            }
            let targs = self.cx.out.types.intern_list(&inputs);
            let traits = &self.cx.out.traits;
            let owner = traits.decls[traits.assoc_of[&p.def] as usize].def;
            self.cx.out.types.intern(TyKind::Projection {
                def: p.def,
                owner,
                args: List::EMPTY,
                targs,
            });
            if let Some(value) = value {
                self.cx.out.types.subst(value, under);
            }
        }
    }

    /// Settles projection `at` in the semantic views, where a use's own
    /// equality bound is not listed until its item is, and the projections
    /// its definition names until the body's nodes are
    /// ([`Body::list_equality_steps`]).
    pub(super) fn settle_use_equality(&mut self, at: u32, watch: bool) -> TResult<bool> {
        // An `impl` type's bounds belong to no item.
        let own = self.inf.projections.get(at as usize);
        let own = own.filter(|p| !p.done && !self.sem.opaque_site);
        let Some(p) = own
            .filter(|p| listed_with_item(p) || definition_step(p))
            .cloned()
        else {
            return self.settle_one(at, watch);
        };
        let mark = self.cx.out.types.listing_mark();
        let brought = self.inf.projections.len() as u32;
        let settled = self.settle_one(at, watch)?;
        let steps = &mut self.sem.equality_steps;
        let root = steps.roots.get(&at).copied().unwrap_or(at);
        let brought = brought..self.inf.projections.len() as u32;
        steps.roots.extend(brought.map(|step| (step, root)));
        let inputs: Option<Vec<TyId>> = p.targs.iter().map(|&t| self.complete(t)).collect();
        if let Some(inputs) = inputs {
            let targs = self.cx.out.types.intern_list(&inputs);
            let application = self.cx.out.types.intern(TyKind::Projection {
                def: p.def,
                owner: p.owner,
                args: p.args,
                targs,
            });
            // A step of the definition is listed as the others it met.
            let own = if definition_step(&p) {
                NONE
            } else {
                application
            };
            let steps = self.cx.out.types.unlist_steps(own, mark);
            let steps = steps.into_iter().map(|ty| (root, ty));
            self.sem.equality_steps.types.extend(steps);
        }
        Ok(settled)
    }

    /// Lists the projections that the definitions of the body's use
    /// equalities went through, once its nodes are: `t(x)` for `fn t<X:
    /// It<I = u8>>(x: X)` where `W<U>`'s `type I = <U::A as It>::I`
    /// lists `<<Two as S>::A as It>::I`, then `<P as It>::I`.
    pub(super) fn list_equality_steps(&mut self) {
        let mut steps = std::mem::take(&mut self.sem.equality_steps).types;
        steps.sort_by_key(|&(equality, _)| equality);
        for (_, ty) in steps {
            self.cx.out.types.reveal_parts(ty);
        }
    }

    /// [`Body::written_signature`] of the item `t` a node is written back
    /// with.
    pub(super) fn written_item(&mut self, t: T) {
        let View::FnItem(def, _, c) = self.view(t) else {
            return;
        };
        if !self.cx.out.assoc.declared_fns.contains_key(&def) {
            return;
        }
        let mut args = Vec::new();
        for at in 0..self.inf.child_count(c, &self.cx.out.types) {
            let x = self.inf.child(c, &self.cx.out.types, at);
            match self.resolve(x) {
                Some(ty) => args.push(ty),
                None => return,
            }
        }
        let known = (def, self.cx.out.types.intern_list(&args));
        if !self.sem.known_uses.contains_key(&known) {
            self.written_signature(def, &args);
        }
    }

    /// Interns the written parameters and result of function `def` under a
    /// use's type arguments `args`, where its header normalized them.
    pub(super) fn written_signature(&mut self, def: u32, args: &[TyId]) {
        let traits = &self.cx.out.traits;
        if self.cx.k.defs[def as usize].kind != DefKind::Function
            || self.cx.out.inherent.members.contains_key(&def)
            || traits.impl_member.contains_key(&def)
            || self.cx.out.generics_of(def).0.iter().any(|p| p.early)
        {
            return;
        }
        self.list_written(def, args);
    }

    /// The projections of function `def`'s written signature that an
    /// equality it states or its parameters' bounds declare decided, with
    /// what they are in its header.
    pub(super) fn decided_projections(&self, def: u32) -> Vec<(TyId, TyId)> {
        match self.signature_pair(def) {
            Some((written, normal)) => self.deciding_subjects(def, &written, &normal).1,
            None => Vec::new(),
        }
    }

    /// The written and normal signature types of function `def`, whose
    /// header normalized them.
    fn signature_pair(&self, def: u32) -> Option<(Vec<TyId>, Vec<TyId>)> {
        let item = *self.cx.out.assoc.declared_fns.get(&def)?;
        let normal = self.signature_types(self.cx.out.def_ty[def as usize])?;
        Some((self.signature_types(item)?, normal))
    }

    /// Lists the types of function `def`'s written signature under a use's
    /// type arguments `args` ([`Body::written_signature`]).
    pub(super) fn list_written(&mut self, def: u32, args: &[TyId]) {
        let Some((written, normal)) = self.signature_pair(def) else {
            return;
        };
        let mut given = super::ty::Given::default();
        for subject in self.deciding_subjects(def, &written, &normal).0 {
            if given.get(subject).is_some() {
                continue;
            }
            let env = self.env();
            let mark = self.cx.out.types.listing_mark();
            let under = self.cx.out.types.subst(
                subject,
                Subst {
                    regions: None,
                    types: args,
                },
            );
            let value = self.cx.normalize_assuming(under, &env);
            // Only the value is met again.
            self.cx.out.types.unlist(mark);
            self.cx.out.types.reveal_parts(value);
            given.set(subject, value);
        }
        let under = Subst {
            regions: None,
            types: args,
        };
        for ty in written {
            if self.cx.out.types.has_params(ty) {
                self.cx.out.types.subst_given(ty, under, &mut given);
            }
        }
    }

    /// The inputs and result of function item type `item` without a binder.
    pub(super) fn signature_types(&self, item: TyId) -> Option<Vec<TyId>> {
        let types = &self.cx.out.types;
        let TyKind::FnItem { sig, .. } = types.kind(item) else {
            return None;
        };
        match types.kind(sig) {
            TyKind::Function {
                binders: 0,
                params,
                result,
                ..
            } => Some([types.list(params), &[result]].concat()),
            _ => None,
        }
    }

    /// The projections that function `def`'s `written` types name as the
    /// arguments of a trait whose own equality decided a projection of
    /// theirs in the `normal` ones, and every projection an equality
    /// decided with its normal form. An implementation decides one that
    /// names no parameter (`<<u8 as A>::Out as B>::Out`).
    fn deciding_subjects(
        &self,
        def: u32,
        written: &[TyId],
        normal: &[TyId],
    ) -> (Vec<TyId>, Vec<(TyId, TyId)>) {
        let (types, traits) = (&self.cx.out.types, &self.cx.out.traits);
        let (mut found, mut decided) = (Vec::new(), Vec::new());
        let mut stack: Vec<(TyId, TyId)> = written
            .iter()
            .copied()
            .zip(normal.iter().copied())
            .collect();
        let (mut parts, mut others) = (Vec::new(), Vec::new());
        while let Some((ty, other)) = stack.pop() {
            if ty == other || !types.has_projections(ty) || !types.has_params(ty) {
                continue;
            }
            let TyKind::Projection {
                def: member, targs, ..
            } = types.kind(ty)
            else {
                types.push_parts(ty, &mut parts);
                types.push_parts(other, &mut others);
                stack.extend(parts.drain(..).zip(others.drain(..)));
                continue;
            };
            let own = types.list(targs)[0];
            // (A family's is met as its value.)
            if matches!(
                types.kind(own),
                TyKind::Param { .. } | TyKind::Projection { .. }
            ) && !self.cx.is_family_projection(own)
            {
                decided.push((ty, other));
            }
            let TyKind::Projection {
                def: outer,
                owner,
                targs: outer_targs,
                ..
            } = types.kind(own)
            else {
                continue;
            };
            // The function's own bounds state it as written; an associated
            // type's over its trait's `Self`; else a supertrait's.
            let states = |at: u32, of: &dyn Fn(TyId) -> bool| {
                (traits.preds_of(at).iter())
                    .any(|p| p.tref.def == member && of(types.list(p.tref.targs)[0]))
            };
            let of_outer =
                |t: TyId| matches!(types.kind(t), TyKind::Projection { def, .. } if def == outer);
            let subject = if states(def, &|t| t == own) {
                continue;
            } else if states(outer, &of_outer) || states(owner, &of_outer) {
                types.list(outer_targs)[0]
            } else {
                own
            };
            if matches!(types.kind(subject), TyKind::Projection { .. }) {
                found.push(subject);
            }
        }
        (found, decided)
    }
}
