//! Use-site lifetime requirements of trait selection: what a body's item
//! use (a path or a method call) requires of regions through the proofs
//! of its trait predicates, for the region check to replay.
//!
//! Body selection matches up to regions. Once a body's types resolve,
//! each use's predicates (its item's and, for a trait member, the trait
//! goal itself) are proved again by the declaration prover
//! ([`super::declproof`]) over the use's arguments with every region the
//! region check makes fresh at the use replaced by a numbered slot,
//! recording what the proof requires ([`super::declregions`]): an
//! assumption's regions equal the goal's, an impl's lifetimes bind the
//! goal's regions and its outlives predicates hold under them.
//!
//! Slots are `Region::var(n)`: `1 + i` the use's item region `i` (its
//! lifetime parameter in index order), then the free regions of its type
//! arguments in the region check's fold order ([`crate::regions::rty`]);
//! `bound(0, j)` is the body owner's lifetime `j`. The records are keyed
//! by the use's node; the region check requires each pair at the body
//! block. Scratch types roll back.

use super::Cx;
use super::assocconst::ConstOwner;
use super::body::{Body, PFact};
use super::callable::Callable;
use super::declregions::{ALIAS_EQUATIONS, RNode};
use super::infer::T;
use super::regionfold::{RegionFold, fold_regions};
use super::traits::TraitRef;
use super::ty::{List, Region, Subst, TyId, TyKind, Types};
use crate::names::{Crate, DefKind, FxMap, FxSet, NONE, Ns};
use crate::regions::rty;
use crate::syntax::{Kind, NodeId};

