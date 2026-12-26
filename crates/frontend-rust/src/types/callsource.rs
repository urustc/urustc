//! A source core's built-in callable implementations (group 5): rustc's
//! `FnOnce`/`FnMut`/`Fn` for function items, safe function pointers and
//! closures, over the inputs' tuple, with `FnOnce::Output` the
//! signature's result.
//!
//! The pinned core declares the three traits (`ops/function.rs`) and
//! implements them for references itself; the other callable types are
//! the compiler's. A goal `S: Fn*<A>` of such an `S` holds when its
//! signature is safe and its inputs' tuple is `A` (a variable `A` takes
//! it: `const_eval_select((x,), compiletime, runtime)`'s `ARG`); a
//! closure's goal records the kind it needs, checked after capture
//! analysis as a library callable goal's is ([`super::closure`]). An
//! unsafe signature or other inputs meet no implementation: the bound's
//! output projection reports it (the reference's "associated type
//! requires an unambiguous validated implementation").
//!
//! The course library's callable traits keep closure typing's signature
//! model ([`super::callable`]).

use super::Typed;
use super::body::Body;
use super::features::Feature;
use super::infer::{Projection, T, View};
use super::solve::Outcome;
use super::traits::{Lang, Traits};
use super::ty::{Conv, List, Region, TyId, TyKind, Types};
use crate::names::{Crate, NONE, ScopeKind};
use crate::syntax::{ItemKind, Kind, NodeId};

impl Body<'_, '_> {
    /// The signature of built-in callable `subject` (a function item, a
    /// function pointer or a closure), if it is one. A function with target
    /// features is not.
    pub(super) fn builtin_callable_sig(&mut self, subject: T) -> Option<(T, Option<u32>)> {
        match self.view(subject) {
            View::FnItem(def, sig, _) => (!self.cx.has_features(def)).then_some((sig, None)),
            View::Function { .. } => Some((subject, None)),
            View::Closure(id) if !self.is_generated(id) => {
                let sig = self.closure_sig_of(id, subject);
                Some((self.owning_signature(id, subject, sig), Some(id)))
            }
            _ => None,
        }
    }

    /// Unifies safe signature `sig`'s inputs' tuple with `args`; its
    /// result, or `None` (nothing bound) when they differ or it is
    /// unsafe.
    pub(super) fn builtin_callable_inputs(&mut self, sig: T, args: T) -> Option<T> {
        let View::Function {
            is_unsafe: false,
            c_abi: Conv::Rust,
            params,
            result,
        } = self.view(sig)
        else {
            return None;
        };
        let types = &self.cx.out.types;
        let items: Vec<T> = (0..self.inf.child_count(params, types))
            .map(|at| self.inf.child(params, types, at))
            .collect();
        let tuple = self.inf.tuple(&items);
        self.inf.probe();
        let ok = self.inf.unify(tuple, args, &self.cx.out.types).is_ok();
        self.inf.rollback();
        if !ok {
            return None;
        }
        let _ = self.inf.unify(tuple, args, &self.cx.out.types);
        Some(result)
    }

    /// Source callable goal `targs[0]: K<targs[1]>` of a built-in
    /// callable type ([`Body::select_goal`]); `None` for another trait or
    /// `Self`.
    pub(super) fn source_callable_outcome(
        &mut self,
        trait_def: u32,
        targs: &[T],
        node: Option<NodeId>,
    ) -> Option<Outcome> {
        let kind = self.cx.out.traits.lang_of(trait_def)?.callable_kind()?;
        let (&subject, &args) = (targs.first()?, targs.get(1)?);
        if matches!(self.view(subject), View::Var(_)) {
            return Some(Outcome::Ambiguous);
        }
        if let Some(outcome) = self.local_opaque_callable(kind, subject, args) {
            return Some(outcome);
        }
        let (sig, closure) = self.builtin_callable_sig(subject)?;
        self.settle_input_projections(args);
        if self.builtin_callable_inputs(sig, args).is_none() {
            return Some(Outcome::Failed);
        }
        if let Some(id) = closure
            && !self.inf.probing()
        {
            let at = node.unwrap_or(self.root);
            self.cx.out.closures.needs.push((
                id,
                kind | super::closure::ORDINARY,
                self.file,
                at.index(),
            ));
        }
        Some(Outcome::Proved)
    }

