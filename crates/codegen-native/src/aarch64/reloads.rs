use super::aarch64_mir_h::{
    BitTest, Fixup, Function, Instruction, Op, kLeafKept, remove_instructions,
};
use super::aarch64_shrink_wrap_h::{general_operands, rename_reads};
use super::lowir_instruction_h::kNoId;
use crate::compat::{BadAlloc, algorithm::lower_bound, vector};

const kMoveReach: u32 = 24;
const kDeadReach: u32 = 512;
const kTemporaries: u32 = 0x3fe00; // x9–x17
const kCallUses: u32 = 0x1ff; // x0–x8
const kCallDefs: u32 = 0x4007ffff; // x0–x18, x30

// Unsigned-offset general stores report the number of bytes and byte offset.
fn general_store(ins: &Instruction, base: &mut u32, offset: &mut u32, bytes: &mut u32) -> bool {
    *base = ins.rn;
    *bytes = 0;
    *bytes = match ins.op {
        Op::StrB => 1,
        Op::StrH => 2,
        Op::StrW => 4,
        Op::StrX => 8,
        Op::SturB
        | Op::SturH
        | Op::SturW
        | Op::SturX
        | Op::StrBReg
        | Op::StrHReg
        | Op::StrWReg
        | Op::StrXReg
        | Op::StpX
        | Op::StpW => return true,
        _ => return false,
    };
    *offset = ((ins.field >> 10) & 4095) * *bytes;
    true
}

// The held entries are only read for registers selected by mask.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct State {
    mask: u32,
    held: [u32; 31],
}

impl State {
    fn clear(&mut self) {
        self.mask = 0;
    }

    fn set(&mut self, reg: u32, unit: u32) {
        self.mask |= 1 << reg;
        self.held[reg as usize] = unit + 1;
    }

    fn holds(&self, reg: u32, unit: u32) -> bool {
        (self.mask >> reg) & 1 != 0 && self.held[reg as usize] == unit + 1
    }

    fn holder(&self, unit: u32) -> u32 {
        let mut m = self.mask;
        while m != 0 {
            if self.held[m.trailing_zeros() as usize] == unit + 1 {
                return m.trailing_zeros();
            }
            m &= m - 1;
        }
        31
    }

    fn forget(&mut self, unit: u32) {
        let mut m = self.mask;
        while m != 0 {
            if self.held[m.trailing_zeros() as usize] == unit + 1 {
                self.mask &= !(1 << m.trailing_zeros());
            }
            m &= m - 1;
        }
    }

    fn meet(&mut self, other: &Self) {
        self.mask &= other.mask;
        let mut m = self.mask;
        while m != 0 {
            let reg = m.trailing_zeros();
            if self.held[reg as usize] != other.held[reg as usize] {
                self.mask &= !(1 << reg);
            }
            m &= m - 1;
        }
    }
}

fn branch(op: Op) -> bool {
    matches!(
        op,
        Op::B | Op::BCond | Op::Cbz | Op::CbzW | Op::Cbnz | Op::CbnzW | Op::Tbz | Op::Tbnz
    )
}

fn falls_through(op: Op) -> bool {
    !matches!(op, Op::B | Op::Ret | Op::Br | Op::Brk)
}

struct ReloadForwarding<'a> {
    // Owned fields drop in reverse C++ declaration order.
    epoch_: u32,
    seen_: Vec<u32>,
    moves_: Vec<u32>,
    gone_: Vec<u8>,
    entered_: Vec<u8>,
    thunks_: bool,
    n_: u32,
    homes_: &'a [u8],
    base_: u32,
    first_: u32,
    f_: &'a mut Function,
}

impl<'a> ReloadForwarding<'a> {
    fn new(f: &'a mut Function, first: u32, base: u32, homes: &'a [u8], thunks: bool) -> Self {
        let n = f.code.len() as u32;
        Self {
            f_: f,
            first_: first,
            base_: base,
            homes_: homes,
            n_: n,
            thunks_: thunks,
            entered_: Vec::new(),
            gone_: Vec::new(),
            moves_: Vec::new(),
            seen_: Vec::new(),
            epoch_: 0,
        }
    }

    fn run(&mut self, tests: &mut [BitTest]) -> Result<(), BadAlloc> {
        self.mark_entries()?;
        self.forward()?;
        for k in 0..self.moves_.len() {
            self.drop_move(self.moves_[k]);
        }
        let mut removed = Vec::new();
        for pc in self.first_..self.n_ {
            if self.gone_[pc as usize] != 0 {
                vector::push(&mut removed, pc)?;
            }
        }
        if removed.is_empty() {
            return Ok(());
        }
        for test in tests {
            test.pc -= lower_bound(&removed, &test.pc, &|a, b| a < b) as u32;
        }
        remove_instructions(self.f_, &removed);
        Ok(())
    }

