//! Translation of dev/src/wasm/vector_reciprocal.cpp.
use super::{
    lowir_instruction_h::{Instruction, Literal},
    lowir_types_h::{Type, TypeKind, VectorOp},
    wasm_mir_h::{Error, Op, ValueType},
    wasm_selector_h::Selector,
};

impl Selector<'_> {
    pub(super) fn vector_reciprocal(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = VectorOp(inst.sub);
        let scalar = op == VectorOp::Rcpss || op == VectorOp::Rsqrtss;
        let root = op == VectorOp::Rsqrtss || op == VectorOp::Rsqrtps;
        let original = self.add_local(ValueType::V128)?;
        let input = self.add_local(ValueType::V128)?;
        let result = self.add_local(ValueType::V128)?;
        let sign = Literal {
            low: 0x8000000080000000,
            high: 0x8000000080000000,
        };
        let exponent = Literal {
            low: 0x7f8000007f800000,
            high: 0x7f8000007f800000,
        };
        self.value(inst.ops[usize::from(scalar)], Type::scalar(TypeKind::V128))?;
        self.out_.emit(Op::LocalSet, &[original.into()])?;
        // The approximate SSE operations treat subnormal inputs as signed zero.
        self.out_.emit(Op::LocalGet, &[original.into()])?;
        self.vector_constant(sign)?;
        self.out_.emit(Op::V128And, &[])?;
        self.out_.emit(Op::LocalGet, &[original.into()])?;
        self.out_.emit(Op::LocalGet, &[original.into()])?;
        self.vector_constant(exponent)?;
        self.out_.emit(Op::V128And, &[])?;
        self.vector_constant(Literal { low: 0, high: 0 })?;
        self.out_.emit(Op::I32x4Eq, &[])?;
        self.out_.emit(Op::V128Bitselect, &[])?;
        self.out_.emit(Op::LocalSet, &[input.into()])?;
        self.vector_constant(Literal {
            low: 0x3f8000003f800000,
            high: 0x3f8000003f800000,
        })?;
        self.out_.emit(Op::LocalGet, &[input.into()])?;
        if root {
            self.out_.emit(Op::F32x4Sqrt, &[])?;
        }
        self.out_.emit(Op::F32x4Div, &[])?;
        self.out_.emit(Op::LocalSet, &[result.into()])?;
        // Exact division is within the approximation bound. Flush tiny outputs.
        self.out_.emit(Op::LocalGet, &[result.into()])?;
        self.vector_constant(sign)?;
        self.out_.emit(Op::V128And, &[])?;
        self.out_.emit(Op::LocalGet, &[result.into()])?;
        self.out_.emit(Op::LocalGet, &[result.into()])?;
        self.vector_constant(exponent)?;
        self.out_.emit(Op::V128And, &[])?;
        self.vector_constant(Literal { low: 0, high: 0 })?;
        self.out_.emit(Op::I32x4Eq, &[])?;
        self.out_.emit(Op::V128Bitselect, &[])?;
        self.out_.emit(Op::LocalSet, &[result.into()])?;
        if root {
            self.vector_constant(Literal {
                low: 0xffc00000ffc00000,
                high: 0xffc00000ffc00000,
            })?;
            self.out_.emit(Op::LocalGet, &[result.into()])?;
            self.out_.emit(Op::LocalGet, &[input.into()])?;
            self.vector_constant(Literal { low: 0, high: 0 })?;
            self.out_.emit(Op::F32x4Lt, &[])?;
            self.out_.emit(Op::V128Bitselect, &[])?;
            self.out_.emit(Op::LocalSet, &[result.into()])?;
        }
        self.out_.emit(Op::LocalGet, &[original.into()])?;
        self.vector_constant(Literal {
            low: 0x0040000000400000,
            high: 0x0040000000400000,
        })?;
        self.out_.emit(Op::V128Or, &[])?;
        self.out_.emit(Op::LocalGet, &[result.into()])?;
        self.out_.emit(Op::LocalGet, &[original.into()])?;
        self.out_.emit(Op::LocalGet, &[original.into()])?;
        self.out_.emit(Op::F32x4Ne, &[])?;
        self.out_.emit(Op::V128Bitselect, &[])?;
        if scalar {
            self.value(inst.ops[0], Type::scalar(TypeKind::V128))?;
            self.vector_constant(Literal {
                low: 0xffffffff,
                high: 0,
            })?;
            self.out_.emit(Op::V128Bitselect, &[])?;
        }
        Ok(())
    }
}
