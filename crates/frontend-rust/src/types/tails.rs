//! Completed storage tails: what a pointer to a type carries, read from
//! the instantiated last field of its structs once their fields are
//! complete.
//!
//! A struct's sizedness is its storage tail's: `struct S<T: Value> {
//! tail: T::Out }` is unsized at `S<u16>` when `<u16 as Value>::Out`
//! normalizes to `str`, though its identity was reserved sized before
//! its fields were elaborated. The tail query substitutes an instance's
//! arguments into the template's last field and normalizes it when its
//! inputs are closed; a `?Sized` parameter or a relaxed projection over
//! open inputs stays open (the caller's assumptions decide it). It
//! describes pointer representation; well-formedness and the sizedness
//! requirements of declarations are checked by their owners.
//!
//! This module owns an instance's actual last field ([`stored_last`]):
//! typing substitutes the template's and normalizes it (memoized per
//! instance); once mono creates the instance records, whose projection
//! fields are normalized, every reader takes the record's. Typing,
//! coherence and declaration errors ask [`Cx::storage_tail`]; monomorphic
//! selection [`super::Typed::tail_unsized`]; layouts read the sized bit
//! [`settle_instance_sizes`] clears from the same walk, and lowering the
//! unsizing metadata's array ([`Adts::sized_tail`]).

use super::Cx;
use super::adt::{Adts, CLONE, COPY, aggregates_named, last_unsized, tail_of};
use super::body::Body;
use super::generics::SIZED_BOUND;
use super::infer::{T, VarKind, View};
use super::solve::Outcome;
use super::ty::{self, LastField, List, Subst, TyId, TyKind, Types};
use crate::names::FxMap;

/// How many aggregate and tuple layers a tail query follows (a recursive
/// instantiation is rejected by its owner): rustc's `struct_tail` follows
/// up to its default recursion limit, 128 layers, before the type's own
/// step (`0 as *const S` for `S` nested 64 deep is thin).
const TAIL_DEPTH: u32 = 129;

/// The storage tail of a type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tail {
    /// Statically sized: a thin pointer.
    Sized,
    /// A slice of this element type: a pointer carries its element count.
    Slice(TyId),
    /// `str`: a pointer carries its byte count.
    Str,
    /// Decided by the caller's assumptions: a `?Sized` parameter or a
    /// relaxed projection whose inputs stay open.
    Open(TyId),
    /// This object type: a pointer carries its vtable.
    Object(TyId),
}

impl Tail {
    /// Whether the tail is definitely unsized.
    pub fn is_unsized(self) -> bool {
        matches!(self, Tail::Slice(_) | Tail::Str | Tail::Object(_))
    }
}

/// Per struct instance, its completed (normalized, region-erased) last
/// field type, valid while the type table sees no rollback.
#[derive(Default)]
pub struct TailMemo {
    rollbacks: u32,
    of: FxMap<TyId, TyId>,
}

/// What the structs' last fields decide ([`Cx::settle_tails`]): the
/// definitions whose sized-looking identity may hide an unsized tail, and
/// which structs a later declaration can change.
#[derive(Default)]
pub(super) struct SettledTails {
    /// Whether every struct is settled and typing is over: only those
    /// filled since are open.
    closed: bool,
    /// The imported structs filled since the last settling.
    pub(super) filled: Vec<u32>,
    /// How many trait declarations' associated types are in `relaxed`.
    traits: usize,
    /// Per aggregate, the sized structs whose last field names it.
    named_by: FxMap<u32, Vec<u32>>,
    /// Per aggregate, the structs whose tail path passes it, and per
    /// associated type declaration, those whose path ends at it.
    passed_by: FxMap<u32, Vec<u32>>,
    ends_at: FxMap<u32, Vec<u32>>,
    /// Structs whose last field reaches a relaxed (`?Sized`) projection
    /// along its tail (directly or through another such struct): their
    /// instances' sized bits come from the reserved identity, so their
    /// tails are read.
    projected: FxMap<u32, ()>,
    /// The associated type declarations relaxed ([`relaxed_assoc`]) by
    /// their completed bounds: their projections carry the sized bit of
    /// every projection, so declaration and use checks read their storage
    /// tails.
    relaxed: FxMap<u32, ()>,
}

