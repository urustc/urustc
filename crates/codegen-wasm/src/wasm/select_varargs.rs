//! Translation of dev/src/wasm/select_varargs.cpp.
use super::{
    lowir_instruction_h::{Instruction, Value, kNoId},
    lowir_program_h::{FunctionBody, Program, Signature},
    lowir_types_h::{Type, TypeKind, data_alignment, storage_bytes},
    machine_call_arguments_h::{
        CallPlanCache, CallPlanLayout, argument_shape, call_argument_types,
    },
    wasm_abi_h::{
        Passing, VariadicArgument, VariadicPlan, classify_value, memory_value, variadic_storage,
    },
    wasm_mir_h::{Error, Op, WasmError},
    wasm_selector_h::Selector,
};
use crate::compat::vector;

impl CallPlanLayout for VariadicPlan {
    fn value_initialized() -> Self {
        Self::default()
    }
}

impl Selector<'_> {
    // Return the retained layout slot, not a reference across emission. The
    // cache stays in the selector and each argument is copied before emission.
    pub(super) fn variadic_plan(
        program: &Program,
        body: &FunctionBody,
        variadic_plans: &mut CallPlanCache<VariadicPlan>,
        argument_types: &mut Vec<Type>,
        inst: &Instruction,
        signature: &Signature,
    ) -> Result<u32, Error> {
        if variadic_plans.entry.is_empty() {
            variadic_plans.reset(body.instructions.len())?;
        }
        let id = ((inst as *const Instruction as usize)
            .wrapping_sub(body.instructions.as_ptr() as usize)
            / std::mem::size_of::<Instruction>()) as u32;
        if let Some(known) = variadic_plans.known_index(id) {
            return Ok(known);
        }
        let slot = variadic_plans.add_index(id)?;
        let plan = variadic_plans.at_mut(slot);
        plan.arguments.clear();
        plan.alignment_log = 2;
        let first = signature.first_parameter as usize;
        call_argument_types(
            body,
            inst,
            signature,
            &program.parameters[first..first + signature.parameter_count as usize],
            argument_types,
        )?;
        for index in signature.parameter_count..inst.extra_count {
            let ty = argument_types[index as usize];
            let passing = classify_value(
                ty,
                if ty.is_object() {
                    argument_shape(body, inst, index)
                } else {
                    Default::default()
                },
                program.pointer_type(),
            )?;
            let storage = variadic_storage(ty, passing)?;
            vector::push(
                &mut plan.arguments,
                VariadicArgument {
                    r#type: ty,
                    passing,
                    storage,
                },
            )?;
            if passing.passing != Passing::Ignore {
                while (1u32 << plan.alignment_log) < data_alignment(storage) {
                    plan.alignment_log += 1;
                }
            }
        }
        Ok(slot)
    }

    pub(super) fn pack_variadic(
        &mut self,
        inst: &Instruction,
        signature: &Signature,
    ) -> Result<(), Error> {
        if inst.extra_count == signature.parameter_count {
            self.address_constant(0)?;
            return Ok(());
        }
        let plan = Self::variadic_plan(
            self.program_,
            self.body_,
            &mut self.variadic_plans_,
            &mut self.argument_types_,
            inst,
            signature,
        )?;
        for index in signature.parameter_count..inst.extra_count {
            let argument = self.variadic_plans_.at(plan).arguments
                [(index - signature.parameter_count) as usize];
            let ty = argument.r#type;
            let at = (inst.extra_first + index) as usize;
            let source = self.body_.operands[at];
            let passing = argument.passing;
            if passing.passing == Passing::Ignore {
                continue;
            }
            if passing.passing == Passing::Indirect {
                self.frame_address(self.variadic_copies_[at])?;
                self.address(source)?;
                self.address_constant(ty.bytes())?;
                self.out_.emit(Op::MemoryCopy, &[0, 0])?;
                self.frame_address(self.call_areas_[at])?;
                self.frame_address(self.variadic_copies_[at])?;
                self.out_
                    .emit(self.memory_op(self.program_.pointer_type(), true)?, &[0, 0])?;
            } else {
                self.frame_address(self.call_areas_[at])?;
                if ty.kind() == TypeKind::I128 {
                    self.wide_part(source, 0)?;
                    self.out_.emit(Op::I64Store, &[0, 0])?;
                    self.frame_address(self.call_areas_[at])?;
                    self.wide_part(source, 1)?;
                    self.out_.emit(Op::I64Store, &[0, 8])?;
                } else if ty.is_object() {
                    self.address(source)?;
                    self.address_constant(ty.bytes())?;
                    self.out_.emit(Op::MemoryCopy, &[0, 0])?;
                } else {
                    self.value(source, ty)?;
                    self.out_.emit(self.memory_op(ty, true)?, &[0, 0])?;
                }
            }
        }
        let area = self.variadic_areas_[self.current_inst_ as usize];
        if area == kNoId {
            self.address_constant(0)?;
        } else {
            self.frame_address(area)?;
        }
        Ok(())
    }

    pub(super) fn variadic_start(&mut self, inst: &Instruction) -> Result<(), Error> {
        if self.variadic_parameter_ == kNoId {
            return Err(
                WasmError::from_literal(b"Wasm va_start requires a variadic function")?.into(),
            );
        }
        self.address(inst.ops[0])?;
        self.out_
            .emit(Op::LocalGet, &[self.variadic_parameter_.into()])?;
        self.out_
            .emit(self.memory_op(self.program_.pointer_type(), true)?, &[0, 0])?;
        Ok(())
    }

    pub(super) fn variadic_argument(&mut self, inst: &Instruction) -> Result<(), Error> {
        let passing = classify_value(
            inst.r#type,
            if inst.r#type.is_object() {
                argument_shape(self.body_, inst, 0)
            } else {
                Default::default()
            },
            self.program_.pointer_type(),
        )?;
        if passing.passing == Passing::Ignore {
            return Ok(());
        }
        let storage = variadic_storage(inst.r#type, passing)?;
        let cursor = self.add_local(self.module_.address_type)?;
        let alignment = data_alignment(storage);
        self.address(inst.ops[0])?;
        self.address(inst.ops[0])?;
        self.out_.emit(
            self.memory_op(self.program_.pointer_type(), false)?,
            &[0, 0],
        )?;
        if alignment > 1 {
            self.address_constant((alignment - 1).into())?;
            self.out_
                .emit(self.module_.address_op(Op::I32Add, Op::I64Add), &[])?;
            self.address_constant(0u64.wrapping_sub(alignment.into()))?;
            self.out_
                .emit(self.module_.address_op(Op::I32And, Op::I64And), &[])?;
        }
        self.out_.emit(Op::LocalTee, &[cursor.into()])?;
        self.address_constant(storage_bytes(storage))?;
        self.out_
            .emit(self.module_.address_op(Op::I32Add, Op::I64Add), &[])?;
        self.out_
            .emit(self.memory_op(self.program_.pointer_type(), true)?, &[0, 0])?;
        if memory_value(inst.r#type) {
            self.address(Value::temp(inst.result))?;
            self.out_.emit(Op::LocalGet, &[cursor.into()])?;
            if passing.passing == Passing::Indirect {
                self.out_.emit(
                    self.memory_op(self.program_.pointer_type(), false)?,
                    &[0, 0],
                )?;
            }
            self.address_constant(storage_bytes(inst.r#type))?;
            self.out_.emit(Op::MemoryCopy, &[0, 0])?;
        } else {
            self.out_.emit(Op::LocalGet, &[cursor.into()])?;
            self.out_
                .emit(self.memory_op(inst.r#type, false)?, &[0, 0])?;
            self.normalize(inst.r#type)?;
            self.out_
                .emit(Op::LocalSet, &[self.locals_[inst.result as usize].into()])?;
        }
        Ok(())
    }
}
