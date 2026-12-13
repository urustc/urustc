#![forbid(unsafe_code)]
//! Translation of dev/src/sema/immediate_names.cpp.
use super::analyzer_h::{Analyzer, AnalyzerFailure, ImmediateName};
use super::ast_expressions_h::*;
use super::ast_types_h::Initializer;
use super::pointer_map_h::PointerMap;
use super::small_list_h::SmallList;
use crate::compat::node::Must as _;
use crate::compat::node::{Node, RefNode};
use crate::compat::{BadAlloc, cpp_default::CppDefault};
use std::mem::MaybeUninit;

// Keep even absent operands in the work list until the original pop site.
#[derive(Clone, Copy)]
#[repr(transparent)]
struct PendingExpression<'tree>(Option<Node<'tree, Expr>>);

impl CppDefault for PendingExpression<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

struct Expressions<'tree>(SmallList<PendingExpression<'tree>, 16>);
const _: () = assert!(size_of::<PendingExpression<'_>>() == size_of::<*const Expr>());

impl<'tree> Expressions<'tree> {
    fn new() -> Self {
        Self(SmallList::new())
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn push(&mut self, expr: Option<Node<'tree, Expr>>) -> Result<(), BadAlloc> {
        self.0.push(PendingExpression(expr))
    }

    fn pop(&mut self) -> Option<PendingExpression<'tree>> {
        self.0.pop()
    }
}

fn InitializerOperands<'tree>(
    initializer: Option<RefNode<'tree, Initializer>>,
    pending: &mut Expressions<'tree>,
) -> Result<(), BadAlloc> {
    if let Some(initializer) = initializer {
        let initializer = initializer.get();
        pending.push(initializer.expression.get())?;
        for argument in initializer.arguments.as_slice() {
            pending.push(argument.get())?;
        }
    }
    Ok(())
}

fn InvocationOperands<'tree>(
    expr: Node<'tree, Expr>,
    pending: &mut Expressions<'tree>,
) -> Result<(), BadAlloc> {
    match expr.kind {
        ExprKind::Paren => {
            pending.push(Some(expr.cast::<ParenExpr>().get().inner.get()))?;
        }
        ExprKind::Binary | ExprKind::Assign => {
            let binary = expr.cast::<BinaryExpr>().get();
            pending.push(binary.left.get())?;
            pending.push(binary.right.get())?;
        }
        ExprKind::Unary | ExprKind::Postfix => {
            pending.push(expr.cast::<UnaryExpr>().get().operand.get())?;
        }
        ExprKind::Conditional => {
            let choice = expr.cast::<ConditionalExpr>().get();
            pending.push(choice.condition.get())?;
            pending.push(choice.then_expr.get())?;
            pending.push(choice.else_expr.get())?;
        }
        ExprKind::Call => {
            let call = expr.cast::<CallExpr>().get();
            pending.push(call.callee.node())?;
            for argument in call.arguments.as_slice() {
                pending.push(argument.get())?;
            }
        }
        ExprKind::FunctionalCast => {
            let cast = expr.cast::<FunctionalCastExpr>().get();
            pending.push(cast.braced.get().map(Node::upcast))?;
            for argument in cast.arguments.as_slice() {
                pending.push(argument.get())?;
            }
        }
        ExprKind::Subscript => {
            let subscript = expr.cast::<SubscriptExpr>().get();
            pending.push(subscript.base.get())?;
            pending.push(subscript.index.get())?;
        }
        ExprKind::Member => {
            pending.push(expr.cast::<MemberExpr>().get().base.node())?;
        }
        ExprKind::Cast => {
            pending.push(expr.cast::<CastExpr>().get().operand.get())?;
        }
        ExprKind::BracedInit => {
            let list = expr.cast::<BracedInitList>().get();
            for element in list.elements.as_slice() {
                pending.push(element.get())?;
            }
        }
        ExprKind::Lambda => {
            let lambda = expr.cast::<LambdaExpr>().get();
            for capture in lambda.captures.as_slice() {
                InitializerOperands(capture.initializer.get(), pending)?;
            }
        }
        ExprKind::PackExpansion => {
            pending.push(expr.cast::<PackExpansionExpr>().get().pattern.get())?;
        }
        ExprKind::Fold => {
            let fold = expr.cast::<FoldExpr>().get();
            pending.push(fold.pattern.get())?;
            pending.push(fold.init.get())?;
        }
        ExprKind::Selection => {
            pending.push(expr.cast::<SelectionExpr>().get().selected.node())?;
        }
        ExprKind::BuiltinTrait => {
            pending.push(expr.cast::<BuiltinTraitExpr>().get().operand.get())?;
        }
        _ => {}
    }
    Ok(())
}

impl<'a> Analyzer<'a> {
    pub(super) fn note_immediate_name(&self, expr: Node<'a, Expr>) -> Result<(), BadAlloc> {
        let key = expr.as_ptr().cast();
        if self.immediate_name_index_.find(key) != PointerMap::kMissing {
            return Ok(());
        }
        self.immediate_name_index_
            .set(key, self.immediate_names_.len() as u32)?;
        self.immediate_names_.push(ImmediateName {
            expression: expr,
            allowed: false,
        })?;
        self.outstanding_immediate_names_
            .set(self.outstanding_immediate_names_.get().wrapping_add(1));
        Ok(())
    }

    #[inline(never)]
    pub(super) fn allow_immediate_names(
        &self,
        root: Option<Node<'_, Expr>>,
    ) -> Result<(), BadAlloc> {
        if self.outstanding_immediate_names_.get() == 0 {
            return Ok(());
        }
        let mut pending = Expressions::new();
        pending.push(root)?;
        while !pending.is_empty() && self.outstanding_immediate_names_.get() != 0 {
            let PendingExpression(Some(expr)) = pending.pop().must() else {
                continue;
            };
            let index = self.immediate_name_index_.find(expr.as_ptr().cast());
            if index != PointerMap::kMissing {
                let mut name = self.immediate_names_.at(index as usize);
                if !name.allowed {
                    name.allowed = true;
                    self.immediate_names_.set_at(index as usize, name);
                    self.outstanding_immediate_names_
                        .set(self.outstanding_immediate_names_.get().wrapping_sub(1));
                }
            }
            InvocationOperands(expr, &mut pending)?;
        }
        Ok(())
    }

    pub(super) fn allow_immediate_initializer_names(
        &self,
        initializer: Option<Node<'_, Initializer>>,
    ) -> Result<(), BadAlloc> {
        if self.outstanding_immediate_names_.get() == 0 {
            return Ok(());
        }
        let Some(initializer) = initializer else {
            return Ok(());
        };
        let initializer = initializer.get();
        if let Some(expression) = initializer.expression.get() {
            self.allow_immediate_names(Some(expression))?;
        }
        for i in 0..initializer.arguments.len() {
            self.allow_immediate_names(initializer.arguments.get(i).must().get())?;
        }
        Ok(())
    }

    pub(super) fn check_immediate_names(&self) -> Result<(), AnalyzerFailure> {
        if self.outstanding_immediate_names_.get() == 0 {
            return Ok(());
        }
        for i in 0..self.immediate_names_.len() {
            let name = self.immediate_names_.at(i);
            if !name.allowed {
                return Err(Self::error(
                    self,
                    name.expression.location,
                    super::analyzer_h::Message::new(
                        c"an immediate function named outside an immediate invocation",
                    ),
                ));
            }
        }
        Ok(())
    }
}
