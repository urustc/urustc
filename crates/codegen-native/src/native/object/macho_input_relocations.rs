//! Translation of dev/src/native/object/macho_input_relocations.cpp.
use super::aarch64_link_h as aarch64;
use super::macho_reader_h::Reader;
use super::object_file_h::*;
use super::target_model_h::Architecture;
use crate::compat::byte_string::StringError;
use crate::compat::vector;

impl Reader<'_> {
    pub(super) fn section_symbol(
        &mut self,
        section: u32,
        address: u64,
        addend: &mut i64,
    ) -> Result<u32, StringError> {
        let source = &self.sections_[section as usize];
        if address < source.address || address - source.address > source.size {
            return Ok(0);
        }
        let offset = address - source.address;
        let index = self.atom(section, offset) as usize;
        let output = source.atoms[index] as usize;
        *addend = offset.wrapping_sub(source.boundaries[index]) as i64;
        if self.section_symbols_[output] == 0 {
            let defaults = Symbol::default();
            let symbol = Symbol {
                section: output as u32,
                r#type: SymbolType::Section,
                ..defaults
            };
            self.section_symbols_[output] =
                crate::compat::cpp_try!(self.object_.add_symbol(&symbol));
        }
        Ok(self.section_symbols_[output])
    }
}

fn arm_instruction(r#type: u32, word: u32, relative: bool, r: &mut Relocation) -> bool {
    use aarch64::*;
    r.addend = 0;
    match r#type {
        2 => {
            r.r#type = if (word >> 31) != 0 { Call26 } else { Jump26 };
            r.addend = ((word << 6) as i32 / 16) as i64;
            relative
        }
        3 | 5 => {
            r.r#type = if r#type == 3 { AdrPrelPage21 } else { GotPage };
            relative && (word & 0x60ffffe0) == 0
        }
        4 | 6 => {
            let scale = if (word & 0x3b000000) == 0x39000000 {
                if (word & 0x04800000) == 0x04800000 {
                    4
                } else {
                    word >> 30
                }
            } else {
                0
            };
            let kinds = [AddLo12, Ldst16Lo12, Ldst32Lo12, Ldst64Lo12, Ldst128Lo12];
            r.r#type = if r#type == 6 {
                GotLo12
            } else {
                kinds[scale as usize]
            };
            r.addend = (((word >> 10) & 4095) as i64) << scale;
            !relative
        }
        _ => false,
    }
}