    /// Settles the pending projections among a callable goal's inputs
    /// `args` before the signature meets them, as rustc normalizes an
    /// impl's nested obligations (core's `TakeWhile<I, P>: Iterator`
    /// where `P: FnMut(&I::Item) -> bool`: `|b: &u8| ..` meets no
    /// `FnMut(&&u8)`, so the method probe finds no applicable `next`,
    /// rather than binding `<I as Iterator>::Item` to `u8` first and
    /// failing at its normal form). One that cannot settle yet stays.
    pub(super) fn settle_input_projections(&mut self, args: T) {
        let mut vars = Vec::new();
        self.unbound_vars(args, &mut vars);
        for var in vars {
            if let Some(at) = self.inf.pending_projection_of(var) {
                let _ = self.settle_projection(at as u32, false);
            }
        }
    }

    /// Source callable goal `subject: K<args>` of a local opaque
    /// application (its arguments still inferred): the first of its
    /// callable bounds of kind `K` or stronger whose inputs meet `args`
    /// binds them (rustc's alias-bound candidates; the reference's, core
    /// `FlattenCompat::iter_fold`'s `self.iter.fold(acc, flatten(&mut
    /// fold))` for `fn flatten<T: IntoIterator, Acc>(..) -> impl
    /// FnMut(Acc, T) -> Acc`). `None` for another `Self`, or when no
    /// bound meets them.
    fn local_opaque_callable(&mut self, kind: u8, subject: T, args: T) -> Option<Outcome> {
        let (id, _, targs) = self.inf.local_opaque(subject)?;
        let refs = self.cx.out.opaques.decls[id as usize].refs.clone();
        for r in refs {
            let traits = &self.cx.out.traits;
            if traits
                .lang_of(r.def)
                .and_then(Lang::callable_kind)
                .is_none_or(|k| k > kind)
            {
                continue;
            }
            let parts = self.cx.out.types.list(r.targs).to_vec();
            let [_, inputs] = parts[..] else {
                continue;
            };
            let own = self.inf.instantiate(&mut self.cx.out.types, inputs, &targs);
            self.inf.probe();
            let ok = self.inf.unify(own, args, &self.cx.out.types).is_ok();
            self.inf.rollback();
            if ok {
                let _ = self.inf.unify(own, args, &self.cx.out.types);
                return Some(Outcome::Proved);
            }
        }
        None
    }

    /// `const |..| ..` at `node` (`const_closures`): the closure `inner`
    /// typed as any, then marked `const` (it meets `[const]` callable
    /// bounds, [`builtin_const`]). The reference's rules: the crate
    /// feature, then a const context (a `const fn`, a constant's or
    /// static's initializer, an inline `const` block), each at the
    /// closure.
    pub(super) fn const_closure(
        &mut self,
        node: NodeId,
        inner: NodeId,
        expect: super::body::Expect,
    ) -> super::TResult<T> {
        if !self.cx.feature(self.file, Feature::ConstClosures) {
            return Err(self.error(node, CONST_CLOSURE_GATE));
        }
        if !self.const_context() {
            return Err(self.error(node, CONST_CLOSURE_CONTEXT));
        }
        self.closure_context.next_const = true;
        let t = self.expr(inner, expect);
        self.closure_context.next_const = false;
        let t = t?;
        let key = crate::names::node_key(self.file, inner.index());
        if let Some(&id) = self.cx.out.closures.of_node.get(&key) {
            self.cx.out.closures.recs[id as usize].is_const = true;
        }
        Ok(t)
    }

    /// Whether the expression being typed is in a const context.
    pub(super) fn const_context(&self) -> bool {
        let owner = self.cx.k.defs[self.def as usize].kind;
        match self.closure_context.inner {
            // Inside a closure only a const closure's body or a later
            // inline `const` block is a const context (`nested/`).
            Some((is_const, depth)) => is_const || self.const_depth > depth,
            None => {
                self.const_depth > 0
                    || self.cx.anon.depth > 0
                    || matches!(
                        owner,
                        crate::names::DefKind::Const
                            | crate::names::DefKind::Static
                            | crate::names::DefKind::Enum
                            | crate::names::DefKind::Variant
                    )
                    || owner == crate::names::DefKind::Function
                        && (fn_is_const(self.cx.k, &self.cx.out, self.def) || self.in_const_trait())
            }
        }
    }

