//! Translation of dev/src/aarch64/exception.cpp.
use super::aarch64_error_h::AArch64Error;
use super::aarch64_mir_h::{Fixup, FrameRule, Op};
use super::aarch64_selector_h::{AssemblyPad, Selector};
use super::allocation_cpp::Error;
use super::lowir_instruction_h::{BlockId, Instruction, kNoId};
use super::lowir_types_h::Opcode;
use super::machine_exception_analysis_h::{Error as AnalysisError, ExceptionAnalysis};
use super::machine_exception_layout_h::{ExceptionLayout, analyze_exception_layout};
use super::machine_exception_tables_h::ExceptionCallSite;
use crate::compat::{BadAlloc, byte_string::ByteString, owned::Owned, vector};

impl Selector<'_> {
    pub(super) fn prepare_exceptions(&mut self) -> Result<(), Error> {
        self.out_
            .exceptions
            .reset(Some(Owned::try_new_with::<BadAlloc>(|| {
                Ok(ExceptionLayout::default())
            })?));
        let plan = self.out_.exceptions.get_mut().unwrap();
        match analyze_exception_layout(self.program_, self.symbol_, plan, false) {
            Ok(()) => {}
            Err(AnalysisError::Exception(error)) => {
                return Err(AArch64Error::new(&ByteString::from_bytes(
                    error.0.what().to_bytes(),
                )?)?
                .into());
            }
            Err(AnalysisError::Allocation(error)) => return Err(error.into()),
            Err(AnalysisError::String(error)) => return Err(error.into()),
        }
        self.exception_slot_ = self.reserve(24, 8)?;
        let plan = self.out_.exceptions.get().unwrap();
        let landings = plan.tables.landings.len();
        vector::assign(&mut self.out_.pads, landings, kNoId)?;
        vector::assign(&mut self.selectors_, landings, kNoId)?;
        for i in 0..landings {
            let b = plan.layout_of[plan.landing_blocks[i] as usize];
            if plan.analysis.eh_selects(b, i as u32) {
                self.selectors_[i] = self.out_.labels.len() as u32;
                vector::push(&mut self.out_.labels, kNoId)?;
            }
        }
        Ok(())
    }

    pub(super) fn site(&self, inst: &Instruction) -> u32 {
        if self.out_.exceptions.is_null() {
            return 0;
        }
        // The source instruction is a member of body_.instructions. Address
        // arithmetic preserves that index without taking an offset on raw pointers.
        let address = std::ptr::from_ref(inst).addr();
        let index = address.wrapping_sub(self.body_.instructions.as_ptr().addr())
            / std::mem::size_of::<Instruction>();
        let plan = self.out_.exceptions.get().unwrap();
        plan.analysis.eh_sites_[index]
    }

    pub(super) fn record_call(&mut self, inst: &Instruction) -> Result<(), BadAlloc> {
        if !self.out_.exceptions.is_null() {
            let end = (self.out_.code.len() as u32).wrapping_mul(4);
            let landing = self.site(inst);
            vector::push(
                &mut self.out_.sites,
                ExceptionCallSite {
                    begin: end.wrapping_sub(4),
                    end,
                    landing,
                    args: 0,
                },
            )?;
        }
        Ok(())
    }

    pub(super) fn assembly_call(&mut self, inst: &Instruction, depth: u32) -> Result<(), BadAlloc> {
        if self.out_.exceptions.is_null() {
            return Ok(());
        }
        let mut landing = self.site(inst);
        if landing != 0 && depth != 0 {
            let mut index = 0;
            while index < self.assembly_pads_.len()
                && (self.assembly_pads_[index].landing != landing
                    || self.assembly_pads_[index].depth != depth)
            {
                index += 1;
            }
            if index == self.assembly_pads_.len() {
                let landings = &mut self.out_.exceptions.get_mut().unwrap().tables.landings;
                let original = landings[(landing - 1) as usize];
                let pad = landings.len() as u32;
                vector::push(landings, original)?;
                vector::push(
                    &mut self.assembly_pads_,
                    AssemblyPad {
                        landing,
                        depth,
                        index: pad,
                    },
                )?;
                vector::push(&mut self.out_.pads, kNoId)?;
            }
            landing = self.assembly_pads_[index].index + 1;
        }
        let begin = (self.out_.code.len() as u32).wrapping_mul(4);
        vector::push(
            &mut self.out_.sites,
            ExceptionCallSite {
                begin,
                end: begin.wrapping_add(4),
                landing,
                args: 0,
            },
        )?;
        Ok(())
    }

    pub(super) fn assembly_pads(&mut self) -> Result<(), BadAlloc> {
        for index in 0..self.assembly_pads_.len() {
            let pad = self.assembly_pads_[index];
            self.out_.pads[pad.index as usize] = (self.out_.code.len() as u32).wrapping_mul(4);
            if !self.dynamic_stack_ {
                self.out_
                    .frame_rule(FrameRule::Offset, 31, self.frame_.wrapping_add(pad.depth))?;
            }
            self.base_address(31, 31, pad.depth, 0)?;
            if !self.dynamic_stack_ {
                self.out_.frame_rule(FrameRule::Offset, 31, self.frame_)?;
            }
            let target = self.out_.labels.len() as u32;
            let pc = self.out_.pads[(pad.landing - 1) as usize] / 4;
            vector::push(&mut self.out_.labels, pc)?;
            self.out_.reference(Op::B, Fixup::Block, target, 0, 0)?;
        }
        Ok(())
    }

    pub(super) fn landing(&mut self, block: BlockId) -> Result<(), Error> {
        let plan = self.out_.exceptions.get().unwrap();
        let b = plan.layout_of[block as usize];
        let index = plan.analysis.eh_landing_index_[b as usize];
        if index == kNoId {
            return Ok(());
        }
        let index = index as usize;
        self.out_.pads[index] = (self.out_.code.len() as u32).wrapping_mul(4);
        self.access(true, 0, self.frame_base(), self.exception_slot_, 8)?;
        self.extend(1, 32, true)?;
        self.access(
            true,
            1,
            self.frame_base(),
            self.exception_slot_.wrapping_add(16),
            8,
        )?;
        if self.selectors_[index] == kNoId
            || self.out_.exceptions.get().unwrap().analysis.eh_translate_[index] == 0
        {
            self.access(
                true,
                1,
                self.frame_base(),
                self.exception_slot_.wrapping_add(8),
                8,
            )?;
        }
        if self.selectors_[index] == kNoId {
            return Ok(());
        }
        if self.out_.exceptions.get().unwrap().analysis.eh_translate_[index] == 0 {
            self.out_.reference(Op::B, Fixup::Block, block, 0, 0)?;
        }
        self.out_.bind(self.selectors_[index]);
        self.access(
            false,
            10,
            self.frame_base(),
            self.exception_slot_.wrapping_add(16),
            8,
        )?;
        self.constant(9, 0)?;
        let count = self.out_.exceptions.get().unwrap().tables.landings[index].map_count;
        for k in (0..count).rev() {
            let tables = &self.out_.exceptions.get().unwrap().tables;
            let pos = tables.landings[index]
                .map_first
                .wrapping_add(k.wrapping_mul(2)) as usize;
            self.constant(11, tables.map[pos] as u64)?;
            self.out_.emit(Op::Subs, 31, 10, 11, 0)?;
            let value = self.out_.exceptions.get().unwrap().tables.map[pos + 1];
            self.constant(11, value as u64)?;
            self.out_.emit(Op::Csel, 9, 11, 9, 0)?;
        }
        self.access(
            true,
            9,
            self.frame_base(),
            self.exception_slot_.wrapping_add(8),
            8,
        )
    }

    pub(super) fn exception_value(&mut self, inst: &Instruction) -> Result<(), Error> {
        self.access(
            false,
            9,
            self.frame_base(),
            self.exception_slot_
                .wrapping_add(if inst.op == Opcode::Exception { 0 } else { 8 }),
            8,
        )?;
        self.save(9, inst.result, false)
    }

    pub(super) fn resume(&mut self, site: u32) -> Result<(), Error> {
        if site == 0 || site == ExceptionAnalysis::kResumeTerminal {
            self.access(false, 0, self.frame_base(), self.exception_slot_, 8)?;
            self.out_.needs_resume = true;
            self.out_.reference(Op::Bl, Fixup::Resume, 0, 0, 0)?;
            let end = (self.out_.code.len() as u32).wrapping_mul(4);
            vector::push(
                &mut self.out_.sites,
                ExceptionCallSite {
                    begin: end.wrapping_sub(4),
                    end,
                    landing: 0,
                    args: 0,
                },
            )?;
            self.out_.emit(Op::Brk, 0, 0, 0, 0)?;
            return Ok(());
        }
        let plan = self.out_.exceptions.get().unwrap();
        let index = plan.analysis.eh_landing_index_[(site - 1) as usize];
        let selector = if index == kNoId {
            kNoId
        } else {
            self.selectors_[index as usize]
        };
        self.out_.reference(
            Op::B,
            Fixup::Block,
            if selector == kNoId {
                self.body_.layout[(site - 1) as usize]
            } else {
                selector
            },
            0,
            0,
        )?;
        Ok(())
    }
}
