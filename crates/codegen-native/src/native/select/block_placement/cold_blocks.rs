use super::lowir_instruction_h::kNoId;
use super::lowir_types_h::TypeKind;
use super::mir_facts_h::simple_inst;
use super::mir_h::*;
use crate::compat::indexed::{IndexSpace, OwnedCsr};
use crate::compat::{BadAlloc, algorithm, sort, vector};

const kNone: u32 = 0xffffffff;
const kColdTarget: u32 = 20;
const kBackEdge: u32 = 880;
// A loop is left on about one pass in five: the lists a program walks are
// short, and a larger share for the exit keeps what follows a loop in line.
const kLoopExit: u32 = 200;
const kEqualTaken: u32 = 450;
const kCallTaken: u32 = 300;
const kReturnTaken: u32 = 350;
const kNegativeTaken: u32 = 300;
const kMemoryZeroTaken: u32 = 700;
// A flag or a tag byte is zero four times in five.
const kByteZeroTaken: u32 = 800;
const kNanTaken: u32 = 30;
const kLoopEntered: u32 = 700;
const kBitClearTaken: u32 = 850;
// One arm of a test against a nonzero constant: a tag has several values,
// and the tests of a chain each take their arm about one time in seven.
const kConstantEqualTaken: u32 = 150;
const kStepEqualTaken: u32 = kLoopExit;
const kRangeValues: i64 = 8;
const kLevelFrequency: u64 = 8;

