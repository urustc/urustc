//! Translation of dev/src/wasm/select_builtins.cpp.
use super::{
    lowir_instruction_h::Instruction,
    lowir_program_h::Signature,
    lowir_types_h::{ValueKind, storage_bytes},
    machine_builtin_contract_h::{BuiltinContract, valid_builtin_boundary},
    wasm_mir_h::{Error, Op, ValueType, WasmError, block_type},
    wasm_selector_h::Selector,
};

impl Selector<'_> {
    pub(super) fn builtin_call(
        &mut self,
        inst: &Instruction,
        signature: &Signature,
    ) -> Result<bool, Error> {
        if !inst.ops[0].is(ValueKind::Symbol) {
            return Ok(false);
        }
        let symbol = inst.ops[0].index;
        if self.program_.strlen_function(symbol) {
            if !valid_builtin_boundary(
                signature,
                self.program_.parameter_list(signature),
                inst.extra_count,
                storage_bytes(self.program_.pointer_type()) as u32,
                BuiltinContract::StringLength,
            ) {
                return Err(
                    WasmError::from_literal(b"invalid Wasm strlen builtin boundary")?.into(),
                );
            }
            let begin = self.add_local(self.module_.address_type)?;
            let cursor = self.add_local(self.module_.address_type)?;
            self.value(
                self.body_.operands[inst.extra_first as usize],
                self.program_.pointer_type(),
            )?;
            self.out_.emit(Op::LocalTee, &[begin.into()])?;
            self.out_.emit(Op::LocalSet, &[cursor.into()])?;
            self.out_.emit(Op::Block, &[block_type(ValueType::Void)])?;
            self.out_.emit(Op::Loop, &[block_type(ValueType::Void)])?;
            self.out_.emit(Op::LocalGet, &[cursor.into()])?;
            self.out_.emit(Op::I32Load8U, &[0, 0])?;
            self.out_.emit(Op::I32Eqz, &[])?;
            self.out_.emit(Op::BrIf, &[1])?;
            self.out_.emit(Op::LocalGet, &[cursor.into()])?;
            self.address_constant(1)?;
            self.out_
                .emit(self.module_.address_op(Op::I32Add, Op::I64Add), &[])?;
            self.out_.emit(Op::LocalSet, &[cursor.into()])?;
            self.out_.emit(Op::Br, &[0])?;
            self.out_.emit(Op::End, &[])?;
            self.out_.emit(Op::End, &[])?;
            if !inst.r#type.is_void() {
                self.out_.emit(Op::LocalGet, &[cursor.into()])?;
                self.out_.emit(Op::LocalGet, &[begin.into()])?;
                self.out_
                    .emit(self.module_.address_op(Op::I32Sub, Op::I64Sub), &[])?;
                self.out_
                    .emit(Op::LocalSet, &[self.locals_[inst.result as usize].into()])?;
            }
            return Ok(true);
        }
        if self.program_.trap_function(symbol) {
            if !valid_builtin_boundary(
                signature,
                self.program_.parameter_list(signature),
                inst.extra_count,
                storage_bytes(self.program_.pointer_type()) as u32,
                BuiltinContract::Trap,
            ) {
                return Err(WasmError::from_literal(b"invalid Wasm trap builtin boundary")?.into());
            }
            self.out_.emit(Op::Unreachable, &[])?;
            return Ok(true);
        }
        let copy = self.program_.memcpy_function(symbol) || self.program_.memmove_function(symbol);
        let fill = self.program_.memset_function(symbol);
        if !copy && !fill {
            return Ok(false);
        }
        let parameters = self.program_.parameter_list(signature);
        if !valid_builtin_boundary(
            signature,
            parameters,
            inst.extra_count,
            storage_bytes(self.program_.pointer_type()) as u32,
            if fill {
                BuiltinContract::Fill
            } else {
                BuiltinContract::Copy
            },
        ) {
            return Err(WasmError::from_literal(b"invalid Wasm memory builtin boundary")?.into());
        }
        let at = inst.extra_first as usize;
        let first = signature.first_parameter as usize;
        self.value(self.body_.operands[at], self.program_.pointer_type())?;
        if !inst.r#type.is_void() {
            self.out_
                .emit(Op::LocalTee, &[self.locals_[inst.result as usize].into()])?;
        }
        self.value(
            self.body_.operands[at + 1],
            self.program_.parameters[first + 1].r#type,
        )?;
        self.value(
            self.body_.operands[at + 2],
            self.program_.parameters[first + 2].r#type,
        )?;
        if copy {
            self.out_.emit(Op::MemoryCopy, &[0, 0])?;
        } else {
            self.out_.emit(Op::MemoryFill, &[0])?;
        }
        Ok(true)
    }
}