impl Cx<'_> {
    /// Whether a body's recorded uses are read by the region check's
    /// checks: LowIR's and the plain types view's, whose source core
    /// bodies are otherwise typed as the semantic view's.
    pub(super) fn records_uses(&self) -> bool {
        !self.semantics || self.types_view
    }

    /// A use's type argument `ty` (at position `at`) with each region the
    /// region check makes fresh at the use (free ones but `'static`; a
    /// dot call's plain receiver argument's `'static` ones too,
    /// [`DeclProofs::slot_statics`], [`fresh_statics`]) replaced by slot
    /// `next`, in the region check's fold order.
    ///
    /// [`DeclProofs::slot_statics`]: super::declproof::DeclProofs::slot_statics
    fn label_targ(&mut self, (at, ty): (usize, TyId), depth: u32, next: &mut u32) -> TyId {
        let keep = !(at < self.proofs.slot_statics
            && !writes_argument(self.proofs.slot_written, at)
            && fresh_statics(&self.out.types, ty));
        let labels = Labels {
            keep_static: keep,
            unbound: true,
        };
        self.label_with(ty, depth, next, labels)
    }

    /// [`Self::label_targ`] of the regions `labels` takes.
    pub(super) fn label_with(
        &mut self,
        ty: TyId,
        depth: u32,
        next: &mut u32,
        labels: Labels,
    ) -> TyId {
        let mut region = |r: Region, depth: u32| match r.as_bound() {
            Some((d, _)) if d < depth => r,
            None if labels.keep_static && r == Region::STATIC => r,
            _ => {
                *next += 1;
                Region::var(*next - 1)
            }
        };
        let kind = self.out.types.kind(ty);
        let kind = match kind {
            TyKind::Tuple(items) => {
                let items: Vec<TyId> = self.out.types.list(items).to_vec();
                let items: Vec<TyId> = items
                    .into_iter()
                    .map(|t| self.label_with(t, depth, next, labels))
                    .collect();
                return self.out.types.tuple(&items);
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => TyKind::Array {
                elem: self.label_with(elem, depth, next, labels),
                len_lo,
                len_hi,
            },
            TyKind::Slice(elem) => TyKind::Slice(self.label_with(elem, depth, next, labels)),
            TyKind::Pattern { base, pat } => TyKind::Pattern {
                base: self.label_with(base, depth, next, labels),
                pat,
            },
            TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
                mutable,
                pointee: self.label_with(pointee, depth, next, labels),
            },
            TyKind::Reference {
                mutable,
                region: r,
                referent,
            } => {
                let r = region(r, depth);
                TyKind::Reference {
                    mutable,
                    region: r,
                    referent: self.label_with(referent, depth, next, labels),
                }
            }
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let mut items: Vec<TyId> = self.out.types.list(params).to_vec();
                items.push(result);
                for item in &mut items {
                    if labels.unbound {
                        let mut unbound = Unbound(binders.into());
                        *item = fold_regions(&mut self.out.types, *item, 0, &mut unbound);
                    }
                    *item = self.label_with(*item, depth + 1, next, labels);
                }
                let result = items.pop().expect("the result");
                let params = items;
                return self.out.types.function_abi(
                    u32::from(binders),
                    &params,
                    result,
                    is_unsafe,
                    c_abi,
                );
            }
            TyKind::Adt { def, args, targs } => {
                let mut raws: Vec<u32> = self.out.types.list(args).to_vec();
                // An aggregate the typer left without region arguments (a
                // struct expression with no expectation) has a fresh
                // region per lifetime parameter in the region check's
                // arguments (`regions::rty::RTypes::fill_adts`): each is
                // a slot, so later slots keep the region check's fold
                // order (`(*w.ix()).bump()` for `let mut w = W { r: &mut
                // a }`).
                if raws.is_empty() {
                    raws = vec![Region::AUTOREF.raw(); self.out.generics_of(def).0.len()];
                }
                let raws: Vec<u32> = raws
                    .into_iter()
                    .map(|raw| region(Region::from_raw(raw), depth).raw())
                    .collect();
                let args = self.out.types.intern_list(&raws);
                let targs = self.label_list(targs, depth, next, labels);
                TyKind::Adt { def, args, targs }
            }
            // An opaque application's captured lifetimes are slots in the
            // region check's fold order, as an aggregate's are (its
            // bounds hold under them, `f(&a)` of `fn f<'x>(_: &'x u8) ->
            // impl Read<'x>` meets `T: Read<'static>` only if `'x` does).
            TyKind::Opaque { id, args, targs } => {
                let raws: Vec<u32> = self.out.types.list(args).to_vec();
                let raws: Vec<u32> = raws
                    .into_iter()
                    .map(|raw| region(Region::from_raw(raw), depth).raw())
                    .collect();
                let args = self.out.types.intern_list(&raws);
                let targs = self.label_list(targs, depth, next, labels);
                TyKind::Opaque { id, args, targs }
            }
            // An object's regions are slots in the region check's fold
            // order too: its lifetime arguments and type arguments under
            // its binder, then its bound (`quantified-result-escape`:
            // `x.get(y)` on `dyn T<'c, A = &'c u8>` returns `&'c u8`).
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region: r,
            } => {
                let types = &self.out.types;
                let inner = depth + types.object_level(types.list(shape));
                let raws: Vec<u32> = types.list(args).to_vec();
                let raws: Vec<u32> = raws
                    .into_iter()
                    .map(|raw| region(Region::from_raw(raw), inner).raw())
                    .collect();
                let args = self.out.types.intern_list(&raws);
                let targs = self.label_list(targs, inner, next, labels);
                let r = match r.as_bound() {
                    Some((d, _)) if d < depth => r,
                    None if labels.keep_static && r == Region::STATIC => r,
                    _ => {
                        *next += 1;
                        Region::var(*next - 1)
                    }
                };
                TyKind::Dynamic {
                    shape,
                    args,
                    targs,
                    region: r,
                }
            }
            TyKind::ArrayN { elem, len } => {
                let elem = self.label_with(elem, depth, next, labels);
                let len = self.label_with(len, depth, next, labels);
                TyKind::ArrayN { elem, len }
            }
            // A projection's regions are slots in the region check's
            // fold order (its lifetime arguments, then its type
            // arguments'), as an aggregate's are: an alias bound's proof
            // then relates the goal to the use's own argument regions.
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } => {
                let raws: Vec<u32> = self.out.types.list(args).to_vec();
                let raws: Vec<u32> = raws
                    .into_iter()
                    .map(|raw| region(Region::from_raw(raw), depth).raw())
                    .collect();
                let args = self.out.types.intern_list(&raws);
                let targs = self.label_list(targs, depth, next, labels);
                TyKind::Projection {
                    def,
                    owner,
                    args,
                    targs,
                }
            }
            // Another crate's closure names its environment's lifetimes
            // ([`crate::regions::published`]), erased ones too; a future
            // of an async closure's call those of the call
            // ([`rty::Origin::Call`]), which the call's proof relates.
            TyKind::Closure { id, args, targs }
                if args != List::EMPTY
                    || self.out.closures.recs[id as usize].is_imported()
                    || self.out.types.closures[id as usize].is_call_future() =>
            {
                let mut raws: Vec<u32> = self.out.types.list(args).to_vec();
                if raws.is_empty() {
                    let count = match self.out.closures.recs[id as usize].is_imported() {
                        true => rty::env_regions(&self.out.types, id),
                        false => (rty::future_origins(&self.out.types, id).into_iter())
                            .filter(|&origin| origin == rty::Origin::Call)
                            .count(),
                    };
                    raws = vec![Region::AUTOREF.raw(); count];
                }
                let raws: Vec<u32> = raws
                    .into_iter()
                    .map(|raw| region(Region::from_raw(raw), depth).raw())
                    .collect();
                let args = self.out.types.intern_list(&raws);
                let targs = self.label_list(targs, depth, next, labels);
                TyKind::Closure { id, args, targs }
            }
            // A declared item's marker is no region; a LowIR use's item
            // has a slot per early lifetime.
            TyKind::FnItem {
                def,
                sig,
                args,
                targs,
            } if args == self.out.types.item_marker => {
                match self.label_item(def, targs, depth, next, labels) {
                    Some((args, sig, targs)) => TyKind::FnItem {
                        def,
                        sig,
                        args,
                        targs,
                    },
                    None => TyKind::FnItem {
                        def,
                        sig,
                        args,
                        targs: self.label_list(targs, depth, next, labels),
                    },
                }
            }
            TyKind::FnItem {
                def,
                sig,
                args,
                targs,
            } => {
                let raws: Vec<u32> = self.out.types.list(args).to_vec();
                let raws: Vec<u32> = raws
                    .into_iter()
                    .map(|raw| region(Region::from_raw(raw), depth).raw())
                    .collect();
                let args = self.out.types.intern_list(&raws);
                let targs = self.label_list(targs, depth, next, labels);
                TyKind::FnItem {
                    def,
                    sig,
                    args,
                    targs,
                }
            }
            _ => return ty,
        };
        self.out.types.intern(kind)
    }

    /// A LowIR use's function item `def` over `targs` without region
    /// arguments: a slot per early lifetime, as the region check gives the
    /// item a region each ([`crate::regions::rty`]), then its type
    /// arguments' slots; its signature is the declaration's under them,
    /// its late lifetimes still bound. A source core's `FnOnce::Output` of
    /// the item then names its early lifetimes' slots (`F: FnOnce(A) -> B`
    /// at `call(x, mk)` of `fn mk<'b, U: 'b>(_: U) -> Option<&'b U>` makes
    /// `B`'s region the item's, not `'static`: serde_core's
    /// `T::Owned::deserialize(d).map(Cow::Owned)`). An item without early
    /// lifetimes keeps its marker; `None` for one without arguments, whose
    /// signature is its declaration's.
    fn label_item(
        &mut self,
        def: u32,
        targs: List,
        depth: u32,
        next: &mut u32,
        labels: Labels,
    ) -> Option<(List, TyId, List)> {
        if !self.records_uses() {
            return None;
        }
        let early: Vec<bool> = (self.out.generics_of(def).0.iter())
            .map(|p| p.early)
            .collect();
        if !early.contains(&true) && targs == List::EMPTY {
            return None;
        }
        let declared = *self.out.def_ty.get(def as usize)?;
        if declared == crate::names::NONE {
            return None;
        }
        let TyKind::FnItem { sig, .. } = self.out.types.kind(declared) else {
            return None;
        };
        let TyKind::Function {
            binders,
            is_unsafe,
            c_abi,
            params,
            result,
        } = self.out.types.kind(sig)
        else {
            return None;
        };
        let mut raws = Vec::new();
        let regions: Vec<Region> = (early.iter().enumerate())
            .map(|(i, &is_early)| match is_early {
                true => {
                    *next += 1;
                    raws.push(Region::var(*next - 1).raw());
                    Region::var(*next - 1)
                }
                false => Region::bound(0, i as u32),
            })
            .collect();
        let targs = self.label_list(targs, depth, next, labels);
        let items: Vec<TyId> = self.out.types.list(targs).to_vec();
        let s = Subst {
            regions: Some(&regions),
            types: &items,
        };
        let params: Vec<TyId> = self.out.types.list(params).to_vec();
        let params: Vec<TyId> = (params.into_iter())
            .map(|p| self.out.types.subst(p, s))
            .collect();
        let result = self.out.types.subst(result, s);
        let types = &mut self.out.types;
        let sig = types.function_abi(u32::from(binders), &params, result, is_unsafe, c_abi);
        let args = match raws.is_empty() {
            true => types.item_marker,
            false => types.intern_list(&raws),
        };
        Some((args, sig, targs))
    }

    fn label_list(&mut self, list: List, depth: u32, next: &mut u32, labels: Labels) -> List {
        if list == List::EMPTY {
            return list;
        }
        let items: Vec<TyId> = self.out.types.list(list).to_vec();
        let items: Vec<TyId> = items
            .into_iter()
            .map(|t| self.label_with(t, depth, next, labels))
            .collect();
        self.out.types.intern_list(&items)
    }

    /// Declared result `result` of item `def`, or for an associated type
    /// an own bound states (`-> Q::Item` of `Q: Stream<Item = P::Item>`)
    /// what it states (`P::Item`), which the call's regions come through.
    fn result_by_bounds(&mut self, def: u32, result: TyId) -> TyId {
        let TyKind::Projection {
            def: item,
            args,
            targs,
            ..
        } = self.out.types.kind(result)
        else {
            return result;
        };
        let (types, traits) = (&self.out.types, &self.out.traits);
        let of = types.list(targs);
        let stated = traits.preds_of(def).iter().find_map(|p| {
            let (&value, applied) = types.list(p.tref.targs).split_last()?;
            (p.tref.def == item && p.tref.args == args && applied == of).then_some(value)
        });
        stated.unwrap_or(result)
    }

    /// Whether the declared type of constant `def`, an inherent impl's or
    /// a trait's, names projections, which each use normalizes as a call
    /// does its result.
    pub(super) fn projects_const(&self, def: u32) -> bool {
        let ty = self.out.def_ty[def as usize];
        !self.semantics
            && ty != crate::names::NONE
            && self.out.types.has_projections(ty)
            && matches!(
                self.const_owner(def),
                Some(ConstOwner::Inherent(_) | ConstOwner::Trait(_))
            )
    }

    /// The signature that gives constant `def` its value, else
    /// [`super::ty::NEVER`] ([`Self::projects_const`]).
    fn const_signature(&mut self, def: u32) -> TyId {
        match self.projects_const(def) {
            true => (self.out.types).function(0, &[], self.out.def_ty[def as usize], false),
            false => super::ty::NEVER,
        }
    }

    /// The signature `sig` of a call of item `def` under type arguments
    /// `targs`, instantiated over the use's slots and normalized keeping
    /// regions under the caller's assumptions `env` (rustc normalizes a
    /// callee's instantiated signature: `<u8 as A<'a>>::Out` is `&'a u8`
    /// at the call, `lifetime-escape`; a trait result `Self` selects is
    /// its implementation); `None` when nothing normalizes or the
    /// arguments name projections (their regions are no slots).
    fn use_signature(
        &mut self,
        env: &[TraitRef],
        def: u32,
        sig: TyId,
        targs: List,
    ) -> Option<UseSig> {
        let TyKind::Function {
            params,
            result,
            is_unsafe,
            ..
        } = self.out.types.kind(sig)
        else {
            return None;
        };
        let (regions, labeled, slots) = self.use_labels(def, targs);
        let s = Subst {
            regions: Some(&regions),
            types: &labeled,
        };
        let mut changed = false;
        let mut normal = |cx: &mut Self, t: TyId| {
            let t = cx.out.types.subst(t, s);
            let n = cx.normalize_keeping(t, env);
            let n = cx.select_trait_results_keeping(n);
            changed |= n != t;
            n
        };
        let inputs: Vec<TyId> = self.out.types.list(params).to_vec();
        let inputs: Vec<TyId> = inputs.into_iter().map(|t| normal(self, t)).collect();
        let result = self.result_by_bounds(def, result);
        let result = normal(self, result);
        changed.then(|| UseSig {
            params: self.out.types.intern_list(&inputs),
            result,
            is_unsafe,
            slots,
        })
    }

    /// The regions and type arguments of a use of item `def` under `targs`
    /// over the use's slots, and how many slots the arguments' regions take.
    fn use_labels(&mut self, def: u32, targs: List) -> (Vec<Region>, Vec<TyId>, u32) {
        let items: Vec<TyId> = self.out.types.list(targs).to_vec();
        let count = self.out.generics_of(def).0.len() as u32;
        let regions: Vec<Region> = (0..count).map(|i| Region::var(1 + i)).collect();
        let mut next = 1 + count;
        let labeled = (items.into_iter().enumerate())
            .map(|t| self.label_targ(t, 0, &mut next))
            .collect();
        (regions, labeled, next - 1 - count)
    }

    /// Item `def`'s callable bounds, then its inherent impl's, whose
    /// signatures name projections, with their positions among them.
    fn projected_callables(&self, def: u32) -> impl Iterator<Item = (u32, Callable)> + '_ {
        let own = self.out.fn_callables.get(&def);
        let imp = (self.out.callable_members.get(&def))
            .and_then(|owner| self.out.impl_callables.get(owner));
        (own.into_iter().flatten().chain(imp.into_iter().flatten()))
            .zip(0..)
            .filter(|(c, _)| self.out.types.has_projections(c.sig))
            .map(|(c, at)| (at, *c))
    }

    /// Whether the region check needs what a use of item `def`'s
    /// callable bounds normalize to
    /// ([`super::Typed::use_callable_sigs`]).
    pub(super) fn projects_callables(&self, def: u32) -> bool {
        self.projected_callables(def).next().is_some()
    }

    /// Those signatures normalized at the use at `key` of `def` under
    /// `targs` as its own is ([`Cx::use_signature`]): what a closure is
    /// given is the projection's value (`F: FnOnce(<Bind<T> as Raw>::
    /// Out)`). A closure whose signature the bound gave expects it.
    fn use_callable_sigs(
        &mut self,
        env: &[TraitRef],
        key: u64,
        (def, targs): (u32, List),
    ) -> Option<UseCallables> {
        let named: Vec<(u32, Callable)> = self.projected_callables(def).collect();
        if named.is_empty() {
            return None;
        }
        let (regions, labeled, slots) = self.use_labels(def, targs);
        let s = Subst {
            regions: Some(&regions),
            types: &labeled,
        };
        let sigs = (named.into_iter())
            .map(|(at, bound)| {
                let sig = self.out.types.subst(bound.sig, s);
                let sig = self.normalize_keeping(sig, env);
                let mut subject = self.out.types.subst(bound.subject, s);
                while let TyKind::Reference { referent, .. } = self.out.types.kind(subject) {
                    subject = referent;
                }
                if let TyKind::Closure { id, .. } = self.out.types.kind(subject)
                    && let rec = &mut self.out.closures.recs[id as usize]
                    && rec.bound_use != crate::names::NONE
                    && crate::names::node_key(rec.file, rec.bound_use) == key
                {
                    rec.expected = sig;
                }
                (at, sig)
            })
            .collect();
        Some(UseCallables { sigs, slots })
    }

    /// What a use of item `def` under type arguments `targs` requires of
    /// its slots through the proofs of its predicates under `env`.
    fn use_site_needs(
        &mut self,
        env: &[TraitRef],
        def: u32,
        targs: List,
        file: u32,
        node: NodeId,
    ) -> Vec<(RNode, RNode, u8)> {
        let owner = self.pred_owner(def);
        let mut preds = self.use_preds(owner);
        let dispatch = self
            .out
            .traits
            .trait_of_member(def)
            .is_some()
            .then_some(preds.len());
        if let Some(t) = self.out.traits.trait_of_member(def) {
            let (trait_def, lifetimes) = (t.def, t.lifetimes);
            let n = self.trait_param_count(def);
            let raws: Vec<u32> = (0..lifetimes).map(|i| Region::bound(0, i).raw()).collect();
            let terms: Vec<TyId> = self.params_of(def)[..n].iter().map(|p| p.term).collect();
            preds.push(TraitRef {
                def: trait_def,
                args: self.out.types.intern_list(&raws),
                targs: self.out.types.intern_list(&terms),
            });
        }
        self.proofs.dispatch = dispatch;
        let needs = self.needs_of(env, def, targs, (file, node), preds);
        self.proofs.dispatch = None;
        needs
    }

    /// Whether the quantified conditions of a use of `def` under `targs`
    /// can hold with each own region a placeholder (the semantic views,
    /// which run no region check: `impl Tr<'static> for u8` gives no
    /// `u8: for<'r> Tr<'r>`).
    fn quantified_use_holds(
        &mut self,
        env: &[TraitRef],
        (user, def): (u32, u32),
        targs: List,
        file: u32,
        node: NodeId,
    ) -> bool {
        let owner = self.pred_owner(def);
        let member = match (
            self.out.traits.impl_member.get(&owner),
            self.out.inherent.members.get(&owner),
        ) {
            (Some(&i), _) => self.out.traits.impls[i as usize].self_def,
            (_, Some(&s)) => s,
            _ => crate::names::NONE,
        };
        let mut preds: Vec<TraitRef> = self
            .out
            .traits
            .preds_of(owner)
            .iter()
            .map(|p| p.tref)
            .collect();
        if member != crate::names::NONE {
            preds.extend(self.out.traits.preds_of(member).iter().map(|p| p.tref));
        }
        let types = &self.out.types;
        preds.retain(|p| super::quantified::ref_has_local(types, p));
        if preds.is_empty() {
            return true;
        }
        let mark = self.out.types.mark();
        self.proofs.assumed_free = true;
        let needs = self.needs_of(env, def, targs, (file, node), preds);
        self.proofs.assumed_free = false;
        self.out.types.rollback(mark);
        let pairs: Vec<(Region, Region)> = needs
            .into_iter()
            .filter_map(|(a, b, _)| match (a, b) {
                (RNode::Region(a), RNode::Region(b)) => Some((a, b)),
                _ => None,
            })
            .collect();
        // The user's lifetimes declared to outlive `'static`.
        let statics: Vec<Region> = self
            .out
            .generics_of(user)
            .1
            .iter()
            .filter_map(|p| match p.subject {
                super::Subject::Region(r) if p.bound == Region::STATIC => Some(r),
                _ => None,
            })
            .collect();
        super::quantified::placeholders_hold(&pairs, &statics)
    }

    /// The outlives predicates of function `def` whose type subject
    /// normalizes at a use under `targs` under `env` (rustc normalizes the
    /// instantiated predicates: `where <T as A>::Out: 'static` of `type
    /// Out = u8` holds at `f::<&'x u8>()`; `projected-outlives` with
    /// `for<'a>`), as their offsets among `def`'s predicates, which the
    /// region check then leaves, and what their normal forms' components
    /// require of the use's slots ([`Cx::needs_of`]'s).
    fn use_outlives(
        &mut self,
        env: &[TraitRef],
        def: u32,
        targs: List,
    ) -> (Vec<u32>, Vec<(RNode, RNode, u8)>) {
        let types = &self.out.types;
        let preds: Vec<super::Predicate> = self.out.generics_of(def).1.to_vec();
        let projected = |p: &super::Predicate| matches!(p.subject, super::Subject::Type(t) if types.has_projections(t));
        let items: Vec<TyId> = types.list(targs).to_vec();
        if !preds.iter().any(projected) || items.iter().any(|&t| types.has_projections(t)) {
            return (Vec::new(), Vec::new());
        }
        let count = self.out.generics_of(def).0.len() as u32;
        let regions: Vec<Region> = (0..count).map(|i| Region::var(1 + i)).collect();
        let mut next = 1 + count;
        let labeled: Vec<TyId> = items
            .into_iter()
            .enumerate()
            .map(|t| self.label_targ(t, 0, &mut next))
            .collect();
        let s = Subst {
            regions: Some(&regions),
            types: &labeled,
        };
        let (mut done, mut needs) = (Vec::new(), Vec::new());
        for (at, p) in preds.iter().enumerate() {
            let super::Subject::Type(t) = p.subject else {
                continue;
            };
            if !self.out.types.has_projections(t) {
                continue;
            }
            let t = self.out.types.subst(t, s);
            let normal = self.normalize_keeping(t, env);
            // One still projected is the region check's (its node no
            // scratch type).
            if normal == t || self.out.types.has_projections(normal) {
                continue;
            }
            let bound = match p.bound.as_bound() {
                Some((0, i)) => regions.get(i as usize).copied().unwrap_or(Region::STATIC),
                _ => p.bound,
            };
            let mut pairs = Vec::new();
            super::declregions::components_at(
                &self.out.types,
                normal,
                (0, self.out.marks_values),
                RNode::Region(bound),
                &mut pairs,
            );
            done.push(at as u32);
            // A lifetime of the caller's comes from what it assumes, any
            // other from the type arguments.
            needs.extend(pairs.into_iter().map(|(long, short)| {
                let own = matches!(long, RNode::Region(r) if r.as_bound().is_some());
                let kind = match own {
                    true => super::declregions::NEED_PREMISE,
                    false => super::declregions::NEED_PLAIN,
                };
                (long, short, kind)
            }));
        }
        (done, needs)
    }

    /// Forgets the types interned since `mark`, recording requirements of
    /// `subjects`, unless one names such a type.
    pub(super) fn forget_unnamed(
        &mut self,
        mark: super::ty::Mark,
        mut subjects: impl Iterator<Item = RNode>,
    ) {
        let kept = |n| matches!(n, RNode::Held(t) | RNode::Param(t) if t as usize >= mark.types());
        if !subjects.any(kept) {
            self.out.types.rollback(mark);
        }
    }

    /// What a use of `def` under `targs` requires of its slots through
    /// the proofs of `preds` under `env`.
    fn needs_of(
        &mut self,
        env: &[TraitRef],
        def: u32,
        targs: List,
        site: (u32, NodeId),
        preds: Vec<TraitRef>,
    ) -> Vec<(RNode, RNode, u8)> {
        self.needs_keeping(env, (def, None, targs), site, preds)
    }

    /// [`Self::needs_of`], or, given the item's region arguments `item`,
    /// with the body owner's lifetimes (`bound(0, j)`) and `'static`
    /// among them and the owner's lifetimes in `targs` kept as themselves
    /// rather than slots.
    pub(super) fn needs_keeping(
        &mut self,
        env: &[TraitRef],
        (def, item, targs): (u32, Option<List>, List),
        (file, node): (u32, NodeId),
        preds: Vec<TraitRef>,
    ) -> Vec<(RNode, RNode, u8)> {
        // The region walk meets a function's callable bounds itself, but
        // where they name projections: `I::Item` of `F: FnMut(A, I::Item)
        // -> A`.
        let mut bounds = self.callable_env(def);
        let types = &self.out.types;
        bounds.retain(|c| types.has_projections(c.sig) || types.has_projections(c.subject));
        if preds.is_empty() && bounds.is_empty() {
            return Vec::new();
        }
        let count = self.out.generics_of(def).0.len() as u32;
        let given: Vec<u32> = item.map_or_else(Vec::new, |l| self.out.types.list(l).to_vec());
        let regions: Vec<Region> = (0..count)
            .map(
                |i| match given.get(i as usize).map(|&raw| Region::from_raw(raw)) {
                    Some(r) if r == Region::STATIC || matches!(r.as_bound(), Some((0, _))) => r,
                    _ => Region::var(1 + i),
                },
            )
            .collect();
        let mut next = 1 + count;
        let items: Vec<TyId> = self.out.types.list(targs).to_vec();
        let owner = u32::from(item.is_some());
        let labeled: Vec<TyId> = items
            .into_iter()
            .enumerate()
            .map(|t| self.label_targ(t, owner, &mut next))
            .collect();
        let s = Subst {
            regions: Some(&regions),
            types: &labeled,
        };
        let dispatch = self.proofs.dispatch.take();
        let mut selected = 0..0;
        let mut needs = self.recorded_needs((file, node), |cx| {
            let recorded = |cx: &Self| cx.proofs.needs.as_ref().map_or(0, Vec::len);
            for (at, p) in preds.into_iter().enumerate() {
                cx.proofs.dispatch = (dispatch == Some(at)).then_some(at);
                let from = recorded(cx);
                let goal: Vec<TyId> = cx.out.types.list(p.targs).to_vec();
                let goal: Vec<TyId> = goal.into_iter().map(|t| cx.out.types.subst(t, s)).collect();
                let pr = cx.instantiate_regions(p.args, Some(&regions));
                cx.goal_needs(env, (p.def, &goal, &pr), (file, node));
                if dispatch == Some(at) {
                    selected = from..recorded(cx);
                }
            }
            cx.proofs.dispatch = None;
            cx.callable_condition_needs(env, &bounds, (&labeled, &regions), false);
        });
        let local = |n: RNode| matches!(n, RNode::Region(r) if super::quantified::is_local(r));
        for (long, short, kind) in &mut needs[selected] {
            if local(*long) || local(*short) {
                *kind |= super::declregions::NEED_DISPATCH;
            }
        }
        needs
    }

    /// Records what proving `goal` at a use needs, nothing when its proof
    /// fails (the typer's selection reports that).
    pub(super) fn goal_needs(
        &mut self,
        env: &[TraitRef],
        (def, goal, regions): (u32, &[TyId], &[Region]),
        (file, node): (u32, NodeId),
    ) {
        let before = self.proofs.needs.as_ref().map_or(0, Vec::len);
        let marker = self.proofs.site.2;
        if self.out.traits.is_auto(def) {
            self.proofs.site.2 = super::declregions::AUTO_TRAIT;
        } else if regions.iter().any(|&r| super::quantified::is_local(r)) {
            self.proofs.site.2 = super::declregions::QUANTIFIED_BOUND;
        }
        let proof = self.proves(env, def, goal, regions, 0, file, node);
        self.proofs.site.2 = marker;
        if !matches!(proof, Ok(true))
            && let Some(needs) = self.proofs.needs.as_mut()
        {
            needs.truncate(before);
        }
    }

    /// What the proofs `f` makes at the use `node` need of its slots.
    pub(super) fn recorded_needs(
        &mut self,
        (file, node): (u32, NodeId),
        f: impl FnOnce(&mut Self),
    ) -> Vec<(RNode, RNode, u8)> {
        let saved = (
            self.proofs.needs.replace(Vec::new()),
            self.proofs.site,
            self.proofs.use_site,
        );
        self.proofs.site = (file, node.index(), "");
        self.proofs.use_site = true;
        f(self);
        let needs = std::mem::replace(&mut self.proofs.needs, saved.0).unwrap_or_default();
        self.proofs.site = saved.1;
        self.proofs.use_site = saved.2;
        needs
            .into_iter()
            .map(|n| {
                let kind = match n.message {
                    m if m == ALIAS_EQUATIONS => super::declregions::NEED_ALIAS,
                    m if m == super::declregions::CLOSED_DISPATCH => {
                        super::declregions::NEED_CLOSED
                    }
                    m if m == super::declregions::SAME_TYPE => super::declregions::NEED_USE,
                    m if m == super::declregions::EQUATION => super::declregions::NEED_PREMISE,
                    m if m == super::declregions::AUTO_TRAIT => super::declregions::NEED_AUTO,
                    m if m == super::declregions::IMPL_OUTLIVES => super::declregions::NEED_IMPL,
                    m if m == super::declregions::QUANTIFIED_BOUND => {
                        super::declregions::NEED_QUANTIFIED
                    }
                    _ => super::declregions::NEED_PLAIN,
                };
                (n.long, n.short, kind)
            })
            .collect()
    }

    /// Whether a value of type `ty`, which names no region, may hold
    /// borrowed data all the same: a parameter's, or what a closure
    /// captured.
    fn holds_unnamed(&self, ty: TyId) -> bool {
        let types = &self.out.types;
        let mut closures = Vec::new();
        crate::regions::rty::held_closures(types, ty, &mut closures, &|_| false);
        types.has_params(ty) || types.has_projections(ty) || !closures.is_empty()
    }

    /// Whether callable type `x`, or what it refers to, has a signature of
    /// its own, which a parameter has only by its bounds.
    fn has_signature(&self, mut x: TyId) -> bool {
        while let TyKind::Reference { referent, .. } = self.out.types.kind(x) {
            x = referent;
        }
        matches!(
            self.out.types.kind(x),
            TyKind::Closure { .. }
                | TyKind::FnItem { .. }
                | TyKind::Function { .. }
                | TyKind::Dynamic { .. }
                | TyKind::Opaque { .. }
        )
    }

    /// What the unsizing of a value of type `x` to object `y` at `node`
    /// requires of their regions, through the proofs of the object's
    /// principal and equalities on `x`: `&mut It<&'v u8>` as `&mut dyn
    /// Tr<Item = &'static u8>` needs `'v: 'static`. A callable object's
    /// the region walk meets by the value's signature, where the value has
    /// one ([`Cx::has_signature`]).
    fn object_needs(
        &mut self,
        env: &[TraitRef],
        (file, node): (u32, NodeId),
        (x, y): (TyId, TyId),
    ) -> Option<ObjectNeeds> {
        let TyKind::Dynamic { shape, .. } = self.out.types.kind(y) else {
            return None;
        };
        let principal = self.out.types.dyn_shape(shape).principal;
        let callable = self.k.callable_kind(principal).is_some()
            || (self.out.traits.lang_of(principal))
                .is_some_and(|lang| lang.callable_kind().is_some())
                && self.has_signature(x);
        let upcast = matches!(self.out.types.kind(x), TyKind::Dynamic { .. });
        if principal == crate::names::NONE || callable || upcast {
            return None;
        }
        let (mut next, object) = (1, y);
        let x = self.label_with(x, 0, &mut next, Labels::ALL);
        let own = next;
        let y = self.label_with(y, 0, &mut next, Labels::ALL);
        // (The object's own bound is a slot that no goal names.)
        let unnamed = own == 1 && next == 2;
        // A closed type's quantified conditions alone can fail.
        let closed = unnamed && !self.holds_unnamed(x);
        if closed && self.object_is_proved(x, object) {
            return None;
        }
        let refs = self.out.object_refs_in(y, true);
        let mut needs = self.recorded_needs((file, node), |cx| {
            for (at, r) in refs.iter().enumerate() {
                if at > 0 && !cx.out.traits.is_equality(r.def) {
                    continue;
                }
                let mut goal: Vec<TyId> = cx.out.types.list(r.targs).to_vec();
                goal[0] = x;
                let regions: Vec<Region> = (cx.out.types.list(r.args).iter())
                    .map(|&raw| Region::from_raw(raw))
                    .collect();
                cx.goal_needs(env, (r.def, &goal, &regions), (file, node));
            }
        });
        // The walk itself relates a callable object's signature to its
        // value's.
        if super::hiddenneeds::nested_holds(needs.iter().map(|n| (n.0, n.1))) && unnamed {
            if closed {
                self.note_object_proved(x, object);
            }
            needs.retain(|n| matches!(n.0, RNode::Param(_) | RNode::Held(_)));
        }
        (!needs.is_empty()).then(|| ObjectNeeds {
            slots: next - 1,
            needs,
        })
    }
}

