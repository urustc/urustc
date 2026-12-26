use super::{
    backend_options_h::Options,
    target_model_h::Target,
    wasm_bytes_h::Bytes,
    wasm_linker_h::{Linker, ObjectRef, kAbsent},
    wasm_mir_h::{Error, RelocationKind, WasmError},
    wasm_module_h::Signature,
    wasm_object_code_cpp::validate_object_code,
    wasm_object_constants_cpp::{global_type, mutable_global},
    wasm_object_features_cpp::validate_link_features,
    wasm_object_h::{Object, ObjectChunk},
};
use crate::compat::{
    algorithm::stable_partition, byte_string::ByteString, sequence, stable_sort::stable_sort,
    vector,
};

impl<'a> Linker<'a> {
    pub(super) fn indexed_symbol(
        &self,
        object: u32,
        kind: u8,
        value: u32,
    ) -> Result<ObjectRef, Error> {
        for (index, source) in self.objects[object as usize].symbols.iter().enumerate() {
            if source.kind == kind && source.index == value {
                return Ok((object, index as u32));
            }
        }
        Err(WasmError::from_literal(b"Wasm indexed entry has no linking symbol")?.into())
    }

    pub(super) fn selected(&self, reference: ObjectRef) -> ObjectRef {
        let source = self.symbol(reference);
        if source.local() {
            return reference;
        }
        self.definitions.find(&source.name).unwrap_or(reference)
    }

    pub(super) fn host_import(&self, reference: ObjectRef) -> bool {
        let source = self.symbol(reference);
        if (source.kind != 0 && source.kind != 2 && source.kind != 4) || !source.undefined() {
            return false;
        }
        let object = &self.objects[reference.0 as usize];
        if source.kind == 2 {
            return object.global_imports[source.index as usize]
                .module
                .as_bytes()
                != b"env"
                || (source.flags & 0x40) != 0;
        }
        if source.kind == 4 {
            return object.tags[source.index as usize].module.as_bytes() != b"env"
                || (source.flags & 0x40) != 0;
        }
        let function = &object.functions[source.index as usize];
        function.module.as_bytes() != b"env"
            || (source.flags & 0x40) != 0
            || self
                .options
                .wasm_link
                .contains_import(source.name.as_bytes())
    }

    fn resolve(&mut self) -> Result<(), Error> {
        self.active.resize(self.objects.len(), false)?;
        vector::resize_default(&mut self.typed_function_uses, self.objects.len())?;
        for (i, object) in self.objects.iter().enumerate() {
            if object.archive_member {
                for (j, candidate) in object.symbols.iter().enumerate() {
                    if !candidate.undefined() && !candidate.local() && candidate.kind != 3 {
                        self.archive_index.emplace_copy(&candidate.name, || {
                            Ok::<_, Error>((
                                ByteString::from_bytes(candidate.name.as_bytes())?,
                                (i as u32, j as u32),
                            ))
                        })?;
                    }
                }
            }
        }
        for (i, object) in self.objects.iter().enumerate() {
            if !object.archive_member {
                self.activate(i as u32)?;
            }
        }
        Ok(())
    }

    fn lookup(&mut self, name: &[u8]) -> Result<ObjectRef, Error> {
        if self
            .definitions
            .find_ref_by(|key| key.as_bytes().cmp(name))
            .is_none()
            && let Some(member) = self
                .archive_index
                .find_ref_by(|key| key.as_bytes().cmp(name))
        {
            self.activate(member.0)?;
        }
        Ok(self
            .definitions
            .find_ref_by(|key| key.as_bytes().cmp(name))
            .copied()
            .unwrap_or((kAbsent, kAbsent)))
    }

