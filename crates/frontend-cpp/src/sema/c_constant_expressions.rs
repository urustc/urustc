//! Translation of dev/src/sema/c_constant_expressions.cpp.
#![forbid(unsafe_code)]

use crate::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use crate::ast_expressions_h::{
    BinaryExpr, BuiltinTraitExpr, CastExpr, ConditionalExpr, Expr, ExprKind, FunctionalCastExpr,
    LiteralExpr, MemberExpr, ParenExpr, SelectionExpr, UnaryExpr,
};
use crate::compat::CppDefault;
use crate::compat::arena_h::ArenaNode;
use crate::compat::node::Must as _;
use crate::compat::node::Node;
use crate::constant_floating_cpp::floating_signaling;
use crate::constant_interpreter_h::ConstantInterpreter;
use crate::constant_values_h::{ConstValue, ConstValueDraft, IntegerValue, RootKind, ValueKind};
use crate::conversions_h::{IsArithmetic, IsComplex, IsFloating, IsIntegralOrUnscopedEnum};
use crate::entity_records_h::{ConstantState, DataMember, EntityKind, VariableEntity};
use crate::expression_facts_h::{ExprFacts, kFolded, kIntrinsic, kNullLiteral, kRuntimeSize};
use crate::function_records_h::{BuiltinFunction, FunctionEntity};
use crate::fundamental_type_h::FundamentalType;
use crate::gnu_builtins_h::GnuTrait;
use crate::integral_arithmetic_cpp::{
    IsSignedType, constant_holds_bits, constant_is_representable,
};
use crate::integral_arithmetic_h::{
    ConvertIntegral, ConvertWideIntegral, IntegralKind, IntegralKindOf, IsWideIntegral,
};
use crate::semantic_graph_h::Scope;
use crate::semantic_types_h::{Constant, Type, TypeKind};
use crate::small_list_h::SmallList;
use crate::string_literals_h::ReadStringCodeUnits;
use crate::token_kind_h::TokenKind;
use std::{cmp::Ordering, mem::MaybeUninit, ptr};

/// The expression inside any parentheses.
fn WithoutParentheses<'a>(mut expr: Node<'a, Expr>) -> Node<'a, Expr> {
    while let Some(paren) = expr.downcast::<ParenExpr>() {
        expr = paren.get().inner.get();
    }
    expr
}

fn BuiltinIntegerConstantCandidate(facts: &ExprFacts) -> bool {
    if facts.flags() & (kFolded | kIntrinsic) != 0 {
        return true;
    }
    facts
        .entity
        .get_as::<FunctionEntity>()
        .is_some_and(|function| function.builtin.get() != BuiltinFunction::None)
}

fn CArithmetic(ty: &Type) -> bool {
    IsArithmetic(ty) || IsComplex(ty)
}

fn CObjectConstant(mut expr: Node<'_, Expr>) -> bool {
    while expr.kind == ExprKind::Member {
        let member = expr.cast::<MemberExpr>();
        if member.op != TokenKind::OP_DOT {
            return false;
        }
        expr = WithoutParentheses(member.get().base.node().must());
    }
    if expr.kind == ExprKind::FunctionalCast {
        return expr
            .cast::<FunctionalCastExpr>()
            .compound_has(FunctionalCastExpr::Constexpr);
    }
    if expr.kind != ExprKind::Id {
        return false;
    }
    expr.facts
        .get()
        .must()
        .entity
        .get_as::<VariableEntity>()
        .is_some_and(|variable| variable.is_constexpr.get())
}

fn CIntegerFits(value: &ConstValueDraft<'_>, destination: IntegralKind) -> bool {
    let bits = value.bits();
    let ty = value.r#type().must();
    let signed_source = IsSignedType(Some(ty));
    let high = if IsWideIntegral(ty) {
        value.high_bits()
    } else if signed_source && (bits as i64) < 0 {
        u64::MAX
    } else {
        0
    };
    let negative = signed_source && (high as i64) < 0;
    if negative && !destination.is_signed {
        return false;
    }
    let original = (u128::from(high) << 64) | u128::from(bits);
    let converted = ConvertWideIntegral(original, destination);
    original == converted && (negative || !destination.is_signed || (converted as i128) >= 0)
}

