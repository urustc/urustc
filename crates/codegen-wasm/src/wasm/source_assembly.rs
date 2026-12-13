//! Translation of dev/src/wasm/source_assembly.h.
use super::{
    lowir_instruction_h::kNoId,
    wasm_mir_h::{Op, ValueType},
};
use crate::compat::byte_string::ByteString;

pub use super::wasm_source_assembly_cpp::prepare_source_assembly;

pub struct AssemblyGlobalType {
    pub name: ByteString,
    pub r#type: ValueType,
    pub mutable_value: bool,
}

#[derive(Clone, Copy)]
pub struct InlineStatement {
    pub op: Op,
    pub index: u32,
}

pub struct InlineTemplate {
    pub immediate_operand: u32,
    pub directive: ByteString,
    pub statements: Vec<InlineStatement>,
}

impl Default for InlineTemplate {
    fn default() -> Self {
        Self {
            statements: Vec::new(),
            directive: ByteString::new(),
            immediate_operand: kNoId,
        }
    }
}

#[derive(Default)]
pub struct SourceAssembly {
    pub templates: Vec<InlineTemplate>,
    pub globals: Vec<AssemblyGlobalType>,
}
