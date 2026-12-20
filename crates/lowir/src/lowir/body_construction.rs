use super::lowir_builder_h::FunctionBuilder;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::{BlockKind, SlotKind, TempKind};
use super::lowir_program_h::{Block, Temp};
use super::lowir_types_h::*;
use crate::compat::{BadAlloc, vector};

// A value supplied here is C++ value-initialization for the pool's record type.
fn grow<T: Copy>(values: &mut Vec<T>, minimum: u32, zero: T) -> Result<(), BadAlloc> {
    if values.len() < minimum as usize {
        let count = (minimum as u64).max((u32::MAX as u64).min(values.len() as u64 * 2));
        vector::resize(values, count as usize, zero)?;
    }
    Ok(())
}

fn valid_type(t: Type) -> bool {
    if t.kind_bits() as u32 >= kTypeKindCount {
        return false;
    }
    if t.is_object() {
        return t.bytes() != 0 && t.align_log2() <= 31;
    }
    if t.is_pointer() {
        return t.align_log2() == 0 && (t.bytes() == 0 || t.bytes() == 4 || t.bytes() == 8);
    }
    t.align_log2() == 0 && t.bytes() == 0
}

fn reserved_halfword(v: &Value) -> u16 {
    // The C projection's explicit bytes replace C++'s memcpy of padding.
    v.reserved
}

fn valid_value(v: &Value) -> bool {
    (v.kind.0 as u32) < kValueKindCount
        && reserved_halfword(v) == 0
        && if v.kind == ValueKind::Float {
            v.float_kind >= TypeKind::F32 && v.float_kind <= TypeKind::F80
        } else {
            v.float_kind == TypeKind::Void
        }
}

/// Final instruction storage supplied by a Rust frontend. Each instruction's
/// location initially holds its block index, as for the reserve/commit API.
#[derive(Default)]
pub struct BodyParts {
    pub instructions: Vec<Instruction>,
    pub operands: Vec<Value>,
    pub literals: Vec<Literal>,
    pub slots: Vec<Slot>,
    pub layout: Vec<u32>,
    pub facts: Vec<super::lowir_program_h::ArgumentFacts>,
    pub temps: u32,
}

