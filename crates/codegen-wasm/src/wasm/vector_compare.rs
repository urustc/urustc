//! Translation of dev/src/wasm/vector_compare.cpp.
use super::{
    lowir_instruction_h::{Instruction, Literal},
    lowir_types_h::{Type, TypeKind, VectorOp, VectorShape, shape_of},
    wasm_mir_h::{Error, Op},
    wasm_selector_h::Selector,
};

impl Selector<'_> {
    pub(super) fn vector_compare(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = VectorOp(inst.sub);
        let doubles = op == VectorOp::Cmppd || op == VectorOp::Cmpsd;
        let scalar = op == VectorOp::Cmpss || op == VectorOp::Cmpsd;
        let predicate = self.vector_immediate(inst)? & 7;
        let vector = Type::scalar(TypeKind::V128);
        if predicate == 3 || predicate == 7 {
            for i in 0..2 {
                self.value(inst.ops[i], vector)?;
                self.value(inst.ops[i], vector)?;
                self.out_
                    .emit(if doubles { Op::F64x2Eq } else { Op::F32x4Eq }, &[])?;
            }
            self.out_.emit(Op::V128And, &[])?;
            if predicate == 3 {
                self.out_.emit(Op::V128Not, &[])?;
            }
        } else {
            let kind = if predicate >= 5 {
                predicate - 4
            } else {
                predicate
            } as usize;
            let narrow = [Op::F32x4Eq, Op::F32x4Lt, Op::F32x4Le, Op::Nop, Op::F32x4Ne];
            let wide = [Op::F64x2Eq, Op::F64x2Lt, Op::F64x2Le, Op::Nop, Op::F64x2Ne];
            self.value(inst.ops[0], vector)?;
            self.value(inst.ops[1], vector)?;
            self.out_
                .emit(if doubles { wide[kind] } else { narrow[kind] }, &[])?;
            if predicate >= 5 {
                self.out_.emit(Op::V128Not, &[])?;
            }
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

    pub(super) fn vector_blend_test(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = VectorOp(inst.sub);
        let vector = Type::scalar(TypeKind::V128);
        if shape_of(op) == VectorShape::Blend {
            self.value(inst.ops[1], vector)?;
            self.value(inst.ops[0], vector)?;
            self.value(inst.ops[2], vector)?;
            self.vector_constant(Literal { low: 0, high: 0 })?;
            self.out_.emit(
                if op == VectorOp::Blendvps {
                    Op::I32x4LtS
                } else if op == VectorOp::Blendvpd {
                    Op::I64x2LtS
                } else {
                    Op::I8x16LtS
                },
                &[],
            )?;
            self.out_.emit(Op::V128Bitselect, &[])?;
            return Ok(());
        }
        if op == VectorOp::Ptestz || op == VectorOp::Ptestnzc {
            self.value(inst.ops[0], vector)?;
            self.value(inst.ops[1], vector)?;
            self.out_.emit(Op::V128And, &[])?;
            self.out_.emit(Op::V128AnyTrue, &[])?;
        }
        if op == VectorOp::Ptestc || op == VectorOp::Ptestnzc {
            self.value(inst.ops[1], vector)?;
            self.value(inst.ops[0], vector)?;
            self.out_.emit(Op::V128Andnot, &[])?;
            self.out_.emit(Op::V128AnyTrue, &[])?;
        }
        self.out_.emit(
            if op == VectorOp::Ptestnzc {
                Op::I32And
            } else {
                Op::I32Eqz
            },
            &[],
        )?;
        Ok(())
    }
}
