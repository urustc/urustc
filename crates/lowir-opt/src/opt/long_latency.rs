//! Translation of dev/src/opt/long_latency.cpp.
use super::function_ir_h::{for_each_operand_const, is_pure};
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use super::target_model_h;
use crate::compat::{BadAlloc, vector};

const kInFlight: u32 = 4;
const kSlice: usize = 24;

fn long_latency(inst: &Instruction) -> bool {
    match inst.op {
        Opcode::Unary => inst.r#type.is_float() && inst.sub == UnaryOp::Sqrt.0,
        Opcode::Binary => inst.r#type.is_float() && inst.sub == BinaryOp::Div.0,
        Opcode::Vector => matches!(
            VectorOp(inst.sub),
            VectorOp::Sqrtpd | VectorOp::Sqrtps | VectorOp::Divpd | VectorOp::Divps
        ),
        _ => false,
    }
}

fn movable(inst: &Instruction) -> bool {
    if !is_pure(inst) || inst.op == Opcode::Phi {
        return false;
    }
    if inst.op != Opcode::Binary || inst.r#type.is_float() {
        return true;
    }
    let op = BinaryOp(inst.sub);
    op != BinaryOp::Div && op != BinaryOp::Mod && op != BinaryOp::UDiv && op != BinaryOp::UMod
}

