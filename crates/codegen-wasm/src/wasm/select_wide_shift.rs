//! Translation of dev/src/wasm/select_wide_shift.cpp.
use super::{
    lowir_instruction_h::{Instruction, Value},
    lowir_types_h::{BinaryOp, Type, TypeKind},
    wasm_mir_h::{Error, Op, ValueType, block_type},
    wasm_selector_h::Selector,
};

impl Selector<'_> {
    pub(super) fn wide_shift(&mut self, inst: &Instruction) -> Result<(), Error> {
        let operation = BinaryOp(inst.sub);
        let left = operation == BinaryOp::Shl;
        let sign = operation == BinaryOp::Shr;
        let count = self.add_local(ValueType::I64)?;
        self.value(inst.ops[1], Type::scalar(TypeKind::I64))?;
        self.out_.emit(Op::I64Const, &[127])?;
        self.out_.emit(Op::I64And, &[])?;
        self.out_.emit(Op::LocalSet, &[count.into()])?;
        for part in 0..2 {
            self.out_.emit(Op::LocalGet, &[count.into()])?;
            self.out_.emit(Op::I64Const, &[64])?;
            self.out_.emit(Op::I64LtU, &[])?;
            self.out_.emit(Op::If, &[block_type(ValueType::I64)])?;
            self.wide_part(inst.ops[0], part)?;
            self.out_.emit(Op::LocalGet, &[count.into()])?;
            self.out_.emit(
                if left {
                    Op::I64Shl
                } else if sign && part == 1 {
                    Op::I64ShrS
                } else {
                    Op::I64ShrU
                },
                &[],
            )?;
            if (left && part == 1) || (!left && part == 0) {
                self.wide_part(inst.ops[0], 1 - part)?;
                self.out_.emit(Op::I64Const, &[64])?;
                self.out_.emit(Op::LocalGet, &[count.into()])?;
                self.out_.emit(Op::I64Sub, &[])?;
                self.out_
                    .emit(if left { Op::I64ShrU } else { Op::I64Shl }, &[])?;
                self.out_.emit(Op::I64Const, &[0])?;
                self.out_.emit(Op::LocalGet, &[count.into()])?;
                self.out_.emit(Op::I64Eqz, &[])?;
                self.out_.emit(Op::I32Eqz, &[])?;
                self.out_.emit(Op::Select, &[])?;
                self.out_.emit(Op::I64Or, &[])?;
            }
            self.out_.emit(Op::Else, &[])?;
            if (left && part == 1) || (!left && part == 0) {
                self.wide_part(inst.ops[0], 1 - part)?;
                self.out_.emit(Op::LocalGet, &[count.into()])?;
                self.out_.emit(
                    if left {
                        Op::I64Shl
                    } else if sign {
                        Op::I64ShrS
                    } else {
                        Op::I64ShrU
                    },
                    &[],
                )?;
            } else if sign {
                self.wide_part(inst.ops[0], 1)?;
                self.out_.emit(Op::I64Const, &[63])?;
                self.out_.emit(Op::I64ShrS, &[])?;
            } else {
                self.out_.emit(Op::I64Const, &[0])?;
            }
            self.out_.emit(Op::End, &[])?;
        }
        self.store_wide(Value::temp(inst.result))
    }
}
