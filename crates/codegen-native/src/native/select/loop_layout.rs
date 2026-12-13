//! Translation of dev/src/native/select/loop_layout.cpp.
use super::allocation_cpp::Error;
use super::function_selector_h::{FunctionSelector, Selecting};
use super::global_data_cpp::global_size;
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_program_h::{FunctionBody, Program, SymbolKind};
use super::lowir_types_h::{BinaryOp, ConvertOp, IF_EXACT, Opcode, ValueKind};
use super::selector_facts_h::IM_DEAD;
use crate::compat::vector;

fn unit_scan_index(body: &FunctionBody, block_of: &[u32], header: u32, value: Value) -> bool {
    if !value.is(ValueKind::Temp) || body.temps[value.index as usize].def == kNoId {
        return false;
    }
    let def = body.temps[value.index as usize].def;
    let phi = &body.instructions[def as usize];
    if phi.op != Opcode::Phi || block_of[def as usize] != header {
        return false;
    }
    let (mut initial, mut step) = (false, false);
    let mut n = 1;
    while n < phi.extra_count {
        let incoming = body.operands[phi.extra_first.wrapping_add(n) as usize];
        if incoming.is(ValueKind::Integer) {
            if (body.literals[incoming.index as usize].low as i64) < 0 {
                return false;
            }
            initial = true;
            n = n.wrapping_add(2);
            continue;
        }
        if !incoming.is(ValueKind::Temp) || body.temps[incoming.index as usize].def == kNoId {
            return false;
        }
        let add = &body.instructions[body.temps[incoming.index as usize].def as usize];
        if add.op != Opcode::Binary || add.sub != BinaryOp::Add.0 {
            return false;
        }
        let amount = if add.ops[0] == value {
            add.ops[1]
        } else {
            add.ops[0]
        };
        if !(add.ops[0] == value || add.ops[1] == value)
            || !amount.is(ValueKind::Integer)
            || body.literals[amount.index as usize].low != 1
            || body.literals[amount.index as usize].high != 0
        {
            return false;
        }
        step = true;
        n = n.wrapping_add(2);
    }
    initial && step
}

struct SmallScan<'a> {
    program_: &'a Program,
    body_: &'a FunctionBody,
    block_of_: &'a [u32],
    header_: u32,
    budget_: u32,
    stepped_: bool,
}
impl<'a> SmallScan<'a> {
    fn new(program: &'a Program, body: &'a FunctionBody, block_of: &'a [u32], header: u32) -> Self {
        Self {
            program_: program,
            body_: body,
            block_of_: block_of,
            header_: header,
            budget_: 128,
            stepped_: false,
        }
    }
    fn address(&mut self, value: Value) -> Result<bool, Error> {
        if self.budget_ == 0 {
            return Ok(false);
        }
        self.budget_ -= 1;
        if value.is(ValueKind::Symbol) {
            let symbol = &self.program_.symbols[value.index as usize];
            if symbol.kind != SymbolKind::GlobalDefinition
                || symbol.metadata.facts.storage != super::ir_symbol_model_h::GSM_READONLY
                || symbol.metadata.facts.binding != super::ir_symbol_model_h::SBM_INTERNAL
                || symbol.metadata.facts.flags & super::lowir_types_h::SF_REPLACEABLE.0 != 0
            {
                return Ok(false);
            }
            let mut align = 1;
            let global = &self.program_.globals[symbol.detail as usize];
            if (global.typed && global.r#type.bytes() > 64) || global.item_count > 64 {
                return Ok(false);
            }
            return Ok(global_size(self.program_, global, &mut align) <= 64);
        }
        if value.is(ValueKind::Integer) {
            return Ok(self.body_.literals[value.index as usize].low == 0
                && self.body_.literals[value.index as usize].high == 0);
        }
        if !value.is(ValueKind::Temp) || self.body_.temps[value.index as usize].def == kNoId {
            return Ok(false);
        }
        let inst = &self.body_.instructions[self.body_.temps[value.index as usize].def as usize];
        if inst.op == Opcode::Addr || inst.op == Opcode::Copy {
            return self.address(inst.ops[0]);
        }
        if inst.op == Opcode::Index {
            if !inst.ops[1].is(ValueKind::Integer) {
                if !unit_scan_index(self.body_, self.block_of_, self.header_, inst.ops[1]) {
                    return Ok(false);
                }
                self.stepped_ = true;
            }
            return self.address(inst.ops[0]);
        }
        if inst.op != Opcode::Phi
            || self.block_of_[self.body_.temps[value.index as usize].def as usize] == self.header_
        {
            return Ok(false);
        }
        let mut n = 1;
        while n < inst.extra_count {
            if !crate::compat::cpp_try!(
                self.address(self.body_.operands[inst.extra_first.wrapping_add(n) as usize])
            ) {
                return Ok(false);
            }
            n = n.wrapping_add(2);
        }
        Ok(inst.extra_count != 0)
    }
    fn stepped(&self) -> bool {
        self.stepped_
    }
}

