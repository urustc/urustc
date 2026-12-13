//! Source-order translation of dev/src/lower/member_pointer_lowering.cpp.
#![forbid(unsafe_code)]

use super::ast_expressions_h::{BinaryExpr, Expr, UnaryExpr};
use super::constant_values_h::ConstValueDraft;
use super::entity_records_h::{EnumeratorEntity, VariableEntity};
use super::expression_facts_h::{Conversion, ConversionForm, ValueConversion, kOperatorCall};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{BaseAccess, ConversionContext, FunctionLowering, Place, RValue};
use super::function_records_h::FunctionEntity;
use super::ir_symbol_model_h::{IPK_FIELD, IPK_NONE};
use super::lowir_instruction_h::Value;
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_model_h::IndexBounds;
use super::lowir_types_h::{BinaryOp, ComparePredicate, ConvertOp, Type, TypeKind};
use super::member_pointer_representation_cpp::{AbiWordType, MemberFunctionBitsType};
use super::program_lowering_h::{EntryVariant, ProgramLowering};
use super::semantic_types_h::Type as SemanticType;
use super::target_model_h::{MemberFunctionTag, cxx_abi};
use super::token_kind_h::TokenKind;
use crate::ast_expressions_h::WithoutParentheses;
use crate::compat::node::{Must as _, Node};
use std::ptr;

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn member_adjustment(
        &self,
        from: &'u SemanticType,
        to: &'u SemanticType,
        location: u32,
    ) -> Result<u64, EmissionFailure> {
        let source = from
            .unqualified_type()
            .owner_type()
            .must()
            .unqualified_type()
            .class_entity()
            .must();
        let target = to
            .unqualified_type()
            .owner_type()
            .must()
            .unqualified_type()
            .class_entity()
            .must();
        Ok(crate::compat::cpp_try!(
            self.lowering_.base_offset(target, source, location)
        ))
    }

    #[inline(never)]
    pub fn member_pointer_converted(
        &self,
        value: &RValue,
        mut adjustment: u64,
    ) -> Result<RValue, EmissionFailure> {
        if adjustment == 0 {
            return Ok(*value);
        }
        let target = self.program_.target();
        let word = AbiWordType(target);
        let pair = MemberFunctionBitsType(target);
        if !value.r#type.is_object() && value.r#type != pair {
            let null = crate::compat::cpp_try!(
                self.integer(word, ProgramLowering::null_data_member() as u64)
            );
            let present =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, word, value, &null));
            let adjustment = crate::compat::cpp_try!(self.integer(word, adjustment));
            let scaled =
                crate::compat::cpp_try!(self.binary(BinaryOp::Mul, word, &present, &adjustment, 0));
            return self.binary(BinaryOp::Add, word, value, &scaled, 0);
        }
        let bits = crate::compat::cpp_try!(self.member_function_bits(value));
        let zero = crate::compat::cpp_try!(self.integer(word, 0));
        let truth = crate::compat::cpp_try!(self.member_pointer_truth(value));
        let present =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, word, &truth, &zero));
        let abi = cxx_abi(target);
        if abi.member_function_tag == MemberFunctionTag::Adjustment {
            adjustment <<= 1;
        }
        let adjustment = crate::compat::cpp_try!(self.integer(word, adjustment));
        let product =
            crate::compat::cpp_try!(self.binary(BinaryOp::Mul, word, &present, &adjustment, 0));
        let scaled = crate::compat::cpp_try!(self.convert_op(ConvertOp::SExt, pair, &product));
        let shift = crate::compat::cpp_try!(self.integer(pair, 8 * u64::from(abi.word_bytes)));
        let high = crate::compat::cpp_try!(self.binary(BinaryOp::Shl, pair, &scaled, &shift, 0));
        let adjusted = crate::compat::cpp_try!(self.binary(BinaryOp::Add, pair, &bits, &high, 0));
        self.member_function_object(&adjusted)
    }

    #[inline(never)]
    pub fn member_pointer_truth(&self, value: &RValue) -> Result<RValue, EmissionFailure> {
        let target = self.program_.target();
        let word = AbiWordType(target);
        let pair = MemberFunctionBitsType(target);
        if !value.r#type.is_object() && value.r#type != pair {
            let one = crate::compat::cpp_try!(self.integer(word, 1));
            return self.binary(BinaryOp::Add, word, value, &one, 0);
        }
        let bits = crate::compat::cpp_try!(self.member_function_bits(value));
        let function = crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, word, &bits));
        let abi = cxx_abi(target);
        if abi.member_function_tag == MemberFunctionTag::Function {
            return Ok(function);
        }
        let shift = crate::compat::cpp_try!(self.integer(pair, 8 * u64::from(abi.word_bytes)));
        let adjustment =
            crate::compat::cpp_try!(self.binary(BinaryOp::UShr, pair, &bits, &shift, 0));
        let high = crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, word, &adjustment));
        let one = crate::compat::cpp_try!(self.integer(word, 1));
        let tag = crate::compat::cpp_try!(self.binary(BinaryOp::And, word, &high, &one, 0));
        self.binary(BinaryOp::Or, word, &function, &tag, 0)
    }

    pub fn member_pointer_null(
        &self,
        value: &RValue,
        null: bool,
    ) -> Result<RValue, EmissionFailure> {
        let i64 = AbiWordType(self.program_.target());
        // Pinned GNU evaluates the right nested integer before the truth emitter.
        let zero = crate::compat::cpp_try!(self.integer(i64, 0));
        let truth = crate::compat::cpp_try!(self.member_pointer_truth(value));
        self.compare(
            if null {
                ComparePredicate::Eq
            } else {
                ComparePredicate::Ne
            },
            i64,
            &truth,
            &zero,
        )
    }

    #[inline(never)]
    pub fn member_pointer_equal(
        &self,
        left: &RValue,
        right: &RValue,
        equal: bool,
    ) -> Result<RValue, EmissionFailure> {
        let i64 = Type::scalar(TypeKind::I64);
        let word = AbiWordType(self.program_.target());
        let same = if equal {
            ComparePredicate::Eq
        } else {
            ComparePredicate::Ne
        };
        let left_bits = crate::compat::cpp_try!(self.member_function_bits(left));
        let right_bits = crate::compat::cpp_try!(self.member_function_bits(right));
        let values =
            crate::compat::cpp_try!(self.compare(same, left_bits.r#type, &left_bits, &right_bits));
        let right_word = crate::compat::cpp_try!(self.member_pointer_truth(right));
        let left_word = crate::compat::cpp_try!(self.member_pointer_truth(left));
        let words =
            crate::compat::cpp_try!(self.binary(BinaryOp::Or, word, &left_word, &right_word, 0));
        let zero = crate::compat::cpp_try!(self.integer(word, 0));
        let null = crate::compat::cpp_try!(self.compare(same, word, &words, &zero));
        self.binary(
            if equal { BinaryOp::Or } else { BinaryOp::And },
            i64,
            &values,
            &null,
            0,
        )
    }
}

fn MemberAddress<'a>(expr: Node<'a, Expr>) -> Option<Node<'a, UnaryExpr>> {
    let e = WithoutParentheses(expr);
    let unary = e.downcast::<UnaryExpr>()?;
    if unary.op != TokenKind::OP_AMP {
        return None;
    }
    let facts = e.get().facts.get().must();
    if facts.flags() & kOperatorCall != 0
        || facts.r#type.get().is_none_or(|ty| {
            ty.unqualified_type().kind != super::semantic_types_h::TypeKind::MemberPointer
        })
    {
        return None;
    }
    Some(unary)
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn member_pointer_value(
        &self,
        expr: Node<'u, UnaryExpr>,
        adjustment: u64,
    ) -> Result<RValue, EmissionFailure> {
        let operand = WithoutParentheses(expr.get().operand.get().must());
        let entity = operand.get().facts.get().must().entity.handle().must();
        if let Some(function) = entity.downcast::<FunctionEntity>() {
            return self.member_function_word(function.get(), adjustment);
        }
        let variable = entity.cast::<VariableEntity>().get();
        let offset = crate::compat::cpp_try!(
            self.lowering_
                .member_home_offset(variable, expr.base_.location)
        );
        self.constant(
            AbiWordType(self.program_.target()),
            offset.wrapping_add(adjustment),
        )
    }

    pub fn member_function_word(
        &self,
        function: &'u FunctionEntity,
        mut adjustment: u64,
    ) -> Result<RValue, EmissionFailure> {
        let target = self.program_.target();
        let abi = cxx_abi(target);
        let tagged_adjustment = abi.member_function_tag == MemberFunctionTag::Adjustment;
        let word_type = AbiWordType(target);
        let pair_type = MemberFunctionBitsType(target);
        let mut word = if function.is_virtual.get() {
            let slot = crate::compat::cpp_try!(
                self.integer(
                    word_type,
                    u64::from(
                        function
                            .vtable_slot()
                            .wrapping_mul(u32::from(abi.word_bytes))
                            .wrapping_add(u32::from(!tagged_adjustment))
                    ),
                )
            );
            crate::compat::cpp_try!(self.convert_op(ConvertOp::ZExt, pair_type, &slot))
        } else {
            crate::compat::cpp_try!(self.lowering_.demand(function, EntryVariant::Complete));
            let symbol = crate::compat::cpp_try!(self.lowering_.function_symbol(function));
            let address = RValue {
                value: crate::compat::cpp_try!(self.address_of_symbol(symbol)),
                r#type: self.program_.pointer_type(),
            };
            let bits = crate::compat::cpp_try!(self.copy(word_type, &address));
            crate::compat::cpp_try!(self.convert_op(ConvertOp::ZExt, pair_type, &bits))
        };
        if tagged_adjustment {
            adjustment = (adjustment << 1) | u64::from(function.is_virtual.get());
        }
        if adjustment != 0 {
            let shift =
                crate::compat::cpp_try!(self.integer(pair_type, 8 * u64::from(abi.word_bytes)));
            let adjustment = crate::compat::cpp_try!(self.integer(pair_type, adjustment));
            let high = crate::compat::cpp_try!(self.binary(
                BinaryOp::Shl,
                pair_type,
                &adjustment,
                &shift,
                0,
            ));
            word = crate::compat::cpp_try!(self.binary(BinaryOp::Add, pair_type, &word, &high, 0));
        }
        self.member_function_object(&word)
    }

    #[inline(never)]
    pub fn member_pointer_constant(
        &self,
        value: &ConstValueDraft<'u>,
        location: u32,
    ) -> Result<RValue, EmissionFailure> {
        let target = self.program_.target();
        let i64 = AbiWordType(target);
        let i128 = MemberFunctionBitsType(target);
        let member = value.address_entity().as_entity();
        let function = value.r#type().must().element_type().must().kind
            == super::semantic_types_h::TypeKind::Function;
        let Some(member) = member else {
            return Ok(if function {
                let bits = crate::compat::cpp_try!(self.integer(i128, 0));
                crate::compat::cpp_try!(self.member_function_object(&bits))
            } else {
                crate::compat::cpp_try!(
                    self.integer(i64, ProgramLowering::null_data_member() as u64)
                )
            });
        };
        let adjustment = value.address_offset() as u64;
        if !function {
            let variable = member.cast::<VariableEntity>().get();
            let offset =
                crate::compat::cpp_try!(self.lowering_.member_home_offset(variable, location));
            return Ok(crate::compat::cpp_try!(
                self.integer(i64, offset.wrapping_add(adjustment))
            ));
        }
        let function = member.cast::<FunctionEntity>().get();
        self.member_function_word(function, adjustment)
    }

    pub fn member_conversion_operand(
        &self,
        expr: Node<'u, Expr>,
        conversion: Option<&'u Conversion>,
        out: &mut RValue,
    ) -> Result<bool, EmissionFailure> {
        let Some(conversion) = conversion else {
            return Ok(false);
        };
        if conversion.second != ValueConversion::MemberToDerived
            || conversion.form == ConversionForm::Reference
        {
            return Ok(false);
        }
        let Some(result) = conversion.result.borrow() else {
            return Ok(false);
        };
        let adjustment = crate::compat::cpp_try!(
            self.member_adjustment(
                WithoutParentheses(expr)
                    .get()
                    .facts
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must(),
                result,
                expr.location,
            )
        );
        let address = MemberAddress(expr);
        *out = if let Some(address) = address {
            crate::compat::cpp_try!(self.member_pointer_value(address, adjustment))
        } else {
            let value = crate::compat::cpp_try!(self.rvalue(expr));
            crate::compat::cpp_try!(self.member_pointer_converted(&value, adjustment))
        };
        Ok(true)
    }

    #[inline(never)]
    pub fn member_pointer_cast(
        &self,
        expr: Node<'u, Expr>,
        operand_expr: Node<'u, Expr>,
    ) -> Result<RValue, EmissionFailure> {
        let mut value: RValue = crate::compat::zeroed::zeroed();
        if crate::compat::cpp_try!(
            self.member_conversion_operand(
                operand_expr,
                WithoutParentheses(operand_expr)
                    .get()
                    .facts
                    .get()
                    .must()
                    .conversion
                    .borrow(),
                &mut value,
            )
        ) {
            return Ok(value);
        }
        let from = WithoutParentheses(operand_expr)
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must();
        let adjustment = crate::compat::cpp_try!(self.member_adjustment(
            expr.get().facts.get().must().r#type.get().must(),
            from,
            expr.location,
        ));
        let value = crate::compat::cpp_try!(self.rvalue(operand_expr));
        self.member_pointer_converted(&value, 0u64.wrapping_sub(adjustment))
    }

    #[inline(never)]
    pub fn member_pointer_object(
        &self,
        expr: Node<'u, BinaryExpr>,
    ) -> Result<Value, EmissionFailure> {
        let left_expr = expr.get().left.get().must();
        let right_expr = expr.get().right.get().must();
        let left = WithoutParentheses(left_expr).get().facts.get().must();
        let pointer = WithoutParentheses(right_expr)
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type();
        let arrow = expr.op == TokenKind::OP_ARROWSTAR;
        let object = if arrow {
            crate::compat::cpp_try!(self.operand(left_expr, ConversionContext::Operand)).value
        } else {
            crate::compat::cpp_try!(self.object_address(left_expr))
        };
        let object_type = if arrow {
            left.r#type
                .get()
                .must()
                .unqualified_type()
                .element_type()
                .must()
        } else {
            left.r#type.get().must()
        };
        let from = object_type.unqualified_type().class_entity().must();
        let to = pointer
            .owner_type()
            .must()
            .unqualified_type()
            .class_entity()
            .must();
        if ptr::eq(from, to) {
            return Ok(object);
        }
        let route =
            crate::compat::cpp_try!(self.lowering_.base_route(from, to, expr.base_.location));
        if route.via.is_some() {
            return self.to_base(object, from, to, expr.base_.location, BaseAccess::Table);
        }
        if route.offset == 0 {
            return Ok(object);
        }
        let offset =
            crate::compat::cpp_try!(self.integer(Type::scalar(TypeKind::I64), route.offset));
        Ok(crate::compat::cpp_try!(self.index(
            Type::scalar(TypeKind::I8),
            IPK_NONE.0,
            object,
            &offset,
        ))
        .value)
    }

    pub fn member_pointer_place(
        &self,
        expr: Node<'u, BinaryExpr>,
    ) -> Result<Place, EmissionFailure> {
        let object = crate::compat::cpp_try!(self.member_pointer_object(expr));
        let offset = crate::compat::cpp_try!(
            self.operand(expr.get().right.get().must(), ConversionContext::Operand,)
        );
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = crate::compat::cpp_try!(self.index_with_bounds(
            Type::scalar(TypeKind::I8),
            IPK_FIELD.0,
            object,
            &offset,
            IndexBounds::InBounds,
        ))
        .value;
        let object_type = WithoutParentheses(expr.get().left.get().must())
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must();
        let cls = (if expr.op == TokenKind::OP_ARROWSTAR {
            object_type.unqualified_type().element_type().must()
        } else {
            object_type
        })
        .unqualified_type()
        .class_entity();
        if let Some(cls) = cls
            && cls.key.get() == TokenKind::KW_UNION
        {
            crate::compat::cpp_try!(self.mark_untyped(place.storage));
        }
        Self::qualify(
            &mut place,
            expr.get().base_.facts.get().must().r#type.get().must(),
        );
        Ok(place)
    }

    #[inline(never)]
    pub fn member_pointer_callee(
        &self,
        access: Node<'u, BinaryExpr>,
        object_argument: usize,
    ) -> Result<Value, EmissionFailure> {
        let target = self.program_.target();
        let i64 = AbiWordType(target);
        let i128 = MemberFunctionBitsType(target);
        let abi = cxx_abi(target);
        let tagged_adjustment = abi.member_function_tag == MemberFunctionTag::Adjustment;
        let pointer = self.program_.pointer_type();
        let byte = Type::scalar(TypeKind::I8);
        let right_expr = access.get().right.get().must();
        let operand = WithoutParentheses(right_expr);
        let right = operand.get().facts.get().must();
        if let Some(address) = MemberAddress(right_expr) {
            let referent = WithoutParentheses(address.get().operand.get().must());
            let facts = referent.get().facts.get().must();
            if let Some(function) = facts
                .entity
                .handle()
                .and_then(|entity| entity.downcast::<FunctionEntity>())
                && !function.is_virtual.get()
                && right
                    .conversion
                    .borrow()
                    .is_none_or(|conversion| conversion.second == ValueConversion::None)
            {
                let target = function.get();
                crate::compat::cpp_try!(self.lowering_.demand(target, EntryVariant::Complete));
                return Ok(Value::symbol(crate::compat::cpp_try!(
                    self.lowering_.function_symbol(target)
                )));
            }
        }
        if let Some(constant) = right.entity.get_as::<EnumeratorEntity>()
            && let Some(argument) = constant.argument.get()
            && let Some(entity) = argument.entity.handle()
            && right
                .conversion
                .borrow()
                .is_none_or(|conversion| conversion.second == ValueConversion::None)
        {
            let function = entity.cast::<FunctionEntity>();
            if !function.is_virtual.get() {
                let target = function.get();
                crate::compat::cpp_try!(self.lowering_.demand(target, EntryVariant::Complete));
                let symbol = crate::compat::cpp_try!(self.lowering_.function_symbol(target));
                return self.address_of_symbol(symbol);
            }
        }
        let value = crate::compat::cpp_try!(self.operand(right_expr, ConversionContext::Operand));
        let bits = crate::compat::cpp_try!(self.member_function_bits(&value));
        let shift = crate::compat::cpp_try!(self.integer(i128, 8 * u64::from(abi.word_bytes)));
        let high = crate::compat::cpp_try!(self.binary(BinaryOp::Shr, i128, &bits, &shift, 0));
        let mut adjustment = crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, i64, &high));
        let word = crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, i64, &bits));
        let zero = crate::compat::cpp_try!(self.integer(i64, 0));
        let one = crate::compat::cpp_try!(self.integer(i64, 1));
        let tag_word = if tagged_adjustment {
            &adjustment
        } else {
            &word
        };
        let tagged = crate::compat::cpp_try!(self.binary(BinaryOp::And, i64, tag_word, &one, 0));
        let is_virtual =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, i64, &tagged, &zero));
        if tagged_adjustment {
            let one = crate::compat::cpp_try!(self.integer(i64, 1));
            adjustment =
                crate::compat::cpp_try!(self.binary(BinaryOp::Shr, i64, &adjustment, &one, 0));
        }
        let old_object = self.arguments_.at(object_argument);
        {
            let stored =
                crate::compat::cpp_try!(self.index(byte, IPK_NONE.0, old_object, &adjustment))
                    .value;
            self.arguments_.set_at(object_argument, stored);
        }
        let mut callee: Place = crate::compat::zeroed::zeroed();
        callee.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::MemberPointerCallee, pointer)
        ));
        let virtual_block =
            crate::compat::cpp_try!(self.new_block(BlockKind::MemberPointerVirtual));
        let direct_block = crate::compat::cpp_try!(self.new_block(BlockKind::MemberPointerDirect));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::MemberPointerEnd));
        crate::compat::cpp_try!(self.branch(&is_virtual, virtual_block, direct_block));
        crate::compat::cpp_try!(self.place(virtual_block));
        let mut vptr: Place = crate::compat::zeroed::zeroed();
        vptr.storage = self.arguments_.at(object_argument);
        let mut entry: Place = crate::compat::zeroed::zeroed();
        let table = crate::compat::cpp_try!(self.load(pointer, &vptr)).value;
        let offset = if tagged_adjustment {
            word
        } else {
            let one = crate::compat::cpp_try!(self.integer(i64, 1));
            crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i64, &word, &one, 0))
        };
        entry.storage = crate::compat::cpp_try!(self.index(byte, IPK_NONE.0, table, &offset)).value;
        let target = crate::compat::cpp_try!(self.load(pointer, &entry));
        crate::compat::cpp_try!(self.store(pointer, &target, &callee));
        crate::compat::cpp_try!(self.jump(end));
        crate::compat::cpp_try!(self.place(direct_block));
        let target = crate::compat::cpp_try!(self.copy(pointer, &word));
        crate::compat::cpp_try!(self.store(pointer, &target, &callee));
        crate::compat::cpp_try!(self.jump(end));
        crate::compat::cpp_try!(self.place(end));
        Ok(crate::compat::cpp_try!(self.load(pointer, &callee)).value)
    }
}
