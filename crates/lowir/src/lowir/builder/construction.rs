//! Translation of dev/src/lowir/builder.cpp.
#![forbid(unsafe_code)]

use super::lowir_builder_h::{BodyBuilder, FunctionBuilder};
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::{BlockKind, SlotKind, TempKind};
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::{Block, FunctionBody, Program, Slot, Temp};
use super::lowir_records_h::SignatureId;
use super::lowir_types_h::{
    BinaryOp, IF_SIGNATURE, MemoryOrder, Opcode, Type, TypeKind, ValueKind,
};
use crate::compat::{BadAlloc, vector};
use std::ops::DerefMut;

#[inline]
fn locate_in(
    body: &mut FunctionBody,
    current: DebugLocation,
    current_index: &mut u32,
    inst: usize,
) -> Result<(), BadAlloc> {
    if body.instructions[inst].location != 0 {
        return Ok(());
    }
    if *current_index == 0 {
        crate::compat::cpp_try!(vector::push(&mut body.locations, current));
        *current_index = body.locations.len() as u32;
    }
    body.instructions[inst].location = *current_index;
    Ok(())
}

#[inline]
fn append_to_body(
    body: &mut FunctionBody,
    insertion: BlockId,
    current: DebugLocation,
    current_index: &mut u32,
    inst: Instruction,
) -> Result<usize, BadAlloc> {
    let index = body.instructions.len();
    let id = index as InstId;
    crate::compat::cpp_try!(vector::push(&mut body.instructions, inst));
    if current.file != 0 {
        crate::compat::cpp_try!(locate_in(body, current, current_index, index));
    }
    let block = &mut body.blocks[insertion as usize];
    if block.last == kNoId {
        block.first = id;
    } else {
        body.instructions[block.last as usize].next = id;
    }
    block.last = id;
    Ok(index)
}

pub fn make_instruction(op: Opcode, r#type: Type) -> Instruction {
    Instruction {
        op,
        sub: 0,
        flags: 0,
        order: MemoryOrder::Relaxed,
        result: kNoId,
        next: kNoId,
        r#type,
        ops: [Value::none(); 3],
        extra_first: 0,
        extra_count: 0,
        immediate: 0,
        location: 0,
    }
}

pub fn integer_literal(value: i64) -> Literal {
    Literal {
        low: value as u64,
        high: if value < 0 { !0u64 } else { 0 },
    }
}

impl<'a> BodyBuilder<'a> {
    pub fn from_body(
        body: &'a mut FunctionBody,
        program: &Program,
        signature: SignatureId,
    ) -> Result<Self, BadAlloc> {
        let mut builder = Self::on_body(body);
        crate::compat::cpp_try!(Self::prepare_body(&mut builder.body_, program, signature));
        Ok(builder)
    }
}

