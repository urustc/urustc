#![forbid(unsafe_code)]
//! Source-order translation of dev/src/lower/sse_lowering.cpp.
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, RValue};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_types_h::{Opcode, Type, TypeKind, VectorOp};
use crate::ast_expressions_h::WithoutParentheses;
use crate::compat::node::{Must as _, Node};

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn vector_instruction(
        &self,
        op: VectorOp,
        a: Option<&RValue>,
        b: Option<&RValue>,
        c: Option<&RValue>,
        immediate: i32,
        result: Type,
    ) -> Result<RValue, EmissionFailure> {
        let mut inst = make_instruction(Opcode::Vector, result);
        inst.sub = op.0;
        if let Some(a) = a {
            inst.ops[0] = a.value;
        }
        if let Some(b) = b {
            inst.ops[1] = b.value;
        }
        if let Some(c) = c {
            inst.ops[2] = c.value;
        } else if immediate >= 0 {
            inst.ops[2] = crate::compat::cpp_try!(
                self.integer(Type::scalar(TypeKind::I32), immediate as u64)
            )
            .value;
        }
        let mut value = RValue {
            value: super::lowir_instruction_h::Value::none(),
            r#type: result,
        };
        value.value = crate::compat::cpp_try!(self.emit_value(inst, result));
        Ok(value)
    }
}