impl FunctionBuilder<'_> {
    /// Transfer the vectors into a fresh body without reserving, zeroing or
    /// copying a second set of instruction and operand buffers.
    pub fn commit_owned(&mut self, parts: BodyParts) -> Result<bool, BadAlloc> {
        let body = self.body_mut();
        if body.construction_state != 0 || !body.blocks.is_empty() || !body.instructions.is_empty()
        {
            return Ok(self.construction_fail(c"body already constructed"));
        }
        let lengths = [
            parts.instructions.len(),
            parts.operands.len(),
            parts.literals.len(),
            parts.slots.len(),
            parts.layout.len(),
        ];
        if lengths.iter().any(|&n| n > u32::MAX as usize) {
            return Ok(self.construction_fail(c"body exceeds LowIR index range"));
        }
        let counts = BodyCounts {
            instructions: parts.instructions.len() as u32,
            operands: parts.operands.len() as u32,
            literals: parts.literals.len() as u32,
            slots: parts.slots.len() as u32,
            blocks: parts.layout.len() as u32,
        };
        vector::resize(
            &mut body.blocks,
            parts.layout.len(),
            Block {
                name: 0,
                first: kNoId,
                last: kNoId,
                kind: BlockKind::Plain,
            },
        )?;
        body.instructions = parts.instructions;
        body.operands = parts.operands;
        body.literals = parts.literals;
        body.slots = parts.slots;
        body.layout = parts.layout;
        body.argument_facts = parts.facts;
        body.construction_state = 1;
        self.commit(&counts, parts.temps)
    }

    fn construction_fail(&mut self, message: &'static std::ffi::CStr) -> bool {
        self.construction_error_ = message;
        false
    }

    pub fn reserve(
        &mut self,
        minimum: &BodyCounts,
        buffers: &mut BodyBuffers,
    ) -> Result<bool, BadAlloc> {
        if !self.construction_error_.to_bytes().is_empty() {
            return Ok(false);
        }
        let body = self.body_mut();
        if body.construction_state == 2 {
            return Ok(self.construction_fail(c"body already committed"));
        }
        if body.construction_state == 0
            && (!body.instructions.is_empty() || !body.blocks.is_empty())
        {
            return Ok(self.construction_fail(c"body already constructed"));
        }
        body.construction_state = 1;
        // C++ vector::resize value-initializes these trivial aggregate records.
        grow(
            &mut body.instructions,
            minimum.instructions,
            Instruction {
                op: Opcode(0),
                sub: 0,
                flags: 0,
                order: MemoryOrder(0),
                result: 0,
                next: 0,
                location: 0,
                r#type: Type(0),
                ops: [Value::none(); 3],
                extra_first: 0,
                extra_count: 0,
                immediate: 0,
            },
        )?;
        grow(&mut body.operands, minimum.operands, Value::none())?;
        grow(
            &mut body.literals,
            minimum.literals,
            Literal { low: 0, high: 0 },
        )?;
        grow(
            &mut body.slots,
            minimum.slots,
            Slot {
                name: 0,
                kind: SlotKind::Plain,
                reserved: 0,
                index: 0,
                r#type: Type(0),
            },
        )?;
        grow(
            &mut body.blocks,
            minimum.blocks,
            Block {
                name: 0,
                first: 0,
                last: 0,
                kind: BlockKind::Plain,
            },
        )?;
        grow(&mut body.layout, body.blocks.len() as u32, 0)?;
        buffers.instructions = if body.instructions.capacity() == 0 {
            std::ptr::null_mut()
        } else {
            body.instructions.as_mut_ptr()
        };
        buffers.operands = if body.operands.capacity() == 0 {
            std::ptr::null_mut()
        } else {
            body.operands.as_mut_ptr()
        };
        buffers.literals = if body.literals.capacity() == 0 {
            std::ptr::null_mut()
        } else {
            body.literals.as_mut_ptr()
        };
        buffers.slots = if body.slots.capacity() == 0 {
            std::ptr::null_mut()
        } else {
            body.slots.as_mut_ptr()
        };
        buffers.layout = if body.layout.capacity() == 0 {
            std::ptr::null_mut()
        } else {
            body.layout.as_mut_ptr()
        };
        buffers.capacity = BodyCounts {
            instructions: body.instructions.len() as u32,
            operands: body.operands.len() as u32,
            literals: body.literals.len() as u32,
            slots: body.slots.len() as u32,
            blocks: body.blocks.len() as u32,
        };
        Ok(true)
    }

    pub fn commit(&mut self, counts: &BodyCounts, temp_count: u32) -> Result<bool, BadAlloc> {
        if !self.construction_error_.to_bytes().is_empty() {
            return Ok(false);
        }
        let body = self.body_mut();
        if body.construction_state != 1 {
            return Ok(self.construction_fail(c"no open body"));
        }
        body.construction_state = 2;
        if counts.instructions as usize > body.instructions.len()
            || counts.operands as usize > body.operands.len()
            || counts.literals as usize > body.literals.len()
            || counts.slots as usize > body.slots.len()
            || counts.blocks as usize > body.blocks.len()
        {
            return Ok(self.construction_fail(c"direct body exceeds reserved storage"));
        }
        body.instructions.truncate(counts.instructions as usize);
        body.operands.truncate(counts.operands as usize);
        body.literals.truncate(counts.literals as usize);
        body.slots.truncate(counts.slots as usize);
        body.blocks.truncate(counts.blocks as usize);
        body.layout.truncate(counts.blocks as usize);
        if temp_count < body.parameter_count {
            return Ok(self.construction_fail(c"direct body omits parameters"));
        }
        vector::resize(
            &mut body.temps,
            temp_count as usize,
            Temp {
                name: 0,
                r#type: Type::scalar(TypeKind::Void),
                def: kNoId,
                kind: TempKind::Plain,
            },
        )?;
        for slot in &body.slots {
            if !valid_type(slot.r#type)
                || slot.r#type.is_void()
                || slot.name != 0
                || slot.kind != SlotKind::Plain
                || slot.reserved != 0
                || slot.index != 0
            {
                return Ok(self.construction_fail(c"invalid direct slot"));
            }
        }
        body.blocks.fill(Block {
            name: 0,
            first: kNoId,
            last: kNoId,
            kind: BlockKind::Plain,
        });
        for operand in &body.operands {
            if !valid_value(operand) {
                return Ok(self.construction_fail(c"invalid direct operand"));
            }
        }
        for id in 0..body.instructions.len() {
            let body = self.body_mut();
            let inst = &mut body.instructions[id];
            if inst.op.0 as u32 >= kOpcodeCount
                || !valid_type(inst.r#type)
                || inst.location >= counts.blocks
                || (is_conversion(inst.op) && !valid_type(convert_source_type(inst)))
            {
                return Ok(self.construction_fail(c"invalid direct instruction"));
            }
            let block_id = inst.location as usize;
            inst.location = 0;
            inst.next = kNoId;
            let last = body.blocks[block_id].last;
            if last == kNoId {
                body.blocks[block_id].first = id as u32;
            } else {
                body.instructions[last as usize].next = id as u32;
            }
            body.blocks[block_id].last = id as u32;
            // Copying avoids a Rust element reference across the link write and
            // bind below; the original holds that reference without growing.
            let inst = body.instructions[id];
            for operand in &inst.ops {
                if !valid_value(operand) {
                    return Ok(self.construction_fail(c"invalid direct operand"));
                }
            }
            if !defines_value(inst.op) || (inst.op == Opcode::Call && inst.r#type.is_void()) {
                continue;
            }
            if inst.result < body.parameter_count
                || inst.result >= temp_count
                || body.temps[inst.result as usize].def != kNoId
            {
                return Ok(self.construction_fail(c"invalid direct result"));
            }
            let pointer_type = self.program_ref().pointer_type();
            self.bind(
                inst.result,
                instruction_result_type(&inst, pointer_type),
                id as u32,
            );
        }
        Ok(true)
    }
}

// Rust trait dispatch stands for the C++ virtual interface; bodies retain their
// original mapped owner and these forwarding methods introduce no state.
impl super::lowir_interface_h::BodyConstruction for FunctionBuilder<'_> {
    fn reserve(
        &mut self,
        minimum: &BodyCounts,
        buffers: &mut BodyBuffers,
    ) -> Result<bool, BadAlloc> {
        FunctionBuilder::reserve(self, minimum, buffers)
    }
    fn commit(&mut self, counts: &BodyCounts, temp_count: u32) -> Result<bool, BadAlloc> {
        FunctionBuilder::commit(self, counts, temp_count)
    }
    fn construction_error(&self) -> &'static std::ffi::CStr {
        FunctionBuilder::construction_error(self)
    }
}
