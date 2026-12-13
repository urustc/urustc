//! Translation of dev/src/aarch64/shrink_wrap.cpp.
use super::aarch64_mir_h::{Fixup, FrameEvent, FrameRule, Function, Instruction, Op};
use super::aarch64_shrink_wrap_h::FrameCode;
use super::lowir_instruction_h::kNoId;
use super::shrink_region_h::{
    ShrinkGraph, ShrinkPlan, ShrinkRegion, exit_reaching, framed_blocks, shrink_region,
};
use crate::compat::{BadAlloc, vector};

const kCopyBudget: u32 = 64;
const kReturnCopyCap: u32 = 4;
const kMinimalCopyBudgets: [u32; 3] = [16, 8, 4];

#[repr(u8)]
#[derive(Clone, Copy, Default)]
enum Field {
    #[default]
    Rd,
    Rn,
    Rm,
    Ra, // Bits 10–14: a multiply's addend or a pair's second register.
}

#[derive(Clone, Copy, Default)]
struct Operand {
    field: Field,
    use_: bool,
    def: bool,
    sp: bool,
}

#[derive(Default)]
struct Operands {
    count: usize,
    list: [Operand; 4],
}

impl Operands {
    fn add(&mut self, field: Field, use_: bool, def: bool, sp: bool) {
        self.list[self.count] = Operand {
            field,
            use_,
            def,
            sp,
        };
        self.count += 1;
    }
}

fn reg_of(ins: &Instruction, field: Field) -> u32 {
    match field {
        Field::Rd => ins.rd,
        Field::Rn => ins.rn,
        Field::Rm => ins.rm,
        Field::Ra => ((ins.op.0 | ins.field) >> 10) & 31,
    }
}

fn set_reg(ins: &mut Instruction, field: Field, reg: u32) {
    match field {
        Field::Rd => ins.rd = reg,
        Field::Rn => ins.rn = reg,
        Field::Rm => ins.rm = reg,
        Field::Ra => ins.field = (ins.field & !(31 << 10)) | (reg << 10),
    }
}
fn arithmetic_operands(ins: &Instruction, out: &mut Operands) -> bool {
    let extended = (ins.field >> 21) & 1 != 0; // Extended ADD/SUB can name SP.
    match ins.op {
        Op::And
        | Op::AndW
        | Op::Orr
        | Op::OrrW
        | Op::Eor
        | Op::EorW
        | Op::OrnW
        | Op::BicW
        | Op::Bic
        | Op::EonW
        | Op::Eon
        | Op::Orn
        | Op::Lsl
        | Op::Lsr
        | Op::Asr
        | Op::LslW
        | Op::LsrW
        | Op::AsrW
        | Op::SDiv
        | Op::UDiv
        | Op::SDivW
        | Op::UDivW
        | Op::Adc
        | Op::Sbc
        | Op::Csel
        | Op::CselW
        | Op::Csinc
        | Op::CsincW
        | Op::Extr
        | Op::ExtrW => {
            out.add(Field::Rd, false, true, false);
            out.add(Field::Rn, true, false, false);
            out.add(Field::Rm, true, false, false);
            true
        }
        Op::Add | Op::AddW | Op::Sub | Op::SubW => {
            out.add(Field::Rd, false, true, extended);
            out.add(Field::Rn, true, false, extended);
            out.add(Field::Rm, true, false, false);
            true
        }
        Op::Adds | Op::Subs | Op::SubsW => {
            out.add(Field::Rd, false, true, false);
            out.add(Field::Rn, true, false, extended);
            out.add(Field::Rm, true, false, false);
            true
        }
        Op::Mul
        | Op::MulW
        | Op::Smull
        | Op::Umull
        | Op::Smulh
        | Op::Umulh
        | Op::Madd
        | Op::MaddW
        | Op::Msub
        | Op::MsubW => {
            out.add(Field::Rd, false, true, false);
            out.add(Field::Rn, true, false, false);
            out.add(Field::Rm, true, false, false);
            out.add(Field::Ra, true, false, false);
            true
        }
        Op::Ccmp | Op::CcmpW => {
            out.add(Field::Rn, true, false, false);
            out.add(Field::Rm, true, false, false);
            true
        }
        Op::CcmpI | Op::CcmpIW => {
            out.add(Field::Rn, true, false, false);
            true
        }
        Op::Rev16
        | Op::Rev32
        | Op::Rev64
        | Op::Rbit
        | Op::Clz
        | Op::Sbfm
        | Op::Ubfm
        | Op::UbfmW
        | Op::SbfmW => {
            out.add(Field::Rd, false, true, false);
            out.add(Field::Rn, true, false, false);
            true
        }
        Op::AndImm
        | Op::AndImmW
        | Op::OrrImm
        | Op::OrrImmW
        | Op::EorImm
        | Op::EorImmW
        | Op::AndI => {
            out.add(Field::Rd, false, true, true);
            out.add(Field::Rn, true, false, false);
            true
        }
        Op::AddI | Op::AddIW | Op::SubI | Op::SubIW | Op::AddPageI => {
            out.add(Field::Rd, false, true, true);
            out.add(Field::Rn, true, false, true);
            true
        }
        Op::AddsIW | Op::AddsIX | Op::SubsIW | Op::SubsIX => {
            out.add(Field::Rd, false, true, false);
            out.add(Field::Rn, true, false, true);
            true
        }
        Op::MovZ | Op::MovN | Op::MovNW => {
            out.add(Field::Rd, false, true, false);
            true
        }
        Op::MovK => {
            out.add(Field::Rd, true, true, false);
            true
        }
        _ => false,
    }
}

