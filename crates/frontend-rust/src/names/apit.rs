//! Argument-position `impl Trait` (the anonymous generic inputs).
//!
//! Before an expanded crate defines its signatures' generic parameters,
//! each `impl Bounds` written in a function parameter's type becomes a
//! synthetic type parameter of that function, appended after its own
//! parameters in source order (rustc's synthetic generics, which come
//! after the explicit ones): a generic node whose bounds are the `impl`
//! type's bounds ([`crate::syntax::Ast::add_impl_params`]). Resolution
//! defines it under an unnameable name, binding nothing, and the type
//! phase reads the `impl` node as that parameter. Every later phase sees
//! an ordinary type parameter with ordinary bounds.
//!
//! Only types the parameter's type nests directly are searched: a
//! reference, pointer, slice, array element, tuple, group, a path's
//! angle-bracketed arguments and the associated equalities of an `impl`
//! type's own bounds. An `impl` type elsewhere (a function pointer's or
//! `Fn(..)` argument, a `dyn` bound, a qualified path, another `impl`
//! type's trait argument) stays as written and the type phase rejects it.
//! Files without an `impl` type are skipped by one scan.

use super::Crate;
use crate::syntax::{Ast, ItemId, ItemKind, Kind, NodeId, TyFlavor};

/// What the name of a synthetic parameter starts with: no path writes it.
pub(crate) const ANONYMOUS: &str = "#impl-trait-";

/// Adds the synthetic parameters of every function item of every file.
pub(crate) fn desugar(k: &mut Crate) {
    for file in &mut k.files {
        let ast = &mut file.ast;
        if !ast
            .nodes()
            .iter()
            .any(|n| matches!(n.kind, Kind::TraitType { is_impl: true, .. }))
        {
            continue;
        }
        let items: Vec<(ItemId, crate::syntax::ListId)> = ast
            .nodes()
            .iter()
            .filter_map(|n| match n.kind {
                Kind::Item(id) => match ast.item(id).kind {
                    ItemKind::Function(sig) => Some((id, sig.params)),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        let mut found = Vec::new();
        for (id, params) in items {
            found.clear();
            for &raw in ast.list(params) {
                let mut param = NodeId::from_index(raw);
                while let Kind::Attributed { owned, .. } = ast.node(param).kind {
                    param = owned;
                }
                if let Kind::Parameter { ty: Some(ty), .. } = ast.node(param).kind {
                    impl_types(ast, ty, &mut found);
                }
            }
            if !found.is_empty() {
                ast.add_impl_params(id, &found);
            }
        }
        ast.finish_impl_params();
    }
}

/// The `impl` types parameter type `ty` nests where a synthetic
/// parameter stands for them, outermost first.
fn impl_types(ast: &Ast, ty: NodeId, out: &mut Vec<NodeId>) {
    walk(ast, vec![(ty, false)], &mut |node, within| {
        if !within {
            out.push(node);
        }
        !within
    });
}

/// The first `impl` type a trait argument of the `impl` type of `bounds`
/// nests, which no position allows (rustc's nested `impl Trait`,
/// `anonymous-equalities/positional`).
pub(crate) fn nested_impl(ast: &Ast, bounds: crate::syntax::ListId) -> Option<NodeId> {
    let mut found = None;
    walk(ast, bound_values(ast, bounds), &mut |node, within| {
        if within && found.is_none() {
            found = Some(node);
        }
        false
    });
    found
}

/// The bounds of an `impl` type, the last first, their arguments within
/// it.
fn bound_values(ast: &Ast, bounds: crate::syntax::ListId) -> Vec<(NodeId, bool)> {
    let mut out = Vec::new();
    for &raw in ast.list(bounds).iter().rev() {
        if let Kind::Bound { value, .. } = ast.node(NodeId::from_index(raw)).kind {
            out.push((value, true));
        }
    }
    out
}

/// Visits each `impl` type the types of `stack` nest directly, outermost
/// first, and whether it lies in a trait argument of another; its own
/// bounds when `visit` asks for them.
fn walk(ast: &Ast, mut stack: Vec<(NodeId, bool)>, visit: &mut dyn FnMut(NodeId, bool) -> bool) {
    while let Some((node, within)) = stack.pop() {
        let mark = stack.len();
        match ast.node(node).kind {
            Kind::TraitType {
                is_impl: true,
                bounds,
            } => {
                if visit(node, within) {
                    stack.extend(bound_values(ast, bounds));
                }
                continue;
            }
            // An object's associated types (`dyn Iterator<Item = impl Debug>`).
            Kind::TraitType { bounds, .. } => {
                let values = bound_values(ast, bounds).into_iter().rev();
                stack.extend(values.map(|(value, _)| (value, within)));
            }
            Kind::Type { flavor, children } => {
                for (at, &raw) in ast.list(children).iter().enumerate() {
                    if flavor != TyFlavor::Array || at == 0 {
                        stack.push((NodeId::from_index(raw), within));
                    }
                }
            }
            Kind::Group(inner) => stack.push((inner, within)),
            Kind::Tuple(items) => {
                let items = ast.list(items).iter();
                stack.extend(items.map(|&raw| (NodeId::from_index(raw), within)))
            }
            Kind::Path { segments, .. } => {
                let segments = ast.list(segments).iter();
                stack.extend(segments.map(|&raw| (NodeId::from_index(raw), within)));
            }
            Kind::Applied {
                args, paren: false, ..
            } => {
                for &raw in ast.list(args) {
                    let arg = NodeId::from_index(raw);
                    match ast.node(arg).kind {
                        Kind::Constraint { eq: Some(eq), .. } => stack.push((eq, false)),
                        Kind::Constraint { .. } => {}
                        _ => stack.push((arg, within)),
                    }
                }
            }
            _ => {}
        }
        // Children in source order: the stack pops the first first.
        stack[mark..].reverse();
    }
}
