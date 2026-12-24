use super::target_model_h::Architecture;
use crate::compat::byte_string::ByteString;
use std::convert::Infallible;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SectionKind {
    Null,
    Text,
    Rodata,
    Data,
    Bss,
    InitArray,
    FiniArray,
    TlsData,
    TlsBss,
    Metadata,
    MetadataStrings,
}
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Binding {
    Local,
    Global,
    Weak,
}
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SymbolType {
    None,
    Object,
    Function,
    Section,
    File,
    Tls,
}
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    Default,
    Internal,
    Hidden,
    Protected,
}

pub const kUndefinedSection: u32 = 0;
pub const kAbsoluteSection: u32 = 0xfffffff1;
pub const kCommonSection: u32 = 0xfffffff2;
pub const kNoGroup: u32 = 0xffffffff;

// A C++ unscoped enum admits the numeric types read from ELF, including unknown
// values. Its constants remain u32 rather than constructing invalid Rust enums.
pub type RelocationType = u32;
pub const R_X86_64_NONE: RelocationType = 0;
pub const R_X86_64_64: RelocationType = 1;
pub const R_X86_64_PC32: RelocationType = 2;
pub const R_X86_64_PLT32: RelocationType = 4;
pub const R_X86_64_GOTPCREL: RelocationType = 9;
pub const R_X86_64_32: RelocationType = 10;
pub const R_X86_64_32S: RelocationType = 11;
pub const R_X86_64_16: RelocationType = 12;
pub const R_X86_64_PC16: RelocationType = 13;
pub const R_X86_64_8: RelocationType = 14;
pub const R_X86_64_PC8: RelocationType = 15;
pub const R_X86_64_GOTTPOFF: RelocationType = 22;
pub const R_X86_64_TPOFF32: RelocationType = 23;
pub const R_X86_64_PC64: RelocationType = 24;
pub const R_X86_64_GOTOFF64: RelocationType = 25;
pub const R_X86_64_GOTPC32: RelocationType = 26;
pub const R_X86_64_GOTPC64: RelocationType = 29;
pub const R_X86_64_GOTPC32_TLSDESC: RelocationType = 34;
pub const R_X86_64_TLSDESC_CALL: RelocationType = 35;
pub const R_X86_64_GOTPCRELX: RelocationType = 41;
pub const R_X86_64_REX_GOTPCRELX: RelocationType = 42;
pub const R_I386_GOT: RelocationType = 0x10001;
pub const R_I386_GOTPC: RelocationType = 0x10002;
// A Darwin thread-local descriptor, resolved by __tlv_bootstrap.
pub const R_MACHO_TLV: RelocationType = 0x10000;

