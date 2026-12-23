//! Reference `as` casts (PA22): a reference cast to another reference
//! type is a coercion of its operand that the cast selects first. An
//! array reference casts to a slice reference of its element, a struct
//! reference to the same struct whose tail unsizes (or agrees), and any
//! reference to its own referent type up to regions; everything else is
//! a non-primitive cast. The selection decides the diagnostic: no
//! selection is [`NOT_SCALAR`], then a shared source cast to a mutable
//! target, then a selected conversion whose elements or arguments
//! disagree is incompatible (the pinned compiler's order; probes
//! `/tmp/l136/F1/r.txt`: `&[u8] as &[u16]` and `&[u8; 2] as &[u8; 3]`
//! select nothing, `&[u8; 2] as &[u16]` and `&Tail<[u8; 2]> as
//! &Tail<[u16; 2]>` are incompatible, `&Tail<..> as &mut Other<..>`
//! selects nothing before mutability is checked).

use super::body::Body;
use super::infer::{T, View};
use super::{INCOMPATIBLE, SHARED_TO_MUTABLE, TResult};
use crate::syntax::{Ast, Kind, NodeId};

/// Cast operand `value` under its groups: the node a reference cast
/// coerces (PA22 `grouped-escape`, `grouped-reborrow`).
pub fn cast_operand(ast: &Ast, mut value: NodeId) -> NodeId {
    while let Kind::Group(inner) = ast.node(value).kind {
        value = inner;
    }
    value
}

/// A cast neither primitive nor a selected reference conversion.
pub const NOT_SCALAR: &str = "operation requires a scalar type";

impl Body<'_, '_> {
    /// Selects and proves reference cast `node` of operand `value` (type
    /// `from`) to `to`, both references: the operand coerces to `to`
    /// (its adjustments are the cast's conversion, consumed by
    /// lowering as the cast's value).
    pub(super) fn reference_cast(
        &mut self,
        node: NodeId,
        value: NodeId,
        from: T,
        to: T,
    ) -> TResult<()> {
        let (View::Reference(m1, _, x), View::Reference(m2, _, y)) =
            (self.view(from), self.view(to))
        else {
            unreachable!("a reference cast's operand and target are references");
        };
        let selected = match (self.view(x), self.view(y)) {
            (View::Array(..) | View::ArrayN(..), View::Slice(_)) => Some(true),
            (View::Adt(a, _), View::Adt(b, _)) if a == b => Some(true),
            // A referent unsizing to an object, directly or as a
            // struct's tail (PA23 `nominal-reference-casts`).
            _ if self.object_tail(x, y).is_some() => Some(true),
            // To an object an argument or associated result of which is
            // omitted (PA23 `conversions/inferred-equality/`).
            _ if self.pending_tail(x, y).is_some() => Some(true),
            // The same referent up to regions (`r as &u8`), or rustc's
            // deref coercion to it (`&&x as &u8`, which never unsizes);
            // nested references and changed shapes select nothing.
            _ if self.referents_unify(x, y) => Some(true),
            // An assumed `Unsize` (alloc's `&value as &Dyn` under `T:
            // Unsize<Dyn>`).
            _ if let (Some(a), Some(b)) = (x.as_canon(), y.as_canon())
                && self.unsize_assumed(a, b) =>
            {
                Some(false)
            }
            _ if self.deref_coercion(x, y, m2).is_some() => Some(false),
            // Through a source core's `Deref` (PA32: `key as &str` of a
            // `&Cow<str>`).
            _ => (self.derefs_toward(x, y) && (m1 || !m2) && self.derefs_onto(x, y, m2)?)
                .then_some(false),
        };
        let Some(direct) = selected else {
            return Err(self.error(node, NOT_SCALAR));
        };
        if !m1 && m2 {
            return Err(self.error(node, SHARED_TO_MUTABLE));
        }
        if direct && !self.cast_referents_agree(x, y) {
            return Err(self.error(node, INCOMPATIBLE));
        }
        // The innermost operand coerces, as a group passes a coercion
        // inward (`(p) as &'static [u8]` blames `p`).
        self.coerce(cast_operand(self.ast, value), from, to)
    }

    /// Whether referent `x` unsizes to `y` (an array to a slice of its
    /// element, directly or as a struct's tail, the other arguments
    /// agreeing) or unifies with it, probed without binding anything.
    fn cast_referents_agree(&mut self, x: T, y: T) -> bool {
        self.inf.probe();
        let ok = match self.tail_unsizing(x, y) {
            // An object tail's goals are the coercion's.
            None if let Some((pairs, _, _)) = self.object_tail(x, y) => self.unify_pairs(&pairs),
            None if let Some((pairs, _, _)) = self.pending_tail(x, y) => self.unify_pairs(&pairs),
            Some((pairs, e, f)) => {
                pairs
                    .into_iter()
                    .all(|(a, b)| self.inf.unify(a, b, &self.cx.out.types).is_ok())
                    && self.inf.unify(e, f, &self.cx.out.types).is_ok()
            }
            None => self.inf.unify(x, y, &self.cx.out.types).is_ok(),
        };
        self.inf.rollback();
        ok
    }
}
