//! Translation of dev/src/native/select/host_eh_tables.cpp.
use super::allocation_cpp::Error;
use super::function_selector_h::{FunctionSelector, Selecting};
use super::lowir_instruction_h::kNoId;
use super::lowir_program_h::own_name_block;
use super::lowir_types_h::TypeKind;
use super::mir_h::{Op, Operand};
impl<'q> Selecting<'q> {
    pub fn emit_landing_pad(&mut self, b: u32) -> Result<(), Error> {
        {
            self.state_.location_ = 0;
            let index = self.state_.eh_.eh_landing_index_[b as usize];
            let slot = self.output().eh.slot;
            let translate = self.state_.eh_.eh_translate_[index as usize] != 0;
            if self.state_.pad_mir_[b as usize] != kNoId {
                let name = own_name_block(
                    &(&self.body().blocks)[self.state_.blocks_[b as usize].id as usize],
                );
                crate::compat::cpp_try!(self.begin_mir_block(name, kNoId, kNoId));
                self.out().blocks.last_mut().unwrap().landing = true;
                let raw = self.state_.eh_.eh_raw_;
                let pad = crate::compat::cpp_try!(self.emit2(
                    Op::Landing,
                    TypeKind::Void,
                    Operand::make_frame(slot),
                    Operand::make_frame(slot.wrapping_add(if raw { 16 } else { 8 })),
                ));
                if raw && !translate {
                    pad.ops[2] = Operand::make_frame(slot.wrapping_add(8));
                    pad.nops = 3;
                }
                crate::compat::cpp_try!(self.emit1(
                    Op::Jmp,
                    TypeKind::Void,
                    Operand::make_label(if translate {
                        self.state_.select_mir_[b as usize]
                    } else {
                        self.state_.blocks_[b as usize].mir
                    }),
                ));
                self.end_mir_block();
            }
            if self.state_.select_mir_[b as usize] == kNoId {
                return Ok(());
            }
            let name =
                own_name_block(&(&self.body().blocks)[self.state_.blocks_[b as usize].id as usize]);
            crate::compat::cpp_try!(self.begin_mir_block(name, kNoId, kNoId));
            self.out().blocks.last_mut().unwrap().landing = true;
            crate::compat::cpp_try!(self.emit2(
                Op::EhSelect,
                TypeKind::Void,
                Operand::make_frame(slot.wrapping_add(8)),
                Operand::make_frame(slot.wrapping_add(16)),
            ))
            .aux = index;
            crate::compat::cpp_try!(self.emit1(
                Op::Jmp,
                TypeKind::Void,
                Operand::make_label(self.state_.blocks_[b as usize].mir),
            ));
            self.end_mir_block();
            Ok(())
        }
    }
}
