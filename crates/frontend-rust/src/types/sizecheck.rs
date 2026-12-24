//! Declaration size checks: the sizedness requirements of field and
//! signature types, checked once every aggregate's fields are
//! elaborated, as the reference checks them after lowering every item.
//!
//! A struct identity is reserved sized before its fields are known, so a
//! field `s: S` or a parameter `[S; 1]` written before `struct S { tail:
//! str }` only shows its size afterwards ([`super::ty::Types::
//! refresh_sizes`]). An instance whose tail is a projection (`S<u16>` of
//! `struct S<T: Value> { tail: T::Out }`) keeps its identity's sized bit;
//! its completed storage tail ([`super::tails`]) decides it. A position
//! under a function pointer binder whose regions it names is not checked
//! (rustc's well-formedness skips predicates with escaping bound
//! regions: `for<'a> fn(&'a [S<'a, u16>; 0])` is accepted).

use super::Cx;
use super::TResult;
use super::features::Feature;
use super::tails::Tail;
use super::traits::TraitRef;
use super::ty::{self, List, Region, TyId, TyKind, Types};
use crate::names::{FxMap, NONE};
use crate::syntax::NodeId;

/// An unsized field other than a struct's last (reported at the field).
pub(super) const FIELD_SIZED: &str = "only a struct's final field may be unsized";
/// A field whose type needs a sized part it lacks: an unsized element or
/// tuple prefix.
const ILL_FORMED_FIELD: &str = "a field's type must be well-formed";
const ILL_FORMED_SIGNATURE: &str = "function signature contains an ill-formed type";
const UNSIZED_SIGNATURE: &str = "function parameters and result must be sized";
const ITEM_TYPE: &str = "constant and static types must be well-formed and sized";
/// rustc's packed-struct rule: dropping a packed struct moves its fields
/// to aligned storage, so a tail that may need destruction must be sized.
const PACKED_DROP: &str = "an unsized packed tail must not need destruction";

/// A trait argument an early evaluation took sized (a constant argument
/// typed before the aggregates' fields completed) whose completed fields
/// show it unsized, where the trait's own parameter must be sized
/// (reported at the use).
const EARLY_ARGUMENT: &str = "early generic argument must be sized";
pub(super) const UNSIZED_CALL: &str = "call parameters and result must be sized";
/// The impl such a use selected sizes the parameter that argument
/// instantiates (reported at the impl).
const EARLY_CALLABLE: &str = "trait callable requires an unambiguous concrete implementation";

/// How deep [`Cx::may_need_drop`] follows nested storage.
const DROP_DEPTH: u32 = 32;

/// A field type's size check, recorded as its aggregate's fields are
/// elaborated.
pub struct FieldSize {
    /// The number of field uses recorded before it: it is checked after
    /// them, in elaboration order.
    pub after: u32,
    /// Its aggregate's definition, whose assumptions normalize it.
    pub owner: u32,
    pub file: u32,
    pub node: u32,
    pub ty: TyId,
    /// Whether it is a struct's last field, which may be unsized.
    pub tail: bool,
    /// Whether its struct is `repr(packed)`.
    pub packed: bool,
}

/// A function signature's types (its parameters, then its result) whose
/// sizes are checked after the fields'.
pub struct SignatureSizes {
    pub def: u32,
    pub file: u32,
    pub node: u32,
    /// A required trait method has no body to size.
    pub required: bool,
    /// A constant's or static's type (its one type must be well formed
    /// and sized) rather than a function's.
    pub item: bool,
    pub types: Box<[TyId]>,
    /// The aggregate uses (definition, arguments) whose implicitly sized
    /// arguments the signature checked against identities reserved
    /// before their fields completed ([`size_pending`]): checked again.
    pub nominal: Box<[(u32, Box<[TyId]>)]>,
}

/// A size check that failed before the predicates of its declaration were
/// recorded.
pub enum LateSize {
    Field(FieldSize),
    Signature(SignatureSizes),
}