/// Whether rigid projections of associated type declaration `def` may be
/// unsized: declared `?Sized` without a Copy or Clone bound (which imply
/// `Sized`).
pub(super) fn relaxed_assoc(adts: &Adts, def: u32) -> bool {
    adts.assoc_bits
        .get(&def)
        .is_some_and(|&bits| (bits | adts.projection_bits(def)) & (SIZED_BOUND | COPY | CLONE) == 0)
}

/// Whether type parameter `def` must be sized: not relaxed by `?Sized`,
/// or bounded by `Sized`, Copy or Clone.
pub(super) fn sized_param(types: &Types, adts: &Adts, def: u32) -> bool {
    !types.is_unsized_param(def) || adts.param_bound(def) & (SIZED_BOUND | COPY | CLONE) != 0
}

/// One step of a storage tail walk.
enum Step {
    Done(Tail),
    /// The tail continues at this type.
    Next(TyId),
    /// An instance's last field naming closed projections, or a closed
    /// relaxed projection: the tail continues at its normal form.
    Normalize(TyId),
}

/// The tail of a projection its normalization left as it is.
fn rigid_tail(types: &Types, adts: &Adts, t: TyId) -> Option<Tail> {
    match types.kind(t) {
        TyKind::Projection { def, .. } if relaxed_assoc(adts, def) => Some(Tail::Open(t)),
        TyKind::Projection { .. } => Some(Tail::Sized),
        _ => None,
    }
}

fn tail_step(types: &mut Types, adts: &Adts, t: TyId) -> Step {
    match types.kind(t) {
        TyKind::Prim(_) if t == ty::STR => Step::Done(Tail::Str),
        TyKind::Slice(elem) => Step::Done(Tail::Slice(elem)),
        TyKind::Dynamic { .. } => Step::Done(Tail::Object(t)),
        TyKind::Tuple(list) => match types.list(list).last() {
            Some(&last) => Step::Next(last),
            None => Step::Done(Tail::Sized),
        },
        TyKind::Param { def, .. } => Step::Done(if sized_param(types, adts, def) {
            Tail::Sized
        } else {
            Tail::Open(t)
        }),
        // A relaxed projection naming no parameter is its normal form's
        // (`<u8 as Tr>::Out` = `[u8]`); one over open inputs stays open.
        TyKind::Projection { def, .. } => match relaxed_assoc(adts, def) {
            true if !types.has_params(t) => Step::Normalize(t),
            true => Step::Done(Tail::Open(t)),
            false => Step::Done(Tail::Sized),
        },
        TyKind::Adt { .. } => match instance_last(types, adts, t) {
            None => Step::Done(Tail::Sized),
            Some(last) if types.has_projections(last) && !types.has_params(last) => {
                Step::Normalize(last)
            }
            Some(last) => Step::Next(last),
        },
        _ => Step::Done(Tail::Sized),
    }
}

/// Struct instance `ty`'s last field as stored: its instance record's
/// once mono created it (substituted, region-erased, its projections
/// normalized), else its template's with the arguments that instantiate
/// it (`EMPTY` when it names no parameter); `None` for an enum or a
/// struct without fields.
fn stored_last(types: &Types, adts: &Adts, ty: TyId) -> Option<(TyId, List)> {
    let TyKind::Adt { def, targs, .. } = types.kind(ty) else {
        return None;
    };
    let recorded = match targs == List::EMPTY {
        true => None,
        false => adts.inst_of.get(&ty).copied(),
    };
    let a = adts.adts[recorded.map_or_else(|| adts.of_def.get(&def).copied(), Some)? as usize];
    if a.is_enum || a.count == 0 {
        return None;
    }
    let last = adts.variant_fields(a.first).last()?.ty;
    match recorded.is_none() && types.has_params(last) {
        true => Some((last, targs)),
        false => Some((last, List::EMPTY)),
    }
}

/// The last field type of struct instance `ty` ([`stored_last`]), its
/// arguments substituted and regions erased.
fn instance_last(types: &mut Types, adts: &Adts, ty: TyId) -> Option<TyId> {
    let (last, targs) = stored_last(types, adts, ty)?;
    let last = match targs != List::EMPTY {
        true => {
            let args: Vec<TyId> = types.list(targs).to_vec();
            types.subst(
                last,
                Subst {
                    regions: None,
                    types: &args,
                },
            )
        }
        false => last,
    };
    Some(types.erase_regions(last))
}

