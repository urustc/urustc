//! Source-order translation of dev/src/lower/condition_lowering.cpp.
#![forbid(unsafe_code)]

use super::ast_expressions_h::{
    BinaryExpr, CallExpr, ConditionalExpr, Expr, ExprKind, KeywordLiteralExpr,
};
use super::constant_values_h::{RootKind, ValueKind};
use super::conversions_h::IsFloating;
use super::entity_records_h::{ConstantState, VariableEntity};
use super::expression_facts_h::{
    kDirectCall, kElseUnreachable, kFolded, kOperatorCall, kRewrittenComparison, kStaticConstant,
    kThenUnreachable, kUserConverted, kUserLiteral,
};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::FunctionLowering;
use super::function_records_h::{BuiltinFunction, FunctionEntity};
use super::fundamental_type_h::FundamentalType;
use super::semantic_types_h::{Type, TypeKind, kVolatile};
use super::target_model_h::is_aarch64;
use super::token_kind_h::TokenKind;
use crate::ast_expressions_h::{IsComparisonOperator, WithoutParentheses};
use crate::compat::node::{Must as _, Node};

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn literal_truth(
        &self,
        expr: Node<'u, Expr>,
        value: &mut bool,
    ) -> Result<bool, EmissionFailure> {
        let e = WithoutParentheses(expr);
        if let Some(literal) = e.downcast::<KeywordLiteralExpr>() {
            let keyword = literal.keyword;
            if keyword != TokenKind::KW_TRUE && keyword != TokenKind::KW_FALSE {
                return Ok(false);
            }
            *value = keyword == TokenKind::KW_TRUE;
            return Ok(true);
        }
        let facts = e.get().facts.get();
        let static_constant = e.kind == ExprKind::Id
            && facts.is_some_and(|facts| facts.flags() & (kStaticConstant | kFolded) != 0);
        let named = if e.kind == ExprKind::Id {
            facts.and_then(|facts| facts.entity.get_as::<VariableEntity>())
        } else {
            None
        };
        if let Some(named) = named
            && !named.member.get()
            && !named.base.r#type.get().must().is_reference()
            && named.constant.get() == ConstantState::Value
            && facts.must().r#type.get().must().cv & kVolatile == 0
        {
            *value = named.value.get().bits != 0;
            return Ok(true);
        }
        if let Some(named) = named
            && named.is_constexpr.get()
            && !named.base.r#type.get().must().is_reference()
            && facts.must().r#type.get().must().cv & kVolatile == 0
        {
            let evaluated = crate::compat::cpp_try!(
                self.lowering_
                    .evaluated_value(named)
                    .map_err(super::symbol_lowering_cpp::SymbolFailure::from)
            );
            if evaluated.is_some_and(|value| {
                value.kind() == ValueKind::Pointer && value.root() == RootKind::Null
            }) {
                *value = false;
                return Ok(true);
            }
        }
        if e.kind != ExprKind::Literal && !static_constant {
            return Ok(false);
        }
        let Some(facts) = facts else {
            return Ok(false);
        };
        if facts.flags() & (kUserLiteral | kUserConverted) != 0 {
            return Ok(false);
        }
        let Some(ty) = facts.r#type.get() else {
            return Ok(false);
        };
        if IsFloating(ty) || ty.kind == TypeKind::Array {
            return Ok(false);
        }
        *value = facts.value() != 0;
        Ok(true)
    }

    /// The operand is compared by identity.
    pub fn unreachable_operand(expr: Node<'u, ConditionalExpr>, operand: Node<'u, Expr>) -> bool {
        let flags = expr.get().base_.facts.get().must().flags();
        if flags & kUserConverted != 0 {
            return false;
        }
        (expr.get().then_expr.get() == Some(operand) && flags & kThenUnreachable != 0)
            || (expr.get().else_expr.get() == Some(operand) && flags & kElseUnreachable != 0)
    }
}

