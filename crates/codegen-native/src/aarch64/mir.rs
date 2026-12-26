use super::aarch64_link_h as relocation;
pub use super::aarch64_opcodes_h::Op;
use super::lowir_instruction_h::{SymbolId, kNoId};
use super::machine_exception_layout_h::ExceptionLayout;
use super::machine_exception_tables_h::ExceptionCallSite;
use super::native_asm_inline_module_h::InlineAssemblyModule;
use crate::compat::{
    byte_string::ByteString, nullable_owned::NullableOwned, shared::InplaceShared,
};

pub use super::aarch64_assembly_cpp::{emit_file_assembly, prepare_global_assembly};
pub use super::aarch64_encoder_cpp::{
    conditional_compares, copy_short_tests, drop_repeated_compares, encode, fold_bit_tests,
    insert_instructions, orient_branches, pack_tables, place_short_loops, relax_branches,
    remove_instructions, return_directly, share_edge_moves, simplify_branches,
};
pub use super::aarch64_mir_writer_cpp::dump_function;
pub use super::aarch64_pairs_cpp::{orders_memory, pair_accesses};
pub use super::aarch64_reloads_cpp::forward_reloads;
pub use super::aarch64_unwind_cpp::{add_section_symbol, emit_unwind, external_symbol};

#[repr(u16)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fixup {
    None,
    Block,
    Resume,
    Assembly,
    Call = relocation::Call26 as u16,
    Jump = relocation::Jump26 as u16,
    Page = relocation::AdrPrelPage21 as u16,
    PageOffset = relocation::AddLo12 as u16,
    GotPage = relocation::GotPage as u16,
    GotLoad = relocation::GotLo12 as u16,
    TlsPage = relocation::TlsGotPage as u16,
    TlsGotLoad = relocation::TlsGotLo12 as u16,
    TlsHi = relocation::TlsAddHi12 as u16,
    TlsLo = relocation::TlsAddLo12 as u16,
    TlsDescriptorPage = relocation::TlsDescriptorPage as u16,
    TlsDescriptorLoad = relocation::TlsDescriptorLoad as u16,
    TlsDescriptorOffset = relocation::TlsDescriptorLo12 as u16,
    /// A call that keeps every register but x0 and x30. It reads x0 and x1.
    TlsDescriptorCall = relocation::TlsDescriptorCall as u16,
    TlvPage = relocation::DarwinTlvPage as u16,
    TlvLoad = relocation::DarwinTlvLo12 as u16,
    ByteOffset = relocation::Ldst8Lo12 as u16,
    HalfOffset = relocation::Ldst16Lo12 as u16,
    WordOffset = relocation::Ldst32Lo12 as u16,
    DoubleOffset = relocation::Ldst64Lo12 as u16,
    QuadOffset = relocation::Ldst128Lo12 as u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instruction {
    pub op: Op,
    pub rd: u32,
    pub rn: u32,
    pub rm: u32,
    pub field: u32,
    pub fixup: Fixup,
    pub preserve_fenv: bool,
    pub target: u32,
    pub addend: i32,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FrameRule {
    Register,
    Offset,
    Save,
    Restore,
    RememberState,
    RestoreState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameEvent {
    pub pc: u32,
    pub rule: FrameRule,
    pub reg: u32,
    pub offset: u32,
}

pub struct AssemblyPacket {
    // Release the retained module before destroying the listing.
    pub module: Option<InplaceShared<InlineAssemblyModule>>,
    pub listing: ByteString,
}

pub struct Function {
    // Rust drops fields in declaration order, opposite to C++.
    pub last_bound: u32,
    pub labels: Vec<u32>,
    pub assembly_symbols: Vec<SymbolId>,
    pub assembly: Vec<AssemblyPacket>,
    pub code: Vec<Instruction>,
    pub needs_resume: bool,
    pub pads: Vec<u32>,
    pub sites: Vec<ExceptionCallSite>,
    pub exceptions: NullableOwned<ExceptionLayout>,
    pub frame_events: Vec<FrameEvent>,
}

impl Default for Function {
    fn default() -> Self {
        Self {
            frame_events: Vec::new(),
            exceptions: NullableOwned::default(),
            sites: Vec::new(),
            pads: Vec::new(),
            needs_resume: false,
            code: Vec::new(),
            assembly: Vec::new(),
            assembly_symbols: Vec::new(),
            labels: Vec::new(),
            last_bound: u32::MAX,
        }
    }
}

pub struct AssemblyPlacement {
    pub module: Option<InplaceShared<InlineAssemblyModule>>,
    pub section: u32,
    pub offset: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitTest {
    pub pc: u32,
    pub bit: u32,
}

pub const kLeafKept: u32 = 0xfc | (7 << 12);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEstimate {
    pub yes: u32,
    pub no: u32,
    pub to_yes: u64,
    pub to_no: u64,
}

impl Default for BranchEstimate {
    fn default() -> Self {
        Self {
            yes: kNoId,
            no: kNoId,
            to_yes: 0,
            to_no: 0,
        }
    }
}

pub fn nzcv_satisfying(condition: u32) -> u32 {
    const FLAGS: [u32; 14] = [4, 0, 2, 0, 8, 0, 1, 0, 2, 0, 0, 8, 0, 4];
    FLAGS[condition as usize]
}
