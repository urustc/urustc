//! Translation of dev/src/wasm/nonlocal_jumps.cpp.
use super::{
    lowir_instruction_h::{Instruction, kNoId},
    lowir_program_h::NonlocalFunction,
    lowir_types_h::{Opcode, TypeKind, ValueKind},
    wasm_bytes_h::Bytes,
    wasm_encoder_h::encode_function,
    wasm_mir_h::{Error, Function, Op, RelocationKind, ValueType, WasmError, block_type},
    wasm_module_h::Module,
    wasm_object_cursor_h::Cursor,
    wasm_object_h::{Object, ObjectSymbol, ObjectTag, write_assembly_body},
    wasm_selector_h::{NonlocalFragment, Selector},
    wasm_validation_h::validate_function,
};
use crate::compat::{byte_string::ByteString, vector};

pub fn make_nonlocal_wrapper(module: &Module, function: &mut Function) -> Result<(), Error> {
    function.parameter_count = 2;
    vector::assign_copy(&mut function.locals, &[ValueType::I32, ValueType::I32])?;
    function.emit(Op::LocalGet, &[0])?;
    function.emit(Op::LocalGet, &[0])?;
    function.emit(Op::I32Store, &[2, 8])?;
    function.emit(Op::LocalGet, &[0])?;
    function.emit(Op::I32Const, &[1])?;
    function.emit(Op::LocalGet, &[1])?;
    function.emit(Op::LocalGet, &[1])?;
    function.emit(Op::I32Eqz, &[])?;
    function.emit(Op::Select, &[])?;
    function.emit(Op::I32Store, &[2, 12])?;
    function.emit(Op::LocalGet, &[0])?;
    function.emit(Op::I32Const, &[8])?;
    function.emit(Op::I32Add, &[])?;
    function.emit(Op::Throw, &[module.nonlocal_tag_index.into()])?;
    function.relocate(RelocationKind::TagIndex, module.nonlocal_tag_symbol, 0, 0)?;
    function.emit(Op::End, &[])?;
    Ok(())
}

