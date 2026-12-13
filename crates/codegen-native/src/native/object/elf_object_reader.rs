//! Translation of dev/src/native/object/elf_object_reader.cpp.
use super::elf_format_h::*;
use super::object_file_h::*;
use super::target_model_h::Architecture;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::{stdio, vector};

const kShtX86_64Unwind: u32 = 0x70000001;

// name is bounded by the ObjectFile string allocation (which owns a final NUL).
fn unwind_section(name: &[u8]) -> bool {
    name.starts_with(b".eh_frame\0") || name.starts_with(b".gcc_except_table")
}

#[repr(C)]
#[derive(Default)]
struct SectionHeader {
    name: u32,
    r#type: u32,
    flags: u64,
    offset: u64,
    size: u64,
    link: u32,
    info: u32,
    align: u64,
    entry_size: u64,
}
struct Decoder<'a> {
    image_: &'a [u8],
    object_: &'a mut ObjectFile,
    error_: &'a mut ByteString,
    headers_: Vec<SectionHeader>,
    section_of_: Vec<u32>,
    names_: u32,
    symtab_: u32,
    symtab_shndx_: u32,
}
impl<'a> Decoder<'a> {
    fn new(image: &'a [u8], object: &'a mut ObjectFile, error: &'a mut ByteString) -> Self {
        Self {
            image_: image,
            object_: object,
            error_: error,
            headers_: Vec::new(),
            section_of_: Vec::new(),
            names_: 0,
            symtab_: 0,
            symtab_shndx_: 0,
        }
    }
    fn fail(&mut self, message: &[u8]) -> Result<bool, StringError> {
        let mut text =
            crate::compat::cpp_try!(ByteString::concat(self.object_.path.as_bytes(), b": ",));
        crate::compat::cpp_try!(text.append(message));
        *self.error_ = text;
        Ok(false)
    }
    fn contents(&self, header: &SectionHeader) -> bool {
        header.r#type == kShtNobits
            || (header.offset <= self.image_.len() as u64
                && header.size <= self.image_.len() as u64 - header.offset)
    }
    fn at(&self, offset: u64) -> &'a [u8] {
        &self.image_[offset as usize..]
    }

    fn decode(&mut self) -> Result<bool, StringError> {
        if !is_elf_image(self.image_) || self.image_.len() < kElfHeaderBytes as usize {
            return self.fail(b"not an ELF object");
        }
        if self.image_[4] != 2 || self.image_[5] != 1 {
            return self.fail(b"not a little-endian ELF64 object");
        }
        if get_le(self.at(16), 2) != kEtRel as u64 {
            return self.fail(b"not a relocatable object");
        }
        if get_le(self.at(18), 2) == kEmAArch64 as u64 {
            self.object_.architecture = Architecture::AArch64;
        } else if get_le(self.at(18), 2) != kEmX86_64 as u64 {
            return self.fail(b"not an x86-64 object");
        }
        Ok(crate::compat::cpp_try!(self.read_headers())
            && crate::compat::cpp_try!(self.read_strings())
            && crate::compat::cpp_try!(self.add_sections())
            && crate::compat::cpp_try!(self.read_sections())
            && crate::compat::cpp_try!(self.read_symbols())
            && crate::compat::cpp_try!(self.read_groups())
            && crate::compat::cpp_try!(self.read_relocations()))
    }
    fn read_headers(&mut self) -> Result<bool, StringError> {
        let table = get_le(self.at(40), 8);
        let entry = get_le(self.at(58), 2);
        let mut count = get_le(self.at(60), 2);
        let mut names = get_le(self.at(62), 2);
        if table == 0 {
            return Ok(true);
        }
        if entry != kSectionHeaderBytes as u64
            || table > self.image_.len() as u64
            || self.image_.len() as u64 - table < kSectionHeaderBytes as u64
        {
            return self.fail(b"malformed section header table");
        }
        if count == 0 {
            count = get_le(self.at(table.wrapping_add(32)), 8);
        }
        if names == kShnXindex as u64 {
            names = get_le(self.at(table.wrapping_add(40)), 4);
        }
        if count > (self.image_.len() as u64 - table) / kSectionHeaderBytes as u64 {
            return self.fail(b"malformed section header table");
        }
        crate::compat::cpp_try!(vector::resize_default(&mut self.headers_, count as usize,));
        for i in 0..count {
            let h = self.at(table.wrapping_add(i.wrapping_mul(kSectionHeaderBytes as u64)));
            let header = &mut self.headers_[i as usize];
            header.name = get_le(h, 4) as u32;
            header.r#type = get_le(&h[4..], 4) as u32;
            header.flags = get_le(&h[8..], 8);
            header.offset = get_le(&h[24..], 8);
            header.size = get_le(&h[32..], 8);
            header.link = get_le(&h[40..], 4) as u32;
            header.info = get_le(&h[44..], 4) as u32;
            header.align = get_le(&h[48..], 8);
            header.entry_size = get_le(&h[56..], 8);
            if i != 0 && !self.contents(&self.headers_[i as usize]) {
                return self.fail(b"section extends past the end of the file");
            }
        }
        if names >= count || self.headers_[names as usize].r#type != kShtStrtab {
            return self.fail(b"missing section name table");
        }
        self.names_ = names as u32;
        for i in 1..count {
            match self.headers_[i as usize].r#type {
                kShtSymtab => {
                    if self.symtab_ != 0 {
                        return self.fail(b"more than one symbol table");
                    }
                    self.symtab_ = i as u32;
                }
                kShtSymtabShndx => self.symtab_shndx_ = i as u32,
                kShtRel => return self.fail(b"REL relocation tables are not used on x86-64"),
                _ => {}
            }
        }
        Ok(true)
    }
    fn read_strings(&mut self) -> Result<bool, StringError> {
        if self.symtab_ == 0 {
            return Ok(true);
        }
        let table = &self.headers_[self.symtab_ as usize];
        if table.entry_size != kSymbolBytes as u64
            || table.link as usize >= self.headers_.len()
            || self.headers_[table.link as usize].r#type != kShtStrtab
        {
            return self.fail(b"malformed symbol table");
        }
        let names = &self.headers_[table.link as usize];
        if names.size == 0 || self.at(names.offset)[0] != 0 {
            return self.fail(b"malformed string table");
        }
        let bytes = &self.at(names.offset)[..names.size as usize];
        crate::compat::cpp_try!(vector::assign_copy(&mut self.object_.strings, bytes));
        crate::compat::cpp_try!(vector::push(&mut self.object_.strings, 0));
        Ok(true)
    }
    fn add_sections(&mut self) -> Result<bool, StringError> {
        if self.headers_.is_empty() {
            return Ok(true);
        }
        let table = &self.headers_[self.names_ as usize];
        crate::compat::cpp_try!(vector::assign(
            &mut self.section_of_,
            self.headers_.len(),
            0,
        ));
        for i in 1..self.headers_.len() {
            let header = &self.headers_[i];
            if header.r#type == kShtSymtab
                || header.r#type == kShtSymtabShndx
                || header.r#type == kShtStrtab
                || header.r#type == kShtRela
                || header.r#type == kShtGroup
            {
                continue;
            }
            if header.name as u64 >= table.size {
                return self.fail(b"malformed section name");
            }
            let name = self.at(table.offset.wrapping_add(header.name as u64));
            self.section_of_[i] =
                crate::compat::cpp_try!(self.object_.add_section_name(c"", SectionKind::Null, 1,));
            let limit = (table.size - header.name as u64) as usize;
            let length = name[..limit].iter().position(|&b| b == 0).unwrap_or(limit);
            self.object_.sections[self.section_of_[i] as usize].name =
                crate::compat::cpp_try!(self.object_.add_string(&name[..length]));
        }
        Ok(true)
    }
    fn read_sections(&mut self) -> Result<bool, StringError> {
        for i in 1..self.headers_.len() {
            if self.section_of_[i] == 0 {
                continue;
            }
            let header = &self.headers_[i];
            let section = &mut self.object_.sections[self.section_of_[i] as usize];
            if (header.flags & kShfAlloc) == 0
                || header.r#type == kShtNote
                || header.r#type == kShtX86_64Unwind
                || unwind_section(&self.object_.strings[section.name as usize..])
            {
                continue;
            }
            if (header.flags & kShfTls) != 0 {
                return self.fail(b"thread-local storage sections are not supported");
            }
            match header.r#type {
                kShtProgbits => {
                    section.kind = if (header.flags & kShfExecinstr) != 0 {
                        SectionKind::Text
                    } else if (header.flags & kShfWrite) != 0 {
                        SectionKind::Data
                    } else {
                        SectionKind::Rodata
                    };
                    if (header.flags & kShfMerge) != 0 {
                        if header.entry_size == 0 || header.entry_size > u32::MAX as u64 {
                            return self.fail(b"invalid mergeable section entry size");
                        }
                        section.merge_size = header.entry_size as u32;
                        section.merge_strings = (header.flags & kShfStrings) != 0;
                    }
                }
                kShtNobits => section.kind = SectionKind::Bss,
                kShtInitArray | kShtPreinitArray => section.kind = SectionKind::InitArray,
                kShtFiniArray => section.kind = SectionKind::FiniArray,
                _ => continue,
            }
            section.align = if header.align == 0 { 1 } else { header.align };
            if (section.align & section.align.wrapping_sub(1)) != 0 {
                return self.fail(b"section alignment is not a power of two");
            }
            section.size = header.size;
            if section.kind != SectionKind::Bss {
                let bytes = &self.image_[header.offset as usize..][..header.size as usize];
                crate::compat::cpp_try!(vector::assign_copy(&mut section.bytes, bytes));
            }
        }
        Ok(true)
    }
    fn read_symbols(&mut self) -> Result<bool, StringError> {
        if self.symtab_ == 0 {
            return Ok(true);
        }
        let table = &self.headers_[self.symtab_ as usize];
        let names = &self.headers_[table.link as usize];
        let mut indexes = None;
        let count = table.size / kSymbolBytes as u64;
        if self.symtab_shndx_ != 0
            && self.headers_[self.symtab_shndx_ as usize].size >= count.wrapping_mul(4)
        {
            indexes = Some(self.at(self.headers_[self.symtab_shndx_ as usize].offset));
        }
        crate::compat::cpp_try!(vector::resize_default(
            &mut self.object_.symbols,
            if count == 0 { 1 } else { count } as usize,
        ));
        for i in 1..count {
            let entry = self.at(table
                .offset
                .wrapping_add(i.wrapping_mul(kSymbolBytes as u64)));
            let symbol = &mut self.object_.symbols[i as usize];
            symbol.name = get_le(entry, 4) as u32;
            if symbol.name as u64 >= names.size {
                return self.fail(b"malformed symbol name");
            }
            let info = entry[4];
            symbol.visibility = match entry[5] & 3 {
                0 => Visibility::Default,
                1 => Visibility::Internal,
                2 => Visibility::Hidden,
                _ => Visibility::Protected,
            };
            let bind = info >> 4;
            let r#type = info & 0xf;
            let mut index = get_le(&entry[6..], 2) as u32;
            symbol.value = get_le(&entry[8..], 8);
            symbol.size = get_le(&entry[16..], 8);
            if r#type == kSttTls {
                return self.fail(b"thread-local symbols are not supported");
            }
            if r#type == kSttGnuIfunc {
                return self.fail(b"indirect function symbols are not supported");
            }
            symbol.binding = if bind == kStbLocal {
                Binding::Local
            } else if bind == kStbWeak {
                Binding::Weak
            } else {
                Binding::Global
            };
            symbol.r#type = if r#type == kSttFunc {
                SymbolType::Function
            } else if r#type == kSttObject || r#type == kSttCommon {
                SymbolType::Object
            } else if r#type == kSttSection {
                SymbolType::Section
            } else if r#type == kSttFile {
                SymbolType::File
            } else {
                SymbolType::None
            };
            if index == kShnXindex {
                let Some(indexes) = indexes else {
                    return self.fail(b"missing extended section indexes");
                };
                index = get_le(&indexes[4u64.wrapping_mul(i) as usize..], 4) as u32;
            } else if index >= kShnLoreserve {
                if index == kShnAbs || index == kShnCommon {
                    symbol.section = if index == kShnAbs {
                        kAbsoluteSection
                    } else {
                        kCommonSection
                    };
                    continue;
                }
                return self.fail(b"unsupported special section index");
            }
            if index as usize >= self.headers_.len() {
                return self.fail(b"symbol section index out of range");
            }
            symbol.section = if index == 0 {
                kUndefinedSection
            } else {
                self.section_of_[index as usize]
            };
            if index != 0 && symbol.section == 0 && symbol.binding != Binding::Local {
                return self.fail(b"symbol defined in a non-content section");
            }
        }
        Ok(true)
    }
    fn read_groups(&mut self) -> Result<bool, StringError> {
        for i in 1..self.headers_.len() {
            let header = &self.headers_[i];
            if header.r#type != kShtGroup {
                continue;
            }
            if header.size < 4
                || header.link != self.symtab_
                || header.info == 0
                || header.info as usize >= self.object_.symbols.len()
            {
                return self.fail(b"malformed section group");
            }
            if (get_le(self.at(header.offset), 4) & kGrpComdat as u64) == 0 {
                continue;
            }
            let mut group = Group {
                signature: header.info,
                sections: Vec::new(),
            };
            let mut k = 4u64;
            while k.wrapping_add(4) <= header.size {
                let member = get_le(self.at(header.offset.wrapping_add(k)), 4);
                if member == 0 || member >= self.headers_.len() as u64 {
                    return self.fail(b"malformed section group member");
                }
                if self.section_of_[member as usize] != 0 {
                    crate::compat::cpp_try!(vector::push(
                        &mut group.sections,
                        self.section_of_[member as usize],
                    ));
                }
                k = k.wrapping_add(4);
            }
            let index = self.object_.groups.len() as u32;
            for &member in &group.sections {
                self.object_.sections[member as usize].group = index;
            }
            crate::compat::cpp_try!(vector::push(&mut self.object_.groups, group));
        }
        Ok(true)
    }
    fn read_relocations(&mut self) -> Result<bool, StringError> {
        for i in 1..self.headers_.len() {
            let header = &self.headers_[i];
            if header.r#type != kShtRela {
                continue;
            }
            if header.info == 0
                || header.info as usize >= self.headers_.len()
                || header.entry_size != kRelaBytes as u64
            {
                return self.fail(b"malformed relocation table");
            }
            let target = self.section_of_[header.info as usize];
            if target == 0 || self.object_.sections[target as usize].kind == SectionKind::Null {
                continue;
            }
            if header.link != self.symtab_ {
                return self.fail(b"relocation table names another symbol table");
            }
            let section = &mut self.object_.sections[target as usize];
            let count = header.size / kRelaBytes as u64;
            crate::compat::cpp_try!(vector::reserve(&mut section.relocations, count as usize,));
            for k in 0..count {
                let entry = &self.image_[header
                    .offset
                    .wrapping_add(k.wrapping_mul(kRelaBytes as u64))
                    as usize..];
                let offset = get_le(entry, 8);
                let info = get_le(&entry[8..], 8);
                let relocation = Relocation {
                    offset,
                    symbol: (info >> 32) as u32,
                    r#type: info as u32,
                    addend: get_le(&entry[16..], 8) as i64,
                };
                if relocation.symbol as usize >= self.object_.symbols.len()
                    || relocation.offset > section.size
                {
                    return self.fail(b"relocation out of range");
                }
                crate::compat::cpp_try!(vector::push(&mut section.relocations, relocation,));
            }
        }
        Ok(true)
    }
}
impl Drop for Decoder<'_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.section_of_));
        drop(std::mem::take(&mut self.headers_));
    }
}
pub fn is_elf_image(image: &[u8]) -> bool {
    image.len() >= 4 && image[0] == 0x7f && image[1] == b'E' && image[2] == b'L' && image[3] == b'F'
}
pub fn decode_elf_object(
    image: &[u8],
    object: &mut ObjectFile,
    error: &mut ByteString,
) -> Result<bool, StringError> {
    let mut decoder = Decoder::new(image, object, error);
    decoder.decode()
}
pub fn read_object_bytes(
    path: &ByteString,
    image: &mut Vec<u8>,
    error: &mut ByteString,
) -> Result<bool, StringError> {
    let Some(mut file) = stdio::Stream::open_terminated(path.as_bytes_with_nul(), c"rb") else {
        *error = crate::compat::cpp_try!(ByteString::concat(b"cannot read ", path.as_bytes()));
        return Ok(false);
    };
    if let Some(size) = file.regular_file_size() {
        crate::compat::cpp_try!(vector::reserve(image, size as usize));
    }
    let mut buffer = [0u8; 65536];
    loop {
        let count = file.read_into(&mut buffer);
        if count == 0 {
            break;
        }
        crate::compat::cpp_try!(vector::insert_copy(image, &buffer[..count]));
    }
    let failed = file.error() != 0;
    // Close after the error query, even on failure. A source allocation
    // exception before here also bypasses fclose: dropping a Stream leaks it.
    file.close();
    if failed {
        *error = crate::compat::cpp_try!(ByteString::concat(b"cannot read ", path.as_bytes()));
        return Ok(false);
    }
    Ok(true)
}

pub fn read_elf_object(
    path: &ByteString,
    object: &mut ObjectFile,
    error: &mut ByteString,
) -> Result<bool, StringError> {
    let mut image = Vec::new();
    crate::compat::cpp_try!(object.path.assign(path.as_bytes()));
    Ok(
        crate::compat::cpp_try!(read_object_bytes(path, &mut image, error))
            && crate::compat::cpp_try!(decode_elf_object(&image, object, error)),
    )
}
