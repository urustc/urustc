//! Translation of dev/src/wasm/vector_float.cpp.
use super::{
    lowir_instruction_h::{Instruction, Literal},
    lowir_types_h::{Type, TypeKind, VectorOp, spelling_VectorOp},
    wasm_mir_h::{Error, Op, WasmError},
    wasm_selector_h::Selector,
};
use crate::compat::byte_string::ByteString;

impl Selector<'_> {
    pub(super) fn vector_float(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = VectorOp(inst.sub);
        let vector = Type::scalar(TypeKind::V128);
        let doubles;
        let scalar;
        if op <= VectorOp::Maxsd {
            let code = op.0 as usize;
            let group = code / 4;
            doubles = (code & 1) != 0;
            scalar = (code & 2) != 0;
            if group < 4 {
                let narrow = [Op::F32x4Add, Op::F32x4Sub, Op::F32x4Mul, Op::F32x4Div];
                let wide = [Op::F64x2Add, Op::F64x2Sub, Op::F64x2Mul, Op::F64x2Div];
                self.value(inst.ops[0], vector)?;
                self.value(inst.ops[1], vector)?;
                self.out_
                    .emit(if doubles { wide[group] } else { narrow[group] }, &[])?;
            } else {
                // SSE keeps the second operand for NaNs and equal zeros.
                self.value(inst.ops[0], vector)?;
                self.value(inst.ops[1], vector)?;
                self.value(inst.ops[0], vector)?;
                self.value(inst.ops[1], vector)?;
                self.out_.emit(
                    if group == 4 {
                        if doubles { Op::F64x2Lt } else { Op::F32x4Lt }
                    } else if doubles {
                        Op::F64x2Gt
                    } else {
                        Op::F32x4Gt
                    },
                    &[],
                )?;
                self.out_.emit(Op::V128Bitselect, &[])?;
            }
        } else if op == VectorOp::Sqrtss
            || op == VectorOp::Sqrtsd
            || op == VectorOp::Cvtss2sd
            || op == VectorOp::Cvtsd2ss
        {
            scalar = true;
            doubles = op == VectorOp::Sqrtsd || op == VectorOp::Cvtss2sd;
            self.value(inst.ops[1], vector)?;
            self.out_.emit(
                match op {
                    VectorOp::Cvtss2sd => Op::F64x2PromoteLowF32x4,
                    VectorOp::Cvtsd2ss => Op::F32x4DemoteF64x2Zero,
                    _ if doubles => Op::F64x2Sqrt,
                    _ => Op::F32x4Sqrt,
                },
                &[],
            )?;
        } else {
            let mut message = ByteString::from_bytes(spelling_VectorOp(op).to_bytes())?;
            message.insert_prefix(b"Wasm floating vector operation requires legalization: ")?;
            return Err(WasmError::new(&message)?.into());
        }
        if scalar {
            self.value(inst.ops[0], vector)?;
            self.vector_constant(Literal {
                low: if doubles { u64::MAX } else { 0xffffffff },
                high: 0,
            })?;
            self.out_.emit(Op::V128Bitselect, &[])?;
        }
        Ok(())
    }
}