    /// Enters a closure's body: its const-closure context (the closure's
    /// constness and the inline `const` blocks around it), returning the
    /// enclosing one for [`Self::closure_context`]'s restore.
    pub(super) fn enter_closure_context(&mut self) -> ClosureContext {
        let saved = self.closure_context;
        self.closure_context = ClosureContext {
            next_const: false,
            inner: Some((saved.next_const, self.const_depth)),
        };
        saved
    }

    /// Whether this body is a `const trait`'s provided method (not marked
    /// `#[rustc_non_const_trait_method]`): a const context, as core's
    /// `Iterator::count`; [`fn_is_const`] keeps such a member's item
    /// non-const for `const` callable bounds.
    fn in_const_trait(&self) -> bool {
        let traits = &self.cx.out.traits;
        traits.member_of.get(&self.def).is_some_and(|&t| {
            traits
                .const_items
                .contains_key(&traits.decls[t as usize].def)
        }) && !traits.nonconst_members.contains_key(&self.def)
    }

    /// `<S as FnOnce<A>>::Output` of built-in callable `self_ty` whose
    /// inputs' tuple is `A` ([`Body::normalize_one`]); `None` for another
    /// projection, which an implementation or nothing decides.
    pub(super) fn source_callable_output(&mut self, p: &Projection, self_ty: T) -> Option<T> {
        if self.cx.out.traits.lang_of(p.owner) != Some(Lang::FnOnce) {
            return None;
        }
        let args = *p.targs.get(1)?;
        let (sig, _) = self.builtin_callable_sig(self_ty)?;
        self.builtin_callable_inputs(sig, args)
    }

    /// Whether built-in callable `self_ty` meets projection `p`'s
    /// application ([`Body::projection_candidate`]).
    pub(super) fn source_callable_candidate(&mut self, p: &Projection, self_ty: T) -> bool {
        self.inf.probe();
        let hit = self.source_callable_output(p, self_ty).is_some();
        self.inf.rollback();
        hit
    }
}