/// The type `ty`'s storage tail reaches without interning: through
/// tuples' last items and structs' stored last fields ([`stored_last`];
/// a template's that names its arguments only through its tail parameter
/// [`Adts::tail_param`]). Mono reads it once every concrete instance has
/// its record.
fn recorded_tail(types: &Types, adts: &Adts, ty: TyId) -> TyId {
    let mut t = ty;
    for _ in 0..TAIL_DEPTH {
        let next = match types.kind(t) {
            TyKind::Tuple(list) => types.list(list).last().copied(),
            TyKind::Adt { def, .. } => match stored_last(types, adts, t) {
                Some((last, List::EMPTY)) => Some(last),
                Some((_, targs)) => adts
                    .tail_param(types, def)
                    .and_then(|at| types.list(targs).get(at as usize).copied()),
                None => None,
            },
            _ => None,
        };
        match next {
            Some(next) => t = next,
            None => return t,
        }
    }
    t
}

/// Clears the sized bit of each concrete struct instance interned since
/// type `from` whose storage tail ([`recorded_tail`] over the normalized
/// instance records) is unsized: `S<u16>` for `struct S<T: A> { tail:
/// T::Out }` with `<u16 as A>::Out = [u8]` was reserved sized before its
/// fields completed. Runs before the layouts that read it (a pointer to
/// it is wide). Linear in the new types, each followed through its
/// struct tails.
pub(super) fn settle_instance_sizes(types: &mut Types, adts: &Adts, from: usize) {
    for at in from..types.len() {
        let ty = at as TyId;
        let TyKind::Adt { targs, .. } = types.kind(ty) else {
            continue;
        };
        if targs == List::EMPTY || !types.is_sized(ty) || types.has_params(ty) {
            continue;
        }
        let tail = recorded_tail(types, adts, ty);
        if tail != ty && !types.is_sized(tail) {
            types.clear_sized(ty);
        }
    }
}

impl Adts {
    /// The sized storage an unsizing borrow of a value of concrete type
    /// `ty` reaches ([`recorded_tail`]): `[u16; 3]` for `S<[u8; 1]>` with
    /// `tail: <T as A>::Out`.
    pub fn sized_tail(&self, types: &Types, ty: TyId) -> TyId {
        recorded_tail(types, self, ty)
    }
}

/// Whether `ty`'s tail path (tuples' last items, structs' tail
/// parameters) reaches a struct of `projected`, or a projection of a
/// declaration of `relaxed`. A structural walk that interns nothing.
fn path_reaches(
    types: &Types,
    projected: &FxMap<u32, ()>,
    ty: TyId,
    relaxed: &FxMap<u32, ()>,
) -> bool {
    let mut t = ty;
    for _ in 0..TAIL_DEPTH {
        match types.kind(t) {
            TyKind::Projection { def, .. } => return relaxed.contains_key(&def),
            TyKind::Tuple(list) => match types.list(list).last() {
                Some(&last) => t = last,
                None => return false,
            },
            TyKind::Adt { def, targs, .. } => {
                if projected.contains_key(&def) {
                    return true;
                }
                match types
                    .tail_param(def)
                    .and_then(|at| types.list(targs).get(at as usize))
                {
                    Some(&inner) => t = inner,
                    None => return false,
                }
            }
            _ => return false,
        }
    }
    false
}

impl super::Typed {
    /// Whether `ty`'s completed storage tail is definitely unsized, its
    /// closed projections normalized by the indexed impls (a monomorphic
    /// use's concrete selection).
    pub fn tail_unsized(&mut self, ty: TyId) -> bool {
        let mut t = ty;
        for _ in 0..TAIL_DEPTH {
            t = match tail_step(&mut self.types, &self.adts, t) {
                Step::Done(tail) => return tail.is_unsized(),
                Step::Next(next) => next,
                Step::Normalize(last) => {
                    let normal = self.normalize(last);
                    if normal == last
                        && let Some(tail) = rigid_tail(&self.types, &self.adts, last)
                    {
                        return tail.is_unsized();
                    }
                    normal
                }
            };
        }
        false
    }

