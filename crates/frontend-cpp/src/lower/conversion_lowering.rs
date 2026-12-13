//! Source-order translation of dev/src/lower/conversion_lowering.cpp.
#![forbid(unsafe_code)]

use super::expression_facts_h::Conversion;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::FunctionLowering;
use super::function_lowering_h::{ConversionContext, RValue};
use super::fundamental_type_h::FundamentalType;
use super::integral_arithmetic_h::{
    BitIntStorage, ConvertIntegral, ConvertWideIntegral, IntegralKind, IntegralKindOf,
    IsBooleanEnumeration,
};
use super::lowir_builder_cpp::integer_literal;
use super::lowir_types_h::{BinaryOp, ConvertOp, Type as IrType, TypeKind as IrKind, integer_bits};
use super::program_lowering_h::LoweringError;
use super::semantic_types_h::{Type, TypeKind};
use crate::ast_expressions_h::WithoutParentheses;
use crate::compat::node::{Must as _, Node};
use std::ptr;

fn IsBoolType(ty: &Type) -> bool {
    let ty = ty.unqualified_type();
    ty.kind == TypeKind::Fundamental && ty.fundamental == FundamentalType::Bool
}

fn IsSigned(ty: &Type) -> bool {
    let mut kind = IntegralKind::new(0, false, false, false);
    IntegralKindOf(ty, &mut kind) && kind.is_signed && kind.bits > 1
}

