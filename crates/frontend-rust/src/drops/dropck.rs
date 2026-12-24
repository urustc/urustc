//! Destruction region requirements (rustc's `dropck_outlives`).
//!
//! Destroying a value requires only some of its type's regions to be
//! live. A nominal type's requirement is its declaration's ([`Need`]),
//! by its own generic parameters: a custom destructor requires every
//! region argument and everything a type argument holds, except at the
//! impl's `#[may_dangle]` parameters (rustc's `destructor_constraints`:
//! `Vec<&'a T>`'s destruction leaves `'a` free); every field then
//! requires what destroying it does, as rustc's `PhantomData<T>` stands
//! for a `T` it owns. References, pointers, functions and scalars
//! require nothing, nor does a type that needs no drop. A declaration is
//! computed when a value of it is first destroyed, with those its fields
//! hold, to a fixpoint for recursive ones: most aggregates of a crate are
//! its libraries', which no body here destroys.
//!
//! What a value's own type decides stays with the value: a closure's
//! captures, and the regions of a trait object, a projection or an
//! opaque result, whose destructor the type hides (rustc's
//! `constraints.outlives`). A generated body holds across its
//! suspensions values only its body types, so when any is destroyed with
//! it every capture is required, as rustc's witness rule does.

use super::Plan;
use crate::bodies::{Bodies, Place, StmtKind, Term};
use crate::names::{Crate, FxMap, NONE};
use crate::regions::rty::{self, RTy, RTypes};
use crate::types::Typed;
use crate::types::ty::{Region, TyId, TyKind, Types};
use std::cell::OnceCell;

/// What destroying a value of a nominal type requires, by its
/// declaration's parameters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Need {
    /// The region parameters that must be live, ascending.
    regions: Vec<u32>,
    /// The type parameters whose values are destroyed, ascending.
    owned: Vec<u32>,
    /// The type parameters everything in which must be live, ascending.
    live: Vec<u32>,
    /// Whether a field destroys a projection (`T::Item`): the value's
    /// own field types decide.
    fields: bool,
}

/// Adds `at` to ascending set `set`.
fn insert(set: &mut Vec<u32>, at: u32) {
    if let Err(i) = set.binary_search(&at) {
        set.insert(i, at);
    }
}

#[derive(Default)]
pub struct Dropck {
    /// Each aggregate record's requirement, once asked.
    needs: Vec<OnceCell<Box<Need>>>,
    /// The `PhantomData` and `Box` definitions, or [`NONE`]: each owns
    /// its first argument.
    owners: [u32; 2],
    /// The generated bodies a value of whose own is destroyed with them
    /// at a suspension ([`Plan::note_interior`]).
    interior: FxMap<u32, ()>,
}

/// One requirement of a destruction.
#[derive(Clone, Copy, Debug)]
pub enum Required {
    Region(Region),
    /// The inferred regions of a closure's signature
    /// ([`crate::regions::facts::BodyFacts::closure_sigs`]).
    Signature(u32),
}

impl Dropck {
    pub fn new(k: &Crate, typed: &Typed) -> Dropck {
        let lang = |name| k.lang_struct(name).unwrap_or(NONE);
        let mut out = Dropck {
            needs: Vec::new(),
            owners: [lang("phantom_data"), lang("owned_box")],
            interior: FxMap::default(),
        };
        out.extend(typed);
        out
    }

    /// How many aggregate records are known.
    pub fn len(&self) -> usize {
        self.needs.len()
    }

    /// Makes room for the aggregates declared since: those of an imported
    /// body decoded when an instance demanded it
    /// ([`crate::monomorphization`]).
    pub fn extend(&mut self, typed: &Typed) {
        self.needs.resize_with(typed.adts.adts.len(), OnceCell::new);
    }

    /// What destroying a value of aggregate `adt` requires.
    fn need(&self, typed: &Typed, adt: u32) -> &Need {
        let cell = &self.needs[adt as usize];
        if cell.get().is_none() {
            self.decide(typed, adt);
        }
        cell.get().expect("a decided aggregate")
    }

