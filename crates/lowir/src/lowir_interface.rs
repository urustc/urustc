//! C declarations and the shared construction interface.
pub use super::lowir_c_vocabulary_h::*;
use super::lowir_records_h::*;
use crate::compat::BadAlloc;
use std::ffi::CStr;
pub const CPPGM_LOWIR_ABI_VERSION: u32 = 7;
pub const CPPGM_LOWIR_ABI_VERSION_MIN: u32 = 2;
pub const CPPGM_NO_ID: u32 = u32::MAX;
#[repr(C)]
pub struct CppgmLowir {
    _opaque: [u8; 0],
}
pub type CppgmType = u64;
pub type CppgmTarget = u32;
pub const CPPGM_TARGET_LINUX: CppgmTarget = 0;
pub const CPPGM_TARGET_MACOS: CppgmTarget = 1;
pub const CPPGM_TARGET_WASM32: CppgmTarget = 2;
pub const CPPGM_TARGET_WASIP1: CppgmTarget = 3;
pub const CPPGM_TARGET_EMSCRIPTEN: CppgmTarget = 4;
pub const CPPGM_TARGET_AARCH64_LINUX: CppgmTarget = 5;
pub const CPPGM_TARGET_AARCH64_MACOS: CppgmTarget = 6;
pub type CppgmFunctionForm = u32;
pub const CPPGM_FUNCTION_DECLARATION: CppgmFunctionForm = 0;
pub const CPPGM_FUNCTION_DEFINITION: CppgmFunctionForm = 1;
pub type CppgmGlobalForm = u32;
pub const CPPGM_GLOBAL_DEFINITION: CppgmGlobalForm = 0;
pub const CPPGM_GLOBAL_DECLARATION: CppgmGlobalForm = 1;
pub type CppgmCodeForm = u32;
pub const CPPGM_CODE_FIXED: CppgmCodeForm = 0;
pub const CPPGM_CODE_PIC: CppgmCodeForm = 1;
pub type CppgmCompileFlags = u32;
pub const CPPGM_COMPILE_FUNCTION_SECTIONS: CppgmCompileFlags = 1;
pub const CPPGM_COMPILE_DATA_SECTIONS: CppgmCompileFlags = 2;
pub type CppgmBoundaryFact = u32;
pub const CPPGM_BOUNDARY_REPEATABLE: CppgmBoundaryFact = 1;
pub const CPPGM_BOUNDARY_NOALIAS_RESULT: CppgmBoundaryFact = 2;
pub const CPPGM_BOUNDARY_THIS_RETURN: CppgmBoundaryFact = 4;
pub type CppgmDebugKind = u32;
pub const CPPGM_DEBUG_UNSPECIFIED: CppgmDebugKind = 0;
pub const CPPGM_DEBUG_BASE: CppgmDebugKind = 1;
pub const CPPGM_DEBUG_POINTER: CppgmDebugKind = 2;
pub const CPPGM_DEBUG_REFERENCE: CppgmDebugKind = 3;
pub const CPPGM_DEBUG_RVALUE_REFERENCE: CppgmDebugKind = 4;
pub const CPPGM_DEBUG_ARRAY: CppgmDebugKind = 5;
pub const CPPGM_DEBUG_CONST: CppgmDebugKind = 6;
pub const CPPGM_DEBUG_VOLATILE: CppgmDebugKind = 7;
pub const CPPGM_DEBUG_STRUCTURE: CppgmDebugKind = 8;
pub const CPPGM_DEBUG_UNION: CppgmDebugKind = 9;
pub const CPPGM_DEBUG_ENUMERATION: CppgmDebugKind = 10;
pub const CPPGM_DEBUG_ENUMERATOR: CppgmDebugKind = 11;
pub const CPPGM_DEBUG_MEMBER: CppgmDebugKind = 12;
pub const CPPGM_DEBUG_INHERITANCE: CppgmDebugKind = 13;
pub const CPPGM_DEBUG_NAMESPACE: CppgmDebugKind = 14;
pub const CPPGM_DEBUG_ALIAS: CppgmDebugKind = 15;
pub const CPPGM_DEBUG_SUBROUTINE: CppgmDebugKind = 16;
pub const CPPGM_DEBUG_PARAMETER: CppgmDebugKind = 17;
pub const CPPGM_DEBUG_CONSTANT: CppgmDebugKind = 18;
pub const CPPGM_DEBUG_METHOD: CppgmDebugKind = 19;
pub type CppgmDebugEncoding = u32;
pub const CPPGM_DEBUG_ENCODING_NONE: CppgmDebugEncoding = 0;
pub const CPPGM_DEBUG_ENCODING_BOOLEAN: CppgmDebugEncoding = 1;
pub const CPPGM_DEBUG_ENCODING_SIGNED: CppgmDebugEncoding = 2;
pub const CPPGM_DEBUG_ENCODING_SIGNED_CHAR: CppgmDebugEncoding = 3;
pub const CPPGM_DEBUG_ENCODING_UNSIGNED: CppgmDebugEncoding = 4;
pub const CPPGM_DEBUG_ENCODING_UNSIGNED_CHAR: CppgmDebugEncoding = 5;
pub const CPPGM_DEBUG_ENCODING_FLOATING: CppgmDebugEncoding = 6;
pub const CPPGM_DEBUG_ENCODING_COMPLEX: CppgmDebugEncoding = 7;
pub const CPPGM_DEBUG_ENCODING_ADDRESS: CppgmDebugEncoding = 8;
pub type CppgmDebugFlag = u32;
pub const CPPGM_DEBUG_FLAG_DECLARATION: CppgmDebugFlag = 1;
pub const CPPGM_DEBUG_FLAG_BIT_FIELD: CppgmDebugFlag = 2;
pub const CPPGM_DEBUG_FLAG_POLYMORPHIC: CppgmDebugFlag = 4;
pub const CPPGM_DEBUG_FLAG_VIRTUAL_BASE: CppgmDebugFlag = 8;
pub const CPPGM_DEBUG_FLAG_ARTIFICIAL: CppgmDebugFlag = 16;
pub const CPPGM_DEBUG_FLAG_VIRTUAL_METHOD: CppgmDebugFlag = 32;
pub const CPPGM_DEBUG_FLAG_SCOPED_ENUM: CppgmDebugFlag = 64;

