//! Translation of dev/src/wasm/link_output.cpp.

use super::{
    target_model_h::Target,
    wasm_bytes_h::Bytes,
    wasm_linker_h::{Linker, ObjectRef, kAbsent},
    wasm_mir_h::{Error, WasmError},
    wasm_module_h::Signature,
};
use crate::compat::{byte_string::ByteString, ordered_map::OrderedMap, vector};

fn type_section(types: &[Signature], output: &mut Bytes) -> Result<(), Error> {
    let mut contents = Bytes::default();
    contents.unsigned_leb(types.len() as u64)?;
    for signature in types {
        contents.byte(0x60)?;
        contents.unsigned_leb(signature.parameters.len() as u64)?;
        for ty in &signature.parameters {
            contents.byte(ty.0)?;
        }
        contents.unsigned_leb(signature.results.len() as u64)?;
        for ty in &signature.results {
            contents.byte(ty.0)?;
        }
    }
    output.section(1, &contents)
}

impl Linker<'_> {
    fn tag_imports(&self, output: &mut Bytes) -> Result<(), Error> {
        for &reference in &self.ordered_tags[..self.imported_tags as usize] {
            let tag = &self.objects[reference.0 as usize].tags[reference.1 as usize];
            output.string(tag.module.as_bytes())?;
            output.string(tag.name.as_bytes())?;
            output.byte(4)?;
            output.byte(0)?;
            output.unsigned_leb(u64::from(
                self.type_indices[reference.0 as usize][tag.r#type as usize],
            ))?;
        }
        Ok(())
    }

    fn tag_section(&self, output: &mut Bytes) -> Result<(), Error> {
        if self.ordered_tags.len() == self.imported_tags as usize {
            return Ok(());
        }
        let mut tags = Bytes::default();
        tags.unsigned_leb((self.ordered_tags.len() - self.imported_tags as usize) as u64)?;
        for &reference in &self.ordered_tags[self.imported_tags as usize..] {
            tags.byte(0)?;
            let tag = &self.objects[reference.0 as usize].tags[reference.1 as usize];
            tags.unsigned_leb(u64::from(
                self.type_indices[reference.0 as usize][tag.r#type as usize],
            ))?;
        }
        output.section(13, &tags)
    }

    pub(super) fn emit(&mut self, output: &mut Bytes) -> Result<(), Error> {
        let mut init_type = 0;
        if self.ctor_index != kAbsent {
            init_type = self.types.len() as u32;
            vector::push(&mut self.types, Signature::default())?;
        }
        output.fixed(0x6d736100, 4)?;
        output.fixed(1, 4)?;
        type_section(&self.types, output)?;
        if self.imported != 0 || self.imported_tags != 0 || !self.imported_globals.is_empty() {
            let mut imports = Bytes::default();
            imports.unsigned_leb(
                u64::from(self.imported + self.imported_tags) + self.imported_globals.len() as u64,
            )?;
            for &reference in &self.ordered_functions[..self.imported as usize] {
                let function = &self.objects[reference.0 as usize].functions[reference.1 as usize];
                imports.string(function.module.as_bytes())?;
                imports.string(function.name.as_bytes())?;
                imports.byte(0)?;
                imports.unsigned_leb(u64::from(
                    self.type_indices[reference.0 as usize][function.r#type as usize],
                ))?;
            }
            self.tag_imports(&mut imports)?;
            self.global_imports(&mut imports)?;
            output.section(2, &imports)?;
        }
        let mut functions = Bytes::default();
        functions.unsigned_leb(
            (self.ordered_functions.len() - self.imported as usize
                + usize::from(self.ctor_index != kAbsent)) as u64,
        )?;
        for &reference in &self.ordered_functions[self.imported as usize..] {
            let function = &self.objects[reference.0 as usize].functions[reference.1 as usize];
            functions.unsigned_leb(u64::from(
                self.type_indices[reference.0 as usize][function.r#type as usize],
            ))?;
        }
        if self.ctor_index != kAbsent {
            functions.unsigned_leb(u64::from(init_type))?;
        }
        output.section(3, &functions)?;
        let mut table = Bytes::default();
        table.unsigned_leb(1)?;
        table.byte(0x70)?;
        table.byte(0)?;
        table.unsigned_leb(
            (self.ordered_functions.len() + 1 + usize::from(self.ctor_index != kAbsent)) as u64,
        )?;
        output.section(4, &table)?;
        let mut memory = Bytes::default();
        memory.unsigned_leb(1)?;
        memory.byte(0)?;
        // Round in the original u32 width before widening to a page count.
        let rounded = self.heap_base + 65535;
        memory.unsigned_leb(u64::from(rounded / 65536))?;
        output.section(5, &memory)?;
        self.tag_section(output)?;
        self.global_section(output)?;

        let mut exported = OrderedMap::<ByteString, (u8, u32)>::new();
        let add_export = |exported: &mut OrderedMap<ByteString, (u8, u32)>,
                          name: &[u8],
                          reference: ObjectRef|
         -> Result<(), Error> {
            let kind = self.symbol(reference).kind;
            if !matches!(kind, 0 | 1 | 2 | 4 | 5) || name == b"memory" {
                return Err(WasmError::new(&ByteString::concat(
                    b"Wasm export has an unsupported kind or conflicts with memory: ",
                    name,
                )?)?
                .into());
            }
            let entry = (
                match kind {
                    5 => 1,
                    1 | 2 => 3,
                    _ => kind,
                },
                if kind == 1 {
                    // prepare_data_exports registered each exported data name.
                    self.data_exports
                        .find_ref_by(|key| key.as_bytes().cmp(name))
                        .unwrap()
                        .0
                } else if kind == 0 {
                    self.function_index(reference)?
                } else {
                    self.symbol_value(reference)?
                },
            );
            let (value, inserted) = exported.emplace_copy_entry(name, || {
                Ok::<_, Error>((ByteString::from_bytes(name)?, entry))
            })?;
            if !inserted && *value != entry {
                return Err(WasmError::new(&ByteString::concat(
                    b"conflicting Wasm export: ",
                    name,
                )?)?
                .into());
            }
            Ok(())
        };
        for name in &self.options.exports {
            if let Some(address) = self.data_exports.find(name) {
                if name.as_bytes() == b"memory" {
                    return Err(WasmError::new(&ByteString::concat(
                        b"Wasm data export conflicts with memory: ",
                        name.as_bytes(),
                    )?)?
                    .into());
                }
                exported.emplace_copy(name, || {
                    Ok::<_, Error>((ByteString::from_bytes(name.as_bytes())?, (3, address.0)))
                })?;
            } else {
                // collect resolved each option export without a synthetic address.
                add_export(
                    &mut exported,
                    name.as_bytes(),
                    self.definitions.find(name).unwrap(),
                )?;
            }
        }
        if self.options.target == Target::Wasi && !self.options.no_startfiles {
            let name = b"_start";
            let reference = *self
                .definitions
                .find_ref_by(|key| key.as_bytes().cmp(name))
                .unwrap();
            add_export(&mut exported, name, reference)?;
        }
        let mut explicitly_named = OrderedMap::<ObjectRef, ()>::new();
        for (index, object) in self.objects.iter().enumerate() {
            if self.active.get(index) {
                for entry in &object.exports {
                    let reference = self.indexed_symbol(
                        index as u32,
                        match entry.kind {
                            1 => 5,
                            3 => 2,
                            kind => kind,
                        },
                        entry.index,
                    )?;
                    add_export(&mut exported, entry.name.as_bytes(), reference)?;
                    let selected = self.selected(reference);
                    explicitly_named.insert_set_copy(
                        &selected,
                        || Ok::<_, Error>(selected),
                        false,
                    )?;
                }
            }
        }
        for (object, source) in self.objects.iter().enumerate() {
            if self.active.get(object) {
                for (s, _) in source.symbols.iter().enumerate() {
                    let reference = (object as u32, s as u32);
                    if (self.symbol(reference).flags & 0x20) != 0
                        && explicitly_named
                            .find_ref(&self.selected(reference))
                            .is_none()
                    {
                        add_export(
                            &mut exported,
                            self.symbol(reference).name.as_bytes(),
                            reference,
                        )?;
                    }
                }
            }
        }
        let mut synthetic_export = |name: ByteString, kind: u8, index: u32| -> Result<(), Error> {
            let entry = (kind, index);
            let (value, inserted) = exported.emplace_copy_entry(&name, || {
                Ok::<_, Error>((ByteString::from_bytes(name.as_bytes())?, entry))
            })?;
            if !inserted && *value != entry {
                return Err(WasmError::new(&ByteString::concat(
                    b"conflicting Wasm runtime export: ",
                    name.as_bytes(),
                )?)?
                .into());
            }
            Ok(())
        };
        if self.options.wasm_link.export_table {
            synthetic_export(ByteString::from_bytes(b"__indirect_function_table")?, 1, 0)?;
        }
        if self.options.wasm_link.export_constructors {
            synthetic_export(
                ByteString::from_bytes(b"__wasm_call_ctors")?,
                0,
                self.ctor_index,
            )?;
        }
        let mut exports = Bytes::default();
        exports.unsigned_leb((exported.len() + 1) as u64)?;
        exports.string(b"memory")?;
        exports.byte(2)?;
        exports.unsigned_leb(0)?;
        exported.try_for_each_entry(|name, &(kind, index)| {
            exports.string(name.as_bytes())?;
            exports.byte(kind)?;
            exports.unsigned_leb(u64::from(index))?;
            Ok::<_, Error>(())
        })?;
        output.section(7, &exports)?;
        if self.ctor_index != kAbsent
            && self.options.target != Target::Wasi
            && !self.options.wasm_link.export_constructors
        {
            let mut start = Bytes::default();
            start.unsigned_leb(u64::from(self.ctor_index))?;
            output.section(8, &start)?;
        }
        self.emit_elements_code_and_data(output)
    }

    fn emit_elements_code_and_data(&mut self, output: &mut Bytes) -> Result<(), Error> {
        if !self.ordered_functions.is_empty() || self.ctor_index != kAbsent {
            let mut elements = Bytes::default();
            elements.unsigned_leb(1)?;
            elements.byte(0)?;
            elements.byte(0x41)?;
            elements.signed_leb(1)?;
            elements.byte(0x0b)?;
            elements.unsigned_leb(
                (self.ordered_functions.len() + usize::from(self.ctor_index != kAbsent)) as u64,
            )?;
            for i in 0..self.ordered_functions.len() as u32 {
                elements.unsigned_leb(u64::from(i))?;
            }
            if self.ctor_index != kAbsent {
                elements.unsigned_leb(u64::from(self.ctor_index))?;
            }
            output.section(9, &elements)?;
        }
        let mut code = Bytes::default();
        code.unsigned_leb(
            (self.ordered_functions.len() - self.imported as usize
                + usize::from(self.ctor_index != kAbsent)) as u64,
        )?;
        for i in self.imported as usize..self.ordered_functions.len() {
            let reference = self.ordered_functions[i];
            let body = if self.weak_functions.find_ref(&reference).is_some() {
                let mut body = Bytes::default();
                body.byte(0)?;
                body.byte(0x00)?;
                body.byte(0x0b)?;
                body
            } else if !self.folded_functions.is_empty() && self.folded_functions[i] != i as u32 {
                self.forwarding_body(self.folded_functions[i])?
            } else {
                self.relocated(
                    reference.0,
                    &self.objects[reference.0 as usize].functions[reference.1 as usize].code,
                    false,
                    true,
                )?
            };
            code.unsigned_leb(body.data.len() as u64)?;
            code.append(&body)?;
        }
        if self.ctor_index != kAbsent {
            let mut body = Bytes::default();
            body.byte(0)?;
            for &(_, reference) in &self.initializers {
                body.byte(0x10)?;
                body.unsigned_leb(u64::from(self.function_index(reference)?))?;
            }
            body.byte(0x0b)?;
            code.unsigned_leb(body.data.len() as u64)?;
            code.append(&body)?;
        }
        output.section(10, &code)?;
        self.data_section(output)
    }

    fn data_section(&self, output: &mut Bytes) -> Result<(), Error> {
        let mut segments = Vec::<(u32, Bytes)>::new();
        let mut previous_section = ByteString::new();
        for &reference in &self.ordered_data {
            let source = &self.objects[reference.0 as usize].data[reference.1 as usize];
            let complete_section = self.named_sections.find_ref(&source.name).is_some();
            let mut contents = self.relocated(reference.0, &source.contents, false, false)?;
            // Preserve named sections' full file image. Ordinary trailing
            // zero initialization needs no bytes in defined linear memory.
            while !complete_section && contents.data.last() == Some(&0) {
                contents.data.pop();
            }
            if contents.data.is_empty() {
                continue;
            }
            // collect placed every entry in ordered_data.
            let address = self.data.find(&reference).unwrap();
            if let Some(previous) = segments.last_mut() {
                let end = u64::from(previous.0) + previous.1.data.len() as u64;
                if end <= u64::from(address)
                    && (u64::from(address) - end <= 8
                        || (complete_section && previous_section == source.name))
                {
                    vector::resize(&mut previous.1.data, (address - previous.0) as usize, 0)?;
                    previous.1.append(&contents)?;
                    let section = ByteString::from_bytes(if complete_section {
                        source.name.as_bytes()
                    } else {
                        b""
                    })?;
                    previous_section.assign(section.as_bytes())?;
                    continue;
                }
            }
            vector::push(&mut segments, (address, contents))?;
            let section = ByteString::from_bytes(if complete_section {
                source.name.as_bytes()
            } else {
                b""
            })?;
            previous_section.assign(section.as_bytes())?;
        }
        if segments.is_empty() {
            return Ok(());
        }
        let mut data = Bytes::default();
        data.unsigned_leb(segments.len() as u64)?;
        for (address, contents) in &segments {
            data.byte(0)?;
            data.byte(0x41)?;
            data.signed_leb(i64::from(*address))?;
            data.byte(0x0b)?;
            data.unsigned_leb(contents.data.len() as u64)?;
            data.append(contents)?;
        }
        output.section(11, &data)
    }
}
