use super::allocation_cpp::Error;
use super::backend_error_h::BackendError;
use super::elf_format_h::*;
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::object_file_h::*;
use super::target_model_h::Architecture;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::file_output::FileOutput;
use crate::compat::output_stream::{ClassicOutputStream, OutputStream};
use crate::compat::unordered_set::UnorderedSet;
use crate::compat::{BadAlloc, decimal, host_metrics, sort, stable_sort, stdio, vector};
use std::ffi::CStr;

#[repr(C)]
#[derive(Default)]
struct OutputSection<'a> {
    name: u32,
    r#type: u32,
    flags: u64,
    offset: u64,
    size: u64,
    link: u32,
    info: u32,
    align: u64,
    entry_size: u64,
    bytes: Option<&'a Vec<u8>>,
    built: Vec<u8>,
}

fn section_type(kind: SectionKind) -> u32 {
    match kind {
        SectionKind::Bss | SectionKind::TlsBss => kShtNobits,
        SectionKind::InitArray => kShtInitArray,
        SectionKind::FiniArray => kShtFiniArray,
        _ => kShtProgbits,
    }
}
fn section_kind_flags(kind: SectionKind) -> u64 {
    match kind {
        SectionKind::Text => kShfAlloc | kShfExecinstr,
        SectionKind::Rodata => kShfAlloc,
        SectionKind::Null | SectionKind::Metadata => 0,
        SectionKind::MetadataStrings => kShfMerge | kShfStrings,
        SectionKind::TlsData | SectionKind::TlsBss => kShfAlloc | kShfWrite | kShfTls,
        _ => kShfAlloc | kShfWrite,
    }
}
fn section_flags(section: &Section) -> u64 {
    section_kind_flags(section.kind)
        | if section.merge_size != 0 {
            kShfMerge
        } else {
            0
        }
        | if section.merge_strings {
            kShfStrings
        } else {
            0
        }
        | if section.group != kNoGroup {
            kShfGroup
        } else {
            0
        }
}
fn merge_entry_size(section: &Section) -> u32 {
    if section.kind == SectionKind::MetadataStrings {
        1
    } else {
        section.merge_size
    }
}
fn binding_code(binding: Binding) -> u8 {
    if binding == Binding::Local {
        kStbLocal
    } else if binding == Binding::Weak {
        kStbWeak
    } else {
        kStbGlobal
    }
}
fn type_code(r#type: SymbolType) -> u8 {
    match r#type {
        SymbolType::Object => kSttObject,
        SymbolType::Function => kSttFunc,
        SymbolType::Section => kSttSection,
        SymbolType::File => kSttFile,
        SymbolType::Tls => kSttTls,
        _ => kSttNotype,
    }
}
#[derive(Default)]
struct WordHash;
impl FlatMapHash<u64> for WordHash {
    fn hash(&self, key: &u64) -> u64 {
        *key as usize as u64
    }
}

struct I386Relocation {
    r#type: u8,
    width: u8,
}

