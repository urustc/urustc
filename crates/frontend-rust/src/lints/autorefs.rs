//! `dangerous_implicit_autorefs` (PA41), after rustc_lint's
//! `ImplicitAutorefs`, deny by default: an implicit borrow of a place
//! that, through field and index projections, dereferences a raw
//! pointer. The borrow is a field expression's last autoderef step when
//! it is an overloaded `Deref` (the node's `Method` fact with no
//! references dereferenced after it, [`crate::types::derefsource`]), or
//! an overloaded index's borrow of its base (rustc's
//! `has_implicit_borrow` after `peel_derefs_adjustments`). Each finding
//! is reported at the field or index expression, in the late lint pass
//! with the call lints ([`super::staticrefs::check_call_lints`]). A
//! method call is linted only for a `#[rustc_no_implicit_autorefs]`
//! method, which no source core declares here.

use super::Linter;
use crate::names::NONE;
use crate::syntax::{Ast, Kind, NodeId, UnOp};
use crate::types::{Fact, Typed, ty::TyKind};

pub const AUTOREF: &str =
    "implicit autoref creates a reference to the dereference of a raw pointer";

/// The implicit autorefs of raw pointer places: `(node_key(file, node),
/// report offset)`.
pub fn collect(linter: &Linter<'_>, typed: &Typed) -> Vec<(u64, u32)> {
    let k = linter.k;
    let facts = &typed.facts;
    let mut found = Vec::new();
    for &(key, fact) in facts {
        let Fact::Method { .. } = fact else {
            continue;
        };
        let (file, node) = ((key >> 32) as u32, key as u32);
        let ast = &k.files[file as usize].ast;
        let node = NodeId::from_index(node);
        let base = match ast.node(node).kind {
            Kind::Field { value, .. } => {
                let lo = facts.partition_point(|f| f.0 < key);
                let hi = facts.partition_point(|f| f.0 <= key);
                // References dereferenced after the overloaded step.
                if facts[lo..hi]
                    .iter()
                    .any(|&(_, f)| matches!(f, Fact::AutoDeref(n) if n > 0))
                {
                    continue;
                }
                value
            }
            Kind::Index { value, .. } => value,
            _ => continue,
        };
        if raw_place(ast, typed, file, base) {
            found.push((key, ast.node(node).span.lo));
        }
    }
    found
}

/// Whether `node`, through field and index projections (rustc's
/// `peel_place_mappers`), dereferences a raw pointer.
fn raw_place(ast: &Ast, typed: &Typed, file: u32, mut node: NodeId) -> bool {
    loop {
        match ast.node(node).kind {
            Kind::Group(inner) => node = inner,
            Kind::Field { value, .. } | Kind::Index { value, .. } => node = value,
            Kind::Unary {
                op: UnOp::Deref,
                operand,
            } => {
                let mut operand = operand;
                while let Kind::Group(inner) = ast.node(operand).kind {
                    operand = inner;
                }
                let types = &typed.node_types[file as usize];
                return types.get(operand.index() as usize).is_some_and(|&t| {
                    t != NONE && matches!(typed.types.kind(t), TyKind::Pointer { .. })
                });
            }
            _ => return false,
        }
    }
}
