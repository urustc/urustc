//! Translation of dev/src/native/object/macho_object_reader.cpp.
use super::macho_reader_h::*;
use super::object_file_h::*;
use super::target_model_h::Architecture;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::file_input::{FileInput, FileReadFailure};
use crate::compat::{algorithm, sort, vector};
use std::ffi::CStr;

impl Reader<'_> {
    pub(super) fn fail(&mut self, message: &[u8]) -> Result<bool, StringError> {
        let mut text = crate::compat::cpp_try!(ByteString::from_bytes(message));
        crate::compat::cpp_try!(text.insert_prefix(b"Mach-O: "));
        self.error_.move_assign(text);
        Ok(false)
    }
    pub(super) fn room(&self, at: u64, count: u64) -> bool {
        at <= self.bytes_.len() as u64 && count <= self.bytes_.len() as u64 - at
    }
    pub(super) fn get(&self, at: u64, width: u32) -> u64 {
        let mut result = 0;
        for i in 0..width {
            result |= (self.bytes_[at.wrapping_add(i as u64) as usize] as u64) << (8 * i);
        }
        result
    }
    pub(super) fn name(&self, at: u64) -> Result<ByteString, StringError> {
        let mut length = 0;
        while length < 16 && self.bytes_[at as usize + length] != 0 {
            length += 1;
        }
        ByteString::from_bytes(&self.bytes_[at as usize..at as usize + length])
    }
}
fn kind(segment: &ByteString, name: &ByteString, flags: u32) -> SectionKind {
    if segment.as_bytes() == b"__DWARF"
        || name.as_bytes() == b"__eh_frame"
        || name.as_bytes() == b"__compact_unwind"
    {
        return SectionKind::Null;
    }
    if (flags & 0x80000400) != 0 {
        return SectionKind::Text;
    }
    match flags & 0xff {
        1 => SectionKind::Bss,
        9 => SectionKind::InitArray,
        10 => SectionKind::FiniArray,
        0x11 => SectionKind::TlsData,
        0x12 => SectionKind::TlsBss,
        _ => {
            if segment.as_bytes() == b"__TEXT" {
                SectionKind::Rodata
            } else {
                SectionKind::Data
            }
        }
    }
}
impl Reader<'_> {
    pub(super) fn commands(&mut self) -> Result<bool, StringError> {
        if !self.room(0, 32)
            || self.get(0, 4) != 0xfeedfacf
            || (self.get(4, 4) != 0x01000007 && self.get(4, 4) != 0x0100000c)
            || self.get(12, 4) != 1
        {
            return self.fail(b"not a supported 64-bit Mach-O relocatable object");
        }
        self.object_.architecture = if self.get(4, 4) == 0x0100000c {
            Architecture::AArch64
        } else {
            Architecture::X86_64
        };
        let end = 32 + self.get(20, 4);
        if !self.room(32, end - 32) {
            return self.fail(b"truncated load commands");
        }
        let mut at = 32;
        let mut i = 0;
        while i < self.get(16, 4) {
            if at > end || end - at < 8 {
                return self.fail(b"truncated load command");
            }
            let size = self.get(at + 4, 4);
            if size < 8 || size > end - at {
                return self.fail(b"invalid load command size");
            }
            if self.get(at, 4) == 0x19 {
                if size < 72 || self.get(at + 64, 4) > (size - 72) / 80 {
                    return self.fail(b"truncated section table");
                }
                let mut j = 0;
                while j < self.get(at + 64, 4) {
                    let s = at + 72 + j * 80;
                    let flags = self.get(s + 64, 4) as u32;
                    // C++ leaves scalars indeterminate until their assignments;
                    // Rust initializes them here, but never observes them early.
                    let mut section = InputSection {
                        name: ByteString::new(),
                        kind: SectionKind::Null,
                        address: 0,
                        size: 0,
                        offset: 0,
                        align: 0,
                        relocations: 0,
                        count: 0,
                        boundaries: Vec::new(),
                        atoms: Vec::new(),
                    };
                    section
                        .name
                        .move_assign(crate::compat::cpp_try!(self.name(s)));
                    section.kind = kind(
                        &crate::compat::cpp_try!(self.name(s + 16)),
                        &section.name,
                        flags,
                    );
                    section.address = self.get(s + 32, 8);
                    section.size = self.get(s + 40, 8);
                    section.offset = self.get(s + 48, 4) as u32;
                    let power = self.get(s + 52, 4);
                    if power > 24 || section.address > u64::MAX - section.size {
                        return self.fail(b"invalid section extent or alignment");
                    }
                    section.align = 1u32 << power;
                    section.relocations = self.get(s + 56, 4) as u32;
                    section.count = self.get(s + 60, 4) as u32;
                    if !self.room(section.relocations as u64, section.count as u64 * 8) {
                        return self.fail(b"truncated relocations");
                    }
                    if section.kind != SectionKind::Bss
                        && section.kind != SectionKind::TlsBss
                        && section.kind != SectionKind::Null
                        && !self.room(section.offset as u64, section.size)
                    {
                        return self.fail(b"truncated section bytes");
                    }
                    crate::compat::cpp_try!(vector::push(&mut self.sections_, section));
                    j += 1;
                }
            } else if self.get(at, 4) == 2 {
                if size != 24 || self.symtab_ != 0 {
                    return self.fail(b"invalid symbol table command");
                }
                self.symtab_ = self.get(at + 8, 4) as u32;
                self.symbol_count_ = self.get(at + 12, 4) as u32;
                self.strtab_ = self.get(at + 16, 4) as u32;
                self.strings_ = self.get(at + 20, 4) as u32;
            }
            at += size;
            i += 1;
        }
        if at != end
            || self.sections_.len() > 255
            || !self.room(self.symtab_ as u64, self.symbol_count_ as u64 * 16)
            || !self.room(self.strtab_ as u64, self.strings_ as u64)
        {
            return self.fail(b"invalid object tables");
        }
        Ok(true)
    }
    pub(super) fn symbols(&mut self) -> Result<bool, StringError> {
        crate::compat::cpp_try!(vector::reserve_move(
            &mut self.symbols_,
            self.symbol_count_ as usize,
        ));
        for i in 0..self.symbol_count_ {
            let at = self.symtab_ as u64 + i as u64 * 16;
            let offset = self.get(at, 4);
            if offset >= self.strings_ as u64 {
                return self.fail(b"symbol string outside table");
            }
            let start = self.strtab_ as usize + offset as usize;
            let Some(length) = self.bytes_[start..start + (self.strings_ as u64 - offset) as usize]
                .iter()
                .position(|&c| c == 0)
            else {
                return self.fail(b"unterminated symbol name");
            };
            let mut symbol = InputSymbol {
                name: ByteString::new(),
                r#type: 0,
                section: 0,
                desc: 0,
                value: 0,
                output: 0,
            };
            crate::compat::cpp_try!(symbol.name.assign(&self.bytes_[start..start + length]));
            symbol.r#type = self.get(at + 4, 1) as u8;
            symbol.section = self.get(at + 5, 1) as u8;
            symbol.desc = self.get(at + 6, 2) as u16;
            symbol.value = self.get(at + 8, 8);
            if (symbol.r#type & 0xe0) == 0 && (symbol.r#type & 0x0e) == 0x0e {
                if symbol.section == 0 || symbol.section as usize > self.sections_.len() {
                    return self.fail(b"invalid symbol section");
                }
                let section = &mut self.sections_[symbol.section as usize - 1];
                if symbol.value < section.address || symbol.value - section.address > section.size {
                    return self.fail(b"symbol outside section");
                }
                if !symbol.name.is_empty()
                    && symbol.name.as_bytes()[0] != b'L'
                    && symbol.value - section.address < section.size
                {
                    crate::compat::cpp_try!(vector::push(
                        &mut section.boundaries,
                        symbol.value - section.address,
                    ));
                }
            }
            crate::compat::cpp_try!(vector::push(&mut self.symbols_, symbol));
        }
        Ok(true)
    }
    pub(super) fn atom(&self, section: u32, offset: u64) -> u32 {
        let s = &self.sections_[section as usize];
        algorithm::upper_bound(&s.boundaries, &offset, &|a, b| a < b).wrapping_sub(1) as u32
    }
    pub(super) fn atoms(&mut self) -> Result<bool, StringError> {
        for source in &mut self.sections_ {
            crate::compat::cpp_try!(vector::push(&mut source.boundaries, 0));
            sort::sort(&mut source.boundaries, |a, b| a < b);
            let end = algorithm::unique(&mut source.boundaries);
            source.boundaries.truncate(end);
            for i in 0..source.boundaries.len() {
                let base = source.boundaries[i];
                let end = if i + 1 < source.boundaries.len() {
                    source.boundaries[i + 1]
                } else {
                    source.size
                };
                let mut alignment = source.align as u64;
                while base % alignment != 0 {
                    alignment >>= 1;
                }
                let section = crate::compat::cpp_try!(self.object_.add_section_name(
                    CStr::from_bytes_until_nul(source.name.as_bytes_with_nul()).unwrap(),
                    source.kind,
                    alignment,
                ));
                let output = &mut self.object_.sections[section as usize];
                output.size = end.wrapping_sub(base);
                if source.kind != SectionKind::Bss
                    && source.kind != SectionKind::TlsBss
                    && source.kind != SectionKind::Null
                {
                    crate::compat::cpp_try!(vector::assign_copy(
                        &mut output.bytes,
                        &self.bytes_[source.offset as usize + base as usize
                            ..source.offset as usize + end as usize],
                    ));
                }
                crate::compat::cpp_try!(vector::push(&mut source.atoms, section));
            }
        }
        for k in 0..self.symbols_.len() {
            let source = &self.symbols_[k];
            if (source.r#type & 0xe0) != 0 {
                continue;
            }
            let mut symbol = Symbol::default();
            let external = (source.r#type & 1) != 0;
            symbol.binding = if !external {
                Binding::Local
            } else if (source.desc & 0xc0) != 0 {
                Binding::Weak
            } else {
                Binding::Global
            };
            symbol.visibility = if (source.r#type & 0x10) != 0 {
                Visibility::Hidden
            } else {
                Visibility::Default
            };
            symbol.value = source.value;
            let name = crate::compat::cpp_try!(ByteString::from_bytes(
                if !source.name.is_empty() && source.name.as_bytes()[0] == b'_' {
                    &source.name.as_bytes()[1..]
                } else {
                    source.name.as_bytes()
                },
            ));
            symbol.name = crate::compat::cpp_try!(self.object_.add_string_string(&name));
            match source.r#type & 0x0e {
                0 => {
                    if source.value != 0 {
                        symbol.section = kCommonSection;
                        symbol.size = source.value;
                        symbol.value = 1u64 << ((source.desc >> 8) & 15);
                    }
                }
                2 => symbol.section = kAbsoluteSection,
                0x0e => {
                    let section = &self.sections_[source.section as usize - 1];
                    let offset = source.value - section.address;
                    let index = self.atom(source.section as u32 - 1, offset) as usize;
                    symbol.section = section.atoms[index];
                    symbol.value = offset - section.boundaries[index];
                    symbol.r#type = if section.kind == SectionKind::Text {
                        SymbolType::Function
                    } else {
                        SymbolType::Object
                    };
                }
                _ => return self.fail(b"unsupported symbol type"),
            }
            self.symbols_[k].output = crate::compat::cpp_try!(self.object_.add_symbol(&symbol));
            if external
                && symbol.binding == Binding::Weak
                && (symbol.section as usize) < self.object_.sections.len()
                && symbol.section != 0
                && self.object_.sections[symbol.section as usize].group == kNoGroup
            {
                let mut group = Group {
                    signature: self.symbols_[k].output,
                    sections: Vec::new(),
                };
                crate::compat::cpp_try!(vector::push(&mut group.sections, symbol.section));
                self.object_.sections[symbol.section as usize].group =
                    self.object_.groups.len() as u32;
                crate::compat::cpp_try!(vector::push(&mut self.object_.groups, group));
            }
        }
        crate::compat::cpp_try!(vector::resize(
            &mut self.section_symbols_,
            self.object_.sections.len(),
            0,
        ));
        Ok(true)
    }
    pub fn read(&mut self) -> Result<bool, StringError> {
        Ok(crate::compat::cpp_try!(self.commands())
            && crate::compat::cpp_try!(self.symbols())
            && crate::compat::cpp_try!(self.atoms())
            && crate::compat::cpp_try!(self.relocations()))
    }
}
pub fn decode_macho_object(
    bytes: &[u8],
    object: &mut ObjectFile,
    error: &mut ByteString,
) -> Result<bool, StringError> {
    let mut reader = Reader::new(bytes, object, error);
    reader.read()
}

pub fn read_macho_object(
    path: &ByteString,
    object: &mut ObjectFile,
    error: &mut ByteString,
) -> Result<bool, FileReadFailure> {
    let Some(mut file) =
        crate::compat::cpp_try!(FileInput::open(path).map_err(FileReadFailure::Allocation))
    else {
        error.move_assign(crate::compat::cpp_try!(
            ByteString::concat(b"cannot read ", path.as_bytes()).map_err(FileReadFailure::String)
        ));
        return Ok(false);
    };
    let mut bytes = Vec::new();
    let mut cursor = 0;
    while let Some(byte) = crate::compat::cpp_try!(file.next_byte(&mut cursor)) {
        crate::compat::cpp_try!(
            vector::push(&mut bytes, byte).map_err(FileReadFailure::Allocation)
        );
    }
    crate::compat::cpp_try!(
        object
            .path
            .assign(path.as_bytes())
            .map_err(FileReadFailure::String)
    );
    decode_macho_object(&bytes, object, error).map_err(FileReadFailure::String)
}
