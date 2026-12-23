//! `static_mut_refs` (PA27's lint, which PA26's library methods reach):
//! a shared or mutable reference formed to a `static mut`, as rustc's
//! late lint pass finds it, deny by default in edition 2024. A use is
//! the operand of `&`/`&mut` (not `&raw`), a method call's receiver whose
//! selected method takes `&self` or `&mut self` (`A.len()` for `static mut
//! A: [u8; 3]`), or a `let` statement's initializer bound by a `ref`
//! binding pattern (parentheses aside; not a `match`, `if let` or nested
//! pattern). The use names the static through field projections only
//! (rustc's `path_is_static_mut`). The reference reports at the borrow,
//! the receiver, the pattern, or a `let ... else` statement's `let`
//! (PA27 `statics/`, `policies/` fixtures).
//!
//! It runs with `unreachable_patterns` and the bodies' unsafety body by
//! body, as the reference does (PA26 audit,
//! `student.tests/pa26/audit162/lintorder`; PA27 audit,
//! `student.tests/pa27/audit166/order`): functions in source order, then
//! initializers. Per body its unsafety comes first
//! ([`crate::types::foreign::UnsafeReport`]); then each closure is a body
//! of its own, checked before its parent (inner closures first, siblings
//! in source order), its provenance lints ([`super::provenance`]), its
//! references to a `static mut`, then its unreachable arms. Without a
//! `static mut` only the bodies with an unreachable arm or in a file with
//! a provenance candidate are walked.
//!
//! The late lint pass's call lints (PA28, [`check_call_lints`]) walk the
//! same units after the ownership check and the discarded-value lints
//! (PA11's order, rustc's): per unit its invalid atomic orderings
//! ([`super::atomics`]), then its null arguments ([`super::nullargs`]),
//! each in source order, as the reference orders them within and across
//! bodies (`student.tests/pa28/l218/order`). Only the bodies of a file
//! holding a finding are walked.

use super::nullargs::NULL_ARGUMENT;
use super::patterns::{node_levels, parents, report_arms};
use super::provenance::{Candidates, Found};
use super::{LResult, Level, Lint, LintError, Linter};
use crate::names::{FxMap, walk};
use crate::syntax::{Ast, BlockFlavor, Kind, NodeId, UnOp};
use crate::types::foreign::UnsafeQueue;
use crate::types::{Fact, InitKind, Typed, ty::TyKind};

const DENIED: &str = "references to mutable statics are denied in edition 2024";
const DISCOURAGED: &str = "creating a reference to a mutable static is discouraged";

/// Reports the bodies' unsafety, every reference formed to a `static
/// mut` and every unreachable arm, body by body.
pub fn check_body_lints(linter: &mut Linter<'_>, typed: &Typed) -> LResult<()> {
    let statics: FxMap<u32, ()> = typed
        .initializers
        .iter()
        .filter(|i| i.kind == InitKind::StaticMut)
        .map(|i| i.def)
        .chain(typed.imported_mut_statics.iter().copied())
        .map(|def| (def, ()))
        .collect();
    // The matches with an unreachable arm, by body.
    let p = &typed.patterns;
    let mut pending: FxMap<(u32, u32), Vec<u32>> = FxMap::default();
    for (at, m) in p.matches.iter().enumerate() {
        if !p.arms[m.first as usize..m.end as usize]
            .iter()
            .all(|arm| arm.useful)
        {
            pending.entry((m.file, m.root)).or_default().push(at as u32);
        }
    }
    let provenance = Candidates::collect(linter, typed);
    let calls = Calls::default();
    let mut unsafety = Unsafety {
        queue: typed.unsafety.queue(&typed.functions, &typed.initializers),
        bodies: super::unsafeops::Bodies::default(),
    };
    unsafety.through(linter, 0)?;
    let bodies = typed
        .functions
        .iter()
        .map(|f| (f.def, f.body))
        .chain(typed.initializers.iter().map(|i| (i.def, i.value)));
    let mut scratch = Scratch::default();
    for (at, (def, (file, root))) in bodies.enumerate() {
        unsafety.through(linter, at as u32 + 1)?;
        let matches = pending.remove(&(file, root)).unwrap_or_default();
        let root = NodeId::from_index(root);
        let mut parent = None;
        if statics.is_empty() && !provenance.in_file(file) {
            if matches.is_empty() {
                continue;
            }
            // Without closures the body is one unit, its matches in
            // match order.
            let ast = &linter.k.files[file as usize].ast;
            let found = parents(ast, root);
            if !found.keys().any(|&node| {
                matches!(
                    ast.node(NodeId::from_index(node)).kind,
                    Kind::Closure { .. }
                )
            }) {
                for &at in &matches {
                    report_arms(linter, typed, &p.matches[at as usize], &found)?;
                }
                continue;
            }
            parent = Some(found);
        }
        check_body(
            linter,
            typed,
            (&statics, &provenance, &calls),
            (def, file, root, parent),
            &matches,
            &mut scratch,
        )?;
    }
    // Matches of other bodies, in match order.
    let mut rest: Vec<u32> = pending.into_values().flatten().collect();
    rest.sort_unstable();
    for at in rest {
        let m = &p.matches[at as usize];
        let parent = parents(
            &linter.k.files[m.file as usize].ast,
            NodeId::from_index(m.root),
        );
        report_arms(linter, typed, m, &parent)?;
    }
    Ok(())
}

