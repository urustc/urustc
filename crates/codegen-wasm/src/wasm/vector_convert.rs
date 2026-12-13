//! Translation of dev/src/wasm/vector_convert.cpp.
use super::{
    lowir_instruction_h::{Instruction, Literal},
    lowir_types_h::{Type, TypeKind, VectorOp},
    wasm_mir_h::{Error, Op, ValueType},
    wasm_selector_h::Selector,
};

impl Selector<'_> {
    pub(super) fn vector_convert(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = VectorOp(inst.sub);
        let vector = Type::scalar(TypeKind::V128);
        if (VectorOp::Pmovsxbw..=VectorOp::Pmovzxdq).contains(&op) {
            let kind = (op.0 - VectorOp::Pmovsxbw.0) as usize;
            let sign = kind < 6;
            let from = [0, 0, 0, 1, 1, 2];
            let to = [1, 2, 3, 2, 3, 3];
            let signed_ops = [
                Op::I16x8ExtendLowI8x16S,
                Op::I32x4ExtendLowI16x8S,
                Op::I64x2ExtendLowI32x4S,
            ];
            let unsigned_ops = [
                Op::I16x8ExtendLowI8x16U,
                Op::I32x4ExtendLowI16x8U,
                Op::I64x2ExtendLowI32x4U,
            ];
            self.value(inst.ops[0], vector)?;
            for width in from[kind % 6]..to[kind % 6] {
                self.out_.emit(
                    if sign {
                        signed_ops[width]
                    } else {
                        unsigned_ops[width]
                    },
                    &[],
                )?;
            }
            return Ok(());
        }
        if (VectorOp::Roundps..=VectorOp::Roundsd).contains(&op) {
            let doubles = op == VectorOp::Roundpd || op == VectorOp::Roundsd;
            let scalar = op == VectorOp::Roundss || op == VectorOp::Roundsd;
            let control = self.vector_immediate(inst)?;
            let direction = if control & 4 != 0 { 0 } else { control & 3 } as usize;
            let narrow = [
                Op::F32x4Nearest,
                Op::F32x4Floor,
                Op::F32x4Ceil,
                Op::F32x4Trunc,
            ];
            let wide = [
                Op::F64x2Nearest,
                Op::F64x2Floor,
                Op::F64x2Ceil,
                Op::F64x2Trunc,
            ];
            self.value(inst.ops[usize::from(scalar)], vector)?;
            self.out_.emit(
                if doubles {
                    wide[direction]
                } else {
                    narrow[direction]
                },
                &[],
            )?;
            if scalar {
                self.value(inst.ops[0], vector)?;
                self.vector_constant(Literal {
                    low: if doubles { u64::MAX } else { 0xffffffff },
                    high: 0,
                })?;
                self.out_.emit(Op::V128Bitselect, &[])?;
            }
            return Ok(());
        }
        let doubles = op == VectorOp::Cvtpd2dq || op == VectorOp::Cvttpd2dq;
        let rounded = op == VectorOp::Cvtps2dq || op == VectorOp::Cvtpd2dq;
        let input = self.add_local(ValueType::V128)?;
        self.value(inst.ops[0], vector)?;
        if rounded {
            self.out_.emit(
                if doubles {
                    Op::F64x2Nearest
                } else {
                    Op::F32x4Nearest
                },
                &[],
            )?;
        }
        self.out_.emit(Op::LocalSet, &[input.into()])?;
        self.out_.emit(Op::LocalGet, &[input.into()])?;
        self.out_.emit(
            if doubles {
                Op::I32x4TruncSatF64x2SZero
            } else {
                Op::I32x4TruncSatF32x4S
            },
            &[],
        )?;
        let indefinite = 0x8000000080000000;
        self.vector_constant(Literal {
            low: indefinite,
            high: if doubles { 0 } else { indefinite },
        })?;
        for upper in 0..2 {
            self.out_.emit(Op::LocalGet, &[input.into()])?;
            let bound = if doubles {
                if upper != 0 {
                    0x41e0000000000000
                } else {
                    0xc1e0000000000000
                }
            } else if upper != 0 {
                0x4f0000004f000000
            } else {
                0xcf000000cf000000
            };
            self.vector_constant(Literal {
                low: bound,
                high: bound,
            })?;
            self.out_.emit(
                if upper != 0 {
                    if doubles { Op::F64x2Lt } else { Op::F32x4Lt }
                } else if doubles {
                    Op::F64x2Ge
                } else {
                    Op::F32x4Ge
                },
                &[],
            )?;
        }
        self.out_.emit(Op::V128And, &[])?;
        if doubles {
            self.vector_constant(Literal { low: 0, high: 0 })?;
            self.out_.emit(
                Op::I8x16Shuffle,
                &[0, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 20, 21, 22, 23],
            )?;
        }
        self.out_.emit(Op::V128Bitselect, &[])?;
        Ok(())
    }
}
