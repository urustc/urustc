//! Translation of dev/src/wasm/assembly_parser.h.

use super::{
    arena_h::Arena,
    lowir_instruction_h::kNoId,
    lowir_name_table_h::{NameId, NameTable},
    macro_expander_h::ExpansionFailure,
    wasm_bytes_h::Bytes,
    wasm_mir_h::{Error, Function, ValueType},
    wasm_module_h::Signature,
    wasm_object_h::ObjectData,
};
use crate::compat::{
    BadAlloc,
    byte_string::{ByteString, StringError},
    ordered_map::OrderedMap,
};
use crate::token_input::{RetainedToken, RetainedTokens};

#[derive(Debug)]
pub enum AssemblyError {
    Wasm(Error),
    Expansion(ExpansionFailure),
}
impl From<Error> for AssemblyError {
    fn from(error: Error) -> Self {
        Self::Wasm(error)
    }
}
impl From<BadAlloc> for AssemblyError {
    fn from(error: BadAlloc) -> Self {
        Self::Wasm(error.into())
    }
}
impl From<ExpansionFailure> for AssemblyError {
    fn from(error: ExpansionFailure) -> Self {
        Self::Expansion(error)
    }
}

pub(super) type LineToken<'a> = RetainedToken<'a>;

#[derive(Default)]
pub(super) struct Line<'a> {
    pub(super) tokens: Vec<LineToken<'a>>,
    pub(super) at: usize,
}
impl Line<'_> {
    pub(super) fn empty(&self) -> bool {
        self.at == self.tokens.len()
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Unknown,
    Function,
    Global,
    Data,
}

pub(super) struct Symbol {
    pub(super) name: NameId,
    pub(super) kind: Kind,
    pub(super) detail: u32,
    pub(super) flags: u32,
    pub(super) offset: u32,
    pub(super) size: u32,
    pub(super) defined: bool,
}

pub(super) struct FunctionRecord {
    pub(super) body: Function,
    pub(super) explicit_name: bool,
    pub(super) explicit_module: bool,
    pub(super) import_name: ByteString,
    pub(super) import_module: ByteString,
    pub(super) signature: Signature,
    pub(super) symbol: u32,
    pub(super) typed: bool,
}

pub(super) struct GlobalRecord {
    pub(super) symbol: u32,
    pub(super) r#type: ValueType,
    pub(super) mutable_value: bool,
    pub(super) typed: bool,
}

pub(super) struct Parser<'a, 'state> {
    pub(super) wide_addresses: bool,
    pub(super) bulk: bool,
    pub(super) memory: bool,
    pub(super) active: u32,
    pub(super) pending_label: u32,
    pub(super) section: ByteString,
    pub(super) features: Bytes,
    pub(super) initializers: Vec<(u32, u32)>,
    pub(super) sections: OrderedMap<ByteString, u32>,
    pub(super) data: Vec<ObjectData>,
    pub(super) globals: Vec<GlobalRecord>,
    pub(super) functions: Vec<FunctionRecord>,
    pub(super) symbols: Vec<Symbol>,
    pub(super) by_name: Vec<u32>,
    pub(super) names: NameTable<&'state mut Arena>,
    pub(super) started: bool,
    pub(super) next: Option<LineToken<'a>>,
    pub(super) location: &'state mut u32,
    input: RetainedTokens<'a, ExpansionFailure>,
}

impl<'a, 'state> Parser<'a, 'state> {
    /// Copy the cursor's reusable record, not its spelling.
    pub(super) fn demand_token(&mut self) -> Result<LineToken<'a>, AssemblyError> {
        Ok(self.input.demand()?)
    }

    pub(super) fn new(
        input: RetainedTokens<'a, ExpansionFailure>,
        location: &'state mut u32,
        arena: &'state mut Arena,
        wide_addresses: bool,
    ) -> Result<Self, StringError> {
        let names = NameTable::new_borrowed(arena)?;
        let section = ByteString::from_bytes(b".text")?;
        Ok(Self {
            bulk: false,
            wide_addresses,
            memory: false,
            active: kNoId,
            pending_label: kNoId,
            section,
            features: Bytes::default(),
            initializers: Vec::new(),
            sections: OrderedMap::new(),
            data: Vec::new(),
            globals: Vec::new(),
            functions: Vec::new(),
            symbols: Vec::new(),
            by_name: Vec::new(),
            names,
            started: false,
            next: None,
            location,
            input,
        })
    }
}
