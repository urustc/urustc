use crate::assembler_h::{AssemblerCore, CodeString, NoCode, kNoLabel};
use crate::code_location_h::CodeLocation;
use crate::compat::threads::Threads;
use crate::image_h::Image;
use crate::mir_h::{EhModel, Function};
use crate::native_asm_inline_module_h::InlineModuleLocation;
use crate::registers_h::Reg;
use crate::registers_h::{R10, R11, RBX, RDI};
use crate::target_model_h::is_i386;
use crate::telemetry_h::Counter;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeSymbols {
    pub eh_dispatch: u32,
    pub eh_uncaught: u32,
    pub eh_top: u32,
    pub eh_payload: u32,
    pub eh_selector: u32,
    pub eh_catch: u32,
    pub unwind_resume: u32,
    pub i386_got: u32,
    pub indirect_thunk_base: u32,
    pub tlv_lookup: u32,
    pub wide_division: [u32; 4],
    pub float_conversion: [u32; 12],
}

impl Default for RuntimeSymbols {
    fn default() -> Self {
        Self {
            eh_dispatch: 0,
            eh_uncaught: 0,
            eh_top: 0,
            eh_payload: 0,
            eh_selector: 0,
            eh_catch: 0,
            unwind_resume: 0,
            i386_got: kNoLabel,
            indirect_thunk_base: 0,
            tlv_lookup: 0,
            wide_division: [0; 4],
            float_conversion: [0; 12],
        }
    }
}

