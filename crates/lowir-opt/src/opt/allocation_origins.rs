//! Translation of dev/src/opt/allocation_origins.h.
use super::lowir_instruction_h::TempId;

// Valid while pointer definitions and uses remain unchanged. Moving loads and
// adding preheaders preserves these facts, as in the original owner.
#[repr(C)]
pub struct AllocationOrigins {
    pub(super) roots: Vec<TempId>,
    pub(super) captured: Vec<u8>,
}

impl Drop for AllocationOrigins {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.captured));
        drop(std::mem::take(&mut self.roots));
    }
}