impl<'q> Selecting<'q> {
    pub fn small_table_scan(&self, first: u32, end: u32) -> Result<bool, Error> {
        {
            let members = &self.state_.loop_splitter_.loop_blocks;
            let body = self.body();
            let mut scan = SmallScan::new(
                self.program(),
                body,
                &self.state_.inst_block_,
                members[first as usize],
            );
            let mut loaded = false;
            for n in first..end {
                let block =
                    &body.blocks[self.state_.blocks_[members[n as usize] as usize].id as usize];
                let mut id = block.first;
                while id != kNoId {
                    if self.state_.marks_[id as usize] & IM_DEAD != 0 {
                        id = body.instructions[id as usize].next;
                        continue;
                    }
                    let inst = &body.instructions[id as usize];
                    if inst.op == Opcode::Load {
                        if inst.flags & super::lowir_model_h::IF_VOLATILE.0 != 0
                            || !crate::compat::cpp_try!(scan.address(inst.ops[0]))
                        {
                            return Ok(false);
                        }
                        loaded = true;
                    } else if !matches!(
                        inst.op,
                        Opcode::Phi
                            | Opcode::Copy
                            | Opcode::Addr
                            | Opcode::Index
                            | Opcode::Binary
                            | Opcode::Unary
                            | Opcode::Compare
                            | Opcode::Convert
                            | Opcode::Select
                            | Opcode::Jump
                            | Opcode::Branch
                    ) {
                        return Ok(false);
                    }
                    id = body.instructions[id as usize].next;
                }
            }
            Ok(loaded && scan.stepped())
        }
    }
    pub fn counter_test(&self, condition: Value, mark: &[u32], epoch: u32, header: u32) -> bool {
        {
            let body = self.body();
            if condition.kind != ValueKind::Temp
                || body.temps[condition.index as usize].def == kNoId
            {
                return false;
            }
            let compare = &body.instructions[body.temps[condition.index as usize].def as usize];
            if compare.op != Opcode::Compare {
                return false;
            }
            let outside = |v: Value| {
                if v.kind != ValueKind::Temp {
                    return v.kind != ValueKind::None;
                }
                let def = body.temps[v.index as usize].def;
                def == kNoId || mark[self.state_.inst_block_[def as usize] as usize] != epoch
            };
            let header_phi = |v: Value| {
                if v.kind != ValueKind::Temp || body.temps[v.index as usize].def == kNoId {
                    return false;
                }
                let def = body.temps[v.index as usize].def;
                body.instructions[def as usize].op == Opcode::Phi
                    && self.state_.inst_block_[def as usize] == header
            };
            let stepped = |mut v: Value| {
                if v.kind == ValueKind::Temp && body.temps[v.index as usize].def != kNoId {
                    let conversion = &body.instructions[body.temps[v.index as usize].def as usize];
                    if conversion.op == Opcode::Convert
                        && conversion.sub == ConvertOp::Trunc.0
                        && conversion.flags & IF_EXACT.0 != 0
                    {
                        v = conversion.ops[0];
                    }
                }
                if v.kind != ValueKind::Temp || body.temps[v.index as usize].def == kNoId {
                    return false;
                }
                let step = &body.instructions[body.temps[v.index as usize].def as usize];
                if step.op == Opcode::Binary
                    && (step.sub == BinaryOp::Add.0 || step.sub == BinaryOp::Sub.0)
                {
                    return (header_phi(step.ops[0]) && step.ops[1].is_literal())
                        || (header_phi(step.ops[1]) && step.ops[0].is_literal());
                }
                header_phi(v)
            };
            (stepped(compare.ops[0]) && outside(compare.ops[1]))
                || (stepped(compare.ops[1]) && outside(compare.ops[0]))
        }
    }
    pub fn mark_loop_blocks(&mut self) -> Result<(), Error> {
        {
            let body = self.body();
            crate::compat::cpp_try!(self.loop_depths());
            let first = &self.state_.loop_splitter_.loop_first;
            let members = &self.state_.loop_splitter_.loop_blocks;
            let n = self.state_.blocks_.len();
            if first.len() < 2 {
                return Ok(());
            }
            let mut owner = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut owner, n, kNoId));
            let mut size = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut size, n, 0u32));
            for k in 0..first.len() - 1 {
                for m in first[k]..first[k + 1] {
                    let b = members[m as usize] as usize;
                    if owner[b] == kNoId || first[k + 1] - first[k] < size[b] {
                        owner[b] = k as u32;
                        size[b] = first[k + 1] - first[k];
                    }
                }
            }
            let mut mark = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut mark, n, kNoId));
            let mut counted = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut counted, first.len(), 0u8));
            let mut align = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut align, first.len(), 0u8));
            for k in 0..first.len() - 1 {
                for m in first[k]..first[k + 1] {
                    mark[members[m as usize] as usize] = k as u32;
                }
                let header = members[first[k] as usize];
                let (mut exits, mut all) = (false, true);
                let mut m = first[k];
                while m < first[k + 1] && all {
                    let b = members[m as usize] as usize;
                    m += 1;
                    let last = body.blocks[self.state_.blocks_[b].id as usize].last;
                    if last == kNoId {
                        continue;
                    }
                    let term = &body.instructions[last as usize];
                    let mut leaves = false;
                    for e in self.state_.succ_first_[b]..self.state_.succ_first_[b + 1] {
                        leaves =
                            leaves || mark[self.state_.succs_[e as usize] as usize] != k as u32;
                    }
                    if term.op == Opcode::Jump || (term.op == Opcode::Branch && !leaves) {
                        continue;
                    }
                    all = term.op == Opcode::Branch
                        && self.counter_test(term.ops[0], &mark, k as u32, header);
                    exits = true;
                }
                counted[k] = (all && exits) as u8;
                align[k] = u8::from(
                    counted[k] != 0
                        || !crate::compat::cpp_try!(self.small_table_scan(first[k], first[k + 1])),
                );
            }
            for b in 0..n {
                if owner[b] != kNoId
                    && (self.state_.blocks_[b].mir as usize) < self.output().blocks.len()
                {
                    let mir = self.state_.blocks_[b].mir as usize;
                    let block = &mut self.out().blocks[mir];
                    block.r#loop = align[owner[b] as usize] != 0;
                    block.counted = counted[owner[b] as usize] != 0;
                }
            }
            let (out, state) = self.out_state();
            for edge in &state.edges_ {
                if owner[edge.from as usize] != kNoId
                    && owner[edge.to as usize] != kNoId
                    && (edge.mir as usize) < out.blocks.len()
                {
                    let block = &mut out.blocks[edge.mir as usize];
                    block.r#loop = align[owner[edge.from as usize] as usize] != 0
                        && align[owner[edge.to as usize] as usize] != 0;
                    block.counted = owner[edge.from as usize] == owner[edge.to as usize]
                        && counted[owner[edge.from as usize] as usize] != 0;
                }
            }
            Ok(())
        }
    }
}