fn i386_relocation(r#type: u32) -> Result<I386Relocation, Error> {
    let (r#type, width) = match r#type {
        R_X86_64_32 | R_X86_64_32S => (1, 4),
        R_X86_64_PC32 => (2, 4),
        R_X86_64_PLT32 => (4, 4),
        R_I386_GOT => (3, 4),
        R_I386_GOTPC => (10, 4),
        R_X86_64_16 => (20, 2),
        R_X86_64_PC16 => (21, 2),
        R_X86_64_8 => (22, 1),
        R_X86_64_PC8 => (23, 1),
        _ => return Err(BackendError::from_cstr(c"unsupported i386 relocation")?.into()),
    };
    Ok(I386Relocation { r#type, width })
}

fn mark_referenced_symbols<Index: From<u8>>(object: &ObjectFile, marks: &mut [Index]) {
    for section in &object.sections {
        for relocation in &section.relocations {
            marks[relocation.symbol as usize] = 1.into();
        }
    }
    for &symbol in &object.assembly_symbols {
        marks[symbol as usize] = 1.into();
    }
}

struct Encoder<'a, const ELF32: bool> {
    object_: &'a ObjectFile,
    sections_: Vec<OutputSection<'a>>,
    names_: Vec<u8>,
    content_index_: Vec<u32>,
    rela_index_: Vec<u32>,
    symbol_index_: Vec<u32>,
    section_names_: FlatMap<u64, u32, WordHash>,
    group_name_: u32,
    symbol_count_: u32,
    first_global_: u32,
    symtab_: u32,
    strtab_: u32,
    shstrtab_: u32,
    extended_: bool,
    has_stack_note_: bool,
}
impl<'a, const ELF32: bool> Encoder<'a, ELF32> {
    fn new(object: &'a ObjectFile) -> Result<Self, BadAlloc> {
        let mut names = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut names, 1, 0));
        Ok(Self {
            object_: object,
            sections_: Vec::new(),
            names_: names,
            content_index_: Vec::new(),
            rela_index_: Vec::new(),
            symbol_index_: Vec::new(),
            section_names_: FlatMap::new(),
            group_name_: 0,
            symbol_count_: 1,
            first_global_: 1,
            symtab_: 0,
            strtab_: 0,
            shstrtab_: 0,
            extended_: false,
            has_stack_note_: false,
        })
    }
    fn section_name(&mut self, rela: bool, name: u32) -> Result<u32, BadAlloc> {
        let key = ((rela as u64) << 32) | name as u64;
        if let Some(&mut known) = self.section_names_.find_mut(&key) {
            return Ok(known);
        }
        let offset = crate::compat::cpp_try!(self.name(
            if rela {
                if ELF32 { b".rel" } else { b".rela" }
            } else {
                b""
            },
            &self.object_.strings[name as usize..],
        ));
        crate::compat::cpp_try!(self.section_names_.insert(&key, &offset));
        Ok(offset)
    }
    // prefix is a literal's bytes before NUL; text is the bounded source
    // string storage. Its strlen demand remains AFTER inserting the prefix.
    fn name(&mut self, prefix: &[u8], text: &[u8]) -> Result<u32, BadAlloc> {
        let offset = self.names_.len() as u32;
        crate::compat::cpp_try!(vector::insert_copy(&mut self.names_, prefix));
        let length = text
            .iter()
            .position(|&b| b == 0)
            .expect("source C string terminator");
        crate::compat::cpp_try!(vector::insert_copy(&mut self.names_, &text[..length]));
        crate::compat::cpp_try!(vector::push(&mut self.names_, 0));
        Ok(offset)
    }
    fn number(&mut self) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(vector::assign(
            &mut self.content_index_,
            self.object_.sections.len(),
            0,
        ));
        crate::compat::cpp_try!(vector::assign(
            &mut self.rela_index_,
            self.object_.sections.len(),
            0,
        ));
        let mut next = 1u32.wrapping_add(self.object_.groups.len() as u32);
        for s in 1..self.object_.sections.len() {
            self.content_index_[s] = next;
            next = next.wrapping_add(1);
        }
        for s in 1..self.object_.sections.len() {
            if !self.object_.sections[s].relocations.is_empty() {
                self.rela_index_[s] = next;
                next = next.wrapping_add(1);
            }
        }
        self.extended_ = next > kShnLoreserve;
        self.symtab_ = next;
        next = next.wrapping_add(1);
        self.strtab_ = next;
        next = next.wrapping_add(1);
        if self.extended_ {
            next = next.wrapping_add(1);
        }
        self.shstrtab_ = next;
        if !ELF32 && self.object_.architecture == Architecture::AArch64 {
            self.number_symbols::<true>()
        } else {
            self.number_symbols::<false>()
        }
    }
    fn number_symbols<const PRUNE_UNDEFINED: bool>(&mut self) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(vector::assign(
            &mut self.symbol_index_,
            self.object_.symbols.len(),
            0,
        ));
        if PRUNE_UNDEFINED {
            mark_referenced_symbols(self.object_, &mut self.symbol_index_);
            for group in &self.object_.groups {
                self.symbol_index_[group.signature as usize] = 1;
            }
            self.symbol_index_[0] = 0;
        }
        let keep = |i: usize, symbol_index: &[u32]| {
            !PRUNE_UNDEFINED
                || self.object_.symbols[i].section != kUndefinedSection
                || symbol_index[i] != 0
        };
        for i in 1..self.object_.symbols.len() {
            if self.object_.symbols[i].binding == Binding::Local && keep(i, &self.symbol_index_) {
                self.symbol_index_[i] = self.symbol_count_;
                self.symbol_count_ = self.symbol_count_.wrapping_add(1);
            }
        }
        self.first_global_ = self.symbol_count_;
        for i in 1..self.object_.symbols.len() {
            if self.object_.symbols[i].binding != Binding::Local && keep(i, &self.symbol_index_) {
                self.symbol_index_[i] = self.symbol_count_;
                self.symbol_count_ = self.symbol_count_.wrapping_add(1);
            }
        }
        Ok(())
    }
    fn add_groups(&mut self) -> Result<(), BadAlloc> {
        for group in &self.object_.groups {
            let mut section = OutputSection::default();
            if self.group_name_ == 0 {
                self.group_name_ = crate::compat::cpp_try!(self.name(b".group", b"\0"));
            }
            section.name = self.group_name_;
            section.r#type = kShtGroup;
            section.link = self.symtab_;
            section.info = self.symbol_index_[group.signature as usize];
            section.align = 4;
            section.entry_size = 4;
            crate::compat::cpp_try!(put32(&mut section.built, kGrpComdat as u64));
            for &member in &group.sections {
                crate::compat::cpp_try!(put32(
                    &mut section.built,
                    self.content_index_[member as usize] as u64,
                ));
                if self.rela_index_[member as usize] != 0 {
                    crate::compat::cpp_try!(put32(
                        &mut section.built,
                        self.rela_index_[member as usize] as u64,
                    ));
                }
            }
            crate::compat::cpp_try!(vector::push(&mut self.sections_, section));
        }
        Ok(())
    }
    fn add_contents(&mut self) -> Result<(), BadAlloc> {
        for s in 1..self.object_.sections.len() {
            let from = &self.object_.sections[s];
            let defaults = OutputSection::default();
            let mut section = OutputSection {
                name: crate::compat::cpp_try!(self.section_name(false, from.name)),
                ..defaults
            };
            if from.kind == SectionKind::Metadata
                && CStr::from_bytes_until_nul(&self.object_.strings[from.name as usize..])
                    .expect("source section name terminator")
                    == c".note.GNU-stack"
            {
                self.has_stack_note_ = true;
            }
            section.r#type = if from.elf_note {
                kShtNote
            } else {
                section_type(from.kind)
            };
            section.flags = section_flags(from);
            if from.link_order != 0 {
                section.flags |= kShfLinkOrder;
                section.link = self.content_index_[from.link_order as usize];
            }
            let nobits = from.kind == SectionKind::Bss || from.kind == SectionKind::TlsBss;
            section.size = if nobits {
                from.size
            } else {
                from.bytes.len() as u64
            };
            section.align = from.align;
            section.entry_size =
                if from.kind == SectionKind::InitArray || from.kind == SectionKind::FiniArray {
                    if ELF32 { 4 } else { 8 }
                } else {
                    0
                };
            if section.flags & kShfMerge != 0 {
                section.entry_size = merge_entry_size(from) as u64;
            }
            section.bytes = if nobits { None } else { Some(&from.bytes) };
            crate::compat::cpp_try!(vector::push(&mut self.sections_, section));
        }
        Ok(())
    }
    fn add_relocations(&mut self) -> Result<(), Error> {
        for s in 1..self.object_.sections.len() {
            let from = &self.object_.sections[s];
            if from.relocations.is_empty() {
                continue;
            }
            let defaults = OutputSection::default();
            let mut section = OutputSection {
                name: crate::compat::cpp_try!(self.section_name(true, from.name)),
                r#type: if ELF32 { kShtRel } else { kShtRela },
                flags: kShfInfoLink | if from.group != kNoGroup { kShfGroup } else { 0 },
                link: self.symtab_,
                info: self.content_index_[s],
                align: if ELF32 { 4 } else { 8 },
                entry_size: if ELF32 { 8 } else { kRelaBytes as u64 },
                ..defaults
            };
            crate::compat::cpp_try!(vector::reserve(
                &mut section.built,
                from.relocations
                    .len()
                    .wrapping_mul(section.entry_size as usize),
            ));
            for relocation in &from.relocations {
                let index = self.symbol_index_[relocation.symbol as usize];
                Self::put_word(&mut section.built, relocation.offset)?;
                if ELF32 {
                    if index > 0xffffff {
                        return Err(BackendError::from_cstr(
                            c"i386 relocation symbol index exceeds 24 bits",
                        )?
                        .into());
                    }
                    put32(
                        &mut section.built,
                        ((index << 8) | i386_relocation(relocation.r#type)?.r#type as u32) as u64,
                    )?;
                } else {
                    put64(
                        &mut section.built,
                        ((index as u64) << 32) | relocation.r#type as u64,
                    )?;
                    put64(&mut section.built, relocation.addend as u64)?;
                }
            }
            crate::compat::cpp_try!(vector::push(&mut self.sections_, section));
        }
        Ok(())
    }
    fn add_symbols(&mut self) -> Result<(), Error> {
        let defaults = OutputSection::default();
        let mut table = OutputSection {
            name: crate::compat::cpp_try!(self.name(b".symtab", b"\0")),
            r#type: kShtSymtab,
            link: self.strtab_,
            info: self.first_global_,
            align: if ELF32 { 4 } else { 8 },
            entry_size: if ELF32 { 16 } else { kSymbolBytes as u64 },
            ..defaults
        };
        let mut indexes = OutputSection::default();
        let mut order = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut order,
            self.symbol_count_ as usize,
            0u32,
        ));
        for i in 1..self.object_.symbols.len() {
            order[self.symbol_index_[i] as usize] = i as u32;
        }
        crate::compat::cpp_try!(vector::reserve(
            &mut table.built,
            table.entry_size.wrapping_mul(self.symbol_count_ as u64) as usize,
        ));
        crate::compat::cpp_try!(vector::resize(
            &mut table.built,
            table.entry_size as usize,
            0
        ));
        if self.extended_ {
            crate::compat::cpp_try!(put32(&mut indexes.built, 0));
        }
        for k in 1..self.symbol_count_ {
            let symbol = &self.object_.symbols[order[k as usize] as usize];
            let mut index = symbol.section;
            let mut escaped = false;
            if index == kAbsoluteSection || index == kCommonSection {
                index = if index == kAbsoluteSection {
                    kShnAbs
                } else {
                    kShnCommon
                };
            } else if index != kUndefinedSection {
                index = self.content_index_[index as usize];
                escaped = index >= kShnLoreserve;
            }
            crate::compat::cpp_try!(put32(&mut table.built, symbol.name as u64));
            if ELF32 {
                Self::put_word(
                    &mut table.built,
                    if index == kShnAbs {
                        symbol.value as u32 as u64
                    } else {
                        symbol.value
                    },
                )?;
                Self::put_word(&mut table.built, symbol.size)?;
            }
            crate::compat::cpp_try!(vector::push(
                &mut table.built,
                (binding_code(symbol.binding) << 4) | type_code(symbol.r#type),
            ));
            crate::compat::cpp_try!(vector::push(&mut table.built, symbol.visibility as u8,));
            crate::compat::cpp_try!(put16(
                &mut table.built,
                if escaped { kShnXindex } else { index } as u64,
            ));
            if !ELF32 {
                put64(&mut table.built, symbol.value)?;
                put64(&mut table.built, symbol.size)?;
            }
            if self.extended_ {
                crate::compat::cpp_try!(put32(
                    &mut indexes.built,
                    if escaped { index } else { 0 } as u64,
                ));
            }
        }
        crate::compat::cpp_try!(vector::push(&mut self.sections_, table));
        let defaults = OutputSection::default();
        let mut strings = OutputSection {
            name: crate::compat::cpp_try!(self.name(b".strtab", b"\0")),
            r#type: kShtStrtab,
            align: 1,
            ..defaults
        };
        crate::compat::cpp_try!(vector::assign_copy(
            &mut strings.built,
            &self.object_.strings,
        ));
        crate::compat::cpp_try!(vector::push(&mut self.sections_, strings));
        if self.extended_ {
            indexes.name = crate::compat::cpp_try!(self.name(b".symtab_shndx", b"\0"));
            indexes.r#type = kShtSymtabShndx;
            indexes.link = self.symtab_;
            indexes.align = 4;
            indexes.entry_size = 4;
            crate::compat::cpp_try!(vector::push(&mut self.sections_, indexes));
        }
        Ok(())
    }
    fn encode(&mut self, out: &mut Vec<u8>) -> Result<(), Error> {
        crate::compat::cpp_try!(self.number());
        crate::compat::cpp_try!(vector::push(&mut self.sections_, OutputSection::default(),));
        crate::compat::cpp_try!(self.add_groups());
        crate::compat::cpp_try!(self.add_contents());
        crate::compat::cpp_try!(self.add_relocations());
        crate::compat::cpp_try!(self.add_symbols());
        let defaults = OutputSection::default();
        let mut shstrtab = OutputSection {
            name: crate::compat::cpp_try!(self.name(b".shstrtab", b"\0")),
            r#type: kShtStrtab,
            align: 1,
            ..defaults
        };
        let mut stack = OutputSection::default();
        if !self.has_stack_note_ {
            stack.name = crate::compat::cpp_try!(self.name(b".note.GNU-stack", b"\0"));
        }
        stack.r#type = kShtProgbits;
        stack.align = 1;
        crate::compat::cpp_try!(vector::assign_copy(&mut shstrtab.built, &self.names_));
        crate::compat::cpp_try!(vector::push(&mut self.sections_, shstrtab));
        if !self.has_stack_note_ {
            crate::compat::cpp_try!(vector::push(&mut self.sections_, stack));
        }
        self.write(out)
    }
    fn put_word(out: &mut Vec<u8>, word: u64) -> Result<(), Error> {
        if ELF32 {
            if word > u32::MAX as u64 {
                return Err(BackendError::from_cstr(c"ELF32 field exceeds 32 bits")?.into());
            }
            put32(out, word)?;
        } else {
            put64(out, word)?;
        }
        Ok(())
    }
    fn write_rel_addends(&self, out: &mut [u8]) -> Result<(), Error> {
        for s in 1..self.object_.sections.len() {
            let section = &self.object_.sections[s];
            for relocation in &section.relocations {
                let width = i386_relocation(relocation.r#type)?.width as u64;
                let size = section.bytes.len() as u64;
                if relocation.offset > size || width > size - relocation.offset {
                    return Err(BackendError::from_cstr(
                        c"i386 relocation field lies outside section contents",
                    )?
                    .into());
                }
                let offset = self.sections_[self.content_index_[s] as usize]
                    .offset
                    .wrapping_add(relocation.offset);
                let addend = relocation.addend as u64;
                for byte in 0..width {
                    out[offset.wrapping_add(byte) as usize] = (addend >> (8 * byte)) as u8;
                }
            }
        }
        Ok(())
    }
    fn write(&mut self, out: &mut Vec<u8>) -> Result<(), Error> {
        let header_size = if ELF32 { 52 } else { kElfHeaderBytes };
        let section_header_size = if ELF32 { 40 } else { kSectionHeaderBytes };
        let header_align = if ELF32 { 4 } else { 8 };
        let mut position = header_size as u64;
        for s in 1..self.sections_.len() {
            let section = &mut self.sections_[s];
            if section.bytes.is_none() && section.r#type != kShtNobits {
                section.size = section.built.len() as u64;
            }
            let align = if section.align == 0 { 1 } else { section.align };
            position = position.wrapping_add(align).wrapping_sub(1) & !align.wrapping_sub(1);
            section.offset = position;
            if section.r#type != kShtNobits {
                position = position.wrapping_add(section.size);
            }
        }
        let header_table = position.wrapping_add(header_align - 1) & !(header_align - 1);
        let count = self.sections_.len() as u32;
        if count >= kShnLoreserve {
            self.sections_[0].size = count as u64;
        }
        if self.shstrtab_ >= kShnLoreserve {
            self.sections_[0].link = self.shstrtab_;
        }
        out.clear();
        let image_size = header_table.wrapping_add((section_header_size as u64) * count as u64);
        if ELF32 && image_size > u32::MAX as u64 {
            return Err(
                BackendError::from_cstr(c"ELF32 object exceeds the file size limit")?.into(),
            );
        }
        // Every offset below is less than this size, so none of them is cut
        // short where the compiler has 32-bit addresses.
        let image_size = usize::try_from(image_size).map_err(|_| BadAlloc)?;
        crate::compat::cpp_try!(vector::reserve(out, image_size));
        crate::compat::cpp_try!(put_elf_ident(out, if ELF32 { 1 } else { 2 }));
        crate::compat::cpp_try!(put16(out, kEtRel as u64));
        put16(
            out,
            if ELF32 {
                kEm386
            } else if self.object_.architecture == Architecture::AArch64 {
                kEmAArch64
            } else {
                kEmX86_64
            } as u64,
        )?;
        crate::compat::cpp_try!(put32(out, 1));
        Self::put_word(out, 0)?;
        Self::put_word(out, 0)?;
        Self::put_word(out, header_table)?;
        crate::compat::cpp_try!(put32(out, 0));
        crate::compat::cpp_try!(put16(out, header_size as u64));
        crate::compat::cpp_try!(put16(out, 0));
        crate::compat::cpp_try!(put16(out, 0));
        crate::compat::cpp_try!(put16(out, section_header_size as u64));
        crate::compat::cpp_try!(put16(
            out,
            if count >= kShnLoreserve { 0 } else { count } as u64,
        ));
        crate::compat::cpp_try!(put16(
            out,
            if self.shstrtab_ >= kShnLoreserve {
                kShnXindex
            } else {
                self.shstrtab_
            } as u64,
        ));
        for s in 1..self.sections_.len() {
            let section = &self.sections_[s];
            if section.r#type == kShtNobits {
                continue;
            }
            crate::compat::cpp_try!(vector::resize(out, section.offset as usize, 0));
            let bytes = section.bytes.unwrap_or(&section.built);
            crate::compat::cpp_try!(vector::insert_copy(out, bytes));
        }
        if ELF32 {
            self.write_rel_addends(out)?;
        }
        crate::compat::cpp_try!(vector::resize(out, header_table as usize, 0));
        for section in &self.sections_ {
            crate::compat::cpp_try!(put32(out, section.name as u64));
            crate::compat::cpp_try!(put32(out, section.r#type as u64));
            Self::put_word(out, section.flags)?;
            Self::put_word(out, 0)?;
            Self::put_word(out, section.offset)?;
            Self::put_word(out, section.size)?;
            crate::compat::cpp_try!(put32(out, section.link as u64));
            crate::compat::cpp_try!(put32(out, section.info as u64));
            Self::put_word(out, section.align)?;
            Self::put_word(out, section.entry_size)?;
        }
        Ok(())
    }
}
impl<const ELF32: bool> Drop for Encoder<'_, ELF32> {
    fn drop(&mut self) {
        drop(std::mem::replace(&mut self.section_names_, FlatMap::new()));
        drop(std::mem::take(&mut self.symbol_index_));
        drop(std::mem::take(&mut self.rela_index_));
        drop(std::mem::take(&mut self.content_index_));
        drop(std::mem::take(&mut self.names_));
        drop(std::mem::take(&mut self.sections_));
    }
}
pub fn encode_elf_object(object: &ObjectFile, out: &mut Vec<u8>) -> Result<(), Error> {
    if object.architecture == Architecture::I386 {
        Encoder::<true>::new(object)?.encode(out)
    } else {
        Encoder::<false>::new(object)?.encode(out)
    }
}
pub fn write_elf_object(
    object: &ObjectFile,
    path: &ByteString,
    error: &mut ByteString,
) -> Result<bool, Error> {
    let mut image = Vec::new();
    crate::compat::cpp_try!(encode_elf_object(object, &mut image));
    let Some(mut file) = stdio::Stream::open_terminated(path.as_bytes_with_nul(), c"wb") else {
        error.move_assign(ByteString::concat(b"cannot write ", path.as_bytes())?);
        return Ok(false);
    };
    let written = file.write(&image) == image.len();
    // fclose consumes the stream even after a short write.
    let closed = file.close() == 0;
    if !written || !closed {
        error.move_assign(ByteString::concat(b"cannot write ", path.as_bytes())?);
        return Ok(false);
    }
    Ok(true)
}

