//! Translation of dev/src/wasm/mir.h.

use super::machine_model_h::{FrameObject as Storage, Range};
pub use super::wasm_model_h::*;
use crate::compat::{
    BadAlloc, RuntimeError,
    byte_string::{ByteString, StringError},
    vector,
};

pub use super::wasm_encoder_cpp::value_type;
pub use super::wasm_local_cleanup_cpp::cleanup_locals;
pub use super::wasm_mir_facts_cpp::{effects, natural_memory_alignment};

#[derive(Debug)]
pub struct WasmError(pub RuntimeError);

impl WasmError {
    pub fn new(message: &ByteString) -> Result<Self, BadAlloc> {
        Ok(Self(RuntimeError::new(message.as_bytes())?))
    }

    pub fn from_literal(message: &[u8]) -> Result<Self, Error> {
        // A C++ string literal passed to the std::string constructor
        // parameter creates a temporary before constructing runtime_error.
        Ok(Self::new(&ByteString::from_bytes(message)?)?)
    }
}

// Only the Wasm exception is caught by Wasm boundaries. Allocation and
// string-length exceptions continue to the tool boundary.
// Result carries the zero-sized marker; the thrown object is the kind.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum Error as ErrorKind {
        Wasm(WasmError),
        Allocation(BadAlloc),
        Length(RuntimeError),
    }
}
impl From<Error> for super::allocation_cpp::Error {
    fn from(error: Error) -> Self {
        match error.into_kind() {
            ErrorKind::Wasm(error) => super::backend_error_h::BackendError(error.0).into(),
            ErrorKind::Length(error) => {
                crate::compat::byte_string::StringError::Length(error).into()
            }
            ErrorKind::Allocation(error) => error.into(),
        }
    }
}

impl From<WasmError> for Error {
    fn from(error: WasmError) -> Self {
        Self::Wasm(error)
    }
}
impl From<BadAlloc> for Error {
    fn from(error: BadAlloc) -> Self {
        Self::Allocation(error)
    }
}
impl From<StringError> for Error {
    fn from(error: StringError) -> Self {
        match error {
            StringError::Allocation(error) => Self::Allocation(error),
            StringError::Length(error) => Self::Length(error),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Relocation {
    pub kind: RelocationKind,
    pub offset: u32,
    pub index: u32,
    pub addend: i64,
}

#[derive(Clone, Copy)]
pub struct Instruction {
    pub op: Op,
    pub operands: Range,
    pub location: u32,
}

#[derive(Clone, Copy)]
pub struct FrameObject {
    pub storage: Storage,
    pub offset: u32,
}

// The indices into operands are independent of vector reallocation.
pub struct Function {
    pub location: u32,
    pub frame_bytes: u32,
    pub parameter_count: u32,
    pub assembly_directives: ByteString,
    pub frame_objects: Vec<FrameObject>,
    pub relocations: Vec<Relocation>,
    pub operands: Vec<u64>,
    pub instructions: Vec<Instruction>,
    pub locals: Vec<ValueType>,
}

impl Default for Function {
    fn default() -> Self {
        Self {
            locals: Vec::new(),
            instructions: Vec::new(),
            operands: Vec::new(),
            relocations: Vec::new(),
            frame_objects: Vec::new(),
            assembly_directives: ByteString::new(),
            parameter_count: 0,
            frame_bytes: 0,
            location: 0,
        }
    }
}

impl Function {
    pub fn emit(&mut self, op: Op, values: &[u64]) -> Result<(), BadAlloc> {
        let range = Range {
            first: self.operands.len() as u32,
            count: values.len() as u32,
        };
        vector::insert_copy(&mut self.operands, values)?;
        vector::push(
            &mut self.instructions,
            Instruction {
                op,
                operands: range,
                location: self.location,
            },
        )
    }

    pub fn relocate(
        &mut self,
        kind: RelocationKind,
        index: u32,
        operand: u32,
        addend: i64,
    ) -> Result<(), BadAlloc> {
        let offset = self
            .instructions
            .last()
            .unwrap()
            .operands
            .first
            .wrapping_add(operand);
        vector::push(
            &mut self.relocations,
            Relocation {
                kind,
                offset,
                index,
                addend,
            },
        )
    }
}
