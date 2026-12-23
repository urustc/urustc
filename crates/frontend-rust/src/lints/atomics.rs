//! `invalid_atomic_ordering` (PA28), after rustc_lint's
//! `InvalidAtomicOrdering`, deny by default: a dot call of
//! `AtomicU32::load` with ordering `Release` or `AcqRel`, of `store` with
//! `Acquire` or `AcqRel`, or of `compare_exchange` or
//! `compare_exchange_weak` with failure ordering `Release` or `AcqRel`.
//! The ordering argument names the variant itself through parentheses (an
//! import of it counts; a constant or a block does not), as rustc's
//! `match_ordering` resolves a path; a path call (`AtomicU32::load(&a,
//! ..)`) or a reified method is not linted (rustc matches method calls
//! only). The lint reports at the ordering argument, at the call's
//! levels (a closure's are its function's).
//!
//! It is part of the late lint pass ([`super::staticrefs::check_call_lints`]),
//! after the discarded-value lints: per closure unit its findings come
//! before its null arguments, as the reference orders them
//! (`student.tests/pa28/l218/order`). A program without `AtomicU32` costs
//! nothing; otherwise one scan of the method facts finds the calls.

use super::Linter;
use crate::names::NONE;
use crate::syntax::{Ast, Kind, NodeId};
use crate::types::{Fact, Typed, ty::TyKind};

pub const INVALID: &str = "invalid atomic ordering for this operation";

/// The atomic `Ordering` tags (`Relaxed`, `Release`, `Acquire`,
/// `AcqRel`, `SeqCst` in declaration order).
const RELEASE: u8 = 1;
const ACQUIRE: u8 = 2;
const ACQ_REL: u8 = 3;

/// Every atomic method call with an invalid literal ordering:
/// `(node_key(file, call), report offset)`.
pub fn collect(linter: &Linter<'_>, typed: &Typed) -> Vec<(u64, u32)> {
    let k = linter.k;
    let mut found = Vec::new();
    if k.library.atomic_u32 == NONE {
        return found;
    }
    for &(key, fact) in &typed.facts {
        let Fact::Method { callee, .. } = fact else {
            continue;
        };
        let TyKind::FnItem { def, .. } = typed.types.kind(callee) else {
            continue;
        };
        let Some(method) = k.atomic_method_index(def) else {
            continue;
        };
        let (file, node) = ((key >> 32) as u32, key as u32);
        let ast = &k.files[file as usize].ast;
        let args = match ast.node(NodeId::from_index(node)).kind {
            Kind::MethodCall(id) => ast.method(id).args,
            Kind::GenericMethodCall { args, .. } => args,
            _ => continue,
        };
        let args = ast.list(args);
        // The checked argument and its invalid orderings.
        let (at, invalid): (usize, &[u8]) = match crate::names::library::ATOMIC_METHODS[method] {
            "load" => (0, &[RELEASE, ACQ_REL]),
            "store" => (1, &[ACQUIRE, ACQ_REL]),
            "compare_exchange" | "compare_exchange_weak" => (3, &[RELEASE, ACQ_REL]),
            _ => continue,
        };
        let Some(&arg) = args.get(at) else {
            continue;
        };
        let arg = ungrouped(ast, NodeId::from_index(arg));
        if !matches!(ast.node(arg).kind, Kind::Name | Kind::Path { .. }) {
            continue;
        }
        let tag = typed
            .value_ref(file, arg)
            .and_then(|def| k.atomic_ordering_tag(def));
        if tag.is_some_and(|tag| invalid.contains(&tag)) {
            found.push((key, ast.node(arg).span.lo));
        }
    }
    found
}

fn ungrouped(ast: &Ast, mut node: NodeId) -> NodeId {
    while let Kind::Group(inner) = ast.node(node).kind {
        node = inner;
    }
    node
}