impl super::Cx<'_> {
    /// [`Body::source_callable_outcome`] in a proof under assumptions
    /// ([`super::Cx::proves`]): a function item, a safe function pointer
    /// or a closure meets source callable goal `raw[0]: K<raw[1]>` when
    /// its safe Rust signature's inputs are the arguments (regions
    /// erased), a closure's kind being at most `K`. A goal that waited on
    /// a closure's environment is proved here after capture analysis
    /// (`FlatMap<_, Map<Range<usize>, fn(usize) -> usize>, C>: Clone`
    /// proves `Map<..>: Iterator`). `None` for another trait or `Self`.
    ///
    /// A LowIR use's needs relate the inputs of a function pointer, and of
    /// a function item whose early lifetimes or type arguments have slots
    /// ([`super::useneeds`]'s `label_item`), to the arguments, as rustc's
    /// trait matching equates them: the slots equal the
    /// arguments' regions at their positions, late-bound regions bind
    /// there. The item's output then names the arguments' regions
    /// (`apply(&x, mk)` of `fn mk<'b, U: 'b>(u: &'b U) -> &'b U` returns
    /// `x`'s borrow). Other signatures keep the typer's regions.
    pub(super) fn source_callable_proves(&mut self, trait_def: u32, raw: &[TyId]) -> Option<bool> {
        let kind = self.out.traits.lang_of(trait_def)?.callable_kind()?;
        let (&subject, &args) = (raw.first()?, raw.get(1)?);
        let types = &mut self.out.types;
        let sig = match types.kind(subject) {
            TyKind::FnItem { sig, .. } => sig,
            TyKind::Function { .. } => subject,
            TyKind::Closure { id, targs, .. } => {
                let shape = types
                    .closures
                    .get(id as usize)
                    .copied()
                    .filter(|s| s.sig != NONE)?;
                if shape.generated.is_some() {
                    return None;
                }
                let lends = kind < 2 && types.lends(id);
                if shape.kind > kind || lends {
                    return Some(false);
                }
                match targs == shape.identity {
                    true => shape.sig,
                    false => {
                        let args = types.list(targs).to_vec();
                        types.subst(
                            shape.sig,
                            super::ty::Subst {
                                regions: None,
                                types: &args,
                            },
                        )
                    }
                }
            }
            _ => return None,
        };
        let TyKind::Function {
            binders,
            is_unsafe: false,
            c_abi: Conv::Rust,
            params,
            ..
        } = types.kind(sig)
        else {
            return Some(false);
        };
        let items = types.list(params).to_vec();
        let written = types.tuple(&items);
        let mut memo = crate::names::FxMap::default();
        let (inputs, erased) = match self.proofs.use_site {
            true => (
                super::declproof::erase_deep(types, written, &mut memo),
                super::declproof::erase_deep(types, args, &mut memo),
            ),
            false => (
                super::declproof::erase_outer(types, written, 0, &mut memo),
                super::declproof::erase_outer(types, args, 0, &mut memo),
            ),
        };
        let holds = super::declproof::match_erased(types, inputs, erased, &[], &mut []);
        let named =
            |types: &Types, list: List| types.list(list).iter().any(|&t| types.has_regions(t));
        let slotted = !self.semantics
            && match types.kind(subject) {
                TyKind::FnItem { args, targs, .. } => {
                    args != List::EMPTY
                        || named(types, targs)
                        || (types.list(params).iter()).any(|&t| types.mentions_region(t))
                }
                // (An input `&'static u8` meets a quantified argument's
                // lifetime, the language profile.)
                TyKind::Function { params, .. } => named(types, params) || types.has_regions(args),
                _ => false,
            };
        if holds && slotted && self.proofs.needs.is_some() {
            // The signature's binder opens at the arguments' regions, and
            // what it says of outer lifetimes is one binder less deep
            // (`type F: Fn(&'a u8)` defined `fn(&'a u8)`).
            let mut late = vec![None; usize::from(binders)];
            late_regions(&self.out.types, (written, args), 0, &mut late);
            let late: Vec<Region> = (late.into_iter())
                .map(|r| r.unwrap_or(Region::STATIC))
                .collect();
            let opened = self.out.types.open_binder(written, &late);
            self.relate(opened, args, &[], &mut [], None);
        }
        if holds
            && self.proofs.needs.is_some()
            && let Some(sig) = self.out.marked_signature(subject)
            && let TyKind::Function {
                binders, params, ..
            } = self.out.types.kind(sig)
        {
            let inputs = self.out.types.list(params).to_vec();
            let inputs = self.out.types.tuple(&inputs);
            let mut late = vec![None; usize::from(binders)];
            self.relate(inputs, args, &[], &mut [], Some(&mut late));
        }
        Some(holds)
    }
}

/// `<S as FnOnce<A>>::Output` of canonical built-in callable `S` (a
/// function item or a safe function pointer) whose inputs' tuple is `A`,
/// for a signature's normalization; `None` otherwise.
///
/// The signature's own late-bound regions take the regions `A` has at
/// their positions (rustc instantiates the binder and unifies the inputs:
/// `<format_exact as FnOnce<(&'1 mut [u8],)>>::Output` of `fn
/// format_exact<'a>(&'a mut [u8]) -> &'a [u8]` is `&'1 [u8]`, core's
/// `fmt/float.rs`); a region of the binder no input names stays `'static`.
/// Other regions of the result are as the signature states them.
pub(super) fn builtin_output(
    types: &mut Types,
    traits: &Traits,
    owner: u32,
    targs: List,
) -> Option<TyId> {
    if traits.lang_of(owner) != Some(Lang::FnOnce) {
        return None;
    }
    let &[subject, args] = types.list(targs) else {
        return None;
    };
    let sig = match types.kind(subject) {
        TyKind::FnItem { sig, .. } => sig,
        TyKind::Function { .. } => subject,
        _ => return None,
    };
    let TyKind::Function {
        binders,
        is_unsafe: false,
        c_abi: Conv::Rust,
        params,
        result,
    } = types.kind(sig)
    else {
        return None;
    };
    let TyKind::Tuple(items) = types.kind(args) else {
        return None;
    };
    let (own, given) = (types.list(params), types.list(items));
    let same = own.len() == given.len()
        && own
            .iter()
            .zip(given)
            .all(|(&a, &b)| super::assoc::same_erased(types, a, b));
    if !same {
        return None;
    }
    if !types.has_regions(result) {
        return Some(result);
    }
    let mut found = Vec::new();
    super::semantic::regions_of(types, result, &mut found);
    if binders == 0
        && found
            .iter()
            .all(|r| !matches!(r.as_bound(), Some((1.., _))))
    {
        return Some(result);
    }
    let mut late: Vec<Option<Region>> = vec![None; usize::from(binders)];
    let pairs: Vec<(TyId, TyId)> = own.iter().copied().zip(given.iter().copied()).collect();
    for (a, b) in pairs {
        late_regions(types, (a, b), 0, &mut late);
    }
    // Indices past the binder (an inferred signature's unshifted outer
    // regions) map to themselves; those of the binders outside it move
    // out of it (`<fn() -> &'a u8 as FnOnce<()>>::Output`).
    let width = found
        .iter()
        .filter_map(|r| r.as_bound())
        .map(|(_, i)| i as usize + 1)
        .fold(usize::from(binders), usize::max);
    let map: Vec<Region> = (0..width)
        .map(|i| match late.get(i) {
            Some(found) => found.unwrap_or(Region::STATIC),
            None => Region::bound(0, i as u32),
        })
        .collect();
    Some(types.open_binder(result, &map))
}

