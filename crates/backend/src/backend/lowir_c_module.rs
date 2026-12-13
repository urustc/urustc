//! Translation of dev/src/backend/lowir_c_module.h.
#![forbid(unsafe_code)]

use super::ir_symbol_model_h::{AggregateElement, AggregateShape};
use super::lowir_interface_h::{
    CPPGM_NO_ID, CppgmAsmAlternative, CppgmAsmGroup, CppgmAsmImmediate, CppgmAsmOperand,
    CppgmAsmPiece, CppgmAsmRegister, CppgmAssembly, CppgmDebugLocation, CppgmField, CppgmType,
};
use super::lowir_program_h::Program;
use crate::compat::BadAlloc;
use crate::compat::u32_map::UnorderedU32Map;
use urc_host::c_abi::CAbiHandle;
pub use urc_host::c_abi::{ErrorText, Text};

/// A CppgmAssembly argument with the ranges it names, borrowed for one call:
/// None for a null table, Text for the template text. The members are
/// private. The C library boundary forms each view from the count beside it
/// in `record` (the assembly demand reads `record.text_size` bytes of `text`);
/// the demand reads the views only through checked slices.
pub struct AssemblyInput<'a> {
    record: &'a CppgmAssembly,
    text: Text<'a>,
    location: Option<&'a CppgmDebugLocation>,
    operands: Option<&'a [CppgmAsmOperand]>,
    alternatives: Option<&'a [CppgmAsmAlternative]>,
    groups: Option<&'a [CppgmAsmGroup]>,
    registers: Option<&'a [CppgmAsmRegister]>,
    immediates: Option<&'a [CppgmAsmImmediate]>,
    pieces: Option<&'a [CppgmAsmPiece]>,
    clobbers: Option<&'a [CppgmAsmRegister]>,
}
impl<'a> AssemblyInput<'a> {
    #[inline]
    pub fn new(
        record: &'a CppgmAssembly,
        text: Text<'a>,
        location: Option<&'a CppgmDebugLocation>,
        (operands, alternatives, groups): AssemblyOperands<'a>,
        (registers, immediates, pieces): AssemblyEncoding<'a>,
        clobbers: Option<&'a [CppgmAsmRegister]>,
    ) -> Self {
        Self {
            record,
            text,
            location,
            operands,
            alternatives,
            groups,
            registers,
            immediates,
            pieces,
            clobbers,
        }
    }

    #[inline(always)]
    pub(super) fn record(&self) -> &'a CppgmAssembly {
        self.record
    }

    #[inline(always)]
    pub(super) fn text(&self) -> &Text<'a> {
        &self.text
    }

    #[inline(always)]
    pub(super) fn location(&self) -> Option<&'a CppgmDebugLocation> {
        self.location
    }

    #[inline(always)]
    pub(super) fn operands(&self) -> Option<&'a [CppgmAsmOperand]> {
        self.operands
    }

    #[inline(always)]
    pub(super) fn alternatives(&self) -> Option<&'a [CppgmAsmAlternative]> {
        self.alternatives
    }

    #[inline(always)]
    pub(super) fn groups(&self) -> Option<&'a [CppgmAsmGroup]> {
        self.groups
    }

    #[inline(always)]
    pub(super) fn registers(&self) -> Option<&'a [CppgmAsmRegister]> {
        self.registers
    }

    #[inline(always)]
    pub(super) fn immediates(&self) -> Option<&'a [CppgmAsmImmediate]> {
        self.immediates
    }

    #[inline(always)]
    pub(super) fn pieces(&self) -> Option<&'a [CppgmAsmPiece]> {
        self.pieces
    }

    #[inline(always)]
    pub(super) fn clobbers(&self) -> Option<&'a [CppgmAsmRegister]> {
        self.clobbers
    }
}

#[derive(Clone, Copy)]
pub(super) struct Record {
    pub(super) object: CppgmType,
    pub(super) first_field: u32,
    pub(super) field_count: u32,
    pub(super) placements: u32,
    pub(super) classes: u8,
    pub(super) shape: AggregateShape,
}

#[derive(Default)]
pub(super) struct BodyRecords {
    // Rust drops fields in declaration order.
    pub(super) slots: Vec<(u32, u32)>,
    pub(super) temps: Vec<(u32, u32)>,
}

// The C++ CppgmLowir is one record whose error array the C caller may read,
// and pass back as a string argument, while a later call runs. The handle
// keeps that array outside the module state, so a demand borrows the state
// exclusively and writes the array only through ErrorText. The handle has
// the C++ record's size; validated and consumed precede the array.
pub type CppgmLowirHandle = CAbiHandle<CppgmLowir>;

pub struct CppgmLowir {
    pub program: Program,
    pub object: Vec<u8>,
    pub debug_files: Vec<u8>,
    pub(super) records: Vec<Record>,
    pub(super) fields: Vec<CppgmField>,
    pub(super) placements: Vec<u8>,
    pub(super) parameter_records: Vec<u32>,
    pub(super) body_records: UnorderedU32Map<BodyRecords>,
    pub validated: bool,
    pub consumed: bool,
}

impl CppgmLowir {
    pub fn new() -> Result<Self, BadAlloc> {
        Ok(Self {
            program: Program::new()?,
            object: Vec::new(),
            debug_files: Vec::new(),
            records: Vec::new(),
            fields: Vec::new(),
            placements: Vec::new(),
            parameter_records: Vec::new(),
            body_records: UnorderedU32Map::new(),
            validated: false,
            consumed: false,
        })
    }
    pub(super) fn record_classes(records: &[Record], record: u32, stated: u8) -> u8 {
        if stated != 0 || record == CPPGM_NO_ID {
            stated
        } else {
            records[record as usize].classes
        }
    }
    pub(super) fn record_shape(
        records: &[Record],
        record: u32,
        stated: AggregateShape,
    ) -> AggregateShape {
        if stated.element != AggregateElement::None || record == CPPGM_NO_ID {
            stated
        } else {
            records[record as usize].shape
        }
    }
    pub fn fail(error: &mut ErrorText<'_>, message: &[u8]) -> bool {
        error.fail(message)
    }
    pub fn ready(&mut self, error: &mut ErrorText<'_>) -> bool {
        if error.is_set() {
            return false;
        }
        if self.consumed {
            return Self::fail(error, b"module has already been consumed");
        }
        self.validated = false;
        true
    }
}
impl Drop for CppgmLowir {
    fn drop(&mut self) {
        drop(std::mem::replace(
            &mut self.body_records,
            UnorderedU32Map::new(),
        ));
        drop(std::mem::take(&mut self.parameter_records));
        drop(std::mem::take(&mut self.placements));
        drop(std::mem::take(&mut self.fields));
        drop(std::mem::take(&mut self.records));
        drop(std::mem::take(&mut self.debug_files));
        drop(std::mem::take(&mut self.object));
    }
}

type AssemblyEncoding<'a> = (
    Option<&'a [CppgmAsmRegister]>,
    Option<&'a [CppgmAsmImmediate]>,
    Option<&'a [CppgmAsmPiece]>,
);

type AssemblyOperands<'a> = (
    Option<&'a [CppgmAsmOperand]>,
    Option<&'a [CppgmAsmAlternative]>,
    Option<&'a [CppgmAsmGroup]>,
);