    /// Whether impl `self_def`'s arguments `args` (in parameter order)
    /// give each of its sized type parameters a type whose tail is not
    /// unsized.
    pub fn sized_args_hold(&mut self, self_def: u32, args: &[TyId]) -> bool {
        let params: Vec<(u32, bool)> = self
            .params_of(self_def)
            .iter()
            .map(|p| (p.def, p.is_const()))
            .collect();
        for ((pdef, is_const), &arg) in params.into_iter().zip(args) {
            if is_const || arg == crate::names::NONE || !sized_param(&self.types, &self.adts, pdef)
            {
                continue;
            }
            // A closed type whose sized bit is clear is unsized (`str`,
            // `S<[u8]>`) whatever records this table sees.
            let types = &self.types;
            if !types.has_params(arg) && !types.is_sized(arg) || self.tail_unsized(arg) {
                return false;
            }
        }
        true
    }
}

impl Cx<'_> {
    /// `ty`'s completed storage tail ([`Tail`]).
    pub(super) fn storage_tail(&mut self, ty: TyId) -> Tail {
        self.tail_walk(ty, true)
    }

    /// Whether `ty`'s completed storage tail is definitely unsized.
    pub(super) fn tail_unsized(&mut self, ty: TyId) -> bool {
        self.tail_may_unsize(ty) && self.storage_tail(ty).is_unsized()
    }

    /// Whether impl `self_def`'s arguments `args` (in parameter order)
    /// give each of its sized type parameters a type whose completed
    /// storage tail is not unsized ([`super::Typed::sized_args_hold`]
    /// during typing).
    pub(super) fn sized_args_hold(&mut self, self_def: u32, args: &[TyId]) -> bool {
        let params: Vec<(u32, bool)> = self
            .params_of(self_def)
            .iter()
            .map(|p| (p.def, p.is_const()))
            .collect();
        for ((pdef, is_const), &arg) in params.into_iter().zip(args) {
            if !is_const
                && arg != crate::names::NONE
                && sized_param(&self.out.types, &self.out.records, pdef)
                && self.tail_unsized(arg)
            {
                return false;
            }
        }
        true
    }

    /// Whether `ty`'s completed storage tail is definitely unsized, read
    /// whatever its sized bit shows: a selection among several impls asks
    /// before every struct's fields complete. In an early body, the
    /// structs along the tail whose fields are still pending are
    /// elaborated first, as a body's field read readies them
    /// ([`Cx::ready_fields`]); one that fails to elaborate stays pending
    /// (its checked elaboration reports the error) and reads as sized.
    pub(super) fn tail_unsized_ready(&mut self, ty: TyId) -> bool {
        if self.anon.depth > 0 && !self.pending_fields.is_empty() {
            self.ready_tail_fields(ty);
        }
        self.storage_tail(ty).is_unsized()
    }

    /// Elaborates the pending fields of the structs along `ty`'s tail.
    fn ready_tail_fields(&mut self, ty: TyId) {
        let mut t = ty;
        for _ in 0..TAIL_DEPTH {
            if let TyKind::Adt { def, .. } = self.out.types.kind(t)
                && self.pending_fields.contains_key(&def)
                && self.elaborate_fields(def).is_err()
            {
                return;
            }
            t = match tail_step(&mut self.out.types, &self.out.records, t) {
                Step::Done(_) => return,
                Step::Next(next) => next,
                Step::Normalize(last) => {
                    let signature = std::mem::replace(&mut self.ready.signature, true);
                    let normal = self.normalize_in(last, None);
                    self.ready.signature = signature;
                    normal
                }
            };
        }
    }

    /// Whether some sized bit may hide an unsized tail: a struct's last
    /// field reaches a relaxed projection, or some associated type is
    /// declared relaxed.
    pub(super) fn has_projected_tails(&self) -> bool {
        let tails = &self.out.decoding.tails;
        !tails.relaxed.is_empty() || !tails.projected.is_empty()
    }

    /// Whether `ty` may have an unsized tail its sized bit does not show:
    /// it is unsized, or its tail path reaches a struct whose last field
    /// is projected or a relaxed projection.
    pub(super) fn tail_may_unsize(&self, ty: TyId) -> bool {
        let (types, tails) = (&self.out.types, &self.out.decoding.tails);
        !types.is_sized(ty)
            || self.has_projected_tails()
                && path_reaches(types, &tails.projected, ty, &tails.relaxed)
    }

    /// Settles what the structs' last fields decide, once those of every
    /// reached struct are complete: which structs are unsized
    /// ([`Self::settle_unsized`]), the instances' sized bits, and which
    /// structs reach a projection ([`Self::settle_projected`]). While the
    /// crate is typed its own structs' fields are elaborated in turn, so
    /// all are settled again; afterwards only the imported ones that a
    /// demand filled ([`SettledTails::filled`]).
    pub(super) fn settle_tails(&mut self) {
        let mut tails = std::mem::take(&mut self.out.decoding.tails);
        let mut structs = std::mem::take(&mut tails.filled);
        if !tails.closed {
            tails.closed = self.out.decoding.late;
            tails.traits = 0;
            tails.named_by.clear();
            tails.passed_by.clear();
            tails.ends_at.clear();
            structs.clear();
            structs.extend(self.out.records.of_def.keys());
        }
        self.settle_unsized(&mut tails, &mut structs);
        self.out.types.refresh_sizes();
        self.settle_projected(&mut tails, &structs);
        self.out.decoding.tails = tails;
    }

    /// Normalizes the projection fields of the records from field `from`
    /// on ([`super::Typed::normalize_fields`]) and marks unsized each
    /// struct whose last field then has an unsized tail: `struct S(u8,
    /// <[u8] as K>::Out)` with `Out = [u16]`, and `struct R(u8, S)`. One
    /// whose tail its arguments decide keeps its bit; its instances have
    /// their own.
    pub(super) fn normalize_records(&mut self, from: usize) {
        self.with_records(|out| out.normalize_fields(from));
        // Marking one changes no other's tail, so any order does.
        let projected: Vec<u32> = (self.out.decoding.tails.projected.keys())
            .copied()
            .collect();
        for def in projected {
            let ty = self.out.def_ty[def as usize];
            if let Some(last) = self.last_field(def)
                && self.out.types.is_sized(ty)
                && self.with_records(|out| out.tail_unsized(last))
            {
                self.out.types.mark_unsized(ty, LastField::Fixed(last));
            }
        }
        self.out.types.refresh_sizes();
    }

    /// The type of struct `def`'s last field, once it has one.
    fn last_field(&self, def: u32) -> Option<TyId> {
        let records = &self.out.records;
        let a = records.adts[records.of_def[&def] as usize];
        if a.is_enum || a.count == 0 {
            return None;
        }
        records.variant_fields(a.first).last().map(|f| f.ty)
    }

    /// Marks unsized the structs whose last field reaches an aggregate
    /// that a later declaration made unsized (its fields' elaboration saw
    /// it sized): `struct V<T: ?Sized>(u16, X<T>)`, `struct S { x: U }`,
    /// `struct S { x: W<[u8]> }` or `struct S { x: (u8, U) }` before `X`,
    /// `U` or `W` (a nominal type does not stay sized because its identity
    /// was reserved before its fields completed). A worklist from each
    /// unsized one of `structs` to the structs whose last field names it;
    /// each recheck walks that field's tail ([`last_unsized`]), so the
    /// work is linear in the definitions and their last fields' types.
    /// Adds to `structs` those whose path an unsized one lengthens.
    fn settle_unsized(&mut self, tails: &mut SettledTails, structs: &mut Vec<u32>) {
        let mut work = Vec::new();
        let mut named = Vec::new();
        for &def in structs.iter() {
            if !self.out.types.is_sized(self.out.def_ty[def as usize]) {
                work.push(def);
                continue;
            }
            let Some(last) = self.last_field(def) else {
                continue;
            };
            named.clear();
            aggregates_named(&self.out.types, last, &mut named);
            named.sort_unstable();
            named.dedup();
            for &inner in named.iter().filter(|&&inner| inner != def) {
                tails.named_by.entry(inner).or_default().push(def);
            }
        }
        while let Some(inner) = work.pop() {
            structs.extend(tails.passed_by.get(&inner).into_iter().flatten());
            for outer in tails.named_by.remove(&inner).unwrap_or_default() {
                let ty = self.out.def_ty[outer as usize];
                let Some(last) = self.last_field(outer) else {
                    continue;
                };
                let types = &self.out.types;
                if types.is_sized(ty) && last_unsized(types, &self.out.records, last) {
                    let tail = tail_of(types, last);
                    self.out.types.mark_unsized(ty, tail);
                    work.push(outer);
                }
            }
        }
    }

    /// Records those of `structs` whose last field reaches a projection
    /// along its tail ([`SettledTails::projected`]): a struct is projected
    /// when its tail path ([`path_reaches`]) ends at a relaxed projection
    /// or passes a projected struct. Each struct's path is walked once,
    /// recording the structs it passes; the projected set then grows along
    /// those edges reversed (a worklist), so a chain of n such structs
    /// costs O(n), not a pass per link.
    fn settle_projected(&self, tails: &mut SettledTails, structs: &[u32]) {
        let mut work: Vec<u32> = Vec::new();
        self.settle_relaxed_assocs(tails, &mut work);
        let types = &self.out.types;
        for &def in structs {
            let Some(mut t) = self.last_field(def) else {
                continue;
            };
            for _ in 0..TAIL_DEPTH {
                let next = match types.kind(t) {
                    TyKind::Projection { def: assoc, .. } => {
                        match relaxed_assoc(&self.out.records, assoc) {
                            true => work.push(def),
                            false => tails.ends_at.entry(assoc).or_default().push(def),
                        }
                        None
                    }
                    TyKind::Tuple(list) => types.list(list).last().copied(),
                    TyKind::Adt {
                        def: inner, targs, ..
                    } => {
                        tails.passed_by.entry(inner).or_default().push(def);
                        if tails.projected.contains_key(&inner) {
                            work.push(def);
                        }
                        types
                            .tail_param(inner)
                            .and_then(|at| types.list(targs).get(at as usize).copied())
                    }
                    _ => None,
                };
                match next {
                    Some(next) => t = next,
                    None => break,
                }
            }
        }
        while let Some(def) = work.pop() {
            if tails.projected.insert(def, ()).is_none()
                && let Some(users) = tails.passed_by.get(&def)
            {
                work.extend_from_slice(users);
            }
        }
    }

    /// Records the associated type declarations whose projections may be
    /// unsized ([`SettledTails::relaxed`]): relaxed by their own bounds, in
    /// a trait without where-clauses (`where Self::Out: Copy` bounds the
    /// declaration too, but is recorded only when the trait is checked,
    /// after the declaration size checks; such a declaration keeps the
    /// sized bit). One pass over the declarations not yet recorded; pushes
    /// to `work` the structs whose path ends at one of them.
    fn settle_relaxed_assocs(&self, tails: &mut SettledTails, work: &mut Vec<u32>) {
        let decls = &self.out.traits.decls;
        for decl in &decls[tails.traits..] {
            for &def in &decl.assoc {
                if !relaxed_assoc(&self.out.records, def) {
                    continue;
                }
                // A stated library trait's (`Index::Output`) has none.
                let stated = self.k.defs[decl.def as usize].file == crate::names::NONE;
                if stated || self.item_of(decl.def).2.where_clause == crate::syntax::ListId::EMPTY {
                    tails.relaxed.insert(def, ());
                    work.extend(tails.ends_at.get(&def).into_iter().flatten());
                }
            }
        }
        tails.traits = decls.len();
    }

    /// [`Self::storage_tail`]; `memo` keeps the instances' completed last
    /// fields (off inside a scratch window a rollback discards).
    fn tail_walk(&mut self, ty: TyId, memo: bool) -> Tail {
        if memo && self.tail_memo.rollbacks != self.out.types.rollbacks() {
            self.tail_memo.rollbacks = self.out.types.rollbacks();
            self.tail_memo.of.clear();
        }
        let mut t = ty;
        for _ in 0..TAIL_DEPTH {
            if memo && let Some(&known) = self.tail_memo.of.get(&t) {
                t = known;
                continue;
            }
            let next = match tail_step(&mut self.out.types, &self.out.records, t) {
                Step::Done(tail) => return tail,
                Step::Next(next) => next,
                // Before the impls are indexed, the impls its projections
                // may select are readied as a signature's are.
                Step::Normalize(last) => {
                    let signature = std::mem::replace(&mut self.ready.signature, true);
                    let normal = self.normalize_in(last, None);
                    self.ready.signature = signature;
                    if normal == last
                        && let Some(tail) = rigid_tail(&self.out.types, &self.out.records, last)
                    {
                        return tail;
                    }
                    normal
                }
            };
            let instance = matches!(self.out.types.kind(t), TyKind::Adt { .. });
            if memo && instance && self.tail_memo.rollbacks == self.out.types.rollbacks() {
                self.tail_memo.of.insert(t, next);
            }
            t = next;
        }
        Tail::Open(t)
    }

    /// Whether one of impls `impls`' type parameters that must be sized
    /// (implicitly, or by a `Sized`, Copy or Clone bound) is bound by
    /// their headers' unification `subst` to a type whose completed
    /// storage tail is unsized: rustc's intercrate negative reasoning on
    /// the built-in `Sized` (`tail-overlap`). An argument whose tail
    /// stays open (a parameter, a projection over one) decides nothing.
    /// Gives the position in `impls` of the parameter's impl and the
    /// argument (the other impl's header type, whose premises
    /// [`Cx::tail_premises`] reads). Scratch types are the caller's to
    /// roll back.
    pub(super) fn sized_disjoint(
        &mut self,
        impls: [u32; 2],
        subst: &FxMap<u32, TyId>,
    ) -> Option<(usize, TyId)> {
        for (at, owner) in impls.into_iter().enumerate() {
            let params: Vec<u32> = self
                .params_of(owner)
                .iter()
                .filter(|p| !p.is_const())
                .map(|p| p.def)
                .collect();
            for pdef in params {
                let Some(&bound) = subst.get(&pdef) else {
                    continue;
                };
                if !sized_param(&self.out.types, &self.out.records, pdef) {
                    continue;
                }
                let arg = self.resolve_deep(bound, subst, 0);
                if self.tail_may_unsize(arg) && self.tail_walk(arg, false).is_unsized() {
                    return Some((at, arg));
                }
            }
        }
        None
    }

    /// `t` with the parameters `subst` binds replaced throughout.
    pub(super) fn resolve_deep(&mut self, t: TyId, subst: &FxMap<u32, TyId>, depth: u32) -> TyId {
        let t = self.resolve_param(t, subst);
        if depth > TAIL_DEPTH || !self.out.types.has_params(t) {
            return t;
        }
        let list = |cx: &mut Self, list: List| -> List {
            let items: Vec<TyId> = cx.out.types.list(list).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|x| cx.resolve_deep(x, subst, depth + 1))
                .collect();
            cx.out.types.intern_list(&items)
        };
        let kind = match self.out.types.kind(t) {
            TyKind::Adt { def, args, targs } => TyKind::Adt {
                def,
                args,
                targs: list(self, targs),
            },
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } => TyKind::Projection {
                def,
                owner,
                args,
                targs: list(self, targs),
            },
            TyKind::Tuple(items) => TyKind::Tuple(list(self, items)),
            TyKind::Slice(elem) => TyKind::Slice(self.resolve_deep(elem, subst, depth + 1)),
            TyKind::Pattern { base, pat } => TyKind::Pattern {
                base: self.resolve_deep(base, subst, depth + 1),
                pat,
            },
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => TyKind::Array {
                elem: self.resolve_deep(elem, subst, depth + 1),
                len_lo,
                len_hi,
            },
            TyKind::ArrayN { elem, len } => {
                let elem = self.resolve_deep(elem, subst, depth + 1);
                let len = self.resolve_deep(len, subst, depth + 1);
                return self.out.types.array_of(elem, len);
            }
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => TyKind::Reference {
                mutable,
                region,
                referent: self.resolve_deep(referent, subst, depth + 1),
            },
            TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
                mutable,
                pointee: self.resolve_deep(pointee, subst, depth + 1),
            },
            _ => return t,
        };
        self.out.types.intern(kind)
    }
}