/// The aggregate applications `ty` holds (definition, arguments), for
/// an impl target its header never checked against completed fields.
pub(super) fn adt_uses(types: &Types, ty: TyId) -> Box<[(u32, Box<[TyId]>)]> {
    let mut out = Vec::new();
    let mut stack = vec![ty];
    while let Some(t) = stack.pop() {
        match types.kind(t) {
            TyKind::Adt { def, targs, .. } => {
                let items = types.list(targs);
                if !items.is_empty() {
                    out.push((def, items.to_vec().into_boxed_slice()));
                }
                stack.extend_from_slice(items);
            }
            TyKind::Tuple(list) => stack.extend_from_slice(types.list(list)),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                stack.push(elem)
            }
            TyKind::Pointer { pointee: inner, .. }
            | TyKind::Reference {
                referent: inner, ..
            } => stack.push(inner),
            _ => {}
        }
    }
    out.into_boxed_slice()
}

/// Whether `ty`'s sizedness may still change once every aggregate's
/// fields are complete: its tail (through tuples' last items) is an
/// aggregate or a projection.
pub(super) fn size_pending(types: &Types, ty: TyId) -> bool {
    let mut t = ty;
    loop {
        match types.kind(t) {
            TyKind::Adt { .. } | TyKind::Projection { .. } => return true,
            TyKind::Tuple(list) => match types.list(list).last() {
                Some(&last) => t = last,
                None => return false,
            },
            _ => return false,
        }
    }
}

