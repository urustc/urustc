//! Translation of dev/src/wasm/exception_payload.cpp.
use super::{
    lowir_instruction_h::{Instruction, kNoId},
    lowir_types_h::{ExceptionAbi, Type, TypeKind},
    wasm_mir_h::{Error, Op, RelocationKind, ValueType, WasmError, value_type},
    wasm_selector_h::Selector,
};

impl Selector<'_> {
    pub(super) fn exception_throw(&mut self, inst: &Instruction) -> Result<(), Error> {
        if self.module_.exception_abi != ExceptionAbi::Opaque {
            return Err(WasmError::from_literal(
                b"opaque throw requires the opaque exception ABI",
            )?
            .into());
        }
        if inst.r#type.kind() == TypeKind::I128 {
            self.wide_part(inst.ops[0], 0)?;
            self.wide_part(inst.ops[0], 1)?;
        } else {
            self.value(inst.ops[0], inst.r#type)?;
            let ty = value_type(inst.r#type)?;
            match ty {
                ValueType::F32 => self.out_.emit(Op::I32ReinterpretF32, &[])?,
                ValueType::F64 => self.out_.emit(Op::I64ReinterpretF64, &[])?,
                ValueType::I32 | ValueType::I64 => {}
                _ => {
                    return Err(WasmError::from_literal(
                        b"opaque exception requires a scalar or pointer payload",
                    )?
                    .into());
                }
            }
            if matches!(ty, ValueType::I32 | ValueType::F32) {
                self.out_.emit(Op::I64ExtendI32U, &[])?;
            }
            self.out_.emit(Op::I64Const, &[0])?;
        }
        self.restore_stack()?;
        self.out_.emit(Op::Throw, &[0])?;
        self.out_.relocate(
            RelocationKind::TagIndex,
            self.module_.exception_tag_symbol,
            0,
            0,
        )?;
        Ok(())
    }

    pub(super) fn exception_value(&mut self, ty: Type) -> Result<(), Error> {
        if ty.kind() == TypeKind::I128 {
            if self.exception_high_ == kNoId {
                return Err(
                    WasmError::from_literal(b"C++ exception carries an unwind pointer")?.into(),
                );
            }
            self.out_
                .emit(Op::LocalGet, &[self.exception_pointer_.into()])?;
            self.out_
                .emit(Op::LocalGet, &[self.exception_high_.into()])?;
            return Ok(());
        }
        let to = value_type(ty)?;
        if matches!(to, ValueType::V128 | ValueType::Void) {
            return Err(WasmError::from_literal(
                b"exception read requires a scalar or pointer type",
            )?
            .into());
        }
        self.out_
            .emit(Op::LocalGet, &[self.exception_pointer_.into()])?;
        let cxx = self.module_.exception_abi == ExceptionAbi::Cxx;
        if cxx && matches!(to, ValueType::I64 | ValueType::F64) {
            self.out_.emit(Op::I64ExtendI32U, &[])?;
        }
        if !cxx && matches!(to, ValueType::I32 | ValueType::F32) {
            self.out_.emit(Op::I32WrapI64, &[])?;
        }
        if to == ValueType::F32 {
            self.out_.emit(Op::F32ReinterpretI32, &[])?;
        } else if to == ValueType::F64 {
            self.out_.emit(Op::F64ReinterpretI64, &[])?;
        }
        self.normalize(ty)
    }
}
