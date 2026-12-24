//! What selection found for settled applications, whose types name no
//! parameter, region, projection, opaque type or closure. No environment
//! and no use changes these answers, so the crate finds each once (rustc's
//! evaluation and projection caches): the trait goals that hold, and the
//! normal forms of associated types. `typenum`'s integers ask for each
//! hundreds of times.
//!
//! The answers name interned types and lists, so they are part of the type
//! table: a rollback forgets those that name something it forgets.

use super::Typed;
use super::traits::TraitRef;
use super::ty::{List, TyId, Types};
use crate::names::FxMap;

/// How far the proof of a goal looked at the lifetime conditions of what it
/// used, the least first. A goal's settled types do not show them: `u8: C`
/// may lean on `for<'a> <u8 as A<'a>>::Out: B<'a>`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lifetimes {
    /// Not at all: a body's solver, whose types have none, and a proof that
    /// records no requirement.
    Ignored,
    /// As a declaration's proof does.
    Declared,
    /// As the proof of a use does, whose own lifetimes are slots.
    Used,
}

#[derive(Clone, Copy)]
enum Answer {
    /// The goal holds.
    Holds(Lifetimes),
    /// The normal form of an associated type.
    Is(TyId),
}

#[derive(Default)]
pub struct Settled {
    /// Whether answers are kept: once the crate's impls and predicates are
    /// recorded, and not in a view that lists what each selection interns.
    pub(super) kept: bool,
    /// Whether the crate's instances are formed ([`Typed::form_instances`]).
    pub(super) instances: bool,
    /// By a trait and its goal's types, or an associated type and its trait
    /// application's.
    known: FxMap<(u32, List), Answer>,
    /// The keys, in the order they were added.
    order: Vec<(u32, List)>,
}

impl Settled {
    fn add(&mut self, key: (u32, List), answer: Answer) {
        if self.known.insert(key, answer).is_none() {
            self.order.push(key);
        }
    }

    pub(super) fn mark(&self) -> usize {
        self.order.len()
    }

    /// Forgets the answers added since `mark` that name a type or list past
    /// the extents `kinds` and `lists`.
    pub(super) fn rollback(&mut self, mark: usize, kinds: usize, lists: usize) {
        let mut kept = mark;
        for at in mark..self.order.len() {
            let key = self.order[at];
            let stays = match self.known[&key] {
                Answer::Holds(_) => true,
                Answer::Is(value) => (value as usize) < kinds,
            };
            if stays && (key.1.0 as usize) < lists {
                self.order[kept] = key;
                kept += 1;
            } else {
                self.known.remove(&key);
            }
        }
        self.order.truncate(kept);
    }
}

impl Typed {
    /// Says whether the crate's instances are being formed. Every body is
    /// typed then, so that closures are settled, and the lifetimes that are
    /// left are bound in a type itself, as a function item's are.
    pub fn form_instances(&mut self, forming: bool) {
        self.concrete_outputs = forming;
        self.types.settled.instances = forming;
    }
}

impl Types {
    /// Whether every type of `items` is settled.
    pub fn are_settled(&self, items: &[TyId]) -> bool {
        items.iter().all(|&t| self.is_settled(t))
    }

    /// Whether the goal that trait `def` applies to `items` is settled and
    /// known to hold, by a proof that looked at lifetimes as far as `far`.
    pub fn is_known(&self, def: u32, items: &[TyId], far: Lifetimes) -> bool {
        let answer = match self.are_settled(items) {
            true => (self.find_list(items)).and_then(|l| self.settled.known.get(&(def, l))),
            false => None,
        };
        matches!(answer, Some(&Answer::Holds(known)) if known >= far)
    }

    /// Records that a goal of settled types holds.
    pub fn set_known(&mut self, def: u32, items: &[TyId], far: Lifetimes) {
        if self.settled.kept && !self.is_known(def, items, far) {
            let list = self.intern_list(items);
            self.settled.add((def, list), Answer::Holds(far));
        }
    }

    /// The normal form found for associated type `def` of the settled
    /// application `targs`.
    pub fn known_value(&self, def: u32, targs: List) -> Option<TyId> {
        match self.settled.known.get(&(def, targs)) {
            Some(&Answer::Is(value)) => Some(value),
            _ => None,
        }
    }

    /// Records the normal form of [`Types::known_value`].
    pub fn set_known_value(&mut self, def: u32, targs: List, value: TyId) {
        self.settled.add((def, targs), Answer::Is(value));
    }

    /// Whether assumption `a` could decide a goal of settled types: it names
    /// no parameter itself.
    pub fn is_closed_assumption(&self, a: &TraitRef) -> bool {
        (self.list(a.targs).first()).is_some_and(|&t| !self.has_params(t))
    }
}

#[cfg(test)]
mod tests {
    use super::super::ty::{BOOL, U8, U32};
    use super::*;

    #[test]
    fn a_rollback_forgets_what_named_the_forgotten() {
        let mut types = Types::new();
        types.settled.kept = true;
        let ignored = Lifetimes::Ignored;
        types.set_known(7, &[U8], ignored);
        let outer = types.mark();
        let old = types.intern_list(&[U8]);
        types.set_known(8, &[U8], ignored);
        types.set_known_value(9, old, U32);
        let pair = types.tuple(&[U8, BOOL]);
        let inner = types.mark();
        types.set_known(7, &[pair], ignored);
        types.set_known_value(10, old, pair);
        let triple = types.tuple(&[U8, U8, U8]);
        types.set_known_value(11, old, triple);
        types.rollback(inner);
        // The pair is still there, the list of it and the triple are not.
        assert!(!types.is_known(7, &[pair], ignored));
        assert_eq!(types.known_value(10, old), Some(pair));
        assert_eq!(types.known_value(11, old), None);
        types.rollback(outer);
        assert_eq!(types.known_value(10, old), None);
        assert_eq!(types.known_value(9, old), Some(U32));
        assert!(types.is_known(7, &[U8], ignored) && types.is_known(8, &[U8], ignored));
        assert!(!types.is_known(9, &[U8], ignored));
    }

    #[test]
    fn a_proof_answers_only_what_it_looked_at() {
        let mut types = Types::new();
        types.settled.kept = true;
        types.set_known(7, &[U8], Lifetimes::Ignored);
        assert!(!types.is_known(7, &[U8], Lifetimes::Declared));
        types.set_known(7, &[U8], Lifetimes::Used);
        types.set_known(7, &[U8], Lifetimes::Ignored);
        assert!(types.is_known(7, &[U8], Lifetimes::Declared));
    }
}