/// What normalizes a type in the place a concrete call is read.
pub(super) type Normal<'a> = &'a mut dyn FnMut(&mut Typed, TyId) -> TyId;

impl Typed {
    /// Whether the constant evaluator may run function `def`: a `const
    /// fn` or a const impl's member ([`fn_is_const`]).
    pub fn const_callable(&self, k: &Crate, def: u32) -> bool {
        fn_is_const(k, self, def)
    }

    /// `<C as FnOnce<A>>::Output` of a typed closure `C` under its
    /// application's arguments whose inputs' tuple is `A` up to regions,
    /// its regions erased, for a concrete selection's equality binding
    /// ([`Typed::bind_equalities`]: core's `Filter::count` maps by
    /// `to_usize`'s closure, whose `B` of `impl<B, I, F: FnMut(I::Item)
    /// -> B> Iterator for Map<I, F>` its result binds); `None` otherwise.
    /// A signature's normalization keeps the projection, whose regions the
    /// region checker relates through the closure's own signature.
    pub(super) fn closure_output(&mut self, projection: TyId, normal: Normal<'_>) -> Option<TyId> {
        let TyKind::Projection { owner, targs, .. } = self.types.kind(projection) else {
            return None;
        };
        self.callable_result(owner, targs, normal)
    }

    /// [`Typed::closure_output`] of trait `owner`'s projection over
    /// `targs`.
    pub(super) fn callable_result(
        &mut self,
        owner: u32,
        targs: List,
        normal: Normal<'_>,
    ) -> Option<TyId> {
        if self.traits.lang_of(owner) != Some(Lang::FnOnce) {
            return None;
        }
        let &[subject, args] = self.types.list(targs) else {
            return None;
        };
        self.closure_result((subject, args), normal)
    }

    /// The result of calling built-in callable `subject` through an
    /// ordinary callable trait with inputs' tuple `args`.
    pub(super) fn call_result(
        &mut self,
        (subject, args): (TyId, TyId),
        normal: Normal<'_>,
    ) -> Option<TyId> {
        let once = self.traits.lang_trait(Lang::FnOnce)?;
        let targs = self.types.intern_list(&[subject, args]);
        builtin_output(&mut self.types, &self.traits, once, targs)
            .or_else(|| self.closure_result((subject, args), normal))
    }

