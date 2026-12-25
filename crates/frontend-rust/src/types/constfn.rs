//! Const function eligibility: every `const fn` body, used or not,
//! calls only `const fn`s and constructors, never compares raw pointers
//! and never casts a pointer to an integer (rustc's const checker; an
//! evaluation cannot know an address).
//!
//! The walk covers every branch, as rustc's checker sees every reachable
//! block of the body's MIR, taken or not (`if false { g() }` is
//! rejected), but not the statements after a diverging one, which MIR
//! builds into no reachable block (`return 0; g()` is accepted), nor a
//! call whose operand diverges. Nested items and closure bodies are their
//! own bodies; calling a closure is a non-const call. A violation is
//! reported at the body's root block (the reference's position), the
//! first in definition order and walk order.
//!
//! The pass reads the typed node facts once per body node, with an
//! explicit stack, so its work is linear in the const bodies' size.

use super::ty::{self, TyId, TyKind};
use super::{Fact, TypeError, Typed};
use crate::names::{Crate, DefKind, FxMap, NONE, SourceFile, node_key, walk};
use crate::syntax::{ItemKind, Kind, NodeId};

const CALL: &str = "non-const calls are not allowed in const functions";
/// A call of a closure that is not `const`.
const NONCONST_CLOSURE: &str = "non-const closures cannot be called in a const context";
/// A call through a callable bound that is not `const`.
const UNKNOWN_CALLEE: &str = "call requires a known function type";
/// A call of a runtime-only intrinsic (a volatile access or an atomic
/// method) in a constant context.
pub(super) const RUNTIME_ONLY: &str =
    "runtime-only intrinsic is not allowed during constant evaluation";

/// A comptime function called where code runs.
pub(super) const COMPTIME_CALL: &str = "comptime functions can only be called at compile time";

impl super::body::Body<'_, '_> {
    /// Notes a call of comptime function `def` at `node` in a runtime
    /// body: a function's (a `const fn`'s too) that is not comptime
    /// itself, outside an inline `const` block and a constant argument.
    /// The body reports its first once typed, after its type errors.
    pub(super) fn check_comptime_call(&mut self, node: NodeId, def: u32) {
        if self.comptime_call.is_some()
            || self.cx.k.defs[def as usize].kind != DefKind::Function
            || !self.cx.is_comptime(def)
        {
            return;
        }
        let runtime = self.cx.k.defs[self.def as usize].kind == DefKind::Function
            && self.const_depth == 0
            && self.cx.anon.depth == 0
            && !self.cx.is_comptime(self.def);
        if runtime {
            self.comptime_call = Some(node);
        }
    }
}

/// Checks every `const fn` body of the crate, in definition order, with
/// a const impl's members and a const trait's provided members but its
/// non-const ones (`const_trait_impl`); another body's calls, its
/// callees' `const` bounds ([`super::constcall::bound_error`]).
pub fn check_const_fns(
    k: &Crate,
    typed: &Typed,
    expansion: &crate::expand::State,
) -> Result<(), TypeError> {
    let mut stack = Vec::new();
    let mut children = Vec::new();
    let traits = &typed.traits;
    let const_bounds = super::constcall::any_const_bound(k, typed);
    for (def, d) in k
        .own_defs()
        .map(|def| (def as usize, &k.defs[def as usize]))
    {
        let def = def as u32;
        if d.file == NONE || d.kind != DefKind::Function {
            continue;
        }
        let ast = &k.files[d.file as usize].ast;
        let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
            continue;
        };
        let ItemKind::Function(sig) = ast.item(id).kind else {
            continue;
        };
        let Some(body) = sig.body else {
            continue;
        };
        let check = Check {
            k,
            typed,
            expansion,
            file: d.file,
            owner: def,
            index: None,
        };
        if !(sig.is_const || const_member(typed, def)) {
            if const_bounds
                && let Some((at, message)) = check.runtime_bounds(body, &mut stack, &mut children)
            {
                return Err(TypeError::new(d.file, ast.node(at).span.lo, message));
            }
            continue;
        }
        if !traits.unchecked_const.contains_key(&def) {
            check.const_body(body, &mut stack, &mut children)?;
        }
    }
    Ok(())
}