fn assembly_quote(out: &mut dyn OutputStream, bytes: &[u8]) {
    out.insert_char(b'"');
    for &byte in bytes {
        if byte == b'"' || byte == b'\\' {
            out.insert_char(b'\\');
            out.insert_char(byte);
        } else if (32..127).contains(&byte) {
            out.insert_char(byte);
        } else {
            out.insert_char(b'\\');
            out.insert_char(b'0' + (byte >> 6));
            out.insert_char(b'0' + ((byte >> 3) & 7));
            out.insert_char(b'0' + (byte & 7));
        }
    }
    out.insert_char(b'"');
}

fn assembly_quote_string(out: &mut dyn OutputStream, text: &ByteString) {
    assembly_quote(out, text.as_bytes());
}

fn aarch64_assembly_relocation(r#type: u32) -> Option<&'static [u8]> {
    use super::aarch64_link_h::*;
    Some(match r#type {
        Abs64 => b"R_AARCH64_ABS64",
        Abs32 => b"R_AARCH64_ABS32",
        Prel32 => b"R_AARCH64_PREL32",
        AdrPrelLo21 => b"R_AARCH64_ADR_PREL_LO21",
        AdrPrelPage21 => b"R_AARCH64_ADR_PREL_PG_HI21",
        AddLo12 => b"R_AARCH64_ADD_ABS_LO12_NC",
        Ldst8Lo12 => b"R_AARCH64_LDST8_ABS_LO12_NC",
        TestBranch14 => b"R_AARCH64_TSTBR14",
        CondBranch19 => b"R_AARCH64_CONDBR19",
        Jump26 => b"R_AARCH64_JUMP26",
        Call26 => b"R_AARCH64_CALL26",
        Ldst16Lo12 => b"R_AARCH64_LDST16_ABS_LO12_NC",
        Ldst32Lo12 => b"R_AARCH64_LDST32_ABS_LO12_NC",
        Ldst64Lo12 => b"R_AARCH64_LDST64_ABS_LO12_NC",
        Ldst128Lo12 => b"R_AARCH64_LDST128_ABS_LO12_NC",
        GotPage => b"R_AARCH64_ADR_GOT_PAGE",
        GotLo12 => b"R_AARCH64_LD64_GOT_LO12_NC",
        TlsGotPage => b"R_AARCH64_TLSIE_ADR_GOTTPREL_PAGE21",
        TlsGotLo12 => b"R_AARCH64_TLSIE_LD64_GOTTPREL_LO12_NC",
        TlsAddHi12 => b"R_AARCH64_TLSLE_ADD_TPREL_HI12",
        TlsAddLo12 => b"R_AARCH64_TLSLE_ADD_TPREL_LO12_NC",
        TlsDescriptorPage => b"R_AARCH64_TLSDESC_ADR_PAGE21",
        TlsDescriptorLoad => b"R_AARCH64_TLSDESC_LD64_LO12",
        TlsDescriptorLo12 => b"R_AARCH64_TLSDESC_ADD_LO12",
        TlsDescriptorCall => b"R_AARCH64_TLSDESC_CALL",
        _ => return None,
    })
}

