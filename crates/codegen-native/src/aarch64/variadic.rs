//! Translation of dev/src/aarch64/variadic.cpp.
use super::aarch64_abi_h::{Argument, Bank, classify, memory_value};
use super::aarch64_error_h::AArch64Error;
use super::aarch64_mir_h::{Fixup, Op};
use super::aarch64_selector_h::Selector;
use super::allocation_cpp::Error;
use super::lowir_instruction_h::{Instruction, kNoId};
use super::lowir_types_h::{TypeKind, data_alignment, storage_bytes};
use super::machine_call_arguments_h::argument_shape;
use crate::compat::{byte_string::ByteString, vector};

impl Selector<'_> {
    pub(super) fn save_variadic_registers(&mut self) -> Result<(), Error> {
        if self.variadic_area_ == kNoId {
            return Ok(());
        }
        self.frame_address(10, self.variadic_area_)?;
        for i in 0..8 {
            self.access(true, i, 10, i * 8, 8)?;
            if !self.general_regs_only_ {
                self.out_.emit(Op::StrQ, i, 10, 0, (4 + i) << 10)?;
            }
        }
        Ok(())
    }

    pub(super) fn emit_va_start(&mut self, inst: &Instruction) -> Result<(), Error> {
        self.value(15, inst.ops[0], self.program_.pointer_type())?;
        let stack = if self.named_.darwin {
            self.named_.stack.wrapping_add(7) & !7
        } else {
            self.named_.stack
        };
        self.frame_address(10, self.frame_.wrapping_add(stack))?;
        self.access(true, 10, 15, 0, 8)?;
        if self.named_.darwin {
            return Ok(());
        }
        self.frame_address(10, self.variadic_area_.wrapping_add(64))?;
        self.access(true, 10, 15, 8, 8)?;
        self.constant(
            10,
            u64::from(self.named_.general.wrapping_sub(8).wrapping_mul(8)),
        )?;
        self.access(true, 10, 15, 24, 4)?;
        if self.general_regs_only_ {
            self.access(true, 31, 15, 16, 8)?;
            self.access(true, 31, 15, 28, 4)?;
        } else {
            self.frame_address(10, self.variadic_area_.wrapping_add(192))?;
            self.access(true, 10, 15, 16, 8)?;
            self.constant(
                10,
                u64::from(self.named_.simd.wrapping_sub(8).wrapping_mul(16)),
            )?;
            self.access(true, 10, 15, 28, 4)?;
        }
        Ok(())
    }

    fn read_variadic_value(
        &mut self,
        inst: &Instruction,
        arg: &Argument,
        stacked: bool,
    ) -> Result<(), Error> {
        let r#type = inst.r#type;
        if !memory_value(r#type) {
            self.access(false, 9, 11, 0, storage_bytes(r#type) as u32)?;
            return self.save(9, inst.result, false);
        }
        if r#type.kind() == TypeKind::V128 {
            self.out_.emit(Op::LdrQ, 16, 11, 0, 0)?;
            return self.save_vector(16, inst.result);
        }
        self.home_address(10, inst.result)?;
        if arg.indirect {
            self.access(false, 11, 11, 0, 8)?;
        }
        if !stacked && arg.bank == Bank::Simd && arg.pieces > 1 && arg.piece_bytes < 16 {
            for i in 0..arg.pieces {
                self.access(false, 9, 11, i * 16, arg.piece_bytes)?;
                self.access(true, 9, 10, i * arg.piece_bytes, arg.piece_bytes)?;
            }
        } else {
            self.copy_bytes(10, 11, storage_bytes(r#type))?;
        }
        Ok(())
    }

    fn stack_va_arg(
        &mut self,
        inst: &Instruction,
        arg: &Argument,
        aligned: bool,
    ) -> Result<(), Error> {
        self.access(false, 11, 15, 0, 8)?;
        if aligned {
            self.out_.emit(Op::AddI, 11, 11, 0, 15 << 10)?;
            self.constant(9, !15)?;
            self.out_.emit(Op::And, 11, 11, 9, 0)?;
        }
        self.constant(
            9,
            if arg.indirect {
                8
            } else {
                storage_bytes(inst.r#type).wrapping_add(7) & !7
            },
        )?;
        self.out_.emit(Op::Add, 9, 11, 9, 0)?;
        self.access(true, 9, 15, 0, 8)?;
        self.read_variadic_value(inst, arg, true)
    }

    pub(super) fn emit_va_arg(&mut self, inst: &Instruction) -> Result<(), Error> {
        let arg = classify(inst.r#type, argument_shape(self.body_, inst, 0))?;
        let simd = arg.bank == Bank::Simd;
        if self.general_regs_only_ && simd {
            return Err(AArch64Error::new(&ByteString::from_bytes(
                b"-mgeneral-regs-only cannot read a SIMD variadic argument",
            )?)?
            .into());
        }
        let offs = if simd { 28 } else { 24 };
        let aligned = !arg.indirect && data_alignment(inst.r#type) > 8;
        self.value(15, inst.ops[0], self.program_.pointer_type())?;
        if self.named_.darwin {
            return self.stack_va_arg(inst, &arg, aligned);
        }
        let stacked = self.out_.labels.len() as u32;
        let done = stacked.wrapping_add(1);
        vector::resize(&mut self.out_.labels, done.wrapping_add(1) as usize, 0)?;
        self.access(false, 9, 15, offs, 4)?;
        self.extend(9, 32, true)?;
        self.out_.emit(Op::Subs, 31, 9, 31, 0)?;
        self.out_
            .reference(Op::BCond, Fixup::Block, stacked, 10, 0)?;
        if !simd && aligned {
            self.out_.emit(Op::AddI, 9, 9, 0, 15 << 10)?;
            self.constant(10, !15)?;
            self.out_.emit(Op::And, 9, 9, 10, 0)?;
        }
        self.out_.emit(
            Op::AddI,
            10,
            9,
            0,
            (arg.pieces * if simd { 16 } else { 8 }) << 10,
        )?;
        self.access(true, 10, 15, offs, 4)?;
        self.out_.emit(Op::Subs, 31, 10, 31, 0)?;
        self.out_
            .reference(Op::BCond, Fixup::Block, stacked, 12, 0)?;
        self.access(false, 11, 15, if simd { 16 } else { 8 }, 8)?;
        self.out_.emit(Op::Add, 11, 11, 9, 0)?;
        self.read_variadic_value(inst, &arg, false)?;
        self.out_.reference(Op::B, Fixup::Block, done, 0, 0)?;
        self.out_.bind(stacked);
        self.stack_va_arg(inst, &arg, aligned)?;
        self.out_.bind(done);
        Ok(())
    }
}
