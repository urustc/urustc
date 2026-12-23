//! Legacy const calls (PA29): a direct call of another crate's
//! `#[rustc_legacy_const_generics]` function ([`crate::lints::legacy`])
//! without written generic arguments takes its operands at the listed
//! positions as the function's const arguments, as rustc's lowering does
//! (the crate's own calls are ordinary). After resolution each such
//! call's operand count and const operands are checked and the call is
//! rewritten: it keeps its runtime operands in source order, and its
//! callee path's const operands are recorded ([`Crate::legacy_args`]) for
//! typing to evaluate as anonymous constants. The other crate is an
//! artifact's or, in a whole graph (PA35), an earlier source crate's,
//! whose marker is read from the function's own attributes.

use super::{Crate, DefKind, FxMap, NameError, Ns, Target, node_key};
use crate::attr::{AttrInput, AttrKind};
use crate::metadata::{Decl, TypeRecord};
use crate::syntax::{Ast, ItemKind, Kind, NodeId};

const MARKER: &str = "rustc_legacy_const_generics";
const COUNT: &str = "legacy const call argument count mismatch";
const RUNTIME: &str = "legacy const argument cannot use a runtime value";

/// Checks and rewrites the crate's legacy const calls; nothing to do
/// unless a graph crate publishes a legacy const function.
pub(crate) fn rewrite(k: &mut Crate) -> Result<(), NameError> {
    let source = source_targets(k);
    if !k.imported.has_legacy() && source.is_empty() {
        return Ok(());
    }
    // The value paths naming a legacy const function of another crate, by
    // file and node, and each function's positions and parameter count.
    let mut callees: FxMap<u64, u32> = FxMap::default();
    let mut targets: FxMap<u32, (Vec<u32>, usize)> = FxMap::default();
    let mut files = Vec::new();
    for r in &k.refs {
        let (Ns::Value, Target::Def(def)) = (r.ns, r.target) else {
            continue;
        };
        if let Some(positions) = k.imported.legacy_positions(def) {
            (targets.entry(def)).or_insert_with(|| (positions.to_vec(), param_count(k, def)));
        } else if let Some(target) = source.get(&def)
            && k.crate_of_file(k.defs[def as usize].file) != k.crate_of_file(r.file)
        {
            targets.entry(def).or_insert_with(|| target.clone());
        } else {
            continue;
        }
        callees.insert(node_key(r.file, r.node), def);
        files.push(r.file);
    }
    files.sort_unstable();
    files.dedup();
    for file in files {
        let ast = &k.files[file as usize].ast;
        let mut calls = Vec::new();
        for (index, node) in ast.nodes().iter().enumerate() {
            if let Kind::Call { callee, args } = node.kind
                && let Some(&def) = callees.get(&node_key(file, callee.index()))
                && !written_args(ast, callee)
            {
                let args = ast.list(args).to_vec();
                calls.push((NodeId::from_index(index as u32), callee, def, args));
            }
        }
        let locals = local_uses(k, file);
        for (call, callee, def, args) in calls {
            let ast = &k.files[file as usize].ast;
            let (positions, params) = &targets[&def];
            let count = positions.len() + params;
            let valid = positions.iter().all(|&p| (p as usize) < args.len());
            if args.len() != count || !valid {
                return Err(NameError::new(file, ast.node(call).span.lo, COUNT));
            }
            let consts: Vec<u32> = positions.iter().map(|&p| args[p as usize]).collect();
            for &arg in &consts {
                if let Some(at) = runtime_use(k, file, &locals, NodeId::from_index(arg)) {
                    return Err(NameError::new(file, at, RUNTIME));
                }
            }
            let keep: Vec<u32> = (args.iter().enumerate())
                .filter(|&(at, _)| !positions.contains(&(at as u32)))
                .map(|(_, &arg)| arg)
                .collect();
            k.files[file as usize].ast.keep_call_args(call, &keep);
            (k.legacy_operands).extend(consts.iter().map(|&arg| (node_key(file, arg), ())));
            k.legacy_args.insert(node_key(file, callee.index()), consts);
        }
    }
    Ok(())
}