fn assembly_relocation(r#type: u32) -> Option<&'static [u8]> {
    Some(match r#type {
        R_X86_64_NONE => b"R_X86_64_NONE",
        R_X86_64_64 => b"R_X86_64_64",
        R_X86_64_PC32 => b"R_X86_64_PC32",
        R_X86_64_PLT32 => b"R_X86_64_PLT32",
        R_X86_64_GOTPCREL => b"R_X86_64_GOTPCREL",
        R_X86_64_32 => b"R_X86_64_32",
        R_X86_64_32S => b"R_X86_64_32S",
        R_X86_64_16 => b"R_X86_64_16",
        R_X86_64_PC16 => b"R_X86_64_PC16",
        R_X86_64_8 => b"R_X86_64_8",
        R_X86_64_PC8 => b"R_X86_64_PC8",
        R_X86_64_GOTTPOFF => b"R_X86_64_GOTTPOFF",
        R_X86_64_TPOFF32 => b"R_X86_64_TPOFF32",
        R_X86_64_PC64 => b"R_X86_64_PC64",
        R_X86_64_GOTOFF64 => b"R_X86_64_GOTOFF64",
        R_X86_64_GOTPC32 => b"R_X86_64_GOTPC32",
        R_X86_64_GOTPC64 => b"R_X86_64_GOTPC64",
        R_X86_64_GOTPC32_TLSDESC => b"R_X86_64_GOTPC32_TLSDESC",
        R_X86_64_TLSDESC_CALL => b"R_X86_64_TLSDESC_CALL",
        R_X86_64_GOTPCRELX => b"R_X86_64_GOTPCRELX",
        R_X86_64_REX_GOTPCRELX => b"R_X86_64_REX_GOTPCRELX",
        _ => return None,
    })
}