/// Whether function `def` is `const` as a member of a `const` impl or
/// a `const` trait (one its trait does not mark non-const).
fn const_member(typed: &Typed, def: u32) -> bool {
    let traits = &typed.traits;
    let in_const_impl = traits.impl_member.get(&def).is_some_and(|&at| {
        traits
            .const_items
            .contains_key(&traits.impls[at as usize].self_def)
    }) || traits.const_inherent.contains_key(&def);
    let in_const_trait = traits.member_of.get(&def).is_some_and(|&t| {
        traits
            .const_items
            .contains_key(&traits.decls[t as usize].def)
    }) && !traits.nonconst_members.contains_key(&def);
    in_const_impl || in_const_trait
}

/// Whether body owner `def` is a `const fn` (declared, or a const member) or
/// an associated constant: rustc's contexts of
/// `ptr_to_integer_transmute_in_consts` ([`crate::lints::provenance`]).
pub fn const_fn_or_assoc_const(k: &Crate, typed: &Typed, def: u32) -> bool {
    let Some(d) = k.defs.get(def as usize) else {
        return false;
    };
    match d.kind {
        DefKind::Const => typed.is_assoc_const(k, def),
        DefKind::Function if d.file != NONE => is_const_fn(k, typed, def),
        _ => false,
    }
}

/// Whether item `def` is a `const fn`: declared so here, by its library
/// or by its provider, or a const member.
pub fn is_const_fn(k: &Crate, typed: &Typed, def: u32) -> bool {
    let d = &k.defs[def as usize];
    if d.kind != DefKind::Function {
        return false;
    }
    if d.file == NONE {
        return match k.imported.contains(def) {
            true => k.imported.const_fn(def),
            false => k.library_const_fn(def),
        };
    }
    let ast = &k.files[d.file as usize].ast;
    let declared = match ast.node(NodeId::from_index(d.node)).kind {
        Kind::Item(id) => matches!(ast.item(id).kind, ItemKind::Function(sig) if sig.is_const),
        _ => false,
    };
    declared || const_member(typed, def)
}

/// Const-checks typed `const fn` `def`'s body (`body` in `file`) as the
/// constant machine first runs it: the reference checks a body an
/// evaluation runs before running it, in every view and ahead of later
/// bodies' errors (`if b { rt() } else { 5 }` evaluated at `false` is
/// the non-const call).
pub(super) fn check_on_entry(
    (k, typed, expansion): (&Crate, &Typed, &crate::expand::State),
    index: Option<&FxMap<u64, (u32, u32)>>,
    (file, def, body): (u32, u32, NodeId),
) -> Result<(), TypeError> {
    if typed.traits.unchecked_const.contains_key(&def) {
        return Ok(());
    }
    let check = Check {
        k,
        typed,
        expansion,
        file,
        owner: def,
        index,
    };
    check.const_body(body, &mut Vec::new(), &mut Vec::new())
}

struct Check<'a> {
    k: &'a Crate,
    typed: &'a Typed,
    /// The macro allowances of the checked bodies' syntax.
    expansion: &'a crate::expand::State,
    file: u32,
    /// The checked item (its const bounds prove const trait calls).
    owner: u32,
    /// The facts' index while typing continues (an evaluation's, before
    /// the final sort: [`super::anon::EarlyFacts`]).
    index: Option<&'a FxMap<u64, (u32, u32)>>,
}

