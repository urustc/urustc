//! Translation of dev/src/wasm/link_relocations.cpp.

use super::{
    wasm_bytes_h::Bytes,
    wasm_linker_h::{Linker, ObjectRef, kAbsent},
    wasm_mir_h::{Error, Relocation, RelocationKind, WasmError},
    wasm_object_h::ObjectChunk,
};
use crate::compat::{byte_string::ByteString, sequence, sort, vector};

impl Linker<'_> {
    pub(super) fn synthetic_data(&self, name: &[u8]) -> Result<Option<u32>, Error> {
        let value = match name {
            b"__stack_low" => 0,
            b"__stack_high" => self.stack_top,
            b"__data_end" | b"__heap_base" => self.heap_base,
            b"__wasm_first_page_end" => 65536,
            b"__global_base" | b"__dso_handle" => self.data_base,
            b"__heap_end" => (self.heap_base + 65535) & !65535,
            _ => {
                let start = name.starts_with(b"__start_");
                if !start && !name.starts_with(b"__stop_") {
                    return Ok(None);
                }
                let section = ByteString::from_bytes(&name[if start { 8 } else { 7 }..])?;
                let Some(section) = self.named_sections.find(&section) else {
                    return Ok(None);
                };
                if start { section.0 } else { section.1 }
            }
        };
        Ok(Some(value))
    }

    pub(super) fn function_index(&self, mut reference: ObjectRef) -> Result<u32, Error> {
        reference = self.selected(reference);
        if self.symbol(reference).undefined()
            && self.symbol(reference).name.as_bytes() == b"__wasm_call_ctors"
            && self.ctor_index != kAbsent
        {
            return Ok(self.ctor_index);
        }
        let found = self
            .functions
            .find(&(reference.0, self.symbol(reference).index));
        if self.symbol(reference).kind != 0 || found.is_none() {
            return Err(WasmError::new(&ByteString::concat(
                b"unresolved Wasm function relocation: ",
                self.symbol(reference).name.as_bytes(),
            )?)?
            .into());
        }
        Ok(found.unwrap())
    }

    pub(super) fn symbol_value(&self, mut reference: ObjectRef) -> Result<u32, Error> {
        reference = self.selected(reference);
        let source = self.symbol(reference);
        if source.kind == 5 {
            return Ok(0);
        }
        if source.kind == 4 {
            let Some(tag) = self.tags.find(&(reference.0, source.index)) else {
                return Err(WasmError::new(&ByteString::concat(
                    b"unresolved Wasm tag relocation: ",
                    source.name.as_bytes(),
                )?)?
                .into());
            };
            return Ok(tag);
        }
        if source.kind == 2 {
            if let Some(runtime) = self.runtime_global(reference)? {
                return Ok(self.imported_globals.len() as u32 + runtime);
            }
            let Some(found) = self.globals.find(&(reference.0, source.index)) else {
                return Err(WasmError::new(&ByteString::concat(
                    b"unresolved Wasm global relocation: ",
                    source.name.as_bytes(),
                )?)?
                .into());
            };
            return Ok(found);
        }
        if source.undefined() && !self.host_import(reference) {
            if source.kind == 1
                && let Some(value) = self.synthetic_data(source.name.as_bytes())?
            {
                return Ok(value);
            }
            if source.weak() {
                return Ok(0);
            }
        }
        if source.kind == 0 {
            return Ok(self.function_index(reference)?.wrapping_add(1));
        }
        let found = self.data.find(&(reference.0, source.index));
        if source.kind != 1 || found.is_none() {
            return Err(WasmError::new(&ByteString::concat(
                b"unresolved Wasm data relocation: ",
                source.name.as_bytes(),
            )?)?
            .into());
        }
        Ok(found.unwrap().wrapping_add(source.offset))
    }

    pub(super) fn prepare_address_globals(&mut self) -> Result<(), Error> {
        let collect = |this: &mut Self, object: u32, chunk: &ObjectChunk| -> Result<(), Error> {
            for relocation in &chunk.relocations {
                if matches!(
                    relocation.kind,
                    RelocationKind::GlobalIndex | RelocationKind::GlobalIndexI32
                ) && this.objects[object as usize].symbols[relocation.index as usize].kind <= 1
                {
                    let target = this.selected((object, relocation.index));
                    if this.address_globals.len()
                        >= u32::MAX as usize - 3 - this.imported_globals.len()
                    {
                        return Err(
                            WasmError::from_literal(b"too many Wasm address globals")?.into()
                        );
                    }
                    let index =
                        (this.imported_globals.len() + 3 + this.address_globals.len()) as u32;
                    this.address_globals
                        .emplace_with(target, || Ok::<_, Error>(index))?;
                }
            }
            Ok(())
        };
        // Stable object storage is borrowed apart from the mutable linker.
        for index in 0..self.ordered_functions.len() {
            let reference = self.ordered_functions[index];
            collect(
                self,
                reference.0,
                &self.objects[reference.0 as usize].functions[reference.1 as usize].code,
            )?;
        }
        for index in 0..self.ordered_data.len() {
            let reference = self.ordered_data[index];
            collect(
                self,
                reference.0,
                &self.objects[reference.0 as usize].data[reference.1 as usize].contents,
            )?;
        }
        Ok(())
    }

    fn relocation_value(
        &self,
        object: u32,
        relocation: &Relocation,
        constant: bool,
    ) -> Result<u32, Error> {
        let reference = (object, relocation.index);
        match relocation.kind {
            RelocationKind::TypeIndex => {
                return Ok(self.type_indices[object as usize][relocation.index as usize]);
            }
            RelocationKind::GlobalIndex | RelocationKind::GlobalIndexI32 => {
                if self.symbol(reference).kind <= 1 && !constant {
                    return Ok(self
                        .address_globals
                        .find(&self.selected(reference))
                        .unwrap());
                }
            }
            RelocationKind::FunctionIndex | RelocationKind::FunctionIndexI32 => {
                return self.function_index(reference);
            }
            _ => {}
        }
        self.symbol_value(reference)
    }

    pub(super) fn relocated(
        &self,
        object: u32,
        chunk: &ObjectChunk,
        constant: bool,
        code: bool,
    ) -> Result<Bytes, Error> {
        let compact = code && self.options.wasm_link.compact_relocations;
        let source = &chunk.bytes.data;
        let by_offset = |a: Relocation, b: Relocation| a.offset < b.offset;
        let mut relocations = chunk.relocations.as_slice();
        let mut sorted;
        if compact && !relocations.is_sorted_by(|a, b| !by_offset(*b, *a)) {
            sorted = sequence::copy(relocations)?;
            sort::sort(&mut sorted, by_offset);
            relocations = &sorted;
        }
        if relocations.is_empty() {
            return Ok(Bytes {
                data: sequence::copy(source)?,
            });
        }

        let mut result = Bytes::default();
        if compact {
            vector::reserve(&mut result.data, source.len())?;
        } else {
            result.data = sequence::copy(source)?;
        }
        let mut cursor = 0;
        for relocation in relocations {
            let mut value = self.relocation_value(object, relocation, constant)?;
            let offset = relocation.offset as usize;
            // A validated function-index relocation immediately after call
            // uses the shared body. ref.func and addresses keep their entries.
            if code
                && !self.folded_functions.is_empty()
                && relocation.kind == RelocationKind::FunctionIndex
                && offset != 0
                && source[offset - 1] == 0x10
                && (value as usize) < self.folded_functions.len()
            {
                value = self.folded_functions[value as usize];
            }
            let mut constant_address = false;
            if constant && relocation.kind == RelocationKind::GlobalIndex {
                let target = self.selected((object, relocation.index));
                if self.symbol(target).kind <= 1
                    || self
                        .runtime_global(target)?
                        .is_some_and(|runtime| runtime != 0)
                {
                    if offset == 0 || result.data[offset - 1] != 0x23 {
                        return Err(WasmError::from_literal(
                            b"Wasm constant global relocation does not target global.get",
                        )?
                        .into());
                    }
                    constant_address = true;
                    result.data[offset - 1] = 0x41;
                    value = if self.symbol(target).kind <= 1 {
                        self.symbol_value(target)?
                    } else {
                        0
                    };
                }
            }
            let sum = i64::from(value) + relocation.addend;
            if sum < i64::from(i32::MIN) || sum > i64::from(u32::MAX) {
                return Err(
                    WasmError::from_literal(b"Wasm relocation value overflows 32 bits")?.into(),
                );
            }
            value = sum as u32;
            let fixed = matches!(
                relocation.kind,
                RelocationKind::TableIndexI32
                    | RelocationKind::MemoryAddressI32
                    | RelocationKind::GlobalIndexI32
                    | RelocationKind::FunctionIndexI32
            );
            let signed_value = constant_address
                || matches!(
                    relocation.kind,
                    RelocationKind::TableIndex
                        | RelocationKind::MemoryAddressSigned
                        | RelocationKind::MemoryAddressRelative
                        | RelocationKind::TableIndexRelative
                );
            if compact {
                vector::insert_copy(&mut result.data, &source[cursor..offset])?;
                if fixed {
                    result.fixed(u64::from(value), 4)?;
                // call_indirect uses an unsigned type index. A block type
                // uses a signed 33-bit immediate.
                } else if relocation.kind == RelocationKind::TypeIndex && source[offset - 1] != 0x11
                {
                    result.signed_leb(i64::from(value))?;
                } else if signed_value {
                    result.signed_leb(i64::from(value as i32))?;
                } else {
                    result.unsigned_leb(u64::from(value))?;
                }
                cursor = offset + if fixed { 4 } else { 5 };
            } else if fixed {
                for i in 0..4 {
                    result.data[offset + i] = (value >> (i * 8)) as u8;
                }
            } else {
                let extended = if signed_value {
                    i64::from(value as i32) as u64
                } else {
                    u64::from(value)
                };
                for i in 0..5 {
                    result.data[offset + i] =
                        ((extended >> (7 * i)) & 0x7f) as u8 | if i == 4 { 0 } else { 0x80 };
                }
            }
        }
        if compact {
            vector::insert_copy(&mut result.data, &source[cursor..])?;
        }
        Ok(result)
    }
}