fn CStringFits(
    literal: Node<'_, LiteralExpr>,
    destination: &Type,
) -> Result<bool, AnalyzerFailure> {
    let source = literal
        .base_
        .facts
        .get()
        .must()
        .r#type
        .get()
        .must()
        .element
        .borrow()
        .must();
    let element = destination.element.borrow().must();
    if ptr::eq(source.unqualified_type(), element.unqualified_type()) {
        return Ok(true);
    }
    let mut from = IntegralKind::new(0, false, false, false);
    let mut to = IntegralKind::new(0, false, false, false);
    if !IntegralKindOf(source, &mut from) || !IntegralKindOf(element, &mut to) {
        return Ok(false);
    }
    let mut scratch = Vec::new();
    let units = ReadStringCodeUnits(literal, &mut scratch, None)?;
    for i in 0..units.size() {
        let bits = ConvertIntegral(units.unit(i), from);
        if !constant_is_representable(|| bits, IsSignedType(Some(source)), to) {
            return Ok(false);
        }
    }
    Ok(true)
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    fn complex_components(&self, value: &ConstValueDraft<'a>) -> [ConstValueDraft<'a>; 2] {
        if let Some(elements) = value.published_elements() {
            [elements[0].to_draft(), elements[1].to_draft()]
        } else {
            let (addr, _) = value.pool_elements().must();
            self.pool_with_slice(addr, 2, |elements| [elements[0], elements[1]])
        }
    }

    fn same_c_arithmetic_value(
        &self,
        left: &ConstValueDraft<'a>,
        right: &ConstValueDraft<'a>,
    ) -> bool {
        if left.kind != right.kind {
            return false;
        }
        if left.kind == ValueKind::Floating {
            let left = left.floating().value;
            let right = right.floating().value;
            return left.compare(right) == Some(Ordering::Equal)
                || (left.compare(left).is_none() && right.compare(right).is_none());
        }
        if left.kind == ValueKind::Array && IsComplex(left.r#type().must()) {
            let left = self.complex_components(left);
            let right = self.complex_components(right);
            return self.same_c_arithmetic_value(&left[0], &right[0])
                && self.same_c_arithmetic_value(&left[1], &right[1]);
        }
        left.bits() == right.bits() && left.high_bits() == right.high_bits()
    }
}

#[repr(transparent)]
#[derive(Clone, Copy)]
struct ExprNode<'a>(Node<'a, Expr>);

