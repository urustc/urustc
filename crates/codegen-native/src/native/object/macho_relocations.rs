//! Translation of dev/src/native/object/macho_relocations.cpp.
use super::aarch64_link_h as aarch64;
use super::macho_encoder_h::{Address, Encoder, Placement, Symbol};
use super::macho_object_writer_cpp::patch;
use super::object_file_h::*;
use super::target_model_h::Architecture;
use crate::compat::{
    byte_string::{ByteString, StringError},
    vector,
};

impl Encoder<'_> {
    pub(super) fn fixup(
        &mut self,
        (section, at): (u32, u32),
        symbol: u32,
        r#type: u32,
        width: u32,
        pcrel: bool,
        external: bool,
    ) -> Result<(), StringError> {
        let length = if width == 8 {
            3
        } else if width == 4 {
            2
        } else if width == 2 {
            1
        } else {
            0
        };
        let bits = symbol
            | if pcrel { 1 << 24 } else { 0 }
            | (length << 25)
            | if external { 1 << 27 } else { 0 }
            | (r#type << 28);
        let mut group = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut group,
            1,
            super::macho_encoder_h::Reloc {
                key: at,
                payload: bits
            },
        ));
        crate::compat::cpp_try!(vector::push(
            &mut self.sections_[section as usize].fixups,
            group,
        ));
        Ok(())
    }
    pub(super) fn base_symbol(
        &mut self,
        section: u32,
        mut offset: u64,
    ) -> Result<u32, StringError> {
        if self.sections_[section as usize].name.as_bytes() == b"__eh_frame" {
            let frame = &mut self.sections_[section as usize];
            if frame.records.is_empty() {
                let bytes = &frame.bytes;
                let mut record = 0u64;
                while record.wrapping_add(4) <= bytes.len() as u64 {
                    crate::compat::cpp_try!(vector::push(&mut frame.records, record));
                    let mut length = 0u32;
                    for i in 0..4 {
                        length |= (bytes[record as usize + i] as u32) << (8 * i);
                    }
                    if length == 0
                        || length as u64 > (bytes.len() as u64).wrapping_sub(record).wrapping_sub(4)
                    {
                        break;
                    }
                    record = record.wrapping_add(4u32.wrapping_add(length) as u64);
                }
            }
            let record =
                crate::compat::algorithm::upper_bound(&frame.records, &offset, &|a, b| a < b);
            if record != 0 {
                offset = frame.records[record - 1];
            }
        }
        self.symbol(
            &crate::compat::cpp_try!(ByteString::concat(
                b"Lcppgm_pcrel_",
                crate::compat::cpp_try!(crate::compat::decimal::unsigned(
                    self.symbols_.len() as u64,
                ))
                .as_bytes(),
            )),
            0x0e,
            section.wrapping_add(1) as u8,
            0,
            offset,
        )
    }
    fn difference_fixup(
        &mut self,
        p: Placement,
        at: u64,
        r: &Relocation,
        width: u32,
        subtractor: u32,
    ) -> Result<bool, StringError> {
        let base = crate::compat::cpp_try!(self.base_symbol(p.section, at));
        let target = &self.symbols_[self.symbol_index_[r.symbol as usize] as usize];
        // The C++ local is a full string-bearing Symbol copy at this point.
        let target = Symbol {
            name: crate::compat::cpp_try!(ByteString::from_bytes(target.name.as_bytes(),)),
            r#type: target.r#type,
            section: target.section,
            desc: target.desc,
            value: target.value,
            string: target.string,
        };
        if target.section == 0 {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"data PC-relative relocation against an undefined symbol",
                ))
                .as_bytes(),
            );
        }
        let address = target.value.wrapping_add(r.addend as u64);
        let found = self.address_symbols_.find(&Address {
            section: target.section as u32 - 1,
            offset: address,
        });
        let named = if let Some(found) = found {
            found
        } else {
            crate::compat::cpp_try!(self.symbol(
                &crate::compat::cpp_try!(ByteString::concat(
                        b"Lcppgm_address_",
                        crate::compat::cpp_try!(crate::compat::decimal::unsigned(
                            self.symbols_.len() as u64,
                        ))
                        .as_bytes(),
                    )),
                0x0e,
                target.section,
                0,
                address,
            ))
        };
        patch(
            &mut self.sections_[p.section as usize].bytes,
            at,
            self.symbols_[base as usize].value.wrapping_sub(at),
            width,
        );
        crate::compat::cpp_try!(self.fixup(
            (p.section, at as u32),
            base,
            subtractor,
            width,
            false,
            true
        ));
        crate::compat::cpp_try!(self.fixup((p.section, at as u32), named, 0, width, false, true));
        let fixups = &mut self.sections_[p.section as usize].fixups;
        let last = fixups.last().expect("just appended")[0];
        let prior = fixups.len() - 2;
        crate::compat::cpp_try!(vector::push(&mut fixups[prior], last));
        fixups.pop();
        Ok(true)
    }

    fn arm_relocation(
        &mut self,
        p: Placement,
        at: u64,
        r: &Relocation,
    ) -> Result<bool, StringError> {
        let section = &mut self.sections_[p.section as usize];
        let width = if r.r#type == aarch64::Abs64 { 8 } else { 4 };
        if at > section.bytes.len() as u64 || width as u64 > section.bytes.len() as u64 - at {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"arm64 relocation outside section bytes",
                ))
                .as_bytes(),
            );
        }
        let r#type;
        let mut relative = false;
        match r.r#type {
            aarch64::Abs64 | aarch64::Abs32 => {
                patch(&mut section.bytes, at, r.addend as u64, width);
                r#type = 0; // ARM64_RELOC_UNSIGNED
            }
            aarch64::Prel32 => return self.difference_fixup(p, at, r, width, 1),
            aarch64::Call26 | aarch64::Jump26 => {
                r#type = 2;
                relative = true;
            }
            aarch64::AdrPrelPage21 => {
                r#type = 3;
                relative = true;
            }
            aarch64::AddLo12 => r#type = 4,
            aarch64::GotPage => {
                r#type = 5;
                relative = true;
            }
            aarch64::DarwinPointerToGot => {
                r#type = 7;
                relative = true;
            }
            aarch64::DarwinTlvPage => {
                r#type = 8;
                relative = true;
            }
            aarch64::DarwinTlvLo12 => r#type = 9,
            aarch64::GotLo12 => r#type = 6,
            _ => {
                return self.fail(
                    crate::compat::cpp_try!(ByteString::concat(
                        b"unsupported arm64 relocation ",
                        crate::compat::cpp_try!(crate::compat::decimal::unsigned(r.r#type as u64))
                            .as_bytes(),
                    ))
                    .as_bytes(),
                );
            }
        }
        if r#type != 0 && r.addend != 0 {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"unsupported arm64 instruction relocation addend",
                ))
                .as_bytes(),
            );
        }
        crate::compat::cpp_try!(self.fixup(
            (p.section, at as u32),
            self.symbol_index_[r.symbol as usize],
            r#type,
            width,
            relative,
            true,
        ));
        Ok(true)
    }

    pub(super) fn relocation(&mut self, source: u32, r: &Relocation) -> Result<bool, StringError> {
        let p = self.placements_[source as usize];
        let at = p.base.wrapping_add(r.offset);
        if r.symbol as usize >= self.symbol_index_.len() || at > 0x7fffffff {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"relocation index or offset out of range",
                ))
                .as_bytes(),
            );
        }
        if self.input_.architecture == Architecture::AArch64 {
            return self.arm_relocation(p, at, r);
        }
        let mut width = 4;
        let mut r#type = 0;
        let mut relative = false;
        let mut difference = false;
        let mut addend = r.addend;
        match r.r#type {
            R_X86_64_NONE => return Ok(true),
            R_X86_64_64 => width = 8,
            R_X86_64_32 | R_X86_64_32S => {}
            R_X86_64_16 => width = 2,
            R_X86_64_8 => width = 1,
            R_X86_64_PC64 => {
                width = 8;
                difference = true;
            }
            R_X86_64_PC32 => {
                if self.input_.sections[source as usize].kind != SectionKind::Text {
                    difference = true;
                } else {
                    r#type = 1;
                    relative = true;
                    addend = addend.wrapping_add(4);
                }
            }
            R_X86_64_PLT32 => {
                r#type = 2;
                relative = true;
                addend = addend.wrapping_add(4);
            }
            R_X86_64_GOTPCREL => {
                r#type = 4;
                relative = true;
                addend = addend.wrapping_add(4);
            }
            R_X86_64_GOTPCRELX | R_X86_64_REX_GOTPCRELX => {
                r#type = 3;
                relative = true;
                addend = addend.wrapping_add(4);
            }
            R_MACHO_TLV => {
                r#type = 9;
                relative = true;
                addend = addend.wrapping_add(4);
            }
            _ => {
                return self.fail(
                    crate::compat::cpp_try!(ByteString::concat(
                        b"unsupported relocation type ",
                        crate::compat::cpp_try!(crate::compat::decimal::unsigned(r.r#type as u64,))
                            .as_bytes(),
                    ))
                    .as_bytes(),
                );
            }
        }
        let section = &mut self.sections_[p.section as usize];
        if at > section.bytes.len() as u64
            || width as u64 > (section.bytes.len() as u64).wrapping_sub(at)
        {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"relocation outside section bytes",
                ))
                .as_bytes(),
            );
        }
        patch(&mut section.bytes, at, addend as u64, width);
        let target = &self.symbols_[self.symbol_index_[r.symbol as usize] as usize];
        let source_kind = self.input_.sections[source as usize].kind;
        if (source_kind == SectionKind::Metadata || source_kind == SectionKind::MetadataStrings)
            && !relative
            && !difference
            && target.section != 0
        {
            patch(
                &mut section.bytes,
                at,
                target.value.wrapping_add(r.addend as u64),
                width,
            );
            let target_section = target.section;
            if self.sections_[target_section as usize - 1]
                .segment
                .as_bytes()
                != b"__DWARF"
            {
                crate::compat::cpp_try!(self.fixup(
                    (p.section, at as u32),
                    target_section as u32,
                    0,
                    width,
                    false,
                    false,
                ));
            }
            return Ok(true);
        }
        if difference {
            return self.difference_fixup(p, at, r, width, 5);
        } else {
            crate::compat::cpp_try!(self.fixup(
                (p.section, at as u32),
                self.symbol_index_[r.symbol as usize],
                r#type,
                width,
                relative,
                true,
            ));
        }
        Ok(true)
    }
    pub(super) fn relocations(&mut self) -> Result<bool, StringError> {
        for s in 1..self.input_.sections.len() {
            for r in &self.input_.sections[s].relocations {
                if !crate::compat::cpp_try!(self.relocation(s as u32, r)) {
                    return Ok(false);
                }
            }
        }
        Ok(self.symbols_.len() < (1 << 24)
            || crate::compat::cpp_try!(
                self.fail(
                    crate::compat::cpp_try!(
                        ByteString::from_bytes(b"too many relocation symbols",)
                    )
                    .as_bytes(),
                )
            ))
    }
}
