//! Translation of dev/src/wasm/select_calls.cpp.
use super::{
    ir_symbol_model_h::{CAM_FIXED, CAM_VARIADIC, CRM_NORETURN},
    lowir_instruction_h::{Instruction, Value, kNoId, kTailCall},
    lowir_program_h::Signature,
    lowir_types_h::{TypeKind, ValueKind, storage_bytes},
    wasm_abi_h::{Passing, memory_value},
    wasm_mir_h::{Error, Op, RelocationKind, WasmError},
    wasm_selector_h::{Place, Selector},
};
use crate::compat::byte_string::ByteString;
use std::ffi::CStr;

impl Selector<'_> {
    pub(super) fn call(
        &mut self,
        inst: &Instruction,
        protected_by_group: bool,
    ) -> Result<(), Error> {
        let signature = self.program_.call_signature(inst);
        let Some(signature) = signature.filter(|signature| {
            if signature.boundary.arity == CAM_FIXED {
                signature.parameter_count == inst.extra_count
            } else {
                signature.parameter_count <= inst.extra_count
            }
        }) else {
            return Err(
                WasmError::from_literal(b"Wasm call requires a matching typed boundary")?.into(),
            );
        };
        if self.nonlocal_call(inst)? || self.builtin_call(inst, signature)? {
            return Ok(());
        }
        let site = self
            .exceptions_
            .filter(|plan| plan.active)
            .map_or(0, |plan| {
                plan.layout.analysis.eh_sites_[self.current_inst_ as usize]
            });
        if site != 0 && !protected_by_group {
            self.exception_call(inst, Some(signature), site - 1)
        } else {
            self.call_body(inst, signature)
        }
    }

    pub(super) fn call_body(
        &mut self,
        inst: &Instruction,
        signature: &Signature,
    ) -> Result<(), Error> {
        // The C++ subtracts the array base: signature is one of its elements.
        let signature_id = self
            .program_
            .signatures
            .element_offset(signature)
            .expect("call signature of this program");
        let boundary = &self.module_.boundaries[signature_id];
        let first = signature.first_parameter as usize;
        if matches!(boundary.result.passing, Passing::Coerce | Passing::Indirect) {
            self.address(Value::temp(inst.result))?;
        }
        for i in 0..signature.parameter_count as usize {
            let argument = boundary.parameters[i];
            let from = inst.extra_first as usize + i;
            let source = self.body_.operands[from];
            if argument.passing == Passing::Ignore {
                continue;
            }
            if argument.passing == Passing::Indirect {
                let offset = self.call_areas_[from];
                if offset == kNoId {
                    self.place_address(&self.slot_place(self.argument_slot(source)))?;
                    continue;
                }
                self.copy_bytes(
                    &self.frame_place(offset),
                    &self.place_of(source),
                    self.program_.parameters[first + i].r#type.bytes(),
                )?;
                self.frame_address(offset)?;
            } else if argument.passing == Passing::Coerce {
                let offset = self.memory_address(source)?;
                self.out_
                    .emit(self.memory_op(argument.scalar, false)?, &[0, offset.into()])?;
            } else if argument.passing == Passing::Expand {
                if self.program_.parameters[first + i].r#type.kind() == TypeKind::I128 {
                    self.wide_part(source, 0)?;
                    self.wide_part(source, 1)?;
                } else {
                    let place = self.place_of(source);
                    self.place_base(&place)?;
                    self.out_.emit(Op::I64Load, &[0, place.offset.into()])?;
                    self.place_base(&place)?;
                    self.out_
                        .emit(Op::I64Load, &[0, u64::from(place.offset) + 8])?;
                }
            } else {
                self.value(source, argument.scalar)?;
            }
        }
        if signature.boundary.arity == CAM_VARIADIC {
            self.pack_variadic(inst, signature)?;
        }
        if inst.ops[0].is(ValueKind::Symbol) {
            let index = inst.ops[0].index;
            let function = self.module_.function_indices[index as usize];
            if function == kNoId {
                let name = self
                    .program_
                    .spelling_cstr(self.program_.symbols[index as usize].name);
                let mut message = ByteString::from_bytes(name.to_bytes())?;
                message.insert_prefix(b"undefined Wasm function: ")?;
                return Err(WasmError::new(&message)?.into());
            }
            self.out_.emit(Op::Call, &[function.into()])?;
            self.out_
                .relocate(RelocationKind::FunctionIndex, index, 0, 0)?;
        } else {
            self.value(inst.ops[0], self.program_.pointer_type())?;
            let tail = inst.sub == kTailCall;
            if tail {
                self.restore_stack()?;
            }
            let ty = self.module_.signature_types[signature_id];
            self.out_.emit(
                if tail {
                    Op::ReturnCallIndirect
                } else {
                    Op::CallIndirect
                },
                &[ty.into(), 0],
            )?;
            self.out_.relocate(RelocationKind::TypeIndex, ty, 0, 0)?;
            self.out_
                .relocate(RelocationKind::TableNumber, self.module_.table_symbol, 1, 0)?;
            if tail {
                return Ok(());
            }
        }
        if signature.boundary.returns == CRM_NORETURN {
            self.out_.emit(Op::Unreachable, &[])?;
            return Ok(());
        }
        if signature.boundary.this_return {
            self.out_.emit(Op::Drop, &[])?;
        } else if boundary.result.passing == Passing::Coerce {
            self.out_
                .emit(self.memory_op(boundary.result.scalar, true)?, &[0, 0])?;
        } else if !inst.r#type.is_void() && !memory_value(inst.r#type) {
            self.normalize(inst.r#type)?;
            self.out_
                .emit(Op::LocalSet, &[self.locals_[inst.result as usize].into()])?;
        }
        Ok(())
    }

    pub(super) fn return_value(&mut self, inst: &Instruction) -> Result<(), Error> {
        if self.boundary_.result.passing == Passing::Indirect {
            if self.signature_.result.kind() == TypeKind::I128 {
                self.out_
                    .emit(Op::LocalGet, &[self.hidden_result_.into()])?;
                self.wide_part(inst.ops[0], 0)?;
                self.out_.emit(Op::I64Store, &[0, 0])?;
                self.out_
                    .emit(Op::LocalGet, &[self.hidden_result_.into()])?;
                self.wide_part(inst.ops[0], 1)?;
                self.out_.emit(Op::I64Store, &[0, 8])?;
            } else {
                self.copy_bytes(
                    &Place {
                        base: Value::none(),
                        local: self.hidden_result_,
                        offset: 0,
                    },
                    &self.place_of(inst.ops[0]),
                    storage_bytes(self.signature_.result),
                )?;
            }
        } else if self.boundary_.result.passing == Passing::Coerce {
            let offset = self.memory_address(inst.ops[0])?;
            self.out_.emit(
                self.memory_op(self.boundary_.result.scalar, false)?,
                &[0, offset.into()],
            )?;
        } else if self.boundary_.result.passing == Passing::Direct && !inst.r#type.is_void() {
            self.value(inst.ops[0], inst.r#type)?;
        }
        if self.signature_.boundary.this_return {
            self.value(Value::temp(0), self.program_.pointer_type())?;
        }
        self.restore_stack()?;
        self.out_.emit(Op::Return, &[])?;
        Ok(())
    }
}
