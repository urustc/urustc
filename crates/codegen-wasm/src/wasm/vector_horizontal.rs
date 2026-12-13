//! Translation of dev/src/wasm/vector_horizontal.cpp.
use super::{
    lowir_instruction_h::Instruction,
    lowir_types_h::{Type, TypeKind, VectorOp},
    wasm_mir_h::{Error, Op},
    wasm_selector_h::Selector,
};

impl Selector<'_> {
    pub(super) fn vector_horizontal(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = VectorOp(inst.sub);
        let floats = (VectorOp::Addsubps..=VectorOp::Hsubpd).contains(&op);
        let width;

        let operation = if floats {
            let kind = op.0 - VectorOp::Addsubps.0;
            width = if kind & 1 != 0 { 8 } else { 4 };
            let subtract = kind >= 4;
            if subtract {
                if width == 8 {
                    Op::F64x2Sub
                } else {
                    Op::F32x4Sub
                }
            } else if width == 8 {
                Op::F64x2Add
            } else {
                Op::F32x4Add
            }
        } else {
            let kind = op.0 - VectorOp::Phaddw.0;
            width = if kind % 3 == 1 { 4 } else { 2 };
            let saturated = kind % 3 == 2;
            if kind < 3 {
                if saturated {
                    Op::I16x8AddSatS
                } else if width == 4 {
                    Op::I32x4Add
                } else {
                    Op::I16x8Add
                }
            } else if saturated {
                Op::I16x8SubSatS
            } else if width == 4 {
                Op::I32x4Sub
            } else {
                Op::I16x8Sub
            }
        };
        let mut even = [0; 16];
        let mut odd = [0; 16];
        if op == VectorOp::Addsubps || op == VectorOp::Addsubpd {
            let vector = Type::scalar(TypeKind::V128);
            for which in 0..2 {
                self.value(inst.ops[0], vector)?;
                self.value(inst.ops[1], vector)?;
                self.out_.emit(
                    if which == 0 {
                        if width == 8 {
                            Op::F64x2Sub
                        } else {
                            Op::F32x4Sub
                        }
                    } else if width == 8 {
                        Op::F64x2Add
                    } else {
                        Op::F32x4Add
                    },
                    &[],
                )?;
            }
            for (i, lane) in even.iter_mut().enumerate() {
                *lane = (i + ((i / width) & 1) * 16) as u8;
            }
            self.vector_shuffle_stack(&even)?;
            return Ok(());
        }
        let half = 8 / width;
        for i in 0..16 / width {
            for byte in 0..width {
                let base = (if i >= half { 16 } else { 0 }) + 2 * (i % half) * width + byte;
                even[i * width + byte] = base as u8;
                odd[i * width + byte] = (base + width) as u8;
            }
        }
        self.vector_shuffle(inst.ops[0], inst.ops[1], &even)?;
        self.vector_shuffle(inst.ops[0], inst.ops[1], &odd)?;
        self.out_.emit(operation, &[])?;
        Ok(())
    }
}