/// A whole graph's source functions marked `#[rustc_legacy_const_generics]`
/// that another graph crate's value paths name: each with its positions
/// and parameter count. The marker's checks are the linter's (PA29); an
/// invalid list marks nothing here.
fn source_targets(k: &Crate) -> FxMap<u32, (Vec<u32>, usize)> {
    let mut found = FxMap::default();
    if k.guests.is_empty() {
        return found;
    }
    let mut defs: Vec<u32> = (k.refs.iter())
        .filter_map(|r| match (r.ns, r.target) {
            (Ns::Value, Target::Def(def)) => Some((r.file, def)),
            _ => None,
        })
        .filter(|&(file, def)| {
            let d = k.defs[def as usize];
            d.kind == DefKind::Function && k.crate_of_file(d.file) != k.crate_of_file(file)
        })
        .map(|(_, def)| def)
        .collect();
    defs.sort_unstable_by_key(|&def| (k.defs[def as usize].file, def));
    defs.dedup();
    let mut wrappers: FxMap<u32, NodeId> = FxMap::default();
    let mut current = u32::MAX;
    for def in defs {
        let d = k.defs[def as usize];
        let source = &k.files[d.file as usize];
        if d.file != current {
            current = d.file;
            wrappers.clear();
            if !source.text.contains(MARKER) {
                continue;
            }
            for (at, node) in source.ast.nodes().iter().enumerate() {
                if let Kind::Attributed { owned, .. } = node.kind {
                    wrappers.insert(owned.index(), NodeId::from_index(at as u32));
                }
            }
        }
        if let Some(&wrapper) = wrappers.get(&d.node)
            && let Some(target) = marker(&source.ast, &source.text, wrapper, d.node)
        {
            found.insert(def, target);
        }
    }
    found
}

/// The positions and parameter count of the legacy marker among the
/// attributes of `wrapper` over free function `node`.
fn marker(ast: &Ast, src: &str, wrapper: NodeId, node: u32) -> Option<(Vec<u32>, usize)> {
    let Kind::Attributed { first, end, .. } = ast.node(wrapper).kind else {
        return None;
    };
    let forest = ast.attr_forest();
    let capture = ast.attr_captures()[first as usize..end as usize]
        .iter()
        .find(|c| {
            crate::expand::attrs::peek_name(forest, src, c.first, c.after) == Some((MARKER, false))
        })?;
    let (attr, _) = crate::attr::parse_attribute(forest, src, capture.first, capture.after)
        .ok()
        .flatten()?;
    let (AttrKind::Normal(item), Kind::Item(id)) =
        (attr.kind, ast.node(NodeId::from_index(node)).kind)
    else {
        return None;
    };
    let (AttrInput::Group(group), ItemKind::Function(sig)) = (item.input, ast.item(id).kind) else {
        return None;
    };
    let positions = crate::lints::legacy::positions(forest, src, group).ok()?;
    Some((positions, ast.list(sig.params).len()))
}

/// Whether value path `callee` writes generic arguments on its last
/// segment.
fn written_args(ast: &Ast, callee: NodeId) -> bool {
    let Kind::Path { segments, .. } = ast.node(callee).kind else {
        return false;
    };
    ast.list(segments).last().is_some_and(|&last| {
        matches!(
            ast.node(NodeId::from_index(last)).kind,
            Kind::Applied { .. }
        )
    })
}

/// The parameter count of imported function `def`'s signature.
fn param_count(k: &Crate, def: u32) -> usize {
    let Some((c, Decl::Function { sig, .. })) = k.imported.decl(def) else {
        return 0;
    };
    match k.imported.artifact(c).type_record(sig) {
        Ok(TypeRecord::Function { params, .. }) => params.len(),
        _ => 0,
    }
}

/// Unit `file`'s uses of locals and parameters: each use's offset and
/// the local, by offset.
fn local_uses(k: &Crate, file: u32) -> Vec<(u32, u32)> {
    let ast = &k.files[file as usize].ast;
    let mut uses: Vec<(u32, u32)> = (k.refs.iter())
        .filter_map(|r| match (r.file == file, r.ns, r.target) {
            (true, Ns::Value, Target::Def(def))
                if matches!(
                    k.defs[def as usize].kind,
                    DefKind::Local | DefKind::Parameter
                ) =>
            {
                Some((ast.node(NodeId::from_index(r.node)).span.lo, def))
            }
            _ => None,
        })
        .collect();
    uses.sort_unstable();
    uses
}

/// The first use within const operand `arg` of a local or parameter
/// bound outside it (rustc's E0435 in the anonymous constant).
fn runtime_use(k: &Crate, file: u32, locals: &[(u32, u32)], arg: NodeId) -> Option<u32> {
    let span = k.files[file as usize].ast.node(arg).span;
    let first = locals.partition_point(|&(at, _)| at < span.lo);
    let within = |unit: u32, at: u32| unit == file && span.lo <= at && at < span.hi;
    locals[first..]
        .iter()
        .take_while(|&&(at, _)| at < span.hi)
        .find(|&&(_, def)| {
            let d = k.defs[def as usize];
            let bound = k.files[d.file as usize]
                .ast
                .node(NodeId::from_index(d.node));
            !within(d.file, bound.span.lo)
        })
        .map(|&(at, _)| at)
}