// Preserve the C++ nested record scope separately from FunctionEmitter's records.
pub mod unwind_facts {
    use crate::registers_h::Reg;

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Save {
        pub end: u32,
        pub reg: Reg,
        pub offset: i32,
    }
    pub use crate::machine_exception_tables_h::ExceptionCallSite as CallSite;
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Epilogue {
        pub leave_end: u32,
        pub ret_end: u32,
        pub thunk_capture: u32,
        pub pop_end: [u32; 13],
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Prologue {
        pub start: u32,
        pub reserve_end: u32,
        pub save_end: [u32; 13],
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Adjust {
        pub end: u32,
        pub args: u32,
    }
}

#[repr(C)]
#[derive(Default)]
pub struct UnwindFacts {
    pub push_end: u32,
    pub frame_end: u32,
    pub frameless: bool,
    pub cold_entry: bool,
    pub reserve: u32,
    pub reserve_end: u32,
    pub saves: Vec<unwind_facts::Save>,
    pub leave_end: u32,
    pub ret_end: u32,
    pub pop_end: [u32; 13],
    pub returns: Vec<unwind_facts::Epilogue>,
    pub prologues: Vec<unwind_facts::Prologue>,
    pub adjusts: Vec<unwind_facts::Adjust>,
    pub size: u32,
    pub calls: Vec<unwind_facts::CallSite>,
    pub pads: Vec<u32>,
}
impl Drop for UnwindFacts {
    fn drop(&mut self) {
        // C++ implicit destruction visits the vector members in reverse order.
        drop(std::mem::take(&mut self.pads));
        drop(std::mem::take(&mut self.calls));
        drop(std::mem::take(&mut self.adjusts));
        drop(std::mem::take(&mut self.prologues));
        drop(std::mem::take(&mut self.returns));
        drop(std::mem::take(&mut self.saves));
    }
}

#[repr(C)]
#[derive(Default)]
pub struct EmitStats {
    pub code_bytes: Counter,
    pub returns: Counter,
    pub tail_jumps: Counter,
    pub short_branches: Counter,
    pub long_branches: Counter,
    pub fixups: Counter,
    pub scratch_carried_reloads: Counter,
}

pub(crate) mod function_emitter {
    use crate::registers_h::Reg;

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Carry {
        pub offset: i32,
        pub reg: Reg,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct PendingTable {
        pub label: u32,
        pub first: u32,
        pub count: u32,
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IndirectBranch {
    Keep,
    ExternalThunk,
    InlineThunk,
}

#[derive(Clone, Copy)]
pub struct X86CodeOptions {
    pub sse2: bool,
    pub x87: bool,
    pub x87_return: bool,
    pub jump_tables: bool,
    pub kernel_model: bool,
    /// The object may be in a library loaded while the program runs, whose
    /// thread-local storage has no fixed distance from the thread pointer:
    /// reach every thread-local global by its descriptor. A linker makes
    /// the access of a program's own storage direct again.
    pub tls_descriptors: bool,
    pub unwind_tables: bool,
    pub indirect_branch: IndirectBranch,
    pub indirect_register_only: bool,
    pub indirect_thunk_cs_prefix: bool,
    pub assembly_text: bool,
    pub regparm: u8,
    pub stack_alignment: u8,
    pub code16gcc: bool,
    pub split_cold_blocks: bool,
    pub rodata_jump_tables: bool,
    pub data_sections: bool,
    /// The threads that may select functions; the code does not depend on it.
    pub threads: Threads,
}

impl Default for X86CodeOptions {
    fn default() -> Self {
        Self {
            sse2: true,
            x87: true,
            x87_return: true,
            jump_tables: true,
            kernel_model: false,
            tls_descriptors: false,
            unwind_tables: true,
            indirect_branch: IndirectBranch::Keep,
            indirect_register_only: false,
            indirect_thunk_cs_prefix: false,
            assembly_text: false,
            regparm: 0,
            stack_alignment: 16,
            code16gcc: false,
            split_cold_blocks: false,
            rodata_jump_tables: false,
            data_sections: false,
            threads: Threads::ONE,
        }
    }
}

// External identities (Image, RuntimeSymbols, EmitStats,
// Function) are borrowed for each emission demand by `Emitting<'q>`, which
// temporarily moves `asm_`'s reusable buffers over `&'q mut Image` and moves
// them back on drop.
//
// Scalar default member initializers are recorded beside their fields; the
// constructor must apply them.
#[repr(C)]
pub struct FunctionEmitter {
    pub(crate) locations_: Vec<CodeLocation>,
    pub(crate) inline_modules_: Vec<InlineModuleLocation>,
    pub(crate) asm_: AssemblerCore<NoCode>,
    pub(crate) labels_: Vec<u32>,
    pub(crate) epilogue_: u32,     // 0
    pub(crate) base_: u64,         // 0
    pub(crate) eh_model_: EhModel, // Course
    pub(crate) red_zone_: bool,    // true
    pub(crate) code_options_: X86CodeOptions,
    pub(crate) unwind_: UnwindFacts,
    pub(crate) terminal_: u32,         // 0
    pub(crate) dynamic_stack_: bool,   // false
    pub(crate) omit_fp_: bool,         // false
    pub(crate) v128_int_domain_: bool, // false
    pub(crate) calls_out_: bool,       // false
    pub(crate) flags_run_: FlagsRun,
    pub(crate) save_shift_: i32,     // 0
    pub(crate) frame_top_: i32,      // 0
    pub(crate) rsp_shift_: i32,      // 0
    pub(crate) terminal_used_: bool, // false
    pub(crate) short_: Vec<u8>,
    pub(crate) branch_offset_: Vec<i32>,
    pub(crate) branch_label_: Vec<u32>,
    pub(crate) branch_conditional_: Vec<u8>,
    pub(crate) relax_target_: Vec<i32>,
    pub(crate) relax_saved_: Vec<i64>,
    pub(crate) relax_pass_: bool, // false
    pub(crate) block_start_: Vec<i32>,
    pub(crate) loop_heads_: Vec<i32>,
    pub(crate) loop_near_: Vec<u32>,
    pub(crate) loop_last_: Vec<u32>,
    pub(crate) loop_padded_: Vec<u8>,
    pub(crate) relax_pads_: Vec<i64>,
    pub(crate) loop_limit_: Vec<u8>,
    pub(crate) loop_counted_: Vec<u8>,
    pub(crate) loop_barriers_: Vec<i32>,
    pub(crate) loop_bytes_: Vec<i32>,
    pub(crate) code_window_: u32, // 1
    pub(crate) current_: u32,     // 0
    pub(crate) bulk_: Reg,        // kNoReg; cached for the current function
    pub(crate) block_first_: u32, // 0
    pub(crate) inst_index_: u32,  // 0
    pub(crate) carries_: Vec<function_emitter::Carry>,
    pub(crate) temp_homes_: Vec<i32>,
    pub(crate) pending_copy_: Reg,    // kNoReg
    pub(crate) scratch_imm_reg_: Reg, // kNoReg
    pub(crate) scratch_imm_val_: i64, // 0
    pub(crate) next_emitted_: Vec<u32>,
    pub(crate) chain_end_: Vec<u32>,
    pub(crate) chain_: Vec<u32>,
    pub(crate) tables_: Vec<function_emitter::PendingTable>,
    pub(crate) split_cold_for_fn_: bool,
    pub(crate) split_active_: bool,
    pub(crate) split_cold_pass_: bool,
    pub(crate) rodata_tables_active_: bool,
    pub(crate) split_block_: u32,
    pub(crate) hot_local_sym_: u32,
    pub(crate) cold_sym_: u32,
    pub(crate) cold_start_: u64,
    pub(crate) cold_end_: u64,
    pub(crate) cold_unwind_: UnwindFacts,
    pub(crate) hot_block_offsets_: Vec<u64>,
    pub(crate) cold_block_offsets_: Vec<u64>,
    pub(crate) hot_to_cold_fixups_: Vec<(usize, u32)>,
    pub(crate) table_syms_: Vec<u32>,
    pub(crate) table_cursor_: usize,
    pub(crate) rodata_tables_: Vec<function_emitter::PendingTable>,
    pub(crate) label_block_: Vec<u32>,
}

/// The answer of the last [`Emitting::flags_read_after`]: it holds for each
/// instruction from `from` to `to`, the one that decided it.
#[derive(Clone, Copy, Default)]
pub(crate) struct FlagsRun {
    pub(crate) from: usize,
    pub(crate) to: usize,
    pub(crate) read: bool,
}

/// The FunctionEmitter while it emits one Function for `'q`. `begin` moves
/// the persistent assembler's buffers into `asm_` over `image`, and `Drop`
/// moves them back when emission finishes.
pub struct Emitting<'q> {
    pub(crate) asm_: AssemblerCore<&'q mut Image>,
    pub(crate) emitter_: &'q mut FunctionEmitter,
    pub(crate) function_: &'q Function,
    pub(crate) runtime_: &'q RuntimeSymbols,
    pub(crate) stats_: &'q mut EmitStats,
}

impl Emitting<'_> {
    #[inline(always)]
    pub(crate) fn i386(&self) -> bool {
        self.asm_.word_mode() < 64
    }
    #[inline(always)]
    pub(crate) fn select_scratch(&self) -> Reg {
        if self.i386() { RBX } else { R10 }
    }
    #[inline(always)]
    pub(crate) fn emit_scratch(&self) -> Reg {
        if self.i386() { RDI } else { R11 }
    }
}

impl FunctionEmitter {
    pub fn set_eh_model(&mut self, model: EhModel) {
        self.eh_model_ = model;
    }
    pub fn set_red_zone(&mut self, enabled: bool) {
        self.red_zone_ = enabled;
    }
    pub fn set_split_cold_for_fn(&mut self, enabled: bool) {
        self.split_cold_for_fn_ = enabled;
    }
    pub fn hot_local_symbol(&self) -> u32 {
        self.hot_local_sym_
    }
    pub fn cold_fragment_bounds(&self) -> Option<(u32, u64, u64)> {
        if self.cold_sym_ != crate::lowir_instruction_h::kNoId {
            Some((self.cold_sym_, self.cold_start_, self.cold_end_))
        } else {
            None
        }
    }
    pub fn take_cold_unwind(&mut self) -> UnwindFacts {
        std::mem::take(&mut self.cold_unwind_)
    }
    pub fn restore_cold_unwind(&mut self, facts: UnwindFacts) {
        self.cold_unwind_ = facts;
    }
    // The source reads the target of its bound image; here the image is
    // passed (see the emission inputs).
    pub fn set_code_options(&mut self, image: &Image, options: X86CodeOptions) {
        self.code_options_ = options;
        self.asm_.record_strings(options.assembly_text);
        if is_i386(image.target) {
            self.asm_
                .set_word_mode(if options.code16gcc { 16 } else { 32 });
        }
    }
    pub fn assembly_strings(&self) -> &[CodeString] {
        self.asm_.strings()
    }
    pub fn inline_modules(&self) -> &[InlineModuleLocation] {
        &self.inline_modules_
    }
    pub fn unwind(&self) -> &UnwindFacts {
        &self.unwind_
    }
    pub fn locations(&self) -> &Vec<CodeLocation> {
        &self.locations_
    }
}
