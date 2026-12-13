//! Translation of dev/src/sema/constant_memo.cpp.
#![forbid(unsafe_code)]

use super::super::ast_expressions_h::{
    BinaryExpr, CallExpr, CastExpr, ConditionalExpr, Expr, ExprKind, ParenExpr, SelectionExpr,
    UnaryExpr,
};
use super::super::ast_statements_h::{ExpressionStmt, StmtKind, ValueStmt};
use super::super::entity_records_h::EntityKind;
use super::super::expression_facts_h::{
    kDirectCall, kOperatorCall, kUserConverted, kUserLiteral, kVirtualCall,
};
use super::super::function_records_h::{BuiltinFunction, FunctionEntity};
use super::super::integral_arithmetic_h::{IntegralKind, IntegralKindOf};
use super::super::pointer_map_h::PointerMap;
use super::super::token_kind_h::TokenKind;
use super::{ConstantCallHash, ConstantCallResult, ConstantCallTag, ConstantMemo};
use crate::compat::arena_h::SliceKeyHash;
use crate::compat::node::Must as _;
use crate::compat::{BadAlloc, node::Node};
use std::ptr;

// The key's equality (function address, count, then each word in order) is
// ArenaSliceMap's own.
impl SliceKeyHash<ConstantCallTag, u64> for ConstantCallHash {
    fn hash(&self, function: &ConstantCallTag, arguments: &[u64]) -> u64 {
        let mut hash = (function.addr() as u64).wrapping_mul(0x9e3779b97f4a7c15);
        for &argument in arguments {
            hash = (hash ^ argument).wrapping_mul(0x100000001b3);
        }
        hash ^ arguments.len() as u64
    }
}
impl<'a> ConstantMemo<'a> {
    #[inline(never)]
    pub fn remember(
        &mut self,
        function: &FunctionEntity,
        arguments: &[u64],
        result: &ConstantCallResult<'a>,
    ) -> Result<bool, BadAlloc> {
        let Ok(count) = u32::try_from(arguments.len()) else {
            return Ok(false);
        };
        if self.calls.size() >= 4096 || count > 65536 - self.argument_words_ {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.calls.insert_words(function, arguments, result));
        self.argument_words_ += count;
        Ok(true)
    }

    pub fn eligible(&mut self, function: &FunctionEntity) -> Result<bool, BadAlloc> {
        let identity = ptr::from_ref(function).cast();
        let state = self.purity_.find(identity);
        if state != PointerMap::kMissing {
            return Ok(state == 2);
        }
        crate::compat::cpp_try!(self.purity_.set(identity, 1));
        let pure = crate::compat::cpp_try!(self.function_body(function));
        crate::compat::cpp_try!(self.purity_.set(identity, if pure { 2 } else { 3 }));
        Ok(pure)
    }

    pub fn scalar_signature(function: &FunctionEntity) -> bool {
        let written_type = function.base.r#type.get().must();
        let mut integral = IntegralKind::new(0, false, false, false);
        if !function.is_constexpr.get() || function.member.get() || function.constructor.get() {
            return false;
        }
        let r#type = written_type.canonical_type();
        if r#type.variadic
            || function.builtin.get() != BuiltinFunction::None
            || !IntegralKindOf(r#type.element_type().must(), &mut integral)
        {
            return false;
        }
        for parameter in r#type.param_list() {
            if !IntegralKindOf(parameter, &mut integral) {
                return false;
            }
        }
        true
    }

    fn function_body(&mut self, function: &FunctionEntity) -> Result<bool, BadAlloc> {
        if !Self::scalar_signature(function) {
            return Ok(false);
        }
        let Some(body) = function.body.borrow() else {
            return Ok(false);
        };
        let Some(compound) = body.body.get() else {
            return Ok(false);
        };
        if !body.try_block.is_null() {
            return Ok(false);
        }
        let mut returned = None;
        for statement in compound.items.iter() {
            if statement.kind == StmtKind::Expression
                && statement.cast::<ExpressionStmt>().expression.is_null()
            {
                continue;
            }
            if statement.kind != StmtKind::Return || returned.is_some() {
                return Ok(false);
            }
            returned = statement.cast::<ValueStmt>().get().value.get();
        }
        self.expression(returned, function, 0)
    }

