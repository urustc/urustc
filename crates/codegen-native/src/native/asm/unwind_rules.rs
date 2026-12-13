//! Translation of dev/src/native/asm/unwind_rules.h.
use super::asm_model_h::SymbolReference;
pub(super) use super::native_asm_unwind_parser_cpp::parse_assembly_cfi;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum AssemblyCfiOp {
    Start,
    End,
    DefCfa,
    DefRegister,
    DefOffset,
    Adjust,
    Offset,
    RelOffset,
    ValOffset,
    Register,
    Restore,
    Undefined,
    Same,
    Remember,
    RestoreState,
    ReturnColumn,
    Signal,
    Personality,
    Lsda,
    Sections,
    Escape,
}

pub(super) const CfiEhFrame: u8 = 1;
pub(super) const CfiDebugFrame: u8 = 2;

pub(super) struct AssemblyCfiEvent {
    pub(super) op: AssemblyCfiOp,
    pub(super) anchor: u32,
    pub(super) line: u32,
    pub(super) reg: u32,
    pub(super) second: u32,
    pub(super) value: i64,
    pub(super) simple: bool,
    pub(super) encoding: u8,
    pub(super) sections: u8,
    pub(super) reference: SymbolReference,
    pub(super) bytes: Vec<u8>,
}

impl Default for AssemblyCfiEvent {
    fn default() -> Self {
        Self {
            op: AssemblyCfiOp::Start,
            anchor: 0,
            line: 1,
            reg: 0,
            second: 0,
            value: 0,
            simple: false,
            encoding: 0xff,
            sections: CfiEhFrame,
            reference: SymbolReference::default(),
            bytes: Vec::new(),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct State {
    pub(super) offset: i64,
    pub(super) reg: u32,
    pub(super) offset_known: bool,
}

pub(super) struct AssemblyCfiRules {
    pub(super) state_: State,
    pub(super) word_bytes_: i64,
    // Match the source's destruction order for these two vectors.
    pub(super) bytes_: Vec<u8>,
    pub(super) stack_: Vec<State>,
    pub(super) pc_: u32,
}

impl AssemblyCfiRules {
    pub(super) fn bytes(&self) -> &[u8] {
        &self.bytes_
    }
}