/// The late lint pass's call lints: each body's invalid atomic orderings,
/// null arguments and implicit autorefs of raw pointer places, per
/// closure unit in that order (see the module docs).
pub fn check_call_lints(linter: &mut Linter<'_>, typed: &Typed) -> LResult<()> {
    let atomics = super::atomics::collect(linter, typed).into_iter();
    let nulls = super::nullargs::collect(linter, typed).into_iter();
    let autorefs = super::autorefs::collect(linter, typed).into_iter();
    let mut found: Vec<(u64, Lint, u32)> = atomics
        .map(|(key, at)| (key, Lint::InvalidAtomicOrdering, at))
        .chain(nulls.map(|(key, at)| (key, Lint::InvalidNullArguments, at)))
        .chain(autorefs.map(|(key, at)| (key, Lint::DangerousImplicitAutorefs, at)))
        .collect();
    if found.is_empty() {
        return Ok(());
    }
    // A call's findings in argument order.
    found.sort_by_key(|f| f.0);
    let mut files: Vec<u32> = found.iter().map(|f| (f.0 >> 32) as u32).collect();
    files.dedup();
    let calls = Calls { found, files };
    let (statics, provenance) = (FxMap::default(), Candidates::default());
    let bodies = typed
        .functions
        .iter()
        .map(|f| (f.def, f.body))
        .chain(typed.initializers.iter().map(|i| (i.def, i.value)));
    let mut scratch = Scratch::default();
    for (def, (file, root)) in bodies {
        if calls.files.binary_search(&file).is_ok() {
            let at = (def, file, NodeId::from_index(root), None);
            let sources = (&statics, &provenance, &calls);
            check_body(linter, typed, sources, at, &[], &mut scratch)?;
        }
    }
    Ok(())
}

/// The late call lints found ([`check_call_lints`]), by call.
#[derive(Default)]
struct Calls {
    /// `(node_key(file, call), lint, report offset)`, sorted by call.
    found: Vec<(u64, Lint, u32)>,
    /// The files holding a finding, sorted.
    files: Vec<u32>,
}

impl Calls {
    /// The findings at call `node` of `file`.
    fn at(&self, file: u32, node: NodeId) -> &[(u64, Lint, u32)] {
        let key = crate::names::node_key(file, node.index());
        let lo = self.found.partition_point(|f| f.0 < key);
        let hi = self.found.partition_point(|f| f.0 <= key);
        &self.found[lo..hi]
    }
}

/// The bodies' unsafety in body order, and the parents of the latest
/// body with a lint use.
struct Unsafety<'a> {
    queue: UnsafeQueue<'a>,
    bodies: super::unsafeops::Bodies,
}

impl Unsafety<'_> {
    /// Reports the unsafety of the bodies ranked up to `rank`.
    fn through(&mut self, linter: &mut Linter<'_>, rank: u32) -> LResult<()> {
        let bodies = &mut self.bodies;
        let mut lint = |kind, lint: &_| super::unsafeops::report(linter, bodies, kind, lint);
        self.queue.through(rank, &mut lint, |e| {
            LintError::new(e.file, e.offset, e.message)
        })
    }
}

/// Buffers reused across bodies.
#[derive(Default)]
struct Scratch {
    stack: Vec<(NodeId, u32)>,
    children: Vec<NodeId>,
    /// Per closure unit (0 the body itself), its parent unit.
    units: Vec<u32>,
    /// The references found: their unit, node and report offset.
    found: Vec<(u32, NodeId, u32)>,
    /// The provenance casts found in postorder, with their unit.
    casts: Vec<(u32, NodeId)>,
    /// The linted pointer transmutes, in source order (the body's own).
    transmutes: Vec<NodeId>,
    /// The late call lints found ([`Calls`]): their unit, lint, call and
    /// report offset, in source order.
    calls: Vec<(u32, Lint, NodeId, u32)>,
}

/// A walk entry's tag bits over its unit: a provenance cast's visit after
/// its operands, and a node inside an inline `const` block.
const POST: u32 = 1 << 31;
const INLINE: u32 = 1 << 30;
const UNIT: u32 = INLINE - 1;

