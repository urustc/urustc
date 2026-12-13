//! Translation of dev/src/wasm/object_places.cpp.
use super::{
    loops_cpp::locate,
    lowir_instruction_h::{BlockId, Instruction, Value, kNoId},
    lowir_program_h::{FunctionBody, Program, Signature},
    lowir_types_h::{Opcode, ValueKind, storage_bytes},
    machine_frame_lifetimes_h::{call_result_copy_slot, parameter_copy_slot, returned_object_slot},
    wasm_abi_h::{Boundary, Passing},
    wasm_object_places_h::ObjectPlaces,
};
use crate::compat::{BadAlloc, vector};

// C layout in declaration order: the C++ 36-byte element.
#[derive(Clone, Copy)]
#[repr(C)]
struct SlotUse {
    escaped: bool,
    read: bool,
    first: u32,
    writes: u32,
    write_block: BlockId,
    spread: bool,
    last_write: u32,
    calls: u32,
    call_block: BlockId,
    call: u32,
}

impl Default for SlotUse {
    fn default() -> Self {
        Self {
            escaped: false,
            read: false,
            first: kNoId,
            writes: 0,
            write_block: kNoId,
            spread: false,
            last_write: 0,
            calls: 0,
            call_block: kNoId,
            call: 0,
        }
    }
}

struct Planner<'a> {
    program_: &'a Program,
    body_: &'a FunctionBody,
    signature_: &'a Signature,
    boundary_: &'a Boundary,
    eh_sites_: Option<&'a [u32]>,
    uses_: Vec<SlotUse>,
    reads_: Vec<u32>,
    positions_: Vec<u32>,
}

impl<'a> Planner<'a> {
    fn new(
        program: &'a Program,
        body: &'a FunctionBody,
        signature: &'a Signature,
        boundary: &'a Boundary,
        eh_sites: Option<&'a [u32]>,
    ) -> Self {
        Self {
            program_: program,
            body_: body,
            signature_: signature,
            boundary_: boundary,
            eh_sites_: eh_sites,
            uses_: Vec::new(),
            reads_: Vec::new(),
            positions_: Vec::new(),
        }
    }

    fn touch(
        &mut self,
        inst: &Instruction,
        value: Value,
        operand: u32,
        block: BlockId,
        position: u32,
    ) {
        if value.is(ValueKind::Temp) {
            self.reads_[value.index as usize] = self.reads_[value.index as usize].wrapping_add(1);
        } else if !value.is(ValueKind::Slot) {
            return;
        }
        let address = locate(self.body_, value);
        if !address.root.is(ValueKind::Slot)
            || !self.body_.slots[address.root.index as usize]
                .r#type
                .is_object()
        {
            return;
        }
        let usage = &mut self.uses_[address.root.index as usize];
        if (inst.op == Opcode::Addr || inst.op == Opcode::Index) && operand == 0 {
            return;
        }
        if inst.op == Opcode::Copy
            && operand == 0
            && inst.r#type.is_pointer()
            && value.is(ValueKind::Temp)
        {
            return;
        }
        if usage.first == kNoId {
            usage.first = position;
        }
        let write = (inst.op == Opcode::Store && operand == 1)
            || (inst.op == Opcode::CopyObject && operand == 1)
            || (inst.op == Opcode::ZeroInit && operand == 0);
        if write {
            usage.spread =
                usage.spread || (usage.write_block != kNoId && usage.write_block != block);
            usage.write_block = block;
            usage.last_write = position;
            usage.writes = usage.writes.wrapping_add(1);
        } else if inst.op == Opcode::Load
            || (inst.op == Opcode::CopyObject && operand == 0)
            || (value.is(ValueKind::Slot) && (inst.op == Opcode::Copy || inst.op == Opcode::Store))
            || inst.op == Opcode::Return && value.is(ValueKind::Slot)
        {
            usage.read = true;
        } else if inst.op == Opcode::Call && operand >= 3 {
            let signature = self.program_.call_signature(inst);
            let argument = operand - 3;
            if let Some(signature) = signature
                && argument < signature.parameter_count
                && address.known
                && address.offset == 0
                && self.program_.parameters
                    [signature.first_parameter.wrapping_add(argument) as usize]
                    .r#type
                    == self.body_.slots[address.root.index as usize].r#type
            {
                usage.calls = usage.calls.wrapping_add(1);
                usage.call_block = block;
                usage.call = position;
            } else {
                usage.escaped = true;
            }
        } else {
            usage.escaped = true;
        }
    }