impl Body<'_, '_> {
    /// Whether `t` is sized, as far as its open parts tell: an aggregate or
    /// tuple is as its last field is, and a parameter as the body's clauses
    /// say (`where Self: Default`).
    pub(super) fn sized_outcome(&mut self, mut t: T) -> Outcome {
        loop {
            t = self.inf.shallow(t);
            if let Some(c) = t.as_canon() {
                let sized = match self.cx.out.types.is_sized(c) {
                    true => self.cx.tail_sized_here(c),
                    false => self.sized_by_clause(c),
                };
                return if sized {
                    Outcome::Proved
                } else {
                    Outcome::Failed
                };
            }
            let types = &self.cx.out.types;
            let (children, at) = match self.inf.view(t, types) {
                View::Var(var) if self.inf.var_kind(var) == VarKind::General => {
                    return Outcome::Ambiguous;
                }
                View::Slice(_) => return Outcome::Failed,
                View::Tuple(items) => (items, self.inf.child_count(items, types).checked_sub(1)),
                View::Adt(def, items) => (items, types.tail_param(def).map(|at| at as usize)),
                _ => return Outcome::Proved,
            };
            match at {
                Some(at) => t = self.inf.child(children, types, at),
                None => return Outcome::Proved,
            }
        }
    }
}
