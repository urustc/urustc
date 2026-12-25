//! Type identities: the 128-bit hash a `type_id::<T>()` call yields for
//! `TypeId`, over a concrete type's structure in either type table (a
//! body's or an instance identity's, [`crate::regions`]).
//!
//! The hash is FNV-1a over each node's variant, its scalar fields and its
//! parts. Free regions are omitted and bound ones kept by binder depth
//! and index, with each function pointer's and object's binder count, as
//! rustc's identity keeps its bound regions (`for<'a> fn(&'a u8)` is not
//! `fn(&'static u8)`). Definitions, closures and constants are their
//! numbers in the compiling crate: one identity per type within a
//! compilation (rustc's is also stable across crates).
//!
//! A source core that compiles its concrete functions for its clients
//! ([`crate::metadata::PROVIDING_PROFILE`]) shares identities with them
//! ([`Scope`]): there a nominal type, function item, extern type and
//! object trait is its defining crate's identity word and its number in
//! that crate ([`crate::metadata::numbers`]), a closure its function's number
//! and that word with its place among the function's closures folded in, and a
//! const value its bits. An object's equalities and auto
//! traits, which the compiling crate lists by its own numbers, are taken in
//! the order of those words.

use super::Typed;
use super::ty::{List, Region, TyId, TyKind, Types};
use crate::names::{Crate, DefKind, NONE};

/// How definitions enter an identity: the compiling crate, and whether
/// its identities are shared across units.
#[derive(Clone, Copy)]
pub struct Scope<'a> {
    k: &'a Crate,
    typed: &'a Typed,
    /// A providing source core's unit, or a client of one.
    shared: bool,
}

impl<'a> Scope<'a> {
    pub fn new(k: &'a Crate, typed: &'a Typed) -> Scope<'a> {
        let shared = typed.identity_word != 0 || k.imported.shares_identities();
        Scope { k, typed, shared }
    }

    /// Definition `def`'s words. Shared, a providing core's definition
    /// is its number in that crate and the crate's identity word, in its
    /// unit and its clients' alike, and a variant its enum's with its
    /// name folded into the crate word (its value and type definitions
    /// are one declaration to a client); any other is its number in the
    /// compiling crate and zero.
    fn def(&self, def: u32) -> [u32; 2] {
        if !self.shared || def == NONE {
            return [def, 0];
        }
        if let Some(words) = self.k.imported.identity(def) {
            return words;
        }
        let own = self.typed.identity_word;
        if own == 0 || self.k.imported.contains(def) {
            return [def, 0];
        }
        let d = &self.k.defs[def as usize];
        let adts = &self.typed.adts;
        if d.kind == DefKind::Variant
            && let Some(&variant) = adts.variant_of.get(&def)
            && let adt = adts.variants[variant as usize].adt
            && let TyKind::Adt { def: owner, .. } =
                self.typed.types.kind(adts.adts[adt as usize].ty)
        {
            let name = self.k.name(d.name);
            let word = crate::metadata::import::variant_word(own, name);
            return [self.number(owner), word];
        }
        [self.number(def), own]
    }

    /// The number of the providing crate's own definition `def`.
    fn number(&self, def: u32) -> u32 {
        let declarations = self.typed.declarations.as_ref();
        declarations.map_or(def, |declarations| declarations.number(def))
    }

    /// Closure `id`'s words: its number in the compiling crate, or shared,
    /// its function's, the crate word with the closure's place in the
    /// function folded in.
    fn closure(&self, id: u32) -> [u32; 2] {
        if !self.shared {
            return [id, 0];
        }
        let rec = &self.typed.closures.recs[id as usize];
        let [number, krate] = self.def(rec.def);
        [
            number,
            crate::metadata::import::closure_word(krate, rec.index),
        ]
    }
}

const OFFSET: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
const PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;

/// `t`'s identity hash in `types`.
pub fn identity_hash(types: &Types, t: TyId, scope: Scope<'_>) -> u128 {
    let mut hash = OFFSET;
    fold(types, t, &mut hash, scope);
    hash
}

fn word(hash: &mut u128, w: u32) {
    for b in w.to_le_bytes() {
        *hash = (*hash ^ u128::from(b)).wrapping_mul(PRIME);
    }
}

/// A region's word: a bound region's depth and index, else none.
fn region(hash: &mut u128, r: Region) {
    match r.as_bound() {
        Some((depth, index)) => {
            word(hash, 1 + depth);
            word(hash, index);
        }
        None => word(hash, 0),
    }
}

fn regions(types: &Types, hash: &mut u128, args: List) {
    for &r in types.list(args) {
        region(hash, Region::from_raw(r));
    }
}