    fn expression(
        &mut self,
        expr: Option<Node<'_, Expr>>,
        function: &FunctionEntity,
        depth: u32,
    ) -> Result<bool, BadAlloc> {
        let Some(expr) = expr else {
            return Ok(false);
        };
        if depth > 200 {
            return Ok(false);
        }
        let Some(facts) = expr.get().facts.get() else {
            return Ok(false);
        };
        if facts.flags() & (kUserConverted | kOperatorCall | kVirtualCall | kUserLiteral) != 0 {
            return Ok(false);
        }
        let mut integral = IntegralKind::new(0, false, false, false);
        if !IntegralKindOf(facts.r#type.get().must(), &mut integral) {
            return Ok(false);
        }
        let mut pure = |operand| self.expression(operand, function, depth + 1);
        match expr.kind {
            ExprKind::Literal
            | ExprKind::KeywordLiteral
            | ExprKind::Concept
            | ExprKind::Requires => Ok(true),
            ExprKind::Id => Ok(facts.entity.get().is_some_and(|entity| {
                entity.kind() == EntityKind::Parameter && entity.owner.ptr() == function.scope.ptr()
            })),
            ExprKind::Paren => pure(Some(expr.cast::<ParenExpr>().get().inner.get())),
            ExprKind::Selection => pure(expr.cast::<SelectionExpr>().get().selected.node()),
            ExprKind::Binary => {
                let binary = expr.cast::<BinaryExpr>().get();
                Ok(crate::compat::cpp_try!(pure(binary.left.get()))
                    && crate::compat::cpp_try!(pure(binary.right.get())))
            }
            ExprKind::Unary => {
                let unary = expr.cast::<UnaryExpr>().get();
                Ok((unary.op == TokenKind::OP_PLUS
                    || unary.op == TokenKind::OP_MINUS
                    || unary.op == TokenKind::OP_LNOT
                    || unary.op == TokenKind::OP_COMPL)
                    && crate::compat::cpp_try!(pure(unary.operand.get())))
            }
            ExprKind::Conditional => {
                let conditional = expr.cast::<ConditionalExpr>().get();
                Ok(crate::compat::cpp_try!(pure(conditional.condition.get()))
                    && crate::compat::cpp_try!(pure(conditional.then_expr.get()))
                    && crate::compat::cpp_try!(pure(conditional.else_expr.get())))
            }
            ExprKind::Cast => pure(expr.cast::<CastExpr>().get().operand.get()),
            ExprKind::Call => {
                let call = expr.cast::<CallExpr>().get();
                let mut target = call.callee.node().must();
                while target.kind == ExprKind::Paren {
                    target = target.cast::<ParenExpr>().get().inner.get();
                }
                if target.kind != ExprKind::Id {
                    return Ok(false);
                }
                let entity = facts.entity.handle();
                if facts.flags() & kDirectCall == 0 {
                    return Ok(false);
                }
                let Some(callee) = entity.and_then(|entity| entity.downcast::<FunctionEntity>())
                else {
                    return Ok(false);
                };
                if call.arguments.len()
                    != callee
                        .base
                        .r#type
                        .get()
                        .must()
                        .canonical_type()
                        .param_count()
                    || (callee.as_ptr().cast_const() != ptr::from_ref(function)
                        && !crate::compat::cpp_try!(self.eligible(callee.get())))
                {
                    return Ok(false);
                }
                for argument in call.arguments.iter() {
                    if !crate::compat::cpp_try!(self.expression(
                        argument.get(),
                        function,
                        depth + 1
                    )) {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}
