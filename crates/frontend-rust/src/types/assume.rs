//! Built-in trait assumptions and obligations of composite subjects: `where
//! (T, U): Copy`, `where &'a mut T: Copy`, `where [T]: Copy`.
//!
//! A function's where-clause bound on a composite subject that names its
//! parameters is an assumption inside the function and an obligation at
//! every call: the call's type arguments substituted into the subject
//! must implement the trait where the call is checked. A subject without
//! parameters must hold at the declaration (no trivial bounds).
//!
//! An assumption is keyed by its subject with regions erased and applies
//! to a type that equals the subject up to the function's equal regions
//! (mutually outliving lifetimes, rustc's region equality from implied
//! bounds): `(&'x u8, &'x u8, T): Copy` proves `(&'x u8, &'y u8, T)` only
//! when `'x: 'y` and `'y: 'x`.

use super::adt::{Adts, CLONE, CMP_TRAITS, COPY};
use super::elab::{Lower, OUTPUT_LIFETIME};
use super::envbounds::Given;
use super::generics::SIZED_BOUND;
use super::ty::{self, Region, Subst, TyId, TyKind, Types};
use super::{Cx, Predicate, Subject, TResult, TypeError};
use crate::names::{DefKind, NONE, Ns};
use crate::short::Short;
use crate::syntax::{Item, Kind, NodeId};

pub(super) const ARGUMENT_COPY: &str = "generic argument must implement Copy";
pub(super) const ARGUMENT_CLONE: &str = "generic argument must implement Clone";
pub(super) const ARGUMENT_SIZED: &str = "generic type argument must be sized";
pub(super) const TRIVIAL: &str = "non-generic bound is not satisfied at declaration";
pub(super) const DEFAULT_BOUND: &str = "non-generic bound is not satisfied by a parameter default";
const NOMINAL_COPY: &str = "nominal type argument must implement Copy";
const NOMINAL_CLONE: &str = "nominal type argument must implement Clone";
pub(super) const NOMINAL_SIZED: &str = "nominal type argument must be sized";
const ANONYMOUS: &str = "bound references require explicit named lifetimes";

