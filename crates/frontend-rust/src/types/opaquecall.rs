//! Callable opaque results: `-> impl Fn(A) -> R`.
//!
//! A callable bound of an opaque declaration lowers as a function's does
//! ([`super::callable`]): its parenthesized arguments are a function
//! pointer signature whose binder holds the inputs' elided lifetimes. It
//! is one of the declaration's trait references, `Kind` applied to the
//! application and the signature, so the defining body owes it as a
//! callable goal its hidden type (a closure, a function item or pointer)
//! meets ([`Body::select_callable`]). A closure in the defining body
//! whose expected type is the hidden variable takes its signature from
//! that bound (rustc's `deduce_closure_signature` over the opaque's item
//! bounds). A caller calls an opaque value through the strongest kind
//! its bounds give, as a callable bound's parameter is called; the
//! concrete phases reveal the hidden closure and call it directly.

use super::body::Body;
use super::callable::Callable;
use super::elab::Lower;
use super::infer::T;
use super::solve::Outcome;
use super::traits::TraitRef;
use super::ty::{List, TyId, TyKind};
use super::{Cx, TResult, UNSUPPORTED};
use crate::syntax::{Kind, NodeId};

/// A callable bound written with angle-bracket arguments.
const ANGLE_ARGS: &str = "callable trait arguments must be parenthesized";

impl Cx<'_> {
    /// Records callable bound `bound` (of kind `kind`) of opaque
    /// declaration `id`.
    pub(super) fn opaque_callable_bound(
        &mut self,
        lower: &mut Lower<'_>,
        id: u32,
        bound: NodeId,
        kind: u8,
    ) -> TResult<()> {
        let file = lower.file;
        let ast = &self.k.files[file as usize].ast;
        let Kind::Bound {
            value,
            has_binder,
            binders,
            ..
        } = ast.node(bound).kind
        else {
            return Err(self.error(file, bound, UNSUPPORTED));
        };
        if has_binder && !self.quantifiers {
            return Err(self.error(file, bound, super::traits::HIGHER_RANKED));
        }
        let late: Vec<u32> = match has_binder {
            true => self.binder_lifetimes(file, binders),
            false => Vec::new(),
        };
        let ast = &self.k.files[file as usize].ast;
        let last = match ast.node(value).kind {
            Kind::Path { segments, .. } => {
                ast.list(segments).last().map(|&s| NodeId::from_index(s))
            }
            _ => Some(value),
        };
        let Some(Kind::Applied {
            args,
            output,
            paren,
            ..
        }) = last.map(|s| ast.node(s).kind)
        else {
            return Err(self.error(file, value, UNSUPPORTED));
        };
        if !paren {
            return Err(self.error(file, value, ANGLE_ARGS));
        }
        let inputs: Vec<NodeId> = ast
            .list(args)
            .iter()
            .map(|&a| NodeId::from_index(a))
            .collect();
        let sig = self.lower_callable_sig(lower, value, (&inputs, output), late)?;
        let Some(sig) = sig.as_canon() else {
            return Err(self.error(file, value, UNSUPPORTED));
        };
        let app = self.out.opaques.decls[id as usize].app;
        let tref = TraitRef {
            def: self.callable_trait(kind),
            args: List::EMPTY,
            targs: self.out.types.intern_list(&[app, sig]),
        };
        let decl = &mut self.out.opaques.decls[id as usize];
        decl.refs.push(tref);
        decl.bounds.push((app, super::semantic::Bound::Trait(tref)));
        decl.foralls.push(None);
        Ok(())
    }
}

impl Body<'_, '_> {
    /// The callable bound a call of opaque application `ty` takes: the
    /// strongest kind its declaration's bounds give, when one signature
    /// of that kind does.
    pub(super) fn opaque_callable(&mut self, ty: TyId) -> Option<Callable> {
        if !matches!(self.cx.out.types.kind(ty), TyKind::Opaque { .. }) {
            return None;
        }
        let refs = self.cx.out.opaque_refs(ty);
        let found = self.cx.opaque_callables(ty, refs);
        let kind = found.iter().map(|f| f.0).min()?;
        let mut picked = found.iter().filter(|f| f.0 == kind);
        let first = *picked.next()?;
        picked.all(|f| f.1 == first.1).then_some(Callable {
            subject: ty,
            kind,
            sig: first.1,
            bound: 0,
        })
    }

