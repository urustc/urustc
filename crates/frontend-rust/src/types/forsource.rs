//! `for` loops of a source core (PA32): rustc lowers `for pat in iter {
//! body }` to
//!
//! ```text
//! match IntoIterator::into_iter(iter) {
//!     mut it => loop {
//!         match Iterator::next(&mut it) { None => break, Some(pat) => body }
//!     },
//! }
//! ```
//!
//! over the language items `into_iter` (core's `IntoIterator` member),
//! `iterator` and its `next` member, and `Option`'s `Some` variant. A
//! source core (or its client) types the loop through them as PA26 types
//! it through the course library's iteration traits
//! ([`super::body::Body::for_expr`]); the later phases read the calls'
//! facts alone.
//!
//! The reference's rules (probes `student.tests/pa32/loop177/forloop/`):
//! the iterated expression is typed first; a source crate without the
//! protocol is then "source iteration requires its actual tagged
//! declarations" at the loop, and a loop in a `const fn` an early
//! (signature-time) evaluation types "source iteration lost its actual
//! Option variant" (whether or not the evaluation reaches it). In a
//! `const fn` the `into_iter` and `next` calls follow PA31's `const`
//! rules (`constfn`'s `Kind::For`).

use super::Cx;
use super::traits::Lang;
use super::ty::TyKind;

/// A source crate without the `for` protocol's tagged declarations.
pub(super) const NO_PROTOCOL: &str = "source iteration requires its actual tagged declarations";
/// A source loop in a `const fn` an early (signature-time) evaluation
/// types, whether or not the evaluation reaches it.
pub(super) const EARLY: &str = "source iteration lost its actual Option variant";

/// A source core's `for` protocol (the crate's own or its graph's).
#[derive(Clone, Copy, Debug)]
pub struct IterProtocol {
    /// The trait declaring the `into_iter` member, and the member.
    pub into_def: u32,
    pub into_iter: u32,
    /// The `iterator` trait and its `next` member.
    pub iter_def: u32,
    pub next: u32,
    /// The enum definition whose `Some` variant `next` returns.
    pub option: u32,
}

impl Cx<'_> {
    /// The crate's `for` protocol, found once.
    pub(super) fn iter_protocol(&mut self) -> Option<IterProtocol> {
        if let Some(known) = self.iter_known {
            return known;
        }
        let found = self.find_iter_protocol();
        self.iter_known = Some(found);
        found
    }

    /// Whether the crate is a source core or one of its clients (whose
    /// language items are a source core's, not the course library's).
    pub(super) fn sourced(&self) -> bool {
        self.k.no_core
            || self
                .k
                .imported
                .graph
                .crates
                .iter()
                .any(|c| c.is_source_core())
    }

    fn find_iter_protocol(&self) -> Option<IterProtocol> {
        let traits = &self.out.traits;
        let tagged = |member: u32, tag: &str| {
            self.item_lang_as(member, |s| (s == tag).then_some(()))
                .is_some()
        };
        let named = |trait_def: u32, name: &str| {
            let name = self.k.names.find(name)?;
            traits.member_named.get(&(trait_def, name.0)).copied()
        };
        let iter_def = traits.lang_trait(Lang::Iterator)?;
        let next = named(iter_def, "next").filter(|&m| tagged(m, "next"))?;
        // The `into_iter` member's trait (core's `IntoIterator`, whose
        // own declaration names no language item).
        let (into_def, into_iter) = (traits.decls.iter()).find_map(|d| {
            named(d.def, "into_iter")
                .filter(|&m| tagged(m, "into_iter"))
                .map(|m| (d.def, m))
        })?;
        let some = self
            .k
            .lang_struct("Some")
            .and_then(|def| self.out.records.variant_of.get(&def).copied())?;
        let adt = &self.out.records.adts[self.out.records.variants[some as usize].adt as usize];
        let TyKind::Adt { def: option, .. } = self.out.types.kind(adt.ty) else {
            return None;
        };
        Some(IterProtocol {
            into_def,
            into_iter,
            iter_def,
            next,
            option,
        })
    }
}
