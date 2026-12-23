//! A source core's C string storage (PA32): the reference types a `c"..."`
//! literal of a `no_core` crate as `&'static CStr`, `CStr` the crate's own
//! `#[lang = "CStr"]` struct ([`Cx::source_cstr`](super::Cx)), and checks
//! that struct's storage profile per body holding a literal, after the
//! body's loan checks: `#[repr(transparent)]` over one field, a slice of
//! one-byte characters (`[u8]` or `[i8]`).

use super::ty::{self, TyKind};
use super::{TResult, TypeError, Typed};
use crate::bodies::{Bodies, BodyKind, Rvalue};
use crate::names::{Crate, NONE};
use crate::syntax::{Ast, BlockFlavor, Kind, LitId, LitValue, NodeId};

const PROFILE: &str =
    "C string storage requires its actual transparent immutable byte-tail profile";
const SINGLE: &str = "C string storage requires its actual single field";
const TAIL: &str = "C string storage requires its actual byte-slice tail";
const ELEMENT: &str = "C string storage requires a one-byte character element";

/// The crate's own `CStr` language struct's profile violation, in the
/// reference's order: the representation, the single field, the slice
/// tail, then its element. An enum or union is the language item's
/// declaration error.
fn storage_error(k: &Crate, typed: &Typed) -> Option<&'static str> {
    let &(_, def) = k.lang_structs.iter().find(|(lang, _)| lang == "CStr")?;
    let adt = typed.adts.adts[*typed.adts.of_def.get(&def)? as usize];
    if adt.is_enum || adt.is_union {
        return None;
    }
    if !adt.repr.transparent {
        return Some(PROFILE);
    }
    let [field] = typed.adts.variant_fields(adt.first) else {
        return Some(SINGLE);
    };
    let TyKind::Slice(elem) = typed.types.kind(field.ty) else {
        return Some(TAIL);
    };
    // PA9's primitive type IDs: `i8` is 5.
    (elem != ty::U8 && elem != 5).then_some(ELEMENT)
}

/// The checks the reference runs after a crate's loan checks (PA32): its
/// inexact language declarations ([`Typed::late_input`]), then C string
/// storage.
pub fn check_late(k: &Crate, typed: &Typed, bodies: &Bodies) -> TResult<()> {
    if let Some(message) = typed.late_input {
        return Err(TypeError::new(crate::lower::INPUT, 0, message));
    }
    check_cstr_storage(k, typed, bodies)
}

/// Checks a source core's C string storage after the loan checks: the
/// first body holding a C string literal reports the profile's
/// violation. The reference's body order: constant and static
/// initializers (at the initializer), inline constants (at the `const`
/// block), functions (at the body), then closures (at the closure). A
/// crate whose `CStr` keeps its profile, or without one, scans nothing.
fn check_cstr_storage(k: &Crate, typed: &Typed, bodies: &Bodies) -> TResult<()> {
    if !k.no_core {
        return Ok(());
    }
    let Some(message) = storage_error(k, typed) else {
        return Ok(());
    };
    // The first holding body's order rank, file and report node.
    let mut first: Option<(u8, u32, NodeId)> = None;
    let mut kids = Vec::new();
    for (at, body) in bodies.bodies.iter().enumerate() {
        let [_, values, ..] = bodies.ranges(at);
        let (file, root) = body.source;
        let ast = &k.files[file as usize].ast;
        let cstr = |rvalue: &Rvalue| matches!(*rvalue, Rvalue::Text(lit) if matches!(ast.literal(LitId(lit)), LitValue::CStr(_)));
        if first.is_some_and(|(rank, ..)| rank == 0)
            || !bodies.values[values].iter().any(|v| cstr(&v.rvalue))
        {
            continue;
        }
        let root = NodeId::from_index(root);
        let site = match body.kind {
            BodyKind::Initializer(_) => (0, root),
            BodyKind::Function { .. } => match (inline_site(ast, root, &mut kids), body.closure) {
                (Some(block), _) => (1, block),
                (None, NONE) => (2, root),
                (None, closure) => (
                    3,
                    NodeId::from_index(typed.closures.recs[closure as usize].node),
                ),
            },
        };
        if first.is_none_or(|(rank, ..)| site.0 < rank) {
            first = Some((site.0, file, site.1));
        }
    }
    match first {
        Some((_, file, node)) => Err(TypeError::new(
            file,
            k.files[file as usize].ast.node(node).span.lo,
            message,
        )),
        None => Ok(()),
    }
}

/// The inline constant of the body at `root` that holds a C string
/// literal: the first such literal's innermost `const` block, or `None`
/// for literals outside them. Closures and items are bodies of their
/// own.
fn inline_site(ast: &Ast, root: NodeId, kids: &mut Vec<NodeId>) -> Option<NodeId> {
    let mut stack = vec![(root, 0u32)];
    let mut blocks: Vec<(NodeId, u32)> = Vec::new();
    while let Some((node, depth)) = stack.pop() {
        while blocks.last().is_some_and(|&(_, d)| d >= depth) {
            blocks.pop();
        }
        match ast.node(node).kind {
            Kind::Closure { .. } | Kind::Item(_) if node != root => continue,
            Kind::Literal(lit) if matches!(ast.literal(lit), LitValue::CStr(_)) => {
                if let Some(&(block, _)) = blocks.last() {
                    return Some(block);
                }
            }
            Kind::Block {
                flavor: BlockFlavor::Const,
                ..
            } => blocks.push((node, depth)),
            _ => {}
        }
        kids.clear();
        crate::names::walk::children(ast, node, kids);
        stack.extend(kids.iter().rev().map(|&kid| (kid, depth + 1)));
    }
    None
}
