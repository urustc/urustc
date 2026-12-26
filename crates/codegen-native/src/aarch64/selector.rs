//! Frame, exception, placement and edge-query state.
use super::aarch64_abi_h::{Argument, Arguments};
use super::aarch64_mir_h::{BitTest, BranchEstimate, Function, Op};
use super::aarch64_shrink_wrap_h::FrameCode;
use super::aarch64_words::{Word, Words};
use super::lowir_instruction_h::{Instruction, Value};
use super::lowir_program_h::{FunctionBody, Program, Signature};
use super::lowir_types_h::{Type, ValueKind};
use super::machine_exception_layout_h::ExceptionLayout;
use super::native_asm_environment_h::AssemblyEnvironment;
use super::phi_inputs_h::PhiInputs;

pub struct Selector<'a> {
    // Reverse the C++ member order to preserve teardown of the owned vectors.
    pub(super) frame_code_: FrameCode,
    pub(super) phi_area_: u32,
    pub(super) frame_: u32,
    pub(super) result_pointer_: u32,
    pub(super) result_slot_: u32,
    pub(super) variadic_area_: u32,
    pub(super) frame_pointer_: u32,
    pub(super) tls_vectors_: u32,
    pub(super) named_: Arguments,
    pub(super) result_: Argument,
    pub(super) call_indices_: Vec<u32>,
    pub(super) calls_: Vec<CallLayout>,
    pub(super) deferred_edges_: Vec<DeferredEdge>,
    pub(super) exit_done_: u32,
    pub(super) exit_moves_: Vec<u8>,
    pub(super) forwarded_: Vec<u32>,
    pub(super) entry_moves_: Vec<u32>,
    pub(super) frame_phi_blocks_: Vec<u32>,
    pub(super) snapshot_edges_: Vec<(u32, u32)>,
    pub(super) increments_: Vec<u8>,
    pub(super) spill_homes_: Vec<u8>,
    pub(super) loose_: Vec<u8>,
    pub(super) entry_elided_: Vec<u32>,
    pub(super) bit_tests_: Vec<BitTest>,
    pub(super) aliases_: Vec<u32>,
    pub(super) entry_regs_: Vec<u32>,
    pub(super) phis_: PhiInputs,
    pub(super) preserved_fp_: Vec<(u32, u32)>,
    pub(super) preserved_: Vec<(u32, u32)>,
    pub(super) call_result_slots_: Vec<u32>,
    pub(super) uses_: Vec<u32>,
    /// Instructions that need no code, known without optimization only.
    pub(super) unused_: Vec<bool>,
    /// What passes through the code as one `i128` and is two words, known
    /// with optimization only.
    pub(super) words_: Words,
    pub(super) vectors_: Vec<u32>,
    pub(super) registers_: Vec<u32>,
    pub(super) homes_: Vec<u32>,
    pub(super) slots_: Vec<u32>,
    pub(super) outgoing_: u32,
    pub(super) fallthrough_: u32,
    pub(super) stack_pair_: bool,
    pub(super) dynamic_stack_: bool,
    pub(super) leaf_registers_: &'a [u32],
    pub(super) assembly_identity_: u32,
    pub(super) assembly_: Option<&'a mut AssemblyEnvironment>,
    pub(super) assembly_unavailable_: u64,
    pub(super) has_fused_multiply_add_: bool,
    pub(super) general_regs_only_: bool,
    pub(super) loaded_: bool,
    pub(super) movable_: bool,
    pub(super) free_x18_: bool,
    pub(super) contract_float_: bool,
    pub(super) minimize_size_: bool,
    pub(super) pic_: bool,
    pub(super) level_: i32,
    pub(super) out_: &'a mut Function,
    pub(super) signature_: &'a Signature,
    pub(super) body_: &'a FunctionBody,
    pub(super) exception_slot_: u32,
    pub(super) assembly_pads_: Vec<AssemblyPad>,
    pub(super) selectors_: Vec<u32>,
    pub(super) symbol_: u32,
    pub(super) program_: &'a Program,
    pub(super) remat_slots_: Vec<u32>,
    pub(super) simd_call_spills_: Vec<u32>,
    pub(super) argument_spills_: Vec<u32>,
    pub(super) held_divisions_: Vec<(u32, u32)>,
    pub(super) held_constants_: Vec<HeldConstant>,
    pub(super) word_accesses_: Vec<u8>,
    pub(super) parameter_words_: Vec<u8>,
    pub(super) object_words_: Vec<u8>,
    pub(super) block_weights_: Vec<u64>,
    pub(super) branch_estimates_: Vec<BranchEstimate>,
    pub(super) block_frequency_: Vec<u64>,
    pub(super) result_reg_: u32,
    pub(super) slot_mentions_: Vec<u32>,
}