/// Folds the object type over `shape`, `args` and `targs` as every crate
/// that names it does: each list and the lists' lengths, the equalities (each
/// with its value) and the auto traits in the order of their identities.
fn shared_object(
    types: &Types,
    (shape, args, targs): (List, List, List),
    hash: &mut u128,
    scope: Scope<'_>,
) {
    let shape = types.dyn_shape(shape);
    let (targs, values) = types
        .list(targs)
        .split_at(types.list(targs).len() - shape.assoc.len());
    let lengths = [targs.len(), values.len(), shape.autos.len()].map(|n| n as u32);
    [OBJECT, shape.binders]
        .into_iter()
        .chain(scope.def(shape.principal))
        .chain(lengths)
        .for_each(|w| word(hash, w));
    regions(types, hash, args);
    for &t in targs {
        fold(types, t, hash, scope);
    }
    let mut equalities: Vec<([u32; 2], TyId)> = (shape.assoc.iter())
        .map(|&def| scope.def(def))
        .zip(values.iter().copied())
        .collect();
    equalities.sort_unstable_by_key(|e| e.0);
    for (def, value) in equalities {
        def.into_iter().for_each(|w| word(hash, w));
        fold(types, value, hash, scope);
    }
    let mut autos: Vec<[u32; 2]> = shape.autos.iter().map(|&def| scope.def(def)).collect();
    autos.sort_unstable();
    autos.into_iter().flatten().for_each(|w| word(hash, w));
}

/// An object type's variant ordinal.
const OBJECT: u32 = 17;

/// Folds `t`'s structure into `hash`: its variant's ordinal, its scalar
/// words, its regions, then its parts.
fn fold(types: &Types, t: TyId, hash: &mut u128, scope: Scope<'_>) {
    let kind = types.kind(t);
    let shared = scope.shared;
    if let TyKind::Dynamic {
        shape, args, targs, ..
    } = kind
        && shared
    {
        return shared_object(types, (shape, args, targs), hash, scope);
    }
    let (tag, words, items): (u32, [u32; 3], &[TyId]) = match kind {
        TyKind::Never => (0, [0; 3], &[]),
        TyKind::Tuple(items) => (1, [0; 3], types.list(items)),
        TyKind::Prim(p) => (2, [u32::from(p), 0, 0], &[]),
        TyKind::Array { len_lo, len_hi, .. } => (3, [len_lo, len_hi, 0], &[]),
        TyKind::Slice(_) => (4, [0; 3], &[]),
        TyKind::Pointer { mutable, .. } => (5, [u32::from(mutable), 0, 0], &[]),
        TyKind::Reference { mutable, .. } => (6, [u32::from(mutable), 0, 0], &[]),
        TyKind::Function {
            binders,
            is_unsafe,
            c_abi,
            params,
            ..
        } => (
            7,
            [u32::from(binders), u32::from(is_unsafe), c_abi as u32],
            types.list(params),
        ),
        TyKind::FnItem { def, targs, .. } => {
            let [number, krate] = scope.def(def);
            (8, [number, krate, 0], types.list(targs))
        }
        TyKind::Adt { def, targs, .. } => {
            let [number, krate] = scope.def(def);
            (9, [number, krate, 0], types.list(targs))
        }
        TyKind::Param { def, index } => (10, [def, index, 0], &[]),
        TyKind::ConstParam { def, index, .. } => (11, [def, index, 0], &[]),
        TyKind::ConstValue { value, .. } if shared => {
            let bits = types.value(value);
            let low = [0, 1, 2].map(|w| (bits >> (32 * w)) as u32);
            word(hash, (bits >> 96) as u32);
            (12, low, &[])
        }
        TyKind::ConstValue { value, .. } => (12, [value, 0, 0], &[]),
        TyKind::ArrayN { .. } => (13, [0; 3], &[]),
        TyKind::Projection {
            def, owner, targs, ..
        } => (14, [def, owner, 0], types.list(targs)),
        TyKind::Opaque { id, targs, .. } => (15, [id, 0, 0], types.list(targs)),
        TyKind::Closure { id, targs, .. } => {
            let [number, krate] = scope.closure(id);
            (16, [number, krate, 0], types.list(targs))
        }
        TyKind::Dynamic { shape, targs, .. } => (
            OBJECT,
            [types.list(shape).len() as u32, 0, 0],
            types.list(targs),
        ),
        TyKind::Foreign { def } => {
            let [number, krate] = scope.def(def);
            (18, [number, krate, 0], &[])
        }
        TyKind::Pattern { pat, .. } => (19, [pat, 0, 0], &[]),
    };
    word(hash, tag);
    words.into_iter().for_each(|w| word(hash, w));
    match kind {
        TyKind::Reference { region: r, .. } => region(hash, r),
        TyKind::Adt { args, .. } => regions(types, hash, args),
        // An object's identity words (its principal, binder count,
        // equalities and auto traits) and its principal's lifetimes.
        TyKind::Dynamic { shape, args, .. } => {
            types.list(shape).iter().for_each(|&w| word(hash, w));
            regions(types, hash, args);
        }
        _ => {}
    }
    word(hash, items.len() as u32);
    for &item in items {
        fold(types, item, hash, scope);
    }
    // The element, pointee, referent, length, result or base last.
    let inner: &[TyId] = match kind {
        TyKind::Array { elem, .. } | TyKind::Slice(elem) => &[elem],
        TyKind::ArrayN { elem, len } => &[elem, len],
        TyKind::Pointer { pointee, .. } => &[pointee],
        TyKind::Reference { referent, .. } => &[referent],
        TyKind::Function { result, .. } => &[result],
        TyKind::ConstParam { ty, .. } | TyKind::ConstValue { ty, .. } => &[ty],
        TyKind::Pattern { base, .. } => &[base],
        _ => &[],
    };
    for &item in inner {
        fold(types, item, hash, scope);
    }
}
