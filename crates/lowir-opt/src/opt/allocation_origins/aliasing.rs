//! Translation of dev/src/opt/allocation_origins.cpp.
use super::allocation_origins_h::AllocationOrigins;
use super::function_ir_h::{for_each_operand_const, fresh_result_call, releasing_call};
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use crate::compat::{BadAlloc, vector};

fn pointer_step(inst: &Instruction) -> bool {
    inst.op == Opcode::Index || (inst.op == Opcode::Copy && inst.r#type.is_pointer())
}

impl AllocationOrigins {
    pub fn new(program: &Program, body: &FunctionBody) -> Result<Self, BadAlloc> {
        {
            // Construction locals are declared in member order, so failures unwind
            // captured before roots; successful objects use the same reverse Drop.
            let mut roots = Vec::new();
            let mut captured = Vec::new();
            let mut any = false;
            for &b in &body.layout {
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let inst = body.instructions[i as usize];
                    if fresh_result_call(program, &inst) {
                        if !any {
                            vector::assign(&mut roots, body.temps.len(), kNoId)?;
                        }
                        any = true;
                        roots[inst.result as usize] = inst.result;
                    }
                    i = body.instructions[i as usize].next;
                }
            }
            if !any {
                return Ok(Self { roots, captured });
            }
            let unknown = kNoId - 1;
            for r in &mut roots {
                if *r == kNoId {
                    *r = unknown;
                }
            }
            let mut path = Vec::new();
            for t in 0..body.temps.len() as u32 {
                let mut value = Value::temp(t);
                path.clear();
                let mut found = kNoId;
                while value.is(ValueKind::Temp)
                    && body.temps[value.index as usize].r#type.is_pointer()
                {
                    if roots[value.index as usize] != unknown {
                        found = roots[value.index as usize];
                        break;
                    }
                    vector::push(&mut path, value.index)?;
                    let def = body.temps[value.index as usize].def;
                    if def == kNoId || !pointer_step(&body.instructions[def as usize]) {
                        break;
                    }
                    value = body.instructions[def as usize].ops[0];
                }
                for &p in &path {
                    roots[p as usize] = found;
                }
                if roots[t as usize] == unknown {
                    roots[t as usize] = kNoId;
                }
            }
            vector::assign(&mut captured, roots.len(), 0)?;
            let mut result = Self { roots, captured };
            for &b in &body.layout {
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let inst = body.instructions[i as usize];
                    if inst.op == Opcode::FrameAddress {
                        result.captured.fill(1);
                        return Ok(result);
                    }
                    let release = releasing_call(program, &inst);
                    let mut operand = 0u32;
                    for_each_operand_const(body, &inst, |value| {
                        let at = operand;
                        operand = operand.wrapping_add(1);
                        let r = result.root(*value);
                        if r == kNoId {
                            return Ok::<_, BadAlloc>(());
                        }
                        let local = (pointer_step(&inst) && at == 0)
                            || (inst.op == Opcode::Load && at == 0)
                            || (inst.op == Opcode::Store && at == 1)
                            || inst.op == Opcode::CopyObject
                            || (inst.op == Opcode::ZeroInit && at == 0)
                            || inst.op == Opcode::Compare
                            || (release && at == 3);
                        if !local {
                            result.captured[r as usize] = 1;
                        }
                        Ok(())
                    })?;
                    i = body.instructions[i as usize].next;
                }
            }
            Ok(result)
        }
    }

    fn root(&self, value: Value) -> TempId {
        if value.is(ValueKind::Temp) && (value.index as usize) < self.roots.len() {
            self.roots[value.index as usize]
        } else {
            kNoId
        }
    }

    pub fn apart(&self, a: Value, b: Value) -> bool {
        if (a.is(ValueKind::Temp) && a.index as usize >= self.roots.len())
            || (b.is(ValueKind::Temp) && b.index as usize >= self.roots.len())
        {
            return false;
        }
        let x = self.root(a);
        let y = self.root(b);
        x != y
            && ((x != kNoId && self.captured[x as usize] == 0)
                || (y != kNoId && self.captured[y as usize] == 0))
    }
}