pub fn append_nonlocal_objects(
    module: &Module,
    object: &mut Object,
    symbols: &mut [u32],
) -> Result<(), Error> {
    if module.nonlocal_tag_symbol == kNoId {
        return Ok(());
    }
    symbols[module.nonlocal_tag_symbol as usize] = object.symbols.len() as u32;
    let tag = ObjectTag {
        r#type: module.tag_types[module.nonlocal_tag_index as usize],
        name: ByteString::from_bytes(b"__c_longjmp")?,
        ..Default::default()
    };
    let identity = ObjectSymbol {
        kind: 4,
        index: module.nonlocal_tag_index,
        name: ByteString::from_bytes(tag.name.as_bytes())?,
        flags: 1,
        ..Default::default()
    };
    vector::push(&mut object.symbols, identity)?;
    vector::push(&mut object.tags, tag)?;
    for &id in &module.nonlocal_wrappers {
        let mut function = Function::default();
        make_nonlocal_wrapper(module, &mut function)?;
        let index = module.function_indices[id as usize] as usize;
        let destination = &mut object.functions[index];
        validate_function(
            &function,
            &object.types[destination.r#type as usize],
            module,
        )?;
        if !object.assembly_bodies.is_empty() {
            for relocation in &mut function.relocations {
                relocation.index = symbols[relocation.index as usize];
            }
            let mut output = std::mem::take(&mut object.assembly_bodies[index]);
            let result = write_assembly_body(&function, object, &mut output);
            object.assembly_bodies[index] = output;
            result?;
            continue;
        }
        let mut encoded = Bytes::default();
        encode_function(
            &function,
            &mut encoded,
            Some(&mut destination.code.relocations),
        )?;
        let mut body = Cursor::from_bytes(&encoded);
        body.u32()?;
        let prefix = body.position();
        destination.code.bytes = body.bytes()?;
        for relocation in &mut destination.code.relocations {
            relocation.offset = relocation.offset.wrapping_sub(prefix);
            relocation.index = symbols[relocation.index as usize];
        }
    }
    Ok(())
}

impl Selector<'_> {
    pub(super) fn plan_nonlocal_jumps(&mut self) -> Result<(), Error> {
        if self.module_.nonlocal_calls.is_empty() {
            return Ok(());
        }
        let mut any = false;
        for &block in &self.body_.layout {
            let mut i = self.body_.blocks[block as usize].first;
            while i != kNoId {
                let inst = &self.body_.instructions[i as usize];
                any = any
                    || (inst.op == Opcode::Call
                        && inst.ops[0].is(ValueKind::Symbol)
                        && self.module_.nonlocal_function(inst.ops[0].index)
                            == NonlocalFunction::Setjmp);
                i = inst.next;
            }
        }
        if !any {
            return Ok(());
        }
        vector::assign(
            &mut self.nonlocal_sites_,
            self.body_.instructions.len(),
            kNoId,
        )?;
        self.number_pc_cases()?;
        let mut next = self.body_.layout.len() as u32;
        for &block in &self.body_.layout {
            if self.exceptions_.is_some_and(|plan| {
                plan.active
                    && plan.layout.analysis.live_sites()
                        [plan.layout.layout_of[block as usize] as usize]
                        == 0
            }) {
                continue;
            }
            let mut first = self.body_.blocks[block as usize].first;
            let mut previous = kNoId;
            let mut id = self.pc_cases_[block as usize];
            let mut i = first;
            while i != kNoId {
                let call = i;
                let inst = &self.body_.instructions[i as usize];
                i = inst.next;
                if inst.op != Opcode::Call
                    || !inst.ops[0].is(ValueKind::Symbol)
                    || self.module_.nonlocal_function(inst.ops[0].index) != NonlocalFunction::Setjmp
                {
                    continue;
                }
                let signature = self.program_.call_signature(inst);
                if signature.is_none_or(|signature| {
                    inst.r#type.kind() != TypeKind::I32
                        || inst.extra_count == 0
                        || inst.extra_count > 2
                        || self.program_.parameters[signature.first_parameter as usize]
                            .r#type
                            .kind()
                            != TypeKind::Ptr
                }) {
                    return Err(WasmError::from_literal(
                        b"setjmp requires its typed C pointer boundary",
                    )?
                    .into());
                }
                self.nonlocal_sites_[call as usize] = next;
                vector::push(
                    &mut self.nonlocal_fragments_,
                    NonlocalFragment {
                        id,
                        block,
                        first,
                        past: inst.next,
                        result_call: previous,
                        next,
                    },
                )?;
                id = next;
                next = next.wrapping_add(1);
                first = inst.next;
                previous = call;
            }
            vector::push(
                &mut self.nonlocal_fragments_,
                NonlocalFragment {
                    id,
                    block,
                    first,
                    past: kNoId,
                    result_call: previous,
                    next: kNoId,
                },
            )?;
        }
        self.jump_result_ = self.add_local(ValueType::I32)?;
        self.jump_payload_ = self.add_local(ValueType::I32)?;
        self.jump_environment_ = self.add_local(ValueType::I32)?;
        self.jump_reference_ = self.add_local(ValueType::ExnRef)?;
        Ok(())
    }

    pub(super) fn nonlocal_call(&mut self, inst: &Instruction) -> Result<bool, Error> {
        if self.nonlocal_sites_.is_empty()
            || self.nonlocal_sites_[self.current_inst_ as usize] == kNoId
        {
            return Ok(false);
        }
        self.value(
            self.body_.operands[inst.extra_first as usize],
            self.program_.pointer_type(),
        )?;
        self.out_
            .emit(Op::LocalSet, &[self.jump_environment_.into()])?;
        self.out_
            .emit(Op::LocalGet, &[self.jump_environment_.into()])?;
        self.out_.emit(Op::LocalGet, &[self.frame_.into()])?;
        self.out_.emit(Op::I32Store, &[2, 0])?;
        self.out_
            .emit(Op::LocalGet, &[self.jump_environment_.into()])?;
        self.out_.emit(
            Op::I32Const,
            &[self.nonlocal_sites_[self.current_inst_ as usize].into()],
        )?;
        self.out_.emit(Op::I32Store, &[2, 4])?;
        // Retain the allocation preceding setjmp while discarding younger frames.
        self.out_
            .emit(Op::LocalGet, &[self.jump_environment_.into()])?;
        self.out_.emit(Op::GlobalGet, &[0])?;
        self.out_
            .relocate(RelocationKind::GlobalIndex, self.module_.stack_symbol, 0, 0)?;
        self.out_.emit(Op::I32Store, &[2, 16])?;
        self.out_.emit(Op::I32Const, &[0])?;
        self.out_.emit(Op::LocalSet, &[self.jump_result_.into()])?;
        Ok(true)
    }

    pub(super) fn nonlocal_dispatch(&mut self) -> Result<(), Error> {
        use super::wasm_mir_h::CatchKind;
        self.pc_ = self.add_local(ValueType::I32)?;
        self.out_.emit(Op::I32Const, &[0])?;
        self.out_.emit(Op::LocalSet, &[self.pc_.into()])?;
        self.out_.emit(Op::Loop, &[block_type(ValueType::Void)])?;
        self.out_
            .emit(Op::Block, &[self.module_.nonlocal_pair_type.into()])?;
        self.out_.relocate(
            RelocationKind::TypeIndex,
            self.module_.nonlocal_pair_type,
            0,
            0,
        )?;
        self.out_.emit(
            Op::TryTable,
            &[
                block_type(ValueType::Void),
                1,
                CatchKind::TagRef.0 as u64,
                self.module_.nonlocal_tag_index.into(),
                0,
            ],
        )?;
        self.out_.relocate(
            RelocationKind::TagIndex,
            self.module_.nonlocal_tag_symbol,
            3,
            0,
        )?;
        let count = self.nonlocal_fragments_.len() as u32;
        let mut depths = Vec::new();
        vector::resize(
            &mut depths,
            self.body_.layout.len() + count as usize + 1,
            count,
        )?;
        for (i, fragment) in self.nonlocal_fragments_.iter().enumerate() {
            depths[fragment.id as usize] = i as u32;
        }
        for _ in 0..=count {
            self.out_.emit(Op::Block, &[block_type(ValueType::Void)])?;
        }
        self.nesting_ = count + 4;
        self.out_.emit(Op::LocalGet, &[self.pc_.into()])?;
        self.out_.emit(Op::BrTable, &[])?;
        for &depth in &depths {
            vector::push(&mut self.out_.operands, depth.into())?;
        }
        self.out_.instructions.last_mut().unwrap().operands.count = depths.len() as u32;
        for i in 0..count as usize {
            let fragment = self.nonlocal_fragments_[i];
            self.out_.emit(Op::End, &[])?;
            self.nesting_ -= 1;
            self.current_block_ = fragment.block;
            if fragment.result_call != kNoId {
                let result = self.body_.instructions[fragment.result_call as usize].result;
                if result != kNoId {
                    self.out_.emit(Op::LocalGet, &[self.jump_result_.into()])?;
                    self.out_
                        .emit(Op::LocalSet, &[self.locals_[result as usize].into()])?;
                }
            }
            let mut i = fragment.first;
            while i != fragment.past {
                let inst = &self.body_.instructions[i as usize];
                self.current_inst_ = i;
                self.out_.location = inst.location;
                self.instruction(inst)?;
                i = inst.next;
            }
            if fragment.next != kNoId {
                self.out_.emit(Op::I32Const, &[fragment.next.into()])?;
                self.out_.emit(Op::LocalSet, &[self.pc_.into()])?;
                self.out_.emit(Op::Br, &[(self.nesting_ - 1).into()])?;
            }
        }
        self.out_.emit(Op::End, &[])?;
        self.out_.emit(Op::Unreachable, &[])?;
        self.out_.emit(Op::End, &[])?;
        self.out_.emit(Op::Unreachable, &[])?;
        self.out_.emit(Op::End, &[])?;
        self.out_
            .emit(Op::LocalSet, &[self.jump_reference_.into()])?;
        self.out_.emit(Op::LocalTee, &[self.jump_payload_.into()])?;
        self.out_.emit(Op::I32Load, &[2, 0])?;
        self.out_
            .emit(Op::LocalSet, &[self.jump_environment_.into()])?;
        self.out_
            .emit(Op::LocalGet, &[self.jump_environment_.into()])?;
        self.out_.emit(Op::I32Load, &[2, 0])?;
        self.out_.emit(Op::LocalGet, &[self.frame_.into()])?;
        self.out_.emit(Op::I32Eq, &[])?;
        self.out_.emit(Op::If, &[block_type(ValueType::Void)])?;
        self.out_
            .emit(Op::LocalGet, &[self.jump_environment_.into()])?;
        self.out_.emit(Op::I32Load, &[2, 16])?;
        self.out_.emit(Op::GlobalSet, &[0])?;
        self.out_
            .relocate(RelocationKind::GlobalIndex, self.module_.stack_symbol, 0, 0)?;
        self.out_
            .emit(Op::LocalGet, &[self.jump_environment_.into()])?;
        self.out_.emit(Op::I32Load, &[2, 4])?;
        self.out_.emit(Op::LocalSet, &[self.pc_.into()])?;
        self.out_.emit(Op::LocalGet, &[self.jump_payload_.into()])?;
        self.out_.emit(Op::I32Load, &[2, 4])?;
        self.out_.emit(Op::LocalSet, &[self.jump_result_.into()])?;
        self.out_.emit(Op::Br, &[1])?;
        self.out_.emit(Op::End, &[])?;
        self.restore_stack()?;
        self.out_
            .emit(Op::LocalGet, &[self.jump_reference_.into()])?;
        self.out_.emit(Op::ThrowRef, &[])?;
        self.out_.emit(Op::End, &[])?;
        self.out_.emit(Op::Unreachable, &[])?;
        self.nesting_ = 0;
        Ok(())
    }
}