/// A size or an offset of the target.
fn insert_number(out: &mut dyn OutputStream, value: u64) {
    let mut buffer = [0; 20];
    out.insert_bytes(host_metrics::decimal_unsigned(value, &mut buffer));
}

// The borrowed inputs are never mutated during a listing. The owned fields
// are declared in C++ destruction order, including on constructor failure.
struct AssemblyWriter<'a, 'b> {
    anchors_: Vec<Vec<u64>>,
    fragments_: Vec<Vec<&'a AssemblyFragment>>,
    strings_: Vec<Vec<AssemblyString>>,
    definitions_: Vec<Vec<u32>>,
    sections_: Vec<ByteString>,
    symbols_: Vec<ByteString>,
    object_: &'a ObjectFile,
    out_: &'b mut dyn OutputStream,
}

impl<'a, 'b> AssemblyWriter<'a, 'b> {
    fn new(object: &'a ObjectFile, out: &'b mut dyn OutputStream) -> Result<Self, StringError> {
        let mut writer = Self {
            object_: object,
            out_: out,
            symbols_: vector_construct(object.symbols.len(), ByteString::new)?,
            sections_: vector_construct(object.sections.len(), ByteString::new)?,
            definitions_: vector_construct(object.sections.len(), Vec::new)?,
            strings_: vector_construct(object.sections.len(), Vec::new)?,
            fragments_: vector_construct(object.sections.len(), Vec::new)?,
            anchors_: vector_construct(object.sections.len(), Vec::new)?,
        };
        let mut used = UnorderedSet::<ByteString>::new();
        for i in 1..object.symbols.len() {
            let name = object_name(object, object.symbols[i].name);
            writer.symbols_[i].assign(name)?;
            used.insert(writer.symbols_[i].as_bytes())?;
            let section = object.symbols[i].section as usize;
            if section < writer.definitions_.len() {
                vector::push(&mut writer.definitions_[section], i as u32)?;
            }
        }
        let mut names = 0u64;
        let mut local_name = || -> Result<ByteString, StringError> {
            loop {
                let mut name = decimal::unsigned(names)?;
                names = names.wrapping_add(1);
                name.insert_prefix(b".Lcppgm.")?;
                if used.insert_new(name.as_bytes())? {
                    return Ok(name);
                }
            }
        };
        for i in 1..writer.sections_.len() {
            writer.sections_[i] = local_name()?;
            stable_sort::stable_sort(&mut writer.definitions_[i], |&a, &b| {
                object.symbols[a as usize].value < object.symbols[b as usize].value
            });
        }
        for name in &mut writer.symbols_[1..] {
            if name.as_bytes().is_empty() {
                *name = local_name()?;
            }
        }
        for span in &object.assembly_strings {
            vector::push(
                &mut writer.strings_[span.section as usize],
                AssemblyString {
                    section: span.section,
                    offset: span.offset,
                    size: span.size,
                },
            )?;
        }
        for fragment in &object.assembly_fragments {
            vector::push(&mut writer.fragments_[fragment.section as usize], fragment)?;
        }
        for section in 1..writer.sections_.len() {
            if writer.fragments_[section].is_empty() {
                continue;
            }
            let offsets = &mut writer.anchors_[section];
            for relocation in &object.sections[section].relocations {
                vector::push(offsets, relocation.offset)?;
            }
            for &id in &writer.definitions_[section] {
                let symbol = &object.symbols[id as usize];
                if symbol.size != 0
                    && symbol.value.wrapping_add(symbol.size) <= object.sections[section].size
                {
                    vector::push(offsets, symbol.value.wrapping_add(symbol.size))?;
                }
            }
            sort::sort(offsets, |a, b| a < b);
            offsets.dedup();
        }
        Ok(writer)
    }

