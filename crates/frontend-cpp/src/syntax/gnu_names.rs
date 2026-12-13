//! Translation of dev/src/syntax/gnu_names.h.
use super::gnu_builtins_h::{GnuTrait, GnuTraitName, kGnuChooseExpr};
use super::identifier_table_h::{Identifier, IdentifierTable, InternError};
use super::source_language_h::SourceLanguage;
use crate::compat::vector;
use std::ffi::CStr;

pub struct GnuNames {
    table_: Vec<u8>,
}

impl GnuNames {
    pub const kTypeof: u8 = 0xff;
    pub const kAttribute: u8 = 0xfe;
    pub const kComplex: u8 = 0xfd;
    pub const kRealPart: u8 = 0xfc;
    pub const kImagPart: u8 = 0xfb;
    pub const kConstinit: u8 = 0xfa;
    pub const kCNoReturn: u8 = 0xf9;
    pub const kCGeneric: u8 = 0xf8;
    pub const kCAutoType: u8 = 0xf7;
    pub const kChooseExpr: u8 = 0xf6;
    pub const kFirstSpecial: u8 = Self::kChooseExpr;

    pub fn new(identifiers: &IdentifierTable) -> Result<Self, InternError> {
        let mut result = Self { table_: Vec::new() };
        // GnuTraitName yields process-lifetime NUL-terminated spellings for
        // every enumerator visited. Each mark completes before the next demand.
        for i in 0..GnuTrait::Declval.0 as u32 {
            result.mark(identifiers, GnuTraitName(GnuTrait(i as u8)), (i + 1) as u8)?;
        }
        if identifiers.language() != SourceLanguage::C {
            result.mark(identifiers, c"__typeof__", Self::kTypeof)?;
            result.mark(identifiers, c"__typeof", Self::kTypeof)?;
        }
        result.mark(identifiers, c"__attribute__", Self::kAttribute)?;
        result.mark(identifiers, c"__attribute", Self::kAttribute)?;
        for spelling in [c"_Complex", c"__complex__", c"__complex"] {
            result.mark(identifiers, spelling, Self::kComplex)?;
        }
        result.mark(identifiers, c"__real__", Self::kRealPart)?;
        result.mark(identifiers, c"__real", Self::kRealPart)?;
        result.mark(identifiers, c"__imag__", Self::kImagPart)?;
        result.mark(identifiers, c"__imag", Self::kImagPart)?;
        result.mark(identifiers, c"__constinit", Self::kConstinit)?;
        if identifiers.language() != SourceLanguage::C {
            result.mark(identifiers, c"constinit", Self::kConstinit)?;
        }
        if identifiers.language() == SourceLanguage::C {
            result.mark(identifiers, c"_Noreturn", Self::kCNoReturn)?;
            result.mark(identifiers, c"_Generic", Self::kCGeneric)?;
            result.mark(identifiers, c"__auto_type", Self::kCAutoType)?;
            result.mark(identifiers, kGnuChooseExpr, Self::kChooseExpr)?;
        }
        Ok(result)
    }

    /// This table retains no record pointers.
    pub fn kind(&self, identifier: &Identifier) -> u8 {
        let id = identifier.id() as usize;
        if id < self.table_.len() {
            self.table_[id]
        } else {
            0
        }
    }

    fn mark(
        &mut self,
        identifiers: &IdentifierTable,
        spelling: &CStr,
        kind: u8,
    ) -> Result<(), InternError> {
        // Copy the record id before any subsequent arena/table demand.
        let id = identifiers.intern_bytes(spelling.to_bytes())?.id();
        if self.table_.len() <= id as usize {
            vector::resize(&mut self.table_, id.wrapping_add(1) as usize, 0)
                .map_err(InternError::Allocation)?;
        }
        self.table_[id as usize] = kind;
        Ok(())
    }
}