    /// The result, regions erased, of calling closure type `subject`
    /// through an ordinary callable trait with inputs' tuple `args`. Its
    /// signature's inputs meet them normalized under its application's
    /// arguments (`|x| ..` is a `fn(I::Item)` in `fn m<I: Iterator>(i:
    /// I)`, which an `m::<vec::IntoIter<u8>>` calls with a `u8`). An
    /// instance's trait results are what its arguments make of them.
    fn closure_result(
        &mut self,
        (subject, args): (TyId, TyId),
        normal: Normal<'_>,
    ) -> Option<TyId> {
        let TyKind::Closure { id, targs, .. } = self.types.kind(subject) else {
            return None;
        };
        let shape = (self.types.closures.get(id as usize).copied()).filter(|s| s.sig != NONE)?;
        let sig = match targs == shape.identity {
            true => shape.sig,
            false => {
                let types = self.types.list(targs).to_vec();
                let regions = None;
                (self.types).subst(
                    shape.sig,
                    super::ty::Subst {
                        regions,
                        types: &types,
                    },
                )
            }
        };
        let (TyKind::Function { params, result, .. }, TyKind::Tuple(items)) =
            (self.types.kind(sig), self.types.kind(args))
        else {
            return None;
        };
        let (own, given) = (
            self.types.list(params).to_vec(),
            self.types.list(items).to_vec(),
        );
        if own.len() != given.len() {
            return None;
        }
        let mut selected = |this: &mut Self, mut ty: TyId| {
            if this.types.has_projections(ty) {
                ty = normal(this, ty);
            }
            match this.opaques.revealing && this.types.has_trait_results(ty) {
                true => this.reveal(ty),
                false => ty,
            }
        };
        for (mut input, given) in own.into_iter().zip(given) {
            if input != given {
                input = selected(self, input);
            }
            if !super::assoc::same_erased(&self.types, input, given) {
                return None;
            }
        }
        // An async closure's is the future that owns it.
        Some(match shape.futures {
            Some(futures) => self.types.future_of(futures.owning, targs),
            None if self.opaques.revealing && self.types.has_trait_results(result) => {
                let result = self.reveal(result);
                self.types.erase_regions(result)
            }
            None => self.types.erase_regions(result),
        })
    }
}

/// Records in `late` the region `given` has where `own` (`depth` binders
/// inside a signature) names the signature's late-bound region
/// `bound(depth, i)`, moved out of those binders; a region one of
/// `given`'s own binders binds is no outer region and is skipped.
pub(super) fn late_regions(
    types: &Types,
    (own, given): (TyId, TyId),
    depth: u32,
    late: &mut [Option<Region>],
) {
    // The same type still names the binder's regions: `bound(0, k)` is
    // positional (`&'c u8` of the signature and the item's `&'a u8`).
    if depth > 64 || own == given && !types.has_regions(own) {
        return;
    }
    let region = |r: Region, g: Region, late: &mut [Option<Region>]| {
        let Some((d, i)) = r.as_bound() else {
            return;
        };
        let Some(slot) = late
            .get_mut(i as usize)
            .filter(|s| d == depth && s.is_none())
        else {
            return;
        };
        *slot = match g.as_bound() {
            Some((e, _)) if e < depth => return,
            Some((e, j)) => Some(Region::bound(e - depth, j)),
            None => Some(g),
        };
    };
    match (types.kind(own), types.kind(given)) {
        (
            TyKind::Reference {
                region: r,
                referent: x,
                ..
            },
            TyKind::Reference {
                region: g,
                referent: y,
                ..
            },
        ) => {
            region(r, g, late);
            late_regions(types, (x, y), depth, late);
        }
        (
            TyKind::Adt {
                args: r, targs: x, ..
            },
            TyKind::Adt {
                args: g, targs: y, ..
            },
        )
        | (
            TyKind::Opaque {
                args: r, targs: x, ..
            },
            TyKind::Opaque {
                args: g, targs: y, ..
            },
        )
        | (
            TyKind::Projection {
                args: r, targs: x, ..
            },
            TyKind::Projection {
                args: g, targs: y, ..
            },
        ) => {
            let raws: Vec<(u32, u32)> = types
                .list(r)
                .iter()
                .copied()
                .zip(types.list(g).iter().copied())
                .collect();
            for (p, q) in raws {
                region(Region::from_raw(p), Region::from_raw(q), late);
            }
            let items: Vec<(TyId, TyId)> = types
                .list(x)
                .iter()
                .copied()
                .zip(types.list(y).iter().copied())
                .collect();
            for pair in items {
                late_regions(types, pair, depth, late);
            }
        }
        (TyKind::Tuple(x), TyKind::Tuple(y)) => {
            let items: Vec<(TyId, TyId)> = types
                .list(x)
                .iter()
                .copied()
                .zip(types.list(y).iter().copied())
                .collect();
            for pair in items {
                late_regions(types, pair, depth, late);
            }
        }
        (TyKind::Pointer { pointee: x, .. }, TyKind::Pointer { pointee: y, .. })
        | (TyKind::Slice(x), TyKind::Slice(y))
        | (TyKind::Array { elem: x, .. }, TyKind::Array { elem: y, .. })
        | (TyKind::ArrayN { elem: x, .. }, TyKind::ArrayN { elem: y, .. }) => {
            late_regions(types, (x, y), depth, late)
        }
        (
            TyKind::Function {
                params: x,
                result: r,
                ..
            },
            TyKind::Function {
                params: y,
                result: g,
                ..
            },
        ) => {
            let items: Vec<(TyId, TyId)> = types
                .list(x)
                .iter()
                .copied()
                .zip(types.list(y).iter().copied())
                .collect();
            for pair in items.into_iter().chain([(r, g)]) {
                late_regions(types, pair, depth + 1, late);
            }
        }
        _ => {}
    }
}