pub type CppgmLiteral = LowirLiteral;
pub type CppgmDirectValue = LowirValue;
pub type CppgmDirectInstruction = LowirInstruction;
pub type CppgmDirectSlot = LowirSlot;
pub type CppgmBodyCounts = LowirBodyCounts;
pub type CppgmBodyBuffers = LowirBodyBuffers;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgmDataItem {
    pub r#type: CppgmType,
    pub bits: CppgmLiteral,
    pub amount: i64,
    pub symbol: u32,
    pub kind: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgmParameter {
    pub r#type: CppgmType,
    pub object_bytes: u64,
    pub pass: u8,
    pub alias: u8,
    pub classes: u8,
    pub shape_element: u8,
    pub shape_count: u16,
    pub reserved: u16,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CppgmBoundary {
    pub arity: u8,
    pub effects: u8,
    pub unwind: u8,
    pub returns: u8,
    pub facts: u8,
    pub result_classes: u8,
    pub result_shape_element: u8,
    pub reserved: u8,
    pub result_shape_count: u16,
    pub reserved2: u16,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgmArgumentFact {
    pub instruction: u32,
    pub argument: u32,
    pub classes: u8,
    pub r#type: u8,
    pub shape_element: u8,
    pub reserved: u8,
    pub shape_count: u16,
    pub reserved2: u16,
}
/// A record type holds its module-local ID in bits 16..63.
pub const CPPGM_TYPE_RECORD: u32 = 255;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgmField {
    pub offset: u64,
    pub r#type: CppgmType,
    pub count: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgmDebugLocation {
    pub file: u32,
    pub line: u32,
    pub column: u32,
    pub scope: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgmAsmRegister {
    pub bank: u8,
    pub number: u8,
    pub bits: u16,
    pub offset: u8,
    pub reserved: [u8; 3],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgmAsmGroup {
    pub first_register: u32,
    pub register_count: u16,
    pub reserved: u16,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgmAsmImmediate {
    pub kind: u8,
    pub is_signed: u8,
    pub reserved: [u8; 6],
    pub low: CppgmLiteral,
    pub high: CppgmLiteral,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgmAsmAlternative {
    pub first_group: u32,
    pub first_immediate: u32,
    pub matching: u32,
    pub group_count: u16,
    pub immediate_count: u16,
    pub locations: u8,
    pub early_write: u8,
    pub reserved: u16,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgmAsmOperand {
    pub r#type: CppgmType,
    pub input: u32,
    pub output: u32,
    pub first_alternative: u32,
    pub alternative_count: u16,
    pub flags: u8,
    pub input_storage: u8,
    pub condition: u8,
    pub reserved: [u8; 7],
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgmAsmPiece {
    pub kind: u8,
    pub format: u8,
    pub bits: u16,
    pub offset: u8,
    pub reserved: [u8; 3],
    pub operand: u32,
    pub first: u32,
    pub count: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgmAssembly {
    pub dialect: u8,
    pub memory: u8,
    pub properties: u16,
    pub state_read: u32,
    pub state_write: u32,
    pub argument_count: u32,
    pub location: *const CppgmDebugLocation,
    pub text: *const std::ffi::c_char,
    pub operands: *const CppgmAsmOperand,
    pub alternatives: *const CppgmAsmAlternative,
    pub groups: *const CppgmAsmGroup,
    pub registers: *const CppgmAsmRegister,
    pub immediates: *const CppgmAsmImmediate,
    pub pieces: *const CppgmAsmPiece,
    pub clobbers: *const CppgmAsmRegister,
    pub text_size: u32,
    pub operand_count: u32,
    pub alternative_count: u32,
    pub group_count: u32,
    pub register_count: u32,
    pub immediate_count: u32,
    pub piece_count: u32,
    pub clobber_count: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgmDebugType {
    pub kind: u8,
    pub encoding: u8,
    pub reserved: u16,
    pub parent: u32,
    pub r#type: u32,
    pub flags: u32,
    pub bytes: u64,
    pub bit_offset: u64,
    pub count: u64,
    pub constant: u64,
    pub name: *const std::ffi::c_char,
    pub name_length: u32,
}
pub const CPPGM_CLASSES_MEMORY: u32 = CPPGM_CLASS_STATED | CPPGM_CLASS_MEMORY;
// C macro: each argument occurs exactly once in the original expression.
#[macro_export]
macro_rules! CPPGM_CLASSES {
    ($first:expr, $second:expr) => {
        $crate::lowir_c_vocabulary_h::CPPGM_CLASS_STATED | ($first) | (($second) << 2)
    };
}
// The header's cppgm_lowir_* prototypes are the C library's exports. They are
// defined, with each operation's actual safety contract, by the C ABI boundary
// crate above this one (cppgm-cabi, lowir_library_cpp), which owns the foreign
// entry points; the compiler crate keeps only the records they exchange.
/// Writable prefixes remain owned by the implementation. Buffer pointers expire on
/// reserve, commit, compilation or destruction; callers serialize each body.
/// Parameters occupy the first temporaries; commit links instructions by location
/// and checks the supplied records before consumers validate the program.
pub trait BodyConstruction {
    // The original virtual base destructor has no resources or side effects.
    fn destroy(&mut self) {}
    fn reserve(
        &mut self,
        minimum: &BodyCounts,
        buffers: &mut BodyBuffers,
    ) -> Result<bool, BadAlloc>;
    fn commit(&mut self, counts: &BodyCounts, temp_count: u32) -> Result<bool, BadAlloc>;
    fn construction_error(&self) -> &'static CStr;
}
