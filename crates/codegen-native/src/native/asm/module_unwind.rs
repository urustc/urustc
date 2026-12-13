//! Translation of dev/src/native/asm/module_unwind.h.
use super::{
    host_unwind_h::CieDescription, native_asm_module_unwind_cpp::Procedure,
    native_asm_unwind_rules_h::AssemblyCfiEvent, target_h::Target,
};
use crate::compat::nullable_owned::NullableOwned;

pub(super) struct Cie {
    pub(super) description: CieDescription,
    pub(super) personality: u32,
    pub(super) addend: i64,
    pub(super) offset: u32,
}

pub(super) struct PositionedEvent {
    pub(super) event: AssemblyCfiEvent,
    pub(super) section: u32,
    pub(super) offset: u32,
    pub(super) boundary: bool,
}

#[derive(Default)]
pub(super) struct Frame {
    pub(super) section: u32,
    pub(super) cies: Vec<Cie>,
}

pub(super) struct ModuleUnwind {
    pub(super) target_: Target,
    pub(super) events_: Vec<AssemblyCfiEvent>,
    pub(super) positioned_: Vec<PositionedEvent>,
    pub(super) current_: NullableOwned<Procedure>,
    pub(super) sections_: u8,
    pub(super) started_: bool,
    pub(super) section_symbols_: Vec<u32>,
    pub(super) runtime_: Frame,
    pub(super) debug_: Frame,
}

impl ModuleUnwind {
    pub(super) fn pending(&self) -> bool {
        !self.events_.is_empty()
    }
}