fn memory_operands(ins: &Instruction, out: &mut Operands) -> bool {
    match ins.op {
        Op::LdrB | Op::LdrSBW | Op::LdrSHW | Op::LdrH | Op::LdrW | Op::LdrX => {
            out.add(Field::Rd, false, true, false);
            out.add(Field::Rn, true, false, true);
            true
        }
        Op::StrB | Op::StrH | Op::StrW | Op::StrX => {
            out.add(Field::Rd, true, false, false);
            out.add(Field::Rn, true, false, true);
            true
        }
        Op::LdurB
        | Op::LdurSBW
        | Op::LdurSHW
        | Op::LdurH
        | Op::LdurW
        | Op::LdurX
        | Op::SturB
        | Op::SturH
        | Op::SturW
        | Op::SturX => {
            let load = matches!(
                ins.op,
                Op::LdurB | Op::LdurSBW | Op::LdurSHW | Op::LdurH | Op::LdurW | Op::LdurX
            );
            out.add(Field::Rd, !load, load, false);
            out.add(Field::Rn, true, ((ins.field >> 10) & 3) != 0, true); // pre- or post-index writes the base
            true
        }
        Op::LdrBReg | Op::LdrSBWReg | Op::LdrSHWReg | Op::LdrHReg | Op::LdrWReg | Op::LdrXReg => {
            out.add(Field::Rd, false, true, false);
            out.add(Field::Rn, true, false, true);
            out.add(Field::Rm, true, false, false);
            true
        }
        Op::StrBReg | Op::StrHReg | Op::StrWReg | Op::StrXReg => {
            out.add(Field::Rd, true, false, false);
            out.add(Field::Rn, true, false, true);
            out.add(Field::Rm, true, false, false);
            true
        }
        Op::LdpX | Op::LdpW => {
            out.add(Field::Rd, false, true, false);
            out.add(Field::Ra, false, true, false);
            out.add(Field::Rn, true, false, true);
            true
        }
        Op::StpX | Op::StpW => {
            out.add(Field::Rd, true, false, false);
            out.add(Field::Ra, true, false, false);
            out.add(Field::Rn, true, false, true);
            true
        }
        Op::Cbz | Op::CbzW | Op::Cbnz | Op::CbnzW | Op::Tbz | Op::Tbnz => {
            out.add(Field::Rd, true, false, false);
            true
        }
        Op::Ret | Op::Br => {
            out.add(Field::Rn, true, false, false);
            true
        }
        Op::Adrp | Op::ReadThreadPointer => {
            out.add(Field::Rd, false, true, false);
            true
        }
        Op::B | Op::BCond | Op::Brk => true,
        _ => false,
    }
}

fn operands(ins: &Instruction, out: &mut Operands) -> bool {
    out.count = 0;
    arithmetic_operands(ins, out) || memory_operands(ins, out)
}

// Code before the prologue cannot name SP, the frame or platform register,
// or the link register outside a return.
fn frameless(ins: &Instruction) -> bool {
    let mut ops = Operands::default();
    if ins.fixup == Fixup::Call
        || ins.fixup == Fixup::Resume
        || ins.op == Op::Adr
        || !operands(ins, &mut ops)
    {
        return false;
    }
    for op in &ops.list[..ops.count] {
        let reg = reg_of(ins, op.field);
        if if reg == 31 {
            op.sp
        } else {
            reg == 18 || reg == 29 || (reg == 30 && ins.op != Op::Ret)
        } {
            return false;
        }
    }
    true
}

fn registers(ins: &Instruction, uses: bool, defs: bool) -> u32 {
    let mut ops = Operands::default();
    if !operands(ins, &mut ops) {
        return 0;
    }
    let mut mask = 0;
    for op in &ops.list[..ops.count] {
        let reg = reg_of(ins, op.field);
        if reg < 31 && ((uses && op.use_) || (defs && op.def)) {
            mask |= 1 << reg;
        }
    }
    mask
}

fn is_move(ins: &Instruction) -> bool {
    ins.op == Op::Orr && ins.rn == 31 && ins.field == 0 && ins.fixup == Fixup::None
}

fn conditional(op: Op) -> bool {
    matches!(
        op,
        Op::BCond | Op::Cbz | Op::CbzW | Op::Cbnz | Op::CbnzW | Op::Tbz | Op::Tbnz
    )
}

fn ends_block(ins: &Instruction) -> bool {
    matches!(ins.op, Op::B | Op::Ret | Op::Br | Op::Brk) || conditional(ins.op)
}

fn falls_through(ins: &Instruction) -> bool {
    !matches!(ins.op, Op::B | Op::Ret | Op::Br | Op::Brk)
}

// Fold small constants along a frameless straight-line return and drop
// writes the return does not read.
fn fold_return(code: &mut Vec<Instruction>, first: usize, returned: u32) -> Result<(), BadAlloc> {
    let end = code.len() - 1; // The return.
    let mut value = [0u64; 32];
    let mut known = 0;
    for ins in &mut code[first..end] {
        let add = matches!(ins.op, Op::AddI | Op::AddIW);
        let sub = matches!(ins.op, Op::SubI | Op::SubIW);
        if ins.fixup == Fixup::None && ins.op == Op::MovZ && ins.rd < 31 {
            value[ins.rd as usize] =
                u64::from((ins.field >> 5) & 65535) << (16 * ((ins.field >> 21) & 3));
            known |= 1 << ins.rd;
            continue;
        }
        if ins.fixup == Fixup::None
            && (add || sub)
            && ins.rd < 31
            && ins.rn < 31
            && known & (1 << ins.rn) != 0
        {
            let mut imm = u64::from((ins.field >> 10) & 4095);
            if (ins.field >> 22) & 1 != 0 {
                imm <<= 12;
            }
            let input = value[ins.rn as usize];
            let mut result = if add {
                input.wrapping_add(imm)
            } else {
                input.wrapping_sub(imm)
            };
            if matches!(ins.op, Op::AddIW | Op::SubIW) {
                result &= 0xffffffff;
            }
            if result < 65536 {
                *ins = Instruction {
                    op: Op::MovZ,
                    rd: ins.rd,
                    rn: 0,
                    rm: 0,
                    field: (result << 5) as u32,
                    fixup: Fixup::None,
                    preserve_fenv: false,
                    target: 0,
                    addend: 0,
                };
            }
            value[ins.rd as usize] = result;
            known |= 1 << ins.rd;
            continue;
        }
        known &= !registers(ins, false, true);
    }
    let mut live = returned | !((1 << 19) - 1);
    let mut dead = Vec::<u8>::new();
    vector::resize(&mut dead, end - first, 0)?;
    for pc in (first..end).rev() {
        let ins = &code[pc];
        let defs = registers(ins, false, true);
        let pure = ins.fixup == Fixup::None
            && (matches!(ins.op, Op::MovZ | Op::MovN | Op::MovNW)
                || (matches!(ins.op, Op::Orr | Op::OrrW) && ins.rn == 31 && ins.field == 0));
        if pure && defs != 0 && defs & live == 0 {
            dead[pc - first] = 1;
            continue;
        }
        live = (live & !defs) | registers(ins, true, false);
    }
    let mut out = first;
    for pc in first..=end {
        if pc == end || dead[pc - first] == 0 {
            code[out] = code[pc];
            out += 1;
        }
    }
    code.truncate(out);
    Ok(())
}

