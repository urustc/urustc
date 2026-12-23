//! `invalid_null_arguments` (PA28), after rustc_lint's `PtrNullChecks`,
//! deny by default: a call of `ptr::write_bytes` whose destination, or of
//! `ptr::copy` or `ptr::copy_nonoverlapping` whose source or destination,
//! is a null pointer, unless the pointee is a 1-ZST (size 0, alignment
//! 1). The reference lints these three counted transfers only (rustc also
//! lints `read`, `write` and their unaligned forms; notes `pa28.md`).
//!
//! An argument is null when, through rustc's `peel_casts` and
//! `expr_or_init`, it is the integer literal `0`: parentheses and blocks'
//! tails (`peel_blocks`), `as` casts, and a local bound by a plain `let`
//! (no `mut`, `ref` or subpattern, parentheses aside) with an initializer
//! are looked through. The callee is a path (a reified function is not
//! linted). Each finding reports "(through a cast or binding)" at its
//! argument, at the call's levels.
//!
//! Finding them is one scan of the call facts once the `ptr` module is
//! published; a file's plain `let`s are indexed only when an argument
//! names a local. They are reported in the late lint pass
//! ([`super::staticrefs::check_call_lints`]), per closure unit after its
//! atomic orderings, as the reference orders them
//! (`student.tests/pa28/l218/null`, `order`).

use super::Linter;
use crate::names::library::{PTR_COPY, PTR_COPY_NONOVERLAPPING, PTR_WRITE_BYTES};
use crate::names::{DefKind, FxMap, NONE};
use crate::syntax::{Ast, BlockFlavor, Kind, LitValue, NodeId};
use crate::types::{Fact, Typed, ty::TyKind};

pub const NULL_ARGUMENT: &str = "invalid null pointer in arguments (through a cast or binding)";

/// The null arguments: `(node_key(file, call), report offset)` in
/// argument order per call.
pub fn collect(linter: &Linter<'_>, typed: &Typed) -> Vec<(u64, u32)> {
    if linter.cap == super::Level::Allow {
        return Vec::new();
    }
    let k = linter.k;
    let fns = &k.library.ptr_fns;
    let mut found = Vec::new();
    if [PTR_COPY, PTR_COPY_NONOVERLAPPING, PTR_WRITE_BYTES]
        .iter()
        .all(|&f| fns[f] == NONE)
    {
        return found;
    }
    // Per file, its plain `let` bindings' initializers by pattern.
    let mut lets: FxMap<u32, FxMap<u32, NodeId>> = FxMap::default();
    for &(key, fact) in &typed.facts {
        let Fact::Call { .. } = fact else {
            continue;
        };
        let (file, node) = ((key >> 32) as u32, key as u32);
        let ast = &k.files[file as usize].ast;
        let Kind::Call { callee, args } = ast.node(NodeId::from_index(node)).kind else {
            continue;
        };
        let callee = ungrouped(ast, callee);
        if !matches!(ast.node(callee).kind, Kind::Name | Kind::Path { .. }) {
            continue;
        }
        let types = &typed.node_types[file as usize];
        let Some(&callee_ty) = types.get(callee.index() as usize) else {
            continue;
        };
        if callee_ty == NONE {
            continue;
        }
        let TyKind::FnItem { def, targs, .. } = typed.types.kind(callee_ty) else {
            continue;
        };
        // The path names the function (rustc's `qpath_res`), not a
        // local holding it.
        if typed.value_ref(file, callee) != Some(def) {
            continue;
        }
        let checked: &[usize] = match k.ptr_fn_index(def) {
            Some(PTR_WRITE_BYTES) => &[0],
            Some(PTR_COPY | PTR_COPY_NONOVERLAPPING) => &[0, 1],
            _ => continue,
        };
        // A 1-ZST pointee is never linted (rustc's `is_1zst`); a
        // generic one has no layout.
        let pointee = typed.types.list(targs).first().copied();
        let layout = pointee
            .filter(|&t| !typed.types.has_params(t))
            .and_then(|t| typed.layouts.layouts.get(t as usize));
        if layout.is_some_and(|l| l.size == 0 && l.align == 1) {
            continue;
        }
        let args = ast.list(args);
        for &at in checked {
            let Some(&arg) = args.get(at) else {
                continue;
            };
            let arg = NodeId::from_index(arg);
            let raw = types
                .get(ungrouped(ast, arg).index() as usize)
                .is_some_and(|&t| {
                    t != NONE && matches!(typed.types.kind(t), TyKind::Pointer { .. })
                });
            if raw && null(linter, typed, (file, arg), &mut lets) {
                found.push((key, ast.node(arg).span.lo));
            }
        }
    }
    found
}

/// Whether expression `node` of `file` is the literal `0` through casts,
/// blocks' tails and plain `let` bindings (rustc's `is_null_ptr` over
/// `peel_casts`).
fn null(
    linter: &Linter<'_>,
    typed: &Typed,
    (file, node): (u32, NodeId),
    lets: &mut FxMap<u32, FxMap<u32, NodeId>>,
) -> bool {
    let k = linter.k;
    let ast = &k.files[file as usize].ast;
    let mut e = node;
    loop {
        e = peel_blocks(ast, e);
        e = match ast.node(e).kind {
            Kind::Cast { value, .. } => value,
            Kind::Name | Kind::Path { .. } => {
                let Some(def) = typed.value_ref(file, e) else {
                    return false;
                };
                let d = &k.defs[def as usize];
                if d.kind != DefKind::Local || d.file != file {
                    return false;
                }
                let inits = lets.entry(file).or_insert_with(|| plain_lets(ast));
                match inits.get(&d.node) {
                    Some(&init) => init,
                    None => return false,
                }
            }
            Kind::Literal(id) => {
                return matches!(ast.literal(id), LitValue::Int(int) if int.magnitude == 0);
            }
            _ => return false,
        };
    }
}

/// rustc's `peel_blocks`: a block's tail (a plain, unsafe or labeled
/// block, statements and all), and parentheses.
fn peel_blocks(ast: &Ast, mut node: NodeId) -> NodeId {
    loop {
        node = match ast.node(node).kind {
            Kind::Group(inner) => inner,
            Kind::Block {
                flavor: BlockFlavor::Plain | BlockFlavor::Unsafe,
                tail: Some(tail),
                ..
            } => tail,
            Kind::Label { body, .. } => body,
            _ => return node,
        };
    }
}

/// The initializers of `ast`'s `let` statements binding one plain name
/// (no `mut`, `ref` or subpattern; parentheses aside), by pattern node:
/// rustc's `expr_or_init` follows only `BindingMode::NONE`.
fn plain_lets(ast: &Ast) -> FxMap<u32, NodeId> {
    ast.lets()
        .iter()
        .filter_map(|stmt| {
            let pat = ungrouped(ast, stmt.pat);
            let plain = matches!(
                ast.node(pat).kind,
                Kind::Binding {
                    mutable: false,
                    by_ref: false,
                    sub: None,
                    ..
                }
            );
            Some((pat.index(), stmt.init.filter(|_| plain)?))
        })
        .collect()
}

fn ungrouped(ast: &Ast, mut node: NodeId) -> NodeId {
    while let Kind::Group(inner) = ast.node(node).kind {
        node = inner;
    }
    node
}
