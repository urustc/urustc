//! `unused_must_use` on discarded values, after rustc_lint's
//! `UnusedResults`.
//!
//! The expression of each `;` statement is examined through groups, block
//! tails and expansion tails; a `return` is never linted. Its type is
//! examined first (`is_ty_must_use`): a `#[must_use]` struct or enum warns, a
//! tuple warns once per must-use element, a nonempty array once for its
//! element type, a box or pinned pointer for what it points to, an object
//! or opaque type for a `#[must_use]` trait; unit, `!` and types uninhabited
//! from the body's module are trivial. A direct call of a `#[must_use]`
//! function, or a dot call of a `#[must_use]` method, then warns whatever
//! its type. Only when neither warned and the type is not trivial does an
//! operator or borrow whose value is discarded warn. The lint's level is the
//! statement's: its lint scope (the statement's own attributes included), or
//! its body's definition.

use super::{LResult, Levels, Lint, LintError, Linter, Scope};
use crate::names::{DefKind, walk};
use crate::syntax::{Kind, NodeId, UnOp};
use crate::types::{Typed, ty};

/// A `;` statement's expression in the body of `def`.
#[derive(Clone, Copy, Debug)]
pub struct Discard {
    pub def: u32,
    pub file: u32,
    pub expr: NodeId,
    /// The innermost lint scope, or [`crate::names::NONE`].
    pub scope: u32,
}

/// What body construction records for the lints, in body order.
#[derive(Default)]
pub struct BodyLints {
    pub scopes: Vec<Scope>,
    pub discards: Vec<Discard>,
}

/// Lints every discarded expression, in body order, at its lint scope's
/// levels (`scoped`, from [`Linter::scope_levels`], which also checks the
/// scopes' attribute contracts). This is rustc's late lint pass, which
/// runs only once borrowck has passed: an executable's initialization
/// check comes first.
pub fn check_discards(
    linter: &mut Linter<'_>,
    typed: &Typed,
    lints: &BodyLints,
    scoped: &[Levels],
) -> LResult<()> {
    for discard in &lints.discards {
        let levels = match scoped.get(discard.scope as usize) {
            Some(&levels) => levels,
            None => linter.levels(discard.def)?,
        };
        if levels.suppressed(Lint::UnusedMustUse) {
            continue;
        }
        let file = discard.file;
        let source = &linter.k.files[file as usize];
        let ast = &source.ast;
        let expr = discarded(ast, &source.configured, discard.expr);
        let at = ast.node(expr).span.lo;
        let kind = ast.node(expr).kind;
        if matches!(kind, Kind::Return(_)) {
            continue;
        }
        let ty = typed.node_types[file as usize][expr.index() as usize];
        let module = linter.k.scopes[linter.k.defs[discard.def as usize].scope as usize].module;
        let mut paths = Vec::new();
        let marked = type_paths(linter, typed, module, ty, &mut paths);
        for text in paths {
            linter.report(&levels, Lint::UnusedMustUse, LintError::new(file, at, text))?;
        }
        let callee = match kind {
            Kind::Call { callee, .. } => must_use_callee(linter, typed, file, callee),
            // A dot call's selected method (rustc's type-dependent
            // definition: a trait method's declaration).
            Kind::MethodCall(_) | Kind::GenericMethodCall { .. } => typed
                .method_callee(file, expr)
                .and_then(|def| linter.must_use_of(def)),
            _ => None,
        };
        if let Some(message) = callee {
            let text = result_text(&message);
            linter.report(&levels, Lint::UnusedMustUse, LintError::new(file, at, text))?;
            continue;
        }
        if marked {
            continue;
        }
        let what = match kind {
            Kind::Binary { op, .. } if !op.assigns() => "operation",
            Kind::Unary {
                op: UnOp::Negate | UnOp::Not | UnOp::Deref,
                ..
            } => "operation",
            Kind::Unary {
                op: UnOp::Borrow | UnOp::BorrowMut,
                ..
            } => "borrow",
            _ => continue,
        };
        let text = format!("unused {what} that must be used");
        linter.report(&levels, Lint::UnusedMustUse, LintError::new(file, at, text))?;
    }
    Ok(())
}