/// A written `Sized` bound's failure (`where Self: Sized` on an object's
/// member, `X: ?Sized + Sized`): the reference reports these apart from
/// a parameter's implicit bound.
fn written_sized(message: &'static str) -> &'static str {
    match message == ARGUMENT_SIZED {
        true => super::objcoerce::UNSIZED_SOURCE,
        false => message,
    }
}

/// A predicate bound's elided lifetime as rustc's E0637 (`&` without an
/// explicit lifetime name in a bound), not an output elision failure.
pub(super) fn anonymous_bound(error: super::TypeError) -> super::TypeError {
    match error.message == OUTPUT_LIFETIME {
        true => super::TypeError {
            message: ANONYMOUS,
            ..error
        },
        false => error,
    }
}
const ILL_FORMED: &str = "bound subject must be well-formed";

/// The non-aggregate types a `no_core` crate's `Copy` impls cover
/// ([`Adts::source_copy`]): its primitives, shared references and raw
/// pointers (`*const`, `*mut`).
#[derive(Default)]
pub struct SourceCopy {
    /// The crate's `copy` language trait.
    pub copy: u32,
    pub prims: Vec<TyId>,
    pub shared: bool,
    pub pointers: [bool; 2],
}

/// One assumed built-in trait of a composite subject.
#[derive(Clone, Debug)]
pub struct Assumption {
    pub subject: TyId,
    /// [`COPY`], [`CLONE`] and/or [`SIZED_BOUND`].
    pub flag: u8,
    /// Each region of an equality class to its representative.
    pub reps: Vec<(Region, Region)>,
    /// Whether its subject is a quantified where-clause's, lowered under
    /// the binder (`bound(0, _)` its own regions).
    pub quantified: bool,
    /// The trait or impl member whose own where-clause it is, else
    /// [`NONE`]: the clause may name the owner's parameters, which its
    /// siblings share without assuming it ([`Adts::member`]).
    pub member: u32,
}

impl Adts {
    /// Whether `ty` implements the built-in traits `flag` ([`COPY`],
    /// [`CLONE`], the comparison traits) under the declared bounds and
    /// assumptions.
    pub fn implements(&self, types: &Types, ty: TyId, flag: u8) -> bool {
        self.implements_with(types, ty, flag, false, &[])
    }

    /// [`Adts::implements`] for a type whose regions were erased: an
    /// assumption applies whatever its regions (the declaration proofs,
    /// which regions never decide).
    pub fn implements_erased(&self, types: &Types, ty: TyId, flag: u8) -> bool {
        self.implements_with(types, ty, flag, true, &[])
    }

    /// [`Adts::implements`] of a type over a body's universal aliases
    /// (alias `k` stands for its lifetime parameter `k`, the semantic
    /// view's goals): a composite assumption meets it under them.
    pub fn implements_aliased(
        &self,
        types: &Types,
        ty: TyId,
        flag: u8,
        aliases: &[Region],
    ) -> bool {
        self.implements_with(types, ty, flag, false, aliases)
    }

    fn implements_with(
        &self,
        types: &Types,
        ty: TyId,
        flag: u8,
        erased: bool,
        aliases: &[Region],
    ) -> bool {
        // The comparison traits have their own structural rule
        // ([`super::cmptraits`]): an impl's or member's `T: Ord` holds
        // only for an argument that implements it.
        let cmp = flag & CMP_TRAITS;
        if cmp != 0 {
            if !self.implements_cmp_with(types, ty, cmp, erased, aliases) {
                return false;
            }
            if flag & !CMP_TRAITS == 0 {
                return true;
            }
        }
        let flag = flag & !CMP_TRAITS;
        // A Copy bound (written `T: Copy`, recorded with its Clone
        // supertrait) needs Copy: a Clone-only type never meets it
        // (`impl-selection-conditions-disambiguate`).
        let flag = if flag & COPY != 0 {
            flag & !CLONE
        } else {
            flag
        };
        let mut stack = vec![ty];
        while let Some(ty) = stack.pop() {
            if self.assumed(types, ty, flag, aliases)
                || erased && self.assumed_erased(types, ty, flag)
            {
                continue;
            }
            match types.kind(ty) {
                TyKind::Never
                | TyKind::Pointer { .. }
                | TyKind::Function { .. }
                | TyKind::FnItem { .. }
                | TyKind::ConstParam { .. }
                | TyKind::ConstValue { .. } => {}
                TyKind::Prim(_) => {
                    if ty == ty::STR {
                        return false;
                    }
                }
                TyKind::Reference { mutable, .. } => {
                    if mutable {
                        return false;
                    }
                }
                TyKind::Slice(_) | TyKind::Dynamic { .. } | TyKind::Foreign { .. } => return false,
                // A pattern type is Copy when its base is.
                TyKind::Array { elem, .. }
                | TyKind::ArrayN { elem, .. }
                | TyKind::Pattern { base: elem, .. } => stack.push(elem),
                TyKind::Tuple(list) => stack.extend_from_slice(types.list(list)),
                // A derive requires its type arguments to implement it.
                TyKind::Adt { def, targs, .. } => {
                    let derives = self
                        .of_def
                        .get(&def)
                        .map_or(0, |&a| self.adts[a as usize].derives);
                    if derives & flag == 0 {
                        return false;
                    }
                    if flag & COPY != 0 && self.denies_copy(ty) {
                        return false;
                    }
                    // An aggregate whose impls a mask cannot state streams
                    // matching templates without nested allocations.
                    if let Some(&adt) = self.of_def.get(&def)
                        && self.builtin_templates.contains_key(&adt)
                    {
                        match self.any_template_holds(types, adt, ty, flag, false, |t, need| {
                            self.implements_with(types, t, need, erased, aliases)
                        }) {
                            true => continue,
                            false => return false,
                        }
                    }
                    let owed = types
                        .list(targs)
                        .iter()
                        .enumerate()
                        .filter(|&(at, _)| self.owed_args(def, at));
                    stack.extend(owed.map(|(_, &t)| t));
                }
                // A rigid projection has its declaration's result bounds.
                TyKind::Projection { def, .. } => {
                    if self.projection_bits(def) & flag != flag {
                        return false;
                    }
                }
                // A closure is Copy or Clone when its environment's fields
                // are and it holds no mutable borrow; a closure whose
                // shape is not stated yet is neither.
                TyKind::Closure { id, targs, .. } => match types.closure_env(id, targs) {
                    Some(fields) if types.closures[id as usize].copies() => {
                        stack.extend_from_slice(fields)
                    }
                    _ => return false,
                },
                // So does an opaque type's.
                TyKind::Opaque { id, .. } => {
                    if self.opaque_bits.get(id as usize).copied().unwrap_or(0) & flag != flag {
                        return false;
                    }
                }
                TyKind::Param { def, .. } => {
                    if self.param_bound(def) & flag == 0 {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// Whether `ty` implements a `no_core` crate's actual `Copy`
    /// (rustc's E0204 field rule): a primitive, a shared reference or a
    /// raw pointer only through a source impl `covered` lists; arrays,
    /// tuples, function pointers and items, `!` and closures by rustc's
    /// builtin rules; an aggregate through its impl bits and their
    /// arguments ([`implements`](Adts::implements)'s rule); a parameter
    /// through its bounds and assumptions.
    pub fn source_copy(&self, types: &Types, ty: TyId, covered: &SourceCopy) -> bool {
        let mut stack = vec![ty];
        while let Some(ty) = stack.pop() {
            if self.assumed(types, ty, COPY, &[]) {
                continue;
            }
            match types.kind(ty) {
                TyKind::Prim(_) => {
                    if !covered.prims.contains(&ty) {
                        return false;
                    }
                }
                TyKind::Reference { mutable, .. } => {
                    if mutable || !covered.shared {
                        return false;
                    }
                }
                TyKind::Pointer { mutable, .. } => {
                    if !covered.pointers[usize::from(mutable)] {
                        return false;
                    }
                }
                TyKind::Never
                | TyKind::Function { .. }
                | TyKind::FnItem { .. }
                | TyKind::ConstParam { .. }
                | TyKind::ConstValue { .. } => {}
                TyKind::Slice(_) | TyKind::Dynamic { .. } | TyKind::Foreign { .. } => return false,
                TyKind::Array { elem, .. }
                | TyKind::ArrayN { elem, .. }
                | TyKind::Pattern { base: elem, .. } => stack.push(elem),
                TyKind::Tuple(list) => stack.extend_from_slice(types.list(list)),
                TyKind::Adt { def, targs, .. } => {
                    let derives = self
                        .of_def
                        .get(&def)
                        .map_or(0, |&a| self.adts[a as usize].derives);
                    if derives & COPY == 0 {
                        return false;
                    }
                    // A conditional or lifetime-constrained `Copy` impl
                    // cannot be certified by the fast structural check;
                    // [`Cx::check_source_copy`] proves it in the caller's
                    // environment.
                    if self.conditional_copies.contains_key(&def)
                        || self.lifetime_copies.contains_key(&def)
                    {
                        return false;
                    }
                    if let Some(&adt) = self.of_def.get(&def)
                        && self.builtin_templates.contains_key(&adt)
                    {
                        match self.any_template_holds(types, adt, ty, COPY, true, |t, need| {
                            if need & COPY != 0 {
                                self.source_copy(types, t, covered)
                            } else {
                                self.implements(types, t, need)
                            }
                        }) {
                            true => continue,
                            false => return false,
                        }
                    }
                    let owed = types
                        .list(targs)
                        .iter()
                        .enumerate()
                        .filter(|&(at, _)| self.owed_args(def, at));
                    stack.extend(owed.map(|(_, &t)| t));
                }
                TyKind::Projection { def, .. } => {
                    if self.projection_bits(def) & COPY == 0 {
                        return false;
                    }
                }
                TyKind::Closure { id, targs, .. } => match types.closure_env(id, targs) {
                    Some(fields) if types.closures[id as usize].copies() => {
                        stack.extend_from_slice(fields)
                    }
                    _ => return false,
                },
                TyKind::Opaque { id, .. } => {
                    if self.opaque_bits.get(id as usize).copied().unwrap_or(0) & COPY == 0 {
                        return false;
                    }
                }
                TyKind::Param { def, .. } => {
                    if self.param_bound(def) & COPY == 0 {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// Whether a where-clause assumes the unsized composite `ty` Sized.
    pub fn sized_assumed(&self, types: &Types, ty: TyId) -> bool {
        self.assumed(types, ty, SIZED_BOUND, &[])
    }

    /// Whether a where-clause gives `ty` Sized, Copy or Clone (each
    /// implies Sized).
    pub fn sizing_assumed(&self, types: &Types, ty: TyId) -> bool {
        self.assumed(
            types,
            ty,
            SIZED_BOUND | super::adt::COPY | super::adt::CLONE,
            &[],
        )
    }

    /// Whether an assumption whose subject erases to `ty` gives it `flag`.
    pub(super) fn assumed_erased(&self, types: &Types, ty: TyId, flag: u8) -> bool {
        self.assumptions_of(types, ty).is_some_and(|all| {
            all.iter().any(|a| {
                a.flag & flag != 0 && self.holds_here(a) && erased_eq(types, a.subject, ty)
            })
        })
    }

    /// Whether a recorded assumption gives `ty` the trait `flag`. Asked of
    /// every type a bound is proved of, and few have one.
    #[inline]
    pub(super) fn assumed(&self, types: &Types, ty: TyId, flag: u8, aliases: &[Region]) -> bool {
        self.assumptions_of(types, ty)
            .is_some_and(|all| self.gives(types, all, (ty, flag), aliases))
    }

    /// Whether one of the assumptions `all` gives `ty` the trait `flag`.
    fn gives(
        &self,
        types: &Types,
        all: &[Assumption],
        (ty, flag): (TyId, u8),
        aliases: &[Region],
    ) -> bool {
        all.iter().any(|a| {
            a.flag & flag != 0
                && self.holds_here(a)
                && (a.subject == ty
                    || regions_match(types, (a.subject, ty), &a.reps, aliases, a.quantified))
        })
    }

    /// Whether a recorded assumption gives `ty` itself (not its parts)
    /// Copy: [`crate::ownership`]'s table, whose parts are already
    /// decided, adds this to the structural rule.
    pub fn assumes_copy(&self, types: &Types, ty: TyId) -> bool {
        self.assumed(types, ty, COPY, &[])
    }

    /// Whether assumption `a` holds where the checks stand: a member's
    /// in that member, or where no member was entered
    /// ([`Adts::member`]).
    fn holds_here(&self, a: &Assumption) -> bool {
        a.member == NONE || self.member.get().is_none_or(|m| m == a.member)
    }

    /// Records `assumption` under its subject's erased key.
    pub(super) fn assume(&mut self, types: &Types, assumption: Assumption) {
        let Some((key, nodes)) = erased_key(types, assumption.subject, u32::MAX) else {
            return;
        };
        self.assumption_nodes = self.assumption_nodes.max(nodes);
        self.assumption_roots |= root_bit(types, assumption.subject);
        if assumption.member != NONE {
            self.scoped_members.insert(assumption.member, ());
        }
        self.assumptions.entry(key).or_default().push(assumption);
    }

    /// The assumptions whose subject could be `ty` up to regions. Every
    /// subject names a parameter and has at most
    /// [`Adts::assumption_nodes`] nodes, so a type without parameters or
    /// a larger one is rejected without hashing it all, and one whose root
    /// no subject has without hashing any (a type walk asks this of every
    /// part).
    fn assumptions_of(&self, types: &Types, ty: TyId) -> Option<&Vec<Assumption>> {
        if self.assumptions.is_empty()
            || !types.has_params(ty)
            || self.assumption_roots & root_bit(types, ty) == 0
        {
            return None;
        }
        let (key, _) = erased_key(types, ty, self.assumption_nodes)?;
        self.assumptions.get(&key)
    }
}

/// The bit of `ty`'s root in [`Adts::assumption_roots`]: its declaration
/// or its form. Types with equal [`erased_key`]s have equal roots.
fn root_bit(types: &Types, ty: TyId) -> u64 {
    let root = match types.kind(ty) {
        TyKind::Tuple(_) => 0,
        TyKind::Array { .. } => 1,
        TyKind::ArrayN { .. } => 2,
        TyKind::Slice(_) => 3,
        TyKind::Pointer { .. } => 4,
        TyKind::Reference { .. } => 5,
        TyKind::Function { .. } => 6,
        TyKind::FnItem { .. } => 7,
        TyKind::Adt { def, .. } | TyKind::Projection { def, .. } => 9 + def % 55,
        _ => 8,
    };
    1 << root
}

/// A structural hash of `ty` with its regions and function binders
/// erased, and the number of nodes it visits: the key of an assumption,
/// computed without interning the erased type (the semantic view interns
/// types in the reference's order, `declaration-normalized-copy-
/// assumption`). `None` once more than `limit` nodes are visited.
pub(super) fn erased_key(types: &Types, ty: TyId, limit: u32) -> Option<(u64, u32)> {
    use std::hash::Hasher;
    let mut h = crate::names::FxHasher::default();
    let mut stack = vec![ty];
    let mut nodes = 0u32;
    while let Some(t) = stack.pop() {
        if nodes == limit {
            return None;
        }
        nodes += 1;
        let list = |l: ty::List, h: &mut crate::names::FxHasher, stack: &mut Vec<TyId>| {
            let items = types.list(l);
            h.write_usize(items.len());
            stack.extend(items.iter().rev());
        };
        match types.kind(t) {
            TyKind::Tuple(items) => {
                h.write_u32(1);
                list(items, &mut h, &mut stack);
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                h.write_u32(2);
                h.write_u32(len_lo);
                h.write_u32(len_hi);
                stack.push(elem);
            }
            TyKind::ArrayN { elem, len } => {
                h.write_u32(3);
                h.write_u32(len);
                stack.push(elem);
            }
            TyKind::Slice(elem) => {
                h.write_u32(4);
                stack.push(elem);
            }
            TyKind::Pointer { mutable, pointee } => {
                h.write_u32(5 + mutable as u32);
                stack.push(pointee);
            }
            TyKind::Reference {
                mutable, referent, ..
            } => {
                h.write_u32(7 + mutable as u32);
                stack.push(referent);
            }
            TyKind::Function {
                is_unsafe,
                c_abi,
                params,
                result,
                ..
            } => {
                h.write_u32(9 + is_unsafe as u32);
                h.write_u32(c_abi as u32);
                stack.push(result);
                list(params, &mut h, &mut stack);
            }
            TyKind::FnItem {
                def, sig, targs, ..
            } => {
                h.write_u32(11);
                h.write_u32(def);
                stack.push(sig);
                list(targs, &mut h, &mut stack);
            }
            TyKind::Adt { def, targs, .. } => {
                h.write_u32(12);
                h.write_u32(def);
                list(targs, &mut h, &mut stack);
            }
            // A projection without its region arguments (`<T as
            // A<'2>>::Out` finds `<T as A<'a>>::Out`'s assumptions).
            TyKind::Projection {
                def, owner, targs, ..
            } => {
                h.write_u32(14);
                h.write_u32(def);
                h.write_u32(owner);
                list(targs, &mut h, &mut stack);
            }
            // Region-free leaves are their own erasure.
            _ => {
                h.write_u32(13);
                h.write_u32(t);
            }
        }
    }
    Some((h.finish(), nodes))
}

/// Whether `a` and `b` are one type once regions and function binders
/// are erased.
fn erased_eq(types: &Types, a: TyId, b: TyId) -> bool {
    let mut stack = vec![(a, b)];
    while let Some((x, y)) = stack.pop() {
        if x == y {
            continue;
        }
        let mut lists = |l: ty::List, m: ty::List| {
            let (l, m) = (types.list(l), types.list(m));
            stack.extend(l.iter().copied().zip(m.iter().copied()));
            l.len() == m.len()
        };
        let same = match (types.kind(x), types.kind(y)) {
            (TyKind::Tuple(l), TyKind::Tuple(m)) => lists(l, m),
            (
                TyKind::Adt {
                    def: d, targs: l, ..
                },
                TyKind::Adt {
                    def: e, targs: m, ..
                },
            ) => d == e && lists(l, m),
            (
                TyKind::Function {
                    is_unsafe: u,
                    c_abi: c,
                    params: l,
                    result: r,
                    ..
                },
                TyKind::Function {
                    is_unsafe: v,
                    c_abi: d,
                    params: m,
                    result: s,
                    ..
                },
            ) => {
                let same = (u, c) == (v, d) && lists(l, m);
                stack.push((r, s));
                same
            }
            (
                TyKind::FnItem {
                    def: d,
                    sig: r,
                    targs: l,
                    ..
                },
                TyKind::FnItem {
                    def: e,
                    sig: s,
                    targs: m,
                    ..
                },
            ) => {
                let same = d == e && lists(l, m);
                stack.push((r, s));
                same
            }
            (
                TyKind::Reference {
                    mutable: m,
                    referent: r,
                    ..
                },
                TyKind::Reference {
                    mutable: n,
                    referent: s,
                    ..
                },
            )
            | (
                TyKind::Pointer {
                    mutable: m,
                    pointee: r,
                },
                TyKind::Pointer {
                    mutable: n,
                    pointee: s,
                },
            ) => {
                stack.push((r, s));
                m == n
            }
            (TyKind::Slice(r), TyKind::Slice(s)) => {
                stack.push((r, s));
                true
            }
            (
                TyKind::Array {
                    elem: r,
                    len_lo: l,
                    len_hi: h,
                },
                TyKind::Array {
                    elem: s,
                    len_lo: m,
                    len_hi: i,
                },
            ) => {
                stack.push((r, s));
                (l, h) == (m, i)
            }
            (TyKind::ArrayN { elem: r, len: l }, TyKind::ArrayN { elem: s, len: m }) => {
                stack.push((r, s));
                l == m
            }
            _ => false,
        };
        if !same {
            return false;
        }
    }
    true
}

/// Whether `a` and `b` have one structure whose regions agree up to the
/// equality classes `reps`, mapping each locally quantified bound region
/// slot consistently to one representative per binder across repeated
/// occurrences (`for<'c> W<'c, 'c>: P` matches `W<'a, 'a>`, not `W<'a, 'b>`).
fn regions_match(
    types: &Types,
    (a, b): (TyId, TyId),
    reps: &[(Region, Region)],
    aliases: &[Region],
    quantified: bool,
) -> bool {
    let rep = |r: Region| {
        let r = aliases
            .iter()
            .position(|&x| x == r)
            .map_or(r, |k| Region::bound(0, k as u32));
        reps.iter().find(|p| p.0 == r).map_or(r, |p| p.1)
    };
    // Classifies an assumption-side region: `Err((depth, slot))` for a
    // locally quantified bound slot (which must map consistently across
    // every occurrence), or `Ok(free_r)` for an outer region.
    let classify = |r: Region| match (quantified, r.as_bound()) {
        (_, Some((d, k))) if d >= super::quantified::QDEPTH => Err((d, k)),
        (true, Some((0, k))) => Err((0, k)),
        (true, Some((d, k))) => Ok(Region::bound(d - 1, k)),
        _ => Ok(r),
    };
    let mut slot_reps: Short<((u32, u32), Region), 4> = Short::new(((0, 0), Region::STATIC));
    let mut match_region = |r: Region, s: Region| -> bool {
        let target = rep(s);
        match classify(r) {
            Ok(free_r) => rep(free_r) == target,
            Err(slot) => match slot_reps.iter().find(|&&(k, _)| k == slot) {
                Some(&(_, expected)) => expected == target,
                None => {
                    slot_reps.push((slot, target));
                    true
                }
            },
        }
    };
    let mut stack = vec![(a, b)];
    while let Some((x, y)) = stack.pop() {
        if x == y
            && (!types.has_regions(x) || (!quantified && !super::quantified::has_local(types, x)))
        {
            continue;
        }
        let lists = |l: ty::List, m: ty::List, stack: &mut Vec<(TyId, TyId)>| {
            let (l, m) = (types.list(l), types.list(m));
            stack.extend(l.iter().copied().zip(m.iter().copied()));
            l.len() == m.len()
        };
        let same = match (types.kind(x), types.kind(y)) {
            (
                TyKind::Reference {
                    mutable: m,
                    region: r,
                    referent: t,
                },
                TyKind::Reference {
                    mutable: n,
                    region: s,
                    referent: u,
                },
            ) => {
                stack.push((t, u));
                m == n && match_region(r, s)
            }
            (
                TyKind::Adt {
                    def: d,
                    args: a1,
                    targs: t1,
                },
                TyKind::Adt {
                    def: e,
                    args: a2,
                    targs: t2,
                },
            ) => {
                let (r1, r2) = (types.list(a1), types.list(a2));
                d == e
                    && r1.len() == r2.len()
                    && r1
                        .iter()
                        .zip(r2)
                        .all(|(&p, &q)| match_region(Region::from_raw(p), Region::from_raw(q)))
                    && lists(t1, t2, &mut stack)
            }
            // A rigid projection under other region arguments (the semantic
            // view's `<T as A<'2>>::Out` for an assumed `<T as A<'a>>::Out:
            // Copy`).
            (
                TyKind::Projection {
                    def: d,
                    owner: o,
                    args: a1,
                    targs: t1,
                },
                TyKind::Projection {
                    def: e,
                    owner: p,
                    args: a2,
                    targs: t2,
                },
            ) => {
                let (r1, r2) = (types.list(a1), types.list(a2));
                d == e
                    && o == p
                    && r1.len() == r2.len()
                    && r1
                        .iter()
                        .zip(r2)
                        .all(|(&p, &q)| match_region(Region::from_raw(p), Region::from_raw(q)))
                    && lists(t1, t2, &mut stack)
            }
            (TyKind::Tuple(l), TyKind::Tuple(m)) => lists(l, m, &mut stack),
            (
                TyKind::Array {
                    elem: e,
                    len_lo: l,
                    len_hi: h,
                },
                TyKind::Array {
                    elem: f,
                    len_lo: m,
                    len_hi: i,
                },
            ) => {
                stack.push((e, f));
                (l, h) == (m, i)
            }
            (TyKind::ArrayN { elem: e, len: l }, TyKind::ArrayN { elem: f, len: m }) => {
                stack.push((e, f));
                l == m
            }
            (TyKind::Slice(e), TyKind::Slice(f)) => {
                stack.push((e, f));
                true
            }
            (
                TyKind::Pointer {
                    mutable: m,
                    pointee: e,
                },
                TyKind::Pointer {
                    mutable: n,
                    pointee: f,
                },
            ) => {
                stack.push((e, f));
                m == n
            }
            _ => false,
        };
        if !same {
            return false;
        }
    }
    true
}

/// Each region of a mutually outliving class to the class's least: the
/// declared outlives predicates, those the inputs' references imply (a
/// referent's regions outlive the reference's) and `'static` outliving
/// every region.
pub(super) fn equal_regions(
    types: &Types,
    predicates: &[Predicate],
    inputs: &[TyId],
) -> Vec<(Region, Region)> {
    let mut edges: Vec<(Region, Region)> = predicates
        .iter()
        .filter_map(|p| match p.subject {
            Subject::Region(r) => Some((r, p.bound)),
            Subject::Type(_) => None,
        })
        .collect();
    let mut stack: Vec<TyId> = inputs.to_vec();
    let mut budget = 4096u32;
    while let Some(t) = stack.pop() {
        budget = budget.saturating_sub(1);
        if budget == 0 {
            break;
        }
        match types.kind(t) {
            TyKind::Reference {
                region, referent, ..
            } => {
                let mut inner = vec![referent];
                while let Some(u) = inner.pop() {
                    if let TyKind::Reference {
                        region: r,
                        referent,
                        ..
                    } = types.kind(u)
                    {
                        edges.push((r, region));
                        inner.push(referent);
                    }
                }
                stack.push(referent);
            }
            TyKind::Tuple(list) => stack.extend_from_slice(types.list(list)),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                stack.push(elem)
            }
            _ => {}
        }
    }
    let mut regions: Vec<Region> = edges.iter().flat_map(|&(a, b)| [a, b]).collect();
    if regions.contains(&Region::STATIC) {
        let all: Vec<Region> = regions.clone();
        edges.extend(all.into_iter().map(|r| (Region::STATIC, r)));
    }
    regions.sort_unstable_by_key(|r| r.raw());
    regions.dedup();
    // Signatures declare few lifetimes; a larger set keeps no classes.
    if regions.len() > 64 {
        return Vec::new();
    }
    let n = regions.len();
    let at = |r: Region| {
        regions
            .iter()
            .position(|&x| x == r)
            .expect("a collected region")
    };
    let mut reach = vec![vec![false; n]; n];
    for (i, row) in reach.iter_mut().enumerate() {
        row[i] = true;
    }
    for &(a, b) in &edges {
        reach[at(a)][at(b)] = true;
    }
    for k in 0..n {
        let through = reach[k].clone();
        for row in &mut reach {
            if row[k] {
                for (to, &more) in row.iter_mut().zip(&through) {
                    *to |= more;
                }
            }
        }
    }
    let mut reps = Vec::new();
    for i in 0..n {
        if let Some(j) = (0..n).find(|&j| reach[i][j] && reach[j][i])
            && j != i
        {
            reps.push((regions[i], regions[j]));
        }
    }
    reps
}

impl Cx<'_> {
    /// An item's where-clauses whose subject is neither a bare type
    /// parameter nor a lifetime, with their built-in bound flags and the
    /// first built-in bound.
    pub(super) fn builtin_wheres(
        &self,
        file: u32,
        item: &Item,
    ) -> TResult<Vec<(NodeId, u8, NodeId)>> {
        Ok(self
            .builtin_wheres_of(file, item, false)?
            .into_iter()
            .map(|(s, f, b, _)| (s, f, b))
            .collect())
    }

    /// [`Cx::builtin_wheres`] of the where-clauses with a `for<..>`
    /// binder (`quantified`, with their binder lists) or without.
    pub(super) fn builtin_wheres_of(
        &self,
        file: u32,
        item: &Item,
        quantified: bool,
    ) -> TResult<Vec<(NodeId, u8, NodeId, crate::syntax::ListId)>> {
        let ast = &self.k.files[file as usize].ast;
        let mut out = Vec::new();
        for &raw in ast.list(item.where_clause) {
            let Kind::Where {
                has_binder,
                binders,
                subject,
                bounds,
            } = ast.node(NodeId::from_index(raw)).kind
            else {
                continue;
            };
            if has_binder != quantified {
                continue;
            }
            // A bare parameter's bounds are its declared capabilities.
            let bare = self
                .reference(file, subject, Ns::Type)
                .is_some_and(|d| self.k.defs[d as usize].kind == DefKind::Generic);
            if bare || self.is_lifetime(file, subject) {
                continue;
            }
            let mut flag = 0;
            let mut first = None;
            for &b in ast.list(bounds) {
                let b = NodeId::from_index(b);
                flag |= match self.builtin_bound(file, b)? {
                    Some(super::generics::Builtin::Copy) => COPY | CLONE,
                    Some(super::generics::Builtin::Clone) => CLONE,
                    Some(super::generics::Builtin::Sized) => SIZED_BOUND,
                    None => match self.cmp_bound(file, b)? {
                        Some(bits) => bits,
                        None => continue,
                    },
                };
                first.get_or_insert(b);
            }
            if let Some(first) = first {
                out.push((subject, flag, first, binders));
            }
        }
        Ok(out)
    }

    /// Rejects a closed where-clause subject of a trait or impl that
    /// lacks one of its built-in bounds (no trivial bounds); its scratch
    /// types roll back.
    pub(super) fn check_closed_wheres(
        &mut self,
        file: u32,
        item: &Item,
        lifetimes: &[(u32, u32)],
    ) -> TResult<()> {
        for (subject, flag, first) in self.builtin_wheres(file, item)? {
            let mark = self.out.types.mark();
            let mut nodes = Vec::new();
            let lowered = {
                let mut lower = Lower::new(file, super::elab::Mode::Signature, None, &mut nodes);
                lower.declare(lifetimes.to_vec());
                self.lower(&mut lower, subject)
            };
            // A closed projection (`where <u8 as B>::Out: Copy`) is
            // judged by its normal form, kept with its readiness.
            if let Ok(t) = lowered
                && let Some(t) = t.as_canon()
                && !self.out.types.has_params(t)
                && self.out.types.has_projections(t)
            {
                let normal = self.normalize_in(t, None);
                if !self.out.types.has_projections(normal)
                    && self.missing_trait(normal, flag).is_some()
                {
                    return Err(self.error(file, first, TRIVIAL));
                }
                // Its impls are not indexed yet: judged once they are.
                if self.out.types.has_projections(normal) {
                    self.deferred_wheres.push((file, first, t, flag));
                }
                continue;
            }
            // A subject that does not lower is the header's error
            // (`header-demand/self-target-unbound`: `where Self::Missing:
            // Copy`); no other pass lowers a built-in-only where-clause.
            let missing = lowered?.as_canon().is_some_and(|t| {
                !self.out.types.has_params(t)
                    && (!self.out.types.is_well_formed(t) || self.missing_trait(t, flag).is_some())
            });
            self.out.types.rollback(mark);
            if missing {
                return Err(self.error(file, first, TRIVIAL));
            }
        }
        Ok(())
    }

    /// Judges the closed projected where-clause subjects whose impls were
    /// not indexed at their header check, by their normal forms.
    pub(super) fn check_deferred_wheres(&mut self) -> TResult<()> {
        for (file, first, t, flag) in std::mem::take(&mut self.deferred_wheres) {
            let normal = self.normalize_in(t, None);
            if !self.out.types.has_projections(normal) && self.missing_trait(normal, flag).is_some()
            {
                return Err(self.error(file, first, TRIVIAL));
            }
        }
        Ok(())
    }

    /// Records function `def`'s built-in trait bounds on composite
    /// subjects as its assumptions and call obligations; a subject
    /// without parameters must hold now.
    pub(super) fn function_assumptions(
        &mut self,
        def: u32,
        lower: &mut Lower<'_>,
        item: &Item,
        predicates: &[Predicate],
        inputs: &[TyId],
    ) -> TResult<()> {
        let file = lower.file;
        let mut subjects: Vec<(TyId, u8)> = Vec::new();
        let (lifetimes, mut fresh) = (lower.frame_lifetimes(), 0);
        for (subject, flag, first) in self.builtin_wheres(file, item)? {
            let outer = lower.nominal.replace(Vec::new());
            let lowered = self.lower(lower, subject);
            let uses = std::mem::replace(&mut lower.nominal, outer).unwrap_or_default();
            let t = match lowered {
                Ok(t) => t,
                Err(error) if error.message == OUTPUT_LIFETIME => {
                    return Err(super::TypeError {
                        message: ANONYMOUS,
                        ..error
                    });
                }
                Err(error) => return Err(error),
            };
            // Its projections hold where it is written, reported at the
            // subject (as [`Cx::check_where_projections`] does).
            for mut u in uses
                .into_iter()
                .filter(|u| u.projection != crate::names::NONE)
            {
                u.projection = subject.index();
                self.nominal_traits(def, file, subject, &u)?;
            }
            let Some(t) = t.as_canon() else {
                continue;
            };
            if self.semantics {
                let key = crate::names::node_key(file, subject.index());
                self.out.semantic.subject_at.insert(key, t);
                self.intern_where_subject_proof(t, &lifetimes, &mut fresh);
            }
            if !self.out.types.is_well_formed(t) {
                return Err(self.error(file, first, ILL_FORMED));
            }
            if !self.out.types.has_params(t) {
                if self.missing_trait(t, flag).is_some() {
                    return Err(self.error(file, first, TRIVIAL));
                }
                // An aggregate's size is known once every aggregate's
                // fields are (`where S<u16>: Sized`).
                if flag & SIZED_BOUND != 0 {
                    self.deferred_wheres.push((file, first, t, SIZED_BOUND));
                }
                continue;
            }
            subjects.push((t, flag));
        }
        // A quantified one is assumed under its binder's own regions,
        // which meet any (`higher-ranked-source/composite-copy`: `for<'a>
        // (&'a u8, T): Copy` makes `(&'x u8, T)` Copy). Lowered
        // canonically (its own regions `bound(0, _)`), as the semantic
        // view lists it (`quantifier 0 .. subject=23`, the input `(&'x
        // u8, T)`'s type).
        let mut quantified = (subjects.len(), subjects.len());
        if self.quantifiers {
            let mut owed: Vec<(TyId, u8)> = Vec::new();
            for (subject, flag, _, binders) in self.builtin_wheres_of(file, item, true)? {
                let own = self.binder_lifetimes(file, binders);
                let outer = lower.quantifier.replace((own, lower.frame_depth()));
                let canonical = std::mem::replace(&mut lower.canonical, true);
                let lowered = self.lower(lower, subject);
                lower.quantifier = outer;
                lower.canonical = canonical;
                let Some(t) = lowered?.as_canon() else {
                    continue;
                };
                if self.semantics {
                    self.out
                        .semantic
                        .subject_at
                        .insert(crate::names::node_key(file, subject.index()), t);
                }
                owed.push((t, flag));
                if self.out.types.has_params(t) {
                    subjects.push((t, flag));
                }
            }
            quantified.1 = subjects.len();
            if !owed.is_empty() {
                self.out.records.quantified_bounds.insert(def, owed);
            }
        }
        // A trait member's body assumes its trait's built-in where
        // clauses on projected subjects (`trait A: B where Self::Out:
        // Copy`, `inherited-forward`).
        if let Some(&at) = self.out.traits.member_of.get(&def) {
            let trait_def = self.out.traits.decls[at as usize].def;
            for (t, flag) in self.composite_wheres(trait_def)? {
                if self.out.types.has_projections(t) && !subjects.contains(&(t, flag)) {
                    subjects.push((t, flag));
                }
            }
        }
        self.source_builtin_subjects(def, &mut subjects);
        if subjects.is_empty() {
            return Ok(());
        }
        let reps = equal_regions(&self.out.types, predicates, inputs);
        let member = self.member_scope(def);
        for (at, &(subject, flag)) in subjects.iter().enumerate() {
            let assumption = Assumption {
                subject,
                flag,
                reps: reps.clone(),
                quantified: (quantified.0..quantified.1).contains(&at),
                member,
            };
            self.assume_normal(def, assumption);
        }
        // A quantified subject's regions are its binder's, not the
        // function's: its call obligation is not one of them.
        subjects.drain(quantified.0..quantified.1);
        if subjects.is_empty() {
            return Ok(());
        }
        self.out.records.fn_bounds.insert(def, subjects);
        Ok(())
    }

    /// Records impl `self_def`'s built-in where-clauses on composite
    /// subjects (`where T::Out: Copy`, `where (T,): Clone`), lowered under
    /// its lifetimes, as assumptions of its items (their subjects name its
    /// parameters) and as its selections' requirements
    /// ([`Adts::fn_bounds`], [`Cx::impl_wheres`]): rustc's impl
    /// where-clauses are both. Closed ones were judged with the header.
    /// Once per impl: an early evaluation that readies the impl records
    /// them before its selection ([`Cx::ready_impl`]: `[u8; <W<S> as
    /// K>::C]` with `impl<T> K for W<T> where (T, u8): Copy` was
    /// accepted). An early call (`early`) whose subject does not lower
    /// records nothing; the late one retries.
    pub(super) fn impl_assumptions(&mut self, self_def: u32, early: bool) -> TResult<()> {
        if self.out.records.impl_wheres_done.contains_key(&self_def) {
            return Ok(());
        }
        let (file, _, item) = self.item_of(self_def);
        let wheres = match self.builtin_wheres(file, &item) {
            Ok(wheres) => wheres,
            Err(_) if early => return Ok(()),
            Err(e) => return Err(e),
        };
        let mut subjects: Vec<(TyId, u8)> = Vec::new();
        self.source_builtin_subjects(self_def, &mut subjects);
        if wheres.is_empty() && subjects.is_empty() {
            self.out.records.impl_wheres_done.insert(self_def, ());
            return Ok(());
        }
        let lifetimes = self
            .impl_frames
            .get(&self_def)
            .map(|f| f.lifetimes.clone())
            .unwrap_or_default();
        for (subject, flag, _) in wheres {
            let mut nodes = Vec::new();
            let mut lower = Lower::new(file, super::elab::Mode::Signature, None, &mut nodes);
            lower.declare(lifetimes.clone());
            let Ok(t) = self.lower(&mut lower, subject) else {
                if early {
                    return Ok(());
                }
                continue;
            };
            if let Some(t) = t.as_canon()
                && self.out.types.has_params(t)
                && !subjects.contains(&(t, flag))
            {
                subjects.push((t, flag));
            }
        }
        self.out.records.impl_wheres_done.insert(self_def, ());
        if subjects.is_empty() {
            return Ok(());
        }
        let predicates: Vec<Predicate> = self.out.generics_of(self_def).1.to_vec();
        let reps = equal_regions(&self.out.types, &predicates, &[]);
        for &(subject, flag) in &subjects {
            let assumption = Assumption {
                subject,
                flag,
                reps: reps.clone(),
                quantified: false,
                member: NONE,
            };
            self.assume_normal(self_def, assumption);
        }
        self.out.records.fn_bounds.insert(self_def, subjects);
        Ok(())
    }

    /// Records `owner`'s `assumption`, and what it says of its subject's
    /// normal form under the owner's equalities (`I::Item: Clone` beside
    /// `I: Iterator<Item = A>` makes `A` Clone).
    fn assume_normal(&mut self, owner: u32, assumption: Assumption) {
        let normal = self.normal_assuming(owner, assumption.subject);
        let other = (normal != assumption.subject).then(|| Assumption {
            subject: normal,
            ..assumption.clone()
        });
        for assumption in [Some(assumption), other].into_iter().flatten() {
            self.out.records.assume(&self.out.types, assumption);
        }
    }

    /// The scope of a function's own assumptions: a trait or impl
    /// member's are its own, a free function's name its own parameters
    /// alone.
    pub(super) fn member_scope(&self, def: u32) -> u32 {
        let traits = &self.out.traits;
        let member = self.out.inherent.members.contains_key(&def)
            || traits.impl_member.contains_key(&def)
            || traits.member_of.contains_key(&def);
        if member { def } else { NONE }
    }

    /// Assumes sized the projections a predicate of `def` gives a trait
    /// whose `Self` is sized (`where X::T: Q` with `trait Q: Sized`, or a
    /// source core's `Sized` itself). A use owes the predicate, which
    /// implies it, so it is no obligation.
    pub(super) fn assume_sized_wheres(&mut self, def: u32) {
        let mut subjects: Vec<TyId> = Vec::new();
        for p in self.out.traits.preds_of(def) {
            let types = &self.out.types;
            let Some(&subject) = types.list(p.tref.targs).first() else {
                continue;
            };
            if matches!(types.kind(subject), TyKind::Projection { .. })
                && types.has_params(subject)
                && !subjects.contains(&subject)
                && !self.out.traits.is_equality(p.tref.def)
                && (self.sized_self(p.tref.def)
                    || self.out.traits.lang_of(p.tref.def) == Some(super::traits::Lang::Sized))
            {
                subjects.push(subject);
            }
        }
        self.assume_sized(def, subjects);
    }

    /// Records `subjects`, which `def`'s where-clauses size.
    fn assume_sized(&mut self, def: u32, subjects: Vec<TyId>) {
        if subjects.is_empty() {
            return;
        }
        let predicates: Vec<Predicate> = self.out.generics_of(def).1.to_vec();
        let reps = equal_regions(&self.out.types, &predicates, &[]);
        let member = self.member_scope(def);
        for subject in subjects {
            let assumption = Assumption {
                subject,
                flag: SIZED_BOUND,
                reps: reps.clone(),
                quantified: false,
                member,
            };
            self.out.records.assume(&self.out.types, assumption);
        }
    }

    /// Assumes the built-in bounds of projections an equality of the same
    /// environment decides of their values too (`I: Iterator<Item = T>,
    /// I::Item: Clone` makes `T` Clone), as rustc normalizes the
    /// parameter environment ([`Cx::normal_assumptions`] of the other
    /// traits). A use owes the bound of the value, its equality proved
    /// apart.
    pub(super) fn assume_decided_wheres(&mut self) {
        let traits = &self.out.traits;
        let mut defs: Vec<u32> = self.out.records.fn_bounds.keys().copied().collect();
        // (A source core's `Clone` bound is a predicate of its item.)
        if traits.lang_trait(super::traits::Lang::Clone).is_some() {
            defs.extend(traits.predicated().filter(|&def| {
                !self.k.imported.contains(def)
                    && traits.preds_of(def).iter().any(|p| {
                        (self.out.types.list(p.tref.targs).first())
                            .is_some_and(|&t| self.out.types.has_projections(t))
                    })
            }));
        }
        defs.retain(|&def| !self.k.imported.contains(def));
        defs.sort_unstable();
        defs.dedup();
        let of = |&def: &u32| {
            self.projected_bounds(def)
                .into_iter()
                .map(move |b| (def, b))
        };
        let bounds: Vec<(u32, (TyId, u8))> = defs.iter().flat_map(of).collect();
        for (def, (subject, flag)) in bounds {
            let Some(value) = self.assume_decided(def, subject, flag) else {
                continue;
            };
            if let Some(owed) = self.out.records.fn_bounds.get_mut(&def) {
                for bound in owed.iter_mut().filter(|b| **b == (subject, flag)) {
                    bound.0 = value;
                }
            }
        }
    }

    /// `def`'s built-in bounds on subjects that name a projection.
    fn projected_bounds(&self, def: u32) -> Vec<(TyId, u8)> {
        let mut bounds = self.out.records.fn_bounds.get(&def).cloned();
        self.source_builtin_subjects(def, bounds.get_or_insert_default());
        let mut bounds = bounds.unwrap_or_default();
        bounds.retain(|b| self.out.types.has_projections(b.0));
        bounds
    }

    /// Assumes `def`'s built-in bound `flag` of projected `subject` of the
    /// value the equalities of `def`'s environment give it, if they do.
    fn assume_decided(&mut self, def: u32, subject: TyId, flag: u8) -> Option<TyId> {
        let env = self.assumptions(def);
        if !env.iter().any(|r| self.out.traits.is_equality(r.def)) {
            return None;
        }
        let value = self.normalize_keeping(subject, &env);
        if value == subject || !self.out.types.has_params(value) {
            return None;
        }
        if let TyKind::Param { def: param, .. } = self.out.types.kind(value) {
            self.assume_param(def, (param, value), flag);
            return Some(value);
        }
        let written = erased_key(&self.out.types, subject, u32::MAX)
            .and_then(|(key, _)| self.out.records.assumptions.get(&key))
            .and_then(|all| {
                all.iter()
                    .find(|a| a.subject == subject && a.flag & flag != 0)
            });
        let written = written.cloned().unwrap_or_else(|| {
            // (A source core's clause is recorded as a predicate alone.)
            let predicates: Vec<Predicate> = self.out.generics_of(def).1.to_vec();
            Assumption {
                subject,
                flag,
                reps: equal_regions(&self.out.types, &predicates, &[]),
                quantified: false,
                member: self.member_scope(def),
            }
        });
        let assumption = Assumption {
            subject: value,
            ..written
        };
        self.out.records.assume(&self.out.types, assumption);
        Some(value)
    }

    /// The declarations whose clauses hold in `def`: its own, and those
    /// of the impl or trait it is a member of.
    fn clause_owners(&self, def: u32) -> [Option<u32>; 2] {
        let traits = &self.out.traits;
        let of_trait = |&at: &u32| traits.decls[at as usize].def;
        let owner = (self.impl_of_member(def)).or_else(|| traits.member_of.get(&def).map(of_trait));
        [Some(def), owner]
    }

    /// Pushes onto `subjects` the composite subjects (`U::IntoIter`,
    /// `(T, u8)`) of `def`'s trait predicates whose traits are, or reach
    /// through their supertraits, a source core's `copy`/`clone`
    /// language traits: there they are the built-in ones (as a
    /// parameter's bound is, [`Cx::builtin_implied`]), written as a
    /// where-clause or an associated item bound (core's `impl Clone for
    /// FlatMap<I, U, F> where U: IntoIterator<IntoIter: Clone>`).
    fn source_builtin_subjects(&self, def: u32, subjects: &mut Vec<(TyId, u8)>) {
        use super::traits::Lang;
        let traits = &self.out.traits;
        if traits.lang_trait(Lang::Copy).is_none() && traits.lang_trait(Lang::Clone).is_none() {
            return;
        }
        for p in traits.preds_of(def) {
            let Some(&subject) = self.out.types.list(p.tref.targs).first() else {
                continue;
            };
            if matches!(self.out.types.kind(subject), TyKind::Param { .. })
                || !self.out.types.has_params(subject)
                || traits.is_equality(p.tref.def)
            {
                continue;
            }
            let flag = self.builtin_implied(p.tref.def) & (COPY | CLONE);
            if flag != 0 && !subjects.contains(&(subject, flag)) {
                subjects.push((subject, flag));
            }
        }
    }

    /// Impl `self_def`'s built-in where-clauses on composite subjects
    /// ([`Cx::impl_assumptions`]).
    pub(super) fn impl_wheres(&self, self_def: u32) -> Vec<(TyId, u8)> {
        self.out
            .records
            .fn_bounds
            .get(&self_def)
            .cloned()
            .unwrap_or_default()
    }

    /// The message of the first built-in trait of `need` that `ty` lacks.
    fn missing_trait(&mut self, ty: TyId, need: u8) -> Option<&'static str> {
        self.missing_trait_given(ty, need, Given::default())
    }

    /// [`Cx::missing_trait`] under what `given` adds: over a body's
    /// universal aliases an assumption on `<T as A<'a>>::Out` meets `<T
    /// as A<'2>>::Out`.
    pub(super) fn missing_trait_given(
        &mut self,
        ty: TyId,
        need: u8,
        given: Given<'_>,
    ) -> Option<&'static str> {
        // A sized-looking aggregate whose completed tail is unsized
        // (`size::<S<u16>>()` for `struct S<T: Value> { tail: T::Out }`).
        if need & SIZED_BOUND != 0 && self.out.types.is_sized(ty) && !self.tail_sized_here(ty) {
            return Some(ARGUMENT_SIZED);
        }
        if need & COPY != 0 && !self.copies_given(ty, COPY, given) && !self.owe_closure(ty, COPY) {
            return Some(ARGUMENT_COPY);
        }
        if need & CLONE != 0 && !self.copies_given(ty, CLONE, given) && !self.owe_closure(ty, CLONE)
        {
            return Some(ARGUMENT_CLONE);
        }
        // A comparison trait's failure is the reference's trait obligation.
        if need & CMP_TRAITS != 0
            && !self
                .out
                .records
                .implements_cmp(&self.out.types, ty, need, given.aliases)
        {
            return Some(super::solve::UNPROVED);
        }
        if need & SIZED_BOUND != 0
            && !self.out.types.sized_given(ty, given.sized)
            && !self.out.records.sized_assumed(&self.out.types, ty)
        {
            return Some(ARGUMENT_SIZED);
        }
        None
    }

    /// Whether a use's failed Copy or Clone need `flag` of `ty` waits on
    /// a closure environment capture analysis has not stated yet: it is
    /// then recorded ([`super::capture::Owed`]) and holds for now.
    fn owe_closure(&mut self, ty: TyId, flag: u8) -> bool {
        if !self.closure_owed.owing || !self.out.types.unstated_closure(ty) {
            return false;
        }
        self.closure_owed.scratch.push((ty, flag));
        true
    }

    /// The obligation a use of generic item `item` fails, if any: a
    /// parameter's built-in bounds, then the composite subjects. A
    /// function item is a call or value of a function; a constructor
    /// item or an aggregate (a unit variant, a struct expression) uses
    /// its aggregate's bounds. `given` is what the using body adds.
    pub(super) fn call_obligation_given(
        &mut self,
        item: TyId,
        given: Given<'_>,
    ) -> Option<&'static str> {
        let (def, targs) = match self.out.types.kind(item) {
            TyKind::FnItem { def, targs, .. } => match self.out.records.variant_of.get(&def) {
                Some(&v) => {
                    let adt = self.out.records.variants[v as usize].adt;
                    match self.out.types.kind(self.out.records.adts[adt as usize].ty) {
                        TyKind::Adt { def, .. } => (def, targs),
                        _ => return None,
                    }
                }
                None => (def, targs),
            },
            TyKind::Adt { def, targs, .. } => (def, targs),
            _ => return None,
        };
        if targs == ty::List::EMPTY && !self.out.records.quantified_bounds.contains_key(&def) {
            return None;
        }
        let args: Vec<TyId> = self.out.types.list(targs).to_vec();
        self.obligation_given(def, &args, given)
    }

    /// The obligation of generic `def` (a function or an aggregate) that
    /// its type and const arguments `args` fail, if any.
    pub(super) fn obligation(&mut self, def: u32, args: &[TyId]) -> Option<&'static str> {
        self.obligation_given(def, args, Given::default())
    }

    /// [`Cx::obligation`] under what `given` adds.
    fn obligation_given(
        &mut self,
        def: u32,
        args: &[TyId],
        given: Given<'_>,
    ) -> Option<&'static str> {
        let params: Vec<(u32, TyId)> = self
            .params_of(def)
            .iter()
            .map(|p| (p.def, p.term))
            .collect();
        for (&(pdef, term), &arg) in params.iter().zip(args) {
            let need = self
                .out
                .records
                .param_bounds
                .get(&pdef)
                .copied()
                .unwrap_or(0);
            // A projection argument is its definition where one applies,
            // keeping projections assumed in `given.env` rigid so their
            // associated-type bounds are not lost through a fallback impl.
            let arg = match given.env.is_empty() {
                true => self.normalize_in(arg, None),
                false => self.normalize_assuming(arg, given.env),
            };
            // A type parameter not relaxed by `?Sized` requires Sized,
            // before its written bounds; one relaxed and then bounded by
            // `Sized` requires it as a written bound.
            let param = matches!(self.out.types.kind(term), TyKind::Param { .. });
            let resized = param && self.out.types.is_resized_param(pdef);
            if param
                && !resized
                && !self.out.types.is_unsized_param(pdef)
                && let Some(message) = self.missing_trait_given(arg, SIZED_BOUND, given)
            {
                return Some(message);
            }
            let need = if resized { need | SIZED_BOUND } else { need };
            if let Some(message) = self.missing_trait_given(arg, need, given) {
                return Some(written_sized(message));
            }
        }
        let subjects = self
            .out
            .records
            .fn_bounds
            .get(&def)
            .cloned()
            .unwrap_or_default();
        for (subject, flag) in subjects {
            let s = Subst {
                regions: None,
                types: args,
            };
            let t = self.out.types.subst(subject, s);
            // The semantic view keeps the subject's regions, quietly
            // (`<u8 as A<'^0>>::Out: Copy` of a trait member's use
            // interns no `&'static u8`).
            let t = match self.semantics && self.out.types.has_projections(t) {
                true => {
                    let quiet = std::mem::replace(&mut self.out.fresh_quiet, true);
                    let t = self.normalize_keeping(t, given.env);
                    self.out.fresh_quiet = quiet;
                    t
                }
                false if given.env.is_empty() => self.normalize_in(t, None),
                false => self.normalize_assuming(t, given.env),
            };
            if let Some(message) = self.missing_trait_given(t, flag, given) {
                return Some(written_sized(message));
            }
        }
        self.quantified_obligation(def, args, given)
    }

    /// The obligation of `def`'s quantified built-in where-clauses under
    /// `args`: each subject meets its bound for any of its binder's
    /// regions (built-in Copy and Clone do not look at them), the
    /// reference's trait obligation (rustc E0277 for `for<'a> (&'a mut
    /// u8, T): Copy`). The instantiated subjects are scratch; one naming
    /// projections is left to its proof.
    pub(super) fn quantified_obligation(
        &mut self,
        def: u32,
        args: &[TyId],
        given: Given<'_>,
    ) -> Option<&'static str> {
        let owed = self.out.records.quantified_bounds.get(&def)?.clone();
        let mark = self.out.types.mark();
        let failed = owed.into_iter().any(|(subject, flag)| {
            let t = self.out.types.subst(
                subject,
                Subst {
                    regions: None,
                    types: args,
                },
            );
            !self.out.types.has_projections(t) && self.missing_trait_given(t, flag, given).is_some()
        });
        self.out.types.rollback(mark);
        failed.then_some(super::solve::UNPROVED)
    }

    /// Judges the deferred header uses ([`Cx::deferred_nominals`]) now that
    /// every source impl gave its built-in bits; later uses are judged at
    /// once.
    pub(super) fn judge_deferred_nominals(&mut self) -> TResult<()> {
        for (file, node, def, targs) in self.deferred_nominals.take().unwrap_or_default() {
            match self.obligation(def, &targs) {
                Some(ARGUMENT_COPY) => return Err(self.error(file, node, NOMINAL_COPY)),
                Some(ARGUMENT_CLONE) => return Err(self.error(file, node, NOMINAL_CLONE)),
                _ => {}
            }
        }
        Ok(())
    }

    /// Whether `def`, or the impl or trait whose member it is, writes a
    /// where-clause on a composite subject.
    pub(super) fn has_composite_clauses(&self, def: u32) -> bool {
        let mut owners = self.clause_owners(def).into_iter().flatten();
        owners.any(|def| self.composite_clauses(def))
    }

    /// Whether declaration `owner` writes a where-clause whose subject is
    /// neither a bare type parameter nor a lifetime.
    fn composite_clauses(&self, owner: u32) -> bool {
        let (file, _, item) = self.item_of(owner);
        let ast = &self.k.files[file as usize].ast;
        ast.list(item.where_clause).iter().any(|&raw| {
            let Kind::Where { subject, .. } = ast.node(NodeId::from_index(raw)).kind else {
                return false;
            };
            let bare = self
                .reference(file, subject, Ns::Type)
                .is_some_and(|d| self.k.defs[d as usize].kind == DefKind::Generic);
            !bare && !self.is_lifetime(file, subject)
        })
    }

    /// Judges the deferred declaration uses ([`Cx::deferred_uses`]) under
    /// their declarations' recorded clauses, which also hold for the
    /// values equalities give their subjects (`I::Item: Clone` beside `I:
    /// Iterator<Item = A>` in the field `W<A>`); later uses are judged at
    /// once.
    pub(super) fn judge_deferred_uses(&mut self) -> TResult<()> {
        self.note_copy_impls();
        let mut decided = 0;
        let (mut env, mut sized) = (Vec::new(), Vec::new());
        for (owner, file, (node, at), def, mut targs) in
            self.deferred_uses.take().unwrap_or_default()
        {
            // (One declaration's uses are deferred together.)
            if std::mem::replace(&mut decided, owner) != owner {
                for def in self.clause_owners(owner).into_iter().flatten() {
                    for (subject, flag) in self.projected_bounds(def) {
                        self.assume_decided(def, subject, flag);
                    }
                }
                self.assume_environment(owner);
                env = self.assumptions(owner);
                sized = match self.is_item_def(owner) {
                    true => self.sized_params(owner),
                    false => Vec::new(),
                };
            }
            let types = &self.out.types;
            if (targs.iter()).any(|&t| types.has_projections(t) && types.has_params(t)) {
                for t in &mut targs {
                    *t = self.normalize_assuming(*t, &env);
                }
            }
            let outer = self.out.records.member.replace(Some(owner));
            let given = Given {
                env: &env,
                sized: &sized,
                ..Given::default()
            };
            let failed = self.obligation_given(def, &targs, given);
            self.out.records.member.set(outer);
            match failed {
                Some(ARGUMENT_COPY) => return Err(self.error(file, at, NOMINAL_COPY)),
                Some(ARGUMENT_CLONE) => return Err(self.error(file, at, NOMINAL_CLONE)),
                Some(ARGUMENT_SIZED) => return Err(self.error(file, node, NOMINAL_SIZED)),
                _ => {}
            }
        }
        Ok(())
    }

    /// Checks an aggregate type use's arguments against the aggregate's
    /// built-in bounds (rustc's well-formedness of `S<A>`). Its
    /// user-trait predicates hold in `owner`'s environment.
    pub(super) fn nominal_obligation(
        &mut self,
        owner: u32,
        file: u32,
        node: NodeId,
        u: &super::elab::NominalUse,
    ) -> TResult<()> {
        self.obligation_at(owner, file, (node, node), u)
    }

    /// [`Cx::nominal_obligation`] of field `node` of aggregate `owner`.
    pub(super) fn field_obligation(
        &mut self,
        owner: u32,
        file: u32,
        node: NodeId,
        u: &super::elab::NominalUse,
    ) -> TResult<()> {
        // A union's are reported at the field.
        let at = match self.k.defs[owner as usize].kind {
            DefKind::Struct | DefKind::Enum => NodeId::from_index(self.k.defs[owner as usize].node),
            _ => node,
        };
        self.obligation_at(owner, file, (node, at), u)
    }

    /// [`Cx::nominal_obligation`], a trait the arguments do not implement
    /// reported at `at` (`bounds/nested/field-mut-ref`: the declaration a
    /// field is in; `bounds/nested/constant`: the initializer).
    pub(super) fn obligation_at(
        &mut self,
        owner: u32,
        file: u32,
        (node, at): (NodeId, NodeId),
        u: &super::elab::NominalUse,
    ) -> TResult<()> {
        let outer = self.out.records.member.replace(Some(owner));
        let held = self.nominal_held(owner, file, (node, at), u);
        self.out.records.member.set(outer);
        held
    }

    /// [`Cx::nominal_obligation`] under `owner`'s own clauses.
    fn nominal_held(
        &mut self,
        owner: u32,
        file: u32,
        (node, at): (NodeId, NodeId),
        u: &super::elab::NominalUse,
    ) -> TResult<()> {
        if u.projection != crate::names::NONE {
            return self.nominal_traits(owner, file, node, u);
        }
        let mut failed = self.obligation(u.def, &u.targs);
        // A member's sizing where clause (`where Self: Sized`) sizes its
        // parameter in the member's types (`-> Mapped<Self, F>`), and the
        // environment of a declaration decides its projections.
        if failed.is_some() && self.is_item_def(owner) {
            let sized = match failed {
                Some(ARGUMENT_SIZED) => self.sized_params(owner),
                _ => Vec::new(),
            };
            let env = match self.deferred_uses {
                None => self.assumptions(owner),
                Some(_) => Vec::new(),
            };
            if !sized.is_empty() || !env.is_empty() {
                let given = Given {
                    sized: &sized,
                    env: &env,
                    ..Given::default()
                };
                let targs = u.targs.iter().map(|&t| self.normalize_assuming(t, &env));
                let targs: Vec<TyId> = targs.collect();
                failed = self.obligation_given(u.def, &targs, given);
            }
        }
        // A declaration is well formed under its own and its owner's
        // clauses on composite subjects (`impl<T> Tr for P<Option<T>>
        // where Option<T>: Copy`), which are assumptions, of what they
        // normalize to as well, only once every predicate is recorded. So
        // is what its item bounds give (`I: Source<Item: Clone>`), and a
        // projection an impl defines what it stands for only once the
        // impls are indexed (`W<<u8 as Tr>::Out>` for `struct W<T: Copy>`),
        // which its size may need as well (`type Out: ?Sized`).
        let projected = |cx: &Self| (u.targs.iter()).any(|&t| cx.out.types.has_projections(t));
        let awaits = match failed {
            Some(ARGUMENT_SIZED) => self.deferred_uses.is_some() && projected(self),
            Some(ARGUMENT_COPY | ARGUMENT_CLONE) if self.deferred_uses.is_some() => {
                self.awaits_environment(&u.targs)
                    || projected(self)
                    || self.has_composite_clauses(owner)
            }
            _ => false,
        };
        if awaits {
            let deferred = (owner, file, (node, at), u.def, u.targs.clone());
            self.deferred_uses.get_or_insert_default().push(deferred);
            return self.nominal_traits(owner, file, at, u);
        }
        // A body's annotation reports its aggregates' built-in failures
        // late, at the written type ([`super::builtinwf`]).
        if let Some(message @ (ARGUMENT_COPY | ARGUMENT_CLONE)) = failed
            && let Some(later) = &mut self.body_builtins
        {
            later.push((u.node, message));
            return Ok(());
        }
        if matches!(failed, Some(ARGUMENT_COPY | ARGUMENT_CLONE))
            && let Some(deferred) = &mut self.deferred_nominals
        {
            deferred.push((file, at, u.def, u.targs.clone()));
            return Ok(());
        }
        match failed {
            Some(ARGUMENT_COPY) => Err(self.error(file, at, NOMINAL_COPY)),
            Some(ARGUMENT_CLONE) => Err(self.error(file, at, NOMINAL_CLONE)),
            Some(ARGUMENT_SIZED) => Err(self.error(file, node, NOMINAL_SIZED)),
            // A comparison trait bound (`struct S<T: Ord>`) fails as a
            // declared trait's, the reference's (a body's annotation
            // then has the body's message); a quantified where-clause
            // stays the trait obligation.
            Some(super::solve::UNPROVED)
                if self
                    .quantified_obligation(u.def, &u.targs, Given::default())
                    .is_none() =>
            {
                Err(self.error(file, at, super::declproof::NOMINAL_TRAIT))
            }
            Some(message) => Err(self.error(file, node, message)),
            None => self.nominal_traits(owner, file, at, u),
        }
    }

    /// Whether aggregate `def`'s use with arguments `args` in item
    /// `owner`'s signature still gives each implicitly sized parameter a
    /// sized argument once every aggregate's fields are complete (the
    /// signature was checked against reserved identities: `&P<B>` before
    /// `struct B { t: [u8] }` completed). A member's sizing where clause
    /// sizes its parameter, as at [`Cx::nominal_obligation`].
    pub(super) fn nominal_sizes_hold(&mut self, owner: u32, def: u32, args: &[TyId]) -> bool {
        let params: Vec<(u32, TyId)> = self
            .params_of(def)
            .iter()
            .map(|p| (p.def, p.term))
            .collect();
        let mut needs: Vec<TyId> = Vec::new();
        for (&(pdef, term), &arg) in params.iter().zip(args) {
            if matches!(self.out.types.kind(term), TyKind::Param { .. })
                && !self.out.types.is_unsized_param(pdef)
            {
                needs.push(arg);
            }
        }
        // Its composite where-clauses requiring Sized under the arguments
        // (`U<[u8]>` for `struct U<T: ?Sized> where S<T>: Sized`; a
        // signature's immediate check runs before they are recorded).
        for (subject, flag) in self
            .out
            .records
            .fn_bounds
            .get(&def)
            .cloned()
            .unwrap_or_default()
        {
            if flag & SIZED_BOUND != 0 && self.out.types.has_params(subject) {
                needs.push(self.out.types.subst(
                    subject,
                    Subst {
                        regions: None,
                        types: args,
                    },
                ));
            }
        }
        let mut sized: Option<Vec<u32>> = None;
        for arg in needs {
            let arg = self.normalize_in(arg, None);
            if self
                .missing_trait_given(arg, SIZED_BOUND, Given::default())
                .is_none()
            {
                continue;
            }
            let sized = &*sized.get_or_insert_with(|| {
                if self.is_item_def(owner) {
                    self.sized_params(owner)
                } else {
                    Vec::new()
                }
            });
            let given = Given {
                sized,
                ..Given::default()
            };
            if self.missing_trait_given(arg, SIZED_BOUND, given).is_none() {
                continue;
            }
            let normal = match self.out.types.has_projections(arg) {
                true => self.normal_field(owner, arg),
                false => arg,
            };
            if normal == arg || (self.missing_trait_given(normal, SIZED_BOUND, given)).is_some() {
                return false;
            }
        }
        true
    }

    /// Checks the aggregate uses of field types (rustc's well-formedness
    /// of each field type), in declaration order.
    pub(super) fn check_field_uses(&mut self) -> TResult<()> {
        let mut sizes = std::mem::take(&mut self.field_sizes).into_iter().peekable();
        for (at, (owner, file, node, u)) in
            std::mem::take(&mut self.field_uses).into_iter().enumerate()
        {
            // A field's size after its own uses, before the next field's.
            while let Some(size) = sizes.next_if(|s| s.after as usize <= at) {
                self.field_size(size)?;
            }
            let checked = self.field_obligation(owner, file, NodeId::from_index(node), &u);
            // The semantic view records an aggregate's projected built-in
            // where-clauses late ([`Cx::late_adt_wheres`]); a use that
            // fails without them is checked again once they are.
            if checked.is_err() && self.late_wheres.contains_key(&owner) {
                self.late_field_uses
                    .entry(owner)
                    .or_default()
                    .push((owner, file, node, u));
                continue;
            }
            checked?;
        }
        for size in sizes {
            self.field_size(size)?;
        }
        Ok(())
    }

    /// [`Cx::nominal_obligation`] of a body's use `u`, whose failing trait
    /// obligation has the body's message: an ordinary obligation's for
    /// another crate's type (`derive-crate-roots`).
    pub(super) fn body_obligation(
        &mut self,
        owner: u32,
        file: u32,
        node: NodeId,
        u: &super::elab::NominalUse,
    ) -> TResult<()> {
        use super::declproof::{NOMINAL_BODY, NOMINAL_QUANTIFIED, NOMINAL_TRAIT};
        let Err(e) = self.nominal_obligation(owner, file, node, u) else {
            return Ok(());
        };
        let message = match e.message {
            NOMINAL_TRAIT if self.k.imported.contains(u.def) => super::solve::UNPROVED,
            // A declared associated equality is reported first.
            NOMINAL_TRAIT if self.use_equality_fails(owner, file, node, u)? => super::INCOMPATIBLE,
            NOMINAL_TRAIT => NOMINAL_BODY,
            NOMINAL_QUANTIFIED => super::solve::UNPROVED,
            message => return Err(TypeError { message, ..e }),
        };
        // An annotation's is reported late, as its built-in failures are.
        if let Some(later) = &mut self.body_builtins {
            later.push((u.node, message));
            return Ok(());
        }
        // An annotation's own aggregate is named, not what it lies in.
        match u.node {
            crate::names::NONE => Err(TypeError { message, ..e }),
            at => Err(self.error(file, NodeId::from_index(at), message)),
        }
    }

    /// Checks the aggregate uses `lower` collected of a body annotation at
    /// `node`: the lifetime requirements its trait proofs carry between
    /// `owner`'s own lifetimes are the body's (checks them).
    ///
    /// Writing a closure's input or result does not prove its aggregates'
    /// bounds there, whose lifetimes the uses of such a value pay (`|_:
    /// Slot<'a, u8>| {}` with `struct Slot<'a, T: Valid<'a>>` and `impl
    /// Valid<'static> for u8` holds until it is given to a function); its
    /// projections normalize there.
    pub(super) fn check_body_uses(
        &mut self,
        owner: u32,
        lower: &mut Lower<'_>,
        file: u32,
        node: NodeId,
    ) -> TResult<()> {
        let uses = lower.nominal.take().unwrap_or_default();
        if uses.is_empty() || self.proofs.needs.is_some() {
            return (uses.iter()).try_for_each(|u| self.body_obligation(owner, file, node, u));
        }
        use super::declregions::{IMPL_OUTLIVES, RNode, chained};
        self.proofs.needs = Some(Vec::new());
        self.proofs.annotation = true;
        // A family application under function pointer binders owes its
        // contract at its projection, against the owner's assumptions
        // (the reference: `callable-formation/outer-debt`).
        let mut binder = Vec::new();
        let mut checked = Ok(());
        // What a projection or an impl's own outlives predicate requires is
        // blamed where it is written, as a type's is; an aggregate's bound
        // that equates lifetimes at the body.
        for u in uses {
            let before = self.proofs.needs.as_ref().map_or(0, Vec::len);
            checked = self.body_obligation(owner, file, node, &u);
            if checked.is_err() {
                break;
            }
            if let Some(needs) = self
                .proofs
                .needs
                .as_mut()
                .filter(|_| u.binders > 0 && u.projection != crate::names::NONE)
            {
                let (owed, kept): (Vec<_>, Vec<_>) =
                    needs.drain(before..).partition(|n| n.deferred);
                needs.extend(kept);
                binder.extend(owed.into_iter().map(|n| super::declregions::Need {
                    deferred: false,
                    ..n
                }));
            }
            if lower.closure
                && u.projection == NONE
                && let Some(needs) = self.proofs.needs.as_mut()
                && needs.len() > before
            {
                needs.truncate(before);
                self.closure_bounds.insert(owner, ());
            }
            let written = [u.projection, u.node].into_iter().find(|&n| n != NONE);
            for n in self.proofs.needs.iter_mut().flat_map(|n| &mut n[before..]) {
                let own = u.projection != NONE || n.message == IMPL_OUTLIVES;
                n.node = match n.long {
                    RNode::Region(_) if !own => NONE,
                    _ => written.unwrap_or(node.index()),
                };
            }
        }
        let needs = self.proofs.needs.take().unwrap_or_default();
        self.proofs.annotation = false;
        checked?;
        self.check_needs(owner, &binder)?;
        // Their own lifetimes (no use slots), and a type without other
        // regions outliving one (an impl's `T: 'a`).
        let types = &self.out.types;
        let named = |n: RNode| match n {
            RNode::Region(r) => (r.as_var().is_none()).then_some(n),
            RNode::Param(t) => (!types.has_regions(t)).then_some(n),
            RNode::Held(_) => None,
        };
        let mut kept = Vec::new();
        for n in &*chained(&needs) {
            if let (Some(long), Some(RNode::Region(short))) = (named(n.long), named(n.short)) {
                kept.push((long, short, n.node));
            }
        }
        if !kept.is_empty() {
            self.out.body_needs.entry(owner).or_default().extend(kept);
        }
        Ok(())
    }

    /// Rejects a type parameter default without parameters that fails the
    /// parameter's own built-in bounds.
    pub(super) fn check_default_bounds(
        &mut self,
        pdef: u32,
        default: TyId,
        node: NodeId,
        file: u32,
    ) -> TResult<()> {
        let need = self
            .out
            .records
            .param_bounds
            .get(&pdef)
            .copied()
            .unwrap_or(0)
            & super::adt::IMPL_BUILTINS;
        // A `no_core` crate's bounds are its source traits', which the
        // default predicates prove by selection (alloc's `A: Allocator
        // + Clone = Global` over a derived source `Clone`).
        if need == 0 || self.k.no_core || self.out.types.has_params(default) {
            return Ok(());
        }
        match self.missing_trait(default, need) {
            Some(_) => Err(self.error(file, node, DEFAULT_BOUND)),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::regions_match;
    use crate::types::quantified::QDEPTH;
    use crate::types::ty::{List, Region, TyKind, Types, U8};

    #[test]
    fn regions_match_enforces_repeated_bound_slot_identity() {
        let mut types = Types::new();
        let c = Region::bound(0, 0);
        let q = Region::bound(QDEPTH, 0);
        let ra = Region::bound(0, 0);
        let rb = Region::bound(0, 1);

        // `for<'c> W<'c, 'c>` vs `W<'a, 'b>` and `W<'a, 'a>`
        let args_cc = types.intern_list(&[c.raw(), c.raw()]);
        let args_ab = types.intern_list(&[ra.raw(), rb.raw()]);
        let args_aa = types.intern_list(&[ra.raw(), ra.raw()]);
        let w_cc = types.intern(TyKind::Adt {
            def: 1,
            args: args_cc,
            targs: List::EMPTY,
        });
        let w_ab = types.intern(TyKind::Adt {
            def: 1,
            args: args_ab,
            targs: List::EMPTY,
        });
        let w_aa = types.intern(TyKind::Adt {
            def: 1,
            args: args_aa,
            targs: List::EMPTY,
        });
        assert!(!regions_match(&types, (w_cc, w_ab), &[], &[], true));
        assert!(regions_match(&types, (w_cc, w_aa), &[], &[], true));
        // Equivalent regions in `reps` (`'b` -> `'a`) still match.
        assert!(regions_match(&types, (w_cc, w_ab), &[(rb, ra)], &[], true));

        // Nested projection + reference sharing one `QDEPTH` slot:
        // `for<'c> (&'c u8, <u8 as Tr<'c>>::Out)`
        let q_list = types.intern_list(&[q.raw()]);
        let a_list = types.intern_list(&[ra.raw()]);
        let b_list = types.intern_list(&[rb.raw()]);
        let u8_list = types.intern_list(&[U8]);
        let ref_q = types.intern(TyKind::Reference {
            mutable: false,
            region: q,
            referent: U8,
        });
        let ref_a = types.intern(TyKind::Reference {
            mutable: false,
            region: ra,
            referent: U8,
        });
        let proj_q = types.intern(TyKind::Projection {
            def: 2,
            owner: 3,
            args: q_list,
            targs: u8_list,
        });
        let proj_a = types.intern(TyKind::Projection {
            def: 2,
            owner: 3,
            args: a_list,
            targs: u8_list,
        });
        let proj_b = types.intern(TyKind::Projection {
            def: 2,
            owner: 3,
            args: b_list,
            targs: u8_list,
        });
        let pat = types.tuple(&[ref_q, proj_q]);
        let same = types.tuple(&[ref_a, proj_a]);
        let diff = types.tuple(&[ref_a, proj_b]);
        assert!(regions_match(&types, (pat, same), &[], &[], false));
        assert!(!regions_match(&types, (pat, diff), &[], &[], false));
    }
}