fn WideningFolds(context: ConversionContext, from: &Type, to_signed: bool) -> bool {
    if context == ConversionContext::BesideSize {
        return true;
    }
    let from_bool = IsBoolType(from);
    let from_signed = !from_bool && IsSigned(from);
    if from_signed && to_signed {
        return context != ConversionContext::Operand
            && context != ConversionContext::Assignment
            && context != ConversionContext::CompoundAssignment;
    }
    match context {
        ConversionContext::Additive | ConversionContext::Unary => {
            from_bool || (!from_signed && !to_signed)
        }
        ConversionContext::Comparison => from_bool,
        ConversionContext::Return => !from_signed || to_signed,
        _ => false,
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn normalize_bit_int_width(
        &self,
        value: &RValue,
        width: u32,
        sign: bool,
    ) -> Result<RValue, EmissionFailure> {
        let storage_width = integer_bits(value.r#type.kind());
        if width == storage_width {
            return Ok(*value);
        }
        let mut bits = 0;
        if self.is_integer_literal(value, &mut bits) {
            let kind = IntegralKind::new(width, sign, false, false);
            if storage_width <= 64 {
                return Ok(crate::compat::cpp_try!(
                    self.integer(value.r#type, ConvertIntegral(bits, kind))
                ));
            }
            let mut literal = self
                .builder_
                .with_body(|body| body.literals[value.value.index as usize]);
            let wide =
                ConvertWideIntegral((u128::from(literal.high) << 64) | u128::from(bits), kind);
            literal.low = wide as u64;
            literal.high = (wide >> 64) as u64;
            return Ok(crate::compat::cpp_try!(
                self.integer_bits(value.r#type, &literal)
            ));
        }
        if !sign {
            let mut mask = integer_literal(0);
            mask.low = if width >= 64 {
                u64::MAX
            } else {
                (1u64 << width) - 1
            };
            mask.high = if width > 64 {
                (1u64 << (width - 64)) - 1
            } else {
                0
            };
            let mask = crate::compat::cpp_try!(self.integer_bits(value.r#type, &mask));
            return self.binary(BinaryOp::And, value.r#type, value, &mask, 0);
        }
        let shift =
            crate::compat::cpp_try!(self.integer(value.r#type, u64::from(storage_width - width)));
        let shifted =
            crate::compat::cpp_try!(self.binary(BinaryOp::Shl, value.r#type, value, &shift, 0));
        self.binary(BinaryOp::Shr, value.r#type, &shifted, &shift, 0)
    }

    pub fn logical_result(&self, value: &RValue, ty: &'u Type) -> Result<RValue, EmissionFailure> {
        if IsBoolType(ty) {
            return Ok(*value);
        }
        let target = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        if target == value.r#type {
            return Ok(*value);
        }
        let op = if integer_bits(target.kind()) < integer_bits(value.r#type.kind()) {
            ConvertOp::Trunc
        } else {
            ConvertOp::ZExt
        };
        self.convert_op(op, target, value)
    }

    pub fn fit(&self, value: &RValue, ty: &'u Type) -> Result<RValue, EmissionFailure> {
        if !IsBoolType(ty) || value.r#type.kind() != IrKind::I64 {
            return Ok(*value);
        }
        self.convert_integer(
            value,
            Some(ty),
            IrType::scalar(IrKind::U8),
            ConversionContext::Initialization,
            false,
            false,
        )
    }

    #[inline(never)]
    pub fn convert_integer(
        &self,
        value: &RValue,
        from: Option<&'u Type>,
        to: IrType,
        context: ConversionContext,
        to_signed: bool,
        literal: bool,
    ) -> Result<RValue, EmissionFailure> {
        let from_signed = from.is_some_and(IsSigned);
        let sign_change = from.is_some_and(|from| !IsBoolType(from) && from_signed != to_signed);
        if value.r#type == to && !sign_change {
            return Ok(*value);
        }
        let from_bits = integer_bits(value.r#type.kind());
        let to_bits = integer_bits(to.kind());
        let mut bits = 0;
        if self.is_integer_literal(value, &mut bits) {
            if to_bits == 128 && from_bits == 128 {
                let wide = self
                    .builder_
                    .with_body(|body| body.literals[value.value.index as usize]);
                return Ok(crate::compat::cpp_try!(self.integer_bits(to, &wide)));
            }
            let widening_folds = literal
                && to_bits > from_bits
                && from.is_some_and(|from| WideningFolds(context, from, to_signed))
                && context != ConversionContext::ArrayElement;
            let keeps_narrowing = to_bits < from_bits
                && (context == ConversionContext::BitFieldAssignment
                    || context == ConversionContext::ArrayElement
                    || (context == ConversionContext::MemberInitialization
                        && !(from_signed && to_signed)));
            if (to_bits <= from_bits && !keeps_narrowing) || widening_folds {
                let width = if to_bits < from_bits {
                    to_bits
                } else {
                    from_bits
                };
                let mut folded = if width >= 64 {
                    bits
                } else {
                    bits & ((1u64 << width) - 1)
                };
                let extend_sign = if to_bits <= from_bits {
                    to_signed
                } else {
                    from_signed
                };
                if extend_sign && width < 64 && folded >> (width - 1) != 0 {
                    folded |= !((1u64 << width) - 1);
                }
                if to_bits == 128 {
                    let mut wide = super::lowir_builder_cpp::integer_literal(folded as i64);
                    if !extend_sign {
                        wide.high = 0;
                    }
                    return Ok(crate::compat::cpp_try!(self.integer_bits(to, &wide)));
                }
                return Ok(crate::compat::cpp_try!(self.integer(to, folded)));
            }
        }
        if to_bits == from_bits {
            return self.copy(to, value);
        }
        if to_bits < from_bits {
            return self.convert_op(ConvertOp::Trunc, to, value);
        }
        self.convert_op(
            if from_signed {
                ConvertOp::SExt
            } else {
                ConvertOp::ZExt
            },
            to,
            value,
        )
    }

    pub(super) fn conversion_function(conversion: Option<&'u Conversion>) -> bool {
        conversion
            .and_then(|c| c.constructor.borrow())
            .is_some_and(|f| !f.constructor.get())
    }
}

use super::conversions_h::{IsFloating, IsVoid};
use super::lowir_types_h::{ComparePredicate, float_rank};
use super::program_lowering_h::{ProgramLowering, SoftFloat, SoftFloatOf};
use crate::compat::long_double::LongDouble;

fn IsPointerType(ty: &Type) -> bool {
    ty.unqualified_type().kind == TypeKind::Pointer
}
fn IsNullptrType(mut ty: &Type) -> bool {
    ty = ty.unqualified_type();
    ty.kind == TypeKind::Fundamental && ty.fundamental == FundamentalType::NullptrT
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn convert(
        &self,
        value: &RValue,
        mut from: &'u Type,
        mut to: &'u Type,
        context: ConversionContext,
        literal: bool,
    ) -> Result<RValue, EmissionFailure> {
        from = from.unqualified_type();
        to = to.unqualified_type();
        if ptr::eq(from, to) || IsVoid(to) {
            return Ok(*value);
        }
        if to.kind == TypeKind::BitInt {
            let storage = self
                .lowering_
                .unit_graph()
                .types
                .fundamental_ref(BitIntStorage(to))
                .must();
            let value =
                crate::compat::cpp_try!(self.convert(value, from, storage, context, literal));
            return self.normalize_bit_int(&value, to);
        }
        let target = crate::compat::cpp_try!(self.lowering_.storage_type(to));
        let from_float = IsFloating(from);
        let to_float = IsFloating(to);
        let from_pointer =
            IsPointerType(from) || IsNullptrType(from) || from.kind == TypeKind::MemberPointer;
        if from.kind == TypeKind::MemberPointer && to.kind == TypeKind::MemberPointer {
            return Ok(*value);
        }
        if to.kind == TypeKind::Complex {
            return self.complex_convert(value, from, to, context);
        }
        if IsBoolType(to) || (IsBooleanEnumeration(to) && self.lowering_.analyzer().c_source()) {
            if IsBoolType(from) {
                return Ok(*value);
            }
            return self.to_bool_truth(value, from);
        }
        if from.kind == TypeKind::Complex {
            return self.complex_convert(value, from, to, context);
        }
        if (from_float || to_float)
            && (SoftFloatOf(from) != SoftFloat::None || SoftFloatOf(to) != SoftFloat::None)
        {
            return self.soft_convert(value, from, to);
        }
        if to_float {
            if from_float {
                if value.r#type == target {
                    return Ok(*value);
                }
                return self.convert_op(
                    if float_rank(target.kind()) > float_rank(value.r#type.kind()) {
                        ConvertOp::FPExt
                    } else {
                        ConvertOp::FPTrunc
                    },
                    target,
                    value,
                );
            }
            return self.convert_op(
                if IsSigned(from) {
                    ConvertOp::SIToFP
                } else {
                    ConvertOp::UIToFP
                },
                target,
                value,
            );
        }
        if from_float {
            return self.convert_op(
                if IsSigned(to) {
                    ConvertOp::FPToSI
                } else {
                    ConvertOp::FPToUI
                },
                target,
                value,
            );
        }
        if target.is_pointer() {
            if value.r#type.is_pointer() && !IsNullptrType(from) {
                let derived = if IsPointerType(from) {
                    from.element_type().must().unqualified_type().class_entity()
                } else {
                    None
                };
                let base = if IsPointerType(to) {
                    to.element_type().must().unqualified_type().class_entity()
                } else {
                    None
                };
                if let (Some(derived), Some(base)) = (derived, base)
                    && !ptr::eq(derived, base)
                    && context != ConversionContext::Cast
                    && !self.lowering_.analyzer().c_source()
                {
                    return self.pointer_to_base(value, derived, base, 0, false, true);
                }
                return Ok(*value);
            }
            return self.copy(target, value);
        }
        if from_pointer {
            if u64::from(integer_bits(target.kind()))
                >= 8 * super::lowir_types_h::storage_bytes(value.r#type)
            {
                return self.copy(target, value);
            }
            return self.convert_op(ConvertOp::Trunc, target, value);
        }
        self.convert_integer(value, Some(from), target, context, IsSigned(to), literal)
    }

    pub fn convert_implicit(
        &self,
        value: &RValue,
        mut from: &'u Type,
        mut to: &'u Type,
        context: ConversionContext,
        location: u32,
    ) -> Result<RValue, EmissionFailure> {
        from = from.unqualified_type();
        to = to.unqualified_type();
        if from.kind == TypeKind::MemberPointer
            && to.kind == TypeKind::MemberPointer
            && from
                .owner_type()
                .must()
                .unqualified_type()
                .class_entity()
                .map(ptr::from_ref)
                != to
                    .owner_type()
                    .must()
                    .unqualified_type()
                    .class_entity()
                    .map(ptr::from_ref)
        {
            let adjustment = crate::compat::cpp_try!(self.member_adjustment(from, to, location));
            return self.member_pointer_converted(value, adjustment);
        }
        self.convert(value, from, to, context, false)
    }

    #[inline(never)]
    pub fn to_bool_truth(&self, value: &RValue, from: &'u Type) -> Result<RValue, EmissionFailure> {
        if from.unqualified_type().kind == TypeKind::MemberPointer {
            return self.member_pointer_null(value, false);
        }
        if from.unqualified_type().kind == TypeKind::Complex {
            return self.complex_truth(value, from);
        }
        let soft = if value.r#type.is_object() {
            SoftFloatOf(from)
        } else {
            SoftFloat::None
        };
        if soft != SoftFloat::None {
            let zero = crate::compat::cpp_try!(self.soft_zero(soft));
            return self.soft_compare(ComparePredicate::Ne, soft, value, &zero);
        }
        let zero = if value.r#type.is_float() {
            let literal = crate::compat::cpp_try!(super::lowir_literals_cpp::float_literal(
                value.r#type.kind(),
                LongDouble::from_double(0.0),
            ));
            crate::compat::cpp_try!(self.floating(value.r#type, &literal))
        } else {
            crate::compat::cpp_try!(self.integer(value.r#type, 0))
        };
        self.compare(ComparePredicate::Ne, value.r#type, value, &zero)
    }

    #[inline(never)]
    pub fn zero_value(&self, ty: &'u Type) -> Result<RValue, EmissionFailure> {
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        if storage.is_float() {
            let literal = crate::compat::cpp_try!(super::lowir_literals_cpp::float_literal(
                storage.kind(),
                LongDouble::from_double(0.0),
            ));
            return Ok(crate::compat::cpp_try!(self.floating(storage, &literal)));
        }
        if storage.is_object() && SoftFloatOf(ty) != SoftFloat::None {
            return self.soft_zero(SoftFloatOf(ty));
        }
        if ty.unqualified_type().kind == TypeKind::Complex
            || ty.unqualified_type().kind == TypeKind::Vector
        {
            return self.zero_object_value(storage);
        }
        if ty.unqualified_type().kind == TypeKind::MemberPointer
            && ty.unqualified_type().element_type().must().kind != TypeKind::Function
        {
            return Ok(crate::compat::cpp_try!(
                self.integer(storage, ProgramLowering::null_data_member() as u64)
            ));
        }
        if storage.is_object() {
            return self.zero_object_value(storage);
        }
        Ok(crate::compat::cpp_try!(self.integer(storage, 0)))
    }
}

use super::ast_expressions_h::{Expr, ExprKind};
use super::expression_facts_h::{
    ConversionForm, ExprFacts, LvalueTransform, ValueCategory, ValueConversion,
};
use super::function_lowering_h::{BaseAccess, Place};
use super::function_records_h::FunctionEntity;
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_local_kinds_h::SlotKind;

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn conversion_object(
        &self,
        expr: Node<'u, Expr>,
        facts: &'u ExprFacts,
        function: &'u FunctionEntity,
    ) -> Result<Value, EmissionFailure> {
        let e = WithoutParentheses(expr);
        let saved = e.get().facts.get();
        let arena = self.lowering_.unit_graph().arena;
        arena.set_ast_link(e, |node| &node.facts, Some(facts));
        let object = crate::compat::cpp_try!(self.object_address(e));
        arena.set_ast_link(e, |node| &node.facts, saved);
        self.to_base(
            object,
            facts
                .r#type
                .get()
                .must()
                .unqualified_type()
                .class_entity()
                .must(),
            function
                .base
                .owner
                .get()
                .must()
                .entity
                .get()
                .must()
                .r#type
                .get()
                .must()
                .unqualified_type()
                .class_entity()
                .must(),
            e.location,
            BaseAccess::Table,
        )
    }

    #[inline(never)]
    pub fn call_conversion(
        &self,
        expr: Node<'u, Expr>,
        facts: &'u ExprFacts,
        function: &'u FunctionEntity,
        destination: Value,
    ) -> Result<RValue, EmissionFailure> {
        if function.is_consteval().get() {
            let Some(value_ref) = self.lowering_.immediate_conversion(Some(expr)) else {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    expr.location,
                    c"an immediate conversion without a constant result"
                ))
                .into());
            };
            let value_ty = value_ref.r#type();
            let mut out: RValue = crate::compat::zeroed::zeroed();
            if value_ref.kind() == super::constant_values_h::ValueKind::Class {
                let mut source: Place = crate::compat::zeroed::zeroed();
                source.storage = Value::symbol(crate::compat::cpp_try!(
                    self.lowering_
                        .constant_temporary(Some(value_ref), expr.location)
                ));
                if destination.kind != super::lowir_types_h::ValueKind::None {
                    let address = crate::compat::cpp_try!(self.address_of(&source));
                    crate::compat::cpp_try!(self.copy_object(
                        value_ty,
                        address,
                        destination,
                        expr.location
                    ));
                }
                if crate::compat::cpp_try!(self.lowering_.indirect_result_function(function)) {
                    return Ok(crate::compat::zeroed::zeroed());
                }
                let storage = crate::compat::cpp_try!(self.lowering_.storage_type(value_ty.must()));
                return self.load(storage, &source);
            }
            let value_draft = value_ref.to_draft();
            if crate::compat::cpp_try!(self.constant_rvalue(
                &value_draft,
                value_ty.must(),
                &mut out,
                expr.location
            )) {
                return Ok(out);
            }
            if value_ref.kind() == super::constant_values_h::ValueKind::MemberPointer {
                return self.member_pointer_constant(&value_draft, expr.location);
            }
            return Err(crate::compat::cpp_try!(LoweringError::new(
                expr.location,
                c"an immediate conversion without a constant representation"
            ))
            .into());
        }
        let owner_class = function
            .base
            .owner
            .get()
            .must()
            .entity
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type()
            .class_entity();
        let closure = owner_class.and_then(|cls| {
            self.lowering_
                .unit_graph()
                .closure_facts_ref(ptr::from_ref(cls))
        });
        if let Some(closure) = closure
            && closure
                .conversion
                .get()
                .is_some_and(|c| ptr::eq(c, function))
        {
            let e = WithoutParentheses(expr);
            let saved = e.get().facts.get();
            let arena = self.lowering_.unit_graph().arena;
            arena.set_ast_link(e, |node| &node.facts, Some(facts));
            if e.kind != ExprKind::Lambda && !Self::side_effect_free(e, false, 0) {
                crate::compat::cpp_try!(self.conversion_object(expr, facts, function));
            }
            arena.set_ast_link(e, |node| &node.facts, saved);
            let mut address = RValue {
                r#type: self.program_.pointer_type(),
                value: Value::none(),
            };
            address.value = crate::compat::cpp_try!(
                self.function_address(closure.invoker.get().must(), expr.location)
            );
            return Ok(address);
        }
        let throws = crate::compat::cpp_try!(self.call_may_throw(Some(function)));
        crate::compat::cpp_try!(self.begin_call(throws));
        let base = self.arguments_.len();
        let returned = function
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .element_type()
            .must();
        if crate::compat::cpp_try!(self.lowering_.indirect_result_function(function)) {
            crate::compat::cpp_try!(self.arguments_.push(destination));
        }
        let object = crate::compat::cpp_try!(self.conversion_object(expr, facts, function));
        crate::compat::cpp_try!(self.arguments_.push(object));
        let mut signature = kNoId;
        let callee = crate::compat::cpp_try!(self.member_callee(
            function,
            object,
            function.is_virtual.get(),
            &mut signature,
        ));
        let ty = crate::compat::cpp_try!(self.result_type_function(function));
        let value =
            crate::compat::cpp_try!(self.emit_call(ty, callee, base, signature, throws, false));
        let value = RValue { r#type: ty, value };
        self.end_call(throws);
        if value.r#type.kind() == IrKind::Obj {
            crate::compat::cpp_try!(self.copy_result(&value, returned, destination, expr.location));
        }
        Ok(value)
    }

    pub fn conversion_temporary(
        &self,
        expr: Node<'u, Expr>,
        function: &'u FunctionEntity,
        persistent: bool,
    ) -> Result<Value, EmissionFailure> {
        let returned = function
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .element_type()
            .must();
        let destroyed = !persistent && Self::destroyed_temporary(returned);
        if destroyed {
            crate::compat::cpp_try!(self.temporary_region(false, false));
        }
        let mut temporary: Place = crate::compat::zeroed::zeroed();
        temporary.storage =
            crate::compat::cpp_try!(self.temporary_storage(returned, persistent, SlotKind::Arg));
        let address = crate::compat::cpp_try!(self.address_of(&temporary));
        crate::compat::cpp_try!(self.open_deferred_region());
        crate::compat::cpp_try!(self.call_conversion(
            expr,
            WithoutParentheses(expr).get().facts.get().must(),
            function,
            address,
        ));
        if destroyed {
            crate::compat::cpp_try!(self.temporary_alive(address, returned, 0));
        } else if persistent {
            crate::compat::cpp_try!(self.persistent_alive(temporary.storage, returned));
        }
        Ok(address)
    }

    pub fn converted_operand(&self, expr: Node<'u, Expr>) -> Result<RValue, EmissionFailure> {
        let facts = WithoutParentheses(expr).get().facts.get().must();
        let function = facts.entity.get_as::<FunctionEntity>().must();
        let value = crate::compat::cpp_try!(self.call_conversion(
            expr,
            facts.original().must(),
            function,
            Value::none(),
        ));
        let ty = facts.r#type.get().must();
        if facts.category() == ValueCategory::PRValue
            || ty.kind == TypeKind::Array
            || ty.kind == TypeKind::Function
        {
            return Ok(value);
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = value.value;
        Self::qualify(&mut place, ty);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        self.load(storage, &place)
    }

    #[inline(never)]
    pub fn converted_value(
        &self,
        expr: Node<'u, Expr>,
        conversion: &'u Conversion,
        context: ConversionContext,
    ) -> Result<RValue, EmissionFailure> {
        let facts = WithoutParentheses(expr).get().facts.get().must();
        let function = conversion.constructor.borrow().must();
        let mut value =
            crate::compat::cpp_try!(self.call_conversion(expr, facts, function, Value::none()));
        let returned = function
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .element_type()
            .must();
        let mut result: &'u Type = if returned.is_reference() {
            returned.element_type().must()
        } else {
            returned
        };
        let after = conversion.after.borrow();
        let decays = after.is_some_and(|after| {
            after.first == LvalueTransform::ArrayToPointer
                || after.first == LvalueTransform::FunctionToPointer
        });
        if decays {
            let after = after.must();
            result = crate::compat::cpp_try!(self.lowering_.unit_graph().types.pointer(
                if after.first == LvalueTransform::ArrayToPointer {
                    result.element_type().must()
                } else {
                    result
                },
            ));
        } else if returned.is_reference() {
            let mut place: Place = crate::compat::zeroed::zeroed();
            place.storage = value.value;
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(result));
            value = crate::compat::cpp_try!(self.load(storage, &place));
        }
        let Some(after) = after else {
            return Ok(value);
        };
        let Some(after_result) = after.result.borrow() else {
            return Ok(value);
        };
        if after.form == ConversionForm::Reference {
            return Ok(value);
        }
        self.convert_implicit(&value, result, after_result, context, expr.location)
    }

    #[inline(never)]
    pub fn converted_reference(
        &self,
        expr: Node<'u, Expr>,
        conversion: &'u Conversion,
        reference: &'u Type,
        persistent: bool,
    ) -> Result<Value, EmissionFailure> {
        let facts = WithoutParentheses(expr).get().facts.get().must();
        let function = conversion.constructor.borrow().must();
        let returned = function
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .element_type()
            .must();
        let after = conversion.after.borrow();
        if returned.is_reference() {
            let bound =
                crate::compat::cpp_try!(self.call_conversion(expr, facts, function, Value::none()))
                    .value;
            if after.is_some_and(|after| after.second == ValueConversion::DerivedToBase) {
                return self.to_base(
                    bound,
                    returned
                        .element_type()
                        .must()
                        .unqualified_type()
                        .class_entity()
                        .must(),
                    reference
                        .element_type()
                        .must()
                        .unqualified_type()
                        .class_entity()
                        .must(),
                    expr.location,
                    BaseAccess::Table,
                );
            }
            return Ok(bound);
        }
        let object = reference.element_type().must();
        if let Some(returned_class) = returned.unqualified_type().class_entity() {
            let address =
                crate::compat::cpp_try!(self.conversion_temporary(expr, function, persistent));
            if after.is_some_and(|after| after.second == ValueConversion::DerivedToBase) {
                return self.to_base(
                    address,
                    returned_class,
                    object.unqualified_type().class_entity().must(),
                    expr.location,
                    BaseAccess::Table,
                );
            }
            return Ok(address);
        }
        let mut value =
            crate::compat::cpp_try!(self.call_conversion(expr, facts, function, Value::none()));
        let converted = crate::compat::cpp_try!(self.convert_implicit(
            &value,
            returned,
            object,
            ConversionContext::Initialization,
            expr.location,
        ));
        value = crate::compat::cpp_try!(self.fit(&converted, object));
        let mut temporary: Place = crate::compat::zeroed::zeroed();
        temporary.storage =
            crate::compat::cpp_try!(self.temporary_storage(object, persistent, SlotKind::Tmpref));
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(object));
        crate::compat::cpp_try!(self.store(storage, &value, &temporary));
        self.address_of(&temporary)
    }
}
