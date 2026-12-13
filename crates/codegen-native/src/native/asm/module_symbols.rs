//! Translation of dev/src/native/asm/module_symbols.h.
use super::allocation_cpp::Error;
use super::{
    asm_model_h::Register,
    assembly_parser_cpp::LabelName,
    assembly_parser_h::SymbolLookupBase,
    native_asm_module_layout_h::ModuleLayout,
    object_file_h::{Binding, ObjectFile},
    target_h::Target,
};
use crate::compat::byte_string::ByteString;
use crate::compat::ordered_map::OrderedMap;

pub use super::native_asm_module_symbols_cpp::remap_assembly_symbols;

#[derive(Clone, Copy)]
pub(super) struct Alias {
    pub(super) symbol: u32,
    pub(super) target: u32,
    pub(super) addend: i64,
}

pub(super) struct ModuleSymbols {
    pub(super) numeric_labels_: OrderedMap<LabelName, NumericLabel>,
    pub(super) aliases_: Vec<Alias>,
    pub(super) explicit_types_: OrderedMap<u32, ()>,
    pub(super) bindings_: OrderedMap<u32, Option<Binding>>,
    pub(super) registers_: OrderedMap<LabelName, Register>,
    pub(super) names_: OrderedMap<LabelName, u32>,
    pub(super) target_: Target,
    pub(super) _base: SymbolLookupBase,
}

#[derive(Default)]
pub(super) struct NumericLabel {
    pub(super) previous: u32,
    pub(super) pending: u32,
}

impl ModuleSymbols {
    pub(super) fn remove_register_alias(&mut self, name: &[u8]) {
        self.registers_.erase_key(name);
    }

    pub(super) fn add_name(&mut self, name: &[u8], symbol: u32) -> Result<(), Error> {
        self.names_.emplace_copy(name, || {
            Ok::<_, Error>((LabelName(ByteString::from_bytes(name)?), symbol))
        })?;
        Ok(())
    }
}

// The C++ ModuleAssembler and ModuleSymbols share one ObjectFile. Project the
// two disjoint borrows only while the parser or CFI parser uses SymbolLookup.
pub(super) struct ModuleSymbolLookup<'a>(
    pub &'a mut ModuleSymbols,
    pub &'a mut ObjectFile,
    pub Option<(&'a ModuleLayout, u32, u64)>,
);