impl Cx<'_> {
    /// Checks field `size`'s type ([`Cx::check_field_size`]), later if its
    /// aggregate may size it.
    pub(super) fn field_size(&mut self, size: FieldSize) -> TResult<()> {
        let checked = self.check_field_size(&size);
        if checked.is_err() && self.awaits_sizes(size.owner, &[size.ty]) {
            self.late_sizes.push(LateSize::Field(size));
            return Ok(());
        }
        checked
    }

    /// Whether a clause or bound of `owner`, or of the impl or trait whose
    /// member it is, may size what a failed check of `tys` found unsized: a
    /// projection, or the subject of a clause.
    fn awaits_sizes(&self, owner: u32, tys: &[TyId]) -> bool {
        let types = &self.out.types;
        (tys.iter()).any(|&t| types.has_projections(t) && types.has_params(t))
            || self.has_composite_clauses(owner)
    }

    /// Judges the size checks that waited for the predicates of their
    /// declarations, under what those say.
    pub(super) fn judge_late_sizes(&mut self) -> TResult<()> {
        for late in std::mem::take(&mut self.late_sizes) {
            match late {
                LateSize::Field(size) => {
                    self.assume_environment(size.owner);
                    self.check_field_size(&size)?;
                }
                LateSize::Signature(s) => {
                    self.assume_environment(s.def);
                    if let Some(message) = self.signature_fits(&s, &mut FxMap::default())? {
                        return Err(self.error(s.file, NodeId::from_index(s.node), message));
                    }
                }
            }
        }
        Ok(())
    }

    /// Checks field `size`'s type: well formed, and sized unless it is a
    /// struct's last field.
    pub(super) fn check_field_size(&mut self, size: &FieldSize) -> TResult<()> {
        let ty = size.ty;
        // The aggregate's own where-clauses size a composite field (`s:
        // S<T>` under `where S<T>: Sized`, rustc's field well-formedness).
        let fits = |cx: &mut Self, ty: TyId| {
            let formed = cx.out.types.is_well_formed(ty) && cx.tail_formed(ty);
            let types = &cx.out.types;
            formed
                && (size.tail
                    || (types.is_sized(ty) || cx.out.records.sized_assumed(types, ty))
                        && cx.tail_sized_here(ty))
        };
        if !fits(self, ty)
            && !self
                .normal_under(size.owner, ty)
                .is_some_and(|n| fits(self, n))
        {
            let message = match self.formed_given(ty, &[]) {
                true => FIELD_SIZED,
                false => self.ill_formed(ty, &[], ILL_FORMED_FIELD),
            };
            return Err(self.error(size.file, NodeId::from_index(size.node), message));
        }
        // A packed struct's unsized tail must not need destruction (rustc
        // then requires every field sized; a `?Sized` parameter may),
        // judged on its normal form (`t: <u8 as P>::O` for `O = [u8]`).
        // Only a packed tail walks its storage tail.
        if size.packed && size.tail && (!self.out.types.is_sized(ty) || !self.tail_sized_here(ty)) {
            let judged = self.normal_assuming(size.owner, ty);
            if self.may_need_drop(judged) {
                return Err(self.error(size.file, NodeId::from_index(size.node), PACKED_DROP));
            }
        }
        Ok(())
    }

    /// Whether impl `owner`'s definition `ty` is well formed once every
    /// impl is indexed, itself or in its normal form: a position that must
    /// be sized holds no relaxed projection that nothing sizes (`(T::Out,
    /// u16)` for `type Out: ?Sized`).
    pub(super) fn definition_formed(&mut self, owner: u32, ty: TyId) -> bool {
        if !self.has_projected_tails() || !self.out.types.has_projections(ty) {
            return true;
        }
        let normal = self.normal_assuming(owner, ty);
        let formed = self.tail_formed(ty)
            || normal != ty && self.out.types.is_well_formed(normal) && self.tail_formed(normal);
        formed
            && adt_uses(&self.out.types, normal)
                .iter()
                .all(|(def, args)| self.nominal_sizes_hold(owner, *def, args))
    }

    /// Whether type `ty`, written in `owner`'s body, is well formed: by
    /// its parts alone, or under what `owner`'s where clauses size (`let
    /// all: &[Self]` under `where Self: Sized`).
    pub(super) fn formed_in_body(&mut self, owner: u32, ty: TyId) -> bool {
        let formed = self.out.types.is_well_formed(ty)
            || owner != NONE && {
                let sized = self.sized_params(owner);
                let (types, records) = (&self.out.types, &self.out.records);
                types.well_formed_where(ty, |t| {
                    types.sized_given(t, &sized) || records.sized_assumed(types, t)
                })
            };
        formed && self.tail_formed(ty)
    }

    /// Whether the parts of `ty` that must be sized are, once the
    /// parameters in `sized` are.
    fn formed_given(&mut self, ty: TyId, sized: &[u32]) -> bool {
        self.out.types.well_formed_given(ty, sized) && self.tail_formed(ty)
    }

    /// The message of ill-formed `ty`: an aggregate's when it is one of
    /// its arguments that lacks a sized part, wherever `ty` names it,
    /// else `other`. (Only an error's path asks.)
    fn ill_formed(&mut self, ty: TyId, sized: &[u32], other: &'static str) -> &'static str {
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            let types = &self.out.types;
            match types.kind(t) {
                TyKind::Adt { targs, .. } => {
                    let args = types.list(targs).to_vec();
                    if args.into_iter().any(|arg| !self.formed_given(arg, sized)) {
                        return super::assume::NOMINAL_SIZED;
                    }
                }
                TyKind::Tuple(list) => stack.extend_from_slice(types.list(list)),
                TyKind::Array { elem: inner, .. }
                | TyKind::ArrayN { elem: inner, .. }
                | TyKind::Slice(inner)
                | TyKind::Pointer { pointee: inner, .. }
                | TyKind::Reference {
                    referent: inner, ..
                } => stack.push(inner),
                TyKind::Function { params, result, .. } => {
                    stack.extend_from_slice(types.list(params));
                    stack.push(result);
                }
                _ => {}
            }
        }
        other
    }

    /// `ty`'s normal form under `owner`'s assumptions (itself without
    /// projections).
    pub(super) fn normal_assuming(&mut self, owner: u32, ty: TyId) -> TyId {
        if !self.out.types.has_projections(ty) {
            return ty;
        }
        let env = self.assumptions(owner);
        let signature = std::mem::replace(&mut self.ready.signature, true);
        let normal = self.normalize_assuming(ty, &env);
        self.ready.signature = signature;
        normal
    }

    /// Whether values of `ty` may need destruction, judged structurally
    /// before layouts: an aggregate with a Drop impl (its lowered header;
    /// the impl is checked later) or holding such a value, or a type a
    /// parameter or projection leaves unknown.
    fn may_need_drop(&self, ty: TyId) -> bool {
        let types = &self.out.types;
        let targets: Vec<u32> = (self.drops.selfs.values())
            .filter_map(|s| match types.kind(s.template) {
                TyKind::Adt { def, .. } => Some(def),
                _ => None,
            })
            .collect();
        self.needs_drop_in(&targets, ty, 0)
    }

    fn needs_drop_in(&self, targets: &[u32], ty: TyId, depth: u32) -> bool {
        if depth > DROP_DEPTH {
            return true;
        }
        let types = &self.out.types;
        let inner = |t: TyId| self.needs_drop_in(targets, t, depth + 1);
        match types.kind(ty) {
            TyKind::Param { .. } | TyKind::Projection { .. } | TyKind::Opaque { .. } => {
                !self.out.records.implements(types, ty, super::adt::COPY)
            }
            // rustc's `needs_drop_components`: an array of length zero
            // needs none whatever its element (an unevaluated length
            // needs its element's).
            TyKind::Array {
                len_lo: 0,
                len_hi: 0,
                ..
            } => false,
            TyKind::Slice(elem) | TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => {
                inner(elem)
            }
            TyKind::Tuple(list) => types.list(list).iter().any(|&t| inner(t)),
            TyKind::Adt { def, targs, .. } => {
                if targets.contains(&def) {
                    return true;
                }
                if def == self.out.records.manually_drop {
                    return false;
                }
                let Some(adt) = self.out.records.of_ty(types, ty) else {
                    return true;
                };
                // A field naming a parameter needs drop when an argument
                // may (an over-approximation: the field may not store it).
                let a = self.out.records.adts[adt as usize];
                let args = || types.list(targs).iter().any(|&t| inner(t));
                (a.first..a.first + a.count).any(|v| {
                    (self.out.records.variant_fields(v).iter()).any(|f| {
                        if types.has_params(f.ty) {
                            args()
                        } else {
                            inner(f.ty)
                        }
                    })
                })
            }
            _ => false,
        }
    }

    /// Rechecks, once the aggregates' fields complete, the closed trait
    /// constant uses typed so far (by the early evaluations of constant
    /// arguments, which took an aggregate whose fields were incomplete as
    /// sized), in typing order: the trait's sized parameters, then the
    /// sized parameters of the impl the use selects, must take sized
    /// arguments (`early-associated-constants-recheck-nominal-size-
    /// after-fields-complete`). The selection's scratch types roll back.
    pub(super) fn check_early_uses(&mut self) -> TResult<()> {
        for at in 0..self.consts.use_count() {
            let (key, owner) = self.consts.use_at(at);
            let Some(&(def, args)) = self.out.const_uses.get(&key) else {
                continue;
            };
            let Some(&t) = self.out.traits.member_of.get(&def) else {
                continue;
            };
            let items: Vec<TyId> = self.out.types.list(args).to_vec();
            if !self.params_of(owner).is_empty()
                || items.iter().any(|&a| self.out.types.has_params(a))
            {
                continue;
            }
            if !items.iter().any(|&a| self.mentions_unsized(a)) {
                continue;
            }
            let (file, node) = ((key >> 32) as u32, NodeId::from_index(key as u32));
            let trait_def = self.out.traits.decls[t as usize].def;
            if self.sized_args_unsized(trait_def, &items) {
                return Err(self.error(file, node, EARLY_ARGUMENT));
            }
            let mark = self.out.types.mark();
            let erased: Vec<TyId> = items
                .iter()
                .map(|&a| self.out.types.erase_regions(a))
                .collect();
            let erased = self.out.types.intern_list(&erased);
            let blame = match self.with_records(|out| out.const_impl(t, erased)) {
                Some((imp, out)) => {
                    let self_def = self.out.traits.impls[imp as usize].self_def;
                    self.sized_args_unsized(self_def, &out).then_some(self_def)
                }
                None => None,
            };
            self.out.types.rollback_grown(mark);
            if let Some(self_def) = blame {
                let (file, node, _) = self.item_of(self_def);
                return Err(self.error(file, node, EARLY_CALLABLE));
            }
        }
        Ok(())
    }

    /// Whether one of `owner`'s sized type parameters takes (from `args`,
    /// in parameter order) a type whose completed fields show it unsized
    /// or ill formed.
    fn sized_args_unsized(&mut self, owner: u32, args: &[TyId]) -> bool {
        let params: Vec<(u32, bool)> = self
            .params_of(owner)
            .iter()
            .map(|p| (p.def, p.is_const()))
            .collect();
        for ((pdef, is_const), &arg) in params.into_iter().zip(args) {
            if is_const
                || arg == crate::names::NONE
                || !super::tails::sized_param(&self.out.types, &self.out.records, pdef)
            {
                continue;
            }
            let types = &self.out.types;
            if !types.is_sized(arg)
                || !types.is_well_formed(arg)
                || !self.tail_formed(arg)
                || self.tail_unsized(arg)
            {
                return true;
            }
        }
        false
    }

    /// Whether `ty` or a type it names is unsized or ill formed by its
    /// completed fields (a cheap filter before a selection).
    fn mentions_unsized(&mut self, ty: TyId) -> bool {
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            let types = &self.out.types;
            if !types.is_sized(t) || !types.is_well_formed(t) || self.tail_unsized(t) {
                return true;
            }
            let types = &self.out.types;
            match types.kind(t) {
                TyKind::Tuple(list) | TyKind::Adt { targs: list, .. } => {
                    stack.extend_from_slice(types.list(list))
                }
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                    stack.push(elem)
                }
                TyKind::Pointer { pointee: inner, .. }
                | TyKind::Reference {
                    referent: inner, ..
                } => stack.push(inner),
                _ => {}
            }
        }
        false
    }

    /// The type a failed size check of `ty` retries: its normal form under
    /// `owner`'s assumptions when that changes it (a relaxed projection
    /// decided by an equality bound, `T: Tr<Out = u8>`), or `()` when its
    /// open tail is a relaxed projection only an impl can decide (below).
    fn normal_under(&mut self, owner: u32, ty: TyId) -> Option<TyId> {
        if !self.out.types.has_projections(ty) {
            return None;
        }
        let normal = self.normal_field(owner, ty);
        if normal != ty {
            return Some(normal);
        }
        // A relaxed projection over parameters whose trait has a blanket
        // impl (`impl<T> A for T`, not yet indexed here: the impls of a
        // parameter `Self` are selected once headers are checked) may be
        // decided by its definition, which the uses that normalize it size
        // (a body's locals); one only an assumption can hold stays rigid.
        let Tail::Open(t) = self.storage_tail(ty) else {
            return None;
        };
        let TyKind::Projection {
            owner: trait_def, ..
        } = self.out.types.kind(t)
        else {
            return None;
        };
        self.has_written_blanket(trait_def).then_some(ty::UNIT)
    }

    /// `ty`'s normal form under the bounds of `owner`, an aggregate or
    /// function whose header may not have recorded them yet.
    pub(super) fn normal_field(&mut self, owner: u32, ty: TyId) -> TyId {
        let normal = self.normal_assuming(owner, ty);
        match self.out.types.has_projections(normal) {
            true => self.normal_as_written(owner, normal),
            false => normal,
        }
    }

    /// `ty`'s normal form under the bounds that `owner` and the impl it is
    /// a member of write (`impl<T: Tr<Out = u8>> S<T> { fn f() -> T::Out
    /// }`). An impl's and an aggregate's are recorded after signatures and
    /// fields are sized, so they are lowered here, for this answer only. A
    /// bound that does not lower is its header's error.
    fn normal_as_written(&mut self, owner: u32, ty: TyId) -> TyId {
        let mut env: Vec<TraitRef> = Vec::new();
        for def in self.impl_of_member(owner).into_iter().chain([owner]) {
            if self.out.traits.pred_range.contains_key(&def) {
                continue;
            }
            let (file, _, item) = self.item_of(def);
            let lifetimes = match self.impl_frames.get(&def) {
                Some(frame) => frame.lifetimes.clone(),
                None => self.declared_lifetimes(file, &item),
            };
            let (_, range) = self.item_bounds(file, &item, &lifetimes);
            let bounds = &self.out.traits.preds[range.0 as usize..range.1 as usize];
            env.extend(bounds.iter().map(|p| p.tref));
            self.drop_preds(range);
        }
        if env.is_empty() {
            return ty;
        }
        env.extend(self.assumptions(owner));
        let env = self.close_supers(env);
        self.normalize_assuming(ty, &env)
    }

    /// Whether some impl of `trait_def` is written for a bare type
    /// parameter (a syntactic scan of the impls naming it).
    fn has_written_blanket(&mut self, trait_def: u32) -> bool {
        self.impls_naming(trait_def).into_iter().any(|at| {
            let self_def = self.out.traits.impls[at as usize].self_def;
            let (file, _, item) = self.item_of(self_def);
            let crate::syntax::ItemKind::Impl { ty: target, .. } = item.kind else {
                return false;
            };
            let target = super::refcast::cast_operand(&self.k.files[file as usize].ast, target);
            self.reference(file, target, crate::names::Ns::Type)
                .is_some_and(|d| self.k.defs[d as usize].kind == crate::names::DefKind::Generic)
        })
    }

    /// Checks every recorded signature's types, in definition order: well
    /// formed, and sized for a function with a body. A member's sizing
    /// where clause (`where Self: Copy`) sizes its parameter; a
    /// where-clause may assume an unsized-looking composite Sized.
    pub(super) fn check_signature_sizes(&mut self) -> TResult<()> {
        let mut all = std::mem::take(&mut self.signature_sizes);
        // The receivers in declaration order (a language trait's members
        // precede the others), their errors in definition order.
        let mut receivers = FxMap::default();
        for s in all.iter().filter(|s| !s.item) {
            if let Err(error) = self.check_source_signature(s.def) {
                receivers.insert(s.def, error);
            }
        }
        all.sort_by_key(|s| s.def);
        for s in all {
            let Some(message) = self.signature_fits(&s, &mut receivers)? else {
                continue;
            };
            // A clause of the function, its impl or its trait may size what
            // its signature leaves open; the predicates are recorded after
            // these checks, so a signature that needs one waits for them.
            if s.item || !self.awaits_sizes(s.def, &s.types) {
                return Err(self.error(s.file, NodeId::from_index(s.node), message));
            }
            if let Some(error) = receivers.remove(&s.def) {
                return Err(error);
            }
            self.late_sizes.push(LateSize::Signature(s));
        }
        Ok(())
    }

    /// What signature or item type `s` violates, if anything
    /// ([`Cx::check_signature_sizes`]).
    fn signature_fits(
        &mut self,
        s: &SignatureSizes,
        receivers: &mut FxMap<u32, super::TypeError>,
    ) -> TResult<Option<&'static str>> {
        self.out.records.enter_body(s.def);
        let fits = self.signature_fits_within(s, receivers);
        self.out.records.enter_body(NONE);
        fits
    }

    /// [`Cx::signature_fits`] under what holds in the function alone.
    fn signature_fits_within(
        &mut self,
        s: &SignatureSizes,
        receivers: &mut FxMap<u32, super::TypeError>,
    ) -> TResult<Option<&'static str>> {
        for (def, args) in s.nominal.iter() {
            if !self.nominal_sizes_hold(s.def, *def, args) {
                return Ok(Some(super::assume::NOMINAL_SIZED));
            }
        }
        if s.item {
            let ty = s.types[0];
            let types = &self.out.types;
            let fits = types.is_well_formed(ty)
                && types.is_sized(ty)
                && self.tail_formed(ty)
                && self.tail_sized_here(ty);
            return Ok((!fits).then_some(ITEM_TYPE));
        }
        if let Some(error) = receivers.remove(&s.def) {
            return Err(error);
        }
        let mut sized: Option<Vec<u32>> = None;
        for &ty in s.types.iter() {
            let mut formed = |cx: &mut Self, ty: TyId| {
                let formed = cx.out.types.is_well_formed(ty) || {
                    let given = sized.get_or_insert_with(|| cx.sized_params(s.def));
                    cx.out.types.well_formed_given(ty, given)
                };
                formed && cx.tail_formed(ty)
            };
            if !formed(self, ty)
                && !self
                    .normal_under(s.def, ty)
                    .is_some_and(|n| formed(self, n))
            {
                let given = sized.take().unwrap_or_default();
                return Ok(Some(self.ill_formed(ty, &given, ILL_FORMED_SIGNATURE)));
            }
        }
        if s.required {
            return Ok(None);
        }
        // Under `unsized_fn_params` the parameters may be unsized; the
        // result (last) is still sized.
        let from = if self.feature_of(s.def, Feature::UnsizedFnParams) {
            s.types.len().saturating_sub(1)
        } else {
            0
        };
        for &ty in s.types[from..].iter() {
            let mut fits = |cx: &mut Self, ty: TyId| -> TResult<bool> {
                let types = &cx.out.types;
                let flagged = types.is_sized(ty)
                    || cx.out.records.sized_assumed(types, ty)
                    || {
                        let given = sized.get_or_insert_with(|| cx.sized_params(s.def));
                        cx.out.types.sized_given(ty, given)
                    }
                    || cx.owner_assumes_sized(s.def, ty)?;
                Ok(flagged && cx.tail_sized_here(ty))
            };
            let normal_fits = match fits(self, ty)? {
                true => true,
                false => match self.normal_under(s.def, ty) {
                    Some(n) => fits(self, n)?,
                    None => false,
                },
            };
            if !normal_fits {
                return Ok(Some(UNSIZED_SIGNATURE));
            }
        }
        Ok(None)
    }

    /// Whether impl member `def`'s impl assumes `ty` sized by a where
    /// clause on a composite subject (`impl<T: ?Sized> S<T> where S<T>:
    /// Sized { fn take(self) {} }`): the impl's assumptions are recorded
    /// with the headers, after these checks, so they are recorded now
    /// ([`Cx::impl_assumptions`], once per impl).
    fn owner_assumes_sized(&mut self, def: u32, ty: TyId) -> TResult<bool> {
        let Some(owner) = self.impl_of_member(def) else {
            return Ok(false);
        };
        self.impl_assumptions(owner, true)?;
        Ok(self.out.records.sized_assumed(&self.out.types, ty))
    }

    /// The impl whose member `def` is.
    pub(super) fn impl_of_member(&self, def: u32) -> Option<u32> {
        self.out.inherent.members.get(&def).copied().or_else(|| {
            let imp = *self.out.traits.impl_member.get(&def)?;
            Some(self.out.traits.impls[imp as usize].self_def)
        })
    }

    /// Whether `ty`, which its sized bit (or its owner's assumptions) shows
    /// sized, has a sized completed storage tail: a tail an instance's
    /// projection leaves open needs an assumption of it (`where T::Out:
    /// Sized`) or of the type.
    pub(super) fn tail_sized_here(&mut self, ty: TyId) -> bool {
        if !self.tail_may_unsize(ty) {
            return true;
        }
        match self.storage_tail(ty) {
            Tail::Sized => true,
            Tail::Slice(_) | Tail::Str | Tail::Object(_) => {
                self.out.records.sized_assumed(&self.out.types, ty)
            }
            // A Copy or Clone assumption implies Sized (`where T::Out: Copy`).
            Tail::Open(t) => match self.out.types.kind(t) {
                TyKind::Projection { .. } => {
                    let types = &self.out.types;
                    self.out.records.sizing_assumed(types, t)
                        || self.out.records.sized_assumed(types, ty)
                }
                _ => true,
            },
        }
    }

    /// Whether the positions of `ty` that must be sized (array and slice
    /// elements, tuple items but the last) have sized completed tails,
    /// past the sized bits that already decided them. Only instances of
    /// structs with projected tails are read; a position naming a region
    /// of a function pointer binder inside `ty` is skipped.
    pub(super) fn tail_formed(&mut self, ty: TyId) -> bool {
        if !self.has_projected_tails() {
            return true;
        }
        let mut stack: Vec<(TyId, u32)> = vec![(ty, 0)];
        while let Some((t, binders)) = stack.pop() {
            let mut sized: Vec<TyId> = Vec::new();
            match self.out.types.kind(t) {
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                    sized.push(elem);
                    stack.push((elem, binders));
                }
                TyKind::Tuple(list) => {
                    let items = self.out.types.list(list);
                    if let Some((_, init)) = items.split_last() {
                        sized.extend_from_slice(init);
                    }
                    stack.extend(items.iter().map(|&i| (i, binders)));
                }
                TyKind::Adt { targs, .. }
                | TyKind::Projection { targs, .. }
                | TyKind::Opaque { targs, .. } => {
                    stack.extend(self.out.types.list(targs).iter().map(|&i| (i, binders)));
                }
                TyKind::Pointer { pointee: inner, .. }
                | TyKind::Reference {
                    referent: inner, ..
                } => stack.push((inner, binders)),
                TyKind::Function { params, result, .. } => {
                    stack.extend(
                        self.out
                            .types
                            .list(params)
                            .iter()
                            .map(|&i| (i, binders + 1)),
                    );
                    stack.push((result, binders + 1));
                }
                _ => {}
            }
            for e in sized {
                if binders > 0 && names_bound(&self.out.types, e, binders, 0) {
                    continue;
                }
                if self.out.types.is_sized(e) && !self.tail_sized_here(e) {
                    return false;
                }
            }
        }
        true
    }
}

