//! Translation of dev/src/machine/global_data.h.
use crate::lowir_instruction_h::SymbolId;

pub use super::global_data_cpp::{
    global_has_addresses, global_is_zero, global_size, object_identities, write_global,
};

/// An address item stored at target pointer width, with an offset relative to the global's base.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalAddress {
    pub offset: u64,
    pub target: SymbolId,
    pub addend: i64,
}
