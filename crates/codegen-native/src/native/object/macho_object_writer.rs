//! Translation of dev/src/native/object/macho_object_writer.cpp.
use super::macho_encoder_h::{Encoder, Section, Symbol, align_up};
use super::object_file_h::ObjectFile;
use super::target_model_h::Architecture;
use crate::compat::{
    BadAlloc,
    byte_string::{ByteString, StringError},
    stdio, vector,
};

pub fn put(bytes: &mut Vec<u8>, value: u64, width: u32) -> Result<(), BadAlloc> {
    for i in 0..width {
        crate::compat::cpp_try!(vector::push(bytes, (value >> (i * 8)) as u8));
    }
    Ok(())
}
pub fn patch(bytes: &mut [u8], at: u64, value: u64, width: u32) {
    for i in 0..width {
        bytes[at.wrapping_add(i as u64) as usize] = (value >> (i * 8)) as u8;
    }
}
pub fn name(bytes: &mut Vec<u8>, value: &ByteString) -> Result<(), BadAlloc> {
    for i in 0..16 {
        crate::compat::cpp_try!(vector::push(
            bytes,
            if i < value.len() {
                value.as_bytes()[i]
            } else {
                0
            },
        ));
    }
    Ok(())
}
fn power(alignment: u64) -> u32 {
    let mut result = 0;
    while (1u64 << result) < alignment {
        result += 1;
    }
    result
}
fn category(symbol: &Symbol) -> usize {
    if (symbol.r#type & 1) == 0 {
        0
    } else if (symbol.r#type & 0x0e) == 0 {
        2
    } else {
        1
    }
}
fn zerofill(section: &Section) -> bool {
    (section.flags & 0xff) == 1 || (section.flags & 0xff) == 0x12
}
fn header(out: &mut Vec<u8>, commands: u32, flags: u32, arm: bool) -> Result<(), BadAlloc> {
    crate::compat::cpp_try!(put(out, 0xfeedfacf, 4));
    crate::compat::cpp_try!(put(out, if arm { 0x0100000c } else { 0x01000007 }, 4));
    crate::compat::cpp_try!(put(out, if arm { 0 } else { 3 }, 4));
    crate::compat::cpp_try!(put(out, 1, 4));
    crate::compat::cpp_try!(put(out, 4, 4));
    crate::compat::cpp_try!(put(out, commands as u64, 4));
    crate::compat::cpp_try!(put(out, flags as u64, 4));
    put(out, 0, 4)
}
impl Encoder<'_> {
    pub(super) fn write(
        &mut self,
        out: &mut Vec<u8>,
        contents_alignment: u64,
    ) -> Result<(), StringError> {
        let mut order = Vec::new();
        let mut indexes = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut indexes, self.symbols_.len(), 0u32));
        let mut counts = [0u32; 3];
        let mut strings = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut strings, 1, 0u8));
        for (kind, count_entry) in counts.iter_mut().enumerate() {
            for (i, indexe_entry) in indexes[..self.symbols_.len()].iter_mut().enumerate() {
                if category(&self.symbols_[i]) == kind {
                    *indexe_entry = order.len() as u32;
                    crate::compat::cpp_try!(vector::push(&mut order, i as u32));
                    *count_entry = count_entry.wrapping_add(1);
                    let symbol = &mut self.symbols_[i];
                    symbol.string = strings.len() as u32;
                    crate::compat::cpp_try!(vector::insert_copy(
                        &mut strings,
                        symbol.name.as_bytes(),
                    ));
                    crate::compat::cpp_try!(vector::push(&mut strings, 0));
                }
            }
        }
        let segment_bytes = 72u32.wrapping_add((self.sections_.len() as u32).wrapping_mul(80));
        let commands = segment_bytes
            .wrapping_add(24)
            .wrapping_add(80)
            .wrapping_add(24);
        let contents = align_up(32u32.wrapping_add(commands) as u64, contents_alignment);
        let mut file = contents;
        let mut address = 0u64;
        for section in &mut self.sections_ {
            address = align_up(address, section.align);
            section.address = address;
            address = address.wrapping_add(section.size);
            if !zerofill(section) {
                file = align_up(file, section.align);
                section.offset = file as u32;
                file = file.wrapping_add(section.bytes.len() as u64);
            }
        }
        let contents_end = file;
        for s in 0..self.sections_.len() {
            for g in 0..self.sections_[s].fixups.len() {
                for k in 0..self.sections_[s].fixups[g].len() {
                    let r = self.sections_[s].fixups[g][k];
                    if (r.payload & (1 << 27)) == 0 {
                        let width = 1u32 << ((r.payload >> 25) & 3);
                        let mut addend = 0u64;
                        for k in 0..width {
                            addend |= (self.sections_[s].bytes[r.key.wrapping_add(k) as usize]
                                as u64)
                                << (8 * k);
                        }
                        let address =
                            self.sections_[(r.payload & 0xffffff).wrapping_sub(1) as usize].address;
                        patch(
                            &mut self.sections_[s].bytes,
                            r.key as u64,
                            addend.wrapping_add(address),
                            width,
                        );
                    }
                }
            }
        }
        file = align_up(file, 8);
        for section in &mut self.sections_ {
            section.relocations = if section.fixups.is_empty() {
                0
            } else {
                file as u32
            };
            crate::compat::stable_sort::stable_sort_groups_descending(&mut section.fixups);
            for group in &section.fixups {
                file = file.wrapping_add((group.len() as u64).wrapping_mul(8));
            }
        }
        let symtab = file as u32;
        let strtab = symtab.wrapping_add((self.symbols_.len() as u32).wrapping_mul(16));
        out.clear();
        crate::compat::cpp_try!(vector::reserve(
            out,
            (strtab as usize).wrapping_add(strings.len()),
        ));
        let arm = self.input_.architecture == Architecture::AArch64;
        crate::compat::cpp_try!(header(
            out,
            commands,
            0x2000 | if self.has_tlv_ { 0x800000 } else { 0 },
            arm,
        ));
        crate::compat::cpp_try!(put(out, 0x19, 4));
        crate::compat::cpp_try!(put(out, segment_bytes as u64, 4));
        crate::compat::cpp_try!(name(out, &ByteString::new()));
        crate::compat::cpp_try!(put(out, 0, 8));
        crate::compat::cpp_try!(put(out, address, 8));
        crate::compat::cpp_try!(put(out, contents, 8));
        crate::compat::cpp_try!(put(out, contents_end.wrapping_sub(contents), 8));
        crate::compat::cpp_try!(put(out, 7, 4));
        crate::compat::cpp_try!(put(out, 7, 4));
        crate::compat::cpp_try!(put(out, self.sections_.len() as u64, 4));
        crate::compat::cpp_try!(put(out, 0, 4));
        for section in &self.sections_ {
            crate::compat::cpp_try!(name(out, &section.name));
            crate::compat::cpp_try!(name(out, &section.segment));
            crate::compat::cpp_try!(put(out, section.address, 8));
            crate::compat::cpp_try!(put(out, section.size, 8));
            crate::compat::cpp_try!(put(out, section.offset as u64, 4));
            crate::compat::cpp_try!(put(out, power(section.align) as u64, 4));
            crate::compat::cpp_try!(put(out, section.relocations as u64, 4));
            let mut count = 0u32;
            for group in &section.fixups {
                count = count.wrapping_add(group.len() as u32);
            }
            crate::compat::cpp_try!(put(out, count as u64, 4));
            crate::compat::cpp_try!(put(out, section.flags as u64, 4));
            crate::compat::cpp_try!(put(out, 0, 4));
            crate::compat::cpp_try!(put(out, 0, 4));
            crate::compat::cpp_try!(put(out, 0, 4));
        }
        crate::compat::cpp_try!(put(out, 2, 4));
        crate::compat::cpp_try!(put(out, 24, 4));
        crate::compat::cpp_try!(put(out, symtab as u64, 4));
        crate::compat::cpp_try!(put(out, self.symbols_.len() as u64, 4));
        crate::compat::cpp_try!(put(out, strtab as u64, 4));
        crate::compat::cpp_try!(put(out, strings.len() as u64, 4));
        crate::compat::cpp_try!(put(out, 0xb, 4));
        crate::compat::cpp_try!(put(out, 80, 4));
        let mut first = 0u32;
        for count_entry in counts.iter() {
            crate::compat::cpp_try!(put(out, first as u64, 4));
            crate::compat::cpp_try!(put(out, *count_entry as u64, 4));
            first = first.wrapping_add(*count_entry);
        }
        for _ in 0..12 {
            crate::compat::cpp_try!(put(out, 0, 4));
        }
        crate::compat::cpp_try!(put(out, 0x32, 4));
        crate::compat::cpp_try!(put(out, 24, 4));
        crate::compat::cpp_try!(put(out, 1, 4));
        crate::compat::cpp_try!(put(out, if arm { 0x000b0000 } else { 0x000a0f00 }, 4));
        crate::compat::cpp_try!(put(out, 0, 4));
        crate::compat::cpp_try!(put(out, 0, 4));
        for section in &self.sections_ {
            if !zerofill(section) {
                crate::compat::cpp_try!(vector::resize(out, section.offset as usize, 0));
                crate::compat::cpp_try!(vector::insert_copy(out, &section.bytes));
            }
        }
        for section in &self.sections_ {
            if !section.fixups.is_empty() {
                crate::compat::cpp_try!(vector::resize(out, section.relocations as usize, 0,));
                for group in &section.fixups {
                    for r in group {
                        crate::compat::cpp_try!(put(out, r.key as u64, 4));
                        crate::compat::cpp_try!(put(
                            out,
                            if (r.payload & (1 << 27)) != 0 {
                                (r.payload & 0xff000000) | indexes[(r.payload & 0xffffff) as usize]
                            } else {
                                r.payload
                            } as u64,
                            4,
                        ));
                    }
                }
            }
        }
        crate::compat::cpp_try!(vector::resize(out, symtab as usize, 0));
        // C++ range-for borrows order; its storage survives the final append
        // and is released after strings and indexes at function exit.
        for &i in &order {
            let symbol = &self.symbols_[i as usize];
            crate::compat::cpp_try!(put(out, symbol.string as u64, 4));
            crate::compat::cpp_try!(put(out, symbol.r#type as u64, 1));
            crate::compat::cpp_try!(put(out, symbol.section as u64, 1));
            crate::compat::cpp_try!(put(out, symbol.desc as u64, 2));
            crate::compat::cpp_try!(put(
                out,
                symbol.value.wrapping_add(if symbol.section != 0 {
                    self.sections_[symbol.section as usize - 1].address
                } else {
                    0
                }),
                8,
            ));
        }
        crate::compat::cpp_try!(vector::insert_copy(out, &strings));
        Ok(())
    }
    pub fn encode(&mut self, bytes: &mut Vec<u8>) -> Result<bool, StringError> {
        if !crate::compat::cpp_try!(self.sections())
            || !crate::compat::cpp_try!(self.symbols())
            || !crate::compat::cpp_try!(self.relocations())
        {
            return Ok(false);
        }
        let mut size = 4096u64.wrapping_add((self.symbols_.len() as u64).wrapping_mul(64));
        let mut contents_alignment = 16;
        for section in &self.sections_ {
            size = size.wrapping_add(
                (section.bytes.len() as u64)
                    .wrapping_add(section.align)
                    .wrapping_add((section.fixups.len() as u64).wrapping_mul(16)),
            );
            if size > u32::MAX as u64 {
                return self.fail(
                    crate::compat::cpp_try!(ByteString::from_bytes(b"object exceeds 4 GiB",))
                        .as_bytes(),
                );
            }
            if !zerofill(section) {
                contents_alignment = contents_alignment.max(section.align);
            }
        }
        crate::compat::cpp_try!(self.write(bytes, contents_alignment));
        Ok(true)
    }
}
pub fn encode_macho_object(
    object: &ObjectFile,
    bytes: &mut Vec<u8>,
    error: &mut ByteString,
) -> Result<bool, StringError> {
    let mut encoder = Encoder::new(object, error);
    encoder.encode(bytes)
}
pub fn write_macho_object(
    object: &ObjectFile,
    path: &ByteString,
    error: &mut ByteString,
) -> Result<bool, StringError> {
    let mut bytes = Vec::new();
    if !crate::compat::cpp_try!(encode_macho_object(object, &mut bytes, error)) {
        return Ok(false);
    }
    let Some(mut file) = stdio::Stream::open_terminated(path.as_bytes_with_nul(), c"wb") else {
        error.move_assign(crate::compat::cpp_try!(ByteString::concat(
            b"cannot write ",
            path.as_bytes(),
        )));
        return Ok(false);
    };
    let written = file.write(&bytes) == bytes.len();
    // fclose consumes the stream, including after a short write.
    let closed = file.close() == 0;
    if !written || !closed {
        error.move_assign(crate::compat::cpp_try!(ByteString::concat(
            b"cannot write ",
            path.as_bytes(),
        )));
    }
    Ok(written && closed)
}
