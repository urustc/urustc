//! Translation of dev/src/wasm/link_globals.cpp.

use super::{
    wasm_bytes_h::Bytes,
    wasm_encoder_h::encode_expression,
    wasm_linker_h::{Linker, ObjectRef},
    wasm_mir_h::{
        Error, Function, Op, RelocationKind, ValueType, WasmError, block_type, is_reference,
    },
    wasm_object_constants_cpp::{global_type, mutable_global},
};
use crate::compat::{byte_string::ByteString, ordered_map::OrderedMap, vector};

impl Linker<'_> {
    pub(super) fn runtime_global(&self, reference: ObjectRef) -> Result<Option<u32>, Error> {
        let source = self.symbol(reference);
        if source.kind != 2 || !source.undefined() {
            return Ok(None);
        }
        let object = &self.objects[reference.0 as usize];
        let global = &object.global_imports[source.index as usize];
        if global.module.as_bytes() != b"env" {
            return Ok(None);
        }
        let index = match global.name.as_bytes() {
            b"__stack_pointer" => 0,
            b"__memory_base" => 1,
            b"__table_base" => 2,
            _ => return Ok(None),
        };
        if global.r#type != ValueType::I32 || (index == 0 && !global.mutable_value) {
            let mut message = ByteString::concat(
                object.path.as_bytes(),
                b": Wasm runtime global type/mutability mismatch: ",
            )?;
            message.append(global.name.as_bytes())?;
            return Err(WasmError::new(&message)?.into());
        }
        Ok(Some(index))
    }

    pub(super) fn prepare_globals(&mut self) -> Result<(), Error> {
        let mut positions = OrderedMap::new();
        for (i, &reference) in self.ordered_globals.iter().enumerate() {
            positions.emplace_with(reference, || Ok::<_, Error>(i as u32))?;
        }
        let mut users = Vec::new();
        vector::resize_default(&mut users, self.ordered_globals.len())?;
        let mut incoming = Vec::new();
        vector::resize(&mut incoming, self.ordered_globals.len(), 0u32)?;
        for (i, &reference) in self.ordered_globals.iter().enumerate() {
            let object = &self.objects[reference.0 as usize];
            if (reference.1 as usize) < object.global_imports.len() {
                continue;
            }
            let mut dependencies = OrderedMap::<u32, ()>::new();
            for relocation in &object.global_definitions
                [reference.1 as usize - object.global_imports.len()]
            .initializer
            .relocations
            {
                if relocation.kind == RelocationKind::GlobalIndex
                    && object.symbols[relocation.index as usize].kind == 2
                {
                    let target = self.selected((reference.0, relocation.index));
                    if let Some(found) = positions.find(&(target.0, self.symbol(target).index)) {
                        dependencies.insert_set_copy(&found, || Ok::<_, Error>(found), false)?;
                    }
                }
            }
            incoming[i] = dependencies.len() as u32;
            dependencies.try_for_each_key(|&dependency| {
                vector::push(&mut users[dependency as usize], i as u32)
            })?;
        }
        let mut ready = OrderedMap::<u32, ()>::new();
        for (i, &count) in incoming.iter().enumerate() {
            if count == 0 {
                let i = i as u32;
                ready.insert_set_copy(&i, || Ok::<_, Error>(i), false)?;
            }
        }
        let mut ordered = Vec::new();
        while let Some(next) = ready.pop_first_key() {
            vector::push(&mut ordered, self.ordered_globals[next as usize])?;
            for &user in &users[next as usize] {
                incoming[user as usize] -= 1;
                if incoming[user as usize] == 0 {
                    ready.insert_set_copy(&user, || Ok::<_, Error>(user), false)?;
                }
            }
        }
        if ordered.len() != self.ordered_globals.len() {
            return Err(WasmError::from_literal(
                b"Wasm global initializers form a cycle after symbol resolution",
            )?
            .into());
        }
        vector::swap(&mut self.ordered_globals, &mut ordered);
        let base = self.imported_globals.len() as u64
            + 3
            + self.address_globals.len() as u64
            + self.data_exports.len() as u64;
        if base + self.ordered_globals.len() as u64 > u64::from(u32::MAX) {
            return Err(WasmError::from_literal(b"too many Wasm globals")?.into());
        }
        for (i, &reference) in self.imported_globals.iter().enumerate() {
            *self.globals.subscript_default(reference)? = i as u32;
        }
        for (i, &reference) in self.ordered_globals.iter().enumerate() {
            *self.globals.subscript_default(reference)? = (base + i as u64) as u32;
        }
        Ok(())
    }

    pub(super) fn global_imports(&self, output: &mut Bytes) -> Result<(), Error> {
        for &reference in &self.imported_globals {
            let global = &self.objects[reference.0 as usize].global_imports[reference.1 as usize];
            output.string(global.module.as_bytes())?;
            output.string(global.name.as_bytes())?;
            output.byte(3)?;
            output.byte(global.r#type.0)?;
            output.byte(u8::from(global.mutable_value))?;
        }
        Ok(())
    }

    pub(super) fn global_section(&self, output: &mut Bytes) -> Result<(), Error> {
        let mut globals = Bytes::default();
        globals.unsigned_leb(
            (3 + self.address_globals.len() + self.data_exports.len() + self.ordered_globals.len())
                as u64,
        )?;
        for index in 0..3 {
            globals.byte(0x7f)?;
            globals.byte(1)?;
            globals.byte(0x41)?;
            globals.signed_leb(if index == 0 {
                i64::from(self.stack_top)
            } else {
                0
            })?;
            globals.byte(0x0b)?;
        }
        let mut addresses = Vec::new();
        vector::resize(&mut addresses, self.address_globals.len(), (0, 0))?;
        self.address_globals
            .try_for_each_entry(|&reference, &index| {
                addresses[index as usize - self.imported_globals.len() - 3] = reference;
                Ok::<_, Error>(())
            })?;
        for &address in &addresses {
            globals.byte(0x7f)?;
            globals.byte(1)?;
            globals.byte(0x41)?;
            globals.signed_leb(i64::from(self.symbol_value(address)? as i32))?;
            globals.byte(0x0b)?;
        }
        self.data_exports.try_for_each_entry(|_, &(_, address)| {
            globals.byte(0x7f)?;
            globals.byte(0)?;
            globals.byte(0x41)?;
            globals.signed_leb(i64::from(address as i32))?;
            globals.byte(0x0b)?;
            Ok::<_, Error>(())
        })?;
        for &reference in &self.ordered_globals {
            let object = &self.objects[reference.0 as usize];
            let ty = global_type(object, reference.1);
            globals.byte(ty.0)?;
            globals.byte(u8::from(mutable_global(object, reference.1)))?;
            if reference.1 as usize >= object.global_imports.len() {
                globals.append(
                    &self.relocated(
                        reference.0,
                        &object.global_definitions
                            [reference.1 as usize - object.global_imports.len()]
                        .initializer,
                        true,
                        false,
                    )?,
                )?;
            } else {
                let mut zero = Function::default();
                if ty == ValueType::V128 {
                    zero.emit(Op::V128Const, &[0; 16])?;
                } else {
                    let op = if is_reference(ty) {
                        Op::RefNull
                    } else if ty == ValueType::I32 {
                        Op::I32Const
                    } else if ty == ValueType::I64 {
                        Op::I64Const
                    } else if ty == ValueType::F32 {
                        Op::F32Const
                    } else {
                        Op::F64Const
                    };
                    zero.emit(op, &[if is_reference(ty) { block_type(ty) } else { 0 }])?;
                }
                zero.emit(Op::End, &[])?;
                encode_expression(&zero, &mut globals)?;
            }
        }
        output.section(6, &globals)
    }
}
