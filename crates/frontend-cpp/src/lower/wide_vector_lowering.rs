#![forbid(unsafe_code)]
//! Translation of dev/src/lower/wide_vector_lowering.cpp.
use super::ast_expressions_h::CallExpr;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, LanewiseCall, Place, RValue};
use super::function_records_h::Intrinsic;
use super::gnu_builtins_h::VectorLanewiseOp as V;
use super::ir_symbol_model_h::IPK_FIELD;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, ConvertOp, Opcode, Type, TypeKind, VectorOp,
};
use super::program_lowering_h::LoweringError;
use super::semantic_types_h::{Type as SemanticType, TypeKind as SemanticKind};
use crate::compat::node::{Must as _, Node};

const kI32: Type = Type(TypeKind::I32.0 as u64);
const kI64: Type = Type(TypeKind::I64.0 as u64);
const kV128: Type = Type(TypeKind::V128.0 as u64);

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

fn IsVector(r#type: &SemanticType) -> bool {
    r#type.unqualified_type().kind == SemanticKind::Vector
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn vector_pieces(&self, call: &LanewiseCall<'u>) -> Result<u64, EmissionFailure> {
        let mut pieces = 1;
        if IsVector(call.result) {
            pieces = pieces.max(self.lowering_.size_of(call.result, 0)? / 16);
        }
        for i in 0..call.count as usize {
            let ty = call.types[i].must();
            if IsVector(ty) {
                pieces = pieces.max(self.lowering_.size_of(ty, 0)? / 16);
            }
        }
        Ok(pieces)
    }

    fn piece_type(&self, vector: &'u SemanticType) -> Result<&'u SemanticType, EmissionFailure> {
        let lane = vector.unqualified_type().element_type().must();
        let lanes = 16 / self.lowering_.size_of(lane, 0)?;
        Ok(self
            .lowering_
            .unit_graph()
            .types
            .vector(lane, lanes, None, false)?)
    }

    fn vector_piece(&self, address: Value, piece: u64) -> Result<RValue, EmissionFailure> {
        let mut place: Place = crate::compat::zeroed::zeroed();
        let offset = self.integer(kI64, piece * 16)?;
        place.storage = self
            .index(Type::scalar(TypeKind::I8), IPK_FIELD.0, address, &offset)?
            .value;
        place.untyped = true;
        self.load(kV128, &place)
    }

    fn set_vector_piece(
        &self,
        address: Value,
        piece: u64,
        value: &RValue,
    ) -> Result<(), EmissionFailure> {
        let mut place: Place = crate::compat::zeroed::zeroed();
        let offset = self.integer(kI64, piece * 16)?;
        place.storage = self
            .index(Type::scalar(TypeKind::I8), IPK_FIELD.0, address, &offset)?
            .value;
        place.untyped = true;
        self.store(kV128, value, &place)
    }

    fn vector_pair(&self, low: u64, high: u64) -> Result<RValue, EmissionFailure> {
        let a = self.integer(kI64, low)?;
        let b = self.integer(kI64, high)?;
        let first = self.vector_instruction(VectorOp::Fromi64, Some(&a), None, None, -1, kV128)?;
        let second = self.vector_instruction(VectorOp::Fromi64, Some(&b), None, None, -1, kV128)?;
        self.vector_instruction(
            VectorOp::Punpcklqdq,
            Some(&first),
            Some(&second),
            None,
            -1,
            kV128,
        )
    }

    fn byte_lane_mask(&self, bits: &RValue) -> Result<RValue, EmissionFailure> {
        let weights = 0x8040201008040201;
        let spread = self.vector_pair(0, 0x0101010101010101)?;
        let tested = self.vector_pair(weights, weights)?;
        let word = self.convert_op(ConvertOp::Trunc, kI32, bits)?;
        let value =
            self.vector_instruction(VectorOp::Fromi32, Some(&word), None, None, -1, kV128)?;
        let lanes = self.vector_instruction(
            VectorOp::Pshufb,
            Some(&value),
            Some(&spread),
            None,
            -1,
            kV128,
        )?;
        let picked =
            self.vector_instruction(VectorOp::Pand, Some(&lanes), Some(&tested), None, -1, kV128)?;
        self.vector_instruction(
            VectorOp::Pcmpeqb,
            Some(&picked),
            Some(&tested),
            None,
            -1,
            kV128,
        )
    }

    fn masked_lanes(
        &self,
        vector: &'u SemanticType,
        value: &RValue,
        passthrough: &RValue,
        mask: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        let vector = vector.unqualified_type();
        let lanes = vector.bound;
        let all = if lanes >= 64 {
            u64::MAX
        } else {
            (1u64 << lanes) - 1
        };
        let mut bits = 0;
        if self.is_integer_literal(mask, &mut bits) && (bits & all) == all {
            return Ok(*value);
        }
        let bytes = self.lowering_.size_of(vector.element_type().must(), 0)?;
        let wide = if mask.r#type == kI64 {
            *mask
        } else {
            self.convert_op(ConvertOp::ZExt, kI64, mask)?
        };
        let chosen = self.vector_storage(value)?;
        let kept = self.vector_storage(passthrough)?;
        let mut slot = kNoId;
        let out = self.zeroed_vector(vector, &mut slot)?;
        if bytes == 1 {
            let mut piece = 0;
            while piece * 16 < lanes {
                let shift = self.integer(kI64, piece * 16)?;
                let part = self.binary(BinaryOp::UShr, kI64, &wide, &shift, 0)?;
                let lane_mask = self.byte_lane_mask(&part)?;
                let a = self.vector_piece(kept, piece)?;
                let b = self.vector_piece(chosen, piece)?;
                let blended = self.vector_instruction(
                    VectorOp::Pblendvb,
                    Some(&a),
                    Some(&b),
                    Some(&lane_mask),
                    -1,
                    kV128,
                )?;
                self.set_vector_piece(out, piece, &blended)?;
                piece += 1;
            }
            return self.finish_lanes(vector, slot);
        }
        for i in 0..lanes {
            let amount = self.integer(kI64, i)?;
            let shifted = self.binary(BinaryOp::UShr, kI64, &wide, &amount, 0)?;
            let one = self.integer(kI64, 1)?;
            let bit = self.binary(BinaryOp::And, kI64, &shifted, &one, 0)?;
            let zero = self.integer(kI64, 0)?;
            let set = self.compare(ComparePredicate::Ne, kI64, &bit, &zero)?;
            // The pinned C++ build evaluates select_value's last argument first.
            let fallback = self.lane_bits(kept, bytes, i)?;
            let selected = self.lane_bits(chosen, bytes, i)?;
            let lane = self.select_value(&set, &selected, &fallback)?;
            self.set_lane_bits(out, bytes, i, &lane)?;
        }
        self.finish_lanes(vector, slot)
    }

    #[inline(never)]
    pub(super) fn wide_lanewise(
        &self,
        call: &mut LanewiseCall<'u>,
        expr: Node<'u, CallExpr>,
    ) -> Result<RValue, EmissionFailure> {
        let (passthrough, mask);
        if call.masked {
            call.count -= 2;
            passthrough = call.values[call.count as usize];
            mask = call.values[call.count as usize + 1];
        } else {
            passthrough = RValue {
                value: Value::none(),
                r#type: Type::scalar(TypeKind::Void),
            };
            mask = passthrough;
        }
        let result = match call.operation {
            V::SignMask
            | V::MaskEqual
            | V::MaskGreater
            | V::MaskTest
            | V::MaskCompare
            | V::TestZero => return self.wide_mask(call, expr),
            V::BlendMask | V::SelectMask => return self.wide_select(call),
            V::Compress | V::CompressStore | V::MaskedLoad => {
                return self.wide_masked_copy(call);
            }
            V::PermuteIndexFirst | V::PermuteIndexSecond => self.wide_permute(call)?,
            V::ExtractPiece | V::InsertPiece | V::Widen | V::Narrow => {
                self.wide_piece_move(call)?
            }
            V::Extend | V::ExtendUnsigned => self.wide_extend(call, expr)?,
            _ => self.piecewise_vector(call, expr)?,
        };
        if call.masked {
            self.masked_lanes(call.result, &result, &passthrough, &mask)
        } else {
            Ok(result)
        }
    }

    fn piecewise_vector(
        &self,
        call: &LanewiseCall<'u>,
        expr: Node<'u, CallExpr>,
    ) -> Result<RValue, EmissionFailure> {
        let result = call.result.unqualified_type();
        if !IsVector(result) {
            return Err(LoweringError::new(
                expr.base_.location,
                c"a packed operation without a vector result in 128-bit pieces",
            )?
            .into());
        }
        let pieces = self.lowering_.size_of(result, 0)? / 16;
        let mut sources = [Value::none(); 4];
        for (i, source_entry) in sources[..call.count as usize].iter_mut().enumerate() {
            if IsVector(call.types[i].must()) {
                *source_entry = self.vector_storage(&call.values[i])?;
            }
        }
        let int_shift = (call.operation == V::ShiftLeft
            || call.operation == V::ShiftRightLogical
            || call.operation == V::ShiftRightArithmetic)
            && call.count == 2
            && !IsVector(call.types[1].must());
        let storage_type = self.lowering_.storage_type(result)?;
        let slot = self.generated_slot(SlotKind::Vector, storage_type)?;
        let mut storage: Place = crate::compat::zeroed::zeroed();
        storage.storage = Value::slot(slot);
        let out = self.address_of(&storage)?;
        for p in 0..pieces {
            let mut piece = *call;
            piece.masked = false;
            piece.result = self.piece_type(result)?;
            for (i, source_entry) in sources[..call.count as usize].iter().enumerate() {
                let ty = call.types[i].must();
                if IsVector(ty) {
                    piece.types[i] = Some(self.piece_type(ty)?);
                    piece.values[i] = self.vector_piece(*source_entry, p)?;
                }
            }
            let value = if int_shift {
                let operation = if call.operation == V::ShiftLeft {
                    0
                } else if call.operation == V::ShiftRightLogical {
                    1
                } else {
                    2
                };
                self.shift_lanes(piece.result, &piece.values[0], &call.values[1], operation)?
            } else {
                self.lanewise_call(&mut piece, expr)?
            };
            self.set_vector_piece(out, p, &value)?;
        }
        self.finish_lanes(result, slot)
    }

    fn wide_mask(
        &self,
        call: &LanewiseCall<'u>,
        expr: Node<'u, CallExpr>,
    ) -> Result<RValue, EmissionFailure> {
        let op = call.operation;
        let r#type = self.lowering_.storage_type(call.result)?;
        let vector = call.types[0].must();
        let pieces = self.lowering_.size_of(vector, 0)? / 16;
        let a = self.vector_storage(&call.values[0])?;
        let paired = call.count > 1 && IsVector(call.types[1].must());
        let b = if paired {
            self.vector_storage(&call.values[1])?
        } else {
            a
        };
        let mut predicate = 0;
        if op == V::MaskCompare && !self.is_integer_literal(&call.values[2], &mut predicate) {
            return Err(LoweringError::new(
                expr.base_.location,
                c"a mask comparison whose predicate is not a constant",
            )?
            .into());
        }
        let zero = self.vector_instruction(VectorOp::Pzero, None, None, None, -1, kV128)?;
        let mut result = self.integer(r#type, u64::from(op == V::TestZero))?;
        for p in 0..pieces {
            let x = self.vector_piece(a, p)?;
            let y = self.vector_piece(b, p)?;
            if op == V::TestZero {
                let tested =
                    self.vector_instruction(VectorOp::Ptestz, Some(&x), Some(&y), None, -1, kI32)?;
                result = self.binary(BinaryOp::And, kI32, &result, &tested, 0)?;
                continue;
            }
            let mut lanes = x;
            if op == V::MaskEqual || (op == V::MaskCompare && predicate % 4 == 0) {
                lanes = self.vector_instruction(
                    VectorOp::Pcmpeqb,
                    Some(&x),
                    Some(&y),
                    None,
                    -1,
                    kV128,
                )?;
            } else if op == V::MaskGreater || (op == V::MaskCompare && predicate % 4 == 2) {
                lanes = self.vector_instruction(
                    VectorOp::Pcmpgtb,
                    Some(&x),
                    Some(&y),
                    None,
                    -1,
                    kV128,
                )?;
            } else if op == V::MaskCompare && predicate % 4 == 1 {
                lanes = self.vector_instruction(
                    VectorOp::Pcmpgtb,
                    Some(&y),
                    Some(&x),
                    None,
                    -1,
                    kV128,
                )?;
            } else if op == V::MaskCompare {
                lanes = zero;
            } else if op == V::MaskTest {
                let both =
                    self.vector_instruction(VectorOp::Pand, Some(&x), Some(&y), None, -1, kV128)?;
                lanes = self.vector_instruction(
                    VectorOp::Pcmpeqb,
                    Some(&both),
                    Some(&zero),
                    None,
                    -1,
                    kV128,
                )?;
            }
            let negate = if op == V::MaskCompare {
                (predicate >= 4) != (predicate % 4 == 2)
            } else {
                op == V::MaskTest
            };
            let mut bits =
                self.vector_instruction(VectorOp::Pmovmskb, Some(&lanes), None, None, -1, kI32)?;
            if negate {
                let all = self.integer(kI32, 0xffff)?;
                bits = self.binary(BinaryOp::Xor, kI32, &bits, &all, 0)?;
            }
            if r#type != kI32 {
                bits = self.convert_op(ConvertOp::ZExt, r#type, &bits)?;
            }
            if p != 0 {
                let shift = self.integer(r#type, p * 16)?;
                bits = self.binary(BinaryOp::Shl, r#type, &bits, &shift, 0)?;
            }
            result = self.binary(BinaryOp::Or, r#type, &result, &bits, 0)?;
        }
        if op == V::SignMask || op == V::TestZero {
            return Ok(result);
        }
        let mask = &call.values[call.count as usize - 1];
        let given = if mask.r#type == r#type {
            *mask
        } else {
            self.convert_op(ConvertOp::ZExt, r#type, mask)?
        };
        self.binary(BinaryOp::And, r#type, &result, &given, 0)
    }

    fn wide_select(&self, call: &LanewiseCall<'u>) -> Result<RValue, EmissionFailure> {
        let blend = call.operation == V::BlendMask;
        let vector = call.result.unqualified_type();
        let mask = &call.values[if blend { 2 } else { 0 }];
        let other = &call.values[if blend { 0 } else { 2 }];
        self.masked_lanes(vector, &call.values[1], other, mask)
    }

    fn wide_masked_copy(&self, call: &LanewiseCall<'u>) -> Result<RValue, EmissionFailure> {
        let masked_load = call.operation == V::MaskedLoad;
        let to_memory = call.operation == V::CompressStore;
        let vector_index = usize::from(masked_load || to_memory);
        let vector = call.types[vector_index].must();
        let lanes = vector.unqualified_type().bound;
        let lane_mask = if lanes < 64 {
            (1u64 << lanes) - 1
        } else {
            u64::MAX
        };
        let bytes = self
            .lowering_
            .size_of(vector.unqualified_type().element_type().must(), 0)?;
        let lane = BitsType(bytes);
        let given = &call.values[2];
        let mut constant_mask = 0;
        if masked_load && self.is_integer_literal(given, &mut constant_mask) {
            if (constant_mask & lane_mask) == 0 {
                return Ok(call.values[1]);
            }
            if (constant_mask & lane_mask) == lane_mask {
                return self.lanewise_memory(call);
            }
        }
        let source = if masked_load {
            call.values[0].value
        } else {
            self.vector_storage(&call.values[vector_index])?
        };
        let mut slot = kNoId;
        let mut target = call.values[0].value;
        if !to_memory {
            let storage = self.lowering_.storage_type(vector)?;
            slot = self.generated_slot(SlotKind::Vector, storage)?;
            let mut copy: Place = crate::compat::zeroed::zeroed();
            copy.storage = Value::slot(slot);
            self.store(self.lowering_.storage_type(vector)?, &call.values[1], &copy)?;
            target = self.address_of(&copy)?;
        }
        let mut mask = if given.r#type == kI64 {
            *given
        } else {
            self.convert_op(ConvertOp::ZExt, kI64, given)?
        };
        if lanes < 64 {
            let all = self.integer(kI64, lane_mask)?;
            mask = self.binary(BinaryOp::And, kI64, &mask, &all, 0)?;
        }
        let mut left: Place = crate::compat::zeroed::zeroed();
        let mut next: Place = crate::compat::zeroed::zeroed();
        left.storage = Value::slot(self.generated_slot(SlotKind::Vector, kI64)?);
        self.store(kI64, &mask, &left)?;
        if !masked_load {
            next.storage = Value::slot(self.generated_slot(SlotKind::Vector, kI64)?);
            let zero = self.integer(kI64, 0)?;
            self.store(kI64, &zero, &next)?;
        }
        let test = self.new_block(BlockKind::VectorMaskedCopy)?;
        let body = self.new_block(BlockKind::VectorMaskedCopyLane)?;
        let end = self.new_block(BlockKind::VectorMaskedCopyEnd)?;
        self.jump(test)?;
        self.place(test)?;
        let bits = self.load(kI64, &left)?;
        let zero = self.integer(kI64, 0)?;
        let remaining = self.compare(ComparePredicate::Ne, kI64, &bits, &zero)?;
        self.branch(&remaining, body, end)?;
        self.place(body)?;
        let first = self.bit_count(Intrinsic::CountTrailingZeros, bits)?;
        let first = self.convert_op(ConvertOp::ZExt, kI64, &first)?;
        let mut from: Place = crate::compat::zeroed::zeroed();
        let mut to: Place = crate::compat::zeroed::zeroed();
        let width = self.integer(kI64, bytes)?;
        let offset = self.binary(BinaryOp::Mul, kI64, &first, &width, 0)?;
        from.storage = self
            .index(Type::scalar(TypeKind::I8), IPK_FIELD.0, source, &offset)?
            .value;
        from.untyped = true;
        let at = if masked_load {
            first
        } else {
            self.load(kI64, &next)?
        };
        let width = self.integer(kI64, bytes)?;
        let offset = self.binary(BinaryOp::Mul, kI64, &at, &width, 0)?;
        to.storage = self
            .index(Type::scalar(TypeKind::I8), IPK_FIELD.0, target, &offset)?
            .value;
        to.untyped = true;
        let value = self.load(lane, &from)?;
        self.store(lane, &value, &to)?;
        if !masked_load {
            let one = self.integer(kI64, 1)?;
            let following = self.binary(BinaryOp::Add, kI64, &at, &one, 0)?;
            self.store(kI64, &following, &next)?;
        }
        let one = self.integer(kI64, 1)?;
        let minus = self.binary(BinaryOp::Sub, kI64, &bits, &one, 0)?;
        let rest = self.binary(BinaryOp::And, kI64, &bits, &minus, 0)?;
        self.store(kI64, &rest, &left)?;
        self.jump(test)?;
        self.place(end)?;
        if to_memory {
            Ok(RValue {
                value: Value::none(),
                r#type: Type::scalar(TypeKind::Void),
            })
        } else {
            self.finish_lanes(vector, slot)
        }
    }

    fn wide_permute(&self, call: &LanewiseCall<'u>) -> Result<RValue, EmissionFailure> {
        let index_first = call.operation == V::PermuteIndexFirst;
        let vector = call.result.unqualified_type();
        let lanes = vector.bound;
        let bytes = self.lowering_.size_of(vector.element_type().must(), 0)?;
        let total = lanes * bytes;
        let r#type = self.lowering_.storage_type(vector)?;
        let indexes = &call.values[if index_first { 0 } else { 1 }];
        let first = &call.values[if index_first { 1 } else { 0 }];
        let mut tables: Place = crate::compat::zeroed::zeroed();
        tables.storage =
            Value::slot(self.generated_slot(SlotKind::Vector, Type::object(total * 2, 4))?);
        let base = self.address_of(&tables)?;
        for table in 0..2 {
            let mut half: Place = crate::compat::zeroed::zeroed();
            let offset = self.integer(kI64, table * total)?;
            half.storage = self
                .index(Type::scalar(TypeKind::I8), IPK_FIELD.0, base, &offset)?
                .value;
            half.untyped = true;
            self.store(
                r#type,
                if table == 0 { first } else { &call.values[2] },
                &half,
            )?;
        }
        let selectors = self.vector_storage(indexes)?;
        let mut slot = kNoId;
        let out = self.zeroed_vector(vector, &mut slot)?;
        for i in 0..lanes {
            let mut at = self.lane_bits(selectors, bytes, i)?;
            if bytes != 8 {
                at = self.convert_op(ConvertOp::ZExt, kI64, &at)?;
            }
            let mask = self.integer(kI64, lanes * 2 - 1)?;
            at = self.binary(BinaryOp::And, kI64, &at, &mask, 0)?;
            let mut lane: Place = crate::compat::zeroed::zeroed();
            let width = self.integer(kI64, bytes)?;
            let offset = self.binary(BinaryOp::Mul, kI64, &at, &width, 0)?;
            lane.storage = self
                .index(Type::scalar(TypeKind::I8), IPK_FIELD.0, base, &offset)?
                .value;
            lane.untyped = true;
            let value = self.load(BitsType(bytes), &lane)?;
            self.set_lane_bits(out, bytes, i, &value)?;
        }
        let result = self.finish_lanes(vector, slot)?;
        if index_first {
            self.masked_lanes(vector, &result, first, &call.values[3])
        } else {
            Ok(result)
        }
    }

    fn wide_piece_move(&self, call: &LanewiseCall<'u>) -> Result<RValue, EmissionFailure> {
        let result = call.result.unqualified_type();
        let piece_offset =
            |this: &Self, selector: &RValue, pieces: u64| -> Result<RValue, EmissionFailure> {
                let mask = this.integer(selector.r#type, pieces - 1)?;
                let low = this.binary(BinaryOp::And, selector.r#type, selector, &mask, 0)?;
                let wide = if low.r#type == kI64 {
                    low
                } else {
                    this.convert_op(ConvertOp::ZExt, kI64, &low)?
                };
                let width = this.integer(kI64, 16)?;
                this.binary(BinaryOp::Mul, kI64, &wide, &width, 0)
            };
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.untyped = true;
        match call.operation {
            V::ExtractPiece => {
                let source = self.vector_storage(&call.values[0])?;
                let pieces = self.lowering_.size_of(call.types[0].must(), 0)? / 16;
                let offset = piece_offset(self, &call.values[1], pieces)?;
                place.storage = self
                    .index(Type::scalar(TypeKind::I8), IPK_FIELD.0, source, &offset)?
                    .value;
                self.load(kV128, &place)
            }
            V::InsertPiece => {
                let storage = self.lowering_.storage_type(result)?;
                let slot = self.generated_slot(SlotKind::Vector, storage)?;
                let mut copy: Place = crate::compat::zeroed::zeroed();
                copy.storage = Value::slot(slot);
                self.store(self.lowering_.storage_type(result)?, &call.values[0], &copy)?;
                let pieces = self.lowering_.size_of(result, 0)? / 16;
                let offset = piece_offset(self, &call.values[2], pieces)?;
                // The pinned C++ build emits the offset before the slot address.
                let address = self.address_of(&copy)?;
                place.storage = self
                    .index(Type::scalar(TypeKind::I8), IPK_FIELD.0, address, &offset)?
                    .value;
                self.store(kV128, &call.values[1], &place)?;
                self.finish_lanes(result, slot)
            }
            V::Widen => {
                let mut slot = kNoId;
                let out = self.zeroed_vector(result, &mut slot)?;
                self.set_vector_piece(out, 0, &call.values[0])?;
                self.finish_lanes(result, slot)
            }
            _ => {
                let address = self.vector_storage(&call.values[0])?;
                self.vector_piece(address, 0)
            }
        }
    }

    fn wide_extend(
        &self,
        call: &LanewiseCall<'u>,
        expr: Node<'u, CallExpr>,
    ) -> Result<RValue, EmissionFailure> {
        let result = call.result.unqualified_type();
        let source = call.types[0].must();
        let pieces = self.lowering_.size_of(result, 0)? / 16;
        let chunk = 16 * self.lowering_.size_of(source.element_type().must(), 0)?
            / self.lowering_.size_of(result.element_type().must(), 0)?;
        let bytes = self.lowering_.size_of(source, 0)?;
        let padded = Type::object(bytes + 16, 4);
        let staged = self.generated_slot(SlotKind::Vector, padded)?;
        let mut zero = make_instruction(Opcode::ZeroInit, Type::scalar(TypeKind::Void));
        zero.ops[0] = Value::slot(staged);
        zero.immediate = padded.bytes() as i64;
        zero.sub = padded.align_log2() as u8;
        self.emit(&zero)?;
        let mut stage: Place = crate::compat::zeroed::zeroed();
        stage.storage = Value::slot(staged);
        let base = self.address_of(&stage)?;
        let mut whole: Place = crate::compat::zeroed::zeroed();
        whole.storage = base;
        whole.untyped = true;
        self.store(
            self.lowering_.storage_type(source)?,
            &call.values[0],
            &whole,
        )?;
        let mut slot = kNoId;
        let out = self.zeroed_vector(result, &mut slot)?;
        for p in 0..pieces {
            let mut piece = *call;
            piece.masked = false;
            piece.result = self.piece_type(result)?;
            piece.types[0] = Some(self.piece_type(source)?);
            let mut part: Place = crate::compat::zeroed::zeroed();
            let offset = self.integer(kI64, p * chunk)?;
            part.storage = self
                .index(Type::scalar(TypeKind::I8), IPK_FIELD.0, base, &offset)?
                .value;
            part.untyped = true;
            piece.values[0] = self.load(kV128, &part)?;
            let value = self.lanewise_call(&mut piece, expr)?;
            self.set_vector_piece(out, p, &value)?;
        }
        self.finish_lanes(result, slot)
    }
}