struct LongLatency<'a> {
    body: &'a mut FunctionBody,
    arm: bool,
    block: Vec<u32>,
    emitted: Vec<u32>,
    unread: Vec<u32>,
    barrier: Vec<u32>,
    position: Vec<u32>,
    remaining: Vec<u32>,
    seq: Vec<InstId>,
    out: Vec<InstId>,
    longs: Vec<InstId>,
    stack: Vec<InstId>,
    slice: Vec<InstId>,
    epoch: u32,
    in_flight: u32,
}
impl<'a> LongLatency<'a> {
    fn new(context: &'a mut FunctionContext<'_>) -> Self {
        let arm = target_model_h::is_aarch64(context.program().target);
        Self {
            body: &mut *context.body,
            arm,
            block: Vec::new(),
            emitted: Vec::new(),
            unread: Vec::new(),
            barrier: Vec::new(),
            position: Vec::new(),
            remaining: Vec::new(),
            seq: Vec::new(),
            out: Vec::new(),
            longs: Vec::new(),
            stack: Vec::new(),
            slice: Vec::new(),
            epoch: 0,
            in_flight: 0,
        }
    }
    // The source's const members; they take the members they read, so that
    // operand callbacks can read them beside the borrowed body.
    fn here(block: &[u32], epoch: u32, i: InstId) -> bool {
        block[i as usize] == epoch
    }
    fn emitted(emitted: &[u32], epoch: u32, i: InstId) -> bool {
        emitted[i as usize] == epoch
    }
    fn emit(&mut self, i: InstId) -> Result<(), BadAlloc> {
        let body = &*self.body;
        let inst = &body.instructions[i as usize];
        crate::compat::cpp_try!(for_each_operand_const(body, inst, |v| {
            if v.kind != ValueKind::Temp {
                return Ok(());
            }
            let def = body.temps[v.index as usize].def;
            if def != kNoId && self.unread[def as usize] == self.epoch {
                self.unread[def as usize] = 0;
                self.in_flight = self.in_flight.wrapping_sub(1);
            }
            Ok::<_, BadAlloc>(())
        }));
        self.emitted[i as usize] = self.epoch;
        crate::compat::cpp_try!(vector::push(&mut self.out, i));
        if long_latency(inst) {
            self.unread[i as usize] = self.epoch;
            self.in_flight = self.in_flight.wrapping_add(1);
        }
        Ok(())
    }
    fn pull(&mut self, root: InstId) -> Result<bool, BadAlloc> {
        self.slice.clear();
        crate::compat::cpp_try!(vector::assign(&mut self.stack, 1, root));
        while !self.stack.is_empty() {
            let i = *self.stack.last().unwrap();
            if Self::emitted(&self.emitted, self.epoch, i) || self.slice.contains(&i) {
                self.stack.pop();
                continue;
            }
            let (mut ready, mut fits) = (true, true);
            let body = &*self.body;
            crate::compat::cpp_try!(for_each_operand_const(
                body,
                &body.instructions[i as usize],
                |v| {
                    if v.kind != ValueKind::Temp {
                        return Ok(());
                    }
                    let def = body.temps[v.index as usize].def;
                    if def == kNoId
                        || !Self::here(&self.block, self.epoch, def)
                        || Self::emitted(&self.emitted, self.epoch, def)
                        || self.slice.contains(&def)
                    {
                        return Ok(());
                    }
                    if !movable(&body.instructions[def as usize]) || self.stack.len() > 2 * kSlice {
                        fits = false;
                    } else {
                        crate::compat::cpp_try!(vector::push(&mut self.stack, def));
                        ready = false;
                    }
                    Ok::<_, BadAlloc>(())
                },
            ));
            if !fits {
                return Ok(false);
            }
            if ready {
                crate::compat::cpp_try!(vector::push(&mut self.slice, i));
                self.stack.pop();
                if self.slice.len() > kSlice {
                    return Ok(false);
                }
            }
        }
        for k in 0..self.slice.len() {
            crate::compat::cpp_try!(self.emit(self.slice[k]));
        }
        Ok(true)
    }
    fn order(&mut self, b: BlockId) -> Result<bool, BadAlloc> {
        self.epoch = self.epoch.wrapping_add(1);
        self.seq.clear();
        self.longs.clear();
        let mut i = self.body.blocks[b as usize].first;
        while i != kNoId {
            self.block[i as usize] = self.epoch;
            self.position[i as usize] = self.seq.len() as u32;
            crate::compat::cpp_try!(vector::push(&mut self.seq, i));
            if long_latency(&self.body.instructions[i as usize]) {
                crate::compat::cpp_try!(vector::push(&mut self.longs, i));
            }
            i = self.body.instructions[i as usize].next;
        }
        if self.longs.len() < 2 || (self.arm && crate::compat::cpp_try!(self.high_simd_pressure()))
        {
            return Ok(false);
        }
        crate::compat::cpp_try!(vector::resize(&mut self.barrier, self.seq.len() + 1, 0,));
        self.barrier[self.seq.len()] = self.seq.len() as u32;
        for k in (0..self.seq.len()).rev() {
            self.barrier[k] = if self.body.instructions[self.seq[k] as usize].op == Opcode::Call {
                k as u32
            } else {
                self.barrier[k + 1]
            };
        }
        self.out.clear();
        self.in_flight = 0;
        let mut next = 0;
        for k in 0..self.seq.len() {
            let i = self.seq[k];
            if Self::emitted(&self.emitted, self.epoch, i) {
                continue;
            }
            let mut waits = false;
            let body = &*self.body;
            crate::compat::cpp_try!(for_each_operand_const(
                body,
                &body.instructions[i as usize],
                |v| {
                    waits = waits
                        || (v.kind == ValueKind::Temp
                            && body.temps[v.index as usize].def != kNoId
                            && self.unread[body.temps[v.index as usize].def as usize]
                                == self.epoch);
                    Ok::<_, BadAlloc>(())
                },
            ));
            while waits && self.in_flight < kInFlight && next < self.longs.len() {
                let l = self.longs[next];
                if !Self::emitted(&self.emitted, self.epoch, l)
                    && (self.position[l as usize] >= self.barrier[k]
                        || !crate::compat::cpp_try!(self.pull(l)))
                {
                    break;
                }
                next += 1;
            }
            if !Self::emitted(&self.emitted, self.epoch, i) {
                crate::compat::cpp_try!(self.emit(i));
            }
            while next < self.longs.len()
                && Self::emitted(&self.emitted, self.epoch, self.longs[next])
            {
                next += 1;
            }
        }
        let mut moved = false;
        let mut k = 0;
        while k < self.seq.len() && !moved {
            moved = self.out[k] != self.seq[k];
            k += 1;
        }
        if !moved {
            return Ok(false);
        }
        self.body.blocks[b as usize].first = self.out[0];
        for k in 0..self.out.len() - 1 {
            self.body.instructions[self.out[k] as usize].next = self.out[k + 1];
        }
        self.body.instructions[*self.out.last().unwrap() as usize].next = kNoId;
        self.body.blocks[b as usize].last = *self.out.last().unwrap();
        Ok(true)
    }
    fn high_simd_pressure(&mut self) -> Result<bool, BadAlloc> {
        const LIMIT: usize = 24;
        if self.seq.len() < LIMIT {
            return Ok(false);
        }
        let body = &*self.body;
        if self.remaining.is_empty() {
            crate::compat::cpp_try!(vector::resize(&mut self.remaining, body.temps.len(), 0));
        }
        let mut live = 0u32;
        for k in 0..self.seq.len() {
            let i = self.seq[k];
            let inst = &body.instructions[i as usize];
            if inst.op != Opcode::Phi {
                crate::compat::cpp_try!(for_each_operand_const(body, inst, |v| {
                    if !v.is(ValueKind::Temp) {
                        return Ok(());
                    }
                    let temp = &body.temps[v.index as usize];
                    if !matches!(
                        temp.r#type.kind(),
                        TypeKind::F32 | TypeKind::F64 | TypeKind::V128
                    ) {
                        return Ok(());
                    }
                    let def = temp.def;
                    let old = self.remaining[v.index as usize];
                    self.remaining[v.index as usize] = old.wrapping_add(1);
                    if old == 0 && (def == kNoId || !Self::here(&self.block, self.epoch, def)) {
                        live = live.wrapping_add(1);
                    }
                    Ok::<_, BadAlloc>(())
                }));
            }
        }
        let mut peak = live;
        for &i in &self.seq {
            let inst = &body.instructions[i as usize];
            if inst.op != Opcode::Phi {
                crate::compat::cpp_try!(for_each_operand_const(body, inst, |v| {
                    if v.is(ValueKind::Temp) && self.remaining[v.index as usize] != 0 {
                        let count = &mut self.remaining[v.index as usize];
                        *count -= 1;
                        if *count == 0 {
                            live = live.wrapping_sub(1);
                        }
                    }
                    Ok::<_, BadAlloc>(())
                }));
            }
            if inst.result != kNoId && self.remaining[inst.result as usize] != 0 {
                live = live.wrapping_add(1);
                peak = peak.max(live);
            }
        }
        Ok(peak >= LIMIT as u32)
    }