impl CppDefault for ExprNode<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn c_integer_constant_operands(
        &self,
        root: Node<'a, Expr>,
        arithmetic: bool,
        mut gnu_foldable: Option<&mut bool>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut pending = SmallList::<ExprNode<'a>, 8>::new();
        pending.push(ExprNode(root))?;
        while let Some(&ExprNode(next)) = pending.last() {
            let expr = WithoutParentheses(next);
            pending.truncate(pending.len() - 1);
            let Some(facts) = expr.get().facts.get() else {
                return Ok(false);
            };
            let Some(ty) = facts.r#type.get() else {
                return Ok(false);
            };
            if !(IsIntegralOrUnscopedEnum(ty) || (arithmetic && CArithmetic(ty))) {
                return Ok(false);
            }
            match expr.kind {
                ExprKind::Literal | ExprKind::KeywordLiteral | ExprKind::TypeTrait => {}
                ExprKind::Sizeof => {
                    if facts.flags() & kRuntimeSize != 0 {
                        return Ok(false);
                    }
                }
                ExprKind::Id | ExprKind::Member | ExprKind::FunctionalCast => {
                    if expr.kind == ExprKind::Id
                        && facts
                            .entity
                            .get()
                            .is_some_and(|entity| entity.kind() == EntityKind::Enumerator)
                    {
                        continue;
                    }
                    if !CObjectConstant(expr) {
                        return Ok(false);
                    }
                }
                ExprKind::Selection => {
                    pending.push(ExprNode(
                        expr.cast::<SelectionExpr>().get().selected.node().must(),
                    ))?;
                }
                ExprKind::Cast => {
                    let operand =
                        WithoutParentheses(expr.cast::<CastExpr>().get().operand.get().must());
                    let operand_type = operand.get().facts.get().must().r#type.get().must();
                    if operand_type.kind == TypeKind::Pointer {
                        if let Some(flag) = gnu_foldable.as_deref_mut()
                            && !arithmetic
                            && IsIntegralOrUnscopedEnum(ty)
                        {
                            *flag = true;
                        }
                        return Ok(false);
                    }
                    if arithmetic
                        || !CArithmetic(operand_type)
                        || (operand.kind != ExprKind::Literal && !CObjectConstant(operand))
                    {
                        pending.push(ExprNode(operand))?;
                    }
                }
                ExprKind::Unary => {
                    let unary = expr.cast::<UnaryExpr>().get();
                    if !matches!(
                        unary.op,
                        TokenKind::OP_PLUS
                            | TokenKind::OP_MINUS
                            | TokenKind::OP_LNOT
                            | TokenKind::OP_COMPL
                    ) {
                        return Ok(false);
                    }
                    pending.push(ExprNode(unary.operand.get().must()))?;
                }
                ExprKind::Binary => {
                    let binary = expr.cast::<BinaryExpr>().get();
                    if self.c_before_c99_.get() && binary.op == TokenKind::OP_COMMA {
                        return Ok(false);
                    }
                    pending.push(ExprNode(binary.left.get().must()))?;
                    pending.push(ExprNode(binary.right.get().must()))?;
                }
                ExprKind::Conditional => {
                    if let Some(flag) = gnu_foldable.as_deref_mut() {
                        *flag = true;
                    }
                    let choice = expr.cast::<ConditionalExpr>().get();
                    let condition = choice.condition.get().must();
                    pending.push(ExprNode(condition))?;
                    let condition_facts = WithoutParentheses(condition).get().facts.get();
                    if facts.value() != 0
                        && let Some(condition_facts) = condition_facts
                        && condition_facts.flags() & kFolded != 0
                    {
                        let selected = if condition_facts.value() != 0 {
                            choice.then_expr.get()
                        } else {
                            choice.else_expr.get()
                        };
                        if let Some(selected) = selected {
                            pending.push(ExprNode(selected))?;
                        }
                    } else {
                        if let Some(then_expr) = choice.then_expr.get() {
                            pending.push(ExprNode(then_expr))?;
                        }
                        pending.push(ExprNode(choice.else_expr.get().must()))?;
                    }
                }
                ExprKind::BuiltinTrait | ExprKind::Call => {
                    if expr.kind == ExprKind::BuiltinTrait
                        && expr.cast::<BuiltinTraitExpr>().r#trait == GnuTrait::BitCast
                    {
                        continue;
                    }
                    if !BuiltinIntegerConstantCandidate(facts) {
                        return Ok(false);
                    }
                }
                _ => return Ok(false),
            }
        }
        Ok(true)
    }
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    #[inline(never)]
    pub(super) fn check_c_constexpr_initializer(
        &mut self,
        expr: Node<'a, Expr>,
        to: &'a Type,
        member: Option<&'a DataMember>,
        checked: &mut Option<&'a ConstValue>,
    ) -> Result<bool, AnalyzerFailure> {
        let facts = expr.get().facts.get().must();
        let from = facts.r#type.get().must();
        if to.kind == TypeKind::Array {
            let Some(literal) = expr.downcast::<LiteralExpr>() else {
                return Ok(false);
            };
            return Ok(from.kind == TypeKind::Array && CStringFits(literal, to)?);
        }
        let mut integer = IntegralKind::new(0, false, false, false);
        let integer_target = IntegralKindOf(to, &mut integer);
        if integer_target
            && let Some(member) = member
            && member.bit_field.get()
        {
            integer.bits = member.width.get() as u32;
        }
        if integer_target
            && let Some(literal) = expr.downcast::<LiteralExpr>()
            && IsIntegralOrUnscopedEnum(from)
        {
            let mut value = IntegerValue(Some(from), facts.value());
            if IsWideIntegral(from) && literal.bit_int {
                value.set_high_bits(LiteralExpr::integer_high_bits(literal));
            }
            return Ok(CIntegerFits(&value, integer));
        }
        let pointer_target = to.kind == TypeKind::Pointer
            || (to.kind == TypeKind::Fundamental && to.fundamental == FundamentalType::NullptrT);
        let arithmetic_target = !integer_target && CArithmetic(to);
        if integer_target
            && !self
                .analyzer_
                .c_integer_constant_operands(expr, false, None)?
        {
            return Ok(false);
        }
        if arithmetic_target
            && ((IsFloating(to) && IsComplex(from))
                || !self
                    .analyzer_
                    .c_integer_constant_operands(expr, true, None)?)
        {
            return Ok(false);
        }
        if pointer_target
            && IsIntegralOrUnscopedEnum(from)
            && !self
                .analyzer_
                .c_integer_constant_operands(expr, false, None)?
        {
            return Ok(false);
        }
        if !integer_target && !arithmetic_target && !pointer_target && !CObjectConstant(expr) {
            return Ok(false);
        }
        let graph = self.analyzer_.graph_;
        #[cfg(not(feature = "telemetry-off"))]
        {
            graph
                .constant_evaluations
                .set(graph.constant_evaluations.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        graph
            .constant_evaluations
            .update(|mut counter| *counter.pre_increment());
        self.c_constant_expression_ = true;
        self.c_constexpr_initializer_ = true;
        let mut value = ConstValueDraft::zero();
        if !self.rvalue(expr, &mut value)? || !self.complete(&value)? || self.incomplete_class_ {
            return Ok(false);
        }
        if integer_target {
            if value.kind != ValueKind::Integer || !CIntegerFits(&value, integer) {
                return Ok(false);
            }
        } else if pointer_target {
            if (value.kind != ValueKind::Pointer || value.root != RootKind::Null)
                && (value.kind != ValueKind::Integer || (value.bits() | value.high_bits()) != 0)
            {
                return Ok(false);
            }
        } else if arithmetic_target && !ptr::eq(from.unqualified_type(), to.unqualified_type()) {
            let component = if IsComplex(to) {
                to.element.borrow().must()
            } else {
                to
            };
            if IsFloating(from)
                && !ptr::eq(from.unqualified_type(), component.unqualified_type())
                && floating_signaling(&value)?
            {
                return Ok(false);
            }
            let mut round_trip = value;
            if !self.convert_scalar(&mut round_trip, to, expr.location)?
                || !self.convert_scalar(&mut round_trip, from, expr.location)?
                || !self.same_c_arithmetic_value(&value, &round_trip)
            {
                return Ok(false);
            }
        }
        if expr.kind != ExprKind::Literal && expr.kind != ExprKind::KeywordLiteral {
            *checked = self.publish(&value, expr.location)?;
            return Ok(checked.is_some());
        }
        Ok(true)
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(crate) fn integer_constant_expression(
        &self,
        expr: Node<'a, Expr>,
        scope: Option<ArenaNode<'a, Scope>>,
        value: &mut Constant<'a>,
        required: bool,
        high: Option<&mut u64>,
        fold_const_objects: bool,
    ) -> Result<bool, AnalyzerFailure> {
        if !self.c_source_.get() || !self.semantic() {
            if !self.constant_value(Some(expr), scope, value, required)? {
                return Ok(false);
            }
            if let Some(high) = high {
                *high = if (value.bits as i64) < 0 && IsSignedType(value.r#type) {
                    u64::MAX
                } else {
                    0
                };
            }
            return Ok(true);
        }
        if self.deferred_reserved_call() || self.failed() {
            return Ok(false);
        }
        let direct = WithoutParentheses(expr);
        let facts = direct.get().facts.get();
        if let Some(facts) = facts
            && let Some(ty) = facts.r#type.get()
            && IsIntegralOrUnscopedEnum(ty)
            && ((direct.kind == ExprKind::Literal
                && (ty.kind != TypeKind::BitInt || ty.bound <= 64))
                || (direct.kind == ExprKind::Sizeof && facts.flags() & kRuntimeSize == 0)
                || direct.kind == ExprKind::KeywordLiteral)
        {
            *value = Constant {
                bits: facts.value(),
                r#type: Some(ty),
            };
            if let Some(high) = high {
                *high = if (value.bits as i64) < 0 && IsSignedType(value.r#type) {
                    u64::MAX
                } else {
                    0
                };
            }
            return Ok(true);
        }
        if self.c23_.get()
            && direct.kind == ExprKind::Id
            && let Some(facts) = facts
            && let Some(variable) = facts.entity.get_as::<VariableEntity>()
            && variable.is_constexpr.get()
            && variable.constant.get() == ConstantState::Value
        {
            *value = variable.value.get();
            if let Some(high) = high {
                *high = if IsSignedType(value.r#type) && (value.bits as i64) < 0 {
                    u64::MAX
                } else {
                    0
                };
            }
            return Ok(true);
        }
        let mut gnu_foldable = false;
        let standard_operands =
            self.c_integer_constant_operands(expr, false, required.then_some(&mut gnu_foldable))?;
        if standard_operands || gnu_foldable || fold_const_objects {
            let mut interpreter = ConstantInterpreter::new(self)?;
            let mut result = ConstValueDraft::zero();
            if interpreter.evaluate_c_constant(
                expr,
                false,
                &mut result,
                gnu_foldable && !standard_operands,
                fold_const_objects && !standard_operands,
            )? && result.kind == ValueKind::Integer
                && (high.is_some()
                    || constant_holds_bits(result.high_bits(), result.r#type(), result.bits()))
            {
                if !standard_operands
                    && let Some(positions) = self.positions_.get()
                    && !positions.allow_gnu_c_extension(
                        expr.location,
                        c"folding this expression to a C integer constant is a GNU extension",
                    )?
                {
                    return Err(self.error(
                        expr.location,
                        Message::new(c"a C integer constant expression is required"),
                    ));
                }
                let result_type = result.r#type();
                *value = Constant {
                    bits: result.bits(),
                    r#type: result_type,
                };
                if let Some(high) = high {
                    *high = if result_type.is_some_and(IsWideIntegral) {
                        result.high_bits()
                    } else if IsSignedType(result_type) && (value.bits as i64) < 0 {
                        u64::MAX
                    } else {
                        0
                    };
                }
                return Ok(true);
            }
            if required && let Some(failure) = interpreter.failure() {
                return Err(self.error(interpreter.failure_location(), failure));
            }
        }
        if required {
            return Err(self.error(
                expr.location,
                Message::new(c"a C integer constant expression is required"),
            ));
        }
        Ok(false)
    }

    pub(crate) fn note_c_null_constant(
        &self,
        expr: Node<'a, Expr>,
    ) -> Result<bool, AnalyzerFailure> {
        let facts = expr.get().facts.get().must();
        if facts.flags() & kNullLiteral != 0 {
            return Ok(true);
        }
        if !IsIntegralOrUnscopedEnum(facts.r#type.get().must()) {
            return Ok(false);
        }
        let mut value = Constant::zero();
        if !self.integer_constant_expression(expr, None, &mut value, false, None, false)?
            || value.bits != 0
        {
            return Ok(false);
        }
        facts.or_flags(kNullLiteral);
        Ok(true)
    }
}