/// What an unsizing to an object requires ([`Typed::object_needs`]).
///
/// [`Typed::object_needs`]: super::Typed::object_needs
#[derive(Clone, Debug)]
pub struct ObjectNeeds {
    /// How many regions the source's and the object's types name, slots 1
    /// on in order.
    pub slots: u32,
    pub needs: Vec<(RNode, RNode, u8)>,
}

/// A call use's signature normalized at the use ([`Typed::use_sigs`]).
///
/// [`Typed::use_sigs`]: super::Typed::use_sigs
#[derive(Clone, Copy, Debug)]
pub struct UseSig {
    pub params: List,
    pub result: TyId,
    pub is_unsafe: bool,
    /// The slots of the use's type arguments' regions.
    pub slots: u32,
}

/// The callable bounds of an item's use whose signatures name projections
/// ([`Typed::use_callable_sigs`]).
///
/// [`Typed::use_callable_sigs`]: super::Typed::use_callable_sigs
#[derive(Clone, Debug)]
pub struct UseCallables {
    /// Each bound's position and normalized signature.
    pub sigs: Vec<(u32, TyId)>,
    /// The slots of the use's type arguments' regions.
    pub slots: u32,
}

/// A use [`Body::use_needs`] replays: a callee (a function item or an
/// aggregate), or an associated constant with its arguments' range of
/// [`Body::const_args`].
#[derive(Clone, Copy)]
pub enum RegionUse {
    Callee(T),
    /// Overloaded receiver step `k`'s `deref` callee
    /// ([`Fact::DerefStep`](super::Fact::DerefStep)): a callee whose
    /// records are keyed apart from the call's ([`step_key`]).
    Step(T, u8),
    Const {
        def: u32,
        first: u32,
        count: u32,
    },
    /// A call through a value of a function item type (a local `h` after
    /// `let h = g`): only its signature normalized at the call's callee,
    /// the item's needs being its path's.
    Signature(T),
    /// A value path to a generic function item whose only needs are its
    /// type arguments' ([`Body::path_needs`]).
    Args(T),
    /// A `let`'s local type, the site of its well-formedness and whether
    /// that site is its annotation ([`super::Typed::local_needs`]),
    /// recorded at its pattern.
    Local(T, NodeId, bool),
    /// A method call's or a struct expression path's written types
    /// (`q.put::<S<u8>>()`, `U::<S<u8>> { .. }`), its only quantified
    /// well-formedness ([`Body::path_needs`]).
    Written,
    /// An aggregate value whose storage holds projections, built, read or
    /// matched through its fields ([`super::Typed::field_norms`]).
    Fields(T),
    /// A type unsized (or upcast) to an object whose binder quantifies
    /// its principal or equalities ([`Body::object_use`]).
    Object(T, TyId),
    /// A type unsized to another object ([`Body::unsize_needs`]).
    Unsize(T, TyId),
}

