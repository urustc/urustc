//! Translation of dev/src/native/object/object_file.cpp.
use crate::compat::{BadAlloc, byte_string::ByteString, vector};
use crate::object_file_h::{ObjectFile, Section, SectionKind, Symbol};
use std::ffi::CStr;

impl ObjectFile {
    pub fn new() -> Result<Self, BadAlloc> {
        let mut out = Self {
            architecture: super::target_model_h::Architecture::X86_64,
            path: ByteString::new(),
            strings: Vec::new(),
            sections: Vec::new(),
            symbols: Vec::new(),
            groups: Vec::new(),
            assembly_text: false,
            assembly_strings: Vec::new(),
            assembly_fragments: Vec::new(),
            assembly_symbols: Vec::new(),
        };
        crate::compat::cpp_try!(vector::push(&mut out.strings, 0));
        crate::compat::cpp_try!(vector::push(&mut out.sections, Section::default()));
        crate::compat::cpp_try!(vector::push(&mut out.symbols, Symbol::default()));
        Ok(out)
    }
    // The bounded borrowed input preserves pointer/count, including embedded NUL.
    pub fn add_string(&mut self, text: &[u8]) -> Result<u32, BadAlloc> {
        if text.is_empty() {
            return Ok(0);
        }
        let offset = self.strings.len() as u32;
        crate::compat::cpp_try!(vector::insert_copy(&mut self.strings, text));
        crate::compat::cpp_try!(vector::push(&mut self.strings, 0));
        Ok(offset)
    }
    pub fn add_section_name(
        &mut self,
        name: &CStr,
        kind: SectionKind,
        align: u64,
    ) -> Result<u32, BadAlloc> {
        let mut section = Section::default();
        section.name = crate::compat::cpp_try!(self.add_string(name.to_bytes()));
        section.kind = kind;
        section.align = align;
        crate::compat::cpp_try!(vector::push(&mut self.sections, section));
        Ok(self.sections.len().wrapping_sub(1) as u32)
    }
    pub fn add_section(
        &mut self,
        name: u32,
        kind: SectionKind,
        align: u64,
    ) -> Result<u32, BadAlloc> {
        let mut section = Section::default();
        section.name = name;
        section.kind = kind;
        section.align = align;
        crate::compat::cpp_try!(vector::push(&mut self.sections, section));
        Ok(self.sections.len().wrapping_sub(1) as u32)
    }
    pub fn add_symbol(&mut self, symbol: &Symbol) -> Result<u32, BadAlloc> {
        crate::compat::cpp_try!(vector::push(&mut self.symbols, *symbol));
        Ok(self.symbols.len().wrapping_sub(1) as u32)
    }
}