/// The lints of body `root` of `def` in `file`, whose matches with an
/// unreachable arm are `matches` (in match order), and whose nodes'
/// parents are `parent` when known.
fn check_body(
    linter: &mut Linter<'_>,
    typed: &Typed,
    (statics, provenance, calls): (&FxMap<u32, ()>, &Candidates, &Calls),
    (def, file, root, parent): (u32, u32, NodeId, Option<FxMap<u32, u32>>),
    matches: &[u32],
    s: &mut Scratch,
) -> LResult<()> {
    let p = &typed.patterns;
    let ast = &linter.k.files[file as usize].ast;
    // Each match node's unit, filled by the walk.
    let mut match_unit: FxMap<u32, u32> = matches
        .iter()
        .map(|&at| (p.matches[at as usize].node, 0))
        .collect();
    let transmutes =
        provenance.in_file(file) && crate::types::const_fn_or_assoc_const(linter.k, typed, def);
    s.units.clear();
    s.units.push(0);
    s.found.clear();
    s.casts.clear();
    s.transmutes.clear();
    s.calls.clear();
    s.stack.push((root, 0));
    while let Some((node, tag)) = s.stack.pop() {
        if tag & POST != 0 {
            s.casts.push((tag & UNIT, node));
            continue;
        }
        let (mut unit, mut inline) = (tag & UNIT, tag & INLINE);
        match ast.node(node).kind {
            Kind::Closure { .. } => {
                s.units.push(unit);
                unit = s.units.len() as u32 - 1;
            }
            Kind::Block {
                flavor: BlockFlavor::Const,
                ..
            } => inline = INLINE,
            _ => {}
        }
        if let Some(u) = match_unit.get_mut(&node.index()) {
            *u = unit;
        }
        if let Some((at, offset)) = static_ref(ast, typed, statics, file, node) {
            s.found.push((unit, at, offset));
        }
        if !calls.found.is_empty() {
            let found = calls.at(file, node).iter();
            s.calls
                .extend(found.map(|&(_, lint, at)| (unit, lint, node, at)));
        }
        match provenance.at(file, node) {
            // Only the const body's own (not a closure's or an inline
            // `const` block's).
            Some(Found::Transmute) => {
                if transmutes && unit == 0 && inline == 0 {
                    s.transmutes.push(node);
                }
            }
            // Popped after its operands.
            Some(_) => s.stack.push((node, unit | POST)),
            None => {}
        }
        s.children.clear();
        walk::children(ast, node, &mut s.children);
        // Nested items are their own bodies.
        let children = s
            .children
            .iter()
            .rev()
            .filter(|&&c| !matches!(ast.node(c).kind, Kind::Item(_)));
        s.stack.extend(children.map(|&c| (c, unit | inline)));
    }
    if s.found.is_empty()
        && matches.is_empty()
        && s.casts.is_empty()
        && s.transmutes.is_empty()
        && s.calls.is_empty()
    {
        return Ok(());
    }
    let parent = parent.unwrap_or_else(|| parents(ast, root));
    // Each unit's casts (in postorder), references (in source order) and
    // matches (in match order), found by unit.
    s.casts.sort_by_key(|c| c.0);
    s.found.sort_by_key(|f| f.0);
    // Per unit its atomic orderings, then its null arguments.
    s.calls
        .sort_by_key(|f| (f.0, f.1 == Lint::InvalidNullArguments));
    let mut by_unit: Vec<(u32, u32)> = matches
        .iter()
        .map(|&at| {
            (
                match_unit
                    .get(&p.matches[at as usize].node)
                    .copied()
                    .unwrap_or(0),
                at,
            )
        })
        .collect();
    by_unit.sort_by_key(|m| m.0);
    for unit in postorder(&s.units) {
        let lo = s.calls.partition_point(|f| f.0 < unit);
        let hi = s.calls.partition_point(|f| f.0 <= unit);
        for k in lo..hi {
            let (_, lint, node, at) = s.calls[k];
            let levels = node_levels(linter, def, file, (root, &parent), node)?;
            let message = match lint {
                Lint::InvalidAtomicOrdering => super::atomics::INVALID,
                Lint::DangerousImplicitAutorefs => super::autorefs::AUTOREF,
                _ => NULL_ARGUMENT,
            };
            linter.report(&levels, lint, LintError::new(file, at, message))?;
        }
        let transmutes = if unit == 0 {
            s.transmutes.as_slice()
        } else {
            &[]
        };
        let lo = s.casts.partition_point(|c| c.0 < unit);
        let hi = s.casts.partition_point(|c| c.0 <= unit);
        let casts = s.casts[lo..hi].iter().map(|c| c.1);
        for node in transmutes.iter().copied().chain(casts) {
            let Some(form) = provenance.at(file, node) else {
                continue;
            };
            let levels = node_levels(linter, def, file, (root, &parent), node)?;
            let at = ast.node(node).span.lo;
            linter.report(
                &levels,
                form.lint(),
                LintError::new(file, at, form.message()),
            )?;
        }
        let lo = s.found.partition_point(|f| f.0 < unit);
        let hi = s.found.partition_point(|f| f.0 <= unit);
        for k in lo..hi {
            let (_, node, at) = s.found[k];
            let levels = node_levels(linter, def, file, (root, &parent), node)?;
            let message = match levels.level(Lint::StaticMutRefs) {
                Level::Warn => DISCOURAGED,
                _ => DENIED,
            };
            linter.report(
                &levels,
                Lint::StaticMutRefs,
                LintError::new(file, at, message),
            )?;
        }
        let lo = by_unit.partition_point(|m| m.0 < unit);
        let hi = by_unit.partition_point(|m| m.0 <= unit);
        for &(_, at) in &by_unit[lo..hi] {
            report_arms(linter, typed, &p.matches[at as usize], &parent)?;
        }
    }
    Ok(())
}

