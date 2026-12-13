//! Translation of dev/src/wasm/object.h.

pub use super::wasm_archive_cpp::read_link_inputs;
pub use super::wasm_assembly_writer_cpp::{write_assembly, write_assembly_body};
pub use super::wasm_finalization_cpp::prepare_finalizers;
pub use super::wasm_linker_cpp::link_objects;
pub use super::wasm_object_aliases_cpp::append_object_aliases;
pub use super::wasm_object_constants_cpp::{global_type, mutable_global};
pub use super::wasm_object_lowering_cpp::make_object;
pub use super::wasm_object_reader_cpp::read_object;
pub use super::wasm_object_startup_cpp::{adapt_wasi_entry, append_startup_functions};
pub use super::wasm_object_validation_cpp::validate_object;
pub use super::wasm_object_writer_cpp::{relocation_addend, write_object};
pub use super::wasm_runtime_inputs_cpp::add_runtime_inputs;
use super::{
    wasm_bytes_h::Bytes, wasm_mir_h::Relocation, wasm_model_h::ValueType, wasm_module_h::Signature,
};
use crate::compat::byte_string::ByteString;

pub struct ObjectSymbol {
    pub kind: u8,
    pub flags: u32,
    pub name: ByteString,
    pub index: u32,
    pub offset: u32,
    pub size: u32,
}

impl Default for ObjectSymbol {
    fn default() -> Self {
        Self {
            kind: 0,
            flags: 0,
            name: ByteString::new(),
            index: 0,
            offset: 0,
            size: 0,
        }
    }
}

impl ObjectSymbol {
    pub fn undefined(&self) -> bool {
        (self.flags & 0x10) != 0
    }
    pub fn local(&self) -> bool {
        (self.flags & 3) == 2
    }
    pub fn weak(&self) -> bool {
        (self.flags & 3) == 1
    }
}

#[derive(Default)]
pub struct ObjectChunk {
    pub section_offset: u32,
    pub relocations: Vec<Relocation>,
    pub bytes: Bytes,
}

// C layout: with the members padded in order, an element is the C++ 136 bytes.
#[repr(C)]
pub struct ObjectFunction {
    pub imported: bool,
    pub code: ObjectChunk,
    pub name: ByteString,
    pub module: ByteString,
    pub r#type: u32,
}

impl Default for ObjectFunction {
    fn default() -> Self {
        Self {
            r#type: 0,
            module: ByteString::new(),
            name: ByteString::new(),
            code: ObjectChunk::default(),
            imported: false,
        }
    }
}

pub struct ObjectData {
    pub contents: ObjectChunk,
    pub flags: u32,
    pub alignment: u32,
    pub name: ByteString,
}

impl Default for ObjectData {
    fn default() -> Self {
        Self {
            name: ByteString::new(),
            alignment: 0,
            flags: 0,
            contents: ObjectChunk::default(),
        }
    }
}

pub struct ObjectGroup {
    pub members: Vec<(u8, u32)>,
    pub name: ByteString,
}

pub struct ObjectGlobal {
    pub mutable_value: bool,
    pub r#type: ValueType,
    pub name: ByteString,
    pub module: ByteString,
}

pub struct ObjectGlobalDefinition {
    pub initializer: ObjectChunk,
    pub r#type: ValueType,
    pub mutable_value: bool,
}

pub struct ObjectElement {
    pub values: Vec<ObjectChunk>,
    pub r#type: ValueType,
    pub declaration: bool,
}

pub struct ObjectExport {
    pub name: ByteString,
    pub index: u32,
    pub kind: u8,
}

pub struct ObjectTag {
    pub imported: bool,
    pub name: ByteString,
    pub module: ByteString,
    pub r#type: u32,
}

impl Default for ObjectTag {
    fn default() -> Self {
        Self {
            r#type: 0,
            module: ByteString::new(),
            name: ByteString::new(),
            imported: false,
        }
    }
}

// Store the owned fields in C++ destruction order. C layout keeps the
// flag's padding, so an element is the C++ 392 bytes.
#[repr(C)]
pub struct Object {
    pub assembly_bodies: Vec<ByteString>,
    pub exports: Vec<ObjectExport>,
    pub wide_addresses: bool,
    pub memory_count: u32,
    pub table_count: u32,
    pub elements: Vec<ObjectElement>,
    pub declared_functions: Vec<u8>,
    pub global_definitions: Vec<ObjectGlobalDefinition>,
    pub global_imports: Vec<ObjectGlobal>,
    pub features: Vec<(u8, ByteString)>,
    pub groups: Vec<ObjectGroup>,
    pub initializers: Vec<(u32, u32)>,
    pub symbols: Vec<ObjectSymbol>,
    pub data: Vec<ObjectData>,
    pub tags: Vec<ObjectTag>,
    pub functions: Vec<ObjectFunction>,
    pub types: Vec<Signature>,
    pub archive_member: bool,
    pub path: ByteString,
}

impl Default for Object {
    fn default() -> Self {
        Self {
            path: ByteString::new(),
            archive_member: false,
            types: Vec::new(),
            functions: Vec::new(),
            tags: Vec::new(),
            data: Vec::new(),
            symbols: Vec::new(),
            initializers: Vec::new(),
            groups: Vec::new(),
            features: Vec::new(),
            global_imports: Vec::new(),
            global_definitions: Vec::new(),
            declared_functions: Vec::new(),
            elements: Vec::new(),
            table_count: 0,
            memory_count: 0,
            wide_addresses: false,
            exports: Vec::new(),
            assembly_bodies: Vec::new(),
        }
    }
}

#[derive(Default)]
pub struct LinkInputs {
    pub files: Vec<(u64, u64)>,
    pub objects: Vec<Object>,
}