    fn run(&mut self) -> Result<bool, BadAlloc> {
        let mut longs: usize = 0;
        for inst in &self.body.instructions {
            longs += if long_latency(inst) { 1 } else { 0 };
        }
        if longs < 2 {
            return Ok(false);
        }
        let n = self.body.instructions.len();
        crate::compat::cpp_try!(vector::assign(&mut self.block, n, 0));
        crate::compat::cpp_try!(vector::assign(&mut self.emitted, n, 0));
        crate::compat::cpp_try!(vector::assign(&mut self.unread, n, 0));
        crate::compat::cpp_try!(vector::assign(&mut self.position, n, 0));
        let mut changed = false;
        for k in 0..self.body.layout.len() {
            let b = self.body.layout[k];
            changed = crate::compat::cpp_try!(self.order(b)) || changed;
        }
        Ok(changed)
    }
}
impl Drop for LongLatency<'_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.slice));
        drop(std::mem::take(&mut self.stack));
        drop(std::mem::take(&mut self.longs));
        drop(std::mem::take(&mut self.out));
        drop(std::mem::take(&mut self.seq));
        drop(std::mem::take(&mut self.remaining));
        drop(std::mem::take(&mut self.position));
        drop(std::mem::take(&mut self.barrier));
        drop(std::mem::take(&mut self.unread));
        drop(std::mem::take(&mut self.emitted));
        drop(std::mem::take(&mut self.block));
    }
}

pub static ISSUE_LONG_LATENCY: PassFunction = PassFunction {
    run: issue_long_latency,
};
pub fn issue_long_latency(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = LongLatency::new(context);
    pass.run()
}