/// The expression whose value a statement discards: through groups,
/// attributes and the tails of blocks and expansions.
fn discarded(
    ast: &crate::syntax::Ast,
    configured: &crate::syntax::config::Configured,
    mut expr: NodeId,
) -> NodeId {
    loop {
        expr = match ast.node(expr).kind {
            Kind::Group(inner) => inner,
            Kind::Attributed { .. } => match walk::active(ast, configured, expr) {
                Some(owned) if owned != expr => owned,
                _ => return expr,
            },
            Kind::Block {
                tail: Some(tail), ..
            }
            | Kind::Expansion {
                tail: Some(tail), ..
            } => tail,
            Kind::Label { body, .. } => match ast.node(body).kind {
                Kind::Block {
                    tail: Some(tail), ..
                } => tail,
                _ => return expr,
            },
            _ => return expr,
        };
    }
}

/// A `#[must_use]` item's warning text from its message.
fn result_text(message: &Option<String>) -> String {
    match message {
        Some(message) => format!("unused must_use result: {message}"),
        None => "unused must_use result".to_owned(),
    }
}

/// rustc's `is_ty_must_use` from `module`: pushes the warning text of
/// every must-use path of `ty` and returns whether it found one (a
/// trivial type, suppressed, counts).
fn type_paths(
    linter: &Linter<'_>,
    typed: &Typed,
    module: u32,
    ty: ty::TyId,
    out: &mut Vec<String>,
) -> bool {
    if ty == ty::UNIT || ty == ty::NEVER || !typed.inhabited_from(linter.k, module, ty) {
        return true;
    }
    let mut declared = |def: u32| match linter.must_use_of(def) {
        Some(message) => {
            out.push(result_text(&message));
            true
        }
        None => false,
    };
    match typed.types.kind(ty) {
        ty::TyKind::Adt { def, targs, .. } => {
            let targs = typed.types.list(targs);
            match stands_for(linter, typed, module, def, targs) {
                Some(held) => type_paths(linter, typed, module, held, out),
                None => declared(def),
            }
        }
        // An object's trait (rustc's `MustUsePath::TraitObject`).
        ty::TyKind::Dynamic { shape, .. } => match typed.types.list(shape).first() {
            Some(&def) if def != crate::names::NONE => declared(def),
            _ => false,
        },
        // A closure is lazy (rustc's `MustUsePath::Closure`).
        ty::TyKind::Closure { .. } => {
            out.push("unused closure that must be used".to_owned());
            true
        }
        ty::TyKind::Tuple(list) => {
            let mut any = false;
            for &elem in typed.types.list(list) {
                any |= type_paths(linter, typed, module, elem, out);
            }
            any
        }
        ty::TyKind::Array { elem, .. } if array_len(typed, ty) != 0 => {
            type_paths(linter, typed, module, elem, out)
        }
        // A rigid projection's declared self bounds, elaborated through
        // their supertraits (rustc's alias arm).
        ty::TyKind::Projection { def, .. } => match bound_must_use(linter, typed, def) {
            Some(message) => {
                out.push(result_text(&message));
                true
            }
            None => false,
        },
        // An opaque type's published trait bounds likewise (rustc's
        // opaque arm over its explicit item self bounds).
        ty::TyKind::Opaque { id, .. } => {
            let Some(decl) = typed.opaques.decls.get(id as usize) else {
                return false;
            };
            let roots: Vec<u32> = decl.refs.iter().map(|r| r.def).collect();
            match elaborated_must_use(linter, typed, roots) {
                Some(message) => {
                    out.push(result_text(&message));
                    true
                }
                None => false,
            }
        }
        _ => false,
    }
}

