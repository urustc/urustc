use super::{
    allocation_cpp::Error,
    asm_model_h::{
        AL_IMMEDIATE, AL_LABEL, AL_MEMORY, AL_SYMBOL, AO_EXIT_TAG, AO_FLAG, AO_VOLATILE,
        AP_RED_ZONE, AP_STACK, AS_CONDITION_FLAGS,
    },
    assembly_transfers_cpp::wide_assembly,
    backend_error_h::BackendError,
    function_selector_h::{FunctionSelector, Selecting},
    lowir_assembly_h::AssemblyOperand,
    lowir_instruction_h::{Instruction, Value, kNoId},
    lowir_model_h::data_alignment,
    lowir_program_h::{FunctionBody, Program},
    lowir_types_h::{Type, TypeKind, ValueKind},
    mir_h::*,
    native_asm_binding_h::{
        AssemblyPlan, AssemblySites, assembly_transfer_required, bind_assembly,
        integer_assembly_object, wide_assembly_operand,
    },
    native_asm_constraints_h::{assembly_register_bit, assembly_vector_register},
    native_asm_environment_h::AssemblyEnvironment,
    selector_facts_h::{AddrKind, Move, TF_LAZY},
    selector_state_h::SelectorState,
    target_h::Target,
    type_kinds_h::register_bytes,
};
use crate::compat::{
    BadAlloc, cpp_try, nullable_owned::NullableOwned, ordered_map::OrderedMap, owned::Owned,
    shared::Shared, vector,
};

#[derive(Clone, Copy, Default)]
struct Capture {
    address: i32,
    value: i32,
}

#[repr(C)]
struct WideInput {
    reg: Reg,
    saved: Operand,
    bytes: u32,
}

pub(super) fn floating(r#type: Type) -> bool {
    r#type.is_float() || r#type.is_vector()
}

pub(super) fn transfer_type(r#type: Type, reg: Reg) -> TypeKind {
    let object = integer_assembly_object(r#type);
    if object != TypeKind::Void {
        return object;
    }
    if r#type.is_vector() {
        return TypeKind::V128;
    }
    if r#type.is_float() || assembly_vector_register(reg) {
        return if register_bytes(r#type.kind()) <= 4 {
            TypeKind::F32
        } else {
            TypeKind::F64
        };
    }
    r#type.kind()
}

pub(super) fn capture_bytes(r#type: Type, reg: Reg) -> u32 {
    let bytes = if wide_assembly_operand(r#type) {
        r#type.bytes() as u32
    } else if r#type.is_vector() {
        16
    } else {
        register_bytes(transfer_type(r#type, reg))
    };
    if assembly_vector_register(reg) && bytes < 4 {
        4
    } else {
        bytes
    }
}

// Assembly binding touches only these owners. Its cache can be borrowed
// directly for clobber discovery or held apart from the selector during emission.
struct AssemblyBinding<'a> {
    program: &'a Program,
    body: &'a FunctionBody,
    state: &'a SelectorState,
    environment: &'a mut NullableOwned<AssemblyEnvironment>,
    target: Target,
}

impl AssemblyBinding<'_> {
    fn plan(
        self,
        plans: &mut OrderedMap<u32, Shared<AssemblyPlan>>,
        index: u32,
    ) -> Result<&Shared<AssemblyPlan>, Error> {
        let inst = &self.body.instructions[index as usize];
        let plan = plans.subscript_default(index)?;
        if plan.is_null() {
            let mut arguments = Vec::new();
            vector::assign(&mut arguments, inst.extra_count as usize, Value::none())?;
            for i in 0..inst.extra_count {
                let mut value = self.body.operands[(inst.extra_first + i) as usize];
                while value.kind == ValueKind::Temp {
                    let next = self.state.alias_[value.index as usize];
                    if next.kind == ValueKind::None {
                        break;
                    }
                    value = next;
                }
                arguments[i as usize] = value;
            }
            let module = self.program.assembly.get().unwrap();
            let environment = Selecting::assembly_environment(self.program, self.environment)?;
            *plan = bind_assembly(
                self.program,
                (module, inst.immediate as u32),
                self.body,
                &arguments,
                environment,
                self.target,
                (
                    if self.state.kernel_model_ {
                        Some(self.program)
                    } else {
                        None
                    },
                    self.state.code16gcc_,
                ),
            )?;
        }
        Ok(plan)
    }
}