impl Body<'_, '_> {
    /// The lifetimes a qualified path's trait writes (`<T as A<'a>>::f`)
    /// are its item regions: each slot equals the written region
    /// (`'static`, or the body owner's lifetime, a `called` item's after
    /// what flows into the call).
    fn written_trait_lifetimes(
        &mut self,
        (node, called): (NodeId, bool),
        needs: &mut Vec<(RNode, RNode, u8)>,
    ) {
        let Kind::Qualified {
            trait_path: Some(path),
            ..
        } = self.ast.node(node).kind
        else {
            return;
        };
        let written = self.cx.path_args(self.file, path);
        let text = &self.cx.k.files[self.file as usize].text;
        let owner_lifetimes = self.cx.out.generics_of(self.def).0;
        for (at, &arg) in written.iter().enumerate() {
            let lifetime = &text[self.ast.node(arg).span.range()];
            if !lifetime.starts_with('\'') {
                break;
            }
            let region = match lifetime {
                "'static" => Region::STATIC,
                "'_" => continue,
                _ => match self
                    .cx
                    .reference(self.file, arg, Ns::Lifetime)
                    .and_then(|d| owner_lifetimes.iter().position(|p| p.def == d))
                {
                    Some(j) => Region::bound(0, j as u32),
                    None => continue,
                },
            };
            let slot = RNode::Region(Region::var(1 + at as u32));
            let kind = match called && region != Region::STATIC {
                true => super::declregions::NEED_WRITTEN,
                false => super::declregions::NEED_PLAIN,
            };
            needs.push((slot, RNode::Region(region), kind));
            needs.push((RNode::Region(region), slot, kind));
        }
    }