impl<Context, Body: DerefMut<Target = FunctionBody>> FunctionBuilder<'_, Context, Body> {
    pub(super) fn prepare_body(
        body: &mut FunctionBody,
        program: &Program,
        signature: SignatureId,
    ) -> Result<(), BadAlloc> {
        body.pointer_bytes = super::target_model_h::data_layout(program.target).pointer_bytes;
        let signature = &program.signatures[signature as usize];
        if body.temps.is_empty() {
            let parameters = program.parameter_list(signature);
            body.parameter_count = signature.parameter_count;
            for i in 0..signature.parameter_count {
                crate::compat::cpp_try!(vector::push(
                    &mut body.temps,
                    Temp {
                        name: parameters[i as usize].name,
                        r#type: parameters[i as usize].r#type,
                        def: kNoId,
                        kind: TempKind::Plain,
                    },
                ));
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub fn add_slot(
        &mut self,
        name: NameId,
        r#type: Type,
        kind: SlotKind,
        index: u16,
    ) -> Result<SlotId, BadAlloc> {
        self.add_slot_impl(name, r#type, kind, index)
    }

    #[inline(never)]
    pub fn add_block(&mut self, name: NameId, kind: BlockKind) -> Result<BlockId, BadAlloc> {
        self.add_block_impl(name, kind)
    }

    #[inline(never)]
    pub fn add_temp(&mut self, name: NameId) -> Result<TempId, BadAlloc> {
        let body = &mut *self.body_;
        crate::compat::cpp_try!(vector::push(
            &mut body.temps,
            Temp {
                name,
                r#type: Type::scalar(TypeKind::Void),
                def: kNoId,
                kind: TempKind::Plain,
            },
        ));
        Ok((body.temps.len() - 1) as TempId)
    }

    pub fn bind(&mut self, temp: TempId, r#type: Type, inst: InstId) {
        let body = &mut *self.body_;
        body.temps[temp as usize].r#type = r#type;
        body.temps[temp as usize].def = inst;
        body.instructions[inst as usize].result = temp;
    }

    #[inline(never)]
    pub fn literal(
        &mut self,
        kind: ValueKind,
        float_kind: TypeKind,
        bits: Literal,
    ) -> Result<Value, BadAlloc> {
        self.literal_impl(kind, float_kind, bits)
    }

    /// values cannot be the body's operand storage: that is reachable only
    /// through the raw body observer, which new's contract keeps unborrowed
    /// across builder calls.
    #[inline(never)]
    pub fn add_operands(&mut self, values: &[Value]) -> Result<u32, BadAlloc> {
        self.add_operands_impl(values)
    }

    #[inline(never)]
    pub fn append(&mut self, inst: Instruction) -> Result<InstId, BadAlloc> {
        self.append_impl(inst)
    }

    pub(super) fn locate(&mut self, inst: InstId) -> Result<(), BadAlloc> {
        locate_in(
            &mut self.body_,
            self.current_,
            &mut self.current_index_,
            inst as usize,
        )
    }

    #[inline(never)]
    pub fn insert_after(
        &mut self,
        block_id: BlockId,
        after: InstId,
        inst: Instruction,
    ) -> Result<InstId, BadAlloc> {
        self.insert_after_impl(block_id, after, inst)
    }

    #[inline(never)]
    pub fn append_value(
        &mut self,
        inst: Instruction,
        result_type: Type,
        name: NameId,
    ) -> Result<TempId, BadAlloc> {
        self.append_value_impl(inst, result_type, name)
    }

    #[inline(never)]
    pub fn binary(
        &mut self,
        op: BinaryOp,
        r#type: Type,
        lhs: Value,
        rhs: Value,
        name: NameId,
    ) -> Result<TempId, BadAlloc> {
        let mut inst = make_instruction(Opcode::Binary, r#type);
        inst.sub = op.0;
        inst.ops[0] = lhs;
        inst.ops[1] = rhs;
        self.append_value(inst, r#type, name)
    }

    #[inline(never)]
    pub fn load(&mut self, r#type: Type, storage: Value, name: NameId) -> Result<TempId, BadAlloc> {
        let mut inst = make_instruction(Opcode::Load, r#type);
        inst.ops[0] = storage;
        self.append_value(inst, r#type, name)
    }

    #[inline(never)]
    pub fn store(&mut self, r#type: Type, value: Value, storage: Value) -> Result<(), BadAlloc> {
        let mut inst = make_instruction(Opcode::Store, r#type);
        inst.ops[0] = value;
        inst.ops[1] = storage;
        crate::compat::cpp_try!(self.append(inst));
        Ok(())
    }

    #[inline(never)]
    pub fn call(
        &mut self,
        result: Type,
        callee: Value,
        args: &[Value],
        signature: SignatureId,
        name: NameId,
        flags: u16,
    ) -> Result<TempId, BadAlloc> {
        self.call_impl(result, callee, args, signature, name, flags)
    }

    #[inline(never)]
    pub fn jump(&mut self, target: BlockId) -> Result<(), BadAlloc> {
        let mut inst = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
        inst.ops[0] = Value::block(target);
        crate::compat::cpp_try!(self.append(inst));
        Ok(())
    }

    #[inline(never)]
    pub fn branch(
        &mut self,
        condition: Value,
        if_true: BlockId,
        if_false: BlockId,
    ) -> Result<(), BadAlloc> {
        let mut inst = make_instruction(Opcode::Branch, Type::scalar(TypeKind::Void));
        inst.ops[0] = condition;
        inst.ops[1] = Value::block(if_true);
        inst.ops[2] = Value::block(if_false);
        crate::compat::cpp_try!(self.append(inst));
        Ok(())
    }

    #[inline(never)]
    pub fn ret(&mut self, r#type: Type, value: Value) -> Result<(), BadAlloc> {
        let mut inst = make_instruction(Opcode::Return, r#type);
        inst.ops[0] = value;
        crate::compat::cpp_try!(self.append(inst));
        Ok(())
    }

    #[inline(never)]
    pub fn set_location(&mut self, inst: InstId, location: DebugLocation) -> Result<(), BadAlloc> {
        let body = &mut *self.body_;
        crate::compat::cpp_try!(vector::push(&mut body.locations, location));
        body.instructions[inst as usize].location = body.locations.len() as u32;
        Ok(())
    }

    #[inline(never)]
    pub fn finish(&mut self) {
        self.finish_impl()
    }

    // The ordinary builder and the inlined owned-body entry points use the same operations.
    #[inline(always)]
    fn add_slot_impl(
        &mut self,
        name: NameId,
        r#type: Type,
        kind: SlotKind,
        index: u16,
    ) -> Result<SlotId, BadAlloc> {
        let body = &mut *self.body_;
        crate::compat::cpp_try!(vector::push(
            &mut body.slots,
            Slot {
                name,
                kind,
                reserved: 0,
                index,
                r#type,
            },
        ));
        Ok((body.slots.len() - 1) as SlotId)
    }
    #[inline(always)]
    fn add_block_impl(&mut self, name: NameId, kind: BlockKind) -> Result<BlockId, BadAlloc> {
        let body = &mut *self.body_;
        crate::compat::cpp_try!(vector::push(
            &mut body.blocks,
            Block {
                name,
                first: kNoId,
                last: kNoId,
                kind,
            },
        ));
        Ok((body.blocks.len() - 1) as BlockId)
    }
    #[inline(always)]
    fn literal_impl(
        &mut self,
        kind: ValueKind,
        float_kind: TypeKind,
        bits: Literal,
    ) -> Result<Value, BadAlloc> {
        let body = &mut *self.body_;
        crate::compat::cpp_try!(vector::push(&mut body.literals, bits));
        let mut value = Value::make(kind, (body.literals.len() - 1) as u32);
        value.float_kind = float_kind;
        Ok(value)
    }
    #[inline(always)]
    fn add_operands_impl(&mut self, values: &[Value]) -> Result<u32, BadAlloc> {
        let body = &mut *self.body_;
        let first = body.operands.len() as u32;
        crate::compat::cpp_try!(vector::insert_copy(&mut body.operands, values));
        Ok(first)
    }
    #[inline(always)]
    fn append_impl(&mut self, inst: Instruction) -> Result<InstId, BadAlloc> {
        let body = &mut *self.body_;
        let index = crate::compat::cpp_try!(append_to_body(
            body,
            self.insertion_,
            self.current_,
            &mut self.current_index_,
            inst,
        ));
        Ok(index as InstId)
    }
    #[inline(always)]
    fn insert_after_impl(
        &mut self,
        block_id: BlockId,
        after: InstId,
        inst: Instruction,
    ) -> Result<InstId, BadAlloc> {
        let body = &mut *self.body_;
        let index = body.instructions.len();
        let id = index as InstId;
        crate::compat::cpp_try!(vector::push(&mut body.instructions, inst));
        if self.current_.file != 0 {
            crate::compat::cpp_try!(locate_in(
                body,
                self.current_,
                &mut self.current_index_,
                index,
            ));
        }
        let block = &mut body.blocks[block_id as usize];
        if after == kNoId {
            body.instructions[index].next = block.first;
            block.first = id;
            if block.last == kNoId {
                block.last = id;
            }
            return Ok(id);
        }
        body.instructions[index].next = body.instructions[after as usize].next;
        body.instructions[after as usize].next = id;
        if block.last == after {
            block.last = id;
        }
        Ok(id)
    }
    #[inline(always)]
    fn append_value_impl(
        &mut self,
        inst: Instruction,
        result_type: Type,
        name: NameId,
    ) -> Result<TempId, BadAlloc> {
        let body = &mut *self.body_;
        let index = crate::compat::cpp_try!(append_to_body(
            body,
            self.insertion_,
            self.current_,
            &mut self.current_index_,
            inst,
        ));
        let id = index as InstId;
        crate::compat::cpp_try!(vector::push(
            &mut body.temps,
            Temp {
                name,
                r#type: result_type,
                def: id,
                kind: TempKind::Plain,
            },
        ));
        let temp = (body.temps.len() - 1) as TempId;
        body.instructions[index].result = temp;
        Ok(temp)
    }
    #[inline(always)]
    fn call_impl(
        &mut self,
        result: Type,
        callee: Value,
        args: &[Value],
        signature: SignatureId,
        name: NameId,
        flags: u16,
    ) -> Result<TempId, BadAlloc> {
        let body = &mut *self.body_;
        let mut inst = make_instruction(Opcode::Call, result);
        inst.flags |= flags as u8;
        inst.ops[0] = callee;
        let first = body.operands.len() as u32;
        crate::compat::cpp_try!(vector::insert_copy(&mut body.operands, args));
        inst.extra_first = first;
        inst.extra_count = args.len() as u32;
        if signature != kNoId {
            inst.flags |= IF_SIGNATURE.0;
            inst.immediate = signature as i64;
        }
        let index = crate::compat::cpp_try!(append_to_body(
            body,
            self.insertion_,
            self.current_,
            &mut self.current_index_,
            inst,
        ));
        if result.is_void() {
            return Ok(kNoId);
        }
        let id = index as InstId;
        crate::compat::cpp_try!(vector::push(
            &mut body.temps,
            Temp {
                name,
                r#type: result,
                def: id,
                kind: TempKind::Plain,
            },
        ));
        let temp = (body.temps.len() - 1) as TempId;
        body.instructions[index].result = temp;
        Ok(temp)
    }
    #[inline(always)]
    fn finish_impl(&mut self) {
        let body = &mut *self.body_;
        vector::shrink_to_fit(&mut body.locations);
        vector::shrink_to_fit(&mut body.temps);
        vector::shrink_to_fit(&mut body.slots);
        vector::shrink_to_fit(&mut body.blocks);
        vector::shrink_to_fit(&mut body.layout);
        vector::shrink_to_fit(&mut body.instructions);
        vector::shrink_to_fit(&mut body.operands);
        vector::shrink_to_fit(&mut body.literals);
    }
}

impl super::lowir_builder_h::OwnedBodyBuilder {
    #[inline(always)]
    pub fn add_slot_direct(
        &mut self,
        name: NameId,
        r#type: Type,
        kind: SlotKind,
        index: u16,
    ) -> Result<SlotId, BadAlloc> {
        self.add_slot_impl(name, r#type, kind, index)
    }

    #[inline(always)]
    pub fn add_block_direct(&mut self, name: NameId, kind: BlockKind) -> Result<BlockId, BadAlloc> {
        self.add_block_impl(name, kind)
    }

    #[inline(always)]
    pub fn literal_direct(
        &mut self,
        kind: ValueKind,
        float_kind: TypeKind,
        bits: Literal,
    ) -> Result<Value, BadAlloc> {
        self.literal_impl(kind, float_kind, bits)
    }

    #[inline(always)]
    pub fn add_operands_direct(&mut self, values: &[Value]) -> Result<u32, BadAlloc> {
        self.add_operands_impl(values)
    }

    #[inline(always)]
    pub fn append_direct(&mut self, inst: Instruction) -> Result<InstId, BadAlloc> {
        self.append_impl(inst)
    }

    #[inline(always)]
    pub fn insert_after_direct(
        &mut self,
        block_id: BlockId,
        after: InstId,
        inst: Instruction,
    ) -> Result<InstId, BadAlloc> {
        self.insert_after_impl(block_id, after, inst)
    }

    #[inline(always)]
    pub fn append_value_direct(
        &mut self,
        inst: Instruction,
        result_type: Type,
        name: NameId,
    ) -> Result<TempId, BadAlloc> {
        self.append_value_impl(inst, result_type, name)
    }

    #[inline(always)]
    pub fn call_direct(
        &mut self,
        result: Type,
        callee: Value,
        args: &[Value],
        signature: SignatureId,
        name: NameId,
        flags: u16,
    ) -> Result<TempId, BadAlloc> {
        self.call_impl(result, callee, args, signature, name, flags)
    }

    #[inline(always)]
    pub fn finish_direct(&mut self) {
        self.finish_impl()
    }
}