    /// Selects callable goal `subject: Kind(sig)` of kind `kind` for an
    /// opaque application, canonical or over pending arguments (rustc's
    /// alias-bound candidates): a callable bound of its declaration of a
    /// kind at least as strong meets it by its signature.
    pub(super) fn select_opaque_callable(&mut self, kind: u8, subject: T, sig: T) -> Outcome {
        let Some(sigs) = self.opaque_callable_sigs(subject) else {
            return Outcome::Failed;
        };
        let mut found = None;
        for (k, own) in sigs {
            if k > kind {
                continue;
            }
            self.inf.probe();
            let ok = self.inf.unify(own, sig, &self.cx.out.types).is_ok();
            self.inf.rollback();
            if ok {
                found = Some(own);
                break;
            }
        }
        match found {
            Some(own) => {
                let _ = self.inf.unify(own, sig, &self.cx.out.types);
                Outcome::Proved
            }
            None => Outcome::Failed,
        }
    }

    /// The signature and callable (kind, dereferences, subject) of a call
    /// of `callee`, an opaque application over arguments still open: the
    /// strongest of its declaration's callable bounds
    /// ([`Body::opaque_callable`]).
    pub(super) fn open_opaque_callee(&mut self, callee: T) -> Option<(T, (u8, u8, T))> {
        let (subject, derefs) = self.open_callee_subject(callee)?;
        if subject.as_canon().is_some() {
            return None;
        }
        let sigs = self.opaque_callable_sigs(subject)?;
        let kind = sigs.iter().map(|s| s.0).min()?;
        let mut picked = sigs.iter().filter(|s| s.0 == kind);
        let sig = picked.next()?.1;
        picked
            .next()
            .is_none()
            .then_some((sig, (kind, derefs, subject)))
    }

    /// The callable bounds of opaque application `subject` (canonical or
    /// local): each kind and signature under its arguments.
    pub(super) fn opaque_callable_sigs(&mut self, subject: T) -> Option<Vec<(u8, T)>> {
        if let Some(ty) = self.complete(subject) {
            if !matches!(self.cx.out.types.kind(ty), TyKind::Opaque { .. }) {
                return None;
            }
            let refs = self.cx.out.opaque_refs(ty);
            let sigs = self.cx.opaque_callables(ty, refs).into_iter();
            return Some(sigs.map(|(kind, sig)| (kind, T::canon(sig))).collect());
        }
        let (id, _, targs) = self.inf.local_opaque(subject)?;
        let decl = &self.cx.out.opaques.decls[id as usize];
        let (app, refs) = (decl.app, decl.refs.clone());
        let mut out = Vec::new();
        for (kind, sig) in self.cx.opaque_callables(app, refs) {
            let own = self.inf.instantiate(&mut self.cx.out.types, sig, &targs);
            out.push((kind, own));
        }
        Some(out)
    }

    /// The bounds opaque application `subject` over arguments still open
    /// publishes that `wanted` keeps, under its arguments: each bound's
    /// trait and type arguments. A bound of a supertrait is published
    /// too, `wanted` naming it alone ([`Body::opaque_bound`]).
    pub(super) fn open_opaque_refs(&mut self, subject: T, wanted: u32) -> Vec<Vec<T>> {
        let Some((id, args, targs)) = self.inf.local_opaque(subject) else {
            return Vec::new();
        };
        let decl = &self.cx.out.opaques.decls[id as usize];
        let (app, mut refs) = (decl.app, decl.refs.clone());
        if !refs.iter().any(|r| r.def == wanted) {
            refs = self.cx.close_supers(refs);
        }
        refs.retain(|r| r.def == wanted);
        let regions = super::opaque::opaque_regions(&self.cx.out.types, app, args);
        let subst = super::ty::Subst {
            regions: regions.as_deref(),
            types: &[],
        };
        let mut out = Vec::with_capacity(refs.len());
        let first = self.inf.projections.len();
        for r in refs {
            let parts = self.cx.out.types.list(r.targs).to_vec();
            let mut own = Vec::with_capacity(parts.len());
            for t in parts {
                own.push(match t == app {
                    true => subject,
                    false => {
                        let t = self.cx.out.types.subst(t, subst);
                        self.inf.instantiate(&mut self.cx.out.types, t, &targs)
                    }
                });
            }
            out.push(own);
        }
        self.inf.give_from(first);
        out
    }

    /// Whether `own` and `goal` unify, kept if `keep`.
    fn meets_open(&mut self, own: &[T], goal: &[T], keep: bool) -> bool {
        let mut pairs = own.iter().zip(goal);
        self.inf.probe();
        let ok = pairs.all(|(&x, &y)| self.inf.unify(x, y, &self.cx.out.types).is_ok());
        self.inf.rollback();
        if ok && keep {
            for (&x, &y) in own.iter().zip(goal) {
                let _ = self.inf.unify(x, y, &self.cx.out.types);
            }
        }
        ok
    }

