//! Translation of dev/src/native/select/assembly_transfers.cpp.
use super::{
    allocation_cpp::Error,
    asm_model_h::{Register, RegisterBank},
    backend_error_h::BackendError,
    function_selector_h::{FunctionSelector, Selecting},
    lowir_assembly_h::AssemblyOperand,
    lowir_instruction_h::Value,
    lowir_types_h::{Type, TypeKind},
    mir_h::*,
    native_asm_binding_h::{AssemblyPlan, AssemblySites},
    native_asm_constraints_h::{
        assembly_mask_register, assembly_vector_register, ordinary_assembly_mask,
    },
};
use crate::compat::{BadAlloc, cpp_try, shared::Shared, vector};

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

    pub(super) fn wide_assembly_input(
        &mut self,
        operand: &AssemblyOperand,
        value: Value,
    ) -> Result<Operand, Error> {
        {
            let mut source = cpp_try!(self.memory_value_operand(
                value,
                if operand.base_.input_storage {
                    Type::scalar(TypeKind::Ptr)
                } else {
                    operand.r#type
                },
            ));
            if operand.base_.input_storage {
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
