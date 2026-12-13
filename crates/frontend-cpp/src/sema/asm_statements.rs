//! Translation of dev/src/sema/asm_statements.h.
#![forbid(unsafe_code)]

use super::assembly_packet_h::Packet;
use super::constant_values_h::ConstValue;
use crate::compat::arena_link::Link;
use crate::compat::arena_slice::EitherSlice;

pub struct AsmProgram {
    pub packet: Link<Packet>,
    pub addresses: EitherSlice<ConstValue, ()>,
}

impl Default for AsmProgram {
    fn default() -> Self {
        Self {
            packet: Link::null(),
            addresses: EitherSlice::default(),
        }
    }
}

impl AsmProgram {
    #[inline(always)]
    pub fn addresses(&self) -> &[ConstValue] {
        self.addresses.as_left().unwrap_or(&[])
    }
}

// Link reach (urc_memory::arena_link::LinkTarget): `Whole` targets are read
// back as handles (downcast, extensions), so their links take handles only;
// `Narrow` targets are read as plain references and may be linked from any `&`.
impl crate::compat::arena_link::LinkTarget for AsmProgram {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
