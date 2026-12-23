//! Raw address operators (PA22): `&raw const place` and `&raw mut
//! place`.
//!
//! The operand is a place expression (rustc's `check_named_place_expr`):
//! a local, parameter or static path, a dereference, or a field or index
//! projection of one, or of a base its typing dereferenced automatically
//! (`&raw const REF.0` for a constant reference). Any other operand (a
//! constant item, a literal, a field of an aggregate value) is a
//! temporary, rejected at the operator. The result is a raw pointer of
//! the operator's mutability to the place's type; a wide place keeps its
//! metadata. Groups are transparent. The pointer is a local shape even
//! for a canonical place type, interned when the body's node types are
//! written: the reference numbers a body's types in that writeback order
//! (PA28 `read_volatile(&raw const x); &raw mut x` gives the function
//! item its id before `*mut u32`).
//!
//! A dereference that is the operand itself (`&raw const *p`, `&raw mut
//! (*p)`) forms the pointer without reading through `p`: it needs no
//! unsafe context, though `p`'s own expression is checked as usual
//! (rustc's THIR `check_unsafety`). Other raw dereferences under the
//! operand (`&raw const (*p).a`) still need one (PA27).
//!
//! `&raw mut *p` of a `*const` pointer strengthens it: an error here,
//! before the body's later expressions are typed (the reference's
//! order). Other mutability, initialization and conflicts are the later
//! phases': the body builder borrows the place with the pointer's type,
//! which keeps no loan ([`crate::loans`]); a raw pointer's own referent's
//! address is the pointer's value ([`crate::bodies`]).

use super::TResult;
use super::body::{Body, Expect, PFact};
use super::infer::{Shape, T, View};
use crate::names::{DefKind, NONE, Ns};
use crate::syntax::{Kind, NodeId, UnOp};

/// rustc's E0745.
const TEMPORARY: &str = "cannot take raw address of a temporary";
/// rustc's E0596 for `&raw mut *p` with `p: *const T`.
const RAW_STRENGTHEN: &str = "raw address cannot strengthen pointer mutability";

impl Body<'_, '_> {
    /// `&raw const operand` or `&raw mut operand` at `node`.
    pub(super) fn raw_borrow(
        &mut self,
        node: NodeId,
        mutable: bool,
        operand: NodeId,
        expect: Expect,
    ) -> TResult<T> {
        // An expected pointer gives the place its pointee (rustc's
        // `check_expr_addr_of`).
        let hint = match expect {
            Expect::Has(t) => {
                let t = self.inf.shallow(t);
                match self.view(t) {
                    View::Pointer(_, pointee) | View::Reference(_, _, pointee) => {
                        Expect::Has(pointee)
                    }
                    _ => Expect::None,
                }
            }
            _ => Expect::None,
        };
        let place = self.ungrouped(operand);
        // (So does a `static mut` that is the operand itself.)
        let (direct, pointer) = match self.ast.node(place).kind {
            Kind::Unary {
                op: UnOp::Deref,
                operand,
            } => (place.index(), operand.index()),
            Kind::Name | Kind::Path { .. } => (place.index(), NONE),
            _ => (NONE, NONE),
        };
        let start = self.facts.len();
        let typed_from = self.nodes.len();
        let outer = std::mem::replace(&mut self.cx.unsafety.raw_deref, direct);
        let outer_place = std::mem::replace(&mut self.places.raw_place, place.index());
        let typed = self.expr(operand, hint);
        self.places.raw_place = outer_place;
        self.cx.unsafety.raw_deref = outer;
        let t = typed?;
        if mutable && !self.place_calls_empty() {
            self.index_mutably(operand)?;
        }
        if !self.named_place(place, start) {
            return Err(self.error(node, TEMPORARY));
        }
        // `&raw mut *p` of a `*const` pointer `p` (rustc's E0596, typed
        // before the body's later expressions).
        if mutable && pointer != NONE {
            let at = self.nodes[typed_from..]
                .iter()
                .rposition(|&(n, _)| n == pointer);
            if let Some(at) = at {
                let pt = self.nodes[typed_from + at].1;
                let pt = self.inf.shallow(pt);
                if let View::Pointer(false, _) = self.view(pt) {
                    return Err(self.error(node, RAW_STRENGTHEN));
                }
            }
        }
        let t = self.inf.shallow(t);
        Ok(self.inf.shape(Shape::Pointer(mutable, t)))
    }

    pub(super) fn ungrouped(&self, mut node: NodeId) -> NodeId {
        while let Kind::Group(inner) = self.ast.node(node).kind {
            node = inner;
        }
        node
    }

    /// Whether the typed place expression `node` names storage rather
    /// than a temporary (rustc's `is_place_expr` with projections allowed
    /// from automatically dereferenced bases); its facts start at
    /// `start`.
    fn named_place(&self, node: NodeId, start: usize) -> bool {
        let mut node = self.ungrouped(node);
        loop {
            match self.ast.node(node).kind {
                Kind::Name | Kind::Path { .. } => {
                    return self
                        .cx
                        .reference(self.file, node, Ns::Value)
                        .is_some_and(|def| {
                            matches!(
                                self.cx.k.defs[def as usize].kind,
                                DefKind::Local | DefKind::Parameter | DefKind::Static
                            )
                        });
                }
                Kind::Unary {
                    op: UnOp::Deref, ..
                } => return true,
                Kind::Field { value, .. } | Kind::Index { value, .. } => {
                    let at = node.index();
                    let field = matches!(self.ast.node(node).kind, Kind::Field { .. });
                    // A field's call is an overloaded dereference, an
                    // index's the operator.
                    let derefs = self.facts[start..].iter().any(|&(n, ref fact)| {
                        n == at
                            && match *fact {
                                PFact::AutoDeref(_) | PFact::DerefStep { .. } => true,
                                PFact::Method { derefs, .. } => field || derefs > 0,
                                _ => false,
                            }
                    });
                    if derefs {
                        return true;
                    }
                    node = self.ungrouped(value);
                }
                _ => return false,
            }
        }
    }
}