    fn activate(&mut self, i: u32) -> Result<(), Error> {
        if self.active.get(i as usize) {
            return Ok(());
        }
        self.active.set(i as usize, true);
        vector::push(&mut self.pending_objects, i)?;
        if self.objects[i as usize].archive_member {
            validate_object_code(&self.objects[i as usize])?;
        }
        let object = &self.objects[i as usize];
        for group in &object.groups {
            let duplicate = !self.groups.insert_set_copy(
                &group.name,
                || ByteString::from_bytes(group.name.as_bytes()),
                false,
            )?;
            for &(kind, index) in &group.members {
                let member = index as usize;
                let valid = match kind {
                    0 => member < object.data.len(),
                    1 => member < object.functions.len() && !object.functions[member].imported,
                    2 => {
                        member >= object.global_imports.len()
                            && member
                                < object.global_imports.len() + object.global_definitions.len()
                    }
                    3 => member < object.tags.len() && !object.tags[member].imported,
                    _ => false,
                };
                if !valid {
                    return Err(WasmError::from_literal(
                        b"invalid or unsupported Wasm COMDAT member",
                    )?
                    .into());
                }
                if duplicate {
                    let discarded = match kind {
                        0 => &mut self.discarded_data,
                        1 => &mut self.discarded_functions,
                        2 => &mut self.discarded_globals,
                        _ => &mut self.discarded_tags,
                    };
                    let key = (i, index);
                    discarded.insert_set_copy(&key, || Ok::<_, Error>(key), false)?;
                }
            }
        }
        for (j, candidate) in object.symbols.iter().enumerate() {
            if candidate.undefined() || candidate.local() || candidate.kind == 3 {
                continue;
            }
            let key = (i, candidate.index);
            if (candidate.kind == 0 && self.discarded_functions.find_ref(&key).is_some())
                || (candidate.kind == 1 && self.discarded_data.find_ref(&key).is_some())
                || (candidate.kind == 4 && self.discarded_tags.find_ref(&key).is_some())
                || (candidate.kind == 2 && self.discarded_globals.find_ref(&key).is_some())
            {
                continue;
            }
            let (entry, inserted) = self.definitions.emplace_copy_entry(&candidate.name, || {
                Ok::<_, Error>((
                    ByteString::from_bytes(candidate.name.as_bytes())?,
                    (i, j as u32),
                ))
            })?;
            if !inserted {
                let prior = &self.objects[entry.0 as usize].symbols[entry.1 as usize];
                if prior.kind != candidate.kind || (!prior.weak() && !candidate.weak()) {
                    return Err(WasmError::new(&ByteString::concat(
                        b"duplicate or incompatible Wasm definition: ",
                        candidate.name.as_bytes(),
                    )?)?
                    .into());
                }
                if prior.weak() && !candidate.weak() {
                    *entry = (i, j as u32);
                }
            }
        }
        for (j, source) in object.symbols.iter().enumerate() {
            if (source.flags & 0xa0) != 0
                || (source.kind == 1
                    && !source.undefined()
                    && (object.data[source.index as usize].flags & 4) != 0)
            {
                vector::push(&mut self.roots, (i, j as u32))?;
            }
        }
        for &(priority, symbol) in &object.initializers {
            let reference = (i, symbol);
            if self
                .discarded_functions
                .find_ref(&(i, self.symbol(reference).index))
                .is_none()
            {
                vector::push(&mut self.roots, reference)?;
                vector::push(&mut self.initializers, (priority, reference))?;
            }
        }
        for entry in &object.exports {
            let reference = self.indexed_symbol(
                i,
                match entry.kind {
                    1 => 5,
                    3 => 2,
                    kind => kind,
                },
                entry.index,
            )?;
            vector::push(&mut self.roots, reference)?;
            if entry.kind == 0 {
                self.require_function_type(reference)?;
            }
        }
        Ok(())
    }

    fn require_function_type(&mut self, reference: ObjectRef) -> Result<(), Error> {
        let uses = &mut self.typed_function_uses[reference.0 as usize];
        if uses.is_empty() {
            vector::resize(uses, self.objects[reference.0 as usize].symbols.len(), 0)?;
        }
        uses[reference.1 as usize] = 1;
        Ok(())
    }