fn rename(ins: &mut Instruction, map: &[u32; 32]) {
    let mut ops = Operands::default();
    if !operands(ins, &mut ops) {
        return;
    }
    let mut regs = [0; 4];
    for (reg, op) in regs.iter_mut().zip(&ops.list[..ops.count]) {
        *reg = reg_of(ins, op.field);
    }
    for (&reg, op) in regs.iter().zip(&ops.list[..ops.count]) {
        if reg < 31 {
            set_reg(ins, op.field, map[reg as usize]);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Sunk {
    pc: u32,
    count: u32,
    data: [u32; 2],
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Region,
    Copy,
    Prologue,
    Framed,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Item {
    kind: Kind,
    index: u32, // A block or an exit for a prologue copy.
}

struct Wrapper<'a> {
    // Drop owned fields in reverse C++ declaration order.
    framed_state_: bool,
    straight_: u32,
    events_: Vec<FrameEvent>,
    code_: Vec<Instruction>,
    homes_: Vec<Item>,
    prologue_placed_: Vec<u32>,
    copy_placed_: Vec<u32>,
    placed_: Vec<u32>,
    prologue_label_: Vec<u32>,
    copy_label_: Vec<u32>,
    start_label_: Vec<u32>,
    exit_of_: Vec<u32>,
    prologue_before_: Vec<u8>,
    copy_unit_: Vec<u8>,
    items_: Vec<Item>,
    copies_: Vec<(u32, u32)>,
    rename_: [u32; 32],
    sunk_at_: Vec<u32>,
    sunk_: Vec<Sunk>,
    region_: ShrinkRegion,
    framed_: Vec<u8>,
    graph_: ShrinkGraph,
    falls_: Vec<u8>,
    end_: Vec<u32>,
    first_: Vec<u32>,
    block_of_: Vec<u32>,
    terminal_owner_: Vec<u32>,
    epilogue_: Vec<u8>,
    n_: u32,
    p_: u32,
    frame_: &'a FrameCode,
    f_: &'a mut Function,
}

impl<'a> Wrapper<'a> {
    fn new(f: &'a mut Function, frame: &'a FrameCode) -> Self {
        let n = f.code.len() as u32;
        Self {
            f_: f,
            frame_: frame,
            n_: n,
            p_: frame.prologue_end,
            epilogue_: Vec::new(),
            terminal_owner_: Vec::new(),
            block_of_: Vec::new(),
            first_: Vec::new(),
            end_: Vec::new(),
            falls_: Vec::new(),
            graph_: ShrinkGraph::default(),
            framed_: Vec::new(),
            region_: ShrinkRegion::default(),
            sunk_: Vec::new(),
            sunk_at_: Vec::new(),
            rename_: [0; 32],
            copies_: Vec::new(),
            items_: Vec::new(),
            copy_unit_: Vec::new(),
            prologue_before_: Vec::new(),
            exit_of_: Vec::new(),
            start_label_: Vec::new(),
            copy_label_: Vec::new(),
            prologue_label_: Vec::new(),
            placed_: Vec::new(),
            copy_placed_: Vec::new(),
            prologue_placed_: Vec::new(),
            homes_: Vec::new(),
            code_: Vec::new(),
            events_: Vec::new(),
            straight_: 0,
            framed_state_: false,
        }
    }

    fn target_block(&self, label: u32) -> u32 {
        self.block_of_[self.f_.labels[label as usize] as usize]
    }

    fn next_is(&self, at: usize, kind: Kind, index: u32) -> bool {
        at + 1 < self.items_.len()
            && self.items_[at + 1].kind == kind
            && self.items_[at + 1].index == index
    }

    fn mark_epilogues(&mut self) -> Result<bool, BadAlloc> {
        let events = &self.f_.frame_events;
        let mut owned = Vec::<u8>::new();
        vector::resize(&mut owned, events.len(), 0)?;
        if self.frame_.prologue_events as usize > events.len() {
            return Ok(false);
        }
        for e in 0..self.frame_.prologue_events as usize {
            if events[e].pc > 4 * self.p_ || events[e].rule == FrameRule::Register {
                return Ok(false);
            }
            owned[e] = 1;
        }
        vector::assign(&mut self.epilogue_, self.n_ as usize, 0)?;
        vector::assign(&mut self.terminal_owner_, self.n_ as usize, kNoId)?;
        for (k, epilogue) in self.frame_.epilogues.iter().enumerate() {
            let first = epilogue.first_event as usize;
            let end = epilogue.end_event as usize;
            if end <= first
                || end > events.len()
                || events[first].rule != FrameRule::RememberState
                || events[end - 1].rule != FrameRule::RestoreState
            {
                return Ok(false);
            }
            let begin = events[first].pc / 4;
            let terminal = (events[end - 1].pc / 4).wrapping_sub(1);
            if begin < self.p_
                || terminal < begin
                || terminal >= self.n_
                || self.terminal_owner_[terminal as usize] != kNoId
            {
                return Ok(false);
            }
            let last = &self.f_.code[terminal as usize];
            if last.op != Op::Ret
                && last.op != Op::Br
                && !(last.op == Op::B && last.fixup == Fixup::Jump)
            {
                return Ok(false);
            }
            self.epilogue_[begin as usize..terminal as usize].fill(1);
            self.terminal_owner_[terminal as usize] = k as u32;
            owned[first..end].fill(1);
        }
        Ok(owned.iter().all(|&o| o != 0))
    }

    fn block_successors(&mut self, b: usize) -> Result<bool, BadAlloc> {
        let succs = &mut self.graph_.succs[b];
        let last = &self.f_.code[(self.end_[b] - 1) as usize];
        let label = |target: u32, succs: &mut Vec<u32>| -> Result<bool, BadAlloc> {
            if target as usize >= self.f_.labels.len()
                || self.f_.labels[target as usize] < self.p_
                || self.f_.labels[target as usize] >= self.n_
            {
                return Ok(false);
            }
            vector::push(
                succs,
                self.block_of_[self.f_.labels[target as usize] as usize],
            )?;
            Ok(true)
        };
        for pc in self.first_[b]..self.end_[b] {
            let ins = &self.f_.code[pc as usize];
            if ins.op != Op::Adr || ins.fixup != Fixup::Block {
                continue;
            }
            // A jump table's entries begin at its label.
            if !label(ins.target, succs)? {
                return Ok(false);
            }
            succs.pop();
            let mut at = self.f_.labels[ins.target as usize] as usize;
            while at < self.n_ as usize
                && self.f_.code[at].op == Op::B
                && self.f_.code[at].fixup == Fixup::Block
            {
                vector::push(succs, self.block_of_[at])?;
                at += 1;
            }
            self.graph_.tabled[b] = 1;
        }
        if last.fixup == Fixup::Block
            && (last.op == Op::B || conditional(last.op))
            && !label(last.target, succs)?
        {
            return Ok(false);
        }
        if self.falls_[b] != 0 {
            if self.end_[b] >= self.n_ {
                return Ok(false);
            }
            vector::push(succs, self.block_of_[self.end_[b] as usize])?;
        }
        Ok(true)
    }

    fn build_blocks(&mut self) -> Result<bool, BadAlloc> {
        let mut leader = Vec::<u8>::new();
        vector::resize(&mut leader, self.n_ as usize + 1, 0)?;
        leader[self.p_ as usize] = 1;
        for &pc in &self.f_.labels {
            if pc != kNoId {
                if pc < self.p_ || pc > self.n_ {
                    return Ok(false);
                }
                leader[pc as usize] = 1;
            }
        }
        for pc in self.p_..self.n_ {
            if ends_block(&self.f_.code[pc as usize]) {
                leader[(pc + 1) as usize] = 1;
            }
        }
        vector::assign(&mut self.block_of_, self.n_ as usize + 1, kNoId)?;
        for pc in self.p_..self.n_ {
            if leader[pc as usize] != 0 {
                self.block_of_[pc as usize] = self.first_.len() as u32;
                vector::push(&mut self.first_, pc)?;
            }
        }
        let blocks = self.first_.len();
        for b in 0..blocks {
            let end = if b + 1 < blocks {
                self.first_[b + 1]
            } else {
                self.n_
            };
            vector::push(&mut self.end_, end)?;
            vector::push(
                &mut self.falls_,
                u8::from(falls_through(&self.f_.code[(end - 1) as usize])),
            )?;
        }
        vector::resize_default(&mut self.graph_.succs, blocks)?;
        vector::assign(&mut self.graph_.needs, blocks, 0)?;
        vector::assign(&mut self.graph_.tabled, blocks, 0)?;
        vector::assign(&mut self.graph_.returns, blocks, 0)?;
        vector::assign(&mut self.graph_.short_return, blocks, 0)?;
        vector::assign(&mut self.graph_.counts, blocks, 0)?;
        for b in 0..blocks {
            if !self.block_successors(b)? {
                return Ok(false);
            }
        }
        Ok(blocks >= 2)
    }

    fn find_sunk(&mut self) -> Result<(), BadAlloc> {
        vector::assign(&mut self.sunk_at_, self.n_ as usize, kNoId)?;
        for pc in self.first_[0]..self.end_[0] {
            let ins = &self.f_.code[pc as usize];
            let single = matches!(ins.op, Op::StrX | Op::StrW | Op::StrH | Op::StrB);
            let pair = matches!(ins.op, Op::StpX | Op::StpW);
            if self.epilogue_[pc as usize] != 0
                || ins.fixup != Fixup::None
                || ins.rn != 31
                || (!single && !pair)
            {
                continue;
            }
            let store = Sunk {
                pc,
                count: if pair { 2 } else { 1 },
                data: [ins.rd, reg_of(ins, Field::Ra)],
            };
            let mut plain = true;
            for &reg in &store.data[..store.count as usize] {
                plain = plain && reg != 18 && reg != 29 && reg != 30;
            }
            if !plain {
                continue;
            }
            self.sunk_at_[pc as usize] = self.sunk_.len() as u32;
            vector::push(&mut self.sunk_, store)?;
        }
        Ok(())
    }

    fn classify(&mut self) {
        for b in 0..self.first_.len() {
            for pc in self.first_[b] as usize..self.end_[b] as usize {
                if self.epilogue_[pc] != 0 {
                    continue;
                }
                self.graph_.counts[b] += 1;
                if self.sunk_at_[pc] == kNoId && !frameless(&self.f_.code[pc]) {
                    self.graph_.needs[b] = 1;
                }
            }
            let terminal = (self.end_[b] - 1) as usize;
            let last = &self.f_.code[terminal];
            self.graph_.returns[b] = u8::from(self.terminal_owner_[terminal] != kNoId);
            if self.graph_.returns[b] == 0
                && (last.op == Op::Ret || last.op == Op::Br || last.fixup == Fixup::Jump)
            {
                self.graph_.needs[b] = 1;
            }
            self.graph_.needs[b] |= self.graph_.tabled[b];
            self.graph_.short_return[b] = u8::from(
                self.graph_.needs[b] == 0
                    && self.graph_.counts[b] <= kReturnCopyCap
                    && self.graph_.returns[b] != 0,
            );
        }
    }

    fn renames(&mut self, to_exit: &[u8]) -> Result<bool, BadAlloc> {
        let (mut names, mut written, mut leaf_names) = (0, 0, 0);
        let (mut writes, mut exit_writes) = ([0u32; 32], [0u32; 32]);
        for (b, exit_id) in to_exit[..self.first_.len()].iter().enumerate() {
            if self.region_.region[b] == 0 && self.region_.copied[b] == 0 {
                continue;
            }
            for pc in self.first_[b] as usize..self.end_[b] as usize {
                if self.epilogue_[pc] != 0 {
                    continue;
                }
                let ins = &self.f_.code[pc];
                let named = registers(ins, true, true);
                names |= named;
                if *exit_id == 0 {
                    leaf_names |= named;
                }
                let mut defs = registers(ins, false, true);
                while defs != 0 {
                    let reg = defs.trailing_zeros();
                    writes[reg as usize] += 1;
                    if *exit_id != 0 {
                        written |= 1 << reg;
                        exit_writes[reg as usize] += 1;
                    }
                    defs &= defs - 1;
                }
            }
        }
        for r in 0..32 {
            self.rename_[r] = r as u32;
        }
        self.copies_.clear();
        for c in 19..=28 {
            if names & (1 << c) == 0 {
                continue;
            }
            let mut at = self.first_[0] as usize;
            let end = self.end_[0] as usize;
            while at < end
                && (self.epilogue_[at] != 0
                    || registers(&self.f_.code[at], true, true) & (1 << c) == 0)
            {
                at += 1;
            }
            if at == end || exit_writes[c] != 1 {
                return Ok(false);
            }
            let ins = &self.f_.code[at];
            let source = ins.rm;
            if !is_move(ins)
                || ins.rd != c as u32
                || source >= 31
                || self.frame_.incoming & (1 << source) == 0
                || writes[source as usize] != 0
                || (writes[c] != 1 && leaf_names & (1 << source) != 0)
            {
                return Ok(false);
            }
            self.rename_[c] = source;
            vector::push(&mut self.copies_, (c as u32, source))?;
        }
        for store in &self.sunk_ {
            for &reg in &store.data[..store.count as usize] {
                if reg < 31 && written & (1 << reg) != 0 {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    fn plan(&mut self, mode: ShrinkPlan, minimal_budget: u32) -> Result<bool, BadAlloc> {
        if !shrink_region(
            &self.graph_,
            &self.framed_,
            mode,
            kCopyBudget,
            minimal_budget,
            &mut self.region_,
        )? {
            return Ok(false);
        }
        let mut to_exit = Vec::new();
        exit_reaching(&self.graph_, &self.region_, &mut to_exit)?;
        self.renames(&to_exit)
    }

    fn order_items(&mut self) -> Result<(), BadAlloc> {
        let blocks = self.first_.len();
        vector::assign(&mut self.exit_of_, blocks, kNoId)?;
        for (e, &block) in self.region_.exits.iter().enumerate() {
            self.exit_of_[block as usize] = e as u32;
        }
        vector::assign(&mut self.copy_unit_, blocks, 0)?;
        let mut work = Vec::new();
        for b in 0..blocks {
            if self.region_.region[b] != 0 {
                vector::push(&mut work, b as u32)?;
            }
        }
        while let Some(b) = work.pop() {
            let last = self.f_.code[(self.end_[b as usize] - 1) as usize];
            let mut enter = |this: &mut Self, s: u32, inline_short: bool| -> Result<(), BadAlloc> {
                let index = s as usize;
                if this.region_.copied[index] != 0
                    && this.region_.region[index] == 0
                    && this.copy_unit_[index] == 0
                    && !(inline_short && this.graph_.short_return[index] != 0)
                {
                    this.copy_unit_[index] = 1;
                    vector::push(&mut work, s)?;
                }
                Ok(())
            };
            if last.fixup == Fixup::Block && conditional(last.op) {
                enter(self, self.target_block(last.target), false)?;
            }
            if last.fixup == Fixup::Block && last.op == Op::B {
                enter(self, self.target_block(last.target), true)?;
            }
            if self.falls_[b as usize] != 0 {
                enter(self, b + 1, true)?;
            }
        }
        self.items_.clear();
        let mut placed = Vec::<u8>::new();
        vector::resize(&mut placed, blocks, 0)?;
        let mut framed_placed = Vec::<u8>::new();
        vector::resize(&mut framed_placed, blocks, 0)?;
        let mut prologue_placed = Vec::<u8>::new();
        vector::resize(&mut prologue_placed, self.region_.exits.len(), 0)?;

        // Follow a fallthrough exit with its prologue, and any framed run
        // whose only fallthrough predecessor is the frameless block.
        let mut after = |this: &mut Self, b: usize| -> Result<bool, BadAlloc> {
            let s = b + 1;
            if this.falls_[b] == 0
                || s >= blocks
                || this.region_.region[s] != 0
                || this.region_.copied[s] != 0
                || this.exit_of_[s] == kNoId
                || prologue_placed[this.exit_of_[s] as usize] != 0
            {
                return Ok(false);
            }
            let exit = this.exit_of_[s];
            prologue_placed[exit as usize] = 1;
            vector::push(
                &mut this.items_,
                Item {
                    kind: Kind::Prologue,
                    index: exit,
                },
            )?;
            let mut f = s;
            while this.region_.region[b] != 0 && framed_placed[f] == 0 {
                framed_placed[f] = 1;
                vector::push(
                    &mut this.items_,
                    Item {
                        kind: Kind::Framed,
                        index: f as u32,
                    },
                )?;
                if this.falls_[f] == 0 {
                    break;
                }
                f += 1;
            }
            Ok(true)
        };
        // Keep a conditional branch's copy next to it when the other path
        // goes to a prologue copy or a short return.
        let follow = |this: &mut Self,
                      mut b: usize,
                      placed: &mut [u8],
                      after: &mut dyn FnMut(&mut Self, usize) -> Result<bool, BadAlloc>|
         -> Result<(), BadAlloc> {
            loop {
                let last = &this.f_.code[(this.end_[b] - 1) as usize];
                if last.fixup != Fixup::Block || !conditional(last.op) {
                    return Ok(());
                }
                let s = this.target_block(last.target) as usize;
                let next = b + 1;
                if this.copy_unit_[s] == 0
                    || placed[s] != 0
                    || this.region_.region[next] != 0
                    || (this.region_.copied[next] != 0 && this.graph_.short_return[next] == 0)
                {
                    return Ok(());
                }
                placed[s] = 1;
                vector::push(
                    &mut this.items_,
                    Item {
                        kind: Kind::Copy,
                        index: s as u32,
                    },
                )?;
                if after(this, s)? {
                    return Ok(());
                }
                b = s;
            }
        };
        let mut chain = |this: &mut Self,
                         mut b: usize,
                         placed: &mut [u8]|
         -> Result<(), BadAlloc> {
            while !after(this, b)? {
                let s = b + 1;
                if this.falls_[b] == 0 || s >= blocks || this.copy_unit_[s] == 0 || placed[s] != 0 {
                    follow(this, b, placed, &mut after)?;
                    return Ok(());
                }
                placed[s] = 1;
                vector::push(
                    &mut this.items_,
                    Item {
                        kind: Kind::Copy,
                        index: s as u32,
                    },
                )?;
                b = s;
            }
            Ok(())
        };
        for b in 0..blocks {
            if self.region_.region[b] != 0 {
                vector::push(
                    &mut self.items_,
                    Item {
                        kind: Kind::Region,
                        index: b as u32,
                    },
                )?;
                chain(self, b, &mut placed)?;
            }
        }
        for b in 0..blocks {
            if self.copy_unit_[b] != 0 && placed[b] == 0 {
                placed[b] = 1;
                vector::push(
                    &mut self.items_,
                    Item {
                        kind: Kind::Copy,
                        index: b as u32,
                    },
                )?;
                chain(self, b, &mut placed)?;
            }
        }
        vector::assign(&mut self.prologue_before_, self.region_.exits.len(), 0)?;
        let mut previous = kNoId;
        for (b, framed_placed_entry) in framed_placed[..blocks].iter().enumerate() {
            if self.region_.region[b] != 0 || *framed_placed_entry != 0 {
                continue;
            }
            if self.exit_of_[b] != kNoId {
                self.prologue_before_[self.exit_of_[b] as usize] =
                    u8::from(previous == kNoId || self.falls_[previous as usize] == 0);
            }
            previous = b as u32;
        }
        for (e, prologue_placed_entry) in prologue_placed[..self.region_.exits.len()]
            .iter()
            .enumerate()
        {
            if self.prologue_before_[e] == 0 && *prologue_placed_entry == 0 {
                vector::push(
                    &mut self.items_,
                    Item {
                        kind: Kind::Prologue,
                        index: e as u32,
                    },
                )?;
            }
        }
        for (b, framed_placed_entry) in framed_placed[..blocks].iter().enumerate() {
            if self.region_.region[b] != 0 || *framed_placed_entry != 0 {
                continue;
            }
            let exit = self.exit_of_[b];
            if exit != kNoId
                && self.prologue_before_[exit as usize] != 0
                && prologue_placed[exit as usize] == 0
            {
                vector::push(
                    &mut self.items_,
                    Item {
                        kind: Kind::Prologue,
                        index: exit,
                    },
                )?;
            }
            vector::push(
                &mut self.items_,
                Item {
                    kind: Kind::Framed,
                    index: b as u32,
                },
            )?;
        }
        Ok(())
    }

    fn label_for(&mut self, kind: Kind, index: u32) -> Result<u32, BadAlloc> {
        let i = index as usize;
        let slot = if kind == Kind::Copy {
            &mut self.copy_label_[i]
        } else if kind == Kind::Prologue {
            &mut self.prologue_label_[i]
        } else {
            &mut self.start_label_[i]
        };
        if *slot == kNoId {
            *slot = (self.f_.labels.len() + self.homes_.len()) as u32;
            vector::push(
                &mut self.homes_,
                Item {
                    kind: if kind == Kind::Region {
                        Kind::Framed
                    } else {
                        kind
                    },
                    index,
                },
            )?;
        }
        Ok(*slot)
    }

    fn jump_to(&mut self, label: u32) -> Result<(), BadAlloc> {
        vector::push(
            &mut self.code_,
            Instruction {
                op: Op::B,
                rd: 0,
                rn: 0,
                rm: 0,
                field: 0,
                fixup: Fixup::Block,
                preserve_fenv: false,
                target: label,
                addend: 0,
            },
        )?;
        self.straight_ = self.code_.len() as u32;
        Ok(())
    }

    fn frameless_target(&mut self, label: u32) -> Result<u32, BadAlloc> {
        let s = self.target_block(label);
        if self.region_.region[s as usize] != 0 {
            return Ok(label);
        }
        if self.region_.copied[s as usize] != 0 {
            return self.label_for(Kind::Copy, s);
        }
        self.label_for(Kind::Prologue, self.exit_of_[s as usize])
    }

    fn frameless_transfer(&mut self, s: u32, at: usize) -> Result<(), BadAlloc> {
        let i = s as usize;
        if self.region_.region[i] != 0 && self.next_is(at, Kind::Region, s) {
            return Ok(());
        }
        if (self.region_.region[i] != 0 || self.region_.copied[i] != 0)
            && self.graph_.short_return[i] != 0
        {
            self.emit_frameless(s, at)?;
        } else if self.region_.region[i] != 0 {
            let label = self.label_for(Kind::Region, s)?;
            self.jump_to(label)?;
        } else if self.region_.copied[i] != 0 {
            if !self.next_is(at, Kind::Copy, s) {
                let label = self.label_for(Kind::Copy, s)?;
                self.jump_to(label)?;
            }
        } else if !self.next_is(at, Kind::Prologue, self.exit_of_[i]) {
            let label = self.label_for(Kind::Prologue, self.exit_of_[i])?;
            self.jump_to(label)?;
        }
        Ok(())
    }

    fn emit_frameless(&mut self, b: u32, at: usize) -> Result<(), BadAlloc> {
        let i = b as usize;
        for pc in self.first_[i]..self.end_[i] {
            if self.epilogue_[pc as usize] != 0 {
                continue;
            }
            let mut ins = self.f_.code[pc as usize];
            if b == 0 && self.sunk_at_[pc as usize] != kNoId {
                continue;
            }
            if pc + 1 == self.end_[i] && ins.op == Op::B && ins.fixup == Fixup::Block {
                self.frameless_transfer(self.target_block(ins.target), at)?;
                return Ok(());
            }
            rename(&mut ins, &self.rename_);
            if ins.fixup == Fixup::Block {
                ins.target = self.frameless_target(ins.target)?;
            }
            if is_move(&ins) && ins.rd == ins.rm {
                continue;
            }
            vector::push(&mut self.code_, ins)?;
            if ins.op == Op::Ret {
                fold_return(
                    &mut self.code_,
                    self.straight_ as usize,
                    self.frame_.returned,
                )?;
            }
            if ends_block(&ins) {
                self.straight_ = self.code_.len() as u32;
            }
        }
        if self.falls_[i] != 0 {
            self.frameless_transfer(b + 1, at)?;
        }
        Ok(())
    }

    fn emit_prologue(&mut self, exit: u32, at: usize) -> Result<(), BadAlloc> {
        self.set_state(false)?;
        let base = (4 * self.code_.len()) as u32;
        self.prologue_placed_[exit as usize] = self.code_.len() as u32;
        vector::insert_copy(&mut self.code_, &self.f_.code[..self.p_ as usize])?;
        for e in 0..self.frame_.prologue_events as usize {
            let mut event = self.f_.frame_events[e];
            event.pc = event.pc.wrapping_add(base);
            vector::push(&mut self.events_, event)?;
        }
        for &(saved, source) in &self.copies_ {
            vector::push(
                &mut self.code_,
                Instruction {
                    op: Op::Orr,
                    rd: saved,
                    rn: 31,
                    rm: source,
                    field: 0,
                    fixup: Fixup::None,
                    preserve_fenv: false,
                    target: 0,
                    addend: 0,
                },
            )?;
        }
        for store in &self.sunk_ {
            vector::push(&mut self.code_, self.f_.code[store.pc as usize])?;
        }
        self.framed_state_ = true;
        let s = self.region_.exits[exit as usize];
        if !self.next_is(at, Kind::Framed, s) {
            let label = self.label_for(Kind::Framed, s)?;
            self.jump_to(label)?;
        }
        self.straight_ = self.code_.len() as u32;
        Ok(())
    }

    fn emit_framed(&mut self, b: u32, at: usize) -> Result<(), BadAlloc> {
        self.set_state(true)?;
        let i = b as usize;
        let base = self.code_.len() as u32;
        self.placed_[i] = base;
        let first = self.first_[i];
        let end = self.end_[i] as usize;
        vector::insert_copy(&mut self.code_, &self.f_.code[first as usize..end])?;
        let owner = self.terminal_owner_[end - 1];
        if owner != kNoId {
            let epilogue = self.frame_.epilogues[owner as usize];
            for e in epilogue.first_event..epilogue.end_event {
                let mut event = self.f_.frame_events[e as usize];
                event.pc = event.pc.wrapping_sub(4 * first).wrapping_add(4 * base);
                vector::push(&mut self.events_, event)?;
            }
        }
        self.framed_state_ = true;
        if self.falls_[i] != 0 && !self.next_is(at, Kind::Framed, b + 1) {
            let label = self.label_for(Kind::Framed, b + 1)?;
            self.jump_to(label)?;
        }
        self.straight_ = self.code_.len() as u32;
        Ok(())
    }

    // Restate the CIE or the prologue's unwind rules at a state change.
    fn set_state(&mut self, framed: bool) -> Result<(), BadAlloc> {
        if self.framed_state_ == framed {
            return Ok(());
        }
        let pc = (4 * self.code_.len()) as u32;
        if !framed {
            vector::push(
                &mut self.events_,
                FrameEvent {
                    pc,
                    rule: FrameRule::Offset,
                    reg: 31,
                    offset: 0,
                },
            )?;
        }
        for e in 0..self.frame_.prologue_events as usize {
            let event = self.f_.frame_events[e];
            if framed {
                vector::push(&mut self.events_, FrameEvent { pc, ..event })?;
            } else if event.rule == FrameRule::Save {
                vector::push(
                    &mut self.events_,
                    FrameEvent {
                        pc,
                        rule: FrameRule::Restore,
                        reg: event.reg,
                        offset: 0,
                    },
                )?;
            }
        }
        self.framed_state_ = framed;
        Ok(())
    }

    fn finish(&mut self) -> Result<bool, BadAlloc> {
        let size = self.code_.len() as u32;
        if size >= (1 << 18) {
            return Ok(false);
        }
        let mut labels = Vec::new();
        vector::resize(&mut labels, self.f_.labels.len() + self.homes_.len(), kNoId)?;
        for (label, &pc) in self.f_.labels.iter().enumerate() {
            labels[label] = if pc == kNoId {
                pc
            } else if pc == self.n_ {
                size
            } else {
                self.placed_[self.block_of_[pc as usize] as usize]
            };
        }
        for (k, home) in self.homes_.iter().enumerate() {
            let i = home.index as usize;
            labels[self.f_.labels.len() + k] = if home.kind == Kind::Copy {
                self.copy_placed_[i]
            } else if home.kind == Kind::Prologue {
                self.prologue_placed_[i]
            } else {
                self.placed_[i]
            };
        }
        for pc in 0..size {
            let ins = &self.code_[pc as usize];
            if ins.fixup != Fixup::Block {
                continue;
            }
            let target = ins.target as usize;
            if target >= labels.len() || labels[target] == kNoId {
                return Ok(false);
            }
            let words = i64::from(labels[target]) - i64::from(pc);
            let limit = if ins.op == Op::B {
                1 << 25
            } else if matches!(ins.op, Op::Tbz | Op::Tbnz) {
                1 << 13
            } else {
                1 << 18
            };
            if words < -limit || words >= limit {
                return Ok(false);
            }
        }
        self.f_.code = std::mem::take(&mut self.code_);
        self.f_.labels = labels;
        self.f_.frame_events = std::mem::take(&mut self.events_);
        Ok(true)
    }

    fn run(&mut self) -> Result<bool, BadAlloc> {
        if self.p_ == 0
            || self.p_ >= self.n_
            || self.n_ >= (1 << 18)
            || !self.mark_epilogues()?
            || !self.build_blocks()?
        {
            return Ok(false);
        }
        self.find_sunk()?;
        self.classify();
        framed_blocks(&self.graph_, &mut self.framed_)?;
        if self.framed_[0] != 0 {
            return Ok(false);
        }
        if !self.plan(ShrinkPlan::Wide, 0)?
            && !self.plan(ShrinkPlan::Narrow, 0)?
            && !self.plan(ShrinkPlan::Minimal, kMinimalCopyBudgets[0])?
            && !self.plan(ShrinkPlan::Minimal, kMinimalCopyBudgets[1])?
            && !self.plan(ShrinkPlan::Minimal, kMinimalCopyBudgets[2])?
        {
            return Ok(false);
        }
        self.order_items()?;
        let blocks = self.first_.len();
        vector::assign(&mut self.start_label_, blocks, kNoId)?;
        vector::assign(&mut self.copy_label_, blocks, kNoId)?;
        vector::assign(&mut self.prologue_label_, self.region_.exits.len(), kNoId)?;
        vector::assign(&mut self.placed_, blocks, kNoId)?;
        vector::assign(&mut self.copy_placed_, blocks, kNoId)?;
        vector::assign(&mut self.prologue_placed_, self.region_.exits.len(), kNoId)?;
        for at in 0..self.items_.len() {
            let item = self.items_[at];
            if item.kind == Kind::Region || item.kind == Kind::Copy {
                self.set_state(false)?;
                let placed = if item.kind == Kind::Region {
                    &mut self.placed_
                } else {
                    &mut self.copy_placed_
                };
                placed[item.index as usize] = self.code_.len() as u32;
                self.straight_ = self.code_.len() as u32;
                self.emit_frameless(item.index, at)?;
            } else if item.kind == Kind::Prologue {
                self.emit_prologue(item.index, at)?;
            } else {
                self.emit_framed(item.index, at)?;
            }
        }
        self.finish()
    }
}

pub fn shrink_wrap(function: &mut Function, frame: &FrameCode) -> Result<bool, BadAlloc> {
    Wrapper::new(function, frame).run()
}

pub fn general_operands(ins: &Instruction, uses: &mut u32, defs: &mut u32) -> bool {
    let mut ops = Operands::default();
    *defs = 0;
    *uses = 0;
    if ins.fixup == Fixup::Call || ins.fixup == Fixup::Resume || !operands(ins, &mut ops) {
        return false;
    }
    for op in &ops.list[..ops.count] {
        let reg = reg_of(ins, op.field);
        let bit = if reg < 31 {
            1 << reg
        } else if op.sp {
            1 << 31
        } else {
            0
        };
        if op.use_ {
            *uses |= bit;
        }
        if op.def {
            *defs |= bit;
        }
    }
    true
}

pub fn rename_reads(ins: &mut Instruction, from: u32, to: u32) -> bool {
    let mut ops = Operands::default();
    if from >= 31
        || to >= 31
        || ins.fixup == Fixup::Call
        || ins.fixup == Fixup::Resume
        || !operands(ins, &mut ops)
    {
        return false;
    }
    let mut read = false;
    for op in &ops.list[..ops.count] {
        if reg_of(ins, op.field) == from {
            if op.def && op.use_ {
                return false;
            }
            read |= op.use_;
        }
    }
    if !read {
        return false;
    }
    let mut renamed = *ins;
    for op in &ops.list[..ops.count] {
        if op.use_ && reg_of(ins, op.field) == from {
            set_reg(&mut renamed, op.field, to);
        }
    }
    *ins = renamed;
    true
}
