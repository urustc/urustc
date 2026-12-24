use super::{
    allocation_cpp::Error,
    asm_model_h::{
        AL_IMMEDIATE, AL_LABEL, AL_MEMORY, AL_SYMBOL, AO_EXIT_TAG, AO_FLAG, AO_VOLATILE, Register,
        RegisterBank, Template,
    },
    backend_error_h::BackendError,
    emit_assembly_cpp::{capture_bytes, floating, transfer_type},
    function_selector_h::Selecting,
    lowir_assembly_h::{AssemblyModule, AssemblyOperand},
    lowir_instruction_h::{Instruction, Value, kNoId},
    lowir_types_h::{Type, TypeKind, ValueKind},
    mir_h::*,
    native_asm_binding_h::{
        AssemblyPlan, AssemblySites, assembly_transfer_required, integer_assembly_object,
        wide_assembly_operand,
    },
    native_asm_constraints_h::{
        assembly_mask_register, assembly_vector_register, ordinary_assembly_mask,
    },
    selector_facts_h::{AddrKind, Move, TF_FOLDED, TF_LAZY},
};
use crate::compat::{BadAlloc, cpp_try, shared::Shared, vector};

/// The registers that hold an operand.
const REGISTERS: usize = 32;

/// Whether an operand of the block takes more than sixteen bytes. The block
/// then leaves the upper halves of the vector registers in use, and every
/// transfer of a vector register beside it has to be in the VEX encoding: an
/// older one would wait for the halves.
pub(super) fn wide_assembly(module: &AssemblyModule, definition: &Template) -> bool {
    let first = definition.first_operand as usize;
    module.operands[first..first + definition.operand_count as usize]
        .iter()
        .any(|operand| wide_assembly_operand(operand.r#type))
}

/// Where a register operand of a block goes behind it.
#[derive(Clone, Copy)]
struct Result64 {
    reg: Reg,
    place: Operand,
    r#type: Type,
}

impl<'q> Selecting<'q> {
    pub(super) fn assembly_transfer(
        &mut self,
        reg: Reg,
        memory: Operand,
        store: bool,
        bytes: u32,
    ) -> Result<(), Error> {
        let mask = assembly_mask_register(reg);
        if (!assembly_vector_register(reg) && !mask)
            || memory.kind != OperandKind::Mem
            || if mask {
                !matches!(bytes, 1 | 2 | 4 | 8)
            } else {
                !matches!(bytes, 4 | 8 | 16 | 32 | 64)
            }
        {
            return Err(cpp_try!(BackendError::from_cstr(
                c"invalid wide assembly transfer location"
            ))
            .into());
        }
        {
            let assembly = &mut self.out().assembly;
            if assembly.is_null() {
                *assembly = cpp_try!(Shared::try_new_with(|| Ok::<_, BadAlloc>(
                    AssemblySites::default()
                )));
            }
            let mut plan = cpp_try!(Shared::try_new_with(|| Ok::<_, BadAlloc>(
                AssemblyPlan::default()
            )));
            let transfer = plan.get_mut().unwrap();
            transfer.transfer_bytes = bytes as u16;
            transfer.transfer_store = store;
            transfer.transfer_register = Register {
                bank: if mask {
                    RegisterBank::Mask
                } else {
                    RegisterBank::Vector
                },
                number: if mask { reg - 48 } else { reg - XMM0 },
                bits: if mask {
                    bytes * 8
                } else if bytes <= 16 {
                    128
                } else {
                    bytes * 8
                } as u16,
                offset: 0,
            };
            let plans = &mut assembly.get_mut().unwrap().plans;
            let site = plans.len() as u32;
            cpp_try!(vector::push_with(plans, || Ok::<_, BadAlloc>(plan.clone())));
            let effect = cpp_try!(self.emit2(
                Op::Asm,
                TypeKind::Void,
                Operand::make_imm(site.into(), 0),
                memory
            ));
            effect.aux = if store {
                ordinary_assembly_mask(reg)
            } else {
                0
            };
            effect.aux2 = if store {
                0
            } else {
                ordinary_assembly_mask(reg)
            };
            if is_gpr(memory.reg) {
                effect.aux |= reg_bit(memory.reg);
            }
            if is_gpr(memory.index) {
                effect.aux |= reg_bit(memory.index);
            }
        }
        Ok(())
    }

    /// The place that pointer `value` points to, when no register has to be
    /// loaded to name it.
    fn settled_place(&mut self, value: Value) -> Result<Option<Operand>, Error> {
        let value = self.resolve(value);
        if value.kind != ValueKind::Temp {
            return Ok(None);
        }
        let held = |this: &Self, temp: u32| this.state_.temps_[temp as usize].reg != kNoReg;
        let temp = self.state_.temps_[value.index as usize];
        let settled = if self.unmade_address(value) {
            let expr = self.state_.addrs_[temp.addr as usize];
            (expr.kind == AddrKind::Frame || expr.kind == AddrKind::Temp && held(self, expr.base))
                && (expr.index == kNoId || held(self, expr.index))
        } else {
            held(self, value.index)
        };
        if !settled {
            return Ok(None);
        }
        Ok(Some(cpp_try!(self.address_operand(value, kNoReg))))
    }

    /// Emits a block whose operands are all in registers without copies of
    /// them in the frame: the inputs go to their registers at once, and each
    /// result goes from its register to its place. `false`, with nothing
    /// emitted, for a block that needs the copies: one with an operand in
    /// memory, a flag or another exit, an address that has to be loaded, or
    /// a place that the block's own registers name.
    pub(super) fn direct_assembly_64(
        &mut self,
        inst: &Instruction,
        owner: &Shared<AssemblyPlan>,
    ) -> Result<bool, Error> {
        let plan = owner.get().unwrap();
        let module = self.program().assembly.get().unwrap();
        let definition = &module.templates[plan.definition as usize].base_;
        if plan.exit_operand != kNoId
            || plan.writes & reserved_gprs(self.output()) != 0
            || !plan.base_.second_registers.is_empty()
        {
            return Ok(false);
        }
        let wide = wide_assembly(module, definition);
        let body = self.body();
        let mut inputs: [Option<Move>; REGISTERS] = [None; REGISTERS];
        let mut results = Vec::new();
        for i in 0..definition.operand_count as usize {
            let operand = &module.operands[definition.first_operand as usize + i];
            let (reg, location) = (plan.base_.registers[i], plan.base_.locations[i]);
            if location & (AL_IMMEDIATE | AL_SYMBOL) != 0 {
                continue;
            }
            if location & (AL_MEMORY | AL_LABEL) != 0
                || operand.base_.flags & (AO_FLAG | AO_EXIT_TAG | AO_VOLATILE) != 0
                || reg as usize >= REGISTERS
            {
                return Ok(false);
            }
            let ty = operand.r#type;
            if operand.base_.output != kNoId {
                let place = body.operands[(inst.extra_first + operand.base_.output) as usize];
                let Some(place) = cpp_try!(self.settled_place(place)) else {
                    return Ok(false);
                };
                if !register_operand(ty, reg) {
                    return Ok(false);
                }
                cpp_try!(vector::push(
                    &mut results,
                    Result64 {
                        reg,
                        place,
                        r#type: ty
                    }
                ));
            }
            if operand.base_.input == kNoId {
                continue;
            }
            let source =
                &module.operands[(definition.first_operand + plan.base_.sources[i]) as usize];
            let value = body.operands[(inst.extra_first + source.base_.input) as usize];
            let movement = cpp_try!(self.direct_input(source, value, reg, wide));
            let Some(movement) = movement.filter(|_| register_operand(ty, reg)) else {
                return Ok(false);
            };
            let installed = &mut inputs[reg as usize];
            if installed.is_some_and(|prior| {
                prior.src != movement.src
                    || prior.r#type != movement.r#type
                    || prior.vector_load_bytes != movement.vector_load_bytes
                    || prior.address != movement.address
            }) {
                return Ok(false);
            }
            *installed = Some(movement);
        }
        // A cycle of vector registers is broken through this one.
        const BREAKS_CYCLES: Reg = XMM0 + 14;
        let from_vectors = |movement: &&Move| is_xmm(movement.src.reg);
        if inputs[BREAKS_CYCLES as usize].is_some()
            && inputs.iter().flatten().filter(from_vectors).count() > 1
            || results.iter().any(|result: &Result64| {
                [result.place.reg, result.place.index].iter().any(|&reg| {
                    reg < REGISTERS as Reg
                        && (plan.writes & reg_bit(reg) != 0 || inputs[reg as usize].is_some())
                })
            })
        {
            return Ok(false);
        }
        self.state_.moves_.clear();
        for &movement in inputs.iter().flatten() {
            cpp_try!(vector::push(&mut self.state_.moves_, movement));
        }
        cpp_try!(self.parallel_moves(None));
        cpp_try!(self.emit_assembly_effect(inst, owner, 0));
        for result in &results {
            cpp_try!(self.assembly_result(wide, result.r#type, result.reg, result.place));
        }
        // A function-wide register belongs to its values in the whole block:
        // none is live here, and one defined below still expects it.
        let mut mask = plan.writes & !self.state_.pinned_;
        while mask != 0 {
            self.release(mask.trailing_zeros() as Reg);
            mask &= mask - 1;
        }
        Ok(true)
    }

    /// The move that installs `value` in `reg`.
    fn direct_input(
        &mut self,
        source: &AssemblyOperand,
        value: Value,
        reg: Reg,
        wide: bool,
    ) -> Result<Option<Move>, Error> {
        let ty = source.r#type;
        if reg == XMM15 {
            return Ok(None);
        }
        let mut movement = Move {
            dst: Operand::make_reg(reg),
            r#type: transfer_type(ty, reg),
            ..Move::default()
        };
        if source.base_.input_storage {
            let Some(place) = cpp_try!(self.settled_place(value)) else {
                return Ok(None);
            };
            movement.src = place;
            if is_xmm(reg) && (wide || assembly_transfer_required(ty, reg)) {
                movement.vector_load_bytes = capture_bytes(ty, reg) as u8;
            }
            return Ok(Some(movement));
        }
        if wide_assembly_operand(ty) {
            return Ok(None);
        }
        let value = self.resolve(value);
        match value.kind {
            ValueKind::Temp => {
                let temp = self.state_.temps_[value.index as usize];
                if self.unmade_address(value) {
                    let Some(place) = cpp_try!(self.settled_place(value)) else {
                        return Ok(None);
                    };
                    movement.src = place;
                    movement.address = true;
                    return Ok(Some(movement));
                }
                if temp.flags & (TF_LAZY | TF_FOLDED) != 0 || temp.reg == kNoReg && temp.home == 0 {
                    return Ok(None);
                }
                movement.src = cpp_try!(self.temp_location_default(value.index));
                movement.src_type = self.body().temps[value.index as usize].r#type.kind();
            }
            ValueKind::Integer => movement.src = cpp_try!(self.imm_for(value, ty)),
            _ => return Ok(None),
        }
        Ok(Some(movement))
    }

    /// Stores the result of type `ty` in `reg` to `place`.
    pub(super) fn assembly_result(
        &mut self,
        wide: bool,
        ty: Type,
        reg: Reg,
        place: Operand,
    ) -> Result<(), Error> {
        if assembly_transfer_required(ty, reg) || wide && is_xmm(reg) {
            return self.assembly_transfer(reg, place, true, capture_bytes(ty, reg));
        }
        cpp_try!(self.emit2(
            if floating(ty) || is_xmm(reg) {
                Op::FMov
            } else {
                Op::Store
            },
            transfer_type(ty, reg),
            place,
            Operand::make_reg(reg),
        ));
        Ok(())
    }

    pub(super) fn wide_assembly_input(
        &mut self,
        operand: &AssemblyOperand,
        value: Value,
    ) -> Result<Operand, Error> {
        {
            let mut source = if self.unmade_address(value) {
                cpp_try!(self.address_operand(value, self.state_.select_scratch_))
            } else {
                let held = match operand.base_.input_storage {
                    true => Type::scalar(TypeKind::Ptr),
                    false => operand.r#type,
                };
                cpp_try!(self.memory_value_operand(value, held))
            };
            if operand.base_.input_storage && !self.unmade_address(value) {
                cpp_try!(self.load_into(self.state_.select_scratch_, source, TypeKind::Ptr));
                source = Operand::make_mem(self.state_.select_scratch_, 0, kNoReg, 1);
            }
            if source.kind != OperandKind::Mem {
                return Err(cpp_try!(BackendError::from_cstr(
                    c"wide assembly input requires stored bytes"
                ))
                .into());
            }
            let bytes = operand.r#type.bytes() as u32;
            let saved = Operand::make_frame(cpp_try!(self.frame_alloc(bytes.into(), 16)));
            // Capture the complete input before installing any assembly register.
            cpp_try!(self.assembly_transfer(XMM15, source, false, bytes));
            cpp_try!(self.assembly_transfer(XMM15, saved, true, bytes));
            Ok(saved)
        }
    }
}

/// Whether an operand of type `ty` fills `reg` in one move: a vector or float
/// a vector register, an integer or address a general one.
fn register_operand(ty: Type, reg: Reg) -> bool {
    match is_xmm(reg) {
        true => {
            floating(ty)
                || wide_assembly_operand(ty)
                || integer_assembly_object(ty) == TypeKind::I64
        }
        false => {
            ty.is_integer() || ty.is_pointer() || integer_assembly_object(ty) != TypeKind::Void
        }
    }
}
