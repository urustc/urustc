//! Copy classification, once per canonical type.
//!
//! Scalars, `!`, function items and pointers, raw pointers and shared
//! references are Copy by their builtin rules; mutable references, `str`
//! and slices are not. A pointer or reference is classified without
//! visiting its referent. Tuples and arrays (length zero included) are
//! Copy when their elements are, and a nominal type when it derives Copy
//! (checked the derive's field obligations). Layout and size never make
//! a type Copy.
//!
//! The table covers every type interned when a phase starts, most of which
//! only a library's declarations name, and classifies one, with the types it
//! owes Copy to, when a body first asks. A type interned later falls back to
//! the uncached walk.

use crate::types::Typed;
use crate::types::adt::{COPY, FREE_ARGS};
use crate::types::ty::{self, TyId, TyKind};
use std::cell::Cell;

/// Whether each canonical type is Copy, once asked.
#[derive(Default)]
pub struct CopyTable {
    states: Vec<Cell<State>>,
    /// Whether the crate declares a union, whose fields share its move
    /// path ([`CopyTable::is_union`]).
    unions: bool,
}

/// What the table knows of a type.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Unknown,
    /// Waiting for a type it owes Copy to.
    Open,
    Moves,
    Copies,
}

impl CopyTable {
    pub fn new(typed: &Typed) -> CopyTable {
        CopyTable {
            states: vec![Cell::new(State::Unknown); typed.types.len()],
            unions: typed.adts.adts.iter().any(|a| a.is_union),
        }
    }

    /// Whether `t` of the table is Copy by the facts every body shares.
    fn shared(&self, typed: &Typed, t: TyId) -> bool {
        match self.states[t as usize].get() {
            State::Copies => true,
            State::Moves => false,
            State::Unknown | State::Open => self.decide(typed, t),
        }
    }

    /// Classifies `t` and what it owes Copy to, each once.
    fn decide(&self, typed: &Typed, t: TyId) -> bool {
        // A member's own clauses are no fact of the crate's.
        let outer = typed.adts.enter_within_shared();
        let mut work = vec![t];
        let mut copy = false;
        while let Some(&t) = work.last() {
            let state = &self.states[t as usize];
            copy = state.get() == State::Copies;
            if matches!(state.get(), State::Unknown | State::Open) {
                let known = work.len();
                copy = self.classify(typed, t, &mut work);
                if work.len() > known {
                    state.set(State::Open);
                    continue;
                }
                state.set(if copy { State::Copies } else { State::Moves });
            }
            work.pop();
        }
        typed.adts.reenter(outer);
        copy
    }

    /// Whether `t` is Copy, taking the types it owes Copy to as Copy when
    /// they are not known: these are added to `work`, and its answer waits
    /// for theirs.
    fn classify(&self, typed: &Typed, t: TyId, work: &mut Vec<TyId>) -> bool {
        let (types, adts) = (&typed.types, &typed.adts);
        let mut element = |e: TyId| match self.states.get(e as usize).map(Cell::get) {
            Some(State::Copies) => true,
            Some(State::Moves) => false,
            Some(State::Unknown) => {
                work.push(e);
                true
            }
            // One that owes itself, or was interned since.
            Some(State::Open) | None => adts.is_copy(types, e),
        };
        let copy = match types.kind(t) {
            TyKind::Never
            | TyKind::Pointer { .. }
            | TyKind::Function { .. }
            | TyKind::FnItem { .. } => true,
            TyKind::Prim(_) => t != ty::STR,
            TyKind::Reference { mutable, .. } => !mutable,
            TyKind::Slice(_) | TyKind::Dynamic { .. } | TyKind::Foreign { .. } => false,
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => element(elem),
            // A pattern type is Copy when its base is.
            TyKind::Pattern { base, .. } => element(base),
            TyKind::Tuple(list) => types.list(list).iter().all(|&e| element(e)),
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
                                element(e)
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
                let owed = |(at, &e): (usize, &TyId)| !adts.owed_args(def, at) || element(e);
                derives & COPY != 0
                    && (derives & FREE_ARGS != 0 || types.list(targs).iter().enumerate().all(owed))
            }
            TyKind::Param { def, .. } => adts.param_bound(def) & COPY != 0,
            // A rigid projection is Copy by its declaration's result
            // bounds or an assumption, as a parameter is.
            TyKind::Projection { def, .. } => adts.projection_bits(def) & COPY != 0,
            // An opaque type is Copy by its bounds.
            TyKind::Opaque { id, .. } => adts
                .opaque_bits
                .get(id as usize)
                .is_some_and(|&b| b & COPY != 0),
            TyKind::ConstParam { .. } | TyKind::ConstValue { .. } => true,
            // A closure by its environment's fields.
            TyKind::Closure { id, targs, .. } => match types.closure_env(id, targs) {
                Some(fields) if types.closures[id as usize].copies() => {
                    fields.iter().all(|&e| element(e))
                }
                _ => false,
            },
        };
        // A composite subject may be assumed Copy; its parts' assumptions
        // are in their answers already.
        copy || adts.assumes_copy(types, t)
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

    /// Whether `t` is a union type.
    pub fn is_union(&self, typed: &Typed, t: TyId) -> bool {
        let adts = &typed.adts;
        self.unions
            && adts
                .of_ty(&typed.types, t)
                .is_some_and(|a| adts.adts[a as usize].is_union)
    }

    /// Whether values of `t` are Copy.
    pub fn is_copy(&self, typed: &Typed, t: TyId) -> bool {
        if (t as usize) < self.states.len() {
            let copy = self.shared(typed, t);
            // A member body's own bounds on its owner's parameters are
            // not in the table.
            if copy || !typed.adts.in_bounded_body() {
                return copy;
            }
        }
        typed.adts.is_copy(&typed.types, t)
    }
}