fn terminator(inst: &Inst) -> bool {
    match inst.opcode() {
        Op::Jmp
        | Op::Ret
        | Op::FRet
        | Op::Trap
        | Op::Throw
        | Op::Resume
        | Op::JumpTable
        | Op::IndirectJump
        | Op::Exit
        | Op::WideCmpBranch => true,
        Op::Call => inst.flags & MF_NORETURN.0 != 0,
        _ => false,
    }
}
fn cold_inst(inst: &Inst) -> bool {
    let op = inst.opcode();
    op == Op::Trap
        || op == Op::Throw
        || op == Op::Resume
        || (op == Op::Call && inst.flags & (MF_NORETURN.0 | MF_COLD.0) != 0)
}
struct Placement<'a> {
    f_: &'a mut Function,
    n_: u32,
    succ_: OwnedCsr,
    pred_: OwnedCsr,
    two_way_: Vec<u8>,
    chain_: Vec<u8>,
    back_: Vec<u8>,
    cold_: Vec<u8>,
    depth_: Vec<u32>,
    inner_: Vec<u32>,
    loops_: Vec<Vec<u32>>,
    finished_: Vec<u32>,
    header_: Vec<u8>,
    headed_: Vec<u32>,
    twice_: bool,
}
impl<'a> Placement<'a> {
    fn new(f: &'a mut Function) -> Self {
        let n = f.blocks.len() as u32;
        Self {
            f_: f,
            n_: n,
            succ_: OwnedCsr::new(),
            pred_: OwnedCsr::new(),
            two_way_: Vec::new(),
            chain_: Vec::new(),
            back_: Vec::new(),
            cold_: Vec::new(),
            depth_: Vec::new(),
            inner_: Vec::new(),
            loops_: Vec::new(),
            finished_: Vec::new(),
            header_: Vec::new(),
            headed_: Vec::new(),
            twice_: false,
        }
    }
    fn successors(&mut self) -> Result<bool, BadAlloc> {
        let n = self.n_ as usize;
        crate::compat::cpp_try!(self.succ_.assign_offsets_zero(n));
        self.succ_.clear_targets();
        crate::compat::cpp_try!(vector::assign(&mut self.two_way_, n, 0));
        vector::assign(&mut self.chain_, n, 0)?;
        IndexSpace::with(n, |blks| -> Result<bool, BadAlloc> {
            let blocks = blks.slice(&self.f_.blocks);
            let insts: &[Inst] = &self.f_.insts;
            let jump_targets: &[u32] = &self.f_.jump_targets;
            let mut two_way = blks.slice_mut(&mut self.two_way_);
            let mut chain = blks.slice_mut(&mut self.chain_);
            let mut seq = self.succ_.begin_sequential(blks, blks);
            for b in blks.iter() {
                let block = &blocks[b];
                if block.count == 0 {
                    return Ok(false);
                }
                let last_inst =
                    &insts[block.first.wrapping_add(block.count).wrapping_sub(1) as usize];
                if !terminator(last_inst) {
                    return Ok(false);
                }
                seq.begin_row(b);
                let block_first = seq.targets_slice().len() as u32;
                let mut branches = 0u32;
                let mut conditional = 0u32;
                let (run_first, run_past) = (block.first, block.first.wrapping_add(block.count));
                let run: &[Inst] = if run_first < run_past {
                    &insts[run_first as usize..run_past as usize]
                } else {
                    &[]
                };
                for inst in run {
                    let op = inst.opcode();
                    if op == Op::Jcc || op == Op::Jmp {
                        conditional += u32::from(op == Op::Jcc);
                        branches = branches.wrapping_add(1);
                        if inst.ops[0].kind == OperandKind::Label {
                            let Some(target) = blks.get(inst.ops[0].symbol) else {
                                return Ok(false);
                            };
                            crate::compat::cpp_try!(seq.push(target));
                        }
                    } else if op == Op::WideCmpBranch {
                        branches = branches.wrapping_add(1);
                        let Some(t0) = blks.get(inst.ops[2].symbol) else {
                            return Ok(false);
                        };
                        crate::compat::cpp_try!(seq.push(t0));
                        let Some(t1) = blks.get(inst.aux) else {
                            return Ok(false);
                        };
                        crate::compat::cpp_try!(seq.push(t1));
                    } else if op == Op::JumpTable || op == Op::IndirectJump {
                        branches = branches.wrapping_add(1);
                        for k in inst.aux..inst.aux.wrapping_add(inst.aux2) {
                            let Some(target) = blks.get(jump_targets[k as usize]) else {
                                return Ok(false);
                            };
                            crate::compat::cpp_try!(seq.push(target));
                        }
                    }
                }
                let targets = seq.targets_slice();
                let count = (targets.len() as u32).wrapping_sub(block_first);
                let last_is_jmp = last_inst.opcode() == Op::Jmp;
                two_way[b] = u8::from(
                    branches == 2
                        && count == 2
                        && block.count >= 2
                        && last_is_jmp
                        && insts[block.first.wrapping_add(block.count).wrapping_sub(2) as usize]
                            .opcode()
                            == Op::Jcc
                        && targets[block_first as usize]
                            != targets[block_first.wrapping_add(1) as usize],
                );
                chain[b] = u8::from(
                    branches >= 3
                        && count == branches
                        && conditional + 1 == branches
                        && last_is_jmp,
                );
            }
            seq.finish();
            Ok(true)
        })
    }
    fn find_cold(&mut self) -> Result<(), BadAlloc> {
        let n = self.n_ as usize;
        crate::compat::cpp_try!(vector::assign(&mut self.cold_, n, 0));
        IndexSpace::with(n, |blks| {
            let blocks = blks.slice(&self.f_.blocks);
            let insts: &[Inst] = &self.f_.insts;
            let succ = self.succ_.bind(blks, blks);
            let mut cold = blks.slice_mut(&mut self.cold_);
            for b in blks.iter() {
                let block = &blocks[b];
                let mut is_cold = u8::from(block.landing);
                let past = block.first.wrapping_add(block.count);
                let run: &[Inst] = if block.first < past {
                    &insts[block.first as usize..past as usize]
                } else {
                    &[]
                };
                for inst in run {
                    if is_cold != 0 {
                        break;
                    }
                    is_cold = u8::from(cold_inst(inst));
                }
                cold[b] = is_cold;
            }
            let mut changed = true;
            while changed {
                changed = false;
                for b in blks.iter().rev() {
                    let row = succ.row(b);
                    if cold[b] != 0 || row.is_empty() {
                        continue;
                    }
                    let mut all = true;
                    for &s in row {
                        if cold[s] == 0 {
                            all = false;
                            break;
                        }
                    }
                    if all {
                        cold[b] = 1;
                        changed = true;
                    }
                }
            }
        });
        Ok(())
    }
    fn find_loops(&mut self) -> Result<(), BadAlloc> {
        let n = self.n_ as usize;
        crate::compat::cpp_try!(vector::assign(&mut self.back_, self.succ_.len(), 0));
        self.finished_.clear();
        let mut state_buf = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut state_buf, n, 0u8));
        let mut stack_buf: Vec<(u32, u32)> = Vec::new();
        let mut fill = Vec::new();
        let mut mark_buf = Vec::new();
        let mut work_buf = Vec::new();
        IndexSpace::with(n, |blks| -> Result<(), BadAlloc> {
            {
                let entry = blks.expect(0);
                let mut state = blks.slice_mut(&mut state_buf);
                let mut finished = blks.bounded_vec(&mut self.finished_);
                self.succ_
                    .bind_edges(blks, blks, |edges, succ| -> Result<(), BadAlloc> {
                        let mut back = edges.slice_mut(&mut self.back_);
                        let mut stack = crate::compat::cpp_try!(blks.bounded_pair_vec_with_one(
                            &mut stack_buf,
                            entry,
                            succ.row_start(entry),
                        ));
                        state[entry] = 1;
                        while let Some((u, next_edge)) = stack.last_mut() {
                            if *next_edge == succ.row_end(u) {
                                state[u] = 2;
                                crate::compat::cpp_try!(finished.push(u));
                                stack.pop();
                                continue;
                            }
                            let k = *next_edge;
                            *next_edge = k.wrapping_add(1);
                            let e = edges.expect(k);
                            let t = succ.target(e);
                            if state[t] == 1 {
                                back[e] = 1;
                            } else if state[t] == 0 {
                                state[t] = 1;
                                crate::compat::cpp_try!(stack.push(t, succ.row_start(t)));
                            }
                        }
                        Ok(())
                    })?;
            }
            crate::compat::cpp_try!(self.pred_.build_transpose(&self.succ_, &mut fill));
            crate::compat::cpp_try!(vector::assign(&mut self.depth_, n, 0));
            crate::compat::cpp_try!(vector::assign(&mut self.inner_, n, kNone));
            crate::compat::cpp_try!(vector::assign(&mut self.header_, n, 0));
            self.loops_.clear();
            self.twice_ = false;
            vector::assign(&mut self.headed_, n, kNone)?;
            crate::compat::cpp_try!(vector::resize(&mut mark_buf, n, kNone));
            let pred = self.pred_.bind(blks, blks);
            let state = blks.slice(&state_buf);
            let mut mark = blks.slice_mut(&mut mark_buf);
            let mut header_loop = blks.slice_mut(&mut self.headed_);
            let mut header = blks.slice_mut(&mut self.header_);
            let mut work = blks.bounded_vec(&mut work_buf);
            let loops = &mut self.loops_;
            self.succ_
                .bind_edges(blks, blks, |edges, succ| -> Result<(), BadAlloc> {
                    let back = edges.slice(&self.back_);
                    for b in blks.iter() {
                        for e in succ.row_edges(b) {
                            if back[e] == 0 {
                                continue;
                            }
                            let h = succ.target(e);
                            let l = if header_loop[h] == kNone {
                                let new_l = loops.len() as u32;
                                header_loop[h] = new_l;
                                let mut members = Vec::new();
                                crate::compat::cpp_try!(vector::resize(&mut members, 1, h.raw()));
                                crate::compat::cpp_try!(vector::push(loops, members));
                                header[h] = 1;
                                new_l
                            } else {
                                header_loop[h]
                            };
                            mark[h] = l;
                            if mark[b] != l {
                                mark[b] = l;
                                crate::compat::cpp_try!(vector::push(
                                    &mut loops[l as usize],
                                    b.raw(),
                                ));
                                crate::compat::cpp_try!(work.push(b));
                            }
                            while let Some(x) = work.pop() {
                                for &y in pred.row(x) {
                                    if state[y] != 0 && mark[y] != l {
                                        mark[y] = l;
                                        crate::compat::cpp_try!(vector::push(
                                            &mut loops[l as usize],
                                            y.raw(),
                                        ));
                                        crate::compat::cpp_try!(work.push(y));
                                    }
                                }
                            }
                        }
                    }
                    Ok(())
                })?;
            let succ = self.succ_.bind(blks, blks);
            let mut depth = blks.slice_mut(&mut self.depth_);
            let mut inner = blks.slice_mut(&mut self.inner_);
            for l in 0..loops.len() as u32 {
                let members = &mut loops[l as usize];
                let hdr = members[0];
                sort::sort(members, |x, y| x < y);
                members.dedup();
                if members[0] == 0 {
                    let hdr_idx = blks.expect(hdr);
                    header[hdr_idx] = 2;
                    self.twice_ = true;
                    let member = kNone.wrapping_sub(1).wrapping_sub(2 * l);
                    let reached = member - 1;
                    for &b_raw in members.iter() {
                        mark[blks.expect(b_raw)] = member;
                    }
                    let mut cycle = Vec::new();
                    vector::resize(&mut cycle, 1, hdr)?;
                    mark[hdr_idx] = reached;
                    let mut i = 0usize;
                    while i < cycle.len() {
                        let cur = blks.expect(cycle[i]);
                        for &b in succ.row(cur) {
                            if mark[b] == member {
                                mark[b] = reached;
                                vector::push(&mut cycle, b.raw())?;
                            }
                        }
                        i += 1;
                    }
                    sort::sort(&mut cycle, |x, y| x < y);
                    std::mem::swap(members, &mut cycle);
                    continue;
                }
                let length = loops[l as usize].len();
                for j in 0..length {
                    let b = blks.expect(loops[l as usize][j]);
                    depth[b] = depth[b].wrapping_add(1);
                    if inner[b] == kNone || loops[inner[b] as usize].len() > length {
                        inner[b] = l;
                    }
                }
            }
            Ok(())
        })
    }
    fn taken(&self, b: u32) -> u32 {
        let k = self.succ_.offsets()[b as usize] as usize;
        let pair = &self.succ_.targets()[k..][..2];
        let t = pair[0];
        let f = pair[1];
        if self.cold_[t as usize] != self.cold_[f as usize] {
            return if self.cold_[t as usize] != 0 {
                kColdTarget
            } else {
                1000 - kColdTarget
            };
        }
        let hinted = &self.f_.blocks[b as usize];
        let probability = self.f_.insts[(hinted.first + hinted.count - 2) as usize].aux;
        if probability > 0 && probability < 1000 {
            return probability;
        }
        if self.back_[k] != self.back_[k + 1] {
            let header = if self.back_[k] != 0 { t } else { f };
            let other = if self.back_[k] != 0 { f } else { t };
            let members = &self.loops_[self.headed_[header as usize] as usize];
            if !algorithm::binary_search(members, &other) {
                return if self.back_[k] != 0 {
                    kBackEdge
                } else {
                    1000 - kBackEdge
                };
            }
        }
        if self.inner_[b as usize] != kNone {
            let members = &self.loops_[self.inner_[b as usize] as usize];
            let te = !algorithm::binary_search(members, &t);
            let fe = !algorithm::binary_search(members, &f);
            if te != fe {
                return if te { kLoopExit } else { 1000 - kLoopExit };
            }
        }
        let enters = |header: u32, other: u32| {
            if self.header_[header as usize] != 1 || self.inner_[header as usize] == kNone {
                return false;
            }
            let members = &self.loops_[self.inner_[header as usize] as usize];
            !algorithm::binary_search(members, &b) && !algorithm::binary_search(members, &other)
        };
        let te = enters(t, f);
        let fe = enters(f, t);
        if te != fe {
            return if te {
                kLoopEntered
            } else {
                1000 - kLoopEntered
            };
        }
        let block = &self.f_.blocks[b as usize];
        let at = block.first + block.count - 2;
        let cond = Cond(self.f_.insts[at as usize].sub);
        if (cond == CC_P || cond == CC_NP)
            && block.count >= 3
            && self.f_.insts[(at - 1) as usize].opcode() == Op::FCmp
        {
            return if cond == CC_P {
                kNanTaken
            } else {
                1000 - kNanTaken
            };
        }
        // A call on one side says little of a branch: after inlining, the
        // calls that remain are the work of either side, and the guess is
        // right about two times in three.  That does not pay for a side that
        // falls into the join it guards, which goes out of line only when it
        // runs under one time in three.  It decides between two sides that
        // rejoin at once: one of them jumps past the other whichever way they
        // lie, and the side that calls is the one to jump.  (A block that is
        // only its jump is no side: it goes away, and the test reaches the
        // join itself.)
        let side = |s: u32| {
            if self.pred_.row_len(s) != 1
                || self.succ_.row_len(s) != 1
                || self.f_.blocks[s as usize].count < 2
            {
                return kNone;
            }
            self.succ_.targets()[self.succ_.offsets()[s as usize] as usize]
        };
        let join = side(t);
        if join != kNone && join == side(f) && join != b {
            let calls = |s: u32| {
                let sb = &self.f_.blocks[s as usize];
                self.f_.insts[sb.first as usize..(sb.first + sb.count) as usize]
                    .iter()
                    .any(|inst| inst.opcode() == Op::Call)
            };
            let tc = calls(t);
            if tc != calls(f) {
                return if tc { kCallTaken } else { 1000 - kCallTaken };
            }
        }
        let returns = |s: u32| {
            let sb = &self.f_.blocks[s as usize];
            sb.count != 0 && self.f_.insts[(sb.first + sb.count - 1) as usize].opcode() == Op::Ret
        };
        let tr = returns(t);
        let fr = returns(f);
        if tr != fr {
            return if tr {
                kReturnTaken
            } else {
                1000 - kReturnTaken
            };
        }
        self.test_taken(block, at, self.inner_[b as usize] != kNone)
    }
    fn steps(&self, block: &Block, at: u32, r: Reg) -> bool {
        for i in (block.first..at).rev() {
            let inst = &self.f_.insts[i as usize];
            if !simple_inst(inst) {
                return false;
            }
            let op = inst.opcode();
            let writes =
                op != Op::Cmp && op != Op::Test && op != Op::Bt && op != Op::Store && op != Op::Nop;
            if !writes || !inst.ops[0].is_reg() || inst.ops[0].reg != r {
                continue;
            }
            if op == Op::Add || op == Op::Sub {
                return inst.ops[1].kind == OperandKind::Imm && inst.ops[1].imm != 0;
            }
            let address = &inst.ops[1];
            return op == Op::Lea
                && address.kind == OperandKind::Mem
                && address.reg == r
                && address.index == kNoReg
                && address.symbol == kNoId
                && address.disp != 0;
        }
        false
    }
    fn test_taken(&self, block: &Block, at: u32, looped: bool) -> u32 {
        {
            let cond = Cond(self.f_.insts[at as usize].sub);
            let mut set = at;
            while set > block.first && self.f_.insts[(set - 1) as usize].opcode() == Op::Jcc {
                set -= 1;
            }
            let tested = set > block.first;
            if tested
                && (cond == CC_P || cond == CC_NP)
                && self.f_.insts[(set - 1) as usize].opcode() == Op::FCmp
            {
                return if cond == CC_P {
                    kNanTaken
                } else {
                    1000 - kNanTaken
                };
            }
            if (cond == CC_L || cond == CC_S || cond == CC_GE || cond == CC_NS) && tested {
                let test = &self.f_.insts[(set - 1) as usize];
                let op = test.opcode();
                let zero_test = test.ops[0].kind == OperandKind::Reg
                    && ((op == Op::Test
                        && test.ops[1].kind == OperandKind::Reg
                        && test.ops[1].reg == test.ops[0].reg)
                        || (op == Op::Cmp
                            && test.ops[1].kind == OperandKind::Imm
                            && test.ops[1].imm == 0));
                if zero_test {
                    return if cond == CC_L || cond == CC_S {
                        kNegativeTaken
                    } else {
                        1000 - kNegativeTaken
                    };
                }
            }
            if (cond == CC_E || cond == CC_NE) && tested && looped {
                let test = &self.f_.insts[(set - 1) as usize];
                let op = test.opcode();
                let stepped =
                    |operand: &Operand| operand.is_reg() && self.steps(block, set - 1, operand.reg);
                let mut step = false;
                if op == Op::Cmp {
                    step = stepped(&test.ops[0]) || stepped(&test.ops[1]);
                } else if op == Op::Test {
                    step = test.ops[0] == test.ops[1] && stepped(&test.ops[0]);
                } else if op == Op::Add || op == Op::Sub {
                    step = test.ops[0].is_reg()
                        && test.ops[1].kind == OperandKind::Imm
                        && test.ops[1].imm != 0;
                }
                if step {
                    return if cond == CC_E {
                        kStepEqualTaken
                    } else {
                        1000 - kStepEqualTaken
                    };
                }
            }
            if (cond == CC_E || cond == CC_NE) && tested {
                let test = &self.f_.insts[(set - 1) as usize];
                let op = test.opcode();
                if op == Op::Cmp
                    && test.ops[0].kind == OperandKind::Mem
                    && test.ops[0].index == kNoReg
                    && test.ops[1].kind == OperandKind::Imm
                    && test.ops[1].imm == 0
                {
                    return if cond == CC_E {
                        kMemoryZeroTaken
                    } else {
                        1000 - kMemoryZeroTaken
                    };
                }
                let byte = test.r#type == TypeKind::U8
                    || test.r#type == TypeKind::I8
                    || test.r#type == TypeKind::I1;
                let zero_test = test.ops[0].kind == OperandKind::Reg
                    && ((op == Op::Test
                        && test.ops[1].kind == OperandKind::Reg
                        && test.ops[1].reg == test.ops[0].reg)
                        || (op == Op::Cmp
                            && test.ops[1].kind == OperandKind::Imm
                            && test.ops[1].imm == 0));
                if byte && zero_test {
                    return if cond == CC_E {
                        kByteZeroTaken
                    } else {
                        1000 - kByteZeroTaken
                    };
                }
            }
            if tested {
                let test = &self.f_.insts[(set - 1) as usize];
                let op = test.opcode();
                let one_bit = test.ops[1].kind == OperandKind::Imm
                    && test.ops[1].imm > 0
                    && (test.ops[1].imm & (test.ops[1].imm - 1)) == 0;
                if op == Op::Test && one_bit && (cond == CC_E || cond == CC_NE) {
                    return if cond == CC_E {
                        kBitClearTaken
                    } else {
                        1000 - kBitClearTaken
                    };
                }
                if op == Op::Bt
                    && test.ops[1].kind == OperandKind::Imm
                    && (cond == CC_B || cond == CC_AE)
                {
                    return if cond == CC_AE {
                        kBitClearTaken
                    } else {
                        1000 - kBitClearTaken
                    };
                }
                if op == Op::Cmp
                    && test.ops[1].kind == OperandKind::Imm
                    && test.ops[1].imm != 0
                    && (cond == CC_E || cond == CC_NE)
                {
                    return if cond == CC_E {
                        kConstantEqualTaken
                    } else {
                        1000 - kConstantEqualTaken
                    };
                }
                let below = cond == CC_BE || cond == CC_B;
                if op == Op::Cmp
                    && test.ops[0].is_reg()
                    && test.ops[1].kind == OperandKind::Imm
                    && test.ops[1].imm >= 0
                    && test.ops[1].imm < kRangeValues
                    && (below || cond == CC_A || cond == CC_AE)
                    && set >= block.first + 2
                {
                    let base = &self.f_.insts[(set - 2) as usize];
                    if base.opcode() == Op::Lea
                        && base.ops[0].is_reg()
                        && base.ops[0].reg == test.ops[0].reg
                        && base.ops[1].kind == OperandKind::Mem
                        && base.ops[1].reg < 32
                        && base.ops[1].index == kNoReg
                        && base.ops[1].disp != 0
                    {
                        return if below {
                            kConstantEqualTaken
                        } else {
                            1000 - kConstantEqualTaken
                        };
                    }
                }
            }
            // Only the test for the least value reads the overflow flag.
            if cond == CC_E || cond == CC_O {
                return kEqualTaken;
            }
            if cond == CC_NE || cond == CC_NO {
                return 1000 - kEqualTaken;
            }
            500
        }
    }
    fn split(&self, b: u32, shares: &mut Vec<u32>) -> Result<(), BadAlloc> {
        let succ_first = self.succ_.offsets();
        let succs = self.succ_.targets();
        let first = succ_first[b as usize];
        let count = succ_first[(b + 1) as usize] - first;
        vector::assign(
            shares,
            count as usize,
            1000u32.checked_div(count).unwrap_or(0),
        )?;
        if self.two_way_[b as usize] != 0 {
            shares[0] = self.taken(b);
            shares[1] = 1000 - shares[0];
            return Ok(());
        }
        if self.chain_[b as usize] == 0 {
            return Ok(());
        }
        let block = &self.f_.blocks[b as usize];
        let members = if self.inner_[b as usize] != kNone {
            Some(&self.loops_[self.inner_[b as usize] as usize])
        } else {
            None
        };
        let mut left = 1000u32;
        let mut slot = 0usize;
        for i in block.first..block.first + block.count - 1 {
            let inst = &self.f_.insts[i as usize];
            if inst.opcode() != Op::Jcc {
                continue;
            }
            let s = succs[first as usize + slot];
            let mut p = if inst.aux > 0 && inst.aux < 1000 {
                inst.aux
            } else {
                self.test_taken(block, i, members.is_some())
            };
            if self.cold_[s as usize] != 0 {
                p = kColdTarget;
            } else if let Some(members) = members
                && !algorithm::binary_search(members, &s)
            {
                p = p.min(kLoopExit);
            }
            shares[slot] = left * p / 1000;
            left -= shares[slot];
            slot += 1;
        }
        shares[slot] = left;
        Ok(())
    }
    fn entered_twice(&self) -> bool {
        self.twice_
    }
    fn odds(&self, odds: &mut Vec<u16>) -> Result<(), BadAlloc> {
        vector::assign(odds, self.n_ as usize, 0)?;
        for b in 0..self.n_ {
            if self.two_way_[b as usize] != 0 {
                odds[b as usize] = self.taken(b) as u16;
            }
        }
        Ok(())
    }

    fn copyable_test(&self, b: u32) -> bool {
        let block = &self.f_.blocks[b as usize];
        if self.two_way_[b as usize] == 0 || block.landing || block.count > kCopyCap || self.f_.cold
        {
            return false;
        }
        let mut i = block.first;
        while i.wrapping_add(2) < block.first.wrapping_add(block.count) {
            match self.f_.insts[i as usize].opcode() {
                Op::Mov
                | Op::Load
                | Op::Lea
                | Op::Add
                | Op::Sub
                | Op::And
                | Op::Or
                | Op::Xor
                | Op::Shl
                | Op::Shr
                | Op::Sar
                | Op::Rol
                | Op::Ror
                | Op::Cmp
                | Op::Test
                | Op::Bt
                | Op::Movzx
                | Op::Sext
                | Op::Zext
                | Op::Nop => {}
                _ => return false,
            }
            i = i.wrapping_add(1);
        }
        true
    }

    fn frequencies(&mut self, frequency: &mut Vec<u64>, placing: bool) -> Result<bool, BadAlloc> {
        if self.n_ == 0 || !self.successors()? {
            return Ok(false);
        }
        self.find_cold()?;
        self.find_loops()?;
        self.spread(frequency, placing)?;
        Ok(true)
    }
    fn spread(&self, frequency: &mut Vec<u64>, placing: bool) -> Result<(), BadAlloc> {
        let n = self.n_ as usize;
        vector::assign(frequency, n, 0)?;
        let mut inflow_buf = Vec::new();
        vector::resize(&mut inflow_buf, n, 0u64)?;
        let mut shares = Vec::new();
        IndexSpace::with(n, |blks| -> Result<(), BadAlloc> {
            self.succ_
                .bind_edges(blks, blks, |edges, succ| -> Result<(), BadAlloc> {
                    let back = edges.slice(&self.back_);
                    let header = blks.slice(&self.header_);
                    let mut freq = blks.slice_mut(frequency);
                    let mut inflow = blks.slice_mut(&mut inflow_buf);
                    let finished = blks.validate_slice(&self.finished_);
                    inflow[blks.expect(0)] = 1u64 << 20;
                    for &b in finished.iter().rev() {
                        let h = header[b];
                        let value = if h == 1 || (h == 2 && placing) {
                            inflow[b].wrapping_mul(kLevelFrequency)
                        } else {
                            inflow[b]
                        };
                        let value = value.min(1u64 << 50);
                        freq[b] = value;
                        self.split(b.raw(), &mut shares)?;
                        let row_edges = succ.row_edges(b);
                        assert!(shares.len() == row_edges.len());
                        for (e, &share) in row_edges.zip(shares.iter()) {
                            if back[e] == 0 {
                                let s = succ.target(e);
                                inflow[s] =
                                    inflow[s].wrapping_add(value.wrapping_mul(share as u64) / 1000);
                            }
                        }
                    }
                    Ok(())
                })
        })
    }
    fn cold_blocks(&mut self) -> Result<u32, BadAlloc> {
        {
            if self.n_ < 3 || !self.successors()? {
                return Ok(0);
            }
            let n = self.n_ as usize;
            let mut incoming = Vec::new();
            vector::resize(&mut incoming, n, 0u32)?;
            let mut rare = Vec::new();
            vector::resize(&mut rare, n, 0u32)?;
            let mut protected_entry = Vec::new();
            vector::resize(&mut protected_entry, n, 0u8)?;
            let mut rare_edge = Vec::new();
            vector::resize(&mut rare_edge, self.succ_.len(), 0u8)?;
            let mut cold = Vec::new();
            vector::resize(&mut cold, n, 0u8)?;
            protected_entry[0] = 1;
            protected_entry[n - 1] = 1;
            for label in &self.f_.code_labels {
                protected_entry[label.block as usize] = 1;
            }
            for landing in &self.f_.eh.landings {
                if landing.pad != kNoId {
                    protected_entry[landing.pad as usize] = 1;
                }
                if landing.select != kNoId {
                    protected_entry[landing.select as usize] = 1;
                }
            }
            let succ_first = self.succ_.offsets();
            let succs = self.succ_.targets();
            for b in 0..n {
                protected_entry[b] |= u8::from(self.f_.blocks[b].landing);
                let block = &self.f_.blocks[b];
                for i in block.first..block.first + block.count {
                    let inst = &self.f_.insts[i as usize];
                    if inst.opcode() == Op::EhPush {
                        for k in 0..inst.nops as usize {
                            if inst.ops[k].kind == OperandKind::Label {
                                protected_entry[inst.ops[k].symbol as usize] = 1;
                            }
                        }
                    }
                }
                if self.two_way_[b] != 0 {
                    let p = self.f_.insts[(block.first + block.count - 2) as usize].aux;
                    if p > 0 && p != 500 && p < 1000 {
                        rare_edge[succ_first[b] as usize + if p < 500 { 0 } else { 1 }] = 1;
                    }
                }
                for k in succ_first[b]..succ_first[b + 1] {
                    incoming[succs[k as usize] as usize] += 1;
                    rare[succs[k as usize] as usize] += rare_edge[k as usize] as u32;
                }
            }
            let mut work = Vec::new();
            let visit = |b: usize,
                         cold: &mut Vec<u8>,
                         rare: &Vec<u32>,
                         work: &mut Vec<u32>|
             -> Result<(), BadAlloc> {
                if protected_entry[b] == 0
                    && cold[b] == 0
                    && incoming[b] != 0
                    && rare[b] == incoming[b]
                {
                    cold[b] = 1;
                    vector::push(work, b as u32)?;
                }
                Ok(())
            };
            for b in 1..n {
                visit(b, &mut cold, &rare, &mut work)?;
            }
            let mut i = 0;
            while i < work.len() {
                let b = work[i] as usize;
                for k in succ_first[b]..succ_first[b + 1] {
                    if rare_edge[k as usize] == 0 {
                        let s = succs[k as usize] as usize;
                        rare[s] += 1;
                        visit(s, &mut cold, &rare, &mut work)?;
                    }
                }
                i += 1;
            }
            if work.is_empty() {
                return Ok(0);
            }
            let mut order = Vec::new();
            vector::reserve(&mut order, n)?;
            for (b, cold_entry) in cold[..n - 1].iter().enumerate() {
                if *cold_entry == 0 {
                    vector::push(&mut order, b as u32)?;
                }
            }
            for (b, cold_entry) in cold[..n - 1].iter().enumerate().skip(1) {
                if *cold_entry != 0 {
                    vector::push(&mut order, b as u32)?;
                }
            }
            vector::push(&mut order, self.n_ - 1)?;
            let mut moved = 0;
            for (b, ordered_id) in order[..n].iter().enumerate() {
                moved += u32::from(*ordered_id != b as u32);
            }
            if moved != 0 {
                reorder_blocks(self.f_, &order)?;
            }
            Ok(moved)
        }
    }

    fn walk(&mut self) -> Result<u32, BadAlloc> {
        self.f_.placement_valid = false;
        let mut frequency = Vec::new();
        let mut unplaced = Vec::new();
        if self.n_ < 3 || !self.frequencies(&mut frequency, true)? {
            return Ok(0);
        }
        if self.twice_ {
            self.spread(&mut unplaced, false)?;
        }
        let n = self.n_ as usize;
        let slots = self.succ_.len();
        let mut weight = Vec::new();
        vector::resize(&mut weight, slots, 0u64)?;
        let mut unplaced_weight = Vec::new();
        if self.twice_ {
            vector::assign(&mut unplaced_weight, slots, 0u64)?;
        }
        let mut from = Vec::new();
        vector::resize(&mut from, slots, 0u32)?;
        let mut pred_slot = Vec::new();
        vector::resize(&mut pred_slot, slots, 0u32)?;
        let mut waiting = Vec::new();
        vector::resize(&mut waiting, n, 0u32)?;
        let mut reached = Vec::new();
        vector::resize(&mut reached, n, 0u8)?;
        for &b in &self.finished_ {
            reached[b as usize] = 1;
        }
        {
            let pred_first = self.pred_.offsets();
            let succ_first = self.succ_.offsets();
            let succs = self.succ_.targets();
            let mut fill = Vec::new();
            vector::assign_copy(&mut fill, &pred_first[..pred_first.len() - 1])?;
            let mut shares = Vec::new();
            for b in 0..n {
                self.split(b as u32, &mut shares)?;
                for k in succ_first[b] as usize..succ_first[b + 1] as usize {
                    let share = shares[k - succ_first[b] as usize] as u64;
                    weight[k] = frequency[b].wrapping_mul(share) / 1000;
                    if self.twice_ {
                        unplaced_weight[k] = unplaced[b].wrapping_mul(share) / 1000;
                    }
                    from[k] = b as u32;
                    let s = succs[k] as usize;
                    pred_slot[fill[s] as usize] = k as u32;
                    fill[s] += 1;
                    if reached[b] != 0 && self.back_[k] == 0 && s != b {
                        waiting[s] += 1;
                    }
                }
            }
        }
        let rank = |b: u32| {
            if reached[b as usize] == 0 {
                2usize
            } else if self.cold_[b as usize] != 0 {
                1
            } else {
                0
            }
        };
        let mut ready = crate::compat::array::CppArray::new([Vec::<u32>::new(), Vec::new()]);
        let mut placed = Vec::new();
        vector::resize(&mut placed, n, 0u8)?;
        let mut copied = Vec::new();
        vector::resize(&mut copied, n, 0u8)?;
        let mut order = Vec::new();
        let mut starts = Vec::new();
        vector::reserve(&mut order, n)?;
        let mut scan = [1u32; 3];
        let mut b = 0u32;
        vector::push(&mut starts, 0u32)?;
        loop {
            placed[b as usize] = 1;
            vector::push(&mut order, b)?;
            for k in self.succ_.offsets()[b as usize] as usize
                ..self.succ_.offsets()[(b + 1) as usize] as usize
            {
                let s = self.succ_.targets()[k];
                if reached[b as usize] != 0 && self.back_[k] == 0 && s != b {
                    waiting[s as usize] = waiting[s as usize].wrapping_sub(1);
                    if waiting[s as usize] == 0 && placed[s as usize] == 0 {
                        vector::push(&mut ready[rank(s)], s)?;
                    }
                }
            }
            let mut next =
                self.follow_successor(b, &placed, &weight, &frequency, (&from, &pred_slot), rank);
            if next == kNone && rank(b) == 0 && self.succ_.row_len(b) == 1 {
                let block = self.f_.blocks[b as usize];
                let t = self.succ_.targets()[self.succ_.offsets()[b as usize] as usize];
                if self.f_.insts[(block.first + block.count - 1) as usize].opcode() == Op::Jmp
                    && t != b
                    && t != 0
                    && (placed[t as usize] != 0 || rank(t) == 0)
                    && self.copyable_test(t)
                {
                    let p = self.taken(t);
                    let t_first = self.succ_.offsets()[t as usize] as usize;
                    let first = self.succ_.targets()[t_first];
                    let second = self.succ_.targets()[t_first + 1];
                    let order2 = [
                        if p >= 500 { first } else { second },
                        if p >= 500 { second } else { first },
                    ];
                    let mut k = 0;
                    while k < 2 && next == kNone && placed[t as usize] != 0 {
                        if order2[k] != 0 && placed[order2[k] as usize] == 0 && rank(order2[k]) == 0
                        {
                            next = order2[k];
                        }
                        k += 1;
                    }
                    let waiting_latch = placed[t as usize] == 0
                        && (placed[first as usize] != 0 || placed[second as usize] != 0);
                    if next != kNone || waiting_latch {
                        let test = self.f_.blocks[t as usize];
                        let at = self.f_.insts.len() as u32;
                        for i in block.first..block.first + block.count - 1 {
                            let inst = self.f_.insts[i as usize];
                            vector::push(&mut self.f_.insts, inst)?;
                        }
                        for i in test.first..test.first + test.count {
                            let inst = self.f_.insts[i as usize];
                            vector::push(&mut self.f_.insts, inst)?;
                        }
                        self.f_.blocks[b as usize].first = at;
                        self.f_.blocks[b as usize].count = self.f_.insts.len() as u32 - at;
                        copied[b as usize] = 1;
                    }
                }
            }
            if next == kNone {
                let mut r = 0usize;
                while r < 3 && next == kNone {
                    while r < 2
                        && !ready[r].is_empty()
                        && placed[*ready[r].last().unwrap() as usize] != 0
                    {
                        ready[r].pop();
                    }
                    if r < 2 && !ready[r].is_empty() {
                        if self.f_.o3_layout && r == 0 && ready[0].len() > 1 {
                            let mut pick = ready[0].len() - 1;
                            let mut best_depth = self.depth_[ready[0][pick] as usize];
                            let mut best_freq = frequency[ready[0][pick] as usize];
                            for idx in (0..pick).rev() {
                                let c = ready[0][idx];
                                if placed[c as usize] == 0
                                    && self.depth_[c as usize] > best_depth
                                    && frequency[c as usize] > best_freq
                                {
                                    best_depth = self.depth_[c as usize];
                                    best_freq = frequency[c as usize];
                                    pick = idx;
                                }
                            }
                            next = ready[0].remove(pick);
                        } else {
                            next = ready[r].pop().unwrap();
                        }
                        break;
                    }
                    while scan[r] < self.n_ && next == kNone {
                        let c = scan[r];
                        if placed[c as usize] == 0 && rank(c) == r {
                            next = c;
                        }
                        scan[r] += 1;
                    }
                    r += 1;
                }
                if next == kNone {
                    break;
                }
                vector::push(&mut starts, order.len() as u32)?;
            }
            b = next;
        }
        if !(self.f_.o3_layout && self.f_.duplicate_epilogues) {
            self.place_return_last(&mut order, &starts);
        }
        self.rotate_loop_latches(&mut order, &copied, &weight, &from, &pred_slot, rank)?;
        if self.f_.o3_layout {
            let mut cold_split = n;
            let mut has_live_cold = false;
            while cold_split > 1 {
                let b = order[cold_split - 1] as usize;
                if reached[b] == 0 {
                    cold_split -= 1;
                } else if self.cold_[b] != 0 {
                    has_live_cold = true;
                    cold_split -= 1;
                } else {
                    break;
                }
            }
            self.f_.cold_split_block = if has_live_cold && cold_split < n {
                cold_split as u32
            } else {
                kNoId
            };
        } else {
            self.f_.cold_split_block = kNoId;
        }
        self.apply_placement(
            &order,
            (&weight, &unplaced_weight),
            (&frequency, &unplaced),
            (&copied, &from, &pred_slot),
        )
    }
    fn follow_successor(
        &self,
        b: u32,
        placed: &[u8],
        weight: &[u64],
        frequency: &[u64],
        incoming: (&[u32], &[u32]),
        rank: impl Fn(u32) -> usize,
    ) -> u32 {
        let (from, pred_slot) = incoming;
        let conflict = |b: u32, s: u32, w: u64, placed: &[u8]| {
            let pred_first = self.pred_.offsets();
            let end = pred_first[(s + 1) as usize].min(pred_first[s as usize].wrapping_add(64));
            for i in pred_first[s as usize]..end {
                let k = pred_slot[i as usize] as usize;
                let q = from[k];
                if q != b
                    && q != s
                    && placed[q as usize] == 0
                    && self.back_[k] == 0
                    && rank(q) == rank(b)
                    && weight[k].wrapping_mul(2) >= w
                {
                    return true;
                }
            }
            false
        };
        let succ_first = self.succ_.offsets();
        let succs = self.succ_.targets();
        let b_depth = self.depth_[b as usize];
        let mut best = kNone;
        let mut best_weight = 0;
        let mut best_in_loop = kNone;
        let mut best_in_loop_depth = 0u32;
        let mut best_in_loop_weight = 0;
        let start = if self.chain_[b as usize] != 0 {
            succ_first[(b + 1) as usize] - 2
        } else {
            succ_first[b as usize]
        };
        for k in start as usize..succ_first[(b + 1) as usize] as usize {
            let s = succs[k];
            if s == 0 || placed[s as usize] != 0 || rank(s) != rank(b) {
                continue;
            }
            if conflict(b, s, weight[k], placed) {
                continue;
            }
            let s_depth = self.depth_[s as usize];
            if self.f_.o3_layout
                && b_depth > 0
                && s_depth > 0
                && weight[k].wrapping_mul(4) >= frequency[b as usize]
                && (best_in_loop == kNone
                    || s_depth > best_in_loop_depth
                    || (s_depth == best_in_loop_depth && weight[k] > best_in_loop_weight))
            {
                best_in_loop = s;
                best_in_loop_depth = s_depth;
                best_in_loop_weight = weight[k];
            }
            if best == kNone || weight[k] > best_weight {
                best = s;
                best_weight = weight[k];
            }
        }
        if best_in_loop != kNone {
            best_in_loop
        } else {
            best
        }
    }

    fn apply_placement(
        &mut self,
        order: &[u32],
        (weight, unplaced_weight): (&[u64], &[u64]),
        (frequency, unplaced): (&[u64], &[u64]),
        (copied, from, pred_slot): (&[u8], &[u32], &[u32]),
    ) -> Result<u32, BadAlloc> {
        let n = self.n_ as usize;
        let succ_first = self.succ_.offsets();
        let succs = self.succ_.targets();
        let pred_first = self.pred_.offsets();
        // The part `into` of what leaves `a`, of the amount `w`.
        let part = |w: u64, a: usize, into: usize| {
            let mut all = 0u64;
            let mut to = 0u64;
            for e in succ_first[a] as usize..succ_first[a + 1] as usize {
                all = all.wrapping_add(weight[e]);
                to = to.wrapping_add(if succs[e] as usize == into {
                    weight[e]
                } else {
                    0
                });
            }
            if all == 0 {
                0
            } else {
                (w as u128 * to as u128 / all as u128) as u64
            }
        };
        for k in 1..n {
            let src = order[k - 1] as usize;
            let b = order[k] as usize;
            let mut flow = 0u64;
            let mut unplaced_flow = 0u64;
            for e in succ_first[src] as usize..succ_first[src + 1] as usize {
                if succs[e] as usize == b {
                    flow = flow.wrapping_add(weight[e]);
                    unplaced_flow = unplaced_flow.wrapping_add(if self.twice_ {
                        unplaced_weight[e]
                    } else {
                        0
                    });
                }
            }
            // A block that took a copy of the test it jumped to reaches the
            // test's targets itself, with its share of the test's ways out;
            // the test then passes on only what still enters it from blocks
            // that took no copy.  (A loop weighs a multiple of what enters
            // it, so the test's own weight would count the copies' passes.)
            if copied[src] != 0 {
                let e = succ_first[src] as usize;
                flow = part(weight[e], succs[e] as usize, b);
            } else {
                let mut kept = 0u64;
                let mut taken = false;
                for i in pred_first[src]..pred_first[src + 1] {
                    let e = pred_slot[i as usize] as usize;
                    if copied[from[e] as usize] != 0 {
                        taken = true;
                    } else {
                        kept = kept.wrapping_add(weight[e]);
                    }
                }
                if taken {
                    flow = flow.min(part(kept, src, b));
                }
            }
            self.f_.blocks[b].fallen_into =
                flow >= frequency[b] / 5 || (self.twice_ && unplaced_flow >= unplaced[b] / 5);
        }
        self.f_.placement_valid = true;
        let mut moved = 0;
        for (k, ordered_id) in order[..n].iter().enumerate() {
            moved += u32::from(*ordered_id != k as u32);
        }
        if moved != 0 {
            reorder_blocks(self.f_, order)?;
        }
        Ok(moved)
    }

    fn rotate_loop_latches(
        &self,
        order: &mut [u32],
        copied: &[u8],
        weight: &[u64],
        from: &[u32],
        pred_slot: &[u32],
        rank: impl Fn(u32) -> usize,
    ) -> Result<(), BadAlloc> {
        let n = self.n_ as usize;
        let slots = weight.len();
        let mut position = Vec::new();
        vector::resize(&mut position, n, 0u32)?;
        let mut heaviest = Vec::new();
        vector::resize(&mut heaviest, n, kNone)?;
        for k in 0..n {
            position[order[k] as usize] = k as u32;
        }
        let share = |w: u64, part: u64, all: u64| {
            if all == 0 {
                0
            } else {
                (w as u128 * part as u128 / all as u128) as u64
            }
        };
        let succ_first = self.succ_.offsets();
        let succs = self.succ_.targets();
        let pred_first = self.pred_.offsets();
        let slot_edge = |a: u32, b: u32| {
            let mut w = 0u64;
            for e in succ_first[a as usize] as usize..succ_first[(a + 1) as usize] as usize {
                w = w.wrapping_add(if succs[e] == b { weight[e] } else { 0 });
            }
            w
        };
        let leaving = |a: u32| {
            let mut w = 0u64;
            for edge_weight in weight[..succ_first[(a + 1) as usize] as usize]
                .iter()
                .skip(succ_first[a as usize] as usize)
            {
                w = w.wrapping_add(*edge_weight);
            }
            w
        };
        let entering = |t: u32| {
            let mut kept = 0u64;
            let mut all = 0u64;
            for i in pred_first[t as usize]..pred_first[(t + 1) as usize] {
                let e = pred_slot[i as usize] as usize;
                all = all.wrapping_add(weight[e]);
                kept = kept.wrapping_add(if copied[from[e] as usize] != 0 {
                    0
                } else {
                    weight[e]
                });
            }
            (kept, all)
        };
        let edge = |a: u32, b: u32| {
            if copied[a as usize] != 0 {
                let first_e = succ_first[a as usize] as usize;
                let t = succs[first_e];
                return share(weight[first_e], slot_edge(t, b), leaving(t));
            }
            let (kept, all) = entering(a);
            if kept == all {
                slot_edge(a, b)
            } else {
                share(slot_edge(a, b), kept, all)
            }
        };
        for k in 0..slots {
            let s = succs[k] as usize;
            if self.back_[k] != 0
                && (heaviest[s] == kNone || weight[k] > weight[heaviest[s] as usize])
            {
                heaviest[s] = k as u32;
            }
        }
        for header in 1..self.n_ {
            if heaviest[header as usize] == kNone || self.header_[header as usize] != 1 {
                continue;
            }
            let latch = from[heaviest[header as usize] as usize];
            let at = position[header as usize];
            let lp = position[latch as usize];
            if latch == header
                || lp <= at
                || rank(latch) != 0
                || rank(header) != 0
                || copied[latch as usize] != 0
            {
                continue;
            }
            let mut first = lp;
            while first - 1 > at
                && rank(order[(first - 1) as usize]) == 0
                && copied[order[(first - 1) as usize] as usize] == 0
                && succ_first[(order[(first - 1) as usize] + 1) as usize]
                    - succ_first[order[(first - 1) as usize] as usize]
                    == 1
                && succs[succ_first[order[(first - 1) as usize] as usize] as usize]
                    == order[first as usize]
            {
                first -= 1;
            }
            let above = order[(at - 1) as usize];
            let before = order[(first - 1) as usize];
            let after = if lp + 1 < self.n_ {
                order[(lp + 1) as usize]
            } else {
                kNone
            };
            let gained = edge(latch, header)
                .wrapping_add(edge(above, order[first as usize]))
                .wrapping_add(if after != kNone {
                    edge(before, after)
                } else {
                    0
                });
            let lost = edge(above, header)
                .wrapping_add(edge(before, order[first as usize]))
                .wrapping_add(if after != kNone {
                    edge(latch, after)
                } else {
                    0
                });
            if gained <= lost {
                continue;
            }
            order[at as usize..(lp + 1) as usize].rotate_left((first - at) as usize);
            for k in at..=lp {
                position[order[k as usize] as usize] = k;
            }
        }
        // A test whose two targets both lie elsewhere runs a jump after its
        // branch.  A target placed below it, which nothing falls into, moves
        // up behind the test when that keeps more than it gives up.
        for k in 0..n.saturating_sub(1) {
            let b = order[k];
            let row_first = succ_first[b as usize] as usize;
            let row_end = succ_first[(b + 1) as usize] as usize;
            let tested = self.two_way_[b as usize] != 0 || self.chain_[b as usize] != 0;
            if !tested || row_end - row_first < 2 || rank(b) != 0 || copied[b as usize] != 0 {
                continue;
            }
            let below = order[k + 1];
            let targets = [succs[row_end - 2], succs[row_end - 1]];
            if targets.contains(&below) {
                continue;
            }
            let mut best = kNone;
            let mut best_gain = 0u64;
            for &s in &targets {
                let ps = position[s as usize] as usize;
                if s == 0 || s == b || ps <= k || rank(s) != 0 || copied[s as usize] != 0 {
                    continue;
                }
                let before = order[ps - 1];
                if edge(before, s) != 0 {
                    continue;
                }
                let after = if ps + 1 < n { order[ps + 1] } else { kNone };
                let lost = if after != kNone { edge(s, after) } else { 0 };
                let gained =
                    edge(b, s)
                        .wrapping_add(edge(s, below))
                        .wrapping_add(if after != kNone {
                            edge(before, after)
                        } else {
                            0
                        });
                if gained > lost && gained - lost > best_gain {
                    best = s;
                    best_gain = gained - lost;
                }
            }
            if best != kNone {
                let ps = position[best as usize] as usize;
                order[k + 1..=ps].rotate_right(1);
                for q in k + 1..=ps {
                    position[order[q] as usize] = q as u32;
                }
            }
        }

        Ok(())
    }

    fn place_return_last(&self, order: &mut [u32], starts: &[u32]) {
        let returns = |x: u32| {
            let block = &self.f_.blocks[x as usize];
            self.f_.insts[(block.first + block.count - 1) as usize].opcode() == Op::Ret
        };
        if returns(self.n_ - 1) && !returns(*order.last().unwrap()) {
            for k in (1..starts.len()).rev() {
                let end = if k + 1 < starts.len() {
                    starts[k + 1]
                } else {
                    self.n_
                };
                if returns(order[(end - 1) as usize]) {
                    order[starts[k] as usize..].rotate_left((end - starts[k]) as usize);
                    break;
                }
            }
        }
    }
}

