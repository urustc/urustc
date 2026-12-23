//! The provided functions that a client with other overflow checks than
//! the crate's compiles itself: they call code that checks overflow as the
//! crate compiling it does (`#[rustc_inherit_overflow_checks]`).

use super::Encoder;
use crate::bodies::Rvalue;
use crate::lints::linkage::{HINT_ALWAYS, HINT_INLINE};
use crate::metadata::HEAD_INHERITS;
use crate::names::{FxMap, NONE};
use crate::types::ty::TyKind;

/// Whether each function met follows its client, by definition, and the
/// functions with a closure that inherits its checks, once listed.
#[derive(Default)]
pub(super) struct Following {
    known: FxMap<u32, bool>,
    closures: Option<FxMap<u32, ()>>,
}

impl Encoder<'_> {
    /// Whether the crate's function `def` checks overflow as its client
    /// does.
    pub(super) fn inherits_checks(&self, def: u32) -> bool {
        let marks = self.marks.and_then(|marks| marks.get(&def));
        marks.is_some_and(|marks| marks & HEAD_INHERITS != 0)
    }

    /// Whether provided function `def` calls code that checks overflow as
    /// its client does ([`crate::metadata::HEAD_FOLLOWS`]): an `#[inline]` one, which rustc
    /// compiles where it is used. `&a + &b` calls `a + b`.
    pub(super) fn follows(&mut self, def: u32) -> bool {
        self.inlined(def) && self.reaches(def)
    }

    fn inlined(&self, def: u32) -> bool {
        self.hints.get(&def).copied().unwrap_or(0) & (HINT_INLINE | HINT_ALWAYS) != 0
    }

    /// Whether `def`, or a function it calls whose code its client
    /// compiles, checks overflow as the client does.
    fn reaches(&mut self, def: u32) -> bool {
        if self.inherits_checks(def) {
            return true;
        }
        if let Some(&known) = self.following.known.get(&def) {
            return known;
        }
        // (A cycle's calls add nothing to its other calls.)
        self.following.known.insert(def, false);
        let (Some(&at), Some(templates)) = (self.body_of.get(&def), self.bodies) else {
            return false;
        };
        let closures = match self.following.closures.take() {
            Some(closures) => closures,
            None => (self.typed.closures.recs.iter())
                .filter(|rec| {
                    rec.origin.is_none() && rec.file != NONE && self.inherits(rec.file, rec.node)
                })
                .map(|rec| (rec.def, ()))
                .collect(),
        };
        let marked = closures.contains_key(&def);
        self.following.closures = Some(closures);
        let [_, values, ..] = templates.bodies.ranges(at as usize);
        let reached = marked
            || templates.bodies.values[values].iter().any(|v| {
                // (A trait method's call selected its implementation's.)
                let (Rvalue::Function(_), TyKind::FnItem { def: called, .. }) =
                    (v.rvalue, self.typed.types.kind(v.ty))
                else {
                    return false;
                };
                let imported = &self.k.imported;
                match imported.contains(called) {
                    true => imported.follows_checks(called),
                    false => {
                        let generic = !self.typed.params_of(called).is_empty();
                        (generic || self.inlined(called)) && self.reaches(called)
                    }
                }
            });
        self.following.known.insert(def, reached);
        reached
    }
}
