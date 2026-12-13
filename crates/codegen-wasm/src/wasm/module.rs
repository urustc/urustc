//! Translation of dev/src/wasm/module.h.

pub use super::wasm_mir_writer_cpp::{dump_function, dump_module};
pub use super::wasm_module_cpp::prepare_module;
use super::{
    lowir_instruction_h::{SymbolId, kNoId},
    lowir_program_h::NonlocalFunction,
    lowir_types_h::ExceptionAbi,
    wasm_abi_h::Boundary,
    wasm_model_h::{Op, ValueType},
    wasm_source_assembly_h::SourceAssembly,
};
use crate::compat::{bit_vector::BitVector, byte_string::StringError, vector};

#[derive(Default)]
pub struct Signature {
    pub results: Vec<ValueType>,
    pub parameters: Vec<ValueType>,
}

impl PartialEq for Signature {
    fn eq(&self, other: &Self) -> bool {
        self.results == other.results && self.parameters == other.parameters
    }
}

pub struct Module<'a> {
    pub nonlocal_pair_type: u32,
    pub nonlocal_tag_index: u32,
    pub nonlocal_tag_symbol: u32,
    pub nonlocal_wrappers: Vec<SymbolId>,
    pub nonlocal_calls: Vec<NonlocalFunction>,
    pub exception_pair_type: u32,
    pub exception_tag_symbol: u32,
    pub exception_context: u32,
    pub personality_symbol: u32,
    pub exception_abi: ExceptionAbi,
    pub exception_regions: bool,
    pub table_symbol: u32,
    pub stack_low_symbol: u32,
    pub stack_symbol: u32,
    pub assembly_global_symbol: u32,
    pub source_assembly: Option<&'a SourceAssembly>,
    pub atomics: bool,
    pub relocatable: bool,
    pub initializer: u32,
    pub stack_floor: u32,
    pub definitions: Vec<SymbolId>,
    pub addresses: Vec<u32>,
    pub address_type: ValueType,
    pub table_count: u32,
    pub memory_count: u32,
    pub declared_functions: Vec<u8>,
    pub tag_types: Vec<u32>,
    pub definition_types: Vec<u32>,
    pub alias_targets: Vec<SymbolId>,
    pub object_symbols: Vec<SymbolId>,
    pub function_indices: Vec<u32>,
    pub signature_types: Vec<u32>,
    pub boundaries: Vec<Boundary>,
    pub mutable_globals: BitVector,
    pub global_types: Vec<ValueType>,
    pub signatures: Vec<Signature>,
}

impl Module<'_> {
    pub fn new() -> Result<Self, StringError> {
        let signatures = Vec::new();
        let mut global_types = Vec::new();
        vector::push(&mut global_types, ValueType::I32)?;
        let mut mutable_globals = BitVector::new();
        mutable_globals.push(true)?;
        Ok(Self {
            signatures,
            global_types,
            mutable_globals,
            boundaries: Vec::new(),
            signature_types: Vec::new(),
            function_indices: Vec::new(),
            object_symbols: Vec::new(),
            alias_targets: Vec::new(),
            definition_types: Vec::new(),
            tag_types: Vec::new(),
            declared_functions: Vec::new(),
            memory_count: 1,
            table_count: 1,
            address_type: ValueType::I32,
            addresses: Vec::new(),
            definitions: Vec::new(),
            stack_floor: 0,
            initializer: kNoId,
            relocatable: false,
            atomics: false,
            source_assembly: None,
            assembly_global_symbol: kNoId,
            stack_symbol: kNoId,
            stack_low_symbol: kNoId,
            table_symbol: kNoId,
            exception_regions: false,
            exception_abi: ExceptionAbi::Opaque,
            personality_symbol: kNoId,
            exception_context: kNoId,
            exception_tag_symbol: kNoId,
            exception_pair_type: kNoId,
            nonlocal_calls: Vec::new(),
            nonlocal_wrappers: Vec::new(),
            nonlocal_tag_symbol: kNoId,
            nonlocal_tag_index: kNoId,
            nonlocal_pair_type: kNoId,
        })
    }

    pub fn wide_addresses(&self) -> bool {
        self.address_type == ValueType::I64
    }

    pub fn address_op(&self, narrow: Op, wide: Op) -> Op {
        if self.wide_addresses() { wide } else { narrow }
    }

    pub fn nonlocal_function(&self, id: SymbolId) -> NonlocalFunction {
        if self.nonlocal_calls.is_empty() {
            NonlocalFunction::None
        } else {
            self.nonlocal_calls[id as usize]
        }
    }
}