impl Reader<'_> {
    pub(super) fn relocation(
        &mut self,
        s: u32,
        index: &mut u32,
        extra: i64,
    ) -> Result<bool, StringError> {
        let source = &self.sections_[s as usize];
        let at = source.relocations as u64 + *index as u64 * 8;
        let offset = self.get(at, 4);
        let bits = self.get(at + 4, 4) as u32;
        let r#type = bits >> 28;
        let width = 1u32 << ((bits >> 25) & 3);
        let external = (bits & (1u32 << 27)) != 0;
        let relative = (bits & (1u32 << 24)) != 0;
        let target = bits & 0xffffff;
        if offset > 0x7fffffff
            || offset > source.size
            || width as u64 > source.size - offset
            || !self.room(source.offset as u64 + offset, width as u64)
        {
            return self.fail(b"relocation outside section");
        }
        let arm = self.object_.architecture == Architecture::AArch64;
        if arm && r#type == 10 {
            if external
                || relative
                || width != 4
                || {
                    *index = index.wrapping_add(1);
                    *index >= source.count
                }
                || self.get(at + 8, 4) != offset
                || ((self.get(at + 12, 4) >> 28) != 3 && (self.get(at + 12, 4) >> 28) != 4)
            {
                return self.fail(b"invalid arm64 addend pair");
            }
            return self.relocation(s, index, ((target << 8) as i32 / 256) as i64);
        }
        let part = self.atom(s, offset) as usize;
        // Keep the section index across section_symbol's mutation of symbols;
        // no exclusive Section reference spans another mutable Reader demand.
        let output = source.atoms[part] as usize;
        if width as u64
            > self.object_.sections[output]
                .size
                .wrapping_sub(offset - source.boundaries[part])
        {
            return self.fail(b"relocation crosses an atom boundary");
        }
        let mut value = self.get(source.offset as u64 + offset, width);
        if width < 8 && (value & (1u64 << (width * 8 - 1))) != 0 {
            value |= !((1u64 << (width * 8)) - 1);
        }
        let mut r = Relocation {
            offset: offset - source.boundaries[part],
            addend: value as i64,
            symbol: 0,
            r#type: 0,
        };
        if external {
            if target as usize >= self.symbols_.len() || self.symbols_[target as usize].output == 0
            {
                return self.fail(b"invalid relocation symbol");
            }
            r.symbol = self.symbols_[target as usize].output;
        } else {
            if target == 0 || target as usize > self.sections_.len() {
                return self.fail(b"invalid relocation section");
            }
            let address = value.wrapping_add(if relative {
                source.address.wrapping_add(offset).wrapping_add(4)
            } else {
                0
            });
            r.symbol =
                crate::compat::cpp_try!(self.section_symbol(target - 1, address, &mut r.addend,));
            if r.symbol == 0 {
                return self.fail(b"local relocation outside its target section");
            }
        }
        let source = &self.sections_[s as usize];
        if r#type == if arm { 1 } else { 5 } {
            if relative || !external || {
                *index = index.wrapping_add(1);
                *index >= source.count
            } {
                return self.fail(b"invalid subtractor relocation pair");
            }
            let next = self.get(at + 12, 4) as u32;
            let next_symbol = next & 0xffffff;
            let base = &self.symbols_[target as usize];
            if self.get(at + 8, 4) != offset
                || (next & 0xff000000) != ((bits & 0x06000000) | 0x08000000)
                || next_symbol as usize >= self.symbols_.len()
                || self.symbols_[next_symbol as usize].output == 0
                || base.section as u32 != s + 1
                || self.atom(s, base.value.wrapping_sub(source.address)) as usize != part
            {
                return self.fail(b"unsupported subtractor expression");
            }
            r.symbol = self.symbols_[next_symbol as usize].output;
            r.addend = r
                .addend
                .wrapping_add(source.address.wrapping_add(offset).wrapping_sub(base.value) as i64);
            if arm && width != 4 {
                return self.fail(b"unsupported 64-bit arm64 subtractor expression");
            }
            r.r#type = if arm {
                aarch64::Prel32
            } else if width == 8 {
                R_X86_64_PC64
            } else {
                R_X86_64_PC32
            };
        } else if arm && r#type == 0 && !relative && (width == 4 || width == 8) {
            r.r#type = if width == 8 {
                aarch64::Abs64
            } else {
                aarch64::Abs32
            };
        } else if arm {
            if !external || width != 4 || !arm_instruction(r#type, value as u32, relative, &mut r) {
                return self.fail(b"unsupported arm64 relocation in course link");
            }
            r.addend = r.addend.wrapping_add(extra);
        } else if r#type == 0 && !relative {
            r.r#type = if width == 8 {
                R_X86_64_64
            } else if width == 4 {
                R_X86_64_32
            } else if width == 2 {
                R_X86_64_16
            } else {
                R_X86_64_8
            };
        } else if relative && width == 4 {
            r.r#type = if r#type == 1 || (6..=8).contains(&r#type) {
                R_X86_64_PC32
            } else if r#type == 2 {
                R_X86_64_PLT32
            } else if r#type == 3 {
                R_X86_64_REX_GOTPCRELX
            } else if r#type == 4 {
                R_X86_64_GOTPCREL
            } else if r#type == 9 {
                R_MACHO_TLV
            } else {
                return self.fail(b"unsupported PC-relative relocation");
            };
            r.addend = r.addend.wrapping_sub(4);
            if (6..=8).contains(&r#type) {
                r.addend = r.addend.wrapping_sub((1u32 << (r#type - 6)) as i64);
            }
        } else {
            return self.fail(b"unsupported relocation");
        }
        crate::compat::cpp_try!(vector::push(
            &mut self.object_.sections[output].relocations,
            r,
        ));
        Ok(true)
    }
    pub(super) fn relocations(&mut self) -> Result<bool, StringError> {
        let mut s = 0u32;
        while (s as usize) < self.sections_.len() {
            if self.sections_[s as usize].kind == SectionKind::Null {
                s += 1;
                continue;
            }
            let mut i = 0u32;
            while i < self.sections_[s as usize].count {
                if !crate::compat::cpp_try!(self.relocation(s, &mut i, 0)) {
                    return Ok(false);
                }
                i = i.wrapping_add(1);
            }
            s += 1;
        }
        Ok(true)
    }
}
