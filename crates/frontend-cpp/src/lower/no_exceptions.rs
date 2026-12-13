//! Translation of dev/src/lower/no_exceptions.cpp.
#![forbid(unsafe_code)]
use super::function_ir_cpp::unlink_after;
use super::lowir_instruction_h::{SymbolId, kNoId};
use super::lowir_model_h::is_eh_marker;
use super::lowir_program_h::FunctionBody;
use super::program_lowering_h::ProgramLowering;
use crate::compat::BadAlloc;

impl ProgramLowering<'_> {
    #[inline(never)]
    pub(super) fn remove_exception_regions(&self, symbol: SymbolId) -> Result<(), BadAlloc> {
        self.program_.remove_exception_regions(symbol)
    }
}

#[inline(never)]
pub(super) fn unlink_exception_markers(body: &mut FunctionBody) -> bool {
    let mut changed = false;
    for layout_index in 0..body.layout.len() {
        let block = body.layout[layout_index];
        let mut previous = kNoId;
        let mut instruction = body.blocks[block as usize].first;
        while instruction != kNoId {
            let next = body.instructions[instruction as usize].next;
            if is_eh_marker(body.instructions[instruction as usize].op) {
                unlink_after(body, block, previous, instruction);
                changed = true;
            } else {
                previous = instruction;
            }
            instruction = next;
        }
    }
    changed && body.code_labels.is_empty()
}