    /// Decides the requirement of `root` and of the undecided aggregates it
    /// holds, which hold earlier ones or each other.
    #[cold]
    fn decide(&self, typed: &Typed, root: u32) {
        let order = self.declaration_order(typed, root);
        let mut known: FxMap<u32, Box<Need>> = FxMap::default();
        loop {
            let mut changed = false;
            for &adt in &order {
                let need = self.declared(typed, adt, &known);
                if known.get(&adt).is_none_or(|old| **old != need) {
                    // A first answer is news only to a record that holds
                    // one met later, itself included.
                    changed |= known.contains_key(&adt) || need != Need::default();
                    known.insert(adt, Box::new(need));
                }
            }
            if !changed {
                break;
            }
        }
        for (adt, need) in known {
            let new = self.needs[adt as usize].set(need).is_ok();
            debug_assert!(new, "an aggregate is decided once");
        }
    }

    /// Declaration `adt`'s requirement from those decided or `known` so far
    /// of its fields'.
    fn declared(&self, typed: &Typed, adt: u32, known: &FxMap<u32, Box<Need>>) -> Need {
        let (adts, types) = (&typed.adts, &typed.types);
        let a = adts.adts[adt as usize];
        let mut need = Need::default();
        let TyKind::Adt { def, .. } = types.kind(a.ty) else {
            return need;
        };
        if a.drop != NONE {
            need.regions
                .extend(0..typed.generics_of(def).0.len() as u32);
            let blind = adts.blind.get(&adt);
            let count = typed.params_of(def).len() as u32;
            (need.live).extend((0..count).filter(|i| !blind.is_some_and(|b| b.contains(i))));
        }
        if self.owners.contains(&def) {
            insert(&mut need.owned, 0);
        }
        // A union's fields and `ManuallyDrop`'s value are never
        // destroyed.
        if a.is_union || def == adts.manually_drop {
            return need;
        }
        let mut stack: Vec<TyId> = (a.first..a.first + a.count)
            .flat_map(|v| adts.variant_fields(v).iter().map(|f| f.ty))
            .collect();
        while let Some(ty) = stack.pop() {
            match types.kind(ty) {
                TyKind::Tuple(items) => stack.extend_from_slice(types.list(items)),
                TyKind::Array {
                    len_lo: 0,
                    len_hi: 0,
                    ..
                } => {}
                TyKind::Array { elem, .. }
                | TyKind::ArrayN { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pattern { base: elem, .. } => stack.push(elem),
                TyKind::Param { index, .. } => insert(&mut need.owned, index),
                TyKind::Projection { .. } => need.fields = true,
                TyKind::Dynamic { .. } | TyKind::Opaque { .. } | TyKind::Closure { .. } => {
                    mentions(types, ty, &mut need);
                }
                TyKind::Adt { def, args, targs } => {
                    let Some(&inner) = adts.of_def.get(&def) else {
                        continue;
                    };
                    let decided = self.needs[inner as usize].get();
                    let Some(inner) = decided.or_else(|| known.get(&inner)) else {
                        continue;
                    };
                    let (args, targs) = (types.list(args), types.list(targs));
                    for &at in &inner.regions {
                        let region = args.get(at as usize).map(|&raw| Region::from_raw(raw));
                        if let Some((0, index)) = region.and_then(Region::as_bound) {
                            insert(&mut need.regions, index);
                        }
                    }
                    for &at in &inner.live {
                        if let Some(&t) = targs.get(at as usize) {
                            mentions(types, t, &mut need);
                        }
                    }
                    stack.extend(inner.owned.iter().filter_map(|&at| targs.get(at as usize)));
                    need.fields |= inner.fields;
                }
                _ => {}
            }
        }
        need
    }

    /// `root` and the undecided aggregates it holds by value, each after
    /// those its fields hold (a recursive one's in the order met).
    fn declaration_order(&self, typed: &Typed, root: u32) -> Vec<u32> {
        let (adts, types) = (&typed.adts, &typed.types);
        let mut order = Vec::new();
        let mut seen: FxMap<u32, ()> = FxMap::default();
        let mut stack = vec![(root, false)];
        while let Some((adt, done)) = stack.pop() {
            if done {
                order.push(adt);
                continue;
            }
            if seen.insert(adt, ()).is_some() {
                continue;
            }
            stack.push((adt, true));
            let a = adts.adts[adt as usize];
            let mut held: Vec<TyId> = (a.first..a.first + a.count)
                .flat_map(|v| adts.variant_fields(v).iter().map(|f| f.ty))
                .collect();
            while let Some(ty) = held.pop() {
                if let TyKind::Adt { def, .. } = types.kind(ty)
                    && let Some(&inner) = adts.of_def.get(&def)
                    && self.needs[inner as usize].get().is_none()
                    && !seen.contains_key(&inner)
                {
                    stack.push((inner, false));
                }
                held.extend_from_slice(&parts(types, ty));
            }
        }
        order
    }

    /// Calls `f` on each requirement of destroying a value of type
    /// checking type `pty`, whose region type is `ty`.
    pub fn required(
        &self,
        rt: &mut RTypes,
        typed: &Typed,
        (pty, ty): (TyId, RTy),
        f: &mut dyn FnMut(Required),
    ) {
        let types = &typed.types;
        let mut stack = vec![(pty, ty)];
        let mut opened: FxMap<RTy, ()> = FxMap::default();
        while let Some((pty, ty)) = stack.pop() {
            if ty == NONE || !may_drop(typed, pty) && !hides(types, rt, (pty, ty)) {
                continue;
            }
            let parts = parts(types, pty);
            let part = |at: usize| parts.get(at).copied().unwrap_or(NONE);
            match rt.kind(ty) {
                TyKind::Tuple(items) => {
                    let items = rt.list(items).iter().enumerate();
                    stack.extend(items.map(|(at, &item)| (part(at), item)));
                }
                TyKind::Array { elem, .. }
                | TyKind::ArrayN { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pattern { base: elem, .. } => stack.push((part(0), elem)),
                TyKind::Adt { def, args, targs } => {
                    let Some(&adt) = typed.adts.of_def.get(&def) else {
                        continue;
                    };
                    let need = self.need(typed, adt);
                    for &at in &need.regions {
                        if let Some(&raw) = rt.list(args).get(at as usize) {
                            f(Required::Region(Region::from_raw(raw)));
                        }
                    }
                    for &at in &need.live {
                        if let Some(&t) = rt.list(targs).get(at as usize) {
                            live(rt, t, f);
                        }
                    }
                    for &at in &need.owned {
                        if let Some(&t) = rt.list(targs).get(at as usize) {
                            stack.push((part(at as usize), t));
                        }
                    }
                    if need.fields && opened.insert(ty, ()).is_none() {
                        field_types(rt, typed, (pty, ty), &mut stack);
                    }
                }
                TyKind::Closure { id, args, .. } => {
                    let known = rt.environments.get(&id).copied();
                    match known.filter(|_| !self.interior.contains_key(&id)) {
                        Some((own, fields)) => {
                            let fields: Vec<RTy> = rt.list(fields).to_vec();
                            let at: FxMap<u32, u32> = match own == args {
                                true => FxMap::default(),
                                false => (rt.list(own).iter().copied())
                                    .zip(rt.list(args).iter().copied())
                                    .collect(),
                            };
                            for (i, field) in fields.into_iter().enumerate() {
                                self.required(rt, typed, (part(i), field), &mut |r| {
                                    f(match r {
                                        Required::Region(r) => {
                                            let raw = at.get(&r.raw()).copied();
                                            Required::Region(raw.map_or(r, Region::from_raw))
                                        }
                                        r => r,
                                    });
                                });
                            }
                        }
                        None => live(rt, ty, f),
                    }
                }
                // An opaque result's destructor may read all its type may
                // name, whatever type it hides (rustc's borrow check never
                // reveals it).
                TyKind::Opaque { .. } => live(rt, ty, f),
                // The concrete type, where type checking knows it, may
                // still hold nothing its destruction reads.
                TyKind::Dynamic { .. } | TyKind::Projection { .. }
                    if pty == NONE || self.may_require(typed, pty) =>
                {
                    live(rt, ty, f);
                }
                _ => {}
            }
        }
    }

    /// Whether destroying a value of type checking type `ty` may
    /// require a region (types of inferred bindings omit region
    /// arguments).
    pub fn may_require(&self, typed: &Typed, ty: TyId) -> bool {
        let types = &typed.types;
        if !may_drop(typed, ty) {
            return false;
        }
        // Its value's region type may still name opaque results.
        if typed.opaques.concealing.contains_key(&ty) {
            return true;
        }
        let mut stack = vec![ty];
        while let Some(ty) = stack.pop() {
            if !may_drop(typed, ty) && !types.has_projections(ty) {
                continue;
            }
            match types.kind(ty) {
                TyKind::Adt { def, targs, .. } => {
                    let Some(&adt) = typed.adts.of_def.get(&def) else {
                        continue;
                    };
                    let need = self.need(typed, adt);
                    let targs = types.list(targs);
                    let held = |at: &u32| targs.get(*at as usize).is_some_and(|&t| holds(typed, t));
                    if !need.regions.is_empty()
                        || need.live.iter().any(held)
                        || need.fields && holds(typed, ty)
                    {
                        return true;
                    }
                    stack.extend(need.owned.iter().filter_map(|&at| targs.get(at as usize)));
                }
                TyKind::Closure { id, .. } if types.generated(ty).is_some() => {
                    let inputs = match types.kind(types.closures[id as usize].sig) {
                        TyKind::Function { params, .. } => types.list(params),
                        _ => &[],
                    };
                    if holds(typed, ty) || inputs.iter().any(|&t| holds(typed, t)) {
                        return true;
                    }
                }
                TyKind::Dynamic { .. } | TyKind::Projection { .. } | TyKind::Opaque { .. } => {
                    return true;
                }
                _ => stack.extend_from_slice(&parts(types, ty)),
            }
        }
        false
    }
}

impl Plan {
    /// Records whether generated body `at` destroys a value of its own
    /// when it is destroyed suspended: not its captures, which are its
    /// environment's.
    pub(super) fn note_interior(&mut self, typed: &Typed, b: &Bodies, at: usize) {
        let body = &b.bodies[at];
        if body.closure == NONE
            || typed.types.closures[body.closure as usize]
                .generated
                .is_none()
        {
            return;
        }
        let [_, _, _, blocks, projections] = b.ranges(at);
        let first = blocks.start as u32;
        let mut stack: Vec<u32> = (b.blocks[blocks.clone()].iter())
            .filter_map(|block| match block.term {
                Term::Suspend { cancel, .. } => Some(cancel),
                _ => None,
            })
            .collect();
        let mut seen: FxMap<u32, ()> = FxMap::default();
        while let Some(block) = stack.pop() {
            if block == NONE || seen.insert(block, ()).is_some() {
                continue;
            }
            let block = b.blocks[(first + block) as usize];
            for stmt in block.first..block.end {
                let StmtKind::Drop { place, .. } = b.stmts[stmt as usize].kind else {
                    continue;
                };
                let mut root = place;
                while let Place::Projection(p) = root {
                    root = b.projections[projections.start + p as usize].base;
                }
                if root != Place::Local(0) && self.op(at, stmt).is_some() {
                    self.dropck.interior.insert(body.closure, ());
                    return;
                }
            }
            stack.extend(super::Planner::successors(block.term));
        }
    }
}

/// The types type checking type `ty` holds by value or names as an
/// argument: an aggregate's type arguments, a tuple's elements, an
/// array's, a closure's captures.
fn parts(types: &Types, ty: TyId) -> Vec<TyId> {
    if ty == NONE {
        return Vec::new();
    }
    match types.kind(ty) {
        TyKind::Tuple(list) | TyKind::Adt { targs: list, .. } => types.list(list).to_vec(),
        TyKind::Array { elem, .. }
        | TyKind::ArrayN { elem, .. }
        | TyKind::Slice(elem)
        | TyKind::Pattern { base: elem, .. } => vec![elem],
        TyKind::Closure { id, targs, .. } => types.closure_env(id, targs).unwrap_or(&[]).to_vec(),
        _ => Vec::new(),
    }
}

/// Whether a value of type checking type `ty` may need drop ([`NONE`]:
/// unknown).
fn may_drop(typed: &Typed, ty: TyId) -> bool {
    ty == NONE || typed.layouts.may_drop(ty)
}

/// Whether a value of type checking type `pty`, whose region type is
/// `ty`, holds an opaque result or a projection. Destroying a value that
/// needs drop requires such a part's regions even when the part itself
/// needs none (rustc: `(impl Copy + 'a, Guard<'b>)` requires `'a`, though
/// `impl Copy + 'a` alone is never destroyed).
fn hides(types: &Types, rt: &RTypes, (pty, ty): (TyId, RTy)) -> bool {
    rt.t.has_opaques(ty) || pty != NONE && types.has_projections(pty)
}

/// Adds every parameter declared type `ty` mentions to `need`.
fn mentions(types: &Types, ty: TyId, need: &mut Need) {
    let mut budget = 1u32 << 16;
    rty::visit_free(types, ty, 0, &mut budget, &mut |r| {
        if let Some((_, index)) = r.as_bound() {
            insert(&mut need.regions, index);
        }
    });
    let mut stack = vec![ty];
    while let Some(ty) = stack.pop() {
        match types.kind(ty) {
            TyKind::Param { index, .. } => insert(&mut need.live, index),
            TyKind::Reference { referent: t, .. } | TyKind::Pointer { pointee: t, .. } => {
                stack.push(t);
            }
            TyKind::Function { params, result, .. } => {
                stack.extend_from_slice(types.list(params));
                stack.push(result);
            }
            TyKind::FnItem { targs, .. }
            | TyKind::Dynamic { targs, .. }
            | TyKind::Projection { targs, .. }
            | TyKind::Opaque { targs, .. } => stack.extend_from_slice(types.list(targs)),
            _ => stack.extend(parts(types, ty)),
        }
    }
}

/// Calls `f` on what a live value of region type `ty` keeps live.
fn live(rt: &RTypes, ty: RTy, f: &mut dyn FnMut(Required)) {
    rt.visit_live(ty, 0, &mut |r, _| {
        if r.as_bound().is_none() {
            f(Required::Region(r));
        }
    });
    let mut closures = Vec::new();
    rt.live_closures(ty, &mut closures);
    closures
        .into_iter()
        .for_each(|id| f(Required::Signature(id)));
}

/// Whether type checking type `ty` names a region anywhere, or an
/// aggregate with lifetime parameters, whose arguments type checking
/// may omit.
fn holds(typed: &Typed, ty: TyId) -> bool {
    let types = &typed.types;
    let mut stack = vec![ty];
    while let Some(ty) = stack.pop() {
        match types.kind(ty) {
            TyKind::Adt { def, targs, .. } => {
                if !typed.generics_of(def).0.is_empty() {
                    return true;
                }
                stack.extend_from_slice(types.list(targs));
            }
            TyKind::Tuple(items) => stack.extend_from_slice(types.list(items)),
            TyKind::Closure { id, targs, .. } => {
                stack.extend_from_slice(types.closure_env(id, targs).unwrap_or(&[]));
            }
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => stack.push(elem),
            TyKind::Pointer { pointee, .. } => stack.push(pointee),
            TyKind::Reference { .. }
            | TyKind::Dynamic { .. }
            | TyKind::Projection { .. }
            | TyKind::Opaque { .. }
            | TyKind::FnItem { .. }
            | TyKind::Function { .. } => return true,
            _ => {}
        }
    }
    false
}

/// Pushes the fields of a value of nominal type `ty` (type checking's
/// `pty`, whose instance states its concrete field types) onto `out`.
fn field_types(rt: &mut RTypes, typed: &Typed, (pty, ty): (TyId, RTy), out: &mut Vec<(TyId, RTy)>) {
    let TyKind::Adt { def, args, targs } = rt.kind(ty) else {
        return;
    };
    let adts = &typed.adts;
    let Some(&adt) = adts.of_def.get(&def) else {
        return;
    };
    let instance = match pty {
        NONE => None,
        pty => adts.of_ty(&typed.types, pty),
    };
    let args: Vec<u32> = (rt.list(args).iter())
        .filter_map(|&raw| rty::rg(Region::from_raw(raw)))
        .collect();
    let a = adts.adts[adt as usize];
    for at in 0..a.count {
        let concrete: &[_] = match instance.map(|i| adts.adts[i as usize]) {
            Some(i) if at < i.count => adts.variant_fields(i.first + at),
            _ => &[],
        };
        for (i, field) in adts.variant_fields(a.first + at).iter().enumerate() {
            let known = concrete.get(i).map_or(NONE, |f| f.ty);
            if may_drop(typed, known) || typed.types.has_projections(known) {
                let template = rt.import(&typed.types, field.ty, &mut |r, _| r);
                out.push((known, rt.substitute_all(template, &args, targs)));
            }
        }
    }
}