use super::ast_expressions_h::{CallExpr, Expr};
use super::conversions_h::IsFloating;
use super::function_lowering_h::{ConversionContext, Place};
use super::gnu_builtins_h::VectorLanewiseOp as V;
use super::ir_symbol_model_h::IPK_FIELD;
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_local_kinds_h::SlotKind;
use super::lowir_types_h::{BinaryOp, ComparePredicate, ConvertOp, UnaryOp, VectorShape, shape_of};
use super::program_lowering_h::{LoweringError, SoftFloatHelper};
use super::semantic_types_h::{Type as SemanticType, TypeKind as SK};
use super::token_kind_h::TokenKind;
// Rust constants cannot call the mapped non-const scalar constructor. Its
// packed representation is the kind byte with the remaining fields zero.
const kI32: Type = Type(TypeKind::I32.0 as u64);
const kI64: Type = Type(TypeKind::I64.0 as u64);
fn BitsType(bytes: u64) -> Type {
    Type::scalar(if bytes == 1 {
        TypeKind::I8
    } else if bytes == 2 {
        TypeKind::I16
    } else if bytes == 4 {
        TypeKind::I32
    } else {
        TypeKind::I64
    })
}
use super::function_lowering_h::LanewiseCall;
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn select_value(
        &self,
        condition: &RValue,
        first: &RValue,
        second: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        let mut choice = make_instruction(Opcode::Select, first.r#type);
        choice.ops[0] = condition.value;
        choice.ops[1] = first.value;
        choice.ops[2] = second.value;
        let mut selected = *first;
        selected.value = crate::compat::cpp_try!(self.emit_value(choice, first.r#type));
        Ok(selected)
    }
    pub fn lane_bits(
        &self,
        address: Value,
        bytes: u64,
        lane: u64,
    ) -> Result<RValue, EmissionFailure> {
        let mut place: Place = crate::compat::zeroed::zeroed();
        let offset = crate::compat::cpp_try!(self.integer(kI64, lane.wrapping_mul(bytes)));
        place.storage = crate::compat::cpp_try!(self.index(
            Type::scalar(TypeKind::I8),
            IPK_FIELD.0,
            address,
            &offset,
        ))
        .value;
        place.untyped = true;
        self.load(BitsType(bytes), &place)
    }
    #[inline(never)]
    pub fn set_lane_bits(
        &self,
        address: Value,
        bytes: u64,
        lane: u64,
        value: &RValue,
    ) -> Result<(), EmissionFailure> {
        let mut place: Place = crate::compat::zeroed::zeroed();
        let offset = crate::compat::cpp_try!(self.integer(kI64, lane.wrapping_mul(bytes)));
        place.storage = crate::compat::cpp_try!(self.index(
            Type::scalar(TypeKind::I8),
            IPK_FIELD.0,
            address,
            &offset,
        ))
        .value;
        place.untyped = true;
        self.store(BitsType(bytes), value, &place)
    }
    pub fn finish_lanes(
        &self,
        vector: &'u SemanticType,
        slot: u32,
    ) -> Result<RValue, EmissionFailure> {
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(slot);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(vector));
        self.load(storage, &place)
    }
    pub(super) fn direct_vector_call(
        &self,
        call: &mut LanewiseCall<'u>,
        expr: Node<'u, CallExpr>,
        result: &mut RValue,
    ) -> Result<bool, EmissionFailure> {
        let _ = expr;
        let shape = call.result.unqualified_type();
        let mut form = super::sse_instructions_h::SseForm {
            scalar: call.scalar,
            vector_result: shape.kind == SK::Vector,
            ..Default::default()
        };
        if form.vector_result && !crate::compat::cpp_try!(self.lowering_.register_vector(shape)) {
            return Ok(false);
        }
        for i in 0..call.count as usize {
            let arg_ty = call.types[i].must();
            if arg_ty.kind == SK::Vector
                && !crate::compat::cpp_try!(self.lowering_.register_vector(arg_ty))
            {
                return Ok(false);
            }
        }
        if form.vector_result {
            let lane = shape.element_type().must();
            form.floating = IsFloating(lane.unqualified_type());
            form.lane_bytes = crate::compat::cpp_try!(self.lowering_.size_of(lane, 0)) as u32;
        }
        for i in 0..call.count as usize {
            let source = call.types[i].must();
            if source.kind == SK::Vector {
                let lane = source.element_type().must();
                form.source_floating = IsFloating(lane.unqualified_type());
                form.source_bytes = crate::compat::cpp_try!(self.lowering_.size_of(lane, 0)) as u32;
            }
        }
        if call.count == 0 || call.types[0].must().kind != SK::Vector {
            return Ok(false);
        }
        form.second_vector = call.count > 1 && call.types[1].must().kind == SK::Vector;
        let mut use_ = super::sse_instructions_h::SseInstruction::default();
        if !super::sse_instructions_h::SseInstructionOf(call.operation, &form, &mut use_) {
            return Ok(false);
        }
        let mut immediate = use_.immediate;
        if use_.literal_operand >= 0 {
            let mut bits = 0;
            if !self.is_integer_literal(&call.values[use_.literal_operand as usize], &mut bits) {
                if !self.lowering_.host_objects() || !form.vector_result {
                    return Ok(false);
                }
                let mut count = call.values[use_.literal_operand as usize];
                if use_.op == VectorOp::Palignr && call.types[0].must().bound != 16 {
                    let bits = crate::compat::cpp_try!(self.integer(count.r#type, 3));
                    count = crate::compat::cpp_try!(self.binary(
                        BinaryOp::UShr,
                        count.r#type,
                        &count,
                        &bits,
                        0
                    ));
                }
                *result = crate::compat::cpp_try!(self.deferred_vector(
                    use_.op,
                    &call.values[0],
                    &call.values[1],
                    &count,
                ));
                return Ok(true);
            }
            let count = if use_.op == VectorOp::Palignr && call.types[0].must().bound != 16 {
                bits >> 3
            } else {
                bits
            };
            if count > 255 {
                return Ok(false);
            }
            immediate = count as i32;
        }
        let ty = if form.vector_result {
            Type::scalar(TypeKind::V128)
        } else {
            crate::compat::cpp_try!(self.lowering_.storage_type(call.result))
        };
        let first = &call.values[if use_.swapped { 1 } else { 0 }];
        let mut second = if call.count > 1 && call.types[1].must().kind == SK::Vector {
            Some(&call.values[if use_.swapped { 0 } else { 1 }])
        } else {
            None
        };
        if use_.repeated {
            second = Some(first);
        }
        let third = if shape_of(use_.op) == VectorShape::Blend {
            Some(&call.values[2])
        } else {
            None
        };
        *result = crate::compat::cpp_try!(self.vector_instruction(
            use_.op,
            Some(first),
            second,
            third,
            immediate,
            ty,
        ));
        Ok(true)
    }
    #[inline(never)]
    pub fn lanewise_vector(&self, expr: Node<'u, CallExpr>) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        let mut call = LanewiseCall {
            operation: V((facts.value() >> 8 & 0xff) as u8),
            scalar: (facts.value() >> 16 & 1) != 0,
            masked: (facts.value() >> 17 & 1) != 0,
            result: facts.r#type.get().must(),
            count: expr.arguments.len(),
            types: [None; 4],
            addresses: [Value::none(); 4],
            values: [crate::compat::zeroed::zeroed(); 4],
        };
        let args = expr.get().arguments.as_nodes();
        for (i, arg_entry) in args[..call.count as usize].iter().enumerate() {
            let arg = arg_entry.must();
            let argument = WithoutParentheses(arg).get().facts.get().must();
            let arg_ty = match argument.conversion.borrow() {
                Some(conversion) => conversion.result.borrow().must(),
                None => argument.r#type.get().must(),
            };
            call.types[i] = Some(arg_ty.unqualified_type());
            call.values[i] =
                crate::compat::cpp_try!(self.operand(arg, ConversionContext::Argument));
        }
        let memory = call.operation.0 >= V::Store.0 && call.operation.0 <= V::Hint.0;
        if call.masked || (!memory && self.vector_pieces(&call)? > 1) {
            return self.wide_lanewise(&mut call, expr);
        }
        if call.operation == V::Sqrt && call.result.unqualified_type().kind != SK::Vector {
            return self.unary(UnaryOp::Sqrt, &call.values[0]);
        }
        self.lanewise_call(&mut call, expr)
    }

    #[inline(never)]
    pub(super) fn lanewise_call(
        &self,
        call: &mut LanewiseCall<'u>,
        expr: Node<'u, CallExpr>,
    ) -> Result<RValue, EmissionFailure> {
        let mut direct = RValue {
            value: Value::none(),
            r#type: Type::scalar(TypeKind::Void),
        };
        if crate::compat::cpp_try!(self.direct_vector_call(call, expr, &mut direct)) {
            return Ok(direct);
        }
        for i in 0..call.count as usize {
            if call.types[i].must().kind == SK::Vector {
                call.addresses[i] = crate::compat::cpp_try!(self.vector_storage(&call.values[i]));
            }
        }
        match call.operation {
            V::Add
            | V::Sub
            | V::Mul
            | V::Div
            | V::Min
            | V::Max
            | V::Sqrt
            | V::Reciprocal
            | V::ReciprocalSqrt
            | V::AddSub => self.lanewise_floating(call),
            V::And | V::Or | V::Xor | V::AndNot => self.lanewise_bitwise(call),
            V::CompareEq
            | V::CompareLt
            | V::CompareLe
            | V::CompareGt
            | V::CompareGe
            | V::CompareNe
            | V::CompareNotLt
            | V::CompareNotLe
            | V::CompareNotGt
            | V::CompareNotGe
            | V::CompareOrdered
            | V::CompareUnordered => self.lanewise_mask(call),
            V::OrderedEq
            | V::OrderedLt
            | V::OrderedLe
            | V::OrderedGt
            | V::OrderedGe
            | V::OrderedNe
            | V::TestZero
            | V::TestCarry
            | V::TestMixed => self.lanewise_ordered(call),
            V::Convert | V::ConvertNearest | V::ConvertLow | V::Extend | V::ExtendUnsigned => {
                self.lanewise_convert(call)
            }
            V::MoveScalar
            | V::MoveHighToLow
            | V::MoveLowToHigh
            | V::UnpackHigh
            | V::UnpackLow
            | V::DuplicateOdd
            | V::DuplicateEven
            | V::MoveLow => self.lanewise_move(call),
            V::AddSaturate
            | V::AddSaturateUnsigned
            | V::SubSaturate
            | V::SubSaturateUnsigned
            | V::Average => self.lanewise_saturate(call),
            V::MulHigh
            | V::MulHighUnsigned
            | V::MulHighRound
            | V::MulWide
            | V::MulWideUnsigned
            | V::MulAdd
            | V::MulAddBytes => self.lanewise_multiply(call),
            V::MaxSigned | V::MinSigned | V::MaxUnsigned | V::MinUnsigned => {
                self.lanewise_extreme(call)
            }
            V::ShiftLeft | V::ShiftRightLogical | V::ShiftRightArithmetic => {
                self.lanewise_shift(call)
            }
            V::Abs | V::Sign | V::SumAbsoluteDifference => self.lanewise_magnitude(call),
            V::ByteShuffle | V::ByteAlign => self.lanewise_bytes(call),
            V::MinPosition => Err(LoweringError::new(
                expr.base_.location,
                c"minimum-position operation requires its direct packed form",
            )?
            .into()),
            V::HorizontalAdd
            | V::HorizontalSub
            | V::HorizontalAddSaturate
            | V::HorizontalSubSaturate => self.lanewise_horizontal(call),
            V::Blend | V::BlendVariable => self.lanewise_blend(call),
            V::Store
            | V::StoreValue
            | V::Load
            | V::LoadHigh
            | V::LoadLow
            | V::StoreHigh
            | V::StoreLow
            | V::Fence
            | V::Hint => self.lanewise_memory(call),
            _ => Err(crate::compat::cpp_try!(LoweringError::new(
                expr.base_.location,
                c"an unknown packed operation",
            ))
            .into()),
        }
    }
    pub(super) fn lanewise_floating(
        &self,
        call: &LanewiseCall<'u>,
    ) -> Result<RValue, EmissionFailure> {
        let vector = call.result.unqualified_type();
        let lane = call.lane();
        let ty = crate::compat::cpp_try!(self.lowering_.storage_type(lane));
        let bytes = crate::compat::cpp_try!(self.lowering_.size_of(lane, 0));
        let wide = bytes == 8;
        let binary_form = call.count == 2;
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        let a = call.addresses[0];
        let one = crate::compat::cpp_try!(self.integer(kI32, 1));
        let one = crate::compat::cpp_try!(self.convert_op(ConvertOp::SIToFP, ty, &one));
        for i in 0..call.lanes() {
            if call.scalar && i != 0 {
                let value = crate::compat::cpp_try!(self.lane_bits(a, bytes, i));
                crate::compat::cpp_try!(self.set_lane_bits(out, bytes, i, &value));
                continue;
            }
            let x = crate::compat::cpp_try!(self.vector_lane(a, vector, i));
            let y = if binary_form {
                crate::compat::cpp_try!(self.vector_lane(call.addresses[1], vector, i))
            } else {
                RValue {
                    value: Value::none(),
                    r#type: Type::scalar(TypeKind::Void),
                }
            };
            match call.operation {
                V::Add => {
                    let value = crate::compat::cpp_try!(self.arithmetic_op(
                        TokenKind::OP_PLUS.0 as u32,
                        lane,
                        &x,
                        &y,
                    ));
                    crate::compat::cpp_try!(self.set_vector_lane(out, vector, i, &value));
                }
                V::Sub => {
                    let value = crate::compat::cpp_try!(self.arithmetic_op(
                        TokenKind::OP_MINUS.0 as u32,
                        lane,
                        &x,
                        &y,
                    ));
                    crate::compat::cpp_try!(self.set_vector_lane(out, vector, i, &value));
                }
                V::Mul => {
                    let value = crate::compat::cpp_try!(self.arithmetic_op(
                        TokenKind::OP_STAR.0 as u32,
                        lane,
                        &x,
                        &y,
                    ));
                    crate::compat::cpp_try!(self.set_vector_lane(out, vector, i, &value));
                }
                V::Div => {
                    let value = crate::compat::cpp_try!(self.arithmetic_op(
                        TokenKind::OP_DIV.0 as u32,
                        lane,
                        &x,
                        &y,
                    ));
                    crate::compat::cpp_try!(self.set_vector_lane(out, vector, i, &value));
                }
                V::AddSub => {
                    let value = crate::compat::cpp_try!(
                        self.arithmetic_op(
                            (if i % 2 == 0 {
                                TokenKind::OP_MINUS
                            } else {
                                TokenKind::OP_PLUS
                            })
                            .0 as u32,
                            lane,
                            &x,
                            &y,
                        )
                    );
                    crate::compat::cpp_try!(self.set_vector_lane(out, vector, i, &value));
                }
                V::Sqrt => {
                    let value = crate::compat::cpp_try!(self.soft_call(
                        if wide {
                            SoftFloatHelper::Sqrt
                        } else {
                            SoftFloatHelper::SqrtF
                        },
                        &x,
                        None,
                    ));
                    crate::compat::cpp_try!(self.set_vector_lane(out, vector, i, &value));
                }
                V::Reciprocal => {
                    let value = crate::compat::cpp_try!(self.arithmetic_op(
                        TokenKind::OP_DIV.0 as u32,
                        lane,
                        &one,
                        &x,
                    ));
                    crate::compat::cpp_try!(self.set_vector_lane(out, vector, i, &value));
                }
                V::ReciprocalSqrt => {
                    let root = crate::compat::cpp_try!(self.soft_call(
                        if wide {
                            SoftFloatHelper::Sqrt
                        } else {
                            SoftFloatHelper::SqrtF
                        },
                        &x,
                        None,
                    ));
                    let value = crate::compat::cpp_try!(self.arithmetic_op(
                        TokenKind::OP_DIV.0 as u32,
                        lane,
                        &one,
                        &root,
                    ));
                    crate::compat::cpp_try!(self.set_vector_lane(out, vector, i, &value));
                }
                _ => {
                    let minimum = call.operation == V::Min;
                    let first = crate::compat::cpp_try!(self.compare(
                        if minimum {
                            ComparePredicate::Lt
                        } else {
                            ComparePredicate::Gt
                        },
                        ty,
                        &x,
                        &y,
                    ));
                    let second_bits =
                        crate::compat::cpp_try!(self.lane_bits(call.addresses[1], bytes, i));
                    let first_bits = crate::compat::cpp_try!(self.lane_bits(a, bytes, i));
                    let selected = crate::compat::cpp_try!(self.select_value(
                        &first,
                        &first_bits,
                        &second_bits,
                    ));
                    crate::compat::cpp_try!(self.set_lane_bits(out, bytes, i, &selected));
                }
            }
        }
        self.finish_lanes(vector, slot)
    }
    pub(super) fn lanewise_bitwise(
        &self,
        call: &LanewiseCall<'u>,
    ) -> Result<RValue, EmissionFailure> {
        let vector = call.result.unqualified_type();
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        for i in 0..2 {
            let mut x = crate::compat::cpp_try!(self.lane_bits(call.addresses[0], 8, i));
            let y = crate::compat::cpp_try!(self.lane_bits(call.addresses[1], 8, i));
            if call.operation == V::AndNot {
                x = crate::compat::cpp_try!(self.unary(UnaryOp::BitNot, &x));
            }
            let op = if call.operation == V::Or {
                BinaryOp::Or
            } else if call.operation == V::Xor {
                BinaryOp::Xor
            } else {
                BinaryOp::And
            };
            let value = crate::compat::cpp_try!(self.binary(op, kI64, &x, &y, 0));
            crate::compat::cpp_try!(self.set_lane_bits(out, 8, i, &value));
        }
        self.finish_lanes(vector, slot)
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub(super) fn lanewise_mask(&self, call: &LanewiseCall<'u>) -> Result<RValue, EmissionFailure> {
        let vector = call.result.unqualified_type();
        let ty = crate::compat::cpp_try!(self.lowering_.storage_type(call.lane()));
        let bytes = crate::compat::cpp_try!(self.lowering_.size_of(call.lane(), 0));
        let bits = BitsType(bytes);
        let a = call.addresses[0];
        let b = call.addresses[1];
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        for i in 0..call.lanes() {
            if call.scalar && i != 0 {
                let value = crate::compat::cpp_try!(self.lane_bits(a, bytes, i));
                crate::compat::cpp_try!(self.set_lane_bits(out, bytes, i, &value));
                continue;
            }
            let x = crate::compat::cpp_try!(self.vector_lane(a, vector, i));
            let y = crate::compat::cpp_try!(self.vector_lane(b, vector, i));
            let mut predicate = ComparePredicate::Eq;
            let mut negate = false;
            match call.operation {
                V::CompareLt => predicate = ComparePredicate::Lt,
                V::CompareLe => predicate = ComparePredicate::Le,
                V::CompareGt => predicate = ComparePredicate::Gt,
                V::CompareGe => predicate = ComparePredicate::Ge,
                V::CompareNe => predicate = ComparePredicate::Ne,
                V::CompareNotLt => {
                    predicate = ComparePredicate::Lt;
                    negate = true;
                }
                V::CompareNotLe => {
                    predicate = ComparePredicate::Le;
                    negate = true;
                }
                V::CompareNotGt => {
                    predicate = ComparePredicate::Gt;
                    negate = true;
                }
                V::CompareNotGe => {
                    predicate = ComparePredicate::Ge;
                    negate = true;
                }
                _ => {}
            }
            let hit = if call.operation == V::CompareOrdered
                || call.operation == V::CompareUnordered
            {
                let left = crate::compat::cpp_try!(self.compare(ComparePredicate::Eq, ty, &x, &x));
                let right = crate::compat::cpp_try!(self.compare(ComparePredicate::Eq, ty, &y, &y));
                let hit = crate::compat::cpp_try!(self.binary(
                    BinaryOp::And,
                    left.r#type,
                    &left,
                    &right,
                    0,
                ));
                negate = call.operation == V::CompareUnordered;
                hit
            } else {
                crate::compat::cpp_try!(self.compare(predicate, ty, &x, &y))
            };
            let ones = crate::compat::cpp_try!(self.integer(bits, u64::MAX));
            let zero = crate::compat::cpp_try!(self.integer(bits, 0));
            let selected = if negate {
                crate::compat::cpp_try!(self.select_value(&hit, &zero, &ones))
            } else {
                crate::compat::cpp_try!(self.select_value(&hit, &ones, &zero))
            };
            crate::compat::cpp_try!(self.set_lane_bits(out, bytes, i, &selected));
        }
        self.finish_lanes(vector, slot)
    }
    pub(super) fn lanewise_ordered(
        &self,
        call: &LanewiseCall<'u>,
    ) -> Result<RValue, EmissionFailure> {
        let a = call.addresses[0];
        let b = call.addresses[1];
        if call.operation == V::TestZero
            || call.operation == V::TestCarry
            || call.operation == V::TestMixed
        {
            let mut both = crate::compat::cpp_try!(self.integer(kI64, 0));
            let mut outside = crate::compat::cpp_try!(self.integer(kI64, 0));
            for i in 0..2 {
                let x = crate::compat::cpp_try!(self.lane_bits(a, 8, i));
                let y = crate::compat::cpp_try!(self.lane_bits(b, 8, i));
                let shared = crate::compat::cpp_try!(self.binary(BinaryOp::And, kI64, &x, &y, 0));
                both = crate::compat::cpp_try!(self.binary(BinaryOp::Or, kI64, &both, &shared, 0));
                let not = crate::compat::cpp_try!(self.unary(UnaryOp::BitNot, &x));
                let other = crate::compat::cpp_try!(self.binary(BinaryOp::And, kI64, &not, &y, 0));
                outside =
                    crate::compat::cpp_try!(self.binary(BinaryOp::Or, kI64, &outside, &other, 0,));
            }
            let zero = crate::compat::cpp_try!(self.integer(kI64, 0));
            let zf =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Eq, kI64, &both, &zero));
            let cf =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Eq, kI64, &outside, &zero));
            let yes = crate::compat::cpp_try!(self.integer(kI32, 1));
            let no = crate::compat::cpp_try!(self.integer(kI32, 0));
            if call.operation == V::TestZero {
                return self.select_value(&zf, &yes, &no);
            }
            if call.operation == V::TestCarry {
                return self.select_value(&cf, &yes, &no);
            }
            let hit = crate::compat::cpp_try!(self.select_value(&zf, &no, &yes));
            return self.select_value(&cf, &no, &hit);
        }
        let mut predicate = ComparePredicate::Eq;
        if call.operation == V::OrderedLt {
            predicate = ComparePredicate::Lt;
        } else if call.operation == V::OrderedLe {
            predicate = ComparePredicate::Le;
        } else if call.operation == V::OrderedGt {
            predicate = ComparePredicate::Gt;
        } else if call.operation == V::OrderedGe {
            predicate = ComparePredicate::Ge;
        } else if call.operation == V::OrderedNe {
            predicate = ComparePredicate::Ne;
        }
        let vector = call.types[0].must();
        let ty = crate::compat::cpp_try!(self.lowering_.storage_type(vector.element_type().must()));
        let right = crate::compat::cpp_try!(self.vector_lane(b, vector, 0));
        let left = crate::compat::cpp_try!(self.vector_lane(a, vector, 0));
        let hit = crate::compat::cpp_try!(self.compare(predicate, ty, &left, &right));
        let no = crate::compat::cpp_try!(self.integer(kI32, 0));
        let yes = crate::compat::cpp_try!(self.integer(kI32, 1));
        self.select_value(&hit, &yes, &no)
    }
    pub(super) fn lanewise_convert(
        &self,
        call: &LanewiseCall<'u>,
    ) -> Result<RValue, EmissionFailure> {
        let nearest = call.operation == V::ConvertNearest;
        let zero_extend = call.operation == V::ExtendUnsigned;
        let converted = |this: &Self,
                         mut value: RValue,
                         from: &'u SemanticType,
                         to: &'u SemanticType|
         -> Result<RValue, EmissionFailure> {
            let target = crate::compat::cpp_try!(this.lowering_.storage_type(to));
            if IsFloating(from) && IsFloating(to) {
                let target_size = crate::compat::cpp_try!(this.lowering_.size_of(to, 0));
                let source_size = crate::compat::cpp_try!(this.lowering_.size_of(from, 0));
                return this.convert_op(
                    if target_size > source_size {
                        ConvertOp::FPExt
                    } else {
                        ConvertOp::FPTrunc
                    },
                    target,
                    &value,
                );
            }
            if IsFloating(to) {
                return this.convert_op(ConvertOp::SIToFP, target, &value);
            }
            if IsFloating(from) {
                if nearest {
                    let size = crate::compat::cpp_try!(this.lowering_.size_of(from, 0));
                    value = crate::compat::cpp_try!(this.soft_call(
                        if size == 8 {
                            SoftFloatHelper::Rint
                        } else {
                            SoftFloatHelper::RintF
                        },
                        &value,
                        None,
                    ));
                }
                return this.convert_op(ConvertOp::FPToSI, target, &value);
            }
            this.convert_op(
                if zero_extend {
                    ConvertOp::ZExt
                } else {
                    ConvertOp::SExt
                },
                target,
                &value,
            )
        };
        if call.operation == V::ConvertLow {
            let vector = call.result.unqualified_type();
            let bytes = crate::compat::cpp_try!(self.lowering_.size_of(call.lane(), 0));
            let mut slot = kNoId;
            let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
            let source = call.types[1].must();
            let lanes = source.kind == SK::Vector;
            let low = if lanes {
                crate::compat::cpp_try!(self.vector_lane(call.addresses[1], source, 0))
            } else {
                call.values[1]
            };
            let value = crate::compat::cpp_try!(converted(
                self,
                low,
                if lanes {
                    source.element_type().must().unqualified_type()
                } else {
                    source
                },
                call.lane(),
            ));
            crate::compat::cpp_try!(self.set_vector_lane(out, vector, 0, &value));
            for i in 1..call.lanes() {
                let bits = crate::compat::cpp_try!(self.lane_bits(call.addresses[0], bytes, i));
                crate::compat::cpp_try!(self.set_lane_bits(out, bytes, i, &bits));
            }
            return self.finish_lanes(vector, slot);
        }
        let source = call.types[0].must();
        let from = source.element_type().must().unqualified_type();
        let vector = call.result.unqualified_type();
        if vector.kind != SK::Vector {
            let value = crate::compat::cpp_try!(self.vector_lane(call.addresses[0], source, 0));
            return converted(self, value, from, vector);
        }
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        let count = if call.lanes() < source.bound {
            call.lanes()
        } else {
            source.bound
        };
        for i in 0..count {
            let value = crate::compat::cpp_try!(self.vector_lane(call.addresses[0], source, i));
            let value = crate::compat::cpp_try!(converted(self, value, from, call.lane()));
            crate::compat::cpp_try!(self.set_vector_lane(out, vector, i, &value));
        }
        self.finish_lanes(vector, slot)
    }
    pub(super) fn lanewise_move(&self, call: &LanewiseCall<'u>) -> Result<RValue, EmissionFailure> {
        let vector = call.result.unqualified_type();
        let bytes = crate::compat::cpp_try!(self.lowering_.size_of(call.lane(), 0));
        let n = call.lanes();
        let a = call.addresses[0];
        let b = call.addresses[1];
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        for i in 0..n {
            let mut second = false;
            let mut from = i;
            match call.operation {
                V::MoveScalar => second = i == 0,
                V::MoveHighToLow => {
                    second = i < 2;
                    from = if i < 2 { i + 2 } else { i };
                }
                V::MoveLowToHigh => {
                    second = i >= 2;
                    from = if i >= 2 { i - 2 } else { i };
                }
                V::UnpackLow | V::UnpackHigh => {
                    second = i % 2 != 0;
                    from = i / 2
                        + if call.operation == V::UnpackHigh {
                            n / 2
                        } else {
                            0
                        };
                }
                V::DuplicateOdd => from = i | 1,
                V::DuplicateEven => from = i & !1,
                _ => {
                    if i != 0 {
                        continue;
                    }
                }
            }
            let value =
                crate::compat::cpp_try!(self.lane_bits(if second { b } else { a }, bytes, from,));
            crate::compat::cpp_try!(self.set_lane_bits(out, bytes, i, &value));
        }
        self.finish_lanes(vector, slot)
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub(super) fn lanewise_saturate(
        &self,
        call: &LanewiseCall<'u>,
    ) -> Result<RValue, EmissionFailure> {
        let vector = call.result.unqualified_type();
        let bytes = crate::compat::cpp_try!(self.lowering_.size_of(call.lane(), 0));
        let narrow = BitsType(bytes);
        let op = call.operation;
        let average = op == V::Average;
        let is_signed = op == V::AddSaturate || op == V::SubSaturate;
        let subtract = op == V::SubSaturate || op == V::SubSaturateUnsigned;
        let extend = if is_signed {
            ConvertOp::SExt
        } else {
            ConvertOp::ZExt
        };
        let top = 1i64 << (bytes * 8 - u64::from(is_signed));
        let lowest = crate::compat::cpp_try!(self.integer(
            kI32,
            if is_signed {
                top.wrapping_neg() as u64
            } else {
                0
            },
        ));
        let highest = crate::compat::cpp_try!(self.integer(kI32, top.wrapping_sub(1) as u64));
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        for i in 0..call.lanes() {
            let value = crate::compat::cpp_try!(self.lane_bits(call.addresses[0], bytes, i));
            let x = crate::compat::cpp_try!(self.convert_op(extend, kI32, &value));
            let value = crate::compat::cpp_try!(self.lane_bits(call.addresses[1], bytes, i));
            let y = crate::compat::cpp_try!(self.convert_op(extend, kI32, &value));
            let mut wide = crate::compat::cpp_try!(self.binary(
                if subtract {
                    BinaryOp::Sub
                } else {
                    BinaryOp::Add
                },
                kI32,
                &x,
                &y,
                0,
            ));
            if average {
                let shift = crate::compat::cpp_try!(self.integer(kI32, 1));
                let one = crate::compat::cpp_try!(self.integer(kI32, 1));
                let sum = crate::compat::cpp_try!(self.binary(BinaryOp::Add, kI32, &wide, &one, 0));
                wide = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, kI32, &sum, &shift, 0));
            } else {
                let low = crate::compat::cpp_try!(self.compare(
                    ComparePredicate::Lt,
                    kI32,
                    &wide,
                    &lowest,
                ));
                wide = crate::compat::cpp_try!(self.select_value(&low, &lowest, &wide));
                let high = crate::compat::cpp_try!(self.compare(
                    ComparePredicate::Gt,
                    kI32,
                    &wide,
                    &highest,
                ));
                wide = crate::compat::cpp_try!(self.select_value(&high, &highest, &wide));
            }
            let value = crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, narrow, &wide));
            crate::compat::cpp_try!(self.set_lane_bits(out, bytes, i, &value));
        }
        self.finish_lanes(vector, slot)
    }
    pub(super) fn lanewise_multiply(
        &self,
        call: &LanewiseCall<'u>,
    ) -> Result<RValue, EmissionFailure> {
        let vector = call.result.unqualified_type();
        let op = call.operation;
        let a = call.addresses[0];
        let b = call.addresses[1];
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        let sixteen = crate::compat::cpp_try!(self.integer(kI32, 16));
        if op == V::MulWide || op == V::MulWideUnsigned {
            let extend = if op == V::MulWide {
                ConvertOp::SExt
            } else {
                ConvertOp::ZExt
            };
            for i in 0..2 {
                let value = crate::compat::cpp_try!(self.lane_bits(b, 4, i * 2));
                let y = crate::compat::cpp_try!(self.convert_op(extend, kI64, &value));
                let value = crate::compat::cpp_try!(self.lane_bits(a, 4, i * 2));
                let x = crate::compat::cpp_try!(self.convert_op(extend, kI64, &value));
                let value = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, kI64, &x, &y, 0));
                crate::compat::cpp_try!(self.set_lane_bits(out, 8, i, &value));
            }
            return self.finish_lanes(vector, slot);
        }
        let signed_lane =
            |this: &Self, from: Value, bytes: u64, lane: u64| -> Result<RValue, EmissionFailure> {
                let value = crate::compat::cpp_try!(this.lane_bits(from, bytes, lane));
                this.convert_op(ConvertOp::SExt, kI32, &value)
            };
        if op == V::MulAdd {
            for i in 0..4 {
                let y = crate::compat::cpp_try!(signed_lane(self, b, 2, i * 2));
                let x = crate::compat::cpp_try!(signed_lane(self, a, 2, i * 2));
                let low = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, kI32, &x, &y, 0));
                let y = crate::compat::cpp_try!(signed_lane(self, b, 2, i * 2 + 1));
                let x = crate::compat::cpp_try!(signed_lane(self, a, 2, i * 2 + 1));
                let high = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, kI32, &x, &y, 0));
                let sum = crate::compat::cpp_try!(self.binary(BinaryOp::Add, kI32, &low, &high, 0));
                crate::compat::cpp_try!(self.set_lane_bits(out, 4, i, &sum));
            }
            return self.finish_lanes(vector, slot);
        }
        if op == V::MulAddBytes {
            let lowest = crate::compat::cpp_try!(self.integer(kI32, (-32768i64) as u64));
            let highest = crate::compat::cpp_try!(self.integer(kI32, 32767));
            for i in 0..8 {
                let mut sum = crate::compat::cpp_try!(self.integer(kI32, 0));
                for k in 0..2 {
                    let value = crate::compat::cpp_try!(self.lane_bits(a, 1, i * 2 + k));
                    let x = crate::compat::cpp_try!(self.convert_op(ConvertOp::ZExt, kI32, &value));
                    let y = crate::compat::cpp_try!(signed_lane(self, b, 1, i * 2 + k));
                    let value =
                        crate::compat::cpp_try!(self.binary(BinaryOp::Mul, kI32, &x, &y, 0));
                    sum =
                        crate::compat::cpp_try!(self.binary(BinaryOp::Add, kI32, &sum, &value, 0));
                }
                let low = crate::compat::cpp_try!(self.compare(
                    ComparePredicate::Lt,
                    kI32,
                    &sum,
                    &lowest,
                ));
                sum = crate::compat::cpp_try!(self.select_value(&low, &lowest, &sum));
                let high = crate::compat::cpp_try!(self.compare(
                    ComparePredicate::Gt,
                    kI32,
                    &sum,
                    &highest,
                ));
                sum = crate::compat::cpp_try!(self.select_value(&high, &highest, &sum));
                let value =
                    crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, BitsType(2), &sum));
                crate::compat::cpp_try!(self.set_lane_bits(out, 2, i, &value));
            }
            return self.finish_lanes(vector, slot);
        }
        let extend = if op == V::MulHighUnsigned {
            ConvertOp::ZExt
        } else {
            ConvertOp::SExt
        };
        for i in 0..8 {
            let value = crate::compat::cpp_try!(self.lane_bits(b, 2, i));
            let y = crate::compat::cpp_try!(self.convert_op(extend, kI32, &value));
            let value = crate::compat::cpp_try!(self.lane_bits(a, 2, i));
            let x = crate::compat::cpp_try!(self.convert_op(extend, kI32, &value));
            let product = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, kI32, &x, &y, 0));
            let high = if op == V::MulHighRound {
                let final_shift = crate::compat::cpp_try!(self.integer(kI32, 1));
                let one = crate::compat::cpp_try!(self.integer(kI32, 1));
                let fourteen = crate::compat::cpp_try!(self.integer(kI32, 14));
                let shifted = crate::compat::cpp_try!(self.binary(
                    BinaryOp::Shr,
                    kI32,
                    &product,
                    &fourteen,
                    0,
                ));
                let rounded =
                    crate::compat::cpp_try!(self.binary(BinaryOp::Add, kI32, &shifted, &one, 0));
                crate::compat::cpp_try!(
                    self.binary(BinaryOp::Shr, kI32, &rounded, &final_shift, 0,)
                )
            } else {
                crate::compat::cpp_try!(self.binary(BinaryOp::UShr, kI32, &product, &sixteen, 0,))
            };
            let value =
                crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, BitsType(2), &high));
            crate::compat::cpp_try!(self.set_lane_bits(out, 2, i, &value));
        }
        self.finish_lanes(vector, slot)
    }
    pub(super) fn lanewise_extreme(
        &self,
        call: &LanewiseCall<'u>,
    ) -> Result<RValue, EmissionFailure> {
        let vector = call.result.unqualified_type();
        let bytes = crate::compat::cpp_try!(self.lowering_.size_of(call.lane(), 0));
        let ty = BitsType(bytes);
        let op = call.operation;
        let predicate = if op == V::MaxSigned {
            ComparePredicate::Gt
        } else if op == V::MinSigned {
            ComparePredicate::Lt
        } else if op == V::MaxUnsigned {
            ComparePredicate::Ugt
        } else {
            ComparePredicate::Ult
        };
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        for i in 0..call.lanes() {
            let x = crate::compat::cpp_try!(self.lane_bits(call.addresses[0], bytes, i));
            let y = crate::compat::cpp_try!(self.lane_bits(call.addresses[1], bytes, i));
            let test = crate::compat::cpp_try!(self.compare(predicate, ty, &x, &y));
            let value = crate::compat::cpp_try!(self.select_value(&test, &x, &y));
            crate::compat::cpp_try!(self.set_lane_bits(out, bytes, i, &value));
        }
        self.finish_lanes(vector, slot)
    }
    pub(super) fn lanewise_shift(
        &self,
        call: &LanewiseCall<'u>,
    ) -> Result<RValue, EmissionFailure> {
        let vector = call.result.unqualified_type();
        let bytes = crate::compat::cpp_try!(self.lowering_.size_of(call.lane(), 0));
        let ty = BitsType(bytes);
        let op = call.operation;
        let bits = bytes * 8;
        let count = crate::compat::cpp_try!(self.lane_bits(call.addresses[1], 8, 0));
        let limit = crate::compat::cpp_try!(self.integer(kI64, bits));
        let valid =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ult, kI64, &count, &limit));
        let last = crate::compat::cpp_try!(self.integer(kI64, bits - 1));
        let safe = crate::compat::cpp_try!(self.select_value(&valid, &count, &last));
        let shift = if bytes == 8 {
            safe
        } else {
            crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, ty, &safe))
        };
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        for i in 0..call.lanes() {
            let value = crate::compat::cpp_try!(self.lane_bits(call.addresses[0], bytes, i));
            let lane = crate::compat::cpp_try!(self.binary(
                if op == V::ShiftLeft {
                    BinaryOp::Shl
                } else if op == V::ShiftRightLogical {
                    BinaryOp::UShr
                } else {
                    BinaryOp::Shr
                },
                ty,
                &value,
                &shift,
                0,
            ));
            let value = if op == V::ShiftRightArithmetic {
                lane
            } else {
                let zero = crate::compat::cpp_try!(self.integer(ty, 0));
                crate::compat::cpp_try!(self.select_value(&valid, &lane, &zero))
            };
            crate::compat::cpp_try!(self.set_lane_bits(out, bytes, i, &value));
        }
        self.finish_lanes(vector, slot)
    }
    pub(super) fn lanewise_magnitude(
        &self,
        call: &LanewiseCall<'u>,
    ) -> Result<RValue, EmissionFailure> {
        let vector = call.result.unqualified_type();
        let a = call.addresses[0];
        let b = call.addresses[1];
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        if call.operation == V::SumAbsoluteDifference {
            for half in 0..2 {
                let mut sum = crate::compat::cpp_try!(self.integer(kI32, 0));
                for i in 0..8 {
                    let value = crate::compat::cpp_try!(self.lane_bits(a, 1, half * 8 + i));
                    let x = crate::compat::cpp_try!(self.convert_op(ConvertOp::ZExt, kI32, &value));
                    let value = crate::compat::cpp_try!(self.lane_bits(b, 1, half * 8 + i));
                    let y = crate::compat::cpp_try!(self.convert_op(ConvertOp::ZExt, kI32, &value));
                    let difference =
                        crate::compat::cpp_try!(self.binary(BinaryOp::Sub, kI32, &x, &y, 0));
                    let zero = crate::compat::cpp_try!(self.integer(kI32, 0));
                    let negated = crate::compat::cpp_try!(self.binary(
                        BinaryOp::Sub,
                        kI32,
                        &zero,
                        &difference,
                        0,
                    ));
                    let zero = crate::compat::cpp_try!(self.integer(kI32, 0));
                    let negative = crate::compat::cpp_try!(self.compare(
                        ComparePredicate::Lt,
                        kI32,
                        &difference,
                        &zero,
                    ));
                    let magnitude = crate::compat::cpp_try!(self.select_value(
                        &negative,
                        &negated,
                        &difference,
                    ));
                    sum = crate::compat::cpp_try!(self.binary(
                        BinaryOp::Add,
                        kI32,
                        &sum,
                        &magnitude,
                        0,
                    ));
                }
                let value = crate::compat::cpp_try!(self.convert_op(ConvertOp::ZExt, kI64, &sum));
                crate::compat::cpp_try!(self.set_lane_bits(out, 8, half, &value));
            }
            return self.finish_lanes(vector, slot);
        }
        let bytes = crate::compat::cpp_try!(self.lowering_.size_of(call.lane(), 0));
        let ty = BitsType(bytes);
        let zero = crate::compat::cpp_try!(self.integer(ty, 0));
        for i in 0..call.lanes() {
            let x = crate::compat::cpp_try!(self.lane_bits(a, bytes, i));
            let negated = crate::compat::cpp_try!(self.binary(BinaryOp::Sub, ty, &zero, &x, 0));
            if call.operation == V::Abs {
                let negative =
                    crate::compat::cpp_try!(self.compare(ComparePredicate::Lt, ty, &x, &zero));
                let value = crate::compat::cpp_try!(self.select_value(&negative, &negated, &x));
                crate::compat::cpp_try!(self.set_lane_bits(out, bytes, i, &value));
                continue;
            }
            let y = crate::compat::cpp_try!(self.lane_bits(b, bytes, i));
            let empty = crate::compat::cpp_try!(self.compare(ComparePredicate::Eq, ty, &y, &zero));
            let kept = crate::compat::cpp_try!(self.select_value(&empty, &zero, &x));
            let negative =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Lt, ty, &y, &zero));
            let value = crate::compat::cpp_try!(self.select_value(&negative, &negated, &kept));
            crate::compat::cpp_try!(self.set_lane_bits(out, bytes, i, &value));
        }
        self.finish_lanes(vector, slot)
    }
    pub(super) fn lanewise_bytes(
        &self,
        call: &LanewiseCall<'u>,
    ) -> Result<RValue, EmissionFailure> {
        let vector = call.result.unqualified_type();
        let byte = BitsType(1);
        let u8 = Type::scalar(TypeKind::I8);
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        let byte_at =
            |this: &Self, base: Value, offset: &RValue| -> Result<RValue, EmissionFailure> {
                let mut place: Place = crate::compat::zeroed::zeroed();
                place.storage =
                    crate::compat::cpp_try!(this.index(u8, IPK_FIELD.0, base, offset)).value;
                place.untyped = true;
                this.load(byte, &place)
            };
        if call.operation == V::ByteShuffle {
            for i in 0..16 {
                let selector = crate::compat::cpp_try!(self.lane_bits(call.addresses[1], 1, i));
                let wide =
                    crate::compat::cpp_try!(self.convert_op(ConvertOp::ZExt, kI64, &selector));
                let mask = crate::compat::cpp_try!(self.integer(kI64, 15));
                let offset =
                    crate::compat::cpp_try!(self.binary(BinaryOp::And, kI64, &wide, &mask, 0));
                let picked = crate::compat::cpp_try!(byte_at(self, call.addresses[0], &offset));
                let zero = crate::compat::cpp_try!(self.integer(byte, 0));
                let negative = crate::compat::cpp_try!(self.compare(
                    ComparePredicate::Lt,
                    byte,
                    &selector,
                    &zero,
                ));
                let zero = crate::compat::cpp_try!(self.integer(byte, 0));
                let value = crate::compat::cpp_try!(self.select_value(&negative, &zero, &picked));
                crate::compat::cpp_try!(self.set_lane_bits(out, 1, i, &value));
            }
            return self.finish_lanes(vector, slot);
        }
        let pair = Type::object(32, 4);
        let mut storage: Place = crate::compat::zeroed::zeroed();
        storage.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Vector, pair)
        ));
        let joined = crate::compat::cpp_try!(self.address_of(&storage));
        for i in 0..2 {
            let value = crate::compat::cpp_try!(self.lane_bits(call.addresses[1], 8, i));
            crate::compat::cpp_try!(self.set_lane_bits(joined, 8, i, &value));
            let value = crate::compat::cpp_try!(self.lane_bits(call.addresses[0], 8, i));
            crate::compat::cpp_try!(self.set_lane_bits(joined, 8, i + 2, &value));
        }
        let in_bytes = call.types[0].must().bound == 16;
        let shift = if in_bytes {
            call.values[2]
        } else {
            let three = crate::compat::cpp_try!(self.integer(kI32, 3));
            crate::compat::cpp_try!(self.binary(BinaryOp::UShr, kI32, &call.values[2], &three, 0))
        };
        let start = crate::compat::cpp_try!(self.convert_op(ConvertOp::ZExt, kI64, &shift));
        for i in 0..16 {
            let position = crate::compat::cpp_try!(self.integer(kI64, i));
            let at =
                crate::compat::cpp_try!(self.binary(BinaryOp::Add, kI64, &start, &position, 0));
            let limit = crate::compat::cpp_try!(self.integer(kI64, 32));
            let inside =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Ult, kI64, &at, &limit));
            let zero = crate::compat::cpp_try!(self.integer(kI64, 0));
            let offset = crate::compat::cpp_try!(self.select_value(&inside, &at, &zero));
            let value = crate::compat::cpp_try!(byte_at(self, joined, &offset));
            let zero = crate::compat::cpp_try!(self.integer(byte, 0));
            let value = crate::compat::cpp_try!(self.select_value(&inside, &value, &zero));
            crate::compat::cpp_try!(self.set_lane_bits(out, 1, i, &value));
        }
        self.finish_lanes(vector, slot)
    }
    pub(super) fn lanewise_horizontal(
        &self,
        call: &LanewiseCall<'u>,
    ) -> Result<RValue, EmissionFailure> {
        let vector = call.result.unqualified_type();
        let lane = call.lane();
        let n = call.lanes();
        let op = call.operation;
        let subtract = op == V::HorizontalSub || op == V::HorizontalSubSaturate;
        let saturate = op == V::HorizontalAddSaturate || op == V::HorizontalSubSaturate;
        let lowest = crate::compat::cpp_try!(self.integer(kI32, (-32768i64) as u64));
        let highest = crate::compat::cpp_try!(self.integer(kI32, 32767));
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        for i in 0..n {
            let source = if i < n / 2 {
                call.addresses[0]
            } else {
                call.addresses[1]
            };
            let first = (i % (n / 2)) * 2;
            let x = crate::compat::cpp_try!(self.vector_lane(source, vector, first));
            let y = crate::compat::cpp_try!(self.vector_lane(source, vector, first + 1));
            if !saturate {
                let value = crate::compat::cpp_try!(
                    self.arithmetic_op(
                        (if subtract {
                            TokenKind::OP_MINUS
                        } else {
                            TokenKind::OP_PLUS
                        })
                        .0 as u32,
                        lane,
                        &x,
                        &y,
                    )
                );
                crate::compat::cpp_try!(self.set_vector_lane(out, vector, i, &value));
                continue;
            }
            let wide_y = crate::compat::cpp_try!(self.convert_op(ConvertOp::SExt, kI32, &y));
            let wide_x = crate::compat::cpp_try!(self.convert_op(ConvertOp::SExt, kI32, &x));
            let mut wide = crate::compat::cpp_try!(self.binary(
                if subtract {
                    BinaryOp::Sub
                } else {
                    BinaryOp::Add
                },
                kI32,
                &wide_x,
                &wide_y,
                0,
            ));
            let low =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Lt, kI32, &wide, &lowest));
            wide = crate::compat::cpp_try!(self.select_value(&low, &lowest, &wide));
            let high =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Gt, kI32, &wide, &highest));
            wide = crate::compat::cpp_try!(self.select_value(&high, &highest, &wide));
            let value = crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, x.r#type, &wide));
            crate::compat::cpp_try!(self.set_vector_lane(out, vector, i, &value));
        }
        self.finish_lanes(vector, slot)
    }
    pub(super) fn lanewise_blend(
        &self,
        call: &LanewiseCall<'u>,
    ) -> Result<RValue, EmissionFailure> {
        let vector = call.result.unqualified_type();
        let bytes = crate::compat::cpp_try!(self.lowering_.size_of(call.lane(), 0));
        let bits = BitsType(bytes);
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        for i in 0..call.lanes() {
            let second = if call.operation == V::Blend {
                let zero = crate::compat::cpp_try!(self.integer(kI32, 0));
                let mask = crate::compat::cpp_try!(self.integer(kI32, 1u64 << i));
                let masked = crate::compat::cpp_try!(self.binary(
                    BinaryOp::And,
                    kI32,
                    &call.values[2],
                    &mask,
                    0,
                ));
                crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, kI32, &masked, &zero))
            } else {
                let zero = crate::compat::cpp_try!(self.integer(bits, 0));
                let mask = crate::compat::cpp_try!(self.lane_bits(call.addresses[2], bytes, i));
                crate::compat::cpp_try!(self.compare(ComparePredicate::Lt, bits, &mask, &zero))
            };
            // The pinned build evaluates select_value's arguments right to left:
            // the first operand's lane is loaded before the second's.
            let first_bits = crate::compat::cpp_try!(self.lane_bits(call.addresses[0], bytes, i));
            let second_bits = crate::compat::cpp_try!(self.lane_bits(call.addresses[1], bytes, i));
            let value =
                crate::compat::cpp_try!(self.select_value(&second, &second_bits, &first_bits));
            crate::compat::cpp_try!(self.set_lane_bits(out, bytes, i, &value));
        }
        self.finish_lanes(vector, slot)
    }
    #[inline(never)]
    pub(super) fn lanewise_memory(
        &self,
        call: &LanewiseCall<'u>,
    ) -> Result<RValue, EmissionFailure> {
        let high_half = |op: V| {
            if op == V::LoadHigh || op == V::StoreHigh {
                2u64
            } else {
                0u64
            }
        };
        let none = RValue {
            value: Value::none(),
            r#type: Type::scalar(TypeKind::Void),
        };
        match call.operation {
            V::Fence => {
                let mut fence =
                    make_instruction(Opcode::AtomicThreadFence, Type::scalar(TypeKind::Void));
                fence.order = super::lowir_types_h::MemoryOrder::SeqCst;
                crate::compat::cpp_try!(self.emit(&fence));
                return Ok(none);
            }
            V::Hint => return Ok(none),
            V::Store => {
                let mut place: Place = crate::compat::zeroed::zeroed();
                place.storage = call.values[0].value;
                place.untyped = true;
                let ty = crate::compat::cpp_try!(self.lowering_.storage_type(call.types[1].must()));
                crate::compat::cpp_try!(self.store(ty, &call.values[1], &place));
                return Ok(none);
            }
            V::StoreValue => {
                let mut place: Place = crate::compat::zeroed::zeroed();
                place.storage = call.values[1].value;
                place.untyped = true;
                let ty = crate::compat::cpp_try!(self.lowering_.storage_type(call.types[0].must()));
                crate::compat::cpp_try!(self.store(ty, &call.values[0], &place));
                return Ok(none);
            }
            V::Load | V::MaskedLoad => {
                let mut place: Place = crate::compat::zeroed::zeroed();
                place.storage = call.values[0].value;
                place.untyped = true;
                let ty = crate::compat::cpp_try!(self.lowering_.storage_type(call.result));
                return self.load(ty, &place);
            }
            V::StoreHigh | V::StoreLow => {
                for i in 0..2 {
                    let value = crate::compat::cpp_try!(self.lane_bits(
                        call.addresses[1],
                        4,
                        high_half(call.operation) + i,
                    ));
                    crate::compat::cpp_try!(self.set_lane_bits(call.values[0].value, 4, i, &value));
                }
                return Ok(none);
            }
            _ => {}
        }
        let vector = call.result.unqualified_type();
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        let loaded = high_half(call.operation);
        for i in 0..4 {
            let from_memory = i >= loaded && i < loaded + 2;
            let value = if from_memory {
                crate::compat::cpp_try!(self.lane_bits(call.values[1].value, 4, i - loaded))
            } else {
                crate::compat::cpp_try!(self.lane_bits(call.addresses[0], 4, i))
            };
            crate::compat::cpp_try!(self.set_lane_bits(out, 4, i, &value));
        }
        self.finish_lanes(vector, slot)
    }
}