use super::function_lowering_h::{
    BaseAccess, ChainTargets, Choice, ConversionContext, Place, RValue,
};
use super::lowir_instruction_h::Value;
use super::lowir_literals_h::float_literal;
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_types_h::{
    BinaryOp, BranchPrediction, ComparePredicate, Type as IrType, TypeKind as IrKind,
};
use super::program_lowering_h::{SoftFloat, SoftFloatOf};
use crate::compat::long_double::LongDouble;

fn BuiltinOperator(expr: Node<'_, Expr>) -> bool {
    expr.get().facts.get().is_none_or(|facts| {
        facts.flags() & (kOperatorCall | kUserConverted | kRewrittenComparison) == 0
    })
}
fn IsLogical(expr: Node<'_, Expr>, op: TokenKind) -> bool {
    expr.kind == ExprKind::Binary && expr.cast::<BinaryExpr>().op == op && BuiltinOperator(expr)
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn branch_condition(
        &self,
        expr: Node<'u, Expr>,
        if_true: u32,
        if_false: u32,
        fold_literals: bool,
    ) -> Result<(), EmissionFailure> {
        crate::compat::cpp_try!(self.check_stack(expr.location));
        let base = self.spine_.len();
        let target_base = self.targets_.len();
        let mut e = WithoutParentheses(expr);
        let mut on_true = if_true;
        let mut on_false = if_false;
        while IsLogical(e, TokenKind::OP_LAND) || IsLogical(e, TokenKind::OP_LOR) {
            let logical = e.cast::<BinaryExpr>();
            let right =
                crate::compat::cpp_try!(self.new_block(if logical.op == TokenKind::OP_LAND {
                    BlockKind::LandRhs
                } else {
                    BlockKind::LorRhs
                }));
            crate::compat::cpp_try!(self.spine_.push(logical));
            crate::compat::cpp_try!(self.targets_.push(ChainTargets {
                right,
                if_true: on_true,
                if_false: on_false,
            }));
            if logical.op == TokenKind::OP_LAND {
                on_true = right;
            } else {
                on_false = right;
            }
            e = WithoutParentheses(logical.get().left.get().must());
        }
        let chain = self.spine_.len() > base;
        if chain {
            crate::compat::cpp_try!(self.begin_guard_scope());
        }
        let mut value = false;
        if fold_literals && crate::compat::cpp_try!(self.literal_truth(e, &mut value)) {
            let target = if value { on_true } else { on_false };
            crate::compat::cpp_try!(self.folded_targets_.push(target));
            crate::compat::cpp_try!(self.jump(target));
        } else {
            let prediction = crate::compat::cpp_try!(self.expected_branch(e));
            let value = crate::compat::cpp_try!(self.truth(e));
            crate::compat::cpp_try!(
                self.branch_with_prediction(&value, on_true, on_false, prediction)
            );
        }
        for i in (base..self.spine_.len()).rev() {
            let targets = self.targets_.at(target_base + (i - base));
            crate::compat::cpp_try!(self.place(targets.right));
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_add(1));
            let right = self.spine_.at(i).get().right.get().must();
            crate::compat::cpp_try!(self.branch_condition(
                right,
                targets.if_true,
                targets.if_false,
                fold_literals,
            ));
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_sub(1));
        }
        self.spine_.truncate(base);
        self.targets_.truncate(target_base);
        if chain {
            self.guard_scopes_
                .set(self.guard_scopes_.get().wrapping_sub(1));
        }
        Ok(())
    }

    pub(super) fn expected_branch(
        &self,
        condition: Node<'u, Expr>,
    ) -> Result<BranchPrediction, EmissionFailure> {
        let e = WithoutParentheses(condition);
        let Some(call) = e.downcast::<CallExpr>() else {
            return Ok(BranchPrediction::None);
        };
        let Some(facts) = e.get().facts.get() else {
            return Ok(BranchPrediction::None);
        };
        if facts.flags() & kDirectCall == 0
            || facts.entity.get_as::<FunctionEntity>().must().builtin.get()
                != BuiltinFunction::Expect
        {
            return Ok(BranchPrediction::None);
        }
        let c = if call.arguments.len() == 2 {
            Some(WithoutParentheses(
                call.get().arguments.get(1).must().get().must(),
            ))
        } else {
            None
        };
        let mut expected = false;
        let Some(c) = c else {
            return Ok(BranchPrediction::None);
        };
        if (c.kind != ExprKind::Literal && c.kind != ExprKind::KeywordLiteral)
            || !crate::compat::cpp_try!(self.literal_truth(c, &mut expected))
        {
            return Ok(BranchPrediction::None);
        }
        Ok(if expected {
            BranchPrediction::Likely
        } else {
            BranchPrediction::Unlikely
        })
    }

    #[inline(never)]
    pub fn truth(&self, expr: Node<'u, Expr>) -> Result<RValue, EmissionFailure> {
        let value = crate::compat::cpp_try!(self.truth_operand(expr));
        let source = WithoutParentheses(expr);
        let ty = source
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type();
        if ty.kind == TypeKind::MemberPointer {
            return self.member_pointer_truth(&value);
        }
        if is_aarch64(self.program_.target())
            && source.kind == ExprKind::Call
            && ty.kind == TypeKind::Fundamental
            && ty.fundamental == FundamentalType::Bool
            && value.r#type.kind() == IrKind::U8
        {
            let one = crate::compat::cpp_try!(self.integer(value.r#type, 1));
            return self.binary(BinaryOp::And, value.r#type, &value, &one, 0);
        }
        if !value.r#type.is_float() {
            return Ok(value);
        }
        let zero = crate::compat::cpp_try!(self.floating(
            value.r#type,
            &crate::compat::cpp_try!(float_literal(
                value.r#type.kind(),
                LongDouble::from_words(0, 0)
            )),
        ));
        self.compare(ComparePredicate::Ne, value.r#type, &value, &zero)
    }

    pub fn truth_operand(&self, expr: Node<'u, Expr>) -> Result<RValue, EmissionFailure> {
        let e = WithoutParentheses(expr);
        if e.kind == ExprKind::Binary && BuiltinOperator(e) {
            let binary = e.cast::<BinaryExpr>();
            if IsComparisonOperator(binary.op)
                || binary.op == TokenKind::OP_LAND
                || binary.op == TokenKind::OP_LOR
            {
                return self.binary_expression(binary);
            }
        }
        let value = crate::compat::cpp_try!(self.rvalue(e));
        if value.r#type.is_object() {
            let ty = e.get().facts.get().must().r#type.get().must();
            if ty.unqualified_type().kind == TypeKind::Complex {
                return self.complex_truth(&value, ty);
            }
            let soft = SoftFloatOf(ty);
            if soft != SoftFloat::None {
                let zero = crate::compat::cpp_try!(self.soft_zero(soft));
                return self.soft_compare(ComparePredicate::Ne, soft, &value, &zero);
            }
        }
        Ok(value)
    }

    pub fn normalized_truth(&self, expr: Node<'u, Expr>) -> Result<RValue, EmissionFailure> {
        let value = crate::compat::cpp_try!(self.truth_operand(expr));
        let e = WithoutParentheses(expr);
        if value.r#type.kind() == IrKind::I64 && e.kind == ExprKind::Binary && BuiltinOperator(e) {
            let op = e.cast::<BinaryExpr>().op;
            if IsComparisonOperator(op) || op == TokenKind::OP_LAND || op == TokenKind::OP_LOR {
                return Ok(value);
            }
        }
        if value.r#type.is_pointer() {
            let zero = crate::compat::cpp_try!(self.integer(value.r#type, 0));
            return self.compare(ComparePredicate::Ne, value.r#type, &value, &zero);
        }
        if e.get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type()
            .kind
            == TypeKind::MemberPointer
        {
            return self.member_pointer_null(&value, false);
        }
        if value.r#type.kind() == IrKind::I128 {
            let zero = crate::compat::cpp_try!(self.integer(value.r#type, 0));
            return self.compare(ComparePredicate::Ne, value.r#type, &value, &zero);
        }
        let mut truth_value = value;
        if value.r#type.is_float() {
            let zero = crate::compat::cpp_try!(self.floating(
                value.r#type,
                &crate::compat::cpp_try!(float_literal(
                    value.r#type.kind(),
                    LongDouble::from_words(0, 0)
                )),
            ));
            truth_value = crate::compat::cpp_try!(self.compare(
                ComparePredicate::Ne,
                value.r#type,
                &value,
                &zero,
            ));
        }
        let zero = crate::compat::cpp_try!(self.integer(truth_value.r#type, 0));
        self.compare(
            ComparePredicate::Ne,
            truth_value.r#type,
            &truth_value,
            &zero,
        )
    }

    #[inline(never)]
    pub fn logical_value(&self, expr: Node<'u, BinaryExpr>) -> Result<RValue, EmissionFailure> {
        let base = self.spine_.len();
        let mut node = expr;
        loop {
            crate::compat::cpp_try!(self.spine_.push(node));
            let left = WithoutParentheses(node.get().left.get().must());
            if !IsLogical(left, TokenKind::OP_LAND) && !IsLogical(left, TokenKind::OP_LOR) {
                break;
            }
            node = left.cast::<BinaryExpr>();
        }
        let mut value = RValue {
            value: Value::none(),
            r#type: IrType::scalar(IrKind::Void),
        };
        let mut known = false;
        let local = self.branch_local(expr.upcast());
        let guards = !local || self.spine_.len() - base > 1;
        if guards {
            crate::compat::cpp_try!(self.begin_guard_scope());
        }
        for i in (base..self.spine_.len()).rev() {
            let node = self.spine_.at(i);
            value = crate::compat::cpp_try!(self.logical_step(
                node,
                if known { Some(&value) } else { None },
                local && i == base,
            ));
            known = true;
        }
        self.spine_.truncate(base);
        if guards {
            self.guard_scopes_
                .set(self.guard_scopes_.get().wrapping_sub(1));
        }
        self.logical_result(
            &value,
            expr.get().base_.facts.get().must().r#type.get().must(),
        )
    }

    pub fn logical_step(
        &self,
        expr: Node<'u, BinaryExpr>,
        left_truth: Option<&RValue>,
        local: bool,
    ) -> Result<RValue, EmissionFailure> {
        let conjunction = expr.op == TokenKind::OP_LAND;
        let i64 = IrType::scalar(IrKind::I64);
        let left_expr = expr.get().left.get().must();
        let right_expr = expr.get().right.get().must();
        let mut left_value = false;
        if left_truth.is_none()
            && crate::compat::cpp_try!(self.literal_truth(left_expr, &mut left_value))
        {
            if left_value != conjunction {
                return Ok(crate::compat::cpp_try!(
                    self.integer(IrType::scalar(IrKind::U8), u64::from(left_value))
                ));
            }
            return self.normalized_truth(right_expr);
        }
        let slot = crate::compat::cpp_try!(self.generated_slot(
            if conjunction {
                SlotKind::Land
            } else {
                SlotKind::Lor
            },
            i64,
        ));
        let mut result: Place = crate::compat::zeroed::zeroed();
        result.storage = Value::slot(slot);
        let right = crate::compat::cpp_try!(self.new_block(if conjunction {
            BlockKind::LandRhs
        } else {
            BlockKind::LorRhs
        }));
        let shortcut = crate::compat::cpp_try!(self.new_block(if conjunction {
            BlockKind::LandShort
        } else {
            BlockKind::LorShort
        }));
        let end = crate::compat::cpp_try!(self.new_block(if conjunction {
            BlockKind::LandEnd
        } else {
            BlockKind::LorEnd
        }));
        let left = if let Some(left) = left_truth {
            *left
        } else {
            crate::compat::cpp_try!(self.truth(left_expr))
        };
        let prediction = if left_truth.is_some() {
            BranchPrediction::None
        } else {
            crate::compat::cpp_try!(self.expected_branch(left_expr))
        };
        if conjunction {
            crate::compat::cpp_try!(
                self.branch_with_prediction(&left, right, shortcut, prediction)
            );
        } else {
            crate::compat::cpp_try!(
                self.branch_with_prediction(&left, shortcut, right, prediction)
            );
        }
        crate::compat::cpp_try!(self.place(right));
        let first = self.cleanups_.len();
        if !local {
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_add(1));
        }
        let value = crate::compat::cpp_try!(self.normalized_truth(right_expr));
        crate::compat::cpp_try!(self.store(i64, &value, &result));
        if !local {
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_sub(1));
        } else {
            crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
        }
        crate::compat::cpp_try!(self.jump(end));
        crate::compat::cpp_try!(self.place(shortcut));
        let value = crate::compat::cpp_try!(self.integer(i64, if conjunction { 0 } else { 1 }));
        crate::compat::cpp_try!(self.store(i64, &value, &result));
        crate::compat::cpp_try!(self.jump(end));
        crate::compat::cpp_try!(self.place(end));
        self.load(i64, &result)
    }

    pub fn continues_choice(&self, expr: Node<'u, Expr>) -> bool {
        let e = WithoutParentheses(expr);
        let Some(facts) = e.get().facts.get() else {
            return false;
        };
        let Some(ty) = facts.r#type.get() else {
            return false;
        };
        e.kind == ExprKind::Conditional
            && facts.flags() & (kFolded | kUserConverted) == 0
            && !Self::conversion_function(facts.conversion.borrow())
            && ty.kind != TypeKind::Array
            && ty.kind != TypeKind::Function
            && !super::conversions_h::IsVoid(ty)
    }

    fn c_omitted_condition(&self, value: &RValue, ty: &'u Type) -> Result<RValue, EmissionFailure> {
        if super::conversions_h::IsComplex(ty) {
            return self.complex_truth(value, ty);
        }
        let soft = if value.r#type.is_object() {
            SoftFloatOf(ty)
        } else {
            SoftFloat::None
        };
        if soft != SoftFloat::None {
            let zero = crate::compat::cpp_try!(self.soft_zero(soft));
            return self.soft_compare(ComparePredicate::Ne, soft, value, &zero);
        }
        if value.r#type.is_float() {
            let zero = crate::compat::cpp_try!(self.floating(
                value.r#type,
                &crate::compat::cpp_try!(float_literal(
                    value.r#type.kind(),
                    LongDouble::from_words(0, 0),
                )),
            ));
            return self.compare(ComparePredicate::Ne, value.r#type, value, &zero);
        }
        Ok(*value)
    }

    #[inline(never)]
    pub fn conditional_value(
        &self,
        expr: Node<'u, ConditionalExpr>,
    ) -> Result<RValue, EmissionFailure> {
        let base = self.choices_.len();
        let mut current = expr;
        let local = self.branch_local(expr.upcast());
        let guards = !local
            || expr
                .get()
                .then_expr
                .get()
                .is_some_and(|then_expr| self.continues_choice(then_expr))
            || self.continues_choice(expr.get().else_expr.get().must());
        if guards {
            crate::compat::cpp_try!(self.begin_guard_scope());
        }
        loop {
            crate::compat::cpp_try!(self.check_stack(current.base_.location));
            let ty = current.get().base_.facts.get().must().r#type.get().must();
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
            let mut slot: Place = crate::compat::zeroed::zeroed();
            slot.storage = Value::slot(crate::compat::cpp_try!(
                self.generated_slot(SlotKind::Cond, storage)
            ));
            let then_block = crate::compat::cpp_try!(self.new_block(BlockKind::CondThen));
            let else_block = crate::compat::cpp_try!(self.new_block(BlockKind::CondElse));
            let end = crate::compat::cpp_try!(self.new_block(BlockKind::CondEnd));
            let mut level = Choice {
                expr: current,
                storage,
                slot,
                else_block,
                end,
                nested_then: false,
                local,
                unreachable_nested: false,
            };
            let nested = current != expr;
            if nested {
                self.guarded_branches_
                    .set(self.guarded_branches_.get().wrapping_add(1));
            }
            let condition_expr = current.get().condition.get().must();
            let then_expr = current.get().then_expr.get();
            let else_expr = current.get().else_expr.get().must();

            let (condition, first) = if then_expr.is_none() {
                let value = crate::compat::cpp_try!(
                    self.operand(condition_expr, ConversionContext::Operand)
                );
                let fitted = crate::compat::cpp_try!(self.fit(&value, ty));
                (
                    crate::compat::cpp_try!(self.c_omitted_condition(&fitted, ty)),
                    Some(fitted),
                )
            } else {
                (crate::compat::cpp_try!(self.truth(condition_expr)), None)
            };
            if nested {
                self.guarded_branches_
                    .set(self.guarded_branches_.get().wrapping_sub(1));
            }
            let prediction = crate::compat::cpp_try!(self.expected_branch(condition_expr));
            crate::compat::cpp_try!(self.branch_with_prediction(
                &condition,
                then_block,
                level.else_block,
                prediction,
            ));
            crate::compat::cpp_try!(self.place(then_block));
            if let Some(then_node) = then_expr
                && self.continues_choice(then_node)
            {
                level.nested_then = true;
                level.unreachable_nested = local && Self::unreachable_operand(current, then_node);
                {
                    let stored = self
                        .unreachable_operands_
                        .get()
                        .wrapping_add(u32::from(level.unreachable_nested));
                    self.unreachable_operands_.set(stored);
                }
                crate::compat::cpp_try!(self.choices_.push(level));
                current = WithoutParentheses(then_node).cast();
                continue;
            }
            let opened = self.regions_opened_.get();
            if let Some(first) = first {
                crate::compat::cpp_try!(self.store(level.storage, &first, &level.slot));
            } else {
                crate::compat::cpp_try!(self.choice_operand(then_expr.must(), &level));
            }
            if !self.terminated_.get() {
                crate::compat::cpp_try!(self.jump(level.end));
            }
            crate::compat::cpp_try!(self.place(level.else_block));
            crate::compat::cpp_try!(self.choices_.push(level));
            if self.continues_choice(else_expr) {
                let unreachable = local && Self::unreachable_operand(current, else_expr);
                let last = self.choices_.len() - 1;
                let mut updated = self.choices_.at(last);
                updated.unreachable_nested = unreachable;
                self.choices_.set_at(last, updated);
                {
                    let stored = self
                        .unreachable_operands_
                        .get()
                        .wrapping_add(u32::from(unreachable));
                    self.unreachable_operands_.set(stored);
                }
                current = WithoutParentheses(else_expr).cast();
                continue;
            }
            let reopened = self.full_expression_.get()
                && !self.region_open_.get()
                && self.regions_opened_.get() != opened
                && !self.tracked_.get().active
                && (!self.hidden_eh_.get()
                    || crate::compat::cpp_try!(self.may_throw(Some(else_expr)))
                    || crate::compat::cpp_try!(self.creates_temporaries(
                        Some(else_expr),
                        None,
                        false,
                        None,
                    )));
            if reopened {
                crate::compat::cpp_try!(self.open_region(true, true));
                self.reopened_choices_
                    .set(self.reopened_choices_.get().wrapping_add(1));
            }
            crate::compat::cpp_try!(self.choice_operand(else_expr, &level));
            if reopened {
                self.reopened_choices_
                    .set(self.reopened_choices_.get().wrapping_sub(1));
            }
            if reopened && self.region_open_.get() {
                crate::compat::cpp_try!(self.close_region());
            }
            if !self.terminated_.get() {
                crate::compat::cpp_try!(self.jump(level.end));
            }
            break;
        }
        let inner = self.choices_.last().must();
        crate::compat::cpp_try!(self.place(inner.end));
        let mut value = crate::compat::cpp_try!(self.load(inner.storage, &inner.slot));
        for i in (base + 1..self.choices_.len()).rev() {
            let outer = self.choices_.at(i - 1);
            let ty = outer
                .expr
                .get()
                .base_
                .facts
                .get()
                .must()
                .r#type
                .get()
                .must();
            let nested = if outer.nested_then {
                outer.expr.get().then_expr.get().must()
            } else {
                outer.expr.get().else_expr.get().must()
            };
            let converted = crate::compat::cpp_try!(self.apply_conversion(
                nested,
                &value,
                ConversionContext::Operand,
            ));
            let fitted = crate::compat::cpp_try!(self.fit(&converted, ty));
            crate::compat::cpp_try!(self.store(outer.storage, &fitted, &outer.slot));
            {
                let stored = self
                    .unreachable_operands_
                    .get()
                    .wrapping_sub(u32::from(outer.unreachable_nested));
                self.unreachable_operands_.set(stored);
            }
            crate::compat::cpp_try!(self.jump(outer.end));
            if outer.nested_then {
                crate::compat::cpp_try!(self.place(outer.else_block));
                crate::compat::cpp_try!(
                    self.choice_operand(outer.expr.get().else_expr.get().must(), &outer)
                );
                crate::compat::cpp_try!(self.jump(outer.end));
            }
            crate::compat::cpp_try!(self.place(outer.end));
            value = crate::compat::cpp_try!(self.load(outer.storage, &outer.slot));
        }
        self.conditional_slot_
            .set(self.choices_.at(base).slot.storage);
        self.choices_.truncate(base);
        if guards {
            self.guard_scopes_
                .set(self.guard_scopes_.get().wrapping_sub(1));
        }
        Ok(value)
    }

    pub fn choice_operand(
        &self,
        operand_expr: Node<'u, Expr>,
        level: &Choice<'u>,
    ) -> Result<(), EmissionFailure> {
        let first = self.cleanups_.len();
        let unreachable =
            u32::from(level.local && Self::unreachable_operand(level.expr, operand_expr));
        self.unreachable_operands_
            .set(self.unreachable_operands_.get().wrapping_add(unreachable));
        if !level.local {
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_add(1));
        }
        if WithoutParentheses(operand_expr).kind == ExprKind::Throw {
            crate::compat::cpp_try!(self.discard(operand_expr));
        } else {
            let value =
                crate::compat::cpp_try!(self.operand(operand_expr, ConversionContext::Operand));
            let value = crate::compat::cpp_try!(
                self.fit(
                    &value,
                    level
                        .expr
                        .get()
                        .base_
                        .facts
                        .get()
                        .must()
                        .r#type
                        .get()
                        .must()
                )
            );
            crate::compat::cpp_try!(self.store(level.storage, &value, &level.slot));
        }
        self.unreachable_operands_
            .set(self.unreachable_operands_.get().wrapping_sub(unreachable));
        if !level.local {
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_sub(1));
        } else {
            crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
        }
        Ok(())
    }

    #[inline(never)]
    pub fn conditional_place(
        &self,
        expr: Node<'u, ConditionalExpr>,
    ) -> Result<Place, EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let mut result: Place = crate::compat::zeroed::zeroed();
        result.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Condaddr, pointer)
        ));
        let then_block = crate::compat::cpp_try!(self.new_block(BlockKind::CondaddrThen));
        let else_block = crate::compat::cpp_try!(self.new_block(BlockKind::CondaddrElse));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::CondaddrEnd));
        crate::compat::cpp_try!(self.begin_guard_scope());
        let condition_expr = expr.get().condition.get().must();
        let prediction = crate::compat::cpp_try!(self.expected_branch(condition_expr));
        let test = crate::compat::cpp_try!(self.truth(condition_expr));
        crate::compat::cpp_try!(
            self.branch_with_prediction(&test, then_block, else_block, prediction)
        );
        crate::compat::cpp_try!(self.place(then_block));
        let expr_type = expr.get().base_.facts.get().must().r#type.get().must();
        let common = expr_type.unqualified_type().class_entity();
        let mut address_value = RValue {
            r#type: pointer,
            value: Value::none(),
        };
        let then_expr = expr.get().then_expr.get().must();
        let else_expr = expr.get().else_expr.get().must();
        for operand in [then_expr, else_expr] {
            if operand == else_expr {
                crate::compat::cpp_try!(self.place(else_block));
            }
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_add(1));
            if WithoutParentheses(operand).kind == ExprKind::Throw {
                crate::compat::cpp_try!(self.discard(operand));
            } else {
                address_value.value = crate::compat::cpp_try!(self.address(operand));
                if let Some(common) = common {
                    address_value.value = crate::compat::cpp_try!(
                        self.to_base(
                            address_value.value,
                            operand
                                .get()
                                .facts
                                .get()
                                .must()
                                .r#type
                                .get()
                                .must()
                                .unqualified_type()
                                .class_entity()
                                .must(),
                            common,
                            expr.base_.location,
                            BaseAccess::Table,
                        )
                    );
                }
                crate::compat::cpp_try!(self.store(pointer, &address_value, &result));
            }
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_sub(1));
            if !self.terminated_.get() {
                crate::compat::cpp_try!(self.jump(end));
            }
        }
        crate::compat::cpp_try!(self.place(end));
        self.guard_scopes_
            .set(self.guard_scopes_.get().wrapping_sub(1));
        let mut place_result: Place = crate::compat::zeroed::zeroed();
        place_result.storage = crate::compat::cpp_try!(self.load(pointer, &result)).value;
        Self::qualify(&mut place_result, expr_type);
        Ok(place_result)
    }

    #[inline(never)]
    pub fn conditional_discard(
        &self,
        expr: Node<'u, ConditionalExpr>,
    ) -> Result<(), EmissionFailure> {
        let then_block = crate::compat::cpp_try!(self.new_block(BlockKind::DiscardCondThen));
        let else_block = crate::compat::cpp_try!(self.new_block(BlockKind::DiscardCondElse));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::DiscardCondEnd));
        let local = self.branch_local(expr.upcast());
        if !local {
            crate::compat::cpp_try!(self.begin_guard_scope());
        }
        let condition_expr = expr.get().condition.get().must();
        let prediction = crate::compat::cpp_try!(self.expected_branch(condition_expr));
        let condition = crate::compat::cpp_try!(self.truth(condition_expr));
        crate::compat::cpp_try!(
            self.branch_with_prediction(&condition, then_block, else_block, prediction)
        );
        let operands = [expr.get().then_expr.get(), expr.get().else_expr.get()];
        let blocks = [then_block, else_block];
        for i in 0..2 {
            crate::compat::cpp_try!(self.place(blocks[i]));
            let first = self.cleanups_.len();
            let Some(operand) = operands[i] else {
                crate::compat::cpp_try!(self.jump(end));
                continue;
            };
            let unreachable = u32::from(local && Self::unreachable_operand(expr, operand));
            self.unreachable_operands_
                .set(self.unreachable_operands_.get().wrapping_add(unreachable));
            if !local {
                self.guarded_branches_
                    .set(self.guarded_branches_.get().wrapping_add(1));
            }
            crate::compat::cpp_try!(self.discard(operand));
            self.unreachable_operands_
                .set(self.unreachable_operands_.get().wrapping_sub(unreachable));
            if !local {
                self.guarded_branches_
                    .set(self.guarded_branches_.get().wrapping_sub(1));
            } else {
                crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
            }
            crate::compat::cpp_try!(self.jump(end));
        }
        crate::compat::cpp_try!(self.place(end));
        if !local {
            self.guard_scopes_
                .set(self.guard_scopes_.get().wrapping_sub(1));
        }
        Ok(())
    }
}