impl FunctionSelector {
    // Preserve the lazy owner and its cached snapshots between demands.
    pub(super) fn assembly_environment<'a>(
        program: &Program,
        environment: &'a mut NullableOwned<AssemblyEnvironment>,
    ) -> Result<&'a mut AssemblyEnvironment, BadAlloc> {
        if environment.is_null() {
            let owner = Owned::try_new_with(|| AssemblyEnvironment::new(program, None))?;
            environment.reset(Some(owner));
        }
        let result = environment.get_mut().unwrap();
        result.program_address_ = std::ptr::from_ref(program);
        Ok(result)
    }
}

impl<'q> Selecting<'q> {
    #[inline(always)]
    pub(super) fn assembly_environment<'a>(
        program: &Program,
        environment: &'a mut NullableOwned<AssemblyEnvironment>,
    ) -> Result<&'a mut AssemblyEnvironment, BadAlloc> {
        FunctionSelector::assembly_environment(program, environment)
    }

    pub(super) fn assembly_plan(&mut self, index: u32) -> Result<&Shared<AssemblyPlan>, Error> {
        AssemblyBinding {
            program: self.program(),
            body: self.body(),
            state: &*self.state_,
            environment: &mut *self.assembly_environment_,
            target: self.assembly_target_,
        }
        .plan(&mut *self.assembly_plans_, index)
    }

    fn assembly_input(
        &mut self,
        operand: &AssemblyOperand,
        value: Value,
        reg: Reg,
        memory: bool,
    ) -> Result<Operand, Error> {
        {
            if !memory && wide_assembly_operand(operand.r#type) {
                return self.wide_assembly_input(operand, value);
            }
            let transfer = if memory {
                TypeKind::Ptr
            } else {
                transfer_type(operand.r#type, reg)
            };
            let input_type = if memory || operand.base_.input_storage {
                Type::scalar(TypeKind::Ptr)
            } else {
                operand.r#type
            };
            let address = self.unmade_address(value);
            let mut source = cpp_try!(match address {
                true => self.address_operand(value, self.state_.select_scratch_),
                false => self.memory_value_operand(value, input_type),
            });
            if operand.base_.input_storage && !memory {
                let place = match address {
                    true => source,
                    false => {
                        let scratch = self.state_.select_scratch_;
                        cpp_try!(self.load_into(scratch, source, TypeKind::Ptr));
                        Operand::make_mem(scratch, 0, kNoReg, 1)
                    }
                };
                let scratch = if floating(operand.r#type) {
                    XMM15
                } else {
                    self.state_.emit_scratch_
                };
                let stored = if operand.r#type.is_object() {
                    transfer
                } else {
                    operand.r#type.kind()
                };
                let load = cpp_try!(self.emit2(
                    if floating(operand.r#type) {
                        Op::FMov
                    } else {
                        Op::Load
                    },
                    stored,
                    Operand::make_reg(scratch),
                    place,
                ));
                if operand.base_.flags & AO_VOLATILE != 0 {
                    load.flags |= MF_VOLATILE.0;
                }
                source = Operand::make_reg(scratch);
            }
            // Capture inputs before setting any physical assembly register.
            let bytes = if transfer == TypeKind::V128 {
                16
            } else if transfer == TypeKind::Ptr {
                self.stack_word()
            } else {
                register_bytes(transfer)
            };
            let saved = Operand::make_frame(cpp_try!(self.frame_alloc(bytes.into(), bytes)));
            let mut capture = Move {
                dst: saved,
                src: source,
                r#type: transfer,
                src_type: if memory || operand.base_.input_storage || operand.r#type.is_object() {
                    transfer
                } else {
                    operand.r#type.kind()
                },
                address: address && (memory || !operand.base_.input_storage),
                ..Move::default()
            };
            if source.kind == OperandKind::Mem
                && !capture.address
                && (memory || !operand.base_.input_storage)
                && value.kind == ValueKind::Temp
            {
                let stored = (&self.body().temps)[value.index as usize].r#type;
                if stored.is_integer()
                    && register_bytes(stored.kind()) < register_bytes(capture.src_type)
                {
                    capture.src_type = stored.kind();
                }
            }
            cpp_try!(self.emit_move(capture));
            Ok(saved)
        }
    }

    pub(super) fn emit_assembly_effect(
        &mut self,
        inst: &Instruction,
        owner: &Shared<AssemblyPlan>,
        exit: i32,
    ) -> Result<(), Error> {
        {
            let plan = owner.get().unwrap();
            let module = self.program().assembly.get().unwrap();
            let definition = &module.templates[plan.definition as usize].base_;
            let assembly = &mut self.out().assembly;
            if assembly.is_null() {
                *assembly = cpp_try!(Shared::try_new_with(|| Ok::<_, BadAlloc>(
                    AssemblySites::default()
                )));
            }
            let plans = &mut assembly.get_mut().unwrap().plans;
            let site = plans.len() as u32;
            cpp_try!(vector::push_with(plans, || Ok::<_, BadAlloc>(
                owner.clone()
            )));
            let effect = if plan.exit_operand == kNoId {
                cpp_try!(self.emit1(Op::Asm, TypeKind::Void, Operand::make_imm(site.into(), 0)))
            } else {
                cpp_try!(self.emit2(
                    Op::Asm,
                    TypeKind::Void,
                    Operand::make_imm(site.into(), 0),
                    Operand::make_frame(exit),
                ))
            };
            effect.aux = plan.reads;
            effect.aux2 = plan.writes;
            let calls = !plan.unwind_calls.is_empty();
            if calls {
                if self.state_.eh_model_ != EhModel::Host {
                    return Err(cpp_try!(BackendError::from_cstr(
                        c"unwinding inline assembly calls require the host exception ABI",
                    ))
                    .into());
                }
                let address = std::ptr::from_ref(inst).addr();
                let index = address.wrapping_sub(self.body().instructions.as_ptr().addr())
                    / std::mem::size_of::<Instruction>();
                let landing = self.state_.eh_.eh_sites_[index];
                self.out().insts.last_mut().unwrap().eh = landing;
            }
            self.out().insts.last_mut().unwrap().sub =
                u8::from(definition.state_read & AS_CONDITION_FLAGS != 0)
                    | (u8::from(calls || definition.state_write & AS_CONDITION_FLAGS != 0) << 1)
                    | (u8::from(calls || definition.properties & (AP_STACK | AP_RED_ZONE) != 0)
                        << 2);
            self.state_.written_ |= plan.writes;
            self.state_.used_callee_saved_ |= plan.writes & self.state_.callee_saved_gprs_;
            Ok(())
        }
    }

    /// Whether `value` is an address that no instruction has computed: its
    /// uses name the place themselves.
    pub(super) fn unmade_address(&self, value: Value) -> bool {
        value.kind == ValueKind::Temp && {
            let temp = self.state_.temps_[value.index as usize];
            temp.flags & TF_LAZY != 0 && temp.addr != kNoId
        }
    }

    fn fixed_assembly_address(&self, value: Value) -> Operand {
        let value = self.resolve(value);
        if value.kind == ValueKind::Temp {
            let address = self.state_.temps_[value.index as usize].addr;
            if address != kNoId {
                let expr = self.state_.addrs_[address as usize];
                if expr.kind == AddrKind::Frame && expr.index == kNoId {
                    return self.frame_home_operand(
                        self.state_.slot_offset_[expr.base as usize],
                        i64::from(expr.disp as i32),
                    );
                }
            }
        }
        Operand::default()
    }

    fn direct_assembly(
        &mut self,
        inst: &Instruction,
        owner: &Shared<AssemblyPlan>,
    ) -> Result<bool, Error> {
        {
            let plan = owner.get().unwrap();
            let module = self.program().assembly.get().unwrap();
            let definition = &module.templates[plan.definition as usize].base_;
            if plan.exit_operand != kNoId
                || plan.writes & reserved_gprs(self.output()) != 0
                || !plan.base_.second_registers.is_empty()
            {
                return Ok(false);
            }
            let mut destinations = [Operand::default(); 64];
            self.state_.moves_.clear();
            let mut initialized = 0u32;
            let mut inputs = [Move::default(); 8];
            let body = self.body();
            for (i, destination_entry) in destinations[..definition.operand_count as usize]
                .iter_mut()
                .enumerate()
            {
                let operand = &module.operands[definition.first_operand as usize + i];
                let location = plan.base_.locations[i];
                if location & (AL_IMMEDIATE | AL_SYMBOL) != 0 {
                    continue;
                }
                let reg = plan.base_.registers[i];
                if reg >= 8 || operand.base_.flags & (AO_FLAG | AO_EXIT_TAG) != 0 {
                    return Ok(false);
                }
                let ty = operand.r#type;
                if !ty.is_integer() && !ty.is_pointer() {
                    return Ok(false);
                }
                if operand.base_.output != kNoId && location != AL_MEMORY {
                    *destination_entry = self.fixed_assembly_address(
                        body.operands[(inst.extra_first + operand.base_.output) as usize],
                    );
                    if !destination_entry.is_mem() {
                        return Ok(false);
                    }
                }
                if operand.base_.input == kNoId && location != AL_MEMORY {
                    continue;
                }
                let source =
                    &module.operands[(definition.first_operand + plan.base_.sources[i]) as usize];
                let memory = location == AL_MEMORY;
                if !memory && source.base_.input_storage {
                    return Ok(false);
                }
                let input = if memory && !source.base_.input_storage {
                    operand.base_.output
                } else {
                    source.base_.input
                };
                let value = self.resolve(body.operands[(inst.extra_first + input) as usize]);
                let mut movement = Move {
                    dst: Operand::make_reg(reg),
                    r#type: if memory { TypeKind::Ptr } else { ty.kind() },
                    ..Move::default()
                };
                if value.kind == ValueKind::Temp
                    && self.state_.temps_[value.index as usize].flags & TF_LAZY != 0
                {
                    movement.src = self.fixed_assembly_address(value);
                    movement.address = movement.src.is_mem();
                    if !movement.address {
                        return Ok(false);
                    }
                } else if value.kind == ValueKind::Temp {
                    let temp = self.state_.temps_[value.index as usize];
                    if temp.reg == kNoReg && temp.home == 0 {
                        return Ok(false);
                    }
                    movement.src = if temp.reg != kNoReg {
                        Operand::make_reg(temp.reg)
                    } else {
                        cpp_try!(self.temp_location_default(value.index))
                    };
                    movement.src_type = body.temps[value.index as usize].r#type.kind();
                } else if value.kind == ValueKind::Integer {
                    movement.src = cpp_try!(
                        self.imm_for(value, if memory { body.pointer_type() } else { ty })
                    );
                } else {
                    return Ok(false);
                }
                let bit = 1u32 << reg;
                if initialized & bit != 0 {
                    let prior = &inputs[reg as usize];
                    if prior.src != movement.src
                        || prior.r#type != movement.r#type
                        || prior.address != movement.address
                    {
                        return Ok(false);
                    }
                } else {
                    inputs[reg as usize] = movement;
                    cpp_try!(vector::push(&mut self.state_.moves_, movement));
                    initialized |= bit;
                }
            }
            cpp_try!(self.parallel_moves(None));
            cpp_try!(self.emit_assembly_effect(inst, owner, 0));
            for (i, destination_entry) in destinations[..definition.operand_count as usize]
                .iter()
                .enumerate()
            {
                if destination_entry.is_mem() {
                    let operand = &module.operands[definition.first_operand as usize + i];
                    let store = cpp_try!(self.emit2(
                        Op::Store,
                        operand.r#type.kind(),
                        *destination_entry,
                        Operand::make_reg(plan.base_.registers[i]),
                    ));
                    if operand.base_.flags & AO_VOLATILE != 0 {
                        store.flags |= MF_VOLATILE.0;
                    }
                }
            }
            let mut mask = plan.writes;
            while mask != 0 {
                self.release(mask.trailing_zeros() as Reg);
                mask &= mask - 1;
            }
            Ok(true)
        }
    }

    pub(super) fn emit_assembly(&mut self, index: u32) -> Result<(), Error> {
        // Emission can change the selector but never asks its cache for
        // another plan. Hold the same map nodes apart, without a new lookup,
        // allocation or Shared clone, then restore the map even on error.
        let mut plans = std::mem::take(&mut *self.assembly_plans_);
        let result = (|| {
            let body = self.body();
            let cached = AssemblyBinding {
                program: self.program(),
                body,
                state: &*self.state_,
                environment: &mut *self.assembly_environment_,
                target: self.assembly_target_,
            }
            .plan(&mut plans, index)?;
            self.emit_bound_assembly(&body.instructions[index as usize], cached)
        })();
        *self.assembly_plans_ = plans;
        result
    }

    fn emit_bound_assembly(
        &mut self,
        inst: &Instruction,
        cached: &Shared<AssemblyPlan>,
    ) -> Result<(), Error> {
        if self.state_.level_ >= 1
            && match self.state_.i386_ {
                true => cpp_try!(self.direct_assembly(inst, cached)),
                false => cpp_try!(self.direct_assembly_64(inst, cached)),
            }
        {
            return Ok(());
        }
        let plan = cached.get().unwrap();
        let module = self.program().assembly.get().unwrap();
        let definition = &module.templates[plan.definition as usize].base_;
        let body = self.body();
        let mut captures = Vec::new();
        cpp_try!(vector::assign(
            &mut captures,
            definition.operand_count as usize,
            Capture::default()
        ));
        let mut fixed_outputs =
            self.state_.i386_ && self.state_.level_ >= 1 && plan.exit_operand == kNoId;
        let mut i = 0;
        while fixed_outputs && i < definition.operand_count as usize {
            let operand = &module.operands[definition.first_operand as usize + i];
            if operand.base_.output != kNoId && plan.base_.locations[i] != AL_MEMORY {
                let address = self.fixed_assembly_address(
                    body.operands[(inst.extra_first + operand.base_.output) as usize],
                );
                fixed_outputs = address.is_mem()
                    && address.reg == kFrame
                    && address.index == kNoReg
                    && operand.base_.flags & (AO_FLAG | AO_EXIT_TAG) == 0
                    && !assembly_transfer_required(operand.r#type, plan.base_.registers[i]);
                captures[i].value = address.disp;
            }
            i += 1;
        }
        let mut wide_inputs = Vec::new();
        let mut reserved = Vec::new();
        let mut mask = plan.writes & reserved_gprs(self.output());
        while mask != 0 {
            let reg = mask.trailing_zeros() as Reg;
            let frame = cpp_try!(self.frame_alloc(self.stack_word().into(), self.stack_word()));
            cpp_try!(vector::push(&mut reserved, (reg, frame)));
            cpp_try!(self.emit2(
                Op::Store,
                TypeKind::Ptr,
                Operand::make_frame(frame),
                Operand::make_reg(reg)
            ));
            mask &= mask - 1;
        }
        let mut initialized: u64 = 0;
        let mut initial = [Operand::default(); 64];
        let mut initial_bytes = [0; 64];
        let mut initial_storage = [false; 64];
        self.state_.moves_.clear();
        for (i, capture_entry) in captures[..definition.operand_count as usize]
            .iter_mut()
            .enumerate()
        {
            let operand = &module.operands[definition.first_operand as usize + i];
            let source_operand =
                &module.operands[(definition.first_operand + plan.base_.sources[i]) as usize];
            let memory = plan.base_.locations[i] == AL_MEMORY;
            let immediate = plan.base_.locations[i] & (AL_IMMEDIATE | AL_SYMBOL | AL_LABEL) != 0;
            if !immediate
                && plan.base_.registers[i] != kNoReg
                && (operand.base_.input != kNoId || memory)
            {
                let input = if memory && !source_operand.base_.input_storage {
                    operand.base_.output
                } else {
                    source_operand.base_.input
                };
                let value = self.resolve(body.operands[(inst.extra_first + input) as usize]);
                let reg = plan.base_.registers[i];
                let source_type = if memory || source_operand.base_.input_storage {
                    Type::scalar(TypeKind::Ptr)
                } else {
                    operand.r#type
                };
                let original = match self.unmade_address(value) {
                    true => Operand::make_imm(value.index.into(), -1),
                    false => cpp_try!(self.memory_value_operand(value, source_type)),
                };
                let bytes = if memory {
                    self.stack_word()
                } else {
                    capture_bytes(source_operand.r#type, reg)
                };
                let storage = memory || source_operand.base_.input_storage;
                let index = reg as usize;
                if initialized & assembly_register_bit(reg) != 0
                    && (initial[index] != original
                        || initial_bytes[index] != bytes
                        || initial_storage[index] != storage)
                {
                    return Err(cpp_try!(BackendError::from_cstr(
                        c"assembly matching operands require distinct input captures"
                    ))
                    .into());
                }
                if initialized & assembly_register_bit(reg) == 0 {
                    let second = plan.base_.second(i as u32);
                    if second != kNoReg {
                        let captured = Operand::make_frame(cpp_try!(self.frame_alloc(8, 4)));
                        cpp_try!(self.copy_i386_pair(captured, original));
                        let mut movement = Move {
                            dst: Operand::make_reg(reg),
                            src: captured,
                            r#type: TypeKind::I32,
                            ..Move::default()
                        };
                        cpp_try!(vector::push(&mut self.state_.moves_, movement));
                        movement.dst = Operand::make_reg(second);
                        movement.src = captured.displaced(4);
                        cpp_try!(vector::push(&mut self.state_.moves_, movement));
                    } else {
                        let captured =
                            cpp_try!(self.assembly_input(source_operand, value, reg, memory));
                        if !memory && assembly_transfer_required(operand.r#type, reg) {
                            cpp_try!(vector::push(
                                &mut wide_inputs,
                                WideInput {
                                    reg,
                                    saved: captured,
                                    bytes: capture_bytes(operand.r#type, reg),
                                }
                            ));
                        } else {
                            let movement = Move {
                                dst: Operand::make_reg(reg),
                                src: captured,
                                r#type: if memory {
                                    TypeKind::Ptr
                                } else {
                                    transfer_type(operand.r#type, reg)
                                },
                                ..Move::default()
                            };
                            cpp_try!(vector::push(&mut self.state_.moves_, movement));
                        }
                    }
                    initial[index] = original;
                    initial_bytes[index] = bytes;
                    initial_storage[index] = storage;
                    initialized |= assembly_register_bit(reg);
                }
            }
            if operand.base_.output != kNoId && !memory && !fixed_outputs {
                // Keep every place address live across clobbers and other outputs.
                let capture = capture_entry;
                capture.address =
                    cpp_try!(self.frame_alloc(self.stack_word().into(), self.stack_word()));
                capture.value = cpp_try!(self.frame_alloc(
                    capture_bytes(operand.r#type, plan.base_.registers[i]).into(),
                    if operand.r#type.is_vector() || wide_assembly_operand(operand.r#type) {
                        16
                    } else {
                        data_alignment(operand.r#type)
                    },
                ));
                let dst = Operand::make_frame(capture.address);
                let place =
                    self.resolve(body.operands[(inst.extra_first + operand.base_.output) as usize]);
                let address = self.unmade_address(place);
                let src = cpp_try!(match address {
                    true => self.address_operand(place, self.state_.select_scratch_),
                    false => self.memory_value_operand(place, Type::scalar(TypeKind::Ptr)),
                });
                let movement = Move {
                    dst,
                    src,
                    r#type: TypeKind::Ptr,
                    address,
                    ..Move::default()
                };
                cpp_try!(self.emit_move(movement));
            }
        }
        for i in 0..self.state_.moves_.len() {
            let movement = self.state_.moves_[i];
            cpp_try!(self.emit_move(movement));
        }
        for movement in &wide_inputs {
            cpp_try!(self.assembly_transfer(movement.reg, movement.saved, false, movement.bytes));
        }
        cpp_try!(self.emit_assembly_effect(
            inst,
            cached,
            if plan.exit_operand == kNoId {
                0
            } else {
                captures[plan.exit_operand as usize].value
            },
        ));
        self.finish_assembly_outputs(
            plan,
            module,
            definition,
            &captures,
            &reserved,
            fixed_outputs,
        )
    }

    fn finish_assembly_outputs(
        &mut self,
        plan: &AssemblyPlan,
        module: &super::lowir_assembly_h::AssemblyModule,
        definition: &super::asm_model_h::Template,
        captures: &[Capture],
        reserved: &[(Reg, i32)],
        fixed_outputs: bool,
    ) -> Result<(), Error> {
        let wide = wide_assembly(module, definition);
        // Save all register results before flag capture or address reloads.
        for (i, capture_entry) in captures[..definition.operand_count as usize]
            .iter()
            .enumerate()
        {
            let operand = &module.operands[definition.first_operand as usize + i];
            if operand.base_.output != kNoId
                && operand.base_.flags & (AO_FLAG | AO_EXIT_TAG) == 0
                && plan.base_.locations[i] != AL_MEMORY
            {
                let reg = plan.base_.registers[i];
                let saved = Operand::make_frame(capture_entry.value);
                let second = plan.base_.second(i as u32);
                if second != kNoReg {
                    cpp_try!(self.emit2(Op::Store, TypeKind::I32, saved, Operand::make_reg(reg)));
                    cpp_try!(self.emit2(
                        Op::Store,
                        TypeKind::I32,
                        saved.displaced(4),
                        Operand::make_reg(second),
                    ));
                } else if assembly_transfer_required(operand.r#type, reg) || wide && is_xmm(reg) {
                    cpp_try!(self.assembly_transfer(
                        reg,
                        saved,
                        true,
                        capture_bytes(operand.r#type, reg)
                    ));
                } else {
                    let store = cpp_try!(self.emit2(
                        if floating(operand.r#type) || is_xmm(reg) {
                            Op::FMov
                        } else {
                            Op::Store
                        },
                        transfer_type(operand.r#type, reg),
                        saved,
                        Operand::make_reg(reg),
                    ));
                    if fixed_outputs && operand.base_.flags & AO_VOLATILE != 0 {
                        store.flags |= MF_VOLATILE.0;
                    }
                }
            }
        }
        // Restore reserved bases before addressing user places. MOV loads retain flags.
        for &(reg, frame) in reserved {
            cpp_try!(self.emit2(
                Op::Load,
                TypeKind::Ptr,
                Operand::make_reg(reg),
                Operand::make_frame(frame)
            ));
        }
        for (i, capture_entry) in captures[..definition.operand_count as usize]
            .iter()
            .enumerate()
        {
            let operand = &module.operands[definition.first_operand as usize + i];
            if operand.base_.output == kNoId || operand.base_.flags & AO_FLAG == 0 {
                continue;
            }
            let scratch = Operand::make_reg(self.state_.emit_scratch_);
            cpp_try!(self.emit1(Op::Setcc, TypeKind::I64, scratch)).sub = operand.base_.condition;
            cpp_try!(self.emit2(Op::Movzx, TypeKind::I64, scratch, scratch));
            cpp_try!(self.emit2(
                Op::Store,
                operand.r#type.kind(),
                Operand::make_frame(capture_entry.value),
                scratch
            ));
        }
        // Assign in frontend operand order, including when output places alias.
        let mut i = 0;
        while !fixed_outputs && i < definition.operand_count as usize {
            let capture = captures[i];
            let operand = &module.operands[definition.first_operand as usize + i];
            let index = i;
            i += 1;
            if operand.base_.output == kNoId || plan.base_.locations[index] == AL_MEMORY {
                continue;
            }
            let select_scratch = self.state_.select_scratch_;
            cpp_try!(self.load_into(
                select_scratch,
                Operand::make_frame(capture.address),
                TypeKind::Ptr
            ));
            let destination = Operand::make_mem(select_scratch, 0, kNoReg, 1);
            if plan.base_.second(index as u32) != kNoReg {
                cpp_try!(self.copy_i386_pair(destination, Operand::make_frame(capture.value)));
                continue;
            }
            if wide_assembly_operand(operand.r#type) || wide && floating(operand.r#type) {
                let saved = Operand::make_frame(capture.value);
                let bytes = capture_bytes(operand.r#type, XMM15);
                cpp_try!(self.assembly_transfer(XMM15, saved, false, bytes));
                cpp_try!(self.assembly_transfer(XMM15, destination, true, bytes));
                continue;
            }
            let value = if floating(operand.r#type) {
                XMM15
            } else {
                self.state_.emit_scratch_
            };
            let stored = if operand.r#type.is_object() {
                transfer_type(operand.r#type, value)
            } else {
                operand.r#type.kind()
            };
            cpp_try!(self.load_into(value, Operand::make_frame(capture.value), stored));
            let store = cpp_try!(self.emit2(
                if floating(operand.r#type) {
                    Op::FMov
                } else {
                    Op::Store
                },
                stored,
                destination,
                Operand::make_reg(value),
            ));
            if operand.base_.flags & AO_VOLATILE != 0 {
                store.flags |= MF_VOLATILE.0;
            }
        }
        // A function-wide register belongs to its values in the whole block:
        // none is live here, and one defined below still expects it.
        let mut mask = plan.writes & !self.state_.pinned_;
        while mask != 0 {
            self.release(mask.trailing_zeros() as Reg);
            mask &= mask - 1;
        }
        Ok(())
    }
}
