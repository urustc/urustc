use crate::assembler_h::CodeFixup;
use crate::compat::hash_map::{PathKey, UnorderedMap};
use crate::target_h::Target;

// A fixed-underlying C++ enum can also hold unnamed uint8_t values.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Section(pub u8);
impl Section {
    pub const Undefined: Self = Self(0);
    pub const Text: Self = Self(1);
    pub const Rodata: Self = Self(2);
    pub const Data: Self = Self(3);
    pub const Bss: Self = Self(4);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageSymbol {
    pub section: Section,
    pub offset: u64,
    pub code_align: u32,
    pub code_window: u32,
}
impl Default for ImageSymbol {
    fn default() -> Self {
        Self {
            section: Section::Undefined,
            offset: 0,
            code_align: 16,
            code_window: 1,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataFixup {
    pub section: Section,
    pub offset: u64,
    pub target: u32,
    pub addend: i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RodataPc32Fixup {
    pub rodata_offset: u64,
    pub target: u32,
    pub addend: i64,
    pub owner: u32,
}

pub struct Image {
    pub target: Target,
    pub(crate) text_: Vec<u8>,
    pub(crate) rodata_: Vec<u8>,
    pub(crate) data_: Vec<u8>,
    pub(crate) bss_size_: u64,
    pub(crate) symbols_: Vec<ImageSymbol>,
    pub(crate) locals_: Vec<ImageSymbol>,
    pub(crate) undefined_: ImageSymbol,
    pub(crate) code_fixups_: Vec<CodeFixup>,
    pub(crate) data_fixups_: Vec<DataFixup>,
    pub(crate) rodata_pc32_fixups_: Vec<RodataPc32Fixup>,
    pub(crate) constants_: UnorderedMap<PathKey, u32>,
    pub(crate) text_address_: u64,
    pub(crate) rodata_address_: u64,
    pub(crate) data_address_: u64,
    pub(crate) bss_address_: u64,
}

impl Image {
    pub fn text(&mut self) -> &mut Vec<u8> {
        &mut self.text_
    }
    pub fn rodata(&mut self) -> &mut Vec<u8> {
        &mut self.rodata_
    }
    pub fn data(&mut self) -> &mut Vec<u8> {
        &mut self.data_
    }
    pub fn text_const(&self) -> &Vec<u8> {
        &self.text_
    }
    pub fn rodata_const(&self) -> &Vec<u8> {
        &self.rodata_
    }
    pub fn data_const(&self) -> &Vec<u8> {
        &self.data_
    }

    pub const kLocalSymbols: u32 = 0x4000_0000;

    pub fn symbol(&self, symbol: u32) -> &ImageSymbol {
        if symbol >= Self::kLocalSymbols {
            return &self.locals_[symbol.wrapping_sub(Self::kLocalSymbols) as usize];
        }
        if (symbol as usize) < self.symbols_.len() {
            &self.symbols_[symbol as usize]
        } else {
            &self.undefined_
        }
    }
    pub fn local_count(&self) -> u32 {
        self.locals_.len() as u32
    }
    pub fn code_fixups(&self) -> &Vec<CodeFixup> {
        &self.code_fixups_
    }
    pub fn data_fixups(&self) -> &Vec<DataFixup> {
        &self.data_fixups_
    }
    pub fn rodata_pc32_fixups(&self) -> &[RodataPc32Fixup] {
        &self.rodata_pc32_fixups_
    }
    pub fn bss_size(&self) -> u64 {
        self.bss_size_
    }
}

impl Drop for Image {
    fn drop(&mut self) {
        // C++ releases members in reverse declaration order. Empty replacements
        // let Rust's subsequent automatic member drops do no further work.
        drop(std::mem::replace(&mut self.constants_, UnorderedMap::new()));
        drop(std::mem::take(&mut self.rodata_pc32_fixups_));
        drop(std::mem::take(&mut self.data_fixups_));
        drop(std::mem::take(&mut self.code_fixups_));
        drop(std::mem::take(&mut self.locals_));
        drop(std::mem::take(&mut self.symbols_));
        drop(std::mem::take(&mut self.data_));
        drop(std::mem::take(&mut self.rodata_));
        drop(std::mem::take(&mut self.text_));
    }
}