#[derive(Clone, Copy)]
pub(super) struct AssemblyPad {
    pub(super) landing: u32,
    pub(super) depth: u32,
    pub(super) index: u32,
}

pub(super) struct EntryGuard {
    pub(super) reg: u32,
    pub(super) bytes: u32,
    pub(super) offset: u32,
    pub(super) bits: u32,
    pub(super) literal: u32,
    pub(super) equal: bool,
}

pub(super) struct HeldConstant {
    pub(super) block: u32,
    pub(super) reg: u32,
    pub(super) value: u64,
}

#[derive(Clone, Copy)]
pub(super) struct CallRegisters {
    pub(super) allowed: u8,
    pub(super) preferred: u8,
}

#[derive(Clone, Copy)]
pub(super) struct DeferredEdge {
    pub(super) from: u32,
    pub(super) to: u32,
    pub(super) label: u32,
}

pub(super) struct CallLayout {
    // Field order preserves C++ reverse member destruction.
    pub(super) copies: Vec<u32>,
    pub(super) types: Vec<Type>,
    pub(super) args: Vec<Argument>,
    /// The source of each argument where words take the place of an `i128`,
    /// and otherwise nothing: the arguments are the operands of the call.
    pub(super) sources: Vec<Source>,
    pub(super) size: u32,
    pub(super) parallel: bool,
    pub(super) tail: bool,
    pub(super) block: u32,
    pub(super) saved_args: u16,
    pub(super) preserved_callers: u32,
    pub(super) saved_simd: u32,
    /// The instruction that takes the call's place.
    pub(super) convert: Option<Op>,
}

/// What an argument of a call is loaded from.
#[derive(Clone, Copy)]
pub(super) enum Source {
    Operand(Value),
    Constant(u64),
}

impl From<Word> for Source {
    fn from(word: Word) -> Self {
        match word {
            Word::Constant(bits) => Self::Constant(bits),
            Word::Temp(temp) => Self::Operand(Value::temp(temp)),
        }
    }
}

impl CallLayout {
    /// The source of argument `i` of the call `inst`.
    pub(super) fn source(&self, body: &FunctionBody, inst: &Instruction, i: usize) -> Source {
        match self.sources.get(i) {
            Some(&source) => source,
            None => Source::Operand(body.operands[inst.extra_first as usize + i]),
        }
    }
}

impl Selector<'_> {
    pub(super) fn frame_base(&self) -> u32 {
        if self.dynamic_stack_ { 28 } else { 31 }
    }

    pub(super) fn frame_address(
        &mut self,
        reg: u32,
        offset: u32,
    ) -> Result<(), crate::compat::BadAlloc> {
        self.base_address(reg, self.frame_base(), offset, 1)
    }

    pub(super) fn loose(&self, temp: u32) -> bool {
        !self.loose_.is_empty() && self.loose_[temp as usize] != 0
    }

    pub(super) fn rematerialized(&self, id: u32) -> bool {
        !self.remat_slots_.is_empty() && self.remat_slots_[id as usize] != u32::MAX
    }

    pub(super) fn chosen_increment(&self, v: Value) -> bool {
        v.is(ValueKind::Temp)
            && !self.increments_.is_empty()
            && self.increments_[v.index as usize] != 0
    }

    pub(super) fn forwarded(&self, block: u32) -> bool {
        !self.forwarded_.is_empty() && self.forwarded_[block as usize] != u32::MAX
    }
}

// Split the selector borrow for the C++ lambdas capturing this. The query
// group mutates the original phi cache while placement writes both outputs.
pub(super) struct EdgeQueries<'a> {
    pub(super) body_: &'a FunctionBody,
    pub(super) exceptions: Option<&'a ExceptionLayout>,
    pub(super) level_: i32,
    pub(super) homes_: &'a [u32],
    pub(super) registers_: &'a [u32],
    pub(super) vectors_: &'a [u32],
    pub(super) call_result_slots_: &'a [u32],
    pub(super) phis_: &'a mut PhiInputs,
    pub(super) entry_regs_: &'a [u32],
    pub(super) entry_moves_: &'a [u32],
    pub(super) exit_moves_: &'a [u8],
    pub(super) remat_slots_: &'a [u32],
}

impl EdgeQueries<'_> {
    pub(super) fn rematerialized(&self, id: u32) -> bool {
        !self.remat_slots_.is_empty() && self.remat_slots_[id as usize] != u32::MAX
    }
}
