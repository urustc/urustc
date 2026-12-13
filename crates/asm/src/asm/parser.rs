//! Translation of dev/src/asm/parser.h.
use super::asm_model_h as model;
use crate::compat::byte_string::ByteString;
#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(C)]
pub struct OperandKind(pub u8);
impl OperandKind {
    pub const Register: Self = Self(0);
    pub const Memory: Self = Self(1);
    pub const Immediate: Self = Self(2);
    pub const Label: Self = Self(3);
    pub const Symbol: Self = Self(4);
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Relocation(pub u8);
impl Relocation {
    pub const Address: Self = Self(0);
    pub const Got: Self = Self(1);
    pub const GotTpOff: Self = Self(2);
    pub const Tlv: Self = Self(3);
    pub const Plt: Self = Self(4);
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolUse {
    pub first: u32,
    pub count: u32,
    pub reference: model::SymbolReference,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LabelUse {
    pub first: u32,
    pub count: u32,
    pub operand: u32,
}
#[repr(C)]
pub struct Address {
    pub base: model::Register,
    pub index: model::Register,
    pub has_base: bool,
    pub has_index: bool,
    pub scale: u8,
    pub segment: u8,
    pub displacement: i64,
    pub rip: bool,
    pub symbol: model::SymbolReference,
    pub subtrahend: u32,
    pub relocation: Relocation,
    pub local: ByteString,
    pub label: u32,
}
impl Default for Address {
    fn default() -> Self {
        Self {
            base: Default::default(),
            index: Default::default(),
            has_base: false,
            has_index: false,
            scale: 1,
            segment: 0,
            displacement: 0,
            rip: false,
            symbol: Default::default(),
            subtrahend: model::kNoId,
            relocation: Relocation::Address,
            local: ByteString::new(),
            label: model::kNoId,
        }
    }
}
#[repr(C)]
pub struct Operand {
    pub kind: OperandKind,
    pub reg: model::Register,
    pub address: Address,
    pub immediate: u64,
    pub bits: u16,
    pub mask: u8,
    pub zero: bool,
    pub broadcast: u8,
    pub target: ByteString,
    pub label: u32,
    pub external_label: bool,
    pub numeric_branch: bool,
}
impl Default for Operand {
    fn default() -> Self {
        Self {
            kind: OperandKind::Immediate,
            reg: Default::default(),
            address: Default::default(),
            immediate: 0,
            bits: 0,
            mask: 0,
            zero: false,
            broadcast: 0,
            target: ByteString::new(),
            label: 0,
            external_label: false,
            numeric_branch: false,
        }
    }
}
impl Drop for Operand {
    fn drop(&mut self) {
        drop(std::mem::replace(&mut self.target, ByteString::new()));
    }
}
#[repr(C)]
pub struct Instruction {
    pub label: bool,
    pub data: bool,
    pub string_data: bool,
    pub alignment: u32,
    pub max_padding: u32,
    pub fill: i16,
    pub bytes: Vec<u8>,
    pub symbol_definition: u32,
    pub prefix: u8,
    pub segment: u8,
    pub segment_count: u8,
    pub code_bits: u8,
    pub code16gcc: bool,
    pub dialect: model::Dialect,
    pub is_exit: bool,
    pub exit_tag: u32,
    pub mnemonic: ByteString,
    pub operands: Vec<Operand>,
    pub line: u32,
    pub column: u32,
    pub bits: u16,
}
impl Default for Instruction {
    fn default() -> Self {
        Self {
            label: false,
            data: false,
            string_data: false,
            alignment: 0,
            max_padding: u32::MAX,
            fill: -1,
            bytes: Vec::new(),
            symbol_definition: model::kNoId,
            prefix: 0,
            segment: 0,
            segment_count: 0,
            code_bits: 64,
            code16gcc: false,
            dialect: model::Dialect::Att,
            is_exit: false,
            exit_tag: 0,
            mnemonic: ByteString::new(),
            operands: Vec::new(),
            line: 1,
            column: 1,
            bits: 0,
        }
    }
}
impl Drop for Instruction {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.operands));
        drop(std::mem::replace(&mut self.mnemonic, ByteString::new()));
        drop(std::mem::take(&mut self.bytes));
    }
}
#[repr(C)]
pub struct AssemblyError {
    pub message: ByteString,
    pub line: u32,
    pub column: u32,
}
pub trait SymbolLookup {
    fn lookup(
        &mut self,
        name: &ByteString,
        reference: &mut model::SymbolReference,
    ) -> Result<bool, super::assembly_module_text_h::ModuleError>;
    fn interposable(
        &self,
        _: &ByteString,
    ) -> Result<bool, super::assembly_module_text_h::ModuleError> {
        Ok(false)
    }
    // The module parser receives the two C++ base interfaces through the
    // same exclusive borrow, since both use the same object symbol table.
    fn expression_symbols(
        &mut self,
    ) -> Option<&mut dyn super::assembly_module_expression_h::ExpressionSymbols> {
        None
    }