    fn validate_symbols(&self) -> Result<(), Error> {
        for (i, object) in self.objects.iter().enumerate() {
            if self.active.get(i) {
                for (j, source) in object.symbols.iter().enumerate() {
                    let reference = (i as u32, j as u32);
                    let definition = self.selected(reference);
                    let target = self.symbol(definition);
                    let target_object = &self.objects[definition.0 as usize];
                    if source.kind != target.kind {
                        return Err(WasmError::new(&ByteString::concat(
                            b"Wasm symbol kind mismatch: ",
                            source.name.as_bytes(),
                        )?)?
                        .into());
                    }
                    if source.kind == 0 {
                        // Address-only imports can carry a placeholder type.
                        let typed = !source.undefined()
                            || self.host_import(reference)
                            || (source.flags & 0x20) != 0
                            || (!self.typed_function_uses[i].is_empty()
                                && self.typed_function_uses[i][j] != 0);
                        if typed
                            && object.types[object.functions[source.index as usize].r#type as usize]
                                != target_object.types
                                    [target_object.functions[target.index as usize].r#type as usize]
                        {
                            return Err(WasmError::new(&ByteString::concat(
                                b"Wasm function signature mismatch: ",
                                source.name.as_bytes(),
                            )?)?
                            .into());
                        }
                    }
                    if source.kind == 2
                        && (global_type(object, source.index)
                            != global_type(target_object, target.index)
                            || mutable_global(object, source.index)
                                != mutable_global(target_object, target.index))
                    {
                        return Err(WasmError::new(&ByteString::concat(
                            b"Wasm global type/mutability mismatch: ",
                            source.name.as_bytes(),
                        )?)?
                        .into());
                    }
                    if source.kind == 4
                        && object.types[object.tags[source.index as usize].r#type as usize]
                            != target_object.types
                                [target_object.tags[target.index as usize].r#type as usize]
                    {
                        return Err(WasmError::new(&ByteString::concat(
                            b"Wasm tag signature mismatch: ",
                            source.name.as_bytes(),
                        )?)?
                        .into());
                    }
                }
            }
        }
        Ok(())
    }

    fn resolve_archive_references(&mut self) -> Result<(), Error> {
        // Dead references can still extract overriding archive definitions.
        while self.next_pending < self.pending_objects.len() {
            let index = self.pending_objects[self.next_pending];
            self.next_pending += 1;
            for source in &self.objects[index as usize].symbols {
                if source.undefined() && !source.weak() && source.kind != 3 {
                    self.lookup(source.name.as_bytes())?;
                }
            }
        }
        Ok(())
    }

    fn dependencies(&mut self, object: u32, chunk: &ObjectChunk) -> Result<(), Error> {
        for relocation in &chunk.relocations {
            if relocation.kind != RelocationKind::TypeIndex {
                if relocation.kind == RelocationKind::FunctionIndex {
                    self.require_function_type((object, relocation.index))?;
                }
                self.visit((object, relocation.index))?;
            }
        }
        Ok(())
    }

    fn visit(&mut self, mut reference: ObjectRef) -> Result<(), Error> {
        if self.symbol(reference).undefined()
            && !self.symbol(reference).weak()
            && !self.host_import(reference)
        {
            self.lookup(self.symbol(reference).name.as_bytes())?;
        }
        reference = self.selected(reference);
        let source = self.symbol(reference);
        if source.kind == 5 || (source.kind == 2 && self.runtime_global(reference)?.is_some()) {
            return Ok(());
        }
        if source.undefined() && !self.host_import(reference) {
            if source.kind == 0 && source.name.as_bytes() == b"__wasm_call_ctors" {
                let object = &self.objects[reference.0 as usize];
                let ty = &object.types[object.functions[source.index as usize].r#type as usize];
                if !ty.parameters.is_empty() || !ty.results.is_empty() {
                    return Err(WasmError::from_literal(
                        b"Wasm constructor wrapper signature is not void()",
                    )?
                    .into());
                }
                self.needs_ctors = true;
                return Ok(());
            }
            if source.kind == 1
                && (self.synthetic_data(source.name.as_bytes())?.is_some()
                    || self.request_section_boundary(source.name.as_bytes())?)
            {
                return Ok(());
            }
            if !source.weak() || source.kind == 4 {
                return Err(WasmError::new(&ByteString::concat(
                    b"undefined Wasm symbol: ",
                    source.name.as_bytes(),
                )?)?
                .into());
            }
            if source.kind == 0 {
                let key = (reference.0, source.index);
                self.weak_functions
                    .insert_set_copy(&key, || Ok::<_, Error>(key), false)?;
            } else if source.kind != 2 {
                return Ok(());
            }
        }
        let key = (reference.0, source.index);
        if source.kind == 0 {
            if !self.functions.emplace_with(key, || Ok::<_, Error>(0))? {
                return Ok(());
            }
            vector::push(&mut self.ordered_functions, key)?;
        } else if source.kind == 1 {
            if !self.data.emplace_with(key, || Ok::<_, Error>(0))? {
                return Ok(());
            }
            vector::push(&mut self.ordered_data, key)?;
        } else if source.kind == 2 {
            if !self.globals.emplace_with(key, || Ok::<_, Error>(0))? {
                return Ok(());
            }
            let ordered = if source.undefined() && self.host_import(reference) {
                &mut self.imported_globals
            } else {
                &mut self.ordered_globals
            };
            vector::push(ordered, key)?;
        } else if source.kind == 4 {
            if !self.tags.emplace_with(key, || Ok::<_, Error>(0))? {
                return Ok(());
            }
            vector::push(&mut self.ordered_tags, key)?;
        } else {
            return Err(WasmError::from_literal(b"unsupported live Wasm symbol kind")?.into());
        }
        Ok(())
    }

    fn collect(&mut self) -> Result<(), Error> {
        loop {
            self.resolve_archive_references()?;
            let before = (0..self.active.len())
                .filter(|&i| self.active.get(i))
                .count();
            self.functions.clear();
            self.weak_functions.clear();
            self.data.clear();
            self.tags.clear();
            self.globals.clear();
            self.ordered_globals.clear();
            self.imported_globals.clear();
            self.ordered_functions.clear();
            self.ordered_data.clear();
            self.ordered_tags.clear();
            self.named_sections.clear();
            if self.options.target == Target::Wasi && !self.options.no_startfiles {
                let entry = self.lookup(b"_start")?;
                if entry.0 == kAbsent || self.symbol(entry).kind != 0 {
                    return Err(
                        WasmError::from_literal(b"WASI command has no _start function")?.into(),
                    );
                }
                let object = &self.objects[entry.0 as usize];
                let ty = &object.types
                    [object.functions[self.symbol(entry).index as usize].r#type as usize];
                if !ty.parameters.is_empty() || !ty.results.is_empty() {
                    return Err(
                        WasmError::from_literal(b"WASI _start signature is not void()")?.into(),
                    );
                }
                self.visit(entry)?;
            }
            for name in &self.options.exports {
                let reference = self.lookup(name.as_bytes())?;
                if reference.0 == kAbsent {
                    if !self.request_section_boundary(name.as_bytes())?
                        && self.synthetic_data(name.as_bytes())?.is_none()
                    {
                        return Err(WasmError::new(&ByteString::concat(
                            b"undefined Wasm export: ",
                            name.as_bytes(),
                        )?)?
                        .into());
                    }
                } else {
                    self.visit(reference)?;
                }
            }
            for name in &self.options.wasm_link.kept {
                let reference = self.lookup(name.as_bytes())?;
                if reference.0 != kAbsent {
                    self.visit(reference)?;
                }
            }
            let (mut next_root, mut next_function, mut next_data, mut next_global) = (0, 0, 0, 0);
            while next_root < self.roots.len()
                || next_function < self.ordered_functions.len()
                || next_data < self.ordered_data.len()
                || next_global < self.ordered_globals.len()
            {
                while next_root < self.roots.len() {
                    let reference = self.roots[next_root];
                    next_root += 1;
                    self.visit(reference)?;
                }
                if next_function < self.ordered_functions.len() {
                    let reference = self.ordered_functions[next_function];
                    next_function += 1;
                    self.dependencies(
                        reference.0,
                        &self.objects[reference.0 as usize].functions[reference.1 as usize].code,
                    )?;
                }
                if next_data < self.ordered_data.len() {
                    let reference = self.ordered_data[next_data];
                    next_data += 1;
                    self.dependencies(
                        reference.0,
                        &self.objects[reference.0 as usize].data[reference.1 as usize].contents,
                    )?;
                }
                if next_global < self.ordered_globals.len() {
                    let reference = self.ordered_globals[next_global];
                    next_global += 1;
                    let object = &self.objects[reference.0 as usize];
                    if reference.1 as usize >= object.global_imports.len() {
                        self.dependencies(
                            reference.0,
                            &object.global_definitions
                                [reference.1 as usize - object.global_imports.len()]
                            .initializer,
                        )?;
                    }
                }
            }
            if before
                == (0..self.active.len())
                    .filter(|&i| self.active.get(i))
                    .count()
            {
                break;
            }
        }
        stable_sort(&mut self.initializers, |a, b| a.0 < b.0);
        stable_partition(&mut self.ordered_functions, |&reference| {
            self.objects[reference.0 as usize].functions[reference.1 as usize].imported
                && self.weak_functions.find_ref(&reference).is_none()
        });
        for (i, &reference) in self.ordered_functions.iter().enumerate() {
            *self.functions.subscript_default(reference)? = i as u32;
            self.imported += u32::from(
                self.objects[reference.0 as usize].functions[reference.1 as usize].imported
                    && self.weak_functions.find_ref(&reference).is_none(),
            );
        }
        stable_partition(&mut self.ordered_tags, |&reference| {
            self.objects[reference.0 as usize].tags[reference.1 as usize].imported
        });
        for (i, &reference) in self.ordered_tags.iter().enumerate() {
            *self.tags.subscript_default(reference)? = i as u32;
            self.imported_tags +=
                u32::from(self.objects[reference.0 as usize].tags[reference.1 as usize].imported);
        }

        if self.options.wasm_stack_size > 0x40000000 {
            return Err(WasmError::from_literal(
                b"Wasm linked data and stack exceed the supported memory range",
            )?
            .into());
        }
        self.stack_top = (self.options.wasm_stack_size + 15) & !15;
        self.data_base = self.stack_top.max(1024);
        let mut end = u64::from(self.data_base);
        self.group_named_sections();
        for &reference in &self.ordered_data {
            let data = &self.objects[reference.0 as usize].data[reference.1 as usize];
            let align = 1u64 << data.alignment;
            end = (end + align - 1) & !(align - 1);
            let size = data.contents.bytes.data.len() as u64;
            if end + size > 0x7fd00000 {
                return Err(WasmError::from_literal(
                    b"Wasm linked data exceeds the supported memory range",
                )?
                .into());
            }
            *self.data.subscript_default(reference)? = end as u32;
            if let Some(section) = self.named_sections.find_mut(&data.name) {
                if section.0 == kAbsent {
                    section.0 = end as u32;
                }
                section.1 = (end + size) as u32;
            }
            end += size;
        }
        self.heap_base = ((end + 15) & !15) as u32;
        if self.needs_ctors
            || !self.initializers.is_empty()
            || self.options.wasm_link.export_constructors
        {
            self.ctor_index = self.ordered_functions.len() as u32;
        }
        Ok(())
    }

    fn run(&mut self, output: &mut Bytes) -> Result<(), Error> {
        self.resolve()?;
        self.collect()?;
        self.validate_symbols()?;
        if !self.options.wasm_atomics {
            for (i, object) in self.objects.iter().enumerate() {
                if self.active.get(i) {
                    for (prefix, feature) in &object.features {
                        if *prefix == b'+' && feature.as_bytes() == b"atomics" {
                            return Err(WasmError::from_literal(
                                b"Wasm atomic objects require -matomics",
                            )?
                            .into());
                        }
                    }
                }
            }
        }
        validate_link_features(self.objects, &self.active)?;
        self.prepare_address_globals()?;
        self.prepare_data_exports()?;
        self.prepare_globals()?;
        for (object_index, object) in self.objects.iter().enumerate() {
            let mut indices = Vec::new();
            if !self.active.get(object_index) {
                vector::push(&mut self.type_indices, indices)?;
                continue;
            }
            for ty in &object.types {
                match self.types.iter().position(|candidate| candidate == ty) {
                    None => {
                        vector::push(&mut indices, self.types.len() as u32)?;
                        vector::push_with(&mut self.types, || {
                            let parameters = sequence::copy(&ty.parameters)?;
                            let results = sequence::copy(&ty.results)?;
                            Ok::<_, Error>(Signature {
                                parameters,
                                results,
                            })
                        })?;
                    }
                    Some(found) => vector::push(&mut indices, found as u32)?,
                }
            }
            vector::push(&mut self.type_indices, indices)?;
        }
        if self.options.wasm_link.fold_functions {
            self.fold_functions()?;
        }
        self.emit(output)
    }
}

pub fn link_objects(
    objects: &[Object],
    options: &Options,
    output: &mut Bytes,
) -> Result<(), Error> {
    Linker::new(objects, options).run(output)
}