const kCopyCap: u32 = 5;
// C++ destroys members in reverse declaration order; Rust otherwise uses
// declaration order. Empty each owner at its original destruction boundary.
impl Drop for Placement<'_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.headed_));
        drop(std::mem::take(&mut self.header_));
        drop(std::mem::take(&mut self.finished_));
        drop(std::mem::take(&mut self.loops_));
        drop(std::mem::take(&mut self.inner_));
        drop(std::mem::take(&mut self.depth_));
        drop(std::mem::take(&mut self.cold_));
        drop(std::mem::take(&mut self.back_));
        drop(std::mem::take(&mut self.chain_));
        drop(std::mem::take(&mut self.two_way_));
        drop(std::mem::take(&mut self.pred_));
        drop(std::mem::take(&mut self.succ_));
    }
}
pub fn reorder_blocks(f: &mut Function, order: &[u32]) -> Result<(), BadAlloc> {
    let n = f.blocks.len() as u32;
    let mut index = Vec::new();
    crate::compat::cpp_try!(vector::resize(&mut index, n as usize, 0u32));
    for k in 0..n {
        index[order[k as usize] as usize] = k;
    }
    let mut blocks = Vec::new();
    // Value-initialized C++ Block: every field zero, including Boolean fields.
    crate::compat::cpp_try!(vector::resize(
        &mut blocks,
        n as usize,
        Block {
            name: 0,
            edge_from: 0,
            edge_to: 0,
            first: 0,
            count: 0,
            landing: false,
            fallen_into: false,
            r#loop: false,
            counted: false,
        },
    ));
    for k in 0..n {
        blocks[k as usize] = f.blocks[order[k as usize] as usize];
    }
    std::mem::swap(&mut f.blocks, &mut blocks);
    for block in &f.blocks {
        for i in block.first..block.first.wrapping_add(block.count) {
            let inst = &mut f.insts[i as usize];
            for k in 0..inst.nops as usize {
                if inst.ops[k].kind == OperandKind::Label {
                    inst.ops[k].symbol = index[inst.ops[k].symbol as usize];
                }
            }
            if inst.opcode() == Op::WideCmpBranch {
                inst.aux = index[inst.aux as usize];
            }
        }
    }
    for target in &mut f.jump_targets {
        *target = index[*target as usize];
    }
    for label in &mut f.code_labels {
        label.block = index[label.block as usize];
    }
    for landing in &mut f.eh.landings {
        if landing.pad != kNoId {
            landing.pad = index[landing.pad as usize];
        }
        if landing.select != kNoId {
            landing.select = index[landing.select as usize];
        }
    }
    Ok(())
}
pub fn place_blocks(function: &mut Function) -> Result<u32, BadAlloc> {
    let mut placement = Placement::new(function);
    placement.walk()
}
/// The optional placement-frequency pass may update the frequency vector
/// it just built (the source permits identical output owners).
pub enum PlacingFrequency<'a> {
    Same,
    Separate(&'a mut Vec<u64>),
}

pub fn block_frequencies(
    function: &mut Function,
    frequency: &mut Vec<u64>,
    placing: Option<PlacingFrequency<'_>>,
    taken_odds: Option<&mut Vec<u16>>,
) -> Result<(), BadAlloc> {
    let mut placement = Placement::new(function);
    if !placement.frequencies(frequency, false)? {
        frequency.clear();
        return Ok(());
    }
    if let Some(placing) = placing
        && placement.entered_twice()
    {
        let target = match placing {
            PlacingFrequency::Same => &mut *frequency,
            PlacingFrequency::Separate(target) => target,
        };
        placement.spread(target, true)?;
    }
    if let Some(odds) = taken_odds {
        placement.odds(odds)?;
    }
    Ok(())
}

pub use block_frequencies as block_frequencies_scoped;

pub fn place_cold_blocks(function: &mut Function) -> Result<u32, BadAlloc> {
    let mut placement = Placement::new(function);
    placement.cold_blocks()
}