    fn absolute(&self, _symbol: u32, _value: &mut u64) -> bool {
        false
    }
    fn register_alias(&self, _name: &ByteString, _reg: &mut super::asm_model_h::Register) -> bool {
        false
    }
}

// A borrowed trait object supplies dispatch. The concrete lookup retains
// this empty base, whose destructor runs after the concrete owner's fields.
pub struct SymbolLookupBase;
impl Drop for SymbolLookupBase {
    fn drop(&mut self) {}
}

#[repr(C)]
pub struct Syntax {
    pub dialect: model::Dialect,
    pub register_prefix: bool,
    pub power_alignment: bool,
    pub named_externals: bool,
    pub register_aliases: bool,
    pub code_bits: u8,
    pub code16gcc: bool,
}
impl Default for Syntax {
    fn default() -> Self {
        Self {
            dialect: model::Dialect::Att,
            register_prefix: true,
            power_alignment: false,
            named_externals: false,
            register_aliases: false,
            code_bits: 64,
            code16gcc: false,
        }
    }
}

pub use super::assembly_parser_cpp::{parse, parse_with_expressions};

// Explicit fallible C++ copies used by Parser and the exit-plan producer.
// Copy construction follows member order, including the two nested strings.
impl Address {
    pub fn copy(&self) -> Result<Self, super::assembly_module_text_h::ModuleError> {
        Ok(Self {
            base: self.base,
            index: self.index,
            has_base: self.has_base,
            has_index: self.has_index,
            scale: self.scale,
            segment: self.segment,
            displacement: self.displacement,
            rip: self.rip,
            symbol: self.symbol,
            subtrahend: self.subtrahend,
            relocation: self.relocation,
            local: ByteString::from_bytes(self.local.as_bytes())?,
            label: self.label,
        })
    }
}

impl Operand {
    pub fn copy(&self) -> Result<Self, super::assembly_module_text_h::ModuleError> {
        Ok(Self {
            kind: self.kind,
            reg: self.reg,
            address: self.address.copy()?,
            immediate: self.immediate,
            bits: self.bits,
            mask: self.mask,
            zero: self.zero,
            broadcast: self.broadcast,
            target: ByteString::from_bytes(self.target.as_bytes())?,
            label: self.label,
            external_label: self.external_label,
            numeric_branch: self.numeric_branch,
        })
    }
}

impl Instruction {
    pub fn copy(&self) -> Result<Self, super::assembly_module_text_h::ModuleError> {
        use crate::compat::{BadAlloc, vector};
        let mut copy = Self::default();
        copy.label = self.label;
        copy.data = self.data;
        copy.string_data = self.string_data;
        copy.alignment = self.alignment;
        copy.max_padding = self.max_padding;
        copy.fill = self.fill;
        vector::assign_copy(&mut copy.bytes, &self.bytes)?;
        copy.symbol_definition = self.symbol_definition;
        copy.prefix = self.prefix;
        copy.segment = self.segment;
        copy.segment_count = self.segment_count;
        copy.code_bits = self.code_bits;
        copy.code16gcc = self.code16gcc;
        copy.dialect = self.dialect;
        copy.is_exit = self.is_exit;
        copy.exit_tag = self.exit_tag;
        copy.mnemonic = ByteString::from_bytes(self.mnemonic.as_bytes())?;
        copy.operands
            .try_reserve_exact(self.operands.len())
            .map_err(|_| BadAlloc)?;
        for operand in &self.operands {
            copy.operands.push(operand.copy()?);
        }
        copy.line = self.line;
        copy.column = self.column;
        copy.bits = self.bits;
        Ok(copy)
    }
}
