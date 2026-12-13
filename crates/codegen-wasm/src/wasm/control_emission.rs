//! Translation of dev/src/wasm/control_emission.cpp.
use super::{
    function_ir_cpp::build_cfg_light,
    lowir_instruction_h::{BlockId, Instruction, Value, kNoId},
    lowir_types_h::{Opcode, ValueKind},
    wasm_control_cpp::structure_control,
    wasm_mir_h::{Error, Op, ValueType, block_type},
    wasm_selector_h::{CarriedRead, Label, Selector},
};
use crate::compat::{BadAlloc, vector};

impl Selector<'_> {
    pub(super) fn branch_label(&mut self, target: u32) -> Result<bool, Error> {
        for label in self.labels_.iter().rev() {
            if label.target == target {
                self.out_
                    .emit(Op::Br, &[(self.nesting_ - 1 - label.depth).into()])?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(super) fn open_label(&mut self, op: Op, target: BlockId) -> Result<(), Error> {
        self.out_.emit(op, &[block_type(ValueType::Void)])?;
        let depth = self.nesting_;
        self.nesting_ += 1;
        vector::push(
            &mut self.labels_,
            Label {
                target,
                depth,
                r#loop: op == Op::Loop,
            },
        )?;
        Ok(())
    }

    pub(super) fn close_label(&mut self) -> Result<(), Error> {
        self.out_.emit(Op::End, &[])?;
        self.labels_.pop();
        self.nesting_ -= 1;
        Ok(())
    }

    fn region_child(&mut self, child: u32) -> Result<(), Error> {
        if child < self.control_.block_count {
            self.block(child)?;
        } else {
            let id = (child - self.control_.block_count + 1) as usize;
            if self.control_.regions[id].dispatch {
                self.dispatch_region(id)?;
            } else {
                self.open_label(Op::Loop, self.control_.regions[id].header)?;
                self.region(id)?;
                self.close_label()?;
            }
        }
        Ok(())
    }

    fn dispatch_region(&mut self, id: usize) -> Result<(), Error> {
        let count = self.control_.regions[id].children.len() as u32;
        vector::push(
            &mut self.dispatch_labels_,
            Label {
                target: id as u32,
                depth: self.nesting_,
                r#loop: false,
            },
        )?;
        self.open_label(Op::Loop, kNoId)?;
        for _ in 0..=count {
            self.open_label(Op::Block, kNoId)?;
        }
        self.out_
            .emit(Op::LocalGet, &[self.region_locals_[id].into()])?;
        self.out_.emit(Op::BrTable, &[])?;
        for i in 0..=count {
            vector::push(&mut self.out_.operands, i.into())?;
        }
        self.out_.instructions.last_mut().unwrap().operands.count = count + 1;
        for i in 0..count as usize {
            let child = self.control_.regions[id].children[i];
            self.close_label()?;
            self.region_child(child)?;
        }
        self.close_label()?;
        self.out_.emit(Op::Unreachable, &[])?;
        self.close_label()?;
        self.dispatch_labels_.pop();
        self.out_.emit(Op::Unreachable, &[])?;
        Ok(())
    }

    fn region(&mut self, id: usize) -> Result<(), Error> {
        let count = self.control_.regions[id].children.len();
        let entry = |child: u32, plan: &super::wasm_control_h::ControlPlan| {
            if child >= plan.block_count
                && plan.regions[(child - plan.block_count + 1) as usize].dispatch
            {
                child
            } else {
                plan.entry(child)
            }
        };
        for i in (1..count).rev() {
            self.open_label(
                Op::Block,
                entry(self.control_.regions[id].children[i], &self.control_),
            )?;
        }
        for i in 0..count {
            if i != 0 {
                self.close_label()?;
            }
            self.region_child(self.control_.regions[id].children[i])?;
        }
        Ok(())
    }

    pub(super) fn structured(&mut self) -> Result<bool, Error> {
        let edges = self
            .exceptions_
            .filter(|plan| plan.active)
            .map(|plan| &plan.control);
        if !structure_control(self.program_, self.body_, &mut self.control_, edges)? {
            return Ok(false);
        }
        if !self.control_.dispatch_region.is_empty() {
            vector::assign(&mut self.region_locals_, self.control_.regions.len(), kNoId)?;
            for i in 0..self.control_.regions.len() {
                if self.control_.regions[i].dispatch {
                    self.region_locals_[i] = self.add_local(ValueType::I32)?;
                }
            }
        }
        vector::assign(&mut self.position_, self.body_.blocks.len(), kNoId)?;
        vector::assign(&mut self.loop_first_, self.body_.blocks.len(), kNoId)?;
        vector::assign(&mut self.loop_last_, self.body_.blocks.len(), kNoId)?;
        let mut next = 0;
        self.number_blocks(0, &mut next);
        self.region(0)?;
        self.out_.emit(Op::Unreachable, &[])?;
        Ok(true)
    }

    fn number_blocks(&mut self, region: usize, next: &mut u32) {
        for i in 0..self.control_.regions[region].children.len() {
            let child = self.control_.regions[region].children[i];
            if child < self.control_.block_count {
                self.position_[child as usize] = *next;
                *next += 1;
            } else {
                let id = (child - self.control_.block_count + 1) as usize;
                let first = *next;
                self.number_blocks(id, next);
                let child = &self.control_.regions[id];
                if !child.dispatch && *next != first {
                    self.loop_first_[child.header as usize] = first;
                    self.loop_last_[child.header as usize] = *next - 1;
                }
            }
        }
    }

    // Mark loop headers with phis read outside the loop.
    fn find_carried(&mut self) -> Result<(), BadAlloc> {
        let mut home = Vec::new();
        vector::resize(&mut home, self.body_.temps.len(), kNoId)?;
        for &b in &self.body_.layout {
            let mut i = self.body_.blocks[b as usize].first;
            while i != kNoId && self.body_.instructions[i as usize].op == Opcode::Phi {
                let inst = &self.body_.instructions[i as usize];
                home[inst.result as usize] = b;
                i = inst.next;
            }
        }
        vector::assign(&mut self.escaped_, self.body_.blocks.len(), 0)?;
        let inside = |header: usize, block: BlockId| {
            let pos = self.position_[block as usize];
            pos != kNoId && pos >= self.loop_first_[header] && pos <= self.loop_last_[header]
        };
        let mut mark = |v: Value, from, at| -> Result<(), BadAlloc> {
            if !v.is(ValueKind::Temp) || home[v.index as usize] == kNoId {
                return Ok(());
            }
            let header = home[v.index as usize];
            if self.loop_first_[header as usize] != kNoId
                && inside(header as usize, from)
                && inside(header as usize, at)
            {
                return Ok(());
            }
            self.escaped_[header as usize] = 1;
            vector::push(&mut self.carried_reads_, CarriedRead { header, from, at })
        };
        let mut read = |mut v: Value, from, at| -> Result<(), BadAlloc> {
            for _ in 0..20 {
                if !v.is(ValueKind::Temp) {
                    break;
                }
                mark(v, from, at)?;
                let id = self.body_.temps[v.index as usize].def;
                if id == kNoId {
                    break;
                }
                let def = &self.body_.instructions[id as usize];
                if !matches!(def.op, Opcode::Copy | Opcode::Index | Opcode::Convert) {
                    break;
                }
                mark(def.ops[1], from, at)?;
                let made = if def.op == Opcode::Index && def.ops[1].is(ValueKind::Temp) {
                    self.body_.temps[def.ops[1].index as usize].def
                } else {
                    kNoId
                };
                if made != kNoId && self.body_.instructions[made as usize].op == Opcode::Binary {
                    mark(self.body_.instructions[made as usize].ops[0], from, at)?;
                }
                v = def.ops[0];
            }
            Ok(())
        };
        for &b in &self.body_.layout {
            let mut i = self.body_.blocks[b as usize].first;
            while i != kNoId {
                let inst = &self.body_.instructions[i as usize];
                i = inst.next;
                if inst.op == Opcode::Phi {
                    let mut k = 0;
                    while k + 1 < inst.extra_count {
                        let first = (inst.extra_first + k) as usize;
                        read(
                            self.body_.operands[first + 1],
                            self.body_.operands[first].index,
                            b,
                        )?;
                        k += 2;
                    }
                    continue;
                }
                for operand in inst.ops {
                    read(operand, b, b)?;
                }
                for k in 0..inst.extra_count {
                    read(self.body_.operands[(inst.extra_first + k) as usize], b, b)?;
                }
            }
        }
        Ok(())
    }

    fn read_after_leaving(&mut self, header: BlockId, other: BlockId) -> Result<bool, BadAlloc> {
        const MOST_READERS: usize = 8;
        const MOST_BLOCKS: usize = 48;
        let mut readers = [0; MOST_READERS];
        let mut count = 0;
        for read in &self.carried_reads_ {
            if read.header != header {
                continue;
            }
            let leaves = read.from != read.at
                && self.position_[read.from as usize] != kNoId
                && self.position_[read.from as usize] >= self.loop_first_[header as usize]
                && self.position_[read.from as usize] <= self.loop_last_[header as usize];
            if leaves && (read.from != self.current_block_ || read.at != other) {
                continue;
            }
            if leaves || count == MOST_READERS {
                return Ok(true);
            }
            readers[count] = read.from;
            count += 1;
        }
        let planned = self.exceptions_.filter(|plan| plan.active);
        if planned.is_none() && self.leaving_.block_count == 0 {
            build_cfg_light(self.program_, self.body_, &mut self.leaving_)?;
        }
        let cfg = planned.map_or(&self.leaving_, |plan| &plan.control);
        self.leaving_seen_.clear();
        vector::assign(&mut self.leaving_work_, 1, other)?;
        while let Some(block) = self.leaving_work_.pop() {
            if block == header || self.leaving_seen_.contains(&block) {
                continue;
            }
            if self.leaving_seen_.len() == MOST_BLOCKS || readers[..count].contains(&block) {
                return Ok(true);
            }
            vector::push(&mut self.leaving_seen_, block)?;
            let b = block as usize;
            for k in cfg.succ.offsets()[b]..cfg.succ.offsets()[b + 1] {
                vector::push(&mut self.leaving_work_, cfg.succ.targets()[k as usize])?;
            }
            if b + 1 < cfg.handler.offsets().len() {
                for k in cfg.handler.offsets()[b]..cfg.handler.offsets()[b + 1] {
                    vector::push(&mut self.leaving_work_, cfg.handler.targets()[k as usize])?;
                }
            }
        }
        Ok(false)
    }

    fn branch_if_target(
        &mut self,
        to: BlockId,
        other: BlockId,
        depth: &mut u32,
        moves: &mut bool,
    ) -> Result<bool, Error> {
        if self
            .exceptions_
            .is_some_and(|plan| plan.active && plan.layout.entry_selectors[to as usize] != 0)
        {
            return Ok(false);
        }
        let Some(found) = self.labels_.iter().rev().find(|label| label.target == to) else {
            return Ok(false);
        };
        *depth = self.nesting_ - 1 - found.depth;
        let first = self.body_.blocks[to as usize].first;
        *moves = first != kNoId && self.body_.instructions[first as usize].op == Opcode::Phi;
        if !*moves {
            return Ok(true);
        }
        let to_index = to as usize;
        if !found.r#loop
            || self.loop_first_[to_index] == kNoId
            || self.position_[other as usize] == kNoId
            || (self.position_[other as usize] >= self.loop_first_[to_index]
                && self.position_[other as usize] <= self.loop_last_[to_index])
        {
            return Ok(false);
        }
        if self.escaped_.is_empty() {
            self.find_carried()?;
        }
        Ok(self.escaped_[to_index] == 0 || !self.read_after_leaving(to, other)?)
    }

    pub(super) fn conditional_branch(&mut self, inst: &Instruction) -> Result<bool, Error> {
        if self.pc_ != kNoId || self.position_.is_empty() || inst.ops[1].index == inst.ops[2].index
        {
            return Ok(false);
        }
        let mut depth = [0; 2];
        let mut moves = [false; 2];
        let mut usable = [false; 2];
        for k in 0..2 {
            usable[k] = self.branch_if_target(
                inst.ops[1 + k].index,
                inst.ops[2 - k].index,
                &mut depth[k],
                &mut moves[k],
            )?;
        }
        let mut pick = 2;
        for k in 0..2 {
            if usable[k] && self.loop_first_[inst.ops[1 + k].index as usize] != kNoId && moves[k] {
                pick = k;
                break;
            }
        }
        let lp = self
            .labels_
            .iter()
            .rev()
            .find(|label| label.r#loop)
            .filter(|label| {
                label.target != kNoId && self.loop_first_[label.target as usize] != kNoId
            });
        if let Some(lp) = lp.filter(|_| pick == 2) {
            let mut leaves = [false; 2];
            for (k, leave_entry) in leaves.iter_mut().enumerate() {
                let at = self.position_[inst.ops[1 + k].index as usize];
                *leave_entry = at == kNoId
                    || at < self.loop_first_[lp.target as usize]
                    || at > self.loop_last_[lp.target as usize];
            }
            if leaves[0] != leaves[1] {
                let out = usize::from(!leaves[0]);
                if !usable[out] {
                    self.condition(inst.ops[0])?;
                    if out == 1 {
                        self.out_.emit(Op::I32Eqz, &[])?;
                    }
                    self.out_.emit(Op::If, &[block_type(ValueType::Void)])?;
                    self.nesting_ += 1;
                    self.edge(self.current_block_, inst.ops[1 + out].index)?;
                    self.nesting_ -= 1;
                    self.out_.emit(Op::End, &[])?;
                    self.edge(self.current_block_, inst.ops[2 - out].index)?;
                    return Ok(true);
                }
                pick = out;
            }
        }
        for (k, &usable) in usable.iter().enumerate() {
            if pick != 2 {
                break;
            }
            if usable {
                pick = k;
            }
        }
        if pick == 2 {
            return Ok(false);
        }
        self.condition(inst.ops[0])?;
        if pick == 1 {
            self.out_.emit(Op::I32Eqz, &[])?;
        }
        if moves[pick] {
            self.phi_copies(self.current_block_, inst.ops[1 + pick].index)?;
        }
        self.out_.emit(Op::BrIf, &[depth[pick].into()])?;
        self.edge(self.current_block_, inst.ops[2 - pick].index)?;
        Ok(true)
    }
}
