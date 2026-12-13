//! Translation of dev/src/native/asm/module.h.
use super::{
    aarch64_assembler_h::AssemblyFeatures,
    assembly_module_expression_h::{ModuleExpression, ModuleValue},
    assembly_module_text_h::{ModuleCursor, ModuleError, ModuleLine},
    assembly_parser_h::{SymbolUse, Syntax},
    native_asm_environment_h::EnvironmentError,
    native_asm_module_layout_h::ModuleLayout,
    native_asm_module_symbols_h::ModuleSymbols,
    native_asm_module_unwind_h::ModuleUnwind,
    object_file_h::ObjectFile,
    target_h::Target,
};
use crate::compat::{byte_string::ByteString, ordered_map::OrderedMap};

use std::cell::RefCell;

pub use super::native_asm_module_cpp::emit_assembly_items;

pub struct ModuleAssembler<'a> {
    pub(super) out_: &'a mut ObjectFile,
    pub(super) target_: Target,
    pub(super) literal_pools_: OrderedMap<u32, RefCell<Vec<Literal>>>,
    pub(super) unwind_: ModuleUnwind,
    pub(super) layout_: ModuleLayout,
    pub(super) symbols_: ModuleSymbols,
    pub(super) syntax_: Syntax,
    pub(super) aarch64_features_: AssemblyFeatures,
    pub(super) stack_changes_: Option<&'a mut Vec<i32>>,
    pub(super) section_: u32,
    pub(super) previous_: u32,
    pub(super) section_stack_: Vec<u32>,
    pub(super) subsections_: OrderedMap<(u32, u32), u32>,
    pub(super) subsection_parents_: OrderedMap<u32, u32>,
    pub(super) data_relocations_: Vec<DataRelocation>,
    pub(super) data_expressions_: Vec<ModuleExpression>,
    pub(super) sizes_: Vec<DeferredSymbolValue>,
    pub(super) absolute_definitions_: Vec<DeferredSymbolValue>,
    pub(super) raw_sizes_: Vec<RawSize>,
    pub(super) code_: ByteString,
    pub(super) uses_: Vec<SymbolUse>,
    pub(super) code_lines_: Vec<u32>,
    pub(super) raw_symbol_: u32,
    pub(super) raw_section_: u32,
    pub(super) raw_first_: u32,
    pub(super) raw_initial_: bool,
    pub(super) relax_local_jumps_: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Literal {
    pub(super) symbol: u32,
    pub(super) value_symbol: u32,
    pub(super) bits: i64,
    pub(super) width: u32,
}

pub(super) struct DataRelocation {
    pub(super) offset: u64,
    pub(super) anchor: u64,
    pub(super) addend: u64,
    pub(super) section: u32,
    pub(super) positive: u32,
    pub(super) negative: u32,
    pub(super) bytes: u32,
    pub(super) absolute_type: u32,
    pub(super) expression: u32,
}

pub(super) struct DeferredSymbolValue {
    pub(super) symbol: u32,
    pub(super) section: u32,
    pub(super) offset: u64,
    pub(super) value: ModuleValue,
}

pub(super) struct RawSize {
    pub(super) symbol: u32,
    pub(super) section: u32,
    pub(super) first: u64,
    pub(super) end: u64,
}

impl ModuleAssembler<'_> {
    pub(super) fn emit_expanded(&mut self, line: &ModuleLine) -> Result<(), ModuleError> {
        self.append(line).map_err(|error| match error {
            EnvironmentError::Module(error) => error,
            EnvironmentError::Native(error) => error.into(),
        })
    }

    pub(super) fn symbol(
        &mut self,
        cursor: &mut ModuleCursor<'_>,
    ) -> Result<u32, EnvironmentError> {
        Ok(self.symbols_.token(self.out_, cursor)?)
    }
}
