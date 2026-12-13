//! Translation of dev/src/native/object/macho_reader.h.
use super::object_file_h::{ObjectFile, SectionKind};
use crate::compat::byte_string::ByteString;

pub(super) struct InputSection {
    pub name: ByteString,
    pub kind: SectionKind,
    pub address: u64,
    pub size: u64,
    pub offset: u32,
    pub align: u32,
    pub relocations: u32,
    pub count: u32,
    pub boundaries: Vec<u64>,
    pub atoms: Vec<u32>,
}
impl Drop for InputSection {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.atoms));
        drop(std::mem::take(&mut self.boundaries));
        drop(std::mem::replace(&mut self.name, ByteString::new()));
    }
}
pub(super) struct InputSymbol {
    pub name: ByteString,
    pub r#type: u8,
    pub section: u8,
    pub desc: u16,
    pub value: u64,
    pub output: u32,
}
pub struct Reader<'a> {
    pub(super) bytes_: &'a [u8],
    pub(super) object_: &'a mut ObjectFile,
    pub(super) error_: &'a mut ByteString,
    pub(super) sections_: Vec<InputSection>,
    pub(super) symbols_: Vec<InputSymbol>,
    pub(super) symtab_: u32,
    pub(super) symbol_count_: u32,
    pub(super) strtab_: u32,
    pub(super) strings_: u32,
    pub(super) section_symbols_: Vec<u32>,
}
impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8], object: &'a mut ObjectFile, error: &'a mut ByteString) -> Self {
        Self {
            bytes_: bytes,
            object_: object,
            error_: error,
            sections_: Vec::new(),
            symbols_: Vec::new(),
            symtab_: 0,
            symbol_count_: 0,
            strtab_: 0,
            strings_: 0,
            section_symbols_: Vec::new(),
        }
    }
}
impl Drop for Reader<'_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.section_symbols_));
        drop(std::mem::take(&mut self.symbols_));
        drop(std::mem::take(&mut self.sections_));
    }
}
