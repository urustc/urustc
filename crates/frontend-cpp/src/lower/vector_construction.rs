//! Translation of dev/src/lower/vector_construction.cpp.
#![forbid(unsafe_code)]
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::RValue;
use super::lowir_types_h::{BinaryOp, ConvertOp, Type, TypeKind, VectorOp};
use super::vector_lowering_cpp::{VectorCastInput, VectorListInput};

impl<'p, 'a, 'u> VectorCastInput<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn vector_scalar_cast(self, given: &RValue) -> Result<RValue, EmissionFailure> {
        let vector = self.layout();
        let lower = vector.lowering();
        let (value, lane) = self.convert(given)?;
        if let Some(result) = vector.spread_registered(&value)? {
            return Ok(result);
        }
        let bytes = lane.bytes()?;
        if vector.registered()? && value.r#type.is_integer() && (bytes == 1 || bytes == 2) {
            let word = Type::scalar(TypeKind::I64);
            let bits = lower.convert_op(ConvertOp::ZExt, word, &value)?;
            let pattern = lower.integer(
                word,
                if bytes == 1 {
                    0x0101010101010101
                } else {
                    0x0001000100010001
                },
            )?;
            let repeated = lower.binary(BinaryOp::Mul, word, &bits, &pattern, 0)?;
            let packed = Type::scalar(TypeKind::V128);
            let half = lower.vector_instruction(
                VectorOp::Fromi64,
                Some(&repeated),
                None,
                None,
                -1,
                packed,
            )?;
            return lower.vector_instruction(
                VectorOp::Punpcklqdq,
                Some(&half),
                Some(&half),
                None,
                -1,
                packed,
            );
        }
        let out = vector.zeroed()?;
        for i in 0..vector.bound() {
            out.write(i, &value)?;
        }
        out.finish()
    }
}

impl<'p, 'a, 'u> VectorListInput<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn direct_small_vector_list(
        self,
        result: &mut RValue,
    ) -> Result<bool, EmissionFailure> {
        let input = self;
        let vector = input.layout();
        let lower = vector.lowering();
        if !vector.registered()? || u64::from(input.element_count()) != vector.unqualified_bound() {
            return Ok(false);
        }
        let lane = vector.unqualified_lane();
        let scalar = lane.storage()?;
        let bytes = lane.bytes()?;
        if !scalar.is_integer() || (bytes != 1 && bytes != 2) {
            return Ok(false);
        }
        let word = Type::scalar(TypeKind::I64);
        let mut halves = [lower.integer(word, 0)?, lower.integer(word, 0)?];
        for i in 0..input.element_count() {
            let value = input.operand(i)?;
            let value = lane.fit(&value)?;
            let mut bits = lower.convert_op(ConvertOp::ZExt, word, &value)?;
            let shift = u64::from(i) * bytes % 8 * 8;
            if shift != 0 {
                let amount = lower.integer(word, shift)?;
                bits = lower.binary(BinaryOp::Shl, word, &bits, &amount, 0)?;
            }
            let half = (u64::from(i) * bytes / 8) as usize;
            halves[half] = lower.binary(BinaryOp::Or, word, &halves[half], &bits, 0)?;
        }
        let packed = Type::scalar(TypeKind::V128);
        let low = lower.vector_instruction(
            VectorOp::Fromi64,
            Some(&halves[0]),
            None,
            None,
            -1,
            packed,
        )?;
        let high = lower.vector_instruction(
            VectorOp::Fromi64,
            Some(&halves[1]),
            None,
            None,
            -1,
            packed,
        )?;
        *result = lower.vector_instruction(
            VectorOp::Punpcklqdq,
            Some(&low),
            Some(&high),
            None,
            -1,
            packed,
        )?;
        Ok(true)
    }
}