/// A violation: its message and, for a const trait call's, the call
/// (else the body's root).
type Violation = (&'static str, Option<NodeId>);

impl Typed {
    /// Whether the expression at `node` has type `!`.
    pub(super) fn diverges(&self, file: u32, node: NodeId) -> bool {
        self.node_types[file as usize].get(node.index() as usize) == Some(&ty::NEVER)
    }

    /// Appends the statements of the block at `block` and its tail to
    /// `out`, up to the first statement that diverges, whose expression or
    /// `let` initializer has type `!`: MIR has no reachable block for the
    /// code after it.
    pub(super) fn reached_statements(
        &self,
        source: &SourceFile,
        file: u32,
        block: NodeId,
        out: &mut Vec<NodeId>,
    ) {
        let ast = &source.ast;
        let Kind::Block { stmts, tail, .. } = ast.node(block).kind else {
            return;
        };
        for &raw in ast.list(stmts) {
            let stmt = walk::node_id(raw);
            out.push(stmt);
            let Some(stmt) = walk::active(ast, &source.configured, stmt) else {
                continue;
            };
            let value = match ast.node(stmt).kind {
                Kind::Statement { expr, .. } => Some(expr),
                Kind::Let(id) => ast.let_stmt(id).init,
                Kind::Item(_) | Kind::EmptyStatement => None,
                _ => Some(stmt),
            };
            if value.is_some_and(|value| self.diverges(file, value)) {
                return;
            }
        }
        out.extend(tail);
    }
}

impl Check<'_> {
    fn ty(&self, node: NodeId) -> TyId {
        self.typed.node_types[self.file as usize]
            .get(node.index() as usize)
            .copied()
            .unwrap_or(NONE)
    }

    fn diverges(&self, node: NodeId) -> bool {
        self.typed.diverges(self.file, node)
    }

    /// The first call in the runtime body at `root` whose callee's `const`
    /// bounds do not hold, if any, and its error.
    fn runtime_bounds(
        &self,
        root: NodeId,
        stack: &mut Vec<NodeId>,
        children: &mut Vec<NodeId>,
    ) -> Option<(NodeId, &'static str)> {
        let source = &self.k.files[self.file as usize];
        let ast = &source.ast;
        stack.clear();
        stack.push(root);
        while let Some(node) = stack.pop() {
            let callee = match ast.node(node).kind {
                Kind::Attributed { .. } if walk::is_disabled(&source.configured, node) => continue,
                Kind::Item(_) => continue,
                Kind::Call { callee, .. } => Some(self.ty(callee)),
                Kind::MethodCall(_) | Kind::GenericMethodCall { .. } => self.method_callee(node),
                _ => None,
            };
            if let Some(message) = callee.and_then(|c| {
                super::constcall::bound_error(self.k, self.typed, self.owner, c, false)
            }) {
                return Some((node, message));
            }
            children.clear();
            walk::children(ast, node, children);
            stack.extend(children.iter().rev());
        }
        None
    }

    /// The first violation in the `const fn` body at `root` as its error.
    fn const_body(
        &self,
        root: NodeId,
        stack: &mut Vec<NodeId>,
        children: &mut Vec<NodeId>,
    ) -> Result<(), TypeError> {
        let mut text = None;
        let violation = self.body(root, (stack, children), &mut text);
        // A constant's pattern is tested once the body's calls are const.
        let text = text.map(|at| (super::constpat::TEXT_PATTERN, Some(at)));
        let Some((message, at)) = violation.or(text) else {
            return Ok(());
        };
        let offset = self.k.files[self.file as usize]
            .ast
            .node(at.unwrap_or(root))
            .span
            .lo;
        Err(TypeError::new(self.file, offset, message))
    }

    /// The first violation in the body at `root`, if any; `text` is its
    /// first pattern that tests a constant's text.
    fn body(
        &self,
        root: NodeId,
        (stack, children): (&mut Vec<NodeId>, &mut Vec<NodeId>),
        text: &mut Option<NodeId>,
    ) -> Option<Violation> {
        let source = &self.k.files[self.file as usize];
        let ast = &source.ast;
        stack.clear();
        stack.push(root);
        while let Some(node) = stack.pop() {
            children.clear();
            if let Some(violation) = self.step_violation(node) {
                return Some(violation);
            }
            let pat = match ast.node(node).kind {
                Kind::Arm { pat, .. } | Kind::LetCondition { pat, .. } => Some(pat),
                Kind::Let(id) => Some(ast.let_stmt(id).pat),
                _ => None,
            };
            let tested = pat.and_then(|pat| {
                let patterns = &self.typed.patterns;
                super::constpat::text_pattern(self.k, patterns, (self.file, pat))
            });
            match tested {
                Some((_, true)) => return Some((super::constpat::TEXT_PATTERN, None)),
                Some((at, false)) => {
                    text.get_or_insert(at);
                }
                None => {}
            }
            match ast.node(node).kind {
                Kind::Attributed { .. } if walk::is_disabled(&source.configured, node) => continue,
                // Nested items and closure bodies are their own bodies.
                Kind::Item(_) | Kind::Closure { .. } => continue,
                // So is a repeat count, an anonymous constant the typer
                // evaluated (rustc's const check of each body).
                Kind::Repeat { value, .. } => {
                    stack.push(value);
                    continue;
                }
                Kind::Block { .. } => {
                    (self.typed).reached_statements(source, self.file, node, children);
                    stack.extend(children.iter().rev());
                    continue;
                }
                Kind::Call { callee, args } => {
                    let item = self.typed.types.called_item(self.ty(callee));
                    let operands = std::iter::once(callee)
                        .chain(ast.list(args).iter().map(|&raw| walk::node_id(raw)));
                    let reached = !operands.into_iter().any(|operand| self.diverges(operand));
                    if reached && let Some(violation) = self.denial(node, item) {
                        return Some(violation);
                    }
                    if let Some(message) =
                        super::constcall::bound_error(self.k, self.typed, self.owner, item, true)
                    {
                        return Some((message, Some(node)));
                    }
                    if reached && self.runtime_only(item) {
                        return Some((RUNTIME_ONLY, None));
                    }
                    match self.trait_call(node, item) {
                        Some(Err(violation)) if reached => return Some(violation),
                        Some(_) => {}
                        None if reached && !self.callable(item) => {
                            if let Some(violation) = self.value_call(node, item) {
                                return Some(violation);
                            }
                        }
                        None => {}
                    }
                }
                // An overloaded operator is its method's call, as is a
                // source core's overloaded dereference.
                Kind::MethodCall(_) | Kind::GenericMethodCall { .. } => {
                    walk::children(ast, node, children);
                    let reached = !children.iter().any(|&operand| self.diverges(operand));
                    let callee = self.method_callee(node);
                    if reached && let Some(violation) = callee.and_then(|c| self.denial(node, c)) {
                        return Some(violation);
                    }
                    if let Some(message) = callee.and_then(|c| {
                        super::constcall::bound_error(self.k, self.typed, self.owner, c, true)
                    }) {
                        return Some((message, Some(node)));
                    }
                    if reached
                        && self
                            .method_callee(node)
                            .is_some_and(|callee| self.runtime_only(callee))
                    {
                        return Some((RUNTIME_ONLY, None));
                    }
                    match self
                        .method_callee(node)
                        .and_then(|callee| self.trait_call(node, callee))
                    {
                        Some(Err(violation)) if reached => return Some(violation),
                        Some(_) => {}
                        None if reached && !self.method_callable(node) => {
                            return Some((CALL, None));
                        }
                        None => {}
                    }
                    stack.extend(children.iter().rev());
                    continue;
                }
                Kind::Binary { .. }
                | Kind::Unary { .. }
                | Kind::Index { .. }
                | Kind::Field { .. }
                | Kind::Range { .. }
                    if let Some(callee) = self.method_callee(node) =>
                {
                    walk::children(ast, node, children);
                    let reached = !children.iter().any(|&operand| self.diverges(operand));
                    // A source core's operator trait is a source
                    // method's: a `const` impl or `[const]` bound allows
                    // it, another fails at the operator.
                    match self
                        .source_callee(callee)
                        .then(|| self.trait_call(node, callee))
                        .flatten()
                    {
                        Some(Err(violation)) if reached => return Some(violation),
                        Some(_) => {}
                        None if reached && !self.method_callable(node) => {
                            return Some((CALL, None));
                        }
                        None => {}
                    }
                    // `?` also calls `FromResidual::from_residual`.
                    if reached
                        && let Some(Err(violation)) = self
                            .residual_callee(node)
                            .and_then(|c| self.trait_call(node, c))
                    {
                        return Some(violation);
                    }
                    stack.extend(children.iter().rev());
                    continue;
                }
                // An array's constant subslice is a call of its `Index`.
                Kind::Index { value, index }
                    if matches!(ast.node(index).kind, Kind::Range { .. })
                        && !self.diverges(value) =>
                {
                    return Some((CALL, None));
                }
                // A `for` loop calls `IntoIterator::into_iter`; a source
                // core's as a source method: a `const` impl or `[const]`
                // bound allows it, another fails at the loop.
                Kind::For { iter, pat, .. } if !self.diverges(iter) => {
                    let source = self.method_callee(node).filter(|&c| self.source_callee(c));
                    if let Some(into) = source {
                        let next = self.method_callee(pat);
                        // Without the iteration traits' const feature the
                        // loop is a non-const call.
                        if self.denial(node, into).is_some() {
                            return Some((CALL, None));
                        }
                        let calls = [Some(into), next].into_iter().flatten();
                        if let Some(violation) = calls
                            .filter_map(|c| self.trait_member_call(node, c))
                            .find_map(Result::err)
                        {
                            return Some(violation);
                        }
                    } else if !self.method_callable(node) {
                        return Some((CALL, None));
                    }
                }
                Kind::Binary { op, left, .. } if op.is_comparison() => {
                    if matches!(self.kind(self.ty(left)), Some(TyKind::Pointer { .. })) {
                        return Some((super::constdrop::POINTER_COMPARE, None));
                    }
                }
                Kind::Cast { value, .. } => {
                    let from = self.kind(self.ty(value));
                    if ty::as_int(self.ty(node)).is_some()
                        && matches!(
                            from,
                            Some(
                                TyKind::Pointer { .. }
                                    | TyKind::Function { .. }
                                    | TyKind::FnItem { .. }
                            )
                        )
                    {
                        return Some((super::constdrop::POINTER_INTEGER, None));
                    }
                }
                _ => {}
            }
            walk::children(ast, node, children);
            stack.extend(children.iter().rev());
        }
        None
    }

    /// A call at `node` of trait member `callee`: allowed, or its
    /// violation; `None` for any other callee.
    fn trait_call(&self, node: NodeId, callee: TyId) -> Option<Result<(), Violation>> {
        match self.denial(node, callee) {
            Some(violation) => Some(Err(violation)),
            None => self.trait_member_call(node, callee),
        }
    }

    /// [`Check::trait_call`] by the member's constness alone.
    fn trait_member_call(&self, node: NodeId, callee: TyId) -> Option<Result<(), Violation>> {
        use super::constcall::{ConstCall, NONCONST_METHOD, UNPROVEN, classify};
        Some(match classify(self.k, self.typed, self.owner, callee)? {
            ConstCall::Allowed => Ok(()),
            ConstCall::NotConst => Err((CALL, None)),
            ConstCall::NonConstMethod => Err((NONCONST_METHOD, Some(node))),
            ConstCall::Unproven => Err((UNPROVEN, Some(node))),
        })
    }

    /// The violation of a call at `node` of const-unstable `callee`.
    fn denial(&self, node: NodeId, callee: TyId) -> Option<Violation> {
        if callee == NONE {
            return None;
        }
        let ast = &self.k.files[self.file as usize].ast;
        let at = (self.file, ast.node(node).span.lo);
        let denied = self
            .typed
            .const_denial(self.k, self.expansion, callee, at)?;
        Some((denied, Some(node)))
    }

    fn kind(&self, t: TyId) -> Option<TyKind> {
        (t != NONE).then(|| self.typed.types.kind(t))
    }

    /// Whether a callee of type `t` may be called in a const context: a
    /// `const fn`, a constructor, or the library's slice `len`.
    fn callable(&self, t: TyId) -> bool {
        let Some(TyKind::FnItem { def, .. }) = self.kind(t) else {
            return false;
        };
        let Some(d) = self.k.defs.get(def as usize) else {
            return false;
        };
        match d.kind {
            DefKind::Constructor | DefKind::Variant => true,
            // An imported function is const as its provider declared it. A
            // comptime function is const to the checker (rustc lowers it
            // as always const; typing rejects its calls at run time,
            // core's `Type::of` calls `type_id` in an inline `const`).
            DefKind::Function
                if let Some((
                    _,
                    crate::metadata::Decl::Function {
                        is_const, comptime, ..
                    },
                )) = self.k.imported.decl(def) =>
            {
                is_const || comptime
            }
            DefKind::Function if d.file == NONE => self.k.library_const_fn(def),
            DefKind::Function
                if self.typed.traits.const_inherent.contains_key(&def)
                    || self.typed.traits.comptime_fns.contains_key(&def) =>
            {
                true
            }
            DefKind::Function => {
                let ast = &self.k.files[d.file as usize].ast;
                match ast.node(NodeId::from_index(d.node)).kind {
                    Kind::Item(id) => {
                        matches!(ast.item(id).kind, ItemKind::Function(sig) if sig.is_const)
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }

    /// Whether a callee of type `t` is a runtime-only intrinsic's item.
    fn runtime_only(&self, t: TyId) -> bool {
        matches!(self.kind(t), Some(TyKind::FnItem { def, .. }) if self.k.runtime_only_intrinsic(def))
    }

    /// Whether `callee` is a source function item (the crate's or an
    /// imported one), not the course library's.
    fn source_callee(&self, callee: TyId) -> bool {
        let Some(TyKind::FnItem { def, .. }) = self.kind(callee) else {
            return false;
        };
        self.k.defs[def as usize].file != NONE || self.k.imported.contains(def)
    }

    /// The violation of call `node` of a callee value of type `callee`
    /// that is no `const fn` item (the reference's rules): a `const`
    /// closure may be called, another fails ([`NONCONST_CLOSURE`], at the
    /// root); a value a callable bound makes callable may be called when
    /// the bound's trait is `const` in the context (`F: [const]
    /// FnMut(A)`), else fails at the call ([`UNKNOWN_CALLEE`]); anything
    /// else is a non-const call.
    fn value_call(&self, node: NodeId, callee: TyId) -> Option<Violation> {
        use super::traits::Lang;
        if let Some(TyKind::Closure { id, .. }) = self.kind(callee) {
            return match self
                .typed
                .closures
                .recs
                .get(id as usize)
                .is_some_and(|r| r.is_const)
            {
                true => None,
                false => Some((NONCONST_CLOSURE, None)),
            };
        }
        if let Some(TyKind::FnItem { .. }) = self.kind(callee) {
            return Some((CALL, None));
        }
        let callable = self.find_fact(node, |fact| match fact {
            Fact::Callable {
                borrow, receiver, ..
            } => Some((borrow, receiver)),
            _ => None,
        });
        let Some((borrow, mut receiver)) = callable else {
            return Some((CALL, None));
        };
        // A borrowed callee's subject is below its references (core's
        // `impl<A, F: [const] Fn<A>> const Fn<A> for &F`).
        while let Some(TyKind::Reference { referent, .. }) = self.kind(receiver) {
            receiver = referent;
        }
        let lang = match borrow {
            1 => Lang::Fn,
            2 => Lang::FnMut,
            _ => Lang::FnOnce,
        };
        let holds = self.typed.traits.lang_trait(lang).is_some_and(|t| {
            super::constcall::self_const(self.k, self.typed, self.owner, t, receiver)
        });
        (!holds).then_some((UNKNOWN_CALLEE, Some(node)))
    }

    /// Whether method call `node`'s selected callee may be called.
    fn method_callable(&self, node: NodeId) -> bool {
        self.method_callee(node)
            .is_some_and(|callee| self.callable(callee))
    }

    /// The selected method callee of `node`, if any.
    fn method_callee(&self, node: NodeId) -> Option<TyId> {
        self.find_fact(node, |fact| match fact {
            Fact::Method { callee, .. } => Some(callee),
            _ => None,
        })
    }

    /// The violation of a source core's overloaded dereference step at
    /// `node` (a method receiver's, a coercion's or an index base's
    /// `Deref::deref`/`DerefMut::deref_mut` call) whose impl is not
    /// `const` in the context, like the operator's own call.
    fn step_violation(&self, node: NodeId) -> Option<Violation> {
        let key = node_key(self.file, node.index());
        let facts = &self.typed.facts;
        let lo = match self.index {
            Some(index) => index.get(&key)?.0 as usize,
            None => facts.partition_point(|&(k, _)| k < key),
        };
        facts[lo..]
            .iter()
            .take_while(|&&(k, _)| k == key)
            .find_map(|&(_, fact)| match fact {
                Fact::DerefStep { callee, .. } | Fact::CoerceStep { callee, .. }
                    if self.source_callee(callee) && !self.typed.derefs_box(self.k, callee) =>
                {
                    self.trait_call(node, callee).and_then(Result::err)
                }
                _ => None,
            })
    }

    /// The `from_residual` callee of `?` expression `node`, if any.
    fn residual_callee(&self, node: NodeId) -> Option<TyId> {
        self.find_fact(node, |fact| match fact {
            Fact::Residual { callee, .. } => Some(callee),
            _ => None,
        })
    }

    fn find_fact<F>(&self, node: NodeId, pick: impl Fn(Fact) -> Option<F>) -> Option<F> {
        let key = node_key(self.file, node.index());
        let facts = &self.typed.facts;
        let lo = match self.index {
            Some(index) => index.get(&key)?.0 as usize,
            None => facts.partition_point(|&(k, _)| k < key),
        };
        facts[lo..]
            .iter()
            .take_while(|&&(k, _)| k == key)
            .find_map(|&(_, fact)| pick(fact))
    }
}