    fn parameters(&self, places: &mut ObjectPlaces) {
        if self.body_.layout.is_empty() {
            return;
        }
        let mut i = self.body_.blocks[self.body_.layout[0] as usize].first;
        while i != kNoId {
            let id = i;
            let inst = &self.body_.instructions[i as usize];
            i = inst.next;
            let slot = parameter_copy_slot(self.body_, inst, &self.reads_);
            if slot == kNoId {
                continue;
            }
            let parameter = inst.ops[0].index;
            if self.boundary_.parameters[parameter as usize].passing == Passing::Indirect
                && places.parameter_of[slot as usize] == kNoId
                && self.uses_[slot as usize].first == self.positions_[id as usize]
            {
                places.parameter_of[slot as usize] = parameter;
            }
        }
    }

    fn result(&self, places: &mut ObjectPlaces) -> Result<(), BadAlloc> {
        if self.boundary_.result.passing != Passing::Indirect || !self.signature_.result.is_object()
        {
            return Ok(());
        }
        places.result =
            returned_object_slot(self.body_, self.signature_.result, &places.parameter_of)?;
        Ok(())
    }

    fn call_results(&self, places: &mut ObjectPlaces) {
        for &block in &self.body_.layout {
            let mut i = self.body_.blocks[block as usize].first;
            while i != kNoId {
                let id = i;
                let call = &self.body_.instructions[i as usize];
                i = call.next;
                if self.eh_sites_.is_some_and(|sites| sites[id as usize] != 0) {
                    continue;
                }
                let slot = call_result_copy_slot(self.body_, call, &self.reads_);
                if slot == kNoId || self.uses_[slot as usize].escaped {
                    continue;
                }
                places.slot_of[call.result as usize] = slot;
                places.target[slot as usize] = 1;
            }
        }
    }

    fn run(&mut self) -> Result<ObjectPlaces, BadAlloc> {
        let mut places = ObjectPlaces::default();
        vector::assign(&mut places.parameter_of, self.body_.slots.len(), kNoId)?;
        vector::assign(&mut places.argument, self.body_.slots.len(), 0)?;
        vector::assign(&mut places.target, self.body_.slots.len(), 0)?;
        vector::assign(&mut places.slot_of, self.body_.temps.len(), kNoId)?;
        vector::assign(&mut self.uses_, self.body_.slots.len(), SlotUse::default())?;
        vector::assign(&mut self.reads_, self.body_.temps.len(), 0)?;
        vector::assign(&mut self.positions_, self.body_.instructions.len(), 0)?;
        let mut position = 0u32;
        for &block in &self.body_.layout {
            let mut i = self.body_.blocks[block as usize].first;
            while i != kNoId {
                let inst = &self.body_.instructions[i as usize];
                self.positions_[i as usize] = position;
                for k in 0..3 {
                    self.touch(inst, inst.ops[k as usize], k, block, position);
                }
                for k in 0..inst.extra_count {
                    self.touch(
                        inst,
                        self.body_.operands[inst.extra_first.wrapping_add(k) as usize],
                        k.wrapping_add(3),
                        block,
                        position,
                    );
                }
                i = inst.next;
                position = position.wrapping_add(1);
            }
        }
        for s in 0..self.uses_.len() {
            let usage = &self.uses_[s];
            places.argument[s] = u8::from(
                !usage.escaped
                    && !usage.read
                    && usage.calls == 1
                    && usage.writes != 0
                    && !usage.spread
                    && usage.write_block == usage.call_block
                    && usage.last_write < usage.call,
            );
        }
        self.parameters(&mut places);
        self.result(&mut places)?;
        self.call_results(&mut places);
        Ok(places)
    }
}

pub fn plan_object_places(
    program: &Program,
    body: &FunctionBody,
    signature: &Signature,
    boundary: &Boundary,
    eh_sites: Option<&[u32]>,
) -> Result<ObjectPlaces, BadAlloc> {
    Planner::new(program, body, signature, boundary, eh_sites).run()
}
