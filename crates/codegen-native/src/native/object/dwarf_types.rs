//! Translation of dev/src/native/object/dwarf_types.h.
use super::lowir_debug_info_h::DebugInfo;
use super::lowir_program_h::Program;
use super::object_file_h::Relocation;

// The source keeps the object and the information and string section ids; the
// writers instead receive, per demand, the parts they write besides the
// information bytes (EntryTargets), borrowed disjointly by the line encoder.
pub struct DwarfTypes<'a> {
    pub(super) program_: &'a Program,
    pub(super) debug_: &'a DebugInfo,
    pub(super) strings_symbol_: u32,
    pub(super) specifications_: Vec<u64>,
    pub(super) codes_: Vec<u32>,
    pub(super) first_child_: Vec<u32>,
    pub(super) next_child_: Vec<u32>,
    pub(super) offsets_: Vec<u32>,
    pub(super) references_: Vec<Reference>,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Reference {
    pub offset: u32,
    pub r#type: u32,
}
impl Drop for DwarfTypes<'_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.references_));
        drop(std::mem::take(&mut self.offsets_));
        drop(std::mem::take(&mut self.next_child_));
        drop(std::mem::take(&mut self.first_child_));
        drop(std::mem::take(&mut self.codes_));
        drop(std::mem::take(&mut self.specifications_));
    }
}

// The information section's relocations and the string section's bytes: what a
// type, local or scope entry writes besides the information bytes it is given.
pub struct EntryTargets<'s> {
    pub relocations: &'s mut Vec<Relocation>,
    pub strings: &'s mut Vec<u8>,
}
