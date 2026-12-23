//! Copy classification (PA14), once per canonical type.
//!
//! Scalars, `!`, function items and pointers, raw pointers and shared
//! references are Copy by their builtin rules; mutable references, `str`
//! and slices are not. A pointer or reference is classified without
//! visiting its referent. Tuples and arrays (length zero included) are
//! Copy when their elements are, and a nominal type when it derives Copy
//! (PA9 checked the derive's field obligations). Layout and size never
//! make a type Copy.
//!
//! The table classifies every type interned when the ownership phase
//! starts in one pass in ID order: a tuple's or array's elements are
//! interned before it, so each composite reads its elements' bits. A type
//! interned later, or an element with a later ID, falls back to the
//! uncached walk.

use crate::types::Typed;
use crate::types::adt::{COPY, FREE_ARGS};
use crate::types::ty::{self, TyId, TyKind};

/// One Copy bit per canonical type.
#[derive(Default)]
pub struct CopyTable {
    bits: Vec<u64>,
    len: usize,
    /// Whether the crate declares a union (PA27), whose fields share its
    /// move path ([`CopyTable::is_union`]).
    unions: bool,
}

impl CopyTable {
    pub fn new(typed: &Typed) -> CopyTable {
        let (types, adts) = (&typed.types, &typed.adts);
        let len = types.len();
        let mut table = CopyTable {
            bits: vec![0; len.div_ceil(64)],
            len: 0,
            unions: adts.adts.iter().any(|a| a.is_union),
        };
        // A member's own clauses are no fact of the crate's.
        adts.enter_shared();
        for t in 0..len as TyId {
            let element = |table: &CopyTable, e: TyId| {
                if e < t {
                    table.bit(e)
                } else {
                    adts.is_copy(types, e)
                }
            };
            let copy = match types.kind(t) {
                TyKind::Never
                | TyKind::Pointer { .. }
                | TyKind::Function { .. }
                | TyKind::FnItem { .. } => true,
                TyKind::Prim(_) => t != ty::STR,
                TyKind::Reference { mutable, .. } => !mutable,
                TyKind::Slice(_) | TyKind::Dynamic { .. } | TyKind::Foreign { .. } => false,
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => element(&table, elem),
                // A pattern type is Copy when its base is (PA31).
                TyKind::Pattern { base, .. } => element(&table, base),
                TyKind::Tuple(list) => types.list(list).iter().all(|&e| element(&table, e)),
                // A derived Copy holds when its type arguments are Copy
                // (a source core's impl's: those it bounds, [`crate::
                // types::adt::Adts::owed_args`]; core's `impl<T: ?Sized,
                // const VARIANT: u32, const FIELD: u32> Copy for
                // FieldRepresentingType<T, VARIANT, FIELD>` owes no `T`).
                // An aggregate whose impls a mask cannot state takes a
                // matching impl's (alloc's `Copy for NodeRef<Immut<'a>,
                // K, V, Type>`, [`crate::types::adt::Adts::template_owes`]).
                TyKind::Adt { .. } if adts.denies_copy(t) => false,
                TyKind::Adt { def, .. }
                    if adts
                        .of_def
                        .get(&def)
                        .is_some_and(|a| adts.builtin_templates.contains_key(a)) =>
                {
                    let adt = adts.of_def[&def];
                    let owes = adts.template_owes(types, adt, t, COPY);
                    adts.adts[adt as usize].derives & COPY != 0
                        && owes.iter().any(|owed| {
                            owed.iter().all(|&(e, need)| {
                                if need & COPY != 0 {
                                    element(&table, e)
                                } else {
                                    adts.implements(types, e, need)
                                }
                            })
                        })
                }
                TyKind::Adt { def, targs, .. } => {
                    let derives = adts
                        .of_def
                        .get(&def)
                        .map_or(0, |&a| adts.adts[a as usize].derives);
                    let owed =
                        |(at, &e): (usize, &TyId)| !adts.owed_args(def, at) || element(&table, e);
                    derives & COPY != 0
                        && (derives & FREE_ARGS != 0
                            || types.list(targs).iter().enumerate().all(owed))
                }
                TyKind::Param { def, .. } => adts.param_bound(def) & COPY != 0,
                // A rigid projection is Copy by its declaration's result
                // bounds (PA20) or an assumption, as a parameter is.
                TyKind::Projection { def, .. } => adts.projection_bits(def) & COPY != 0,
                // An opaque type is Copy by its bounds (PA21).
                TyKind::Opaque { id, .. } => adts
                    .opaque_bits
                    .get(id as usize)
                    .is_some_and(|&b| b & COPY != 0),
                TyKind::ConstParam { .. } | TyKind::ConstValue { .. } => true,
                // A closure by its environment's fields (PA24).
                TyKind::Closure { id, targs, .. } => match types.closure_env(id, targs) {
                    Some(fields) if types.closures[id as usize].copies() => {
                        fields.iter().all(|&e| element(&table, e))
                    }
                    _ => false,
                },
            };
            // A composite subject may be assumed Copy (PA18); its parts'
            // assumptions are in their bits already.
            let copy = copy || adts.assumes_copy(types, t);
            if copy {
                table.bits[t as usize / 64] |= 1 << (t % 64);
            }
        }
        adts.enter_body(crate::names::NONE);
        table.len = len;
        table
    }

    fn bit(&self, t: TyId) -> bool {
        self.bits[t as usize / 64] & (1 << (t % 64)) != 0
    }

    /// Counts the aggregates from record `from`, declared since the
    /// table was made (an imported body's, decoded when an instance
    /// demanded it): a union among them is the crate's.
    pub fn note_unions(&mut self, typed: &Typed, from: usize) {
        self.unions |= typed.adts.adts[from..].iter().any(|a| a.is_union);
    }

    /// Whether the crate declares a union.
    pub fn unions(&self) -> bool {
        self.unions
    }

    /// Whether `t` is a union type (PA27).
    pub fn is_union(&self, typed: &Typed, t: TyId) -> bool {
        let adts = &typed.adts;
        self.unions
            && adts
                .of_ty(&typed.types, t)
                .is_some_and(|a| adts.adts[a as usize].is_union)
    }

    /// Whether values of `t` are Copy.
    pub fn is_copy(&self, typed: &Typed, t: TyId) -> bool {
        if (t as usize) < self.len && (self.bit(t) || !typed.adts.in_bounded_body()) {
            self.bit(t)
        } else {
            // A member body's own bounds on its owner's parameters
            // (PA19) are not in the table.
            typed.adts.is_copy(&typed.types, t)
        }
    }
}
