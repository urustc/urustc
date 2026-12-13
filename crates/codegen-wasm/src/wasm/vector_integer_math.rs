//! Translation of dev/src/wasm/vector_integer_math.cpp.
use super::{
    lowir_instruction_h::{Instruction, Literal},
    lowir_types_h::{Type, TypeKind, VectorOp},
    wasm_mir_h::{Error, Op, ValueType},
    wasm_selector_h::Selector,
};

impl Selector<'_> {
    pub(super) fn vector_integer_math(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = VectorOp(inst.sub);
        let vector = Type::scalar(TypeKind::V128);
        if op == VectorOp::Pmulhw || op == VectorOp::Pmulhuw {
            let sign = op == VectorOp::Pmulhw;
            for high in 0..2 {
                self.value(inst.ops[0], vector)?;
                self.value(inst.ops[1], vector)?;
                self.out_.emit(
                    if high != 0 {
                        if sign {
                            Op::I32x4ExtmulHighI16x8S
                        } else {
                            Op::I32x4ExtmulHighI16x8U
                        }
                    } else if sign {
                        Op::I32x4ExtmulLowI16x8S
                    } else {
                        Op::I32x4ExtmulLowI16x8U
                    },
                    &[],
                )?;
                self.out_.emit(Op::I32Const, &[16])?;
                self.out_
                    .emit(if sign { Op::I32x4ShrS } else { Op::I32x4ShrU }, &[])?;
            }
            self.out_.emit(
                if sign {
                    Op::I16x8NarrowI32x4S
                } else {
                    Op::I16x8NarrowI32x4U
                },
                &[],
            )?;
        } else if op == VectorOp::Pmulhrsw {
            self.value(inst.ops[0], vector)?;
            self.value(inst.ops[1], vector)?;
            self.out_.emit(Op::I16x8Q15mulrSatS, &[])?;
            // SSE's sole overflow wraps, while Wasm's q15 operation saturates.
            for i in 0..2 {
                self.value(inst.ops[i], vector)?;
                self.vector_constant(Literal {
                    low: 0x8000800080008000,
                    high: 0x8000800080008000,
                })?;
                self.out_.emit(Op::I16x8Eq, &[])?;
            }
            self.out_.emit(Op::V128And, &[])?;
            self.out_.emit(Op::V128Xor, &[])?;
        } else if op == VectorOp::Pmuludq || op == VectorOp::Pmuldq {
            let even = [0, 1, 2, 3, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7];
            for i in 0..2 {
                self.vector_shuffle(inst.ops[i], inst.ops[i], &even)?;
            }
            self.out_.emit(
                if op == VectorOp::Pmuldq {
                    Op::I64x2ExtmulLowI32x4S
                } else {
                    Op::I64x2ExtmulLowI32x4U
                },
                &[],
            )?;
        } else if op == VectorOp::Pmaddubsw {
            for high in 0..2 {
                self.value(inst.ops[0], vector)?;
                self.out_.emit(
                    if high != 0 {
                        Op::I16x8ExtendHighI8x16U
                    } else {
                        Op::I16x8ExtendLowI8x16U
                    },
                    &[],
                )?;
                self.value(inst.ops[1], vector)?;
                self.out_.emit(
                    if high != 0 {
                        Op::I16x8ExtendHighI8x16S
                    } else {
                        Op::I16x8ExtendLowI8x16S
                    },
                    &[],
                )?;
                self.out_.emit(Op::I16x8Mul, &[])?;
                self.out_.emit(Op::I32x4ExtaddPairwiseI16x8S, &[])?;
            }
            self.out_.emit(Op::I16x8NarrowI32x4S, &[])?;
        } else if op == VectorOp::Psadbw {
            for swap in 0..2 {
                self.value(inst.ops[swap], vector)?;
                self.value(inst.ops[1 - swap], vector)?;
                self.out_.emit(Op::I8x16SubSatU, &[])?;
            }
            self.out_.emit(Op::V128Or, &[])?;
            self.out_.emit(Op::I16x8ExtaddPairwiseI8x16U, &[])?;
            self.out_.emit(Op::I32x4ExtaddPairwiseI16x8U, &[])?;
            let sums = self.add_local(ValueType::V128)?;
            self.out_.emit(Op::LocalSet, &[sums.into()])?;
            let even = [0, 1, 2, 3, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7];
            let odd = [4, 5, 6, 7, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7];
            for i in 0..2 {
                self.out_.emit(Op::LocalGet, &[sums.into()])?;
                self.out_.emit(Op::LocalGet, &[sums.into()])?;
                self.vector_shuffle_stack(if i == 0 { &even } else { &odd })?;
                self.out_.emit(Op::I64x2ExtendLowI32x4U, &[])?;
            }
            self.out_.emit(Op::I64x2Add, &[])?;
        } else {
            let width = (op.0 - VectorOp::Psignb.0) as usize;
            let shifts = [Op::I8x16ShrS, Op::I16x8ShrS, Op::I32x4ShrS];
            let subs = [Op::I8x16Sub, Op::I16x8Sub, Op::I32x4Sub];
            let equals = [Op::I8x16Eq, Op::I16x8Eq, Op::I32x4Eq];
            let mask = self.add_local(ValueType::V128)?;
            self.value(inst.ops[1], vector)?;
            self.out_
                .emit(Op::I32Const, &[((8u32 << width) - 1).into()])?;
            self.out_.emit(shifts[width], &[])?;
            self.out_.emit(Op::LocalSet, &[mask.into()])?;
            self.value(inst.ops[0], vector)?;
            self.out_.emit(Op::LocalGet, &[mask.into()])?;
            self.out_.emit(Op::V128Xor, &[])?;
            self.out_.emit(Op::LocalGet, &[mask.into()])?;
            self.out_.emit(subs[width], &[])?;
            self.value(inst.ops[1], vector)?;
            self.vector_constant(Literal { low: 0, high: 0 })?;
            self.out_.emit(equals[width], &[])?;
            self.out_.emit(Op::V128Andnot, &[])?;
        }
        Ok(())
    }
}
