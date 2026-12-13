//! Translation of dev/src/asm/module_text.h.
use super::{
    asm_model_h::Register,
    assembly_parser_h::{AssemblyError, LabelUse, SymbolUse},
    codegen_error::{Error, ErrorKind},
};
use crate::compat::{
    BadAlloc,
    byte_string::{ByteString, StringError},
    vector,
};

pub use super::assembly_module_text_cpp::{
    append_module_line, append_symbol_use, module_character, module_lines, module_slice,
};

// Result carries the zero-sized marker; the thrown object is the kind.
crate::compat::thrown_exception! {
    pub enum ModuleError as ModuleErrorKind {
        Assembly(AssemblyError),
        Allocation(BadAlloc),
        String(StringError),
        Native(Error),
    }
}

impl From<Error> for ModuleError {
    fn from(error: Error) -> Self {
        match error.into_kind() {
            ErrorKind::Allocation(error) => Self::Allocation(error),
            ErrorKind::String(error) => error.into(),
            error => Self::Native(Error::throw(error)),
        }
    }
}

impl ModuleError {
    pub(super) fn assembly(message: &[u8], line: u32, column: u32) -> Self {
        match ByteString::from_bytes(message) {
            Ok(message) => Self::Assembly(AssemblyError {
                message,
                line,
                column,
            }),
            Err(error) => error.into(),
        }
    }
}

impl From<BadAlloc> for ModuleError {
    fn from(error: BadAlloc) -> Self {
        Self::Allocation(error)
    }
}

impl From<StringError> for ModuleError {
    fn from(error: StringError) -> Self {
        match error {
            StringError::Allocation(error) => Self::Allocation(error),
            error => Self::String(error),
        }
    }
}

#[repr(C)]
pub struct ModuleLine {
    pub text: ByteString,
    pub symbols: Vec<SymbolUse>,
    pub labels: Vec<LabelUse>,
    pub line: u32,
    pub absolute_assignment: bool,
    pub assignment: u64,
    pub register_assignment: Register,
}

impl Default for ModuleLine {
    fn default() -> Self {
        Self {
            text: ByteString::new(),
            symbols: Vec::new(),
            labels: Vec::new(),
            line: 1,
            absolute_assignment: false,
            assignment: 0,
            register_assignment: Register::default(),
        }
    }
}

impl Drop for ModuleLine {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.labels));
        drop(std::mem::take(&mut self.symbols));
    }
}

impl ModuleLine {
    pub fn copy(&self) -> Result<Self, ModuleError> {
        let mut copy = Self::default();
        copy.line = self.line;
        copy.text = ByteString::from_bytes(self.text.as_bytes())?;
        vector::assign_copy(&mut copy.symbols, &self.symbols)?;
        vector::assign_copy(&mut copy.labels, &self.labels)?;
        copy.absolute_assignment = self.absolute_assignment;
        copy.assignment = self.assignment;
        copy.register_assignment = self.register_assignment;
        Ok(copy)
    }

    pub(super) fn assign(&mut self, other: &Self) -> Result<(), ModuleError> {
        self.text.assign(other.text.as_bytes())?;
        vector::assign_copy(&mut self.symbols, &other.symbols)?;
        vector::assign_copy(&mut self.labels, &other.labels)?;
        self.line = other.line;
        self.absolute_assignment = other.absolute_assignment;
        self.assignment = other.assignment;
        self.register_assignment = other.register_assignment;
        Ok(())
    }

    pub fn copy_range(input: &[Self]) -> Result<Vec<Self>, ModuleError> {
        let mut copy = Vec::new();
        copy.try_reserve_exact(input.len()).map_err(|_| BadAlloc)?;
        for line in input {
            copy.push(line.copy()?);
        }
        Ok(copy)
    }
}

#[derive(Clone, Copy)]
pub struct ModuleCursor<'a> {
    pub(super) source_: &'a [u8],
    pub(super) symbols_: Option<&'a [SymbolUse]>,
    line_: u32,
    first_: u32,
    column_: u32,
    pub(super) position_: usize,
}

impl<'a> ModuleCursor<'a> {
    pub fn new(line: &'a ModuleLine) -> Self {
        Self {
            source_: line.text.as_bytes(),
            symbols_: Some(&line.symbols),
            line_: line.line,
            first_: 0,
            column_: 1,
            position_: 0,
        }
    }

    pub fn with_symbols(line: &'a ModuleLine, symbols: &'a [SymbolUse]) -> Self {
        Self {
            symbols_: Some(symbols),
            ..Self::new(line)
        }
    }

    pub fn from_source(
        source: &'a [u8],
        first: u32,
        line: u32,
        column: u32,
        symbols: Option<&'a [SymbolUse]>,
    ) -> Self {
        Self {
            source_: source,
            symbols_: symbols,
            line_: line,
            first_: first,
            column_: column,
            position_: first as usize,
        }
    }

    pub fn current(&self, distance: u32) -> u8 {
        self.source_
            .get(self.position().wrapping_add(distance) as usize)
            .copied()
            .unwrap_or(0)
    }

    pub fn starts_with(&self, text: &[u8]) -> bool {
        self.source_[self.position_..].starts_with(text)
    }

    pub fn position(&self) -> u32 {
        self.position_ as u32
    }

    pub fn line(&self) -> u32 {
        self.line_
    }

    pub fn column(&self) -> u32 {
        self.column_
            .wrapping_add(self.position().wrapping_sub(self.first_))
    }

    pub fn advance(&mut self, count: u32) {
        self.position_ = self.position().wrapping_add(count) as usize;
    }
}

// C-locale ctype space includes vertical tab.
pub(super) fn is_space(byte: u8) -> bool {
    byte.is_ascii_whitespace() || byte == 0x0b
}