/// The type argument that decides for an application of `def`: a `Box`'s
/// or `Pin`'s, and the only value a `Result` or `ControlFlow` can hold
/// when its error or break type has none from `module`.
fn stands_for(
    linter: &Linter<'_>,
    typed: &Typed,
    module: u32,
    def: u32,
    targs: &[u32],
) -> Option<ty::TyId> {
    let imported = &linter.k.imported;
    let role = |tag| imported.role_of(tag, def);
    let never = |at: usize| !typed.inhabited_from(linter.k, module, targs[at]);
    if def == linter.k.owned_box_def() || role(crate::metadata::LANG_ROLE) == Some("pin") {
        return targs.first().copied();
    }
    match role(crate::metadata::DIAGNOSTIC_ROLE) {
        Some("Result") if never(1) => Some(targs[0]),
        Some("ControlFlow") if never(0) => Some(targs[1]),
        _ => None,
    }
}

/// The message of the first `#[must_use]` trait among associated type
/// `decl`'s trait bounds on itself and their supertraits, in rustc's
/// `elaborate(..).filter_only_self()` order: a stack, the written bounds
/// pushed in order and popped last first, each popped trait's direct
/// supertraits pushed after it; a trait is visited once.
fn bound_must_use(linter: &Linter<'_>, typed: &Typed, decl: u32) -> Option<Option<String>> {
    let traits = &typed.traits;
    let own = |targs: ty::List| {
        typed.types.list(targs).first().is_some_and(
            |&s| matches!(typed.types.kind(s), ty::TyKind::Projection { def, .. } if def == decl),
        )
    };
    let roots: Vec<u32> = traits
        .preds_of(decl)
        .iter()
        .filter(|p| own(p.tref.targs))
        .map(|p| p.tref.def)
        .collect();
    elaborated_must_use(linter, typed, roots)
}

/// [`bound_must_use`]'s elaboration from the written trait bounds
/// `roots` (definitions; non-trait ones skipped).
fn elaborated_must_use(
    linter: &Linter<'_>,
    typed: &Typed,
    roots: Vec<u32>,
) -> Option<Option<String>> {
    let traits = &typed.traits;
    let mut seen: crate::names::FxMap<u32, ()> = crate::names::FxMap::default();
    let mut stack: Vec<u32> = Vec::new();
    for def in roots {
        if traits.of_def.contains_key(&def) && seen.insert(def, ()).is_none() {
            stack.push(def);
        }
    }
    while let Some(def) = stack.pop() {
        if let Some(message) = linter.must_use_of(def) {
            return Some(message);
        }
        for p in traits.supers_of(def) {
            if traits.of_def.contains_key(&p.tref.def) && seen.insert(p.tref.def, ()).is_none() {
                stack.push(p.tref.def);
            }
        }
    }
    None
}

fn array_len(typed: &Typed, ty: ty::TyId) -> u64 {
    match typed.types.kind(ty) {
        ty::TyKind::Array { len_lo, len_hi, .. } => u64::from(len_lo) | u64::from(len_hi) << 32,
        _ => 0,
    }
}

/// The `#[must_use]` message of a callee that names a function directly.
fn must_use_callee(
    linter: &Linter<'_>,
    typed: &Typed,
    file: u32,
    mut callee: NodeId,
) -> Option<Option<String>> {
    let ast = &linter.k.files[file as usize].ast;
    while let Kind::Group(inner) = ast.node(callee).kind {
        callee = inner;
    }
    if !matches!(
        ast.node(callee).kind,
        Kind::Name | Kind::Path { .. } | Kind::Qualified { .. }
    ) {
        return None;
    }
    let def = typed.value_ref(file, callee)?;
    if linter.k.defs[def as usize].kind != DefKind::Function {
        return None;
    }
    linter.must_use_of(def)
}