    /// Whether opaque `Self` of goal `trait_def` over `targs`, its own
    /// arguments still open, publishes a bound that meets it
    /// ([`Body::opaque_bound`]): `run(f(1))` for `fn f<T>(t: T) -> impl
    /// Future<Output = T>` has one before its integer is decided.
    pub(super) fn open_opaque_bound(&mut self, trait_def: u32, targs: &[T]) -> bool {
        self.open_opaque_refs(targs[0], trait_def)
            .into_iter()
            .any(|own| own.len() == targs.len() && self.meets_open(&own, targs, true))
    }

    /// Whether opaque argument `t`, its own arguments still open, takes
    /// what its call's goals (serial `own` on) decide before the goals on
    /// `target` meet its bounds: the callable goals of an associated
    /// function (`by-ref-fold/opponents-wrong-input`: `Wrap::wrap(f)`
    /// decides `A` from `F: FnMut(u16)`, then fails the outer `FnMut(u8)`),
    /// or a goal on `target` the bound would leave a general variable open
    /// in. The outer goals decide the others first, and a failure is the
    /// argument's (`adapter-inputs/wrong`: `accept(wrapped(Byte), &v)`).
    pub(super) fn opaque_argument_first(&mut self, t: T, target: T, own: u32) -> bool {
        let at = self.goals_since(own);
        let node = self.goals[at].node;
        let callable = self.goals[at..].iter().any(|g| {
            g.node == node && {
                let lang = self.cx.out.traits.lang_of(g.def);
                self.cx.k.callable_kind(g.def).is_some()
                    || lang.is_some_and(super::traits::Lang::is_callable)
            }
        });
        if callable && self.associated_use(node) {
            return true;
        }
        let target = self.inf.shallow(target);
        let start = self.goals_since(self.arg_mark).min(at);
        for k in start..at {
            if self.inf.shallow(self.goals[k].targs[0]) != target {
                continue;
            }
            let (def, targs) = (self.goals[k].def, self.goals[k].targs.clone());
            for bound in self.open_opaque_refs(t, def) {
                if bound.len() != targs.len() {
                    continue;
                }
                self.inf.probe();
                let meets = (bound.iter().zip(&targs))
                    .all(|(&x, &y)| self.inf.unify(x, y, &self.cx.out.types).is_ok());
                let open = meets && targs[1..].iter().any(|&t| self.general_open(t));
                self.inf.rollback();
                if meets {
                    if open {
                        return true;
                    }
                    break;
                }
            }
        }
        false
    }

    /// Whether `t` holds an unbound general variable.
    pub(super) fn general_open(&mut self, t: T) -> bool {
        let mut vars = Vec::new();
        self.unbound_vars(t, &mut vars);
        (vars.into_iter()).any(|v| self.inf.var_kind(v) == super::infer::VarKind::General)
    }

    /// The normal form of projection `p` whose opaque `Self` has
    /// arguments still open, its bounds naming the trait
    /// ([`Body::opaque_self_normal`]): the value of the first published
    /// equality that meets `p`'s arguments.
    pub(super) fn open_opaque_value(&mut self, p: &super::infer::Projection) -> Option<T> {
        let &subject = p.targs.first()?;
        let found = self
            .open_opaque_refs(subject, p.def)
            .into_iter()
            .find(|own| own.len() == p.targs.len() + 1 && self.meets_open(own, &p.targs, false))?;
        found.last().copied()
    }

