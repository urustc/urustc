//! Translation of dev/src/wasm/vector_shift.cpp.
use super::{
    lowir_instruction_h::{Instruction, Literal},
    lowir_types_h::{Type, TypeKind, VectorOp, VectorShape, shape_of},
    wasm_mir_h::{Error, Op, ValueType, block_type},
    wasm_selector_h::Selector,
};

impl Selector<'_> {
    pub(super) fn vector_shift(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = VectorOp(inst.sub);
        let immediate = shape_of(op) == VectorShape::UnaryImmediate;
        let kind = (op.0
            - if immediate {
                VectorOp::Psllwi.0
            } else {
                VectorOp::Psllw.0
            }) as usize;
        let width = 16u32 << (kind % 3);
        let arithmetic = kind >= 6;
        let operations = [
            Op::I16x8Shl,
            Op::I32x4Shl,
            Op::I64x2Shl,
            Op::I16x8ShrU,
            Op::I32x4ShrU,
            Op::I64x2ShrU,
            Op::I16x8ShrS,
            Op::I32x4ShrS,
        ];
        let shift = |this: &mut Self, amount: u32| -> Result<(), Error> {
            if amount >= width && !arithmetic {
                this.vector_constant(Literal { low: 0, high: 0 })?;
            } else {
                this.value(inst.ops[0], Type::scalar(TypeKind::V128))?;
                this.out_.emit(
                    Op::I32Const,
                    &[if amount >= width { width - 1 } else { amount }.into()],
                )?;
                this.out_.emit(operations[kind], &[])?;
            }
            Ok(())
        };
        if immediate {
            return shift(self, self.vector_immediate(inst)?);
        }
        let count = self.add_local(ValueType::I64)?;
        self.value(inst.ops[1], Type::scalar(TypeKind::V128))?;
        self.out_.emit(Op::I64x2ExtractLane, &[0])?;
        self.out_.emit(Op::LocalTee, &[count.into()])?;
        self.out_.emit(Op::I64Const, &[width.into()])?;
        self.out_.emit(Op::I64LtU, &[])?;
        self.out_.emit(Op::If, &[block_type(ValueType::V128)])?;
        self.nesting_ += 1;
        self.value(inst.ops[0], Type::scalar(TypeKind::V128))?;
        self.out_.emit(Op::LocalGet, &[count.into()])?;
        self.out_.emit(Op::I32WrapI64, &[])?;
        self.out_.emit(operations[kind], &[])?;
        self.out_.emit(Op::Else, &[])?;
        shift(self, width)?;
        self.out_.emit(Op::End, &[])?;
        self.nesting_ -= 1;
        Ok(())
    }
}
