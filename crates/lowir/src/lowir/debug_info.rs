//! Translation of dev/src/lowir/debug_info.h.
use super::lowir_instruction_h::{DebugLocation, SlotId};
use super::lowir_name_table_h::NameId;
use crate::compat::{BadAlloc, vector};

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DebugKind(pub u8);
impl DebugKind {
    pub const Unspecified: Self = Self(0);
    pub const Base: Self = Self(1);
    pub const Pointer: Self = Self(2);
    pub const Reference: Self = Self(3);
    pub const RvalueReference: Self = Self(4);
    pub const Array: Self = Self(5);
    pub const Const: Self = Self(6);
    pub const Volatile: Self = Self(7);
    pub const Structure: Self = Self(8);
    pub const Union: Self = Self(9);
    pub const Enumeration: Self = Self(10);
    pub const Enumerator: Self = Self(11);
    pub const Member: Self = Self(12);
    pub const Inheritance: Self = Self(13);
    pub const Namespace: Self = Self(14);
    pub const Alias: Self = Self(15);
    pub const Subroutine: Self = Self(16);
    pub const Parameter: Self = Self(17);
    pub const Constant: Self = Self(18);
    pub const Method: Self = Self(19);
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DebugEncoding(pub u8);
impl DebugEncoding {
    pub const None: Self = Self(0);
    pub const Boolean: Self = Self(1);
    pub const Signed: Self = Self(2);
    pub const SignedChar: Self = Self(3);
    pub const Unsigned: Self = Self(4);
    pub const UnsignedChar: Self = Self(5);
    pub const Floating: Self = Self(6);
    pub const Complex: Self = Self(7);
    pub const Address: Self = Self(8);
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DebugFlag(pub u32);
pub const DF_DECLARATION: DebugFlag = DebugFlag(1);
pub const DF_BIT_FIELD: DebugFlag = DebugFlag(2);
pub const DF_POLYMORPHIC: DebugFlag = DebugFlag(4);
pub const DF_VIRTUAL_BASE: DebugFlag = DebugFlag(8);
pub const DF_ARTIFICIAL: DebugFlag = DebugFlag(16);
pub const DF_VIRTUAL_METHOD: DebugFlag = DebugFlag(32);
pub const DF_SCOPED_ENUM: DebugFlag = DebugFlag(64);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugType {
    pub kind: DebugKind,
    pub encoding: DebugEncoding,
    pub name: NameId,
    pub parent: u32,
    pub r#type: u32,
    pub flags: u32,
    pub bytes: u64,
    pub bit_offset: u64,
    pub count: u64,
    pub constant: u64,
}
impl Default for DebugType {
    fn default() -> Self {
        Self {
            kind: DebugKind::Unspecified,
            encoding: DebugEncoding::None,
            name: 0,
            parent: 0,
            r#type: 0,
            flags: 0,
            bytes: 0,
            bit_offset: 0,
            count: 0,
            constant: 0,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugLocal {
    pub slot: SlotId,
    pub r#type: u32,
    pub name: NameId,
    pub declaration: DebugLocation,
    pub scope: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugLexicalScope {
    pub owner: NameId,
    pub parent: u32,
    pub next: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct DebugFunction {
    pub locals: Vec<DebugLocal>,
    pub first_scope: u32,
    pub last_scope: u32,
}
#[repr(C)]
pub struct DebugInfo {
    pub types: Vec<DebugType>,
    pub scopes: Vec<DebugLexicalScope>,
    pub functions: Vec<DebugFunction>,
}
impl DebugInfo {
    pub fn new() -> Result<Self, BadAlloc> {
        let mut types = Vec::new();
        vector::resize(&mut types, 1, DebugType::default())?;
        let mut scopes = Vec::new();
        vector::resize(
            &mut scopes,
            1,
            DebugLexicalScope {
                owner: 0,
                parent: 0,
                next: 0,
            },
        )?;
        Ok(Self {
            types,
            scopes,
            functions: Vec::new(),
        })
    }
}
impl Drop for DebugInfo {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.functions));
        drop(std::mem::take(&mut self.scopes));
        drop(std::mem::take(&mut self.types));
    }
}
