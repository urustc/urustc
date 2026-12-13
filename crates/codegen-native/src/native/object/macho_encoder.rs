//! Translation of dev/src/native/object/macho_encoder.h.
pub use super::macho_object_writer_cpp::{name, patch, put};
use super::object_file_h::ObjectFile;
use crate::compat::{byte_string::ByteString, ordered_map::OrderedMap};

pub fn align_up(value: u64, align: u64) -> u64 {
    value.wrapping_add(align).wrapping_sub(1) & !align.wrapping_sub(1)
}
pub type Reloc = crate::compat::stable_sort::U32Keyed<u32>;
const _: () = assert!(size_of::<Reloc>() == 8 && align_of::<Reloc>() == 4);
#[repr(C)]
pub struct Section {
    pub segment: ByteString,
    pub name: ByteString,
    pub flags: u32,
    pub align: u64,
    pub size: u64,
    pub address: u64,
    pub offset: u32,
    pub relocations: u32,
    pub bytes: Vec<u8>,
    pub records: Vec<u64>,
    pub fixups: Vec<Vec<Reloc>>,
}
impl Default for Section {
    fn default() -> Self {
        Self {
            segment: ByteString::new(),
            name: ByteString::new(),
            flags: 0,
            align: 1,
            size: 0,
            address: 0,
            offset: 0,
            relocations: 0,
            bytes: Vec::new(),
            records: Vec::new(),
            fixups: Vec::new(),
        }
    }
}
impl Drop for Section {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.fixups));
        drop(std::mem::take(&mut self.records));
        drop(std::mem::take(&mut self.bytes));
        drop(std::mem::replace(&mut self.name, ByteString::new()));
        drop(std::mem::replace(&mut self.segment, ByteString::new()));
    }
}
#[repr(C)]
pub struct Symbol {
    pub name: ByteString,
    pub r#type: u8,
    pub section: u8,
    pub desc: u16,
    pub value: u64,
    pub string: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Placement {
    pub section: u32,
    pub base: u64,
}
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Address {
    pub section: u32,
    pub offset: u64,
}

pub struct Encoder<'a> {
    pub(super) input_: &'a ObjectFile,
    pub(super) error_: &'a mut ByteString,
    pub(super) sections_: Vec<Section>,
    pub(super) symbols_: Vec<Symbol>,
    pub(super) placements_: Vec<Placement>,
    pub(super) symbol_index_: Vec<u32>,
    pub(super) address_symbols_: OrderedMap<Address, u32>,
    pub(super) bootstrap_: u32,
    pub(super) tlv_section_: u32,
    pub(super) has_tlv_: bool,
}
impl<'a> Encoder<'a> {
    pub fn new(input: &'a ObjectFile, error: &'a mut ByteString) -> Self {
        Self {
            input_: input,
            error_: error,
            sections_: Vec::new(),
            symbols_: Vec::new(),
            placements_: Vec::new(),
            symbol_index_: Vec::new(),
            address_symbols_: OrderedMap::new(),
            bootstrap_: 0,
            tlv_section_: 0,
            has_tlv_: false,
        }
    }
}
impl Drop for Encoder<'_> {
    fn drop(&mut self) {
        drop(std::mem::replace(
            &mut self.address_symbols_,
            OrderedMap::new(),
        ));
        drop(std::mem::take(&mut self.symbol_index_));
        drop(std::mem::take(&mut self.placements_));
        drop(std::mem::take(&mut self.symbols_));
        drop(std::mem::take(&mut self.sections_));
    }
}