    fn symbol(&mut self, index: u32) -> Result<(), StringError> {
        let symbol = &self.object_.symbols[index as usize];
        let name = &self.symbols_[index as usize];
        if symbol.binding != Binding::Local {
            self.out_
                .insert_bytes(if symbol.binding == Binding::Global {
                    b"\t.globl "
                } else {
                    b"\t.weak "
                });
            assembly_quote_string(self.out_, name);
            self.out_.insert_char(b'\n');
        }
        if symbol.visibility != Visibility::Default {
            let visibility: [&[u8]; 4] = [b"", b"\t.internal ", b"\t.hidden ", b"\t.protected "];
            self.out_
                .insert_bytes(visibility[symbol.visibility as usize]);
            assembly_quote_string(self.out_, name);
            self.out_.insert_char(b'\n');
        }
        let r#type: Option<&[u8]> = match symbol.r#type {
            SymbolType::Function => Some(b"function"),
            SymbolType::Object => Some(b"object"),
            SymbolType::Tls => Some(b"tls_object"),
            _ => None,
        };
        if let Some(r#type) = r#type {
            self.out_.insert_bytes(b"\t.type ");
            assembly_quote_string(self.out_, name);
            self.out_.insert_bytes(b", @");
            self.out_.insert_bytes(r#type);
            self.out_.insert_char(b'\n');
        }
        if symbol.section == kUndefinedSection {
            return Ok(());
        }
        if symbol.section == kCommonSection || symbol.section == kAbsoluteSection {
            self.out_.insert_bytes(if symbol.section == kCommonSection {
                b"\t.comm "
            } else {
                b"\t.set "
            });
            assembly_quote_string(self.out_, name);
            self.out_.insert_bytes(b", ");
            if symbol.section == kCommonSection {
                insert_number(self.out_, symbol.size);
                self.out_.insert_bytes(b", ");
            }
            insert_number(self.out_, symbol.value);
            self.out_.insert_char(b'\n');
            return Ok(());
        }
        let section = symbol.section as usize;
        if symbol.value > self.object_.sections[section].size {
            self.out_.insert_bytes(b"\t.set ");
            assembly_quote_string(self.out_, name);
            self.out_.insert_bytes(b", ");
            self.out_.insert_bytes(self.sections_[section].as_bytes());
            self.out_.insert_char(b'+');
            insert_number(self.out_, symbol.value);
            self.out_.insert_char(b'\n');
        } else {
            assembly_quote_string(self.out_, name);
            self.out_.insert_bytes(b":\n");
        }
        if symbol.size != 0 {
            self.out_.insert_bytes(b"\t.size ");
            assembly_quote_string(self.out_, name);
            self.out_.insert_bytes(b", ");
            if !self.fragments_[section].is_empty()
                && symbol.value.wrapping_add(symbol.size) <= self.object_.sections[section].size
            {
                let anchor = self.anchor(symbol.section, symbol.value.wrapping_add(symbol.size))?;
                self.out_.insert_bytes(anchor.as_bytes());
                self.out_.insert_char(b'-');
                drop(anchor);
                assembly_quote_string(self.out_, name);
            } else {
                insert_number(self.out_, symbol.size);
            }
            self.out_.insert_char(b'\n');
        }
        Ok(())
    }