    // Entry state 1 meets forward branches. State 2 discards all knowledge.
    fn mark_entries(&mut self) -> Result<(), BadAlloc> {
        let n = self.n_ as usize;
        vector::assign(&mut self.entered_, n + 1, 0)?;
        vector::assign(&mut self.gone_, n + 1, 0)?;
        vector::assign(&mut self.seen_, n + 1, 0)?;
        for pc in 0..self.n_ {
            let ins = &self.f_.code[pc as usize];
            if ins.fixup != Fixup::Block || self.f_.labels[ins.target as usize] >= self.n_ {
                continue;
            }
            let to = self.f_.labels[ins.target as usize];
            let entry = &mut self.entered_[to as usize];
            *entry = if pc < self.first_ || pc >= to || !branch(ins.op) {
                2
            } else {
                (*entry).max(1)
            };
        }
        for &pad in &self.f_.pads {
            if pad != kNoId {
                self.entered_[self.n_.min(pad / 4) as usize] = 2;
            }
        }
        Ok(())
    }

    fn target(&self, ins: &Instruction) -> u32 {
        if ins.fixup == Fixup::Block
            && branch(ins.op)
            && self.f_.labels[ins.target as usize] < self.n_
        {
            self.f_.labels[ins.target as usize]
        } else {
            kNoId
        }
    }

    fn home_access(&self, ins: &Instruction, unit: &mut u32) -> bool {
        *unit = (ins.field >> 10) & 4095;
        (ins.op == Op::LdrX || ins.op == Op::StrX)
            && ins.fixup == Fixup::None
            && ins.rn == self.base_
            && ins.rd < 31
            && (*unit as usize) < self.homes_.len()
            && self.homes_[*unit as usize] != 0
    }

    fn dead_at(&mut self, reg: u32, pc: u32) -> bool {
        let mut budget = kDeadReach;
        self.epoch_ = self.epoch_.wrapping_add(1);
        self.dead(reg, pc, &mut budget)
    }

    fn forward(&mut self) -> Result<(), BadAlloc> {
        let mut join_of = Vec::new();
        vector::resize(&mut join_of, self.n_ as usize + 1, kNoId)?;
        let mut joins = Vec::<State>::new();
        let mut state = State::default();
        let mut falls = true;
        for pc in self.first_..self.n_ {
            let ins = &self.f_.code[pc as usize];
            let entered = self.entered_[pc as usize];
            if entered != 0 {
                let join = join_of[pc as usize];
                if entered == 2 || join == kNoId {
                    state.clear();
                } else if !falls {
                    state = joins[join as usize];
                } else {
                    state.meet(&joins[join as usize]);
                }
            } else if !falls {
                state.clear();
            }
            falls = falls_through(ins.op);
            let to = self.target(ins);
            if to != kNoId && self.entered_[to as usize] == 1 {
                let join = &mut join_of[to as usize];
                if *join == kNoId {
                    *join = joins.len() as u32;
                    vector::push(&mut joins, state)?;
                } else {
                    joins[*join as usize].meet(&state);
                }
            }
            let mut unit = 0;
            if state.mask != 0 || self.home_access(ins, &mut unit) {
                self.step(pc, &mut state)?;
            }
        }
        Ok(())
    }

    fn step(&mut self, pc: u32, state: &mut State) -> Result<(), BadAlloc> {
        let ins = &self.f_.code[pc as usize];
        let (mut uses, mut defs, mut unit) = (0, 0, 0);
        if !general_operands(ins, &mut uses, &mut defs)
            || (defs & ((1 << 31) | if self.base_ < 31 { 1 << self.base_ } else { 0 })) != 0
        {
            state.clear();
            return Ok(());
        }
        let home = self.home_access(ins, &mut unit);
        if ins.op == Op::LdrX && home {
            let reg = ins.rd;
            let from = state.holder(unit);
            if state.holds(reg, unit) {
                self.gone_[pc as usize] = 1;
            } else if from != 31 {
                self.f_.code[pc as usize] = Instruction {
                    op: Op::Orr,
                    rd: reg,
                    rn: 31,
                    rm: from,
                    field: 0,
                    fixup: Fixup::None,
                    preserve_fenv: false,
                    target: 0,
                    addend: 0,
                };
                vector::push(&mut self.moves_, pc)?;
            }
            state.set(reg, unit);
            return Ok(());
        }
        let (mut base, mut bytes, mut offset) = (31, 0, 0);
        if general_store(ins, &mut base, &mut offset, &mut bytes)
            && (base == self.base_ || base == 31)
        {
            if bytes == 0 || base != self.base_ {
                state.clear();
            } else {
                state.forget(offset / 8);
            }
            if home {
                state.set(ins.rd, unit);
            }
        }
        state.mask &= !defs;
        Ok(())
    }