    /// Records a use of an item at `node` whose callee is `callee`, when
    /// the region check needs its selections ([`Cx::records_uses`]).
    pub(super) fn region_use(&mut self, node: NodeId, callee: T) {
        if self.cx.records_uses() || !self.cx.out.traits.quantified.is_empty() {
            self.region_uses.push((node, RegionUse::Callee(callee)));
        }
    }

    /// Records the written types of method call or struct expression
    /// path `node` for their quantified well-formedness (LowIR, crates
    /// with quantified predicates).
    pub(super) fn region_written(&mut self, node: NodeId) {
        if self.cx.records_uses()
            && !self.cx.out.traits.quantified.is_empty()
            && matches!(
                self.ast.node(node).kind,
                Kind::GenericMethodCall { .. } | Kind::Path { .. } | Kind::Qualified { .. }
            )
        {
            self.region_uses.push((node, RegionUse::Written));
        }
    }

    /// Records, at callee expression `node`, the signature of function
    /// item value `callee` normalized at the call (`let h = g; h(x, &z)`
    /// with `fn g<T: A>(_: T, o: <T as A>::Out) -> <T as A>::Out` related
    /// nothing through the projections; rustc E0597).
    pub(super) fn region_signature(&mut self, node: NodeId, callee: T) {
        if self.cx.records_uses() {
            self.region_uses.push((node, RegionUse::Signature(callee)));
        }
    }

    /// Records a use of associated constant `def` at `node` under the
    /// arguments `first..first + count` of [`Body::const_args`].
    pub(super) fn region_const(&mut self, node: NodeId, def: u32, first: u32, count: u32) {
        if self.cx.records_uses() || self.cx.constants_view {
            self.region_uses
                .push((node, RegionUse::Const { def, first, count }));
        }
    }

    /// The item, resolved type arguments and declared signature (a
    /// function item's, else [`super::ty::NEVER`]) of a recorded use.
    fn use_item(&mut self, item: RegionUse) -> Option<(u32, List, TyId)> {
        match item {
            RegionUse::Callee(callee)
            | RegionUse::Step(callee, _)
            | RegionUse::Signature(callee)
            | RegionUse::Args(callee) => {
                let ty = self.resolve(callee)?;
                match self.cx.out.types.kind(ty) {
                    // Its declared signature (a use's is normalized, regions
                    // erased).
                    TyKind::FnItem { def, targs, .. } => {
                        let sig = match self.cx.out.types.kind(self.cx.out.def_ty[def as usize]) {
                            TyKind::FnItem { sig, .. } => sig,
                            _ => super::ty::NEVER,
                        };
                        Some((def, targs, sig))
                    }
                    TyKind::Adt { def, targs, .. } => Some((def, targs, super::ty::NEVER)),
                    _ => None,
                }
            }
            RegionUse::Local(..)
            | RegionUse::Fields(_)
            | RegionUse::Written
            | RegionUse::Object(..)
            | RegionUse::Unsize(..) => None,
            RegionUse::Const { def, first, count } => {
                let mut args = Vec::with_capacity(count as usize);
                for at in first..first + count {
                    args.push(self.resolve(self.const_args[at as usize])?);
                }
                let args = self.cx.out.types.intern_list(&args);
                Some((def, args, self.cx.const_signature(def)))
            }
        }
    }

    /// Each object use's failure ([`Body::object_use`]), by use; the last
    /// use failing at two placeholders is the body's error first.
    fn object_failures(
        &mut self,
        env: &[TraitRef],
        uses: &[(NodeId, RegionUse)],
    ) -> super::TResult<Vec<Option<super::objcoerce::ObjectFailure>>> {
        let mut failures = Vec::new();
        for (at, &(node, item)) in uses.iter().enumerate() {
            if let RegionUse::Object(x, y) = item {
                failures.resize(at, None);
                failures.push(self.object_use(env, node, x, y)?);
            }
        }
        let last = failures
            .iter()
            .rposition(|&f| f == Some(super::objcoerce::ObjectFailure::Placeholders));
        if let Some(at) = last {
            let value = self.coerced_value(uses[at].0);
            return Err(self.error(value, super::quantified::REQUIRED));
        }
        Ok(failures)
    }

    /// Records each recorded use's requirements for the region check,
    /// once the body's types resolve. They name a generated body's
    /// value regions by their marks
    /// ([`super::generated::ValueRegion`]).
    pub(super) fn use_needs(&mut self) -> super::TResult<()> {
        self.scrub_closure_qdepth();
        self.cx.out.marks_values = self.cx.records_uses();
        self.cx.out.use_callables = self.cx.callable_env(self.def);
        let recorded = self.record_needs();
        if self.cx.out.marks_values && self.cx.closure_bounds.contains_key(&self.def) {
            self.unpaid_needs();
        }
        self.cx.out.marks_values = false;
        self.cx.out.use_callables.clear();
        recorded
    }

    /// Records what value type `x` unsizing to object `y` at `node`
    /// requires ([`Cx::object_needs`]).
    fn unsize_needs(&mut self, env: &[TraitRef], node: NodeId, x: T, y: TyId) {
        let Some(x) = self.resolve(x) else {
            return;
        };
        let mark = self.cx.out.types.mark();
        let needs = self.cx.object_needs(env, (self.file, node), (x, y));
        let named = needs.as_ref().map_or(&[][..], |n| &n.needs[..]);
        self.cx.forget_unnamed(mark, named.iter().map(|n| n.0));
        if let Some(needs) = needs {
            let key = crate::names::node_key(self.file, node.index());
            self.cx.out.object_needs.insert(key, needs);
        }
    }

    /// How many type arguments each value path writes, by node.
    fn written_counts(&self) -> FxMap<u32, u32> {
        (self.facts.iter())
            .filter_map(|&(node, fact)| match fact {
                PFact::WrittenArgs(written) => Some((node, written)),
                _ => None,
            })
            .collect()
    }

    /// Sets which `'static` regions of the type arguments of function
    /// `def` called at `node` under `key` are slots. A method call's or an
    /// overloaded operator's inferred type arguments are all fresh in the region
    /// check, `'static` ones too (rustc infers them; the typer's carry the
    /// receiver's: `C.contains(&name)` for `C: &[&'static str]` and `name:
    /// &'a str` takes `T = &'a str`).
    fn fresh_slots(&mut self, (key, node): (u64, NodeId), def: u32, written: &FxMap<u32, u32>) {
        let kind = self.ast.node(node).kind;
        let inferred = inferred_args(key, kind, || self.cx.receiver_params(def));
        (self.cx.proofs.slot_statics, self.cx.proofs.slot_written) = (inferred, 0);
        if inferred == 0
            && let named = self.cx.reference(self.file, node, Ns::Value)
            && infers_path_args(self.cx.k, kind, named)
        {
            self.cx.proofs.slot_statics = usize::MAX;
            self.cx.proofs.slot_written = written.get(&node.index()).copied().unwrap_or(0);
        }
    }