pub fn x86_absolute_relocation(bytes: u32, sign_extended: bool) -> u32 {
    match bytes {
        8 => R_X86_64_64,
        4 if sign_extended => R_X86_64_32S,
        4 => R_X86_64_32,
        2 => R_X86_64_16,
        _ => R_X86_64_8,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Relocation {
    pub offset: u64,
    pub r#type: u32,
    pub symbol: u32,
    pub addend: i64,
}
#[repr(C)]
pub struct Section {
    pub name: u32,
    pub kind: SectionKind,
    pub align: u64,
    pub size: u64,
    pub bytes: Vec<u8>,
    pub relocations: Vec<Relocation>,
    pub group: u32,
    pub merge_size: u32,
    pub merge_strings: bool,
    pub elf_note: bool,
    /// ELF link-order target in the object section table. Zero means none.
    pub link_order: u32,
}
impl Default for Section {
    fn default() -> Self {
        Self {
            name: 0,
            kind: SectionKind::Null,
            align: 1,
            size: 0,
            bytes: Vec::new(),
            relocations: Vec::new(),
            group: kNoGroup,
            merge_size: 0,
            merge_strings: false,
            elf_note: false,
            link_order: 0,
        }
    }
}
impl Drop for Section {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.relocations));
        drop(std::mem::take(&mut self.bytes));
    }
}
pub struct AssemblyString {
    pub section: u32,
    pub offset: u64,
    pub size: u32,
}
pub struct AssemblyFragment {
    pub section: u32,
    pub offset: u64,
    pub text: ByteString,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Symbol {
    pub name: u32,
    pub binding: Binding,
    pub r#type: SymbolType,
    pub visibility: Visibility,
    pub alternate_entry: bool,
    pub section: u32,
    pub value: u64,
    pub size: u64,
}
impl Default for Symbol {
    fn default() -> Self {
        Self {
            name: 0,
            binding: Binding::Local,
            r#type: SymbolType::None,
            visibility: Visibility::Default,
            alternate_entry: false,
            section: kUndefinedSection,
            value: 0,
            size: 0,
        }
    }
}
#[repr(C)]
pub struct Group {
    pub signature: u32,
    pub sections: Vec<u32>,
}

pub struct ObjectFile {
    pub architecture: Architecture,
    pub path: ByteString,
    pub strings: Vec<u8>,
    pub sections: Vec<Section>,
    pub symbols: Vec<Symbol>,
    pub groups: Vec<Group>,
    pub assembly_text: bool,
    pub assembly_strings: Vec<AssemblyString>,
    pub assembly_fragments: Vec<AssemblyFragment>,
    pub assembly_symbols: Vec<u32>,
}
impl ObjectFile {
    pub fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }
    pub fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }
    pub fn move_construct(other: &mut Self) -> Self {
        Self {
            architecture: other.architecture,
            path: std::mem::replace(&mut other.path, ByteString::new()),
            strings: std::mem::take(&mut other.strings),
            sections: std::mem::take(&mut other.sections),
            symbols: std::mem::take(&mut other.symbols),
            groups: std::mem::take(&mut other.groups),
            assembly_text: other.assembly_text,
            assembly_strings: std::mem::take(&mut other.assembly_strings),
            assembly_fragments: std::mem::take(&mut other.assembly_fragments),
            assembly_symbols: std::mem::take(&mut other.assembly_symbols),
        }
    }
    /// A disjoint source, or None for C++ self-move.
    pub fn move_assign(&mut self, other: Option<&mut Self>) -> &mut Self {
        if let Some(other) = other {
            self.architecture = other.architecture;
            self.path.move_assign_from(&mut other.path);
            self.strings = std::mem::take(&mut other.strings);
            self.sections = std::mem::take(&mut other.sections);
            self.symbols = std::mem::take(&mut other.symbols);
            self.groups = std::mem::take(&mut other.groups);
            self.assembly_text = other.assembly_text;
            self.assembly_strings = std::mem::take(&mut other.assembly_strings);
            self.assembly_fragments = std::mem::take(&mut other.assembly_fragments);
            self.assembly_symbols = std::mem::take(&mut other.assembly_symbols);
        } else {
            self.path.assign(b"").unwrap();
            self.strings = Vec::new();
            self.sections = Vec::new();
            self.symbols = Vec::new();
            self.groups = Vec::new();
            self.assembly_strings = Vec::new();
            self.assembly_fragments = Vec::new();
            self.assembly_symbols = Vec::new();
        }
        self
    }
    pub fn add_string_string(&mut self, text: &ByteString) -> Result<u32, crate::compat::BadAlloc> {
        self.add_string(text.as_bytes())
    }
    pub fn string(&self, offset: u32) -> *const u8 {
        let data = if self.strings.capacity() == 0 {
            std::ptr::null()
        } else {
            self.strings.as_ptr()
        };
        data.wrapping_add(offset as usize)
    }
    pub fn symbol_name(&self, symbol: u32) -> *const u8 {
        self.string(self.symbols[symbol as usize].name)
    }
    /// symbol_name read as a C string, up to its first NUL. The checks fire
    /// only where the C++ reads outside the table: a name offset past its end
    /// or an unterminated entry.
    pub fn symbol_name_cstr(&self, symbol: u32) -> &std::ffi::CStr {
        let start = self.symbols[symbol as usize].name as usize;
        std::ffi::CStr::from_bytes_until_nul(&self.strings[start..])
            .expect("symbol name inside the string table")
    }
}
impl Drop for ObjectFile {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.assembly_symbols));
        drop(std::mem::take(&mut self.assembly_fragments));
        drop(std::mem::take(&mut self.assembly_strings));
        drop(std::mem::take(&mut self.groups));
        drop(std::mem::take(&mut self.symbols));
        drop(std::mem::take(&mut self.sections));
        drop(std::mem::take(&mut self.strings));
        drop(std::mem::replace(&mut self.path, ByteString::new()));
    }
}
