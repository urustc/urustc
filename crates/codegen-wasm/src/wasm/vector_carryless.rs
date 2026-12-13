//! Translation of dev/src/wasm/vector_carryless.cpp.
use super::{
    lowir_instruction_h::{Instruction, Literal},
    lowir_types_h::{Type, TypeKind},
    wasm_mir_h::{Error, Op, ValueType, block_type},
    wasm_selector_h::Selector,
};

impl Selector<'_> {
    pub(super) fn vector_carryless(&mut self, inst: &Instruction) -> Result<(), Error> {
        let control = self.vector_immediate(inst)?;
        let a = self.add_local(ValueType::I64)?;
        let b = self.add_local(ValueType::I64)?;
        let low = self.add_local(ValueType::I64)?;
        let high = self.add_local(ValueType::I64)?;
        let shift = self.add_local(ValueType::I64)?;
        for i in 0..2 {
            self.value(inst.ops[i], Type::scalar(TypeKind::V128))?;
            self.out_
                .emit(Op::I64x2ExtractLane, &[((control >> (4 * i)) & 1).into()])?;
            self.out_
                .emit(Op::LocalSet, &[if i == 0 { a } else { b }.into()])?;
        }
        self.out_.emit(Op::I64Const, &[0])?;
        self.out_.emit(Op::LocalSet, &[low.into()])?;
        self.out_.emit(Op::I64Const, &[0])?;
        self.out_.emit(Op::LocalSet, &[high.into()])?;
        self.out_.emit(Op::Block, &[block_type(ValueType::Void)])?;
        self.out_.emit(Op::Loop, &[block_type(ValueType::Void)])?;
        self.nesting_ += 2;
        self.out_.emit(Op::LocalGet, &[b.into()])?;
        self.out_.emit(Op::I64Eqz, &[])?;
        self.out_.emit(Op::BrIf, &[1])?;
        self.out_.emit(Op::LocalGet, &[b.into()])?;
        self.out_.emit(Op::I64Ctz, &[])?;
        self.out_.emit(Op::LocalTee, &[shift.into()])?;
        self.out_.emit(Op::I64Eqz, &[])?;
        self.out_.emit(Op::I32Eqz, &[])?;
        self.out_.emit(Op::If, &[block_type(ValueType::Void)])?;
        self.nesting_ += 1;
        self.out_.emit(Op::LocalGet, &[high.into()])?;
        self.out_.emit(Op::LocalGet, &[a.into()])?;
        self.out_.emit(Op::I64Const, &[64])?;
        self.out_.emit(Op::LocalGet, &[shift.into()])?;
        self.out_.emit(Op::I64Sub, &[])?;
        self.out_.emit(Op::I64ShrU, &[])?;
        self.out_.emit(Op::I64Xor, &[])?;
        self.out_.emit(Op::LocalSet, &[high.into()])?;
        self.out_.emit(Op::End, &[])?;
        self.nesting_ -= 1;
        self.out_.emit(Op::LocalGet, &[low.into()])?;
        self.out_.emit(Op::LocalGet, &[a.into()])?;
        self.out_.emit(Op::LocalGet, &[shift.into()])?;
        self.out_.emit(Op::I64Shl, &[])?;
        self.out_.emit(Op::I64Xor, &[])?;
        self.out_.emit(Op::LocalSet, &[low.into()])?;
        self.out_.emit(Op::LocalGet, &[b.into()])?;
        self.out_.emit(Op::LocalGet, &[b.into()])?;
        self.out_.emit(Op::I64Const, &[1])?;
        self.out_.emit(Op::I64Sub, &[])?;
        self.out_.emit(Op::I64And, &[])?;
        self.out_.emit(Op::LocalSet, &[b.into()])?;
        self.out_.emit(Op::Br, &[0])?;
        self.out_.emit(Op::End, &[])?;
        self.out_.emit(Op::End, &[])?;
        self.nesting_ -= 2;
        self.vector_constant(Literal { low: 0, high: 0 })?;
        self.out_.emit(Op::LocalGet, &[low.into()])?;
        self.out_.emit(Op::I64x2ReplaceLane, &[0])?;
        self.out_.emit(Op::LocalGet, &[high.into()])?;
        self.out_.emit(Op::I64x2ReplaceLane, &[1])?;
        Ok(())
    }
}
