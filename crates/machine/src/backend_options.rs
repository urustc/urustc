use super::{optimizer_h::OptimizerOptions, target_model_h::Target};
use crate::compat::{
    byte_string::{ByteString, StringError},
    ordered_map::OrderedMap,
};
use std::{cell::Cell, cmp::Ordering};

struct ImportName(ByteString);

impl PartialEq for ImportName {
    fn eq(&self, other: &Self) -> bool {
        self.0.as_bytes() == other.0.as_bytes()
    }
}
impl Eq for ImportName {}
impl PartialOrd for ImportName {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for ImportName {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.as_bytes().cmp(other.0.as_bytes())
    }
}

pub struct WasmLinkOptions {
    imports: OrderedMap<ImportName, ()>,
    /// Symbols that are linked though nothing refers to them.
    pub kept: Vec<ByteString>,
    pub export_table: bool,
    pub export_constructors: bool,
    pub fold_functions: bool,
    pub compact_relocations: bool,
}

impl Default for WasmLinkOptions {
    fn default() -> Self {
        Self {
            imports: OrderedMap::new(),
            kept: Vec::new(),
            export_table: false,
            export_constructors: false,
            fold_functions: false,
            compact_relocations: false,
        }
    }
}

impl WasmLinkOptions {
    pub fn requested(&self) -> bool {
        self.export_table
            || self.export_constructors
            || self.fold_functions
            || !self.imports.is_empty()
    }

    pub fn contains_import(&self, name: &[u8]) -> bool {
        self.imports
            .find_ref_by(|current| current.0.as_bytes().cmp(name))
            .is_some()
    }

    pub fn try_copy(&self) -> Result<Self, StringError> {
        let imports = self.imports.copy_with(|name, &()| {
            Ok::<_, StringError>((ImportName(ByteString::from_bytes(name.0.as_bytes())?), ()))
        })?;
        let kept = (self.kept.iter())
            .map(|name| ByteString::from_bytes(name.as_bytes()))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            imports,
            kept,
            export_table: self.export_table,
            export_constructors: self.export_constructors,
            fold_functions: self.fold_functions,
            compact_relocations: self.compact_relocations,
        })
    }

    pub fn insert_import(&mut self, name: ByteString) -> Result<(), StringError> {
        let name = ImportName(name);
        self.imports.insert_unique_copy(&name, || {
            Ok(ImportName(ByteString::from_bytes(name.0.as_bytes())?))
        })
    }
}

// Own fields in reverse declaration order for the source destructor.
pub struct Options<'a> {
    pub lowir_passes: bool,
    pub optimizer: Option<&'a OptimizerOptions>,
    pub wasm_link: WasmLinkOptions,
    pub assembly_text: bool,
    pub wasm_atomics: bool,
    pub general_regs_only: bool,
    pub wasm_stack_size: u32,
    pub no_startfiles: bool,
    pub no_standard_libraries: bool,
    pub exceptions: bool,
    pub cxx_runtime: bool,
    pub resource_directory: ByteString,
    pub sysroot: ByteString,
    pub link_inputs: Vec<ByteString>,
    pub exports: Vec<ByteString>,
    pub undefined_symbol: Option<&'a Cell<bool>>,
    pub stats: bool,
    pub optimization_level: i32,
    pub machine_ir: ByteString,
    pub output: ByteString,
    pub target: Target,
}
impl Default for Options<'_> {
    fn default() -> Self {
        Self {
            target: Target::Linux,
            output: ByteString::new(),
            machine_ir: ByteString::new(),
            optimization_level: 0,
            stats: false,
            undefined_symbol: None,
            exports: Vec::new(),
            link_inputs: Vec::new(),
            sysroot: ByteString::new(),
            resource_directory: ByteString::new(),
            cxx_runtime: false,
            exceptions: true,
            no_standard_libraries: false,
            no_startfiles: false,
            wasm_stack_size: 1024 * 1024,
            wasm_atomics: true,
            assembly_text: false,
            general_regs_only: false,
            wasm_link: WasmLinkOptions::default(),
            optimizer: None,
            lowir_passes: true,
        }
    }
}
