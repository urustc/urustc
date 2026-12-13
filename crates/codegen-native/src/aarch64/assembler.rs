//! Translation of dev/src/aarch64/assembler.h.

pub use super::aarch64_assembler_cpp::{
    append_code_padding, assemble_word, finish_assembly_branches, set_assembly_features,
};

pub use super::aarch64_assembler_neon_cpp::{assemble_neon, extract_neon_lane};

pub struct AssemblyWord {
    pub bits: u32,
    pub relocation: u32,
    pub symbol: u32,
    pub addend: i64,
    pub literal_width: u32,
    // Positive for stack allocation. i32::MIN denotes an unknown change.
    pub stack_change: i32,
}

impl AssemblyWord {
    pub fn new(bits: u32, relocation: u32, symbol: u32, addend: i64) -> Self {
        Self {
            bits,
            relocation,
            symbol,
            addend,
            literal_width: 0,
            stack_change: 0,
        }
    }
}

pub struct AssemblyFeatures {
    pub neon: bool,
    pub fp: bool,
    pub lse: bool,
    pub crc: bool,
    pub crypto: bool,
    pub sve: bool,
    pub sme: bool,
    pub lsui: bool,
}

impl Default for AssemblyFeatures {
    fn default() -> Self {
        Self {
            neon: true,
            fp: true,
            lse: false,
            crc: false,
            crypto: false,
            sve: false,
            sme: false,
            lsui: false,
        }
    }
}