/// A `const` closure without the crate's `const_closures` feature. The
/// const-closure context of the node being typed: whether the closure
/// about to be typed is `const`, and the innermost enclosing closure's
/// constness and inline `const` block depth at its body.
#[derive(Clone, Copy, Default)]
pub(super) struct ClosureContext {
    pub next_const: bool,
    pub inner: Option<(bool, u32)>,
}

const CONST_CLOSURE_GATE: &str =
    "const closure requires const_closures or its actual keyword allowance";
/// A `const` closure in a runtime body.
const CONST_CLOSURE_CONTEXT: &str = "cannot use const closures outside of const contexts";

/// A built-in callable's `const` callable bound that does not hold, past
/// a body whose message its formatting does not reach.
const CONTRACT: &str = "trait obligation requires an unambiguous matching assumption or implementation; diagnostic contract: ";
/// A function item or nominal type below the crate root.
const NESTED: &str = "diagnostic nested declaration path formatting is not implemented";
/// A reference, a closure or another type the formatting skips.
const SHAPE: &str = "diagnostic formatting for this typed source shape is not implemented";

/// Whether built-in callable `actual` meets a `const` (or, in a const
/// context, `[const]`) callable bound ([`super::constcall`]) in `owner`'s
/// context: a `const fn` item does, as does a const trait's member item
/// whose `Self: [const] Trait` holds (core's `Option::as_deref` maps by
/// `Deref::deref` under `T: [const] Deref`), a function pointer or
/// closure never; `None` for another type.
pub(super) fn builtin_const(k: &Crate, typed: &Typed, owner: u32, actual: TyId) -> Option<bool> {
    match typed.types.kind(actual) {
        TyKind::FnItem { def, .. } if typed.traits.member_of.contains_key(&def) => Some(
            super::constcall::classify(k, typed, owner, actual)
                == Some(super::constcall::ConstCall::Allowed),
        ),
        TyKind::FnItem { def, .. } => Some(fn_is_const(k, typed, def)),
        TyKind::Closure { id, .. } => Some(
            typed
                .closures
                .recs
                .get(id as usize)
                .is_some_and(|r| r.is_const),
        ),
        TyKind::Function { .. } => Some(false),
        _ => None,
    }
}

/// Whether function `def` is a `const fn` or a const impl's member.
pub(super) fn fn_is_const(k: &Crate, typed: &Typed, def: u32) -> bool {
    let d = k.defs[def as usize];
    if d.file == NONE {
        return matches!(
            k.imported.decl(def),
            Some((_, crate::metadata::Decl::Function { is_const: true, .. }))
        );
    }
    let traits = &typed.traits;
    if traits.impl_member.get(&def).is_some_and(|&at| {
        traits
            .const_items
            .contains_key(&traits.impls[at as usize].self_def)
    }) || traits.const_inherent.contains_key(&def)
    {
        return true;
    }
    let ast = &k.files[d.file as usize].ast;
    match ast.node(NodeId::from_index(d.node)).kind {
        Kind::Item(id) => matches!(ast.item(id).kind, ItemKind::Function(sig) if sig.is_const),
        _ => false,
    }
}

