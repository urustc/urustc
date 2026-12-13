//! Translation of dev/src/aarch64/lifetimes.h.
use super::lowir_instruction_h::{BlockId, kNoId};

pub use super::aarch64_lifetimes_cpp::{
    block_frequencies, live_ranges, scalar_aliases, spill_weights,
};
pub use super::aarch64_narrow_cpp::loose_values;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRange {
    pub id: u32,
    pub first: u32,
    pub last: u32,
    pub segments: u32,
    pub count: u32,
    pub affinity: u32,
    pub vector_address: bool,
}

impl Default for LiveRange {
    fn default() -> Self {
        Self {
            id: 0,
            first: kNoId,
            last: 0,
            segments: 0,
            count: 0,
            affinity: kNoId,
            vector_address: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhiCopy {
    pub source: u32,
    pub phi: u32,
    pub from: BlockId,
    pub to: BlockId,
}

#[derive(Default)]
pub struct RangeFacts {
    // Rust drops fields in declaration order.
    pub landings: Vec<u32>,
    pub copies: Vec<PhiCopy>,
}

pub fn representative(aliases: &[u32], id: u32) -> u32 {
    if aliases.is_empty() {
        id
    } else {
        aliases[id as usize]
    }
}