    fn select_section(&mut self, index: u32) -> Result<(), StringError> {
        let section = &self.object_.sections[index as usize];
        let flags = section_flags(section);
        self.out_.insert_bytes(b"\t.section ");
        let name = ByteString::from_bytes(object_name(self.object_, section.name))?;
        assembly_quote_string(self.out_, &name);
        drop(name);
        self.out_.insert_bytes(b",\"");
        let attributes = b"awxMST";
        let bits = [
            kShfAlloc,
            kShfWrite,
            kShfExecinstr,
            kShfMerge,
            kShfStrings,
            kShfTls,
        ];
        for i in 0..attributes.len() {
            if flags & bits[i] != 0 {
                self.out_.insert_char(attributes[i]);
            }
        }
        if section.group != kNoGroup {
            self.out_.insert_char(b'G');
        }
        let r#type = if section.elf_note {
            kShtNote
        } else {
            section_type(section.kind)
        };
        self.out_.insert_bytes(b"\",@");
        self.out_.insert_bytes(match r#type {
            kShtNobits => b"nobits",
            kShtInitArray => b"init_array",
            kShtFiniArray => b"fini_array",
            kShtNote => b"note",
            _ => b"progbits",
        });
        if flags & kShfMerge != 0 {
            self.out_.insert_char(b',');
            self.out_.insert_size(merge_entry_size(section) as usize);
        }
        if section.group != kNoGroup {
            self.out_.insert_char(b',');
            assembly_quote_string(
                self.out_,
                &self.symbols_[self.object_.groups[section.group as usize].signature as usize],
            );
            self.out_.insert_bytes(b",comdat");
        }
        self.out_.insert_bytes(b",unique,");
        self.out_.insert_size(index as usize);
        self.out_.insert_char(b'\n');
        if section.align > 1 {
            self.out_.insert_bytes(b"\t.balign ");
            insert_number(self.out_, section.align);
            self.out_.insert_char(b'\n');
        }
        self.out_
            .insert_bytes(self.sections_[index as usize].as_bytes());
        self.out_.insert_bytes(b":\n");
        Ok(())
    }

    fn bytes(&mut self, section: &Section, mut first: u64, last: u64) {
        if first == last {
            return;
        }
        if section.kind == SectionKind::Bss || section.kind == SectionKind::TlsBss {
            self.out_.insert_bytes(b"\t.zero ");
            insert_number(self.out_, last.wrapping_sub(first));
            self.out_.insert_char(b'\n');
            return;
        }
        while self.object_.architecture == Architecture::AArch64
            && section.kind == SectionKind::Text
            && (first & 3) == 0
            && first.wrapping_add(4) <= last
        {
            let i = first as usize;
            let word = u32::from_le_bytes([
                section.bytes[i],
                section.bytes[i + 1],
                section.bytes[i + 2],
                section.bytes[i + 3],
            ]);
            self.out_.insert_bytes(b"\t.inst 0x");
            let mut buffer = [0; 8];
            self.out_.insert_bytes(hex_word(word, &mut buffer));
            self.out_.insert_char(b'\n');
            first = first.wrapping_add(4);
        }
        while first < last {
            self.out_.insert_bytes(b"\t.byte ");
            self.out_
                .insert_size(section.bytes[first as usize] as usize);
            first += 1;
            for _ in 1..16 {
                if first >= last {
                    break;
                }
                self.out_.insert_char(b',');
                self.out_
                    .insert_size(section.bytes[first as usize] as usize);
                first += 1;
            }
            self.out_.insert_char(b'\n');
        }
    }

    fn contents(&mut self, index: u32) -> Result<(), StringError> {
        let section = &self.object_.sections[index as usize];
        let (mut d, mut s, mut f, mut a) = (0, 0, 0, 0);
        let mut at = 0;
        loop {
            // The C++ references point into stationary constructor state.
            // Reborrow only for each read, before methods borrowing the writer.
            let definitions = &self.definitions_[index as usize];
            let strings = &self.strings_[index as usize];
            let fragments = &self.fragments_[index as usize];
            let offsets = &self.anchors_[index as usize];
            if !(d < definitions.len()
                || s < strings.len()
                || f < fragments.len()
                || a < offsets.len())
            {
                break;
            }
            let definition = if d < definitions.len() {
                self.object_.symbols[definitions[d] as usize].value
            } else {
                u64::MAX
            };
            let string = if s < strings.len() {
                at.max(strings[s].offset)
            } else {
                u64::MAX
            };
            let fragment = if f < fragments.len() {
                fragments[f].offset
            } else {
                u64::MAX
            };
            let label = if a < offsets.len() {
                offsets[a]
            } else {
                u64::MAX
            };
            if a < offsets.len() && label <= definition && label <= string && label <= fragment {
                self.bytes(section, at, label);
                let anchor = self.anchor(index, label)?;
                self.out_.insert_bytes(anchor.as_bytes());
                self.out_.insert_bytes(b":\n");
                drop(anchor);
                at = label;
                a += 1;
            } else if definition <= string && definition <= fragment {
                let next = definition.min(section.size);
                self.bytes(section, at, next);
                at = next;
                let id = self.definitions_[index as usize][d];
                d += 1;
                self.symbol(id)?;
            } else if fragment <= string {
                self.bytes(section, at, fragment);
                let text = &self.fragments_[index as usize][f].text;
                f += 1;
                self.out_.insert_bytes(text.as_bytes());
                self.out_.insert_char(b'\n');
                at = fragment.wrapping_add(4);
            } else {
                self.bytes(section, at, string);
                let span = &self.strings_[index as usize][s];
                let end = span.offset.wrapping_add(span.size as u64);
                at = definition.min(end).min(fragment.min(label));
                s += usize::from(at == end);
                self.out_.insert_bytes(b"\t.ascii ");
                assembly_quote(self.out_, &section.bytes[string as usize..at as usize]);
                self.out_.insert_char(b'\n');
            }
        }
        self.bytes(section, at, section.size);
        Ok(())
    }

    fn anchor(&self, section: u32, offset: u64) -> Result<ByteString, StringError> {
        let offset = decimal::unsigned(offset)?;
        let mut name =
            ByteString::concat(self.sections_[section as usize].as_bytes(), b".offset.")?;
        name.append(offset.as_bytes())?;
        Ok(name)
    }

    fn relocations(&mut self, index: u32, error: &mut ByteString) -> Result<bool, StringError> {
        for relocation in &self.object_.sections[index as usize].relocations {
            let name = if self.object_.architecture == Architecture::AArch64 {
                aarch64_assembly_relocation(relocation.r#type)
            } else {
                assembly_relocation(relocation.r#type)
            };
            let Some(name) = name else {
                error.assign(b"relocation has no assembly spelling")?;
                return Ok(false);
            };
            self.out_.insert_bytes(b"\t.reloc ");
            if self.fragments_[index as usize].is_empty() {
                self.out_
                    .insert_bytes(self.sections_[index as usize].as_bytes());
                self.out_.insert_char(b'+');
                insert_number(self.out_, relocation.offset);
            } else {
                self.out_
                    .insert_bytes(self.anchor(index, relocation.offset)?.as_bytes());
            }
            self.out_.insert_bytes(b", ");
            self.out_.insert_bytes(name);
            if relocation.symbol != 0 {
                self.out_.insert_bytes(b", ");
                assembly_quote_string(self.out_, &self.symbols_[relocation.symbol as usize]);
                if relocation.addend >= 0 {
                    self.out_.insert_char(b'+');
                }
                let mut buffer = [0; 20];
                self.out_
                    .insert_bytes(host_metrics::decimal_long(relocation.addend, &mut buffer));
            }
            self.out_.insert_char(b'\n');
        }
        Ok(true)
    }

    fn write(&mut self, error: &mut ByteString) -> Result<bool, StringError> {
        let mut named = Vec::<u8>::new();
        if self.object_.architecture == Architecture::AArch64 {
            vector::resize(&mut named, self.object_.symbols.len(), 0)?;
            mark_referenced_symbols(self.object_, &mut named);
        }
        for i in 1..self.object_.symbols.len() {
            let section = self.object_.symbols[i].section;
            if (section == kUndefinedSection && (named.is_empty() || named[i] != 0))
                || section >= kAbsoluteSection
            {
                self.symbol(i as u32)?;
            }
        }
        for i in 1..self.object_.sections.len() as u32 {
            self.select_section(i)?;
            self.contents(i)?;
            if !self.relocations(i, error)? {
                return Ok(false);
            }
        }
        self.out_
            .insert_bytes(b"\t.section .note.GNU-stack,\"\",@progbits\n");
        Ok(true)
    }
}

pub fn write_elf_assembly(
    object: &ObjectFile,
    path: &ByteString,
    error: &mut ByteString,
    cout: &mut dyn OutputStream,
) -> Result<bool, StringError> {
    if path.as_bytes() == b"-" {
        let mut writer = AssemblyWriter::new(object, cout)?;
        if !writer.write(error)? {
            return Ok(false);
        }
        writer.out_.flush();
        if writer.out_.rdstate() & 5 == 0 {
            return Ok(true);
        }
    } else {
        let mut stream = FileOutput::open(path)?;
        if stream.is_open() {
            let mut out = ClassicOutputStream::new(&mut stream);
            let mut writer = AssemblyWriter::new(object, &mut out)?;
            if !writer.write(error)? {
                return Ok(false);
            }
            // ofstream::close does not destroy the writer or its indexes.
            // Move the filebuf only after the writer's last stream access.
            let written = writer.out_.rdstate() & 5 == 0;
            if stream.close() && written {
                return Ok(true);
            }
        }
    }
    error.move_assign(ByteString::concat(b"cannot write ", path.as_bytes())?);
    Ok(false)
}

// Pointer/count and stream formatting adaptations.
fn object_name(object: &ObjectFile, offset: u32) -> &[u8] {
    CStr::from_bytes_until_nul(&object.strings[offset as usize..])
        .expect("source object string terminator")
        .to_bytes()
}

fn vector_construct<T>(count: usize, constructor: impl FnMut() -> T) -> Result<Vec<T>, BadAlloc> {
    let mut values = Vec::new();
    vector::reserve_move(&mut values, count)?;
    values.resize_with(count, constructor);
    Ok(values)
}

fn hex_word(mut word: u32, buffer: &mut [u8; 8]) -> &[u8] {
    let mut first = buffer.len();
    loop {
        first -= 1;
        buffer[first] = b"0123456789abcdef"[(word & 15) as usize];
        word >>= 4;
        if word == 0 {
            return &buffer[first..];
        }
    }
}