/// The units of tree `units` (each unit's parent, the root 0 its own;
/// numbered in source preorder), children before their parent, siblings
/// in source order.
fn postorder(units: &[u32]) -> Vec<u32> {
    let mut children: Vec<Vec<u32>> = vec![Vec::new(); units.len()];
    for (unit, &parent) in units.iter().enumerate().skip(1) {
        children[parent as usize].push(unit as u32);
    }
    let mut out = Vec::with_capacity(units.len());
    let mut stack = vec![(0u32, 0usize)];
    while let Some(&mut (unit, ref mut next)) = stack.last_mut() {
        match children[unit as usize].get(*next) {
            Some(&child) => {
                *next += 1;
                stack.push((child, 0));
            }
            None => {
                out.push(unit);
                stack.pop();
            }
        }
    }
    out
}

/// The lint's node and report offset when `node` forms a reference to a
/// `static mut`.
fn static_ref(
    ast: &Ast,
    typed: &Typed,
    statics: &FxMap<u32, ()>,
    file: u32,
    node: NodeId,
) -> Option<(NodeId, u32)> {
    let names = |at: NodeId| names_static(ast, typed, statics, file, at);
    let lo = |at: NodeId| ast.node(at).span.lo;
    match ast.node(node).kind {
        Kind::Unary {
            op: UnOp::Borrow | UnOp::BorrowMut,
            operand,
        } if names(operand) => Some((node, lo(node))),
        Kind::MethodCall(id)
            if names(ast.method(id).receiver) && takes_reference(typed, file, node) =>
        {
            Some((node, lo(ast.method(id).receiver)))
        }
        Kind::GenericMethodCall { receiver, .. }
            if names(receiver) && takes_reference(typed, file, node) =>
        {
            Some((node, lo(receiver)))
        }
        Kind::Let(id) => {
            let stmt = ast.let_stmt(id);
            let init = stmt.init?;
            let Kind::Binding { by_ref: true, .. } = ast.node(ungrouped(ast, stmt.pat)).kind else {
                return None;
            };
            names(init).then(|| {
                (
                    node,
                    if stmt.els.is_some() {
                        lo(node)
                    } else {
                        lo(stmt.pat)
                    },
                )
            })
        }
        _ => None,
    }
}

/// Whether place expression `node` names a `static mut`, through groups
/// and field projections.
fn names_static(
    ast: &Ast,
    typed: &Typed,
    statics: &FxMap<u32, ()>,
    file: u32,
    mut node: NodeId,
) -> bool {
    loop {
        match ast.node(node).kind {
            Kind::Group(inner) | Kind::Field { value: inner, .. } => node = inner,
            Kind::Name | Kind::Path { .. } => {
                return typed
                    .value_ref(file, node)
                    .is_some_and(|def| statics.contains_key(&def));
            }
            _ => return false,
        }
    }
}

fn ungrouped(ast: &Ast, mut node: NodeId) -> NodeId {
    while let Kind::Group(inner) = ast.node(node).kind {
        node = inner;
    }
    node
}

/// Whether the method dot call `node` selected takes its receiver by
/// reference (its signature's first input is a reference type).
fn takes_reference(typed: &Typed, file: u32, node: NodeId) -> bool {
    let key = crate::names::node_key(file, node.index());
    let lo = typed.facts.partition_point(|&(k, _)| k < key);
    typed.facts[lo..]
        .iter()
        .take_while(|&&(k, _)| k == key)
        .any(|&(_, fact)| {
            let Fact::Method { callee, .. } = fact else {
                return false;
            };
            let TyKind::FnItem { sig, .. } = typed.types.kind(callee) else {
                return false;
            };
            let TyKind::Function { params, .. } = typed.types.kind(sig) else {
                return false;
            };
            typed
                .types
                .list(params)
                .first()
                .is_some_and(|&p| matches!(typed.types.kind(p), TyKind::Reference { .. }))
        })
}