/// The reference's error for built-in callable `actual` at a `const`
/// bound of source callable trait `trait_def` over inputs `args` (the
/// callee's parameters `params` read as `targs`): the pinned traits'
/// `rustc_on_unimplemented` message and label (`expected an
/// `{This:resolved}` closure, found `{Self}``), with its note for no
/// inputs; the reference pins those declarations, so their text is
/// theirs. A nested declaration or an unrendered shape is its
/// diagnostic contract's error.
pub(super) fn const_bound_message(
    k: &Crate,
    typed: &Typed,
    (trait_def, args): (u32, TyId),
    actual: TyId,
    (params, targs): (&[TyId], &[TyId]),
) -> &'static str {
    let r = Render {
        k,
        types: &typed.types,
        params,
        targs,
    };
    let inputs = match typed.types.kind(r.mapped(args)) {
        TyKind::Tuple(items) => typed
            .types
            .list(items)
            .iter()
            .map(|&t| r.ty(t))
            .collect::<Result<Vec<_>, _>>(),
        _ => r.ty(args).map(|one| vec![one]),
    };
    let (inputs, found) = match inputs.and_then(|i| r.ty(actual).map(|f| (i, f))) {
        Ok(pair) => pair,
        Err(contract) => return leak(format!("{CONTRACT}{contract}")),
    };
    let name = k.name(k.defs[trait_def as usize].name);
    let message = format!(
        "expected an `{name}({})` closure, found `{found}`",
        inputs.join(", ")
    );
    let mut text = format!("{message}\nlabel: {message}");
    if inputs.is_empty() {
        text.push_str(&format!(
            "\nnote: wrap the `{found}` in a closure with no arguments: `|| {{ /* code */ }}`"
        ));
    }
    leak(text)
}

/// The diagnostic ends type checking; its text lives as long as the
/// process.
pub(super) fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// Types as the reference's callable diagnostic prints them; a callee's
/// parameter reads as its argument.
struct Render<'a> {
    k: &'a Crate,
    types: &'a Types,
    params: &'a [TyId],
    targs: &'a [TyId],
}

impl Render<'_> {
    fn ty(&self, ty: TyId) -> Result<String, &'static str> {
        let types = self.types;
        let list = |items: List| {
            types
                .list(items)
                .iter()
                .map(|&t| self.ty(t))
                .collect::<Result<Vec<_>, _>>()
        };
        Ok(match types.kind(ty) {
            TyKind::Never => "!".to_owned(),
            TyKind::Prim(p) => crate::names::PRIMITIVES[p as usize].to_owned(),
            TyKind::Tuple(items) => match list(items)?.as_slice() {
                [one] => format!("({one},)"),
                items => format!("({})", items.join(", ")),
            },
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => format!(
                "[{}; {}]",
                self.ty(elem)?,
                (len_hi as u64) << 32 | len_lo as u64
            ),
            TyKind::Pointer { mutable, pointee } => format!(
                "*{} {}",
                if mutable { "mut" } else { "const" },
                self.ty(pointee)?
            ),
            TyKind::Function {
                is_unsafe,
                params,
                result,
                ..
            } => {
                let prefix = if is_unsafe { "unsafe " } else { "" };
                let result = match types.kind(result) {
                    TyKind::Tuple(items) if types.list(items).is_empty() => String::new(),
                    _ => format!(" -> {}", self.ty(result)?),
                };
                format!("{prefix}fn({}){result}", list(params)?.join(", "))
            }
            TyKind::FnItem { def, sig, .. } => {
                self.at_root(def)?;
                format!(
                    "{} {{{}}}",
                    self.ty(sig)?,
                    self.k.name(self.k.defs[def as usize].name)
                )
            }
            TyKind::Adt { def, targs, .. } => {
                self.at_root(def)?;
                let name = self.k.name(self.k.defs[def as usize].name);
                match list(targs)?.as_slice() {
                    [] => name.to_owned(),
                    args => format!("{name}<{}>", args.join(", ")),
                }
            }
            TyKind::Param { def, .. } => match self.mapped(ty) {
                arg if arg != ty => self.ty(arg)?,
                _ => self.k.name(self.k.defs[def as usize].name).to_owned(),
            },
            _ => return Err(SHAPE),
        })
    }

    /// Callee parameter `ty`'s argument, else `ty`.
    fn mapped(&self, ty: TyId) -> TyId {
        match self.params.iter().position(|&p| p == ty) {
            Some(at) if at < self.targs.len() => self.targs[at],
            _ => ty,
        }
    }

    /// Whether `def` is declared in the crate root's module (else the
    /// nested-path contract).
    fn at_root(&self, def: u32) -> Result<(), &'static str> {
        let d = self.k.defs[def as usize];
        let scope = self.k.scopes.get(d.scope as usize);
        match d.file != NONE && scope.is_some_and(|s| s.kind == ScopeKind::Module && s.module == 0)
        {
            true => Ok(()),
            false => Err(NESTED),
        }
    }
}