    /// Records what the aggregates among each used function's type
    /// arguments need of their lifetimes, in a body whose closures' written
    /// types left it unpaid ([`Cx::closure_bounds`]).
    fn unpaid_needs(&mut self) {
        let callees: Vec<(NodeId, T)> = (self.facts.iter())
            .filter_map(|&(node, fact)| match fact {
                PFact::Bounds(t) | PFact::Method { callee: t, .. } => {
                    Some((NodeId::from_index(node), t))
                }
                _ => None,
            })
            .collect();
        let written = self.written_counts();
        for (node, callee) in callees {
            let Some((def, targs, _)) = self.use_item(RegionUse::Callee(callee)) else {
                continue;
            };
            if self.cx.k.defs[def as usize].kind != DefKind::Function {
                continue;
            }
            let key = crate::names::node_key(self.file, node.index());
            self.fresh_slots((key, node), def, &written);
            let site = (self.file, node);
            let needs = self.cx.argument_needs(self.def, (def, targs), site);
            if !needs.is_empty() {
                let known = &mut self.cx.out.use_needs;
                known.entry(key).or_default().extend(needs);
            }
        }
        (self.cx.proofs.slot_statics, self.cx.proofs.slot_written) = (0, 0);
    }

    fn record_needs(&mut self) -> super::TResult<()> {
        let mut uses = std::mem::take(&mut self.region_uses);
        if uses.is_empty() {
            return Ok(());
        }
        let env = self.env();
        // The semantic views check only the uses' quantified conditions,
        // an aggregate's construction excepted (the reference accepts
        // `S { x: 7u8 }` and `S(7u8)` for `struct S<T> where for<'a> T:
        // A<'a>` over `impl A<'static> for u8` there, rejects `take(7u8)`
        // for such a `take`; LowIR rejects all three).
        if !self.cx.records_uses() {
            let mut consts = Vec::new();
            for (node, item) in uses {
                // The constants view's constant uses need what LowIR's do
                // (`unpaid-normalization`: an impl header's `'a: 'b` the
                // caller does not prove), recorded below.
                if let RegionUse::Const { .. } = item {
                    consts.push((node, item));
                    continue;
                }
                if let Some((def, targs, _)) = self.use_item(item)
                    && !self.cx.out.records.variant_of.contains_key(&def)
                    && !self
                        .cx
                        .quantified_use_holds(&env, (self.def, def), targs, self.file, node)
                {
                    return Err(self.cx.error(self.file, node, super::quantified::REQUIRED));
                }
            }
            if consts.is_empty() {
                return Ok(());
            }
            uses = consts;
        }
        let written = self.written_counts();
        let mut local_cache = crate::names::FxMap::default();
        let mut field_cache = crate::names::FxMap::default();
        let quantified = !self.cx.out.traits.quantified.is_empty();
        let failures = self.object_failures(&env, &uses)?;
        for (at, (node, item)) in uses.into_iter().enumerate() {
            (self.cx.proofs.slot_statics, self.cx.proofs.slot_written) = (0, 0);
            match item {
                RegionUse::Local(t, site, annotated) => {
                    self.local_needs(&env, (node, site, annotated), t, &mut local_cache)
                }
                RegionUse::Object(..)
                    if failures.get(at)
                        == Some(&Some(super::objcoerce::ObjectFailure::Required)) =>
                {
                    return Err(self.error(node, super::quantified::REQUIRED));
                }
                RegionUse::Object(x, y) | RegionUse::Unsize(x, y) => {
                    self.unsize_needs(&env, node, x, y);
                }
                RegionUse::Fields(t) => self.field_norms(&env, node, t, &mut field_cache),
                RegionUse::Written => self.path_needs(&env, node, None, &mut local_cache),
                _ => {}
            }
            let Some((def, targs, sig)) = self.use_item(item) else {
                continue;
            };
            let args_only = matches!(item, RegionUse::Args(_));
            // A value path's written types and inferred type arguments, or
            // an associated constant's written types.
            if quantified && matches!(item, RegionUse::Args(_) | RegionUse::Callee(_)) {
                self.path_needs(&env, node, Some(targs), &mut local_cache);
            } else if quantified && matches!(item, RegionUse::Const { .. }) {
                self.path_needs(&env, node, None, &mut local_cache);
            }
            if args_only {
                continue;
            }
            let callee = matches!(item, RegionUse::Callee(_) | RegionUse::Signature(_));
            let key = match item {
                RegionUse::Step(_, k) => step_key(self.file, node.index(), k),
                _ => crate::names::node_key(self.file, node.index()),
            };
            if callee || is_step(key) {
                self.fresh_slots((key, node), def, &written);
            }
            self.cx.record_use_signature(&env, key, (def, targs, sig));
            if matches!(item, RegionUse::Signature(_)) {
                continue;
            }
            let mut needs = (self.cx).record_item_needs(&env, key, (def, targs), (self.file, node));
            if !matches!(item, RegionUse::Step(..)) {
                self.written_trait_lifetimes((node, callee), &mut needs);
            }
            if !needs.is_empty() {
                self.cx.out.use_needs.insert(key, needs);
            }
        }
        (self.cx.proofs.slot_statics, self.cx.proofs.slot_written) = (0, 0);
        Ok(())
    }
}

impl Cx<'_> {
    /// Records under `key` the signature the use of item `def` under
    /// `targs` takes when its declared one `sig` normalizes
    /// ([`Cx::use_signature`]), and its callable bounds'.
    pub(super) fn record_use_signature(
        &mut self,
        env: &[TraitRef],
        key: u64,
        (def, targs, sig): (u32, List, TyId),
    ) {
        let types = &self.out.types;
        if (types.has_projections(sig) || types.has_trait_results(sig))
            && let Some(u) = self.use_signature(env, def, sig, targs)
        {
            self.out.use_sigs.insert(key, u);
        }
        if let Some(u) = self.use_callable_sigs(env, key, (def, targs)) {
            self.out.use_callable_sigs.insert(key, u);
        }
    }

    /// What the use at `node` of item `def` under `targs` requires of its
    /// slots; the outlives bounds it proves are recorded under `key`.
    pub(super) fn record_item_needs(
        &mut self,
        env: &[TraitRef],
        key: u64,
        (def, targs): (u32, List),
        (file, node): (u32, NodeId),
    ) -> Vec<(RNode, RNode, u8)> {
        let mark = self.out.types.mark();
        let mut needs = self.use_site_needs(env, def, targs, file, node);
        if self.is_function(def) {
            let (done, more) = self.use_outlives(env, def, targs);
            needs.extend(more);
            if !done.is_empty() {
                self.out.use_outlives.insert(key, done);
            }
        }
        self.forget_unnamed(mark, needs.iter().map(|n| n.0));
        needs
    }

    /// What the bounds of the aggregates among a use's type arguments
    /// `targs` require of its slots, in a body `owner` where not every
    /// type has paid for its own ([`Cx::closure_bounds`]).
    fn argument_needs(
        &mut self,
        owner: u32,
        (def, targs): (u32, List),
        (file, node): (u32, NodeId),
    ) -> Vec<(RNode, RNode, u8)> {
        let mark = self.out.types.mark();
        let (_, labeled, _) = self.use_labels(def, targs);
        let uses = super::elab::applications(&self.out.types, &labeled, 0);
        let needs = self.recorded_needs((file, node), |cx| {
            for u in &uses {
                // (A bound that fails is reported where the type is written.)
                let _ = cx.body_obligation(owner, file, node, u);
            }
        });
        self.forget_unnamed(mark, needs.iter().map(|n| n.0));
        needs
    }

    /// How many type parameters method `def`'s trait or impl declares,
    /// which its type arguments list first ([`Typed::receiver_params`]'s,
    /// from the typer's own records).
    ///
    /// [`Typed::receiver_params`]: super::Typed::receiver_params
    pub(super) fn receiver_params(&self, def: u32) -> usize {
        if let Some(&t) = self.out.traits.member_of.get(&def) {
            return self.params_of(self.out.traits.decls[t as usize].def).len();
        }
        if let Some(&i) = self.out.traits.impl_member.get(&def) {
            return self
                .params_of(self.out.traits.impls[i as usize].self_def)
                .len();
        }
        match self.out.inherent.members.get(&def) {
            Some(&s) if self.out.inherent.selfs.contains_key(&s) => self.params_of(s).len(),
            _ => 0,
        }
    }
}

impl super::Typed {
    /// How many type parameters method `def`'s trait or impl declares,
    /// which its type arguments list first: a dot call's receiver ones,
    /// whose `'static` regions the region check makes fresh
    /// ([`fresh_statics`]).
    pub fn receiver_params(&self, def: u32) -> usize {
        if let Some(&t) = self.traits.member_of.get(&def) {
            return self.params_of(self.traits.decls[t as usize].def).len();
        }
        if let Some(&i) = self.traits.impl_member.get(&def) {
            return self.params_of(self.traits.impls[i as usize].self_def).len();
        }
        self.inherent_impls
            .get(&def)
            .map_or(0, |&s| self.params_of(s).len())
    }
}

/// How many of its first type arguments the call at an expression or
/// pattern of kind `kind` infers, which the region check makes fresh,
/// `'static` regions too ([`fresh_statics`]): rustc infers them, but the
/// typer's carry whichever value it unified last (`(x,) != (d,)` for `x:
/// Option<&'a str>` and `d: Option<&'static str>` took `T =
/// Option<&'static str>` from `d`, so `x` had to be `'static`; a self
/// build's `lints/unimplemented.rs`, probes `operator-statics/`). Only a
/// path and a dot call with a turbofish write any: a path's are
/// [`infers_path_args`]'s, the dot call infers its `receiver`'s
/// ([`super::Typed::receiver_params`]), and every other call (a plain dot
/// call, an operator, a loop's `into_iter` and `next`) all of them
/// (`names.chain(["a"])` over `&'a str` items: the array's element is no
/// `&'static str`). So does an overloaded step the call at `key` takes
/// ([`step_key`]): `names.iter()` dereferences a `Vec<&'a str>` whose first
/// elements were `&'static str`.
pub fn inferred_args(key: u64, kind: Kind, receiver: impl FnOnce() -> usize) -> usize {
    match kind {
        _ if is_step(key) => usize::MAX,
        Kind::Name | Kind::Path { .. } | Kind::Qualified { .. } => 0,
        Kind::GenericMethodCall { .. } => receiver(),
        _ => usize::MAX,
    }
}