    /// Whether opaque `Self` `self_ty` (canonical, or local with its
    /// arguments complete) has a candidate for projection `p` (trait part
    /// `nt` long) among its bounds ([`Body::projection_candidate`]): one
    /// of its equalities of `p`'s item or bounds of `p`'s trait meets
    /// `p`'s arguments, or none names either (a supertrait's, an impl's
    /// for another trait). rustc's alias-bound candidates: core's
    /// `try_fold(init, NeverShortCircuit::wrap_mut_2(f))` meets `F:
    /// FnMut(B, usize) -> R` through `impl FnMut(A, B) -> Self` once `f`
    /// completed its arguments; an `impl FnMut(A) -> u8` meets no
    /// `FnOnce<(B, u32)>` (the reference's "unambiguous validated
    /// implementation" at the call). `None` for another `Self`.
    pub(super) fn opaque_projection_candidate(
        &mut self,
        p: &super::infer::Projection,
        self_ty: T,
        nt: usize,
    ) -> Option<bool> {
        let t = self.interned_opaque(self_ty);
        let c = match t.as_canon() {
            Some(c) if matches!(self.cx.out.types.kind(c), TyKind::Opaque { .. }) => c,
            Some(_) => return None,
            None => return self.inf.is_local_opaque(t).then_some(true),
        };
        let refs = self.cx.out.opaque_refs(c);
        let mut named = false;
        for r in &refs {
            let items = self.cx.out.types.list(r.targs);
            let n = match () {
                () if r.def == p.def && items.len() == p.targs.len() + 1 => p.targs.len(),
                () if r.def == p.owner && items.len() == nt => nt,
                () => continue,
            };
            named = true;
            let items = items[..n].to_vec();
            self.inf.probe();
            let ok = items
                .iter()
                .zip(&p.targs)
                .all(|(&x, &y)| self.inf.unify(T::canon(x), y, &self.cx.out.types).is_ok());
            self.inf.rollback();
            if ok {
                return Some(true);
            }
        }
        Some(!named)
    }

    /// The signature a closure expected as opened opaque result `e` (a
    /// defining body's hidden variable) takes from its first callable
    /// bound or a bound's callable supertrait, and the least kind of them.
    pub(super) fn defining_callable_sig(&mut self, e: T) -> Option<(T, u8)> {
        use super::traits::Lang;
        let e = self.inf.shallow(e);
        let defining: Vec<(u32, T)> = self.inf.defining.iter().map(|d| (d.0, d.1)).collect();
        let id = defining.into_iter().find(|d| self.inf.shallow(d.1) == e)?.0;
        let refs = self.cx.out.opaques.decls[id as usize].refs.clone();
        let supers: Vec<(TraitRef, u8)> = (refs.iter())
            .filter_map(|r| Some((*r, self.cx.callable_super_kind(r.def, false)?)))
            .collect();
        let kind = supers.iter().map(|s| s.1).min()?;
        let traits = &self.cx.out.traits;
        let source = |def: u32| traits.lang_of(def).and_then(Lang::callable_kind);
        let direct = |def: u32| self.cx.k.callable_kind(def).or_else(|| source(def));
        if !supers.iter().any(|(r, _)| direct(r.def).is_some()) {
            return supers.into_iter().find_map(|(r, _)| {
                let targs: Vec<T> = (self.cx.out.types.list(r.targs).iter())
                    .map(|&t| T::canon(t))
                    .collect();
                Some((self.supertrait_sig((r.def, r.args), &targs, false)?, kind))
            });
        }
        let library = refs.iter().find_map(|r| {
            self.cx.k.callable_kind(r.def)?;
            let targs = self.cx.out.types.list(r.targs);
            (targs.len() == 2).then(|| (T::canon(targs[1]), kind))
        });
        if library.is_some() {
            return library;
        }
        // A source core's callable bound: its inputs' tuple, then the
        // `Output` its equality gives, as a parameter's bound expects
        // ([`Body::source_callable_sig`]; core `flatten_one`'s `move
        // |acc, inner| match inner.into_iter().next() { .. }` as `impl
        // FnMut(Acc, I) -> Acc`). Lifetimes the function's own binder has
        // (`fn f<'a>(..) -> impl Fn(&'a u8)`) stay its own: they are one
        // binder further out within the signature.
        let types = &self.cx.out.types;
        let inputs = refs.iter().find_map(|r| match types.list(r.targs) {
            &[_, inputs] if source(r.def).is_some() => Some(inputs),
            _ => None,
        })?;
        let TyKind::Tuple(items) = types.kind(inputs) else {
            return None;
        };
        let params = types.list(items).to_vec();
        let output = refs.iter().find_map(|q| {
            let &at = traits.assoc_of.get(&q.def)?;
            match types.list(q.targs) {
                &[_, args, value]
                    if args == inputs && traits.decls[at as usize].lang == Some(Lang::FnOnce) =>
                {
                    Some(value)
                }
                _ => None,
            }
        });
        let raw_params: Vec<T> = params.into_iter().map(T::canon).collect();
        let raw_result = match output {
            Some(value) => T::canon(value),
            None => self.inf.new_var(super::infer::VarKind::General),
        };
        if let Some(sig) = self
            .quantified_sig(&raw_params, raw_result)
            .or_else(|| self.quantified_open_sig(&raw_params, raw_result))
        {
            return Some((sig, kind));
        }
        Some((self.outer_sig(&raw_params, raw_result), kind))
    }
}
