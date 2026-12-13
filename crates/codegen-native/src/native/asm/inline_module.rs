//! Translation of dev/src/native/asm/inline_module.h.
use super::{
    native_asm_module_symbols_h::ModuleSymbols,
    object_file_h::{ObjectFile, Section},
};
use crate::compat::{byte_string::ByteString, ordered_map::OrderedMap, shared::InplaceShared};

pub use super::native_asm_module_cpp::{
    build_inline_module, build_inline_module_instructions, inline_has_sections,
    inline_has_symbol_names,
};

#[derive(Clone, Copy)]
pub struct ModuleSubsection {
    pub parent: u32,
    pub section: u32,
}

#[derive(Clone, Copy)]
pub struct Exit {
    pub symbol: u32,
    pub operand: u32,
}

pub struct InlineAssemblyModule {
    // Owning fields follow reverse C++ declaration order.
    pub text: u32,
    pub subsections: Vec<ModuleSubsection>,
    pub exits: Vec<Exit>,
    pub inputs: Vec<u32>,
    pub object: ObjectFile,
}

impl InlineAssemblyModule {
    pub fn new() -> Result<Self, crate::compat::BadAlloc> {
        Ok(Self {
            object: ObjectFile::new()?,
            inputs: Vec::new(),
            exits: Vec::new(),
            subsections: Vec::new(),
            text: 1,
        })
    }

    pub fn main(&self) -> &Section {
        &self.object.sections[self.text as usize]
    }
}

pub struct InlineModuleLocation {
    pub exit_offsets: Vec<u32>,
    pub offset: u32,
    pub module: Option<InplaceShared<InlineAssemblyModule>>,
}

// SectionKind is represented by its discriminant in the ordered tuple key.
pub(super) type Key = (ByteString, u8, u32, bool, bool);

pub struct InlineModulePlacement<'a> {
    pub(super) sections_: OrderedMap<Key, u32>,
    pub(super) symbols_: ModuleSymbols,
    pub(super) out_: &'a mut ObjectFile,
}