/// Whether `ty`, `depth` function binders below a position, names a
/// region bound by one of the `outer` binders enclosing that position.
pub(super) fn names_bound(types: &Types, ty: TyId, outer: u32, depth: u32) -> bool {
    if !types.has_regions(ty) {
        return false;
    }
    let hit = |r: Region| {
        r.as_bound()
            .is_some_and(|(d, _)| d >= depth && d < depth + outer)
    };
    let raws = |l: List| types.list(l).iter().any(|&raw| hit(Region::from_raw(raw)));
    let any = |l: List, depth: u32| {
        types
            .list(l)
            .iter()
            .any(|&t| names_bound(types, t, outer, depth))
    };
    match types.kind(ty) {
        TyKind::Reference {
            region, referent, ..
        } => hit(region) || names_bound(types, referent, outer, depth),
        TyKind::Function { params, result, .. } => {
            any(params, depth + 1) || names_bound(types, result, outer, depth + 1)
        }
        TyKind::Adt { args, targs, .. }
        | TyKind::Projection { args, targs, .. }
        | TyKind::Opaque { args, targs, .. } => raws(args) || any(targs, depth),
        TyKind::Tuple(items) => any(items, depth),
        TyKind::Array { elem, .. }
        | TyKind::ArrayN { elem, .. }
        | TyKind::Slice(elem)
        | TyKind::Pointer { pointee: elem, .. } => names_bound(types, elem, outer, depth),
        _ => false,
    }
}