    // A shared budget and epoch apply across every recursive branch.
    fn dead(&mut self, reg: u32, pc: u32, budget: &mut u32) -> bool {
        let bit = 1 << reg;
        for pc in pc..self.n_ {
            if pc < self.first_ {
                return false;
            }
            if self.seen_[pc as usize] == self.epoch_ {
                return true;
            }
            self.seen_[pc as usize] = self.epoch_;
            let before = *budget;
            *budget = budget.wrapping_sub(1);
            if before == 0 {
                return false;
            }
            if self.gone_[pc as usize] != 0 {
                continue;
            }
            let ins = self.f_.code[pc as usize];
            if ins.fixup == Fixup::Call || ins.fixup == Fixup::Resume {
                return bit & kCallDefs & !kCallUses & !kLeafKept != 0;
            }
            if ins.fixup == Fixup::TlsDescriptorCall {
                match reg {
                    0 | 1 => return false,
                    30 => return true,
                    _ => continue,
                }
            }
            if ins.op == Op::Blr {
                return !self.thunks_ && ins.rn != reg && bit & kCallDefs & !kCallUses != 0;
            }
            if ins.op == Op::Ret || (ins.op == Op::B && ins.fixup == Fixup::Jump) {
                return bit & kTemporaries != 0;
            }
            let (mut uses, mut defs) = (0, 0);
            if ins.op == Op::Br || !general_operands(&ins, &mut uses, &mut defs) || uses & bit != 0
            {
                return false;
            }
            if defs & bit != 0 {
                return true;
            }
            let to = self.target(&ins);
            if to != kNoId && !self.dead(reg, to, budget) {
                return false;
            }
            if !falls_through(ins.op) {
                return ins.op != Op::B || to != kNoId;
            }
        }
        false
    }

    fn drop_move(&mut self, pc: u32) {
        let dest = self.f_.code[pc as usize].rd;
        let source = self.f_.code[pc as usize].rm;
        let mut readers = [0; kMoveReach as usize];
        let mut count = 0;
        let (mut changed, mut ends) = (false, false);
        let mut k = pc + 1;
        while k < self.n_ && !ends {
            if self.gone_[k as usize] != 0 {
                k += 1;
                continue;
            }
            let ins = self.f_.code[k as usize];
            let (mut uses, mut defs) = (0, 0);
            let to = self.target(&ins);
            if k > pc + kMoveReach
                || self.entered_[k as usize] != 0
                || !general_operands(&ins, &mut uses, &mut defs)
                || ins.op == Op::Ret
                || ins.op == Op::Br
                || (ins.op == Op::B && to == kNoId)
            {
                ends = self.dead_at(dest, k);
                break;
            }
            if (uses >> dest) & 1 != 0 {
                let mut copy = ins;
                if changed || !rename_reads(&mut copy, dest, source) {
                    return;
                }
                readers[count] = k;
                count += 1;
            }
            if to != kNoId && !self.dead_at(dest, to) {
                return;
            }
            changed |= (defs >> source) & 1 != 0;
            ends = (defs >> dest) & 1 != 0 || !falls_through(ins.op);
            k += 1;
        }
        if !ends {
            return;
        }
        for &reader in &readers[..count] {
            rename_reads(&mut self.f_.code[reader as usize], dest, source);
        }
        self.gone_[pc as usize] = 1;
    }
}

pub fn forward_reloads(
    f: &mut Function,
    first: u32,
    base: u32,
    homes: &[u8],
    tests: &mut [BitTest],
    thunks: bool,
) -> Result<(), BadAlloc> {
    if (first as usize) < f.code.len() && !homes.is_empty() {
        ReloadForwarding::new(f, first, base, homes, thunks).run(tests)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A slot is read into x12 while x9 still has its value, then `call`
    /// happens, and x12 is read.
    fn reload_before(call: Fixup) -> Vec<(Op, u32, u32)> {
        let mut f = Function::default();
        f.emit(Op::StrX, 9, 31, 0, 1 << 10).unwrap();
        f.emit(Op::LdrX, 12, 31, 0, 1 << 10).unwrap();
        f.emit(Op::Blr, 0, 1, 0, 0).unwrap();
        f.code[2].fixup = call;
        f.emit(Op::Add, 0, 12, 0, 0).unwrap();
        f.emit(Op::Ret, 0, 30, 0, 0).unwrap();
        forward_reloads(&mut f, 0, 31, &[0, 1], &mut [], false).unwrap();
        f.code.iter().map(|ins| (ins.op, ins.rd, ins.rm)).collect()
    }

    #[test]
    fn a_thread_local_address_keeps_the_registers_of_temporaries() {
        let kept = reload_before(Fixup::TlsDescriptorCall);
        assert_eq!(kept[1], (Op::Orr, 12, 9));
        // After an ordinary call x12 has no value that anything may read.
        let dropped = reload_before(Fixup::None);
        assert_eq!(dropped[1].0, Op::Blr);
    }
}
