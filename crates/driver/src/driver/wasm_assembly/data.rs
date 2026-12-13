//! Translation of dev/src/wasm/assembly_data.cpp.

use super::{
    pp_token_h::PPTokenKind,
    wasm_assembly_parser_h::{Kind, Line, Parser},
    wasm_mir_h::{Error, Relocation, RelocationKind, WasmError},
    wasm_object_h::ObjectData,
    wasm_object_reader_h::read_link_file,
};
use crate::compat::{byte_string::ByteString, vector};
use std::ffi::CStr;

impl Parser<'_, '_> {
    fn data_segment(&mut self) -> Result<&mut ObjectData, Error> {
        let section = self.section.as_bytes();
        if section == b".globals"
            || section.starts_with(b".text")
            || section.starts_with(b".custom_section.")
            || section.starts_with(b".init_array")
        {
            return Err(
                WasmError::from_literal(b"Wasm data directive requires a data section")?.into(),
            );
        }
        let (index, inserted) = self.sections.emplace_copy_entry(section, || {
            Ok::<_, Error>((ByteString::from_bytes(section)?, self.data.len() as u32))
        })?;
        if inserted {
            let mut data = ObjectData::default();
            data.name.assign(section)?;
            vector::push(&mut self.data, data)?;
        }
        Ok(&mut self.data[*index as usize])
    }

    pub(super) fn data_label(&mut self, id: u32) -> Result<(), Error> {
        let offset = self.data_segment()?.contents.bytes.data.len() as u32;
        let spelling = self.names.spelling_cstr(self.symbols[id as usize].name);
        let name = ByteString::from_bytes(spelling.to_bytes())?;
        self.symbol(name.as_bytes(), Kind::Data)?;
        let entry = &mut self.symbols[id as usize];
        entry.detail = self.sections.find(&self.section).unwrap();
        entry.offset = offset;
        Ok(())
    }

    fn data_value(&mut self, line: &mut Line<'_>, width: u32) -> Result<u64, Error> {
        if line.token()?.record().kind == PPTokenKind::PPNumber
            || line.at(b"+")?
            || line.at(b"-")?
        {
            return line.integer();
        }
        let id = self.symbol(line.word()?.as_bytes(), Kind::Unknown)?;
        let subtract = line.accept(b"-")?;
        if subtract && (line.token()?.record().kind == PPTokenKind::Identifier || line.at(b".")?) {
            let right = self.symbol(line.word()?.as_bytes(), Kind::Unknown)?;
            let left = &self.symbols[id as usize];
            let base = &self.symbols[right as usize];
            if left.kind != Kind::Data
                || base.kind != Kind::Data
                || !left.defined
                || !base.defined
                || left.detail != base.detail
            {
                return Err(WasmError::from_literal(
                    b"Wasm assembly difference requires two defined labels in the same data section",
                )?
                .into());
            }
            return Ok(u64::from(left.offset).wrapping_sub(u64::from(base.offset)));
        }
        if width != if self.wide_addresses { 8 } else { 4 } {
            return Err(WasmError::from_literal(
                b"Wasm data relocation width must match its address type",
            )?
            .into());
        }
        let mut addend = 0;
        if subtract {
            addend = 0u64.wrapping_sub(line.integer()?) as i64;
        } else if line.at(b"+")? {
            addend = line.integer()? as i64;
        }
        let wide_addresses = self.wide_addresses;
        let data = &mut self.data_segment()?.contents;
        vector::push(
            &mut data.relocations,
            Relocation {
                kind: if wide_addresses {
                    RelocationKind::MemoryAddressI64
                } else {
                    RelocationKind::MemoryAddressI32
                },
                offset: data.bytes.data.len() as u32,
                index: id,
                addend,
            },
        )?;
        Ok(0)
    }

    pub(super) fn data_directive(
        &mut self,
        name: &[u8],
        line: &mut Line<'_>,
    ) -> Result<bool, Error> {
        if name == b".type" {
            let identity = line.word()?;
            line.expect(b",")?;
            line.expect(b"@")?;
            let kind = line.word()?;
            if !matches!(kind.as_bytes(), b"function" | b"object") {
                return Err(WasmError::new(&ByteString::concat(
                    b"unsupported Wasm assembly symbol type: ",
                    kind.as_bytes(),
                )?)?
                .into());
            }
            self.symbol(
                identity.as_bytes(),
                if kind.as_bytes() == b"function" {
                    Kind::Function
                } else {
                    Kind::Data
                },
            )?;
            return Ok(true);
        }
        if name == b".size" {
            let id = self.symbol(line.word()?.as_bytes(), Kind::Unknown)?;
            line.expect(b",")?;
            let size = self.data_value(line, 0)?;
            if size > u64::from(u32::MAX) {
                return Err(
                    WasmError::from_literal(b"overflowing Wasm assembly symbol size")?.into(),
                );
            }
            self.symbols[id as usize].size = size as u32;
            return Ok(true);
        }
        if name == b".p2align" {
            let log = line.integer()?;
            if log > 31 {
                return Err(
                    WasmError::from_literal(b"overflowing Wasm assembly alignment")?.into(),
                );
            }
            let mut fill = 0;
            if line.accept(b",")? {
                fill = line.integer()?;
            }
            if fill > 255 {
                return Err(WasmError::from_literal(b"invalid Wasm assembly padding byte")?.into());
            }
            let section = self.section.as_bytes();
            if !section.starts_with(b".text")
                && section != b".globals"
                && !section.starts_with(b".init_array")
            {
                let data = self.data_segment()?;
                let mask = (1u32 << log) - 1;
                let bytes = &mut data.contents.bytes.data;
                let end = ((bytes.len() as u64).wrapping_add(u64::from(mask))) & !u64::from(mask);
                if end > u64::from(u32::MAX) {
                    return Err(
                        WasmError::from_literal(b"overflowing Wasm assembly data size")?.into(),
                    );
                }
                vector::resize(bytes, end as usize, fill as u8)?;
                data.alignment = data.alignment.max(log as u32);
            }
            return Ok(true);
        }
        let width = match name {
            b".int8" | b".byte" => 1,
            b".int16" | b".short" => 2,
            b".int32" | b".long" => 4,
            b".int64" | b".quad" => 8,
            _ => 0,
        };
        if width != 0 {
            loop {
                let value = self.data_value(line, width)?;
                self.data_segment()?.contents.bytes.fixed(value, width)?;
                if !line.accept(b",")? {
                    break;
                }
            }
            return Ok(true);
        }
        if matches!(name, b".ascii" | b".incbin") {
            let text = line.string()?;
            let output = &mut self.data_segment()?.contents.bytes;
            if name == b".incbin" {
                output.append(&read_link_file(&text)?)?;
            } else {
                vector::insert_copy(&mut output.data, text.as_bytes())?;
            }
            return Ok(true);
        }
        if matches!(name, b".skip" | b".zero") {
            let count = line.integer()?;
            let output = &mut self.data_segment()?.contents.bytes.data;
            if count > u64::from(u32::MAX).wrapping_sub(output.len() as u64) {
                return Err(
                    WasmError::from_literal(b"overflowing Wasm assembly data size")?.into(),
                );
            }
            vector::resize(output, output.len() + count as usize, 0)?;
            return Ok(true);
        }
        Ok(false)
    }
}
