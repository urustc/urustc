//! Declaration translation of dev/src/native/object/dwarf_lines.h.
// Bodies remain in the separately mapped dwarf_lines_cpp.rs module.
use super::code_location_h::CodeLocation;
use super::lowir_instruction_h::{DebugLocation, SlotId, SymbolId};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Function {
    pub symbol: SymbolId,
    pub size: u32,
    pub declaration: DebugLocation,
    pub first: u32,
    pub count: u32,
    pub first_variable: u32,
    pub variable_count: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Variable {
    pub slot: SlotId,
    pub offset: i32,
    pub aligned: bool,
}
#[derive(Default)]
pub struct DwarfLines {
    pub(super) variables_: Vec<Variable>,
    pub(super) functions_: Vec<Function>,
    pub(super) locations_: Vec<CodeLocation>,
}
impl Drop for DwarfLines {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.locations_));
        drop(std::mem::take(&mut self.functions_));
        drop(std::mem::take(&mut self.variables_));
    }
}
