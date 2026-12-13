//! Translation of dev/src/wasm/vector_reductions.cpp.
use super::{
    lowir_instruction_h::{Instruction, Literal},
    lowir_types_h::{Type, TypeKind, VectorOp},
    wasm_mir_h::{Error, Op, ValueType},
    wasm_selector_h::Selector,
};
use crate::compat::BadAlloc;

impl Selector<'_> {
    pub(super) fn vector_minpos(&mut self, inst: &Instruction) -> Result<(), Error> {
        let minimum = self.add_local(ValueType::V128)?;
        self.value(inst.ops[0], Type::scalar(TypeKind::V128))?;
        self.out_.emit(Op::LocalSet, &[minimum.into()])?;
        let mut distance = 4;
        while distance != 0 {
            let mut lanes = [0; 16];
            for i in 0..8 {
                for byte in 0..2 {
                    lanes[2 * i + byte] = (2 * (i ^ distance) + byte) as u8;
                }
            }
            self.out_.emit(Op::LocalGet, &[minimum.into()])?;
            self.out_.emit(Op::LocalGet, &[minimum.into()])?;
            self.out_.emit(Op::LocalGet, &[minimum.into()])?;
            self.vector_shuffle_stack(&lanes)?;
            self.out_.emit(Op::I16x8MinU, &[])?;
            self.out_.emit(Op::LocalSet, &[minimum.into()])?;
            distance /= 2;
        }
        self.vector_constant(Literal { low: 0, high: 0 })?;
        self.out_.emit(Op::LocalGet, &[minimum.into()])?;
        self.out_.emit(Op::I16x8ExtractLaneU, &[0])?;
        self.value(inst.ops[0], Type::scalar(TypeKind::V128))?;
        self.out_.emit(Op::LocalGet, &[minimum.into()])?;
        self.out_.emit(Op::I16x8Eq, &[])?;
        self.out_.emit(Op::I16x8Bitmask, &[])?;
        self.out_.emit(Op::I32Ctz, &[])?;
        self.out_.emit(Op::I32Const, &[16])?;
        self.out_.emit(Op::I32Shl, &[])?;
        self.out_.emit(Op::I32Or, &[])?;
        self.out_.emit(Op::I32x4ReplaceLane, &[0])?;
        Ok(())
    }

    pub(super) fn vector_dot(&mut self, inst: &Instruction) -> Result<(), Error> {
        let doubles = VectorOp(inst.sub) == VectorOp::Dppd;
        let width = if doubles { 8 } else { 4 };
        let control = self.vector_immediate(inst)?;
        if control & (if doubles { 3 } else { 15 }) == 0 {
            self.vector_constant(Literal { low: 0, high: 0 })?;
            return Ok(());
        }
        let mask = |this: &mut Self, bits: u32| -> Result<(), BadAlloc> {
            let mut value = Literal { low: 0, high: 0 };
            for i in 0..16 {
                if bits & (1 << (i / width)) != 0 {
                    let word = if i < 8 {
                        &mut value.low
                    } else {
                        &mut value.high
                    };
                    *word |= 255u64 << (8 * (i & 7));
                }
            }
            this.vector_constant(value)
        };
        self.value(inst.ops[0], Type::scalar(TypeKind::V128))?;
        self.value(inst.ops[1], Type::scalar(TypeKind::V128))?;
        self.out_
            .emit(if doubles { Op::F64x2Mul } else { Op::F32x4Mul }, &[])?;
        mask(self, control >> 4)?;
        self.out_.emit(Op::V128And, &[])?;
        let products = self.add_local(ValueType::V128)?;
        self.out_.emit(Op::LocalSet, &[products.into()])?;
        let count = 16 / width;
        for i in 0..count {
            self.out_.emit(Op::LocalGet, &[products.into()])?;
            self.out_.emit(
                if doubles {
                    Op::F64x2ExtractLane
                } else {
                    Op::F32x4ExtractLane
                },
                &[i],
            )?;
            if i == 1 || i == 3 {
                self.out_
                    .emit(if doubles { Op::F64Add } else { Op::F32Add }, &[])?;
            }
        }
        if !doubles {
            self.out_.emit(Op::F32Add, &[])?;
        }
        self.out_.emit(
            if doubles {
                Op::F64x2Splat
            } else {
                Op::F32x4Splat
            },
            &[],
        )?;
        mask(self, control & 15)?;
        self.out_.emit(Op::V128And, &[])?;
        Ok(())
    }
}