/// Whether expression kind `kind`, which names item `def`, is a path whose
/// plain type arguments the region check makes fresh, `'static` regions
/// too ([`fresh_statics`]), but those it wrote
/// ([`super::Fact::WrittenArgs`]): a function's or a constructor's. Rustc
/// infers them; the typer's carry whichever value they were unified with
/// (`r = Some(s)` for `let mut r = Some("x")`).
pub fn infers_path_args(k: &Crate, kind: Kind, def: Option<u32>) -> bool {
    let item = def.map(|def| k.defs[def as usize].kind);
    matches!(
        kind,
        Kind::Name | Kind::Path { .. } | Kind::Qualified { .. }
    ) && matches!(
        item,
        Some(DefKind::Constructor | DefKind::Variant | DefKind::Function)
    )
}

/// Whether type argument `at` is among the `written` ones of a path
/// ([`super::Fact::WrittenArgs`]).
pub fn writes_argument(written: u32, at: usize) -> bool {
    written >> at.min(31) & 1 != 0
}

/// Whether a call's inferred type argument `ty` takes fresh regions for
/// its `'static` ones (rustc infers them; the typer's carry the
/// receiver's: `C.contains(&name)` for `C: &[&'static str]` and `name:
/// &'a str` takes `T = &'a str`). Written arguments keep them
/// (`collect::<Result<_, &'static str>>()`), and so does one that is a
/// closure or an object, whose signature closure typing relates through
/// its own regions; one that only holds such a type does not
/// (`Chain<Map<I, {closure}>, IntoIter<&'static str>>`). Function items
/// freshen their inferred arguments (e.g. `OsString::from` in
/// `bindgen_params.iter().map(OsString::from)`), while explicit written
/// arguments on the function item path still enforce `'static`.
pub fn fresh_statics(types: &super::ty::Types, ty: TyId) -> bool {
    !matches!(
        types.kind(ty),
        TyKind::Closure { .. } | TyKind::Dynamic { .. } | TyKind::Pattern { .. }
    )
}

/// The regions a labelling replaces by slots besides the free ones.
#[derive(Clone, Copy)]
pub(super) struct Labels {
    /// Not `'static` (a body type's region the typer left `'static` is
    /// the region check's region there, [`super::fieldnorm`]).
    pub(super) keep_static: bool,
    /// Each region of a function pointer that its binder lacks, as the
    /// region check's own types of a use have
    /// ([`crate::regions::rty::RTypes::fill_adts`]).
    pub(super) unbound: bool,
}

impl Labels {
    pub(super) const ALL: Labels = Labels {
        keep_static: false,
        unbound: true,
    };
}

/// A fold freeing the regions, directly under a function pointer's binder
/// of this many lifetimes, that the binder lacks: the typer leaves a
/// pointer inferred from an item one of the item's own (`id as fn(_) ->
/// _`).
struct Unbound(u32);

impl RegionFold for Unbound {
    fn region(&mut self, r: Region, depth: u32) -> Region {
        match r.as_bound() {
            Some((d, index)) if d == depth && index >= self.0 => Region::AUTOREF,
            _ => r,
        }
    }
}

/// The first step number of a reference coercion's overloaded steps'
/// records ([`RegionUse::Step`]); a dot call's receiver steps number from
/// 0 below it.
pub const STEP_COERCE: u8 = 0x80;

/// The step number of an `.await`'s `poll`, above a receiver's steps.
pub const STEP_AWAIT: u8 = 0x7f;

/// The step number of a `?`'s exit call (`from_residual`), above a
/// receiver's steps.
pub const STEP_RESIDUAL: u8 = 0x7e;

/// The key of overloaded receiver step `k`'s records at call `node` of
/// `file` ([`RegionUse::Step`]): the node's key with the step above the
/// file number (files and steps both stay below 2^16).
pub fn step_key(file: u32, node: u32, k: u8) -> u64 {
    crate::names::node_key(file, node) | (u64::from(k) + 1) << 48
}

/// Whether `key` is a step's ([`step_key`]) and not a node's own.
pub fn is_step(key: u64) -> bool {
    key >> 48 != 0
}

/// Which `QDEPTH` regions in a closure's signature belong to its own
/// quantified callable bound rather than leaking from an open
/// higher-ranked call (`callvalue::source_call_callee`).
enum QDepthPolicy {
    All,
    None,
    Template {
        params: Vec<TyId>,
        result: Option<TyId>,
    },
}

impl Body<'_, '_> {
    /// Replaces leaked quantified-predicate regions (`QDEPTH`) in this
    /// body's closure signatures and expectations with `Region::AUTOREF`
    /// before `record_needs` marks closure regions and before the region
    /// check walks them.
    fn scrub_closure_qdepth(&mut self) {
        if self.cx.semantics {
            return;
        }
        let recs = &self.cx.out.closures.recs;
        let types = &self.cx.out.types;
        let mut todo: Vec<u32> = Vec::new();
        for (id, rec) in recs.iter().enumerate().rev() {
            if rec.def != self.def || rec.file != self.file {
                break;
            }
            let sig = types.closures[id].sig;
            let any = (sig != NONE && has_qdepth(types, sig))
                || (rec.written != NONE && has_qdepth(types, rec.written))
                || (rec.expected != NONE && has_qdepth(types, rec.expected));
            if any {
                todo.push(id as u32);
            }
        }
        for id in todo {
            let policy = self.qdepth_policy(id);
            if matches!(policy, QDepthPolicy::All) {
                continue;
            }
            let sig = self.cx.out.types.closures[id as usize].sig;
            if sig != NONE && has_qdepth(&self.cx.out.types, sig) {
                let clean = scrub_sig(&mut self.cx.out.types, sig, &policy);
                self.cx.out.types.closures[id as usize].sig = clean;
            }
            let written = self.cx.out.closures.recs[id as usize].written;
            if written != NONE && has_qdepth(&self.cx.out.types, written) {
                let clean = scrub_sig(&mut self.cx.out.types, written, &policy);
                self.cx.out.closures.recs[id as usize].written = clean;
            }
            let expected = self.cx.out.closures.recs[id as usize].expected;
            if expected != NONE && has_qdepth(&self.cx.out.types, expected) {
                let clean = scrub_sig(&mut self.cx.out.types, expected, &policy);
                self.cx.out.closures.recs[id as usize].expected = clean;
            }
        }
    }

    fn qdepth_policy(&mut self, id: u32) -> QDepthPolicy {
        let rec = &self.cx.out.closures.recs[id as usize];
        if rec.unexpected {
            return QDepthPolicy::None;
        }
        if !(rec.bound_sig || rec.goal_sig) || rec.bound_use == NONE {
            return QDepthPolicy::All;
        }
        let bound_use = NodeId::from_index(rec.bound_use);
        let Some((params, result)) = self.bound_callable_template(id, bound_use) else {
            return QDepthPolicy::All;
        };
        let types = &self.cx.out.types;
        let has_any = params.iter().any(|&p| has_qdepth(types, p))
            || result.is_some_and(|r| has_qdepth(types, r));
        if !has_any {
            QDepthPolicy::None
        } else {
            QDepthPolicy::Template { params, result }
        }
    }

    /// The declared callable-bound signature template `(inputs, output)` on
    /// `bound_use`'s callee for closure `id`, before substituting type
    /// arguments.
    fn bound_callable_template(
        &mut self,
        id: u32,
        bound_use: NodeId,
    ) -> Option<(Vec<TyId>, Option<TyId>)> {
        let (def, targs) = self.bound_use_item(bound_use)?;
        let types = &self.cx.out.types;
        let param_idx = types.list(targs).iter().position(|&arg| {
            let mut t = arg;
            while let TyKind::Reference { referent, .. } = types.kind(t) {
                t = referent;
            }
            matches!(types.kind(t), TyKind::Closure { id: cid, .. } if cid == id)
        })? as u32;
        let owner = self.cx.pred_owner(def);
        let traits = &self.cx.out.traits;
        let parent = traits
            .impl_member
            .get(&owner)
            .map(|&i| traits.impls[i as usize].self_def)
            .or_else(|| self.cx.out.inherent.members.get(&owner).copied())
            .or_else(|| {
                traits
                    .member_of
                    .get(&owner)
                    .map(|&t| traits.decls[t as usize].def)
            });
        let preds = traits
            .preds_of(owner)
            .iter()
            .chain(parent.into_iter().flat_map(|p| traits.preds_of(p)));
        let found = preds.clone().find_map(|p| {
            let library = self.cx.k.callable_kind(p.tref.def).is_some();
            let source = traits
                .lang_of(p.tref.def)
                .is_some_and(|l| l.callable_kind().is_some() || l.async_callable_kind().is_some());
            if !library && !source {
                return None;
            }
            let &[subj, inputs] = types.list(p.tref.targs) else {
                return None;
            };
            let mut s = subj;
            while let TyKind::Reference { referent, .. } = types.kind(s) {
                s = referent;
            }
            let TyKind::Param { index, .. } = types.kind(s) else {
                return None;
            };
            (index == param_idx).then_some((library, subj, inputs))
        })?;
        if found.0 {
            return Some((Vec::new(), None));
        }
        let (_, subj, inputs) = found;
        let TyKind::Tuple(items) = types.kind(inputs) else {
            return None;
        };
        let params = types.list(items).to_vec();
        let result = preds.into_iter().find_map(|q| {
            if !traits.is_equality(q.tref.def) {
                return None;
            }
            match *types.list(q.tref.targs) {
                [s, a, out] if s == subj && a == inputs => Some(out),
                _ => None,
            }
        });
        Some((params, result))
    }

    fn bound_use_item(&mut self, bound_use: NodeId) -> Option<(u32, List)> {
        let target = bound_use.index();
        let method_t = self.facts.iter().find_map(|&(node, fact)| match fact {
            PFact::Method { callee, .. } if node == target => Some(callee),
            _ => None,
        });
        if let Some(callee) = method_t
            && let Some(ty) = self.resolve(callee)
            && let TyKind::FnItem { def, targs, .. } = self.cx.out.types.kind(ty)
        {
            return Some((def, targs));
        }
        let node_ty = |this: &Self, node: NodeId| {
            let ty = *this.cx.out.node_types[this.file as usize].get(node.index() as usize)?;
            if ty == NONE {
                return None;
            }
            match this.cx.out.types.kind(ty) {
                TyKind::FnItem { def, targs, .. } | TyKind::Adt { def, targs, .. } => {
                    Some((def, targs))
                }
                _ => None,
            }
        };
        node_ty(self, bound_use).or_else(|| match self.ast.node(bound_use).kind {
            Kind::Call { callee, .. } => node_ty(self, callee),
            _ => None,
        })
    }
}

/// Whether `ty` contains any quantified-predicate region (`d >= QDEPTH`),
/// visiting each shared type node at most once.
fn has_qdepth(types: &Types, ty: TyId) -> bool {
    if !types.has_regions(ty) {
        return false;
    }
    let mut seen = FxSet::default();
    let mut stack = vec![ty];
    while let Some(t) = stack.pop() {
        if !seen.insert(t) || !types.has_regions(t) {
            continue;
        }
        match types.kind(t) {
            TyKind::Reference {
                region, referent, ..
            } => {
                if super::quantified::is_local(region) {
                    return true;
                }
                stack.push(referent);
            }
            TyKind::Adt { args, targs, .. }
            | TyKind::Projection { args, targs, .. }
            | TyKind::Opaque { args, targs, .. }
            | TyKind::Closure { args, targs, .. }
            | TyKind::FnItem { args, targs, .. } => {
                if types
                    .list(args)
                    .iter()
                    .any(|&raw| super::quantified::is_local(Region::from_raw(raw)))
                {
                    return true;
                }
                stack.extend_from_slice(types.list(targs));
            }
            TyKind::Dynamic {
                args,
                targs,
                region,
                ..
            } => {
                if super::quantified::is_local(region)
                    || types
                        .list(args)
                        .iter()
                        .any(|&raw| super::quantified::is_local(Region::from_raw(raw)))
                {
                    return true;
                }
                stack.extend_from_slice(types.list(targs));
            }
            TyKind::Tuple(items) => stack.extend_from_slice(types.list(items)),
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. }
            | TyKind::Pointer { pointee: elem, .. } => stack.push(elem),
            TyKind::Function { params, result, .. } => {
                stack.extend_from_slice(types.list(params));
                stack.push(result);
            }
            TyKind::Never
            | TyKind::Prim(_)
            | TyKind::Foreign { .. }
            | TyKind::Param { .. }
            | TyKind::ConstParam { .. }
            | TyKind::ConstValue { .. } => {}
        }
    }
    false
}

struct StripQDepth;

impl RegionFold for StripQDepth {
    fn region(&mut self, r: Region, _: u32) -> Region {
        if super::quantified::is_local(r) {
            Region::AUTOREF
        } else {
            r
        }
    }
}

fn scrub_sig(types: &mut Types, sig: TyId, policy: &QDepthPolicy) -> TyId {
    match policy {
        QDepthPolicy::All => sig,
        QDepthPolicy::None => fold_regions(types, sig, 0, &mut StripQDepth),
        QDepthPolicy::Template { params, result } => {
            let TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params: sig_params,
                result: sig_result,
            } = types.kind(sig)
            else {
                return fold_regions(types, sig, 0, &mut StripQDepth);
            };
            let ps: Vec<TyId> = types.list(sig_params).to_vec();
            let mut out_params = Vec::with_capacity(ps.len());
            for (at, p) in ps.into_iter().enumerate() {
                out_params.push(scrub_part(types, p, params.get(at).copied()));
            }
            let out_result = scrub_part(types, sig_result, *result);
            types.function_abi(
                u32::from(binders),
                &out_params,
                out_result,
                is_unsafe,
                c_abi,
            )
        }
    }
}

fn scrub_region(r: Region, tmpl: Option<Region>) -> Region {
    if !super::quantified::is_local(r) {
        return r;
    }
    match tmpl.and_then(|t| {
        t.as_bound()
            .filter(|&(d, _)| d >= super::quantified::QDEPTH)
    }) {
        Some((d, i)) => Region::bound(d, i),
        None => Region::AUTOREF,
    }
}

fn scrub_args(types: &mut Types, args: List, tmpl_args: List) -> List {
    let raws: Vec<u32> = types.list(args).to_vec();
    let ta: Vec<u32> = types.list(tmpl_args).to_vec();
    let mapped: Vec<u32> = raws
        .into_iter()
        .enumerate()
        .map(|(i, raw)| {
            let t = ta.get(i).map(|&tr| Region::from_raw(tr));
            scrub_region(Region::from_raw(raw), t).raw()
        })
        .collect();
    types.intern_list(&mapped)
}

fn scrub_list(types: &mut Types, items: List, tmpl_items: List) -> List {
    let xs: Vec<TyId> = types.list(items).to_vec();
    let ys: Vec<TyId> = types.list(tmpl_items).to_vec();
    let out: Vec<TyId> = xs
        .into_iter()
        .enumerate()
        .map(|(i, x)| scrub_part(types, x, ys.get(i).copied()))
        .collect();
    types.intern_list(&out)
}

fn scrub_part(types: &mut Types, sig: TyId, tmpl: Option<TyId>) -> TyId {
    if !has_qdepth(types, sig) {
        return sig;
    }
    let Some(tmpl) = tmpl else {
        return fold_regions(types, sig, 0, &mut StripQDepth);
    };
    if matches!(
        types.kind(tmpl),
        TyKind::Param { .. } | TyKind::Projection { .. }
    ) || !has_qdepth(types, tmpl)
    {
        return fold_regions(types, sig, 0, &mut StripQDepth);
    }
    match (types.kind(sig), types.kind(tmpl)) {
        (
            TyKind::Reference {
                mutable,
                region,
                referent,
            },
            TyKind::Reference {
                region: tr,
                referent: tref,
                ..
            },
        ) => {
            let region = scrub_region(region, Some(tr));
            let referent = scrub_part(types, referent, Some(tref));
            types.intern(TyKind::Reference {
                mutable,
                region,
                referent,
            })
        }
        (TyKind::Tuple(xs), TyKind::Tuple(ys)) => {
            let items = scrub_list(types, xs, ys);
            let slice: Vec<TyId> = types.list(items).to_vec();
            types.tuple(&slice)
        }
        (
            TyKind::Adt { def, args, targs },
            TyKind::Adt {
                def: d2,
                args: a2,
                targs: t2,
            },
        ) if def == d2 => {
            let args = scrub_args(types, args, a2);
            let targs = scrub_list(types, targs, t2);
            types.intern(TyKind::Adt { def, args, targs })
        }
        (
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            },
            TyKind::Array { elem: te, .. },
        ) => {
            let elem = scrub_part(types, elem, Some(te));
            types.intern(TyKind::Array {
                elem,
                len_lo,
                len_hi,
            })
        }
        (TyKind::ArrayN { elem, len }, TyKind::ArrayN { elem: te, .. }) => {
            let elem = scrub_part(types, elem, Some(te));
            types.array_of(elem, len)
        }
        (TyKind::Slice(elem), TyKind::Slice(te)) => {
            let elem = scrub_part(types, elem, Some(te));
            types.intern(TyKind::Slice(elem))
        }
        (TyKind::Pointer { mutable, pointee }, TyKind::Pointer { pointee: tp, .. }) => {
            let pointee = scrub_part(types, pointee, Some(tp));
            types.intern(TyKind::Pointer { mutable, pointee })
        }
        (TyKind::Pattern { base, pat }, TyKind::Pattern { base: tb, .. }) => {
            let base = scrub_part(types, base, Some(tb));
            types.intern(TyKind::Pattern { base, pat })
        }
        (
            TyKind::Opaque { id, args, targs },
            TyKind::Opaque {
                id: id2,
                args: a2,
                targs: t2,
            },
        ) if id == id2 => {
            let args = scrub_args(types, args, a2);
            let targs = scrub_list(types, targs, t2);
            types.intern(TyKind::Opaque { id, args, targs })
        }
        (
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            },
            TyKind::Dynamic {
                args: a2,
                targs: t2,
                region: tr,
                ..
            },
        ) => {
            let args = scrub_args(types, args, a2);
            let targs = scrub_list(types, targs, t2);
            let region = scrub_region(region, Some(tr));
            types.intern(TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            })
        }
        _ => sig,
    }
}
