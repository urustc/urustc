use super::*;
const kAllGprs: u32 = 0xffff;
const kGprLivenessSweeps: u32 = 32;

fn gpr_bit(r: Reg) -> u32 {
    if r < 16 { 1u32 << r } else { 0 }
}

fn mem_gprs(op: &Operand) -> u32 {
    if op.kind == OperandKind::Mem {
        gpr_bit(op.reg) | gpr_bit(op.index)
    } else {
        0
    }
}

fn inst_gprs_from(inst: &Inst, start: usize) -> u32 {
    let mut regs = 0u32;
    for k in start..inst.nops as usize {
        let op = &inst.ops[k];
        regs |= if op.kind == OperandKind::Reg {
            gpr_bit(op.reg)
        } else {
            mem_gprs(op)
        };
    }
    regs
}

fn live_entry(live_in: &[u32], block: u32) -> u32 {
    if (block as usize) < live_in.len() {
        live_in[block as usize]
    } else {
        kAllGprs
    }
}

fn gpr_live_before(
    inst: &Inst,
    landings: &[EhLanding],
    jump_targets: &[u32],
    live_in: &[u32],
    mut live: u32,
) -> u32 {
    let op = opcode(inst);
    let a = inst.ops[0];
    match op {
        Op::Nop | Op::Prologue => live,
        Op::Jmp => {
            if inst.nops >= 1 && a.kind == OperandKind::Label {
                live_entry(live_in, a.symbol)
            } else {
                kAllGprs
            }
        }
        Op::Jcc => {
            if inst.nops >= 1 && a.kind == OperandKind::Label {
                live | live_entry(live_in, a.symbol)
            } else {
                kAllGprs
            }
        }
        Op::WideCmpBranch => {
            let t0 = if inst.nops >= 3 && inst.ops[2].kind == OperandKind::Label {
                live_entry(live_in, inst.ops[2].symbol)
            } else {
                kAllGprs
            };
            live_entry(live_in, inst.aux) | t0 | inst_gprs_from(inst, 0)
        }
        Op::JumpTable | Op::IndirectJump => {
            let mut out = inst_gprs_from(inst, 0);
            for k in inst.aux..inst.aux.wrapping_add(inst.aux2) {
                out |= if (k as usize) < jump_targets.len() {
                    live_entry(live_in, jump_targets[k as usize])
                } else {
                    kAllGprs
                };
            }
            out
        }
        Op::Ret => {
            if inst.nops == 0 {
                gpr_bit(RAX) | gpr_bit(RDX)
            } else {
                inst_gprs_from(inst, 0) | gpr_bit(RAX) | gpr_bit(RDX)
            }
        }
        Op::FRet => inst_gprs_from(inst, 0),
        Op::Trap => 0,
        Op::Exit => inst_gprs_from(inst, 0) | gpr_bit(RDI),
        Op::Mov | Op::Load | Op::Lea | Op::Movzx | Op::Popcnt | Op::Bsf | Op::Bsr => {
            if inst.nops >= 2 && plain_gpr(&a) {
                (live & !gpr_bit(a.reg)) | inst_gprs_from(inst, 1)
            } else {
                kAllGprs
            }
        }
        Op::Sext | Op::Zext => {
            if inst.nops >= 1 && plain_gpr(&a) {
                if inst.nops == 1 {
                    live | gpr_bit(a.reg)
                } else {
                    (live & !gpr_bit(a.reg)) | inst_gprs_from(inst, 1)
                }
            } else {
                kAllGprs
            }
        }
        Op::Imul => {
            if inst.nops == 3 && plain_gpr(&a) {
                (live & !gpr_bit(a.reg)) | inst_gprs_from(inst, 1)
            } else {
                live | inst_gprs_from(inst, 0)
            }
        }
        Op::Setcc
        | Op::Cmov
        | Op::Store
        | Op::Cmp
        | Op::Test
        | Op::Bt
        | Op::Add
        | Op::Sub
        | Op::And
        | Op::Or
        | Op::Xor
        | Op::Adc
        | Op::Sbb
        | Op::Neg
        | Op::Not
        | Op::Bswap
        | Op::FAdd
        | Op::FSub
        | Op::FMul
        | Op::FDiv
        | Op::FNeg
        | Op::FAbs
        | Op::FCmp
        | Op::Vector => live | inst_gprs_from(inst, 0),
        Op::FMov => {
            if inst.nops >= 2 && plain_gpr(&a) {
                (live & !gpr_bit(a.reg)) | inst_gprs_from(inst, 1)
            } else {
                live | inst_gprs_from(inst, 0)
            }
        }
        Op::Shl | Op::Shr | Op::Sar | Op::Rol | Op::Ror => {
            live | inst_gprs_from(inst, 0)
                | if inst.nops >= 2 && inst.ops[1].kind != OperandKind::Imm {
                    gpr_bit(RCX)
                } else {
                    0
                }
        }
        Op::Cqo => (live & !gpr_bit(RDX)) | gpr_bit(RAX),
        Op::Idiv | Op::Div => live | gpr_bit(RAX) | gpr_bit(RDX) | inst_gprs_from(inst, 0),
        Op::MulWide | Op::ImulWide => live | gpr_bit(RAX) | inst_gprs_from(inst, 0),
        Op::CopyBytes | Op::ZeroBytes => {
            if inst.flags & MF_COPY_DYNAMIC.0 != 0 {
                kAllGprs
            } else {
                live | inst_gprs_from(inst, 0)
            }
        }
        Op::Call | Op::TailJump => {
            if op == Op::TailJump || inst.flags & MF_NORETURN.0 != 0 {
                live = 0;
            }
            if inst.eh != 0 {
                if inst.eh as usize > landings.len() {
                    return kAllGprs;
                }
                let landing = &landings[inst.eh as usize - 1];
                if landing.pad != kNoId {
                    live |= live_entry(live_in, landing.pad);
                }
                if landing.select != kNoId {
                    live |= live_entry(live_in, landing.select);
                }
            }
            (live & !kCallerSavedGprs) | (inst.aux & kAllGprs) | inst_gprs_from(inst, 0)
        }
        _ => kAllGprs,
    }
}

fn block_falls_through(insts: &[Inst], block: &Block) -> bool {
    let end = block.first.wrapping_add(block.count);
    let last = insts[block.first as usize..end as usize]
        .iter()
        .rev()
        .find(|inst| opcode(inst) != Op::Nop);
    let Some(last) = last else {
        return true;
    };
    !matches!(
        opcode(last),
        Op::Jmp
            | Op::Ret
            | Op::FRet
            | Op::TailJump
            | Op::JumpTable
            | Op::IndirectJump
            | Op::Trap
            | Op::Resume
            | Op::Throw
            | Op::Exit
            | Op::WideCmpBranch
    ) && !(opcode(last) == Op::Call && last.flags & MF_NORETURN.0 != 0)
}

#[derive(Clone, Copy)]
struct BlockGprSummary {
    thru: u16,
    used: u16,
    succ0: u32,
    succ1: u32,
    fall_through: bool,
    slow: bool,
}

fn inst_gpr_transfer(inst: &Inst) -> Option<(u16, u16)> {
    let op = opcode(inst);
    let a = inst.ops[0];
    let (mask, used) = match op {
        Op::Nop | Op::Prologue => (kAllGprs, 0),
        Op::Jmp | Op::Jcc | Op::WideCmpBranch | Op::JumpTable | Op::IndirectJump => return None,
        Op::Ret => (
            0,
            if inst.nops == 0 {
                gpr_bit(RAX) | gpr_bit(RDX)
            } else {
                inst_gprs_from(inst, 0) | gpr_bit(RAX) | gpr_bit(RDX)
            },
        ),
        Op::FRet => (0, inst_gprs_from(inst, 0)),
        Op::Trap => (0, 0),
        Op::Exit => (0, inst_gprs_from(inst, 0) | gpr_bit(RDI)),
        Op::Mov | Op::Load | Op::Lea | Op::Movzx | Op::Popcnt | Op::Bsf | Op::Bsr => {
            if inst.nops >= 2 && plain_gpr(&a) {
                (kAllGprs & !gpr_bit(a.reg), inst_gprs_from(inst, 1))
            } else {
                (0, kAllGprs)
            }
        }
        Op::Sext | Op::Zext => {
            if inst.nops >= 1 && plain_gpr(&a) {
                if inst.nops == 1 {
                    (kAllGprs, gpr_bit(a.reg))
                } else {
                    (kAllGprs & !gpr_bit(a.reg), inst_gprs_from(inst, 1))
                }
            } else {
                (0, kAllGprs)
            }
        }
        Op::Imul => {
            if inst.nops == 3 && plain_gpr(&a) {
                (kAllGprs & !gpr_bit(a.reg), inst_gprs_from(inst, 1))
            } else {
                (kAllGprs, inst_gprs_from(inst, 0))
            }
        }
        Op::Setcc
        | Op::Cmov
        | Op::Store
        | Op::Cmp
        | Op::Test
        | Op::Bt
        | Op::Add
        | Op::Sub
        | Op::And
        | Op::Or
        | Op::Xor
        | Op::Adc
        | Op::Sbb
        | Op::Neg
        | Op::Not
        | Op::Bswap
        | Op::FAdd
        | Op::FSub
        | Op::FMul
        | Op::FDiv
        | Op::FNeg
        | Op::FAbs
        | Op::FCmp
        | Op::Vector => (kAllGprs, inst_gprs_from(inst, 0)),
        Op::FMov => {
            if inst.nops >= 2 && plain_gpr(&a) {
                (kAllGprs & !gpr_bit(a.reg), inst_gprs_from(inst, 1))
            } else {
                (kAllGprs, inst_gprs_from(inst, 0))
            }
        }
        Op::Shl | Op::Shr | Op::Sar | Op::Rol | Op::Ror => (
            kAllGprs,
            inst_gprs_from(inst, 0)
                | if inst.nops >= 2 && inst.ops[1].kind != OperandKind::Imm {
                    gpr_bit(RCX)
                } else {
                    0
                },
        ),
        Op::Cqo => (kAllGprs & !gpr_bit(RDX), gpr_bit(RAX)),
        Op::Idiv | Op::Div => (
            kAllGprs,
            gpr_bit(RAX) | gpr_bit(RDX) | inst_gprs_from(inst, 0),
        ),
        Op::MulWide | Op::ImulWide => (kAllGprs, gpr_bit(RAX) | inst_gprs_from(inst, 0)),
        Op::CopyBytes | Op::ZeroBytes => {
            if inst.flags & MF_COPY_DYNAMIC.0 != 0 {
                (0, kAllGprs)
            } else {
                (kAllGprs, inst_gprs_from(inst, 0))
            }
        }
        Op::Call | Op::TailJump => {
            if inst.eh != 0 {
                return None;
            }
            let mask = if op == Op::TailJump || inst.flags & MF_NORETURN.0 != 0 {
                0
            } else {
                kAllGprs & !kCallerSavedGprs
            };
            (mask, (inst.aux & kAllGprs) | inst_gprs_from(inst, 0))
        }
        _ => (0, kAllGprs),
    };
    Some((mask as u16, used as u16))
}

fn summarize_block_gprs(insts: &[Inst], block: &Block, held: u16) -> BlockGprSummary {
    let mut end = block.first.wrapping_add(block.count);
    let mut fall_through = true;
    let mut succ0 = kNoId;
    let mut succ1 = kNoId;
    while end > block.first {
        let inst = &insts[(end - 1) as usize];
        match opcode(inst) {
            Op::Nop => end -= 1,
            Op::Jmp
                if fall_through
                    && succ0 == kNoId
                    && succ1 == kNoId
                    && inst.nops >= 1
                    && inst.ops[0].kind == OperandKind::Label =>
            {
                fall_through = false;
                succ0 = inst.ops[0].symbol;
                end -= 1;
            }
            Op::Jcc if inst.nops >= 1 && inst.ops[0].kind == OperandKind::Label => {
                if succ0 == kNoId {
                    succ0 = inst.ops[0].symbol;
                    end -= 1;
                } else if succ1 == kNoId {
                    succ1 = inst.ops[0].symbol;
                    end -= 1;
                } else {
                    break;
                }
            }
            _ => break,
        }
    }
    let mut thru = kAllGprs as u16;
    let mut used = held;
    for i in (block.first..end).rev() {
        let Some((m, g)) = inst_gpr_transfer(&insts[i as usize]) else {
            return BlockGprSummary {
                thru: 0,
                used: 0,
                succ0: kNoId,
                succ1: kNoId,
                fall_through: false,
                slow: true,
            };
        };
        thru &= m;
        used = (used & m) | g | held;
    }
    BlockGprSummary {
        thru,
        used,
        succ0,
        succ1,
        fall_through,
        slow: false,
    }
}

fn compute_gpr_live_in(function: &Function) -> Vec<u32> {
    if function.word_bytes != 8
        || !function.assembly.is_null()
        || function.eh_records_pushed
        || !function.code_labels.is_empty()
        || function.blocks.is_empty()
    {
        return Vec::new();
    }
    let count = function.blocks.len();
    let mut live_in = Vec::new();
    if vector::resize(&mut live_in, count, 0u32).is_err() {
        return Vec::new();
    }
    let held = gpr_bit(RSP)
        | if function.omit_frame_pointer {
            0
        } else {
            gpr_bit(RBP)
        }
        | reserved_gprs(function);
    let mut summaries = Vec::new();
    if vector::reserve(&mut summaries, count).is_err() {
        return Vec::new();
    }
    for (block, entry) in function.blocks.iter().zip(live_in.iter_mut()) {
        let summary = summarize_block_gprs(&function.insts, block, held as u16);
        if !summary.slow {
            *entry = u32::from(summary.used);
        }
        let _ = vector::push(&mut summaries, summary);
    }
    let mut sweeps = 0u32;
    let mut changed = true;
    while changed {
        if sweeps >= kGprLivenessSweeps {
            return Vec::new();
        }
        changed = false;
        for b in (0..count).rev() {
            let s = summaries[b];
            let live = if !s.slow {
                if s.thru == 0 {
                    u32::from(s.used)
                } else {
                    let mut out = held;
                    if s.fall_through {
                        out |= live_entry(&live_in, (b as u32).wrapping_add(1));
                    }
                    if s.succ0 != kNoId {
                        out |= live_entry(&live_in, s.succ0);
                    }
                    if s.succ1 != kNoId {
                        out |= live_entry(&live_in, s.succ1);
                    }
                    (out & u32::from(s.thru)) | u32::from(s.used)
                }
            } else {
                let block = &function.blocks[b];
                let end = block.first.wrapping_add(block.count);
                let mut live = if block_falls_through(&function.insts, block) {
                    live_entry(&live_in, (b as u32).wrapping_add(1))
                } else {
                    0
                } | held;
                for i in (block.first..end).rev() {
                    live = gpr_live_before(
                        &function.insts[i as usize],
                        &function.eh.landings,
                        &function.jump_targets,
                        &live_in,
                        live,
                    ) | held;
                }
                live
            };
            if live & !live_in[b] != 0 {
                live_in[b] |= live;
                changed = true;
            }
        }
        sweeps += 1;
    }
    live_in
}

fn can_retarget_dead_copy_producer(prev: &Inst, src: Reg) -> bool {
    if prev.flags & MF_VOLATILE.0 != 0
        || prev.nops < 2
        || !plain_gpr(&prev.ops[0])
        || prev.ops[0].reg != src
    {
        return false;
    }
    match opcode(prev) {
        Op::Bsf | Op::Bsr | Op::Popcnt | Op::Load | Op::Lea | Op::Mov | Op::Movzx => true,
        Op::Sext => prev.nops == 2,
        Op::Zext => prev.nops == 2 && prev.r#type != TypeKind::I1,
        Op::Imul => prev.nops == 3,
        Op::FMov => prev.ops[1].kind == OperandKind::Reg && is_xmm(prev.ops[1].reg),
        Op::Vector => {
            use super::super::lowir_types_h::VectorOp;
            matches!(
                VectorOp(prev.sub),
                VectorOp::Pmovmskb
                    | VectorOp::Movmskps
                    | VectorOp::Movmskpd
                    | VectorOp::Toi32
                    | VectorOp::Toi64
            )
        }
        _ => false,
    }
}

fn is_step_lea(inst: &Inst) -> Option<(Reg, Reg, i32, TypeKind)> {
    if opcode(inst) != Op::Lea
        || inst.flags & MF_VOLATILE.0 != 0
        || inst.nops < 2
        || !plain_gpr(&inst.ops[0])
        || !(wide_kind(inst.r#type) || inst.r#type == TypeKind::I32)
    {
        return None;
    }
    let tmp = inst.ops[0].reg;
    let m = inst.ops[1];
    if tmp == RSP
        || m.kind != OperandKind::Mem
        || m.symbol != kNoId
        || m.index != kNoReg
        || m.reg >= 16
        || m.reg == RSP
        || m.reg == tmp
        || m.disp == 0
    {
        return None;
    }
    Some((tmp, m.reg, m.disp, inst.r#type))
}

fn lea_mov_result_type(lea_ty: TypeKind, mov_ty: TypeKind) -> Option<TypeKind> {
    if lea_ty == TypeKind::I32 {
        if wide_kind(mov_ty) || matches!(mov_ty, TypeKind::I32 | TypeKind::U32) {
            Some(TypeKind::I32)
        } else {
            None
        }
    } else if wide_kind(lea_ty) {
        if wide_kind(mov_ty) {
            Some(lea_ty)
        } else if matches!(mov_ty, TypeKind::I32 | TypeKind::U32) {
            Some(TypeKind::I32)
        } else {
            None
        }
    } else {
        None
    }
}

fn inst_blocks_lea_sink(mid: &Inst, reg: Reg, tmp: Reg) -> bool {
    if opcode(mid) == Op::Nop {
        return false;
    }
    if !simple_inst(mid) {
        return true;
    }
    let counted =
        opcode(mid) >= Op::Shl && opcode(mid) <= Op::Ror && mid.ops[1].kind != OperandKind::Imm;
    let w = written_reg(mid);
    reads_reg(mid, tmp) || (counted && tmp == RCX) || w == tmp || w == reg
}

fn sink_lea_steps_across_jcc(function: &mut Function, live_in: &[u32], held: u32) -> u32 {
    let n = function.blocks.len();
    if n < 2 || live_in.len() < n {
        return 0;
    }
    let mut pred_count = vec![0u16; n];
    pred_count[0] = 1;
    for (b, block) in function.blocks.iter().enumerate() {
        if block.landing {
            pred_count[b] = pred_count[b].saturating_add(1);
        }
        let mut falls = true;
        let end = block.first.wrapping_add(block.count);
        for i in block.first..end {
            let inst = &function.insts[i as usize];
            match opcode(inst) {
                Op::Nop => continue,
                Op::Jcc => {
                    if inst.nops >= 1
                        && inst.ops[0].kind == OperandKind::Label
                        && (inst.ops[0].symbol as usize) < n
                    {
                        let t = inst.ops[0].symbol as usize;
                        pred_count[t] = pred_count[t].saturating_add(1);
                    }
                }
                Op::Jmp => {
                    if inst.nops >= 1
                        && inst.ops[0].kind == OperandKind::Label
                        && (inst.ops[0].symbol as usize) < n
                    {
                        let t = inst.ops[0].symbol as usize;
                        pred_count[t] = pred_count[t].saturating_add(1);
                    }
                    falls = false;
                }
                Op::WideCmpBranch => {
                    if inst.nops >= 3
                        && inst.ops[2].kind == OperandKind::Label
                        && (inst.ops[2].symbol as usize) < n
                    {
                        let t = inst.ops[2].symbol as usize;
                        pred_count[t] = pred_count[t].saturating_add(1);
                    }
                    if (inst.aux as usize) < n {
                        let t = inst.aux as usize;
                        pred_count[t] = pred_count[t].saturating_add(1);
                    }
                    falls = false;
                }
                Op::JumpTable | Op::IndirectJump => {
                    for k in inst.aux..inst.aux.wrapping_add(inst.aux2) {
                        if let Some(&t) = function.jump_targets.get(k as usize)
                            && (t as usize) < n
                        {
                            pred_count[t as usize] = pred_count[t as usize].saturating_add(1);
                        }
                    }
                    falls = false;
                }
                Op::EhPush => {
                    for k in 0..inst.nops as usize {
                        if inst.ops[k].kind == OperandKind::Label
                            && (inst.ops[k].symbol as usize) < n
                        {
                            let t = inst.ops[k].symbol as usize;
                            pred_count[t] = pred_count[t].saturating_add(1);
                        }
                    }
                }
                Op::Ret
                | Op::FRet
                | Op::TailJump
                | Op::Trap
                | Op::Resume
                | Op::Throw
                | Op::Exit => {
                    falls = false;
                }
                _ => {}
            }
        }
        if falls && b + 1 < n {
            pred_count[b + 1] = pred_count[b + 1].saturating_add(1);
        }
    }
    for landing in &function.eh.landings {
        if (landing.pad as usize) < n {
            pred_count[landing.pad as usize] = pred_count[landing.pad as usize].saturating_add(1);
        }
        if (landing.select as usize) < n {
            pred_count[landing.select as usize] =
                pred_count[landing.select as usize].saturating_add(1);
        }
    }
    for label in &function.code_labels {
        if (label.block as usize) < n {
            pred_count[label.block as usize] = pred_count[label.block as usize].saturating_add(1);
        }
    }

    let split = function.cold_split_block;
    let mut changed = 0u32;
    let mut live_after_latch: Vec<u32> = Vec::new();
    let mut prepends: Vec<Inst> = Vec::new();

    for b in 0..n - 1 {
        if split != kNoId && (b + 1) as u32 == split {
            continue;
        }
        if pred_count[b + 1] != 1 || function.blocks[b + 1].landing {
            continue;
        }
        let blk = function.blocks[b];
        if blk.count < 2 {
            continue;
        }
        let b_end = blk.first.wrapping_add(blk.count);
        let mut jcc_idx = b_end;
        while jcc_idx > blk.first && opcode(&function.insts[(jcc_idx - 1) as usize]) == Op::Nop {
            jcc_idx -= 1;
        }
        if jcc_idx == blk.first {
            continue;
        }
        jcc_idx -= 1;
        let jcc = function.insts[jcc_idx as usize];
        if opcode(&jcc) != Op::Jcc || jcc.nops < 1 || jcc.ops[0].kind != OperandKind::Label {
            continue;
        }
        let target = jcc.ops[0].symbol as usize;
        if target >= n || target == b || target == b + 1 {
            continue;
        }
        let latch = function.blocks[b + 1];
        if latch.count == 0 {
            continue;
        }
        let l_first = latch.first;
        let l_end = latch.first.wrapping_add(latch.count);
        // Check whether `b + 1` ends with a backward branch (loop latch).
        let mut l_last = l_end;
        while l_last > l_first && opcode(&function.insts[(l_last - 1) as usize]) == Op::Nop {
            l_last -= 1;
        }
        let is_loop_latch = if l_last > l_first {
            let term = function.insts[(l_last - 1) as usize];
            matches!(opcode(&term), Op::Jcc | Op::Jmp)
                && term.nops >= 1
                && term.ops[0].kind == OperandKind::Label
                && term.ops[0].symbol <= b as u32
        } else {
            false
        };
        // Compute live-after-instruction mask across `b + 1`.
        live_after_latch.clear();
        live_after_latch.resize(latch.count as usize, 0);
        let mut live = if block_falls_through(&function.insts, &latch) {
            live_entry(live_in, (b + 2) as u32)
        } else {
            0
        } | held;
        for idx in (l_first..l_end).rev() {
            live_after_latch[(idx - l_first) as usize] = live;
            live = gpr_live_before(
                &function.insts[idx as usize],
                &function.eh.landings,
                &function.jump_targets,
                live_in,
                live,
            ) | held;
        }

        let target_live_in = live_entry(live_in, target as u32);
        let can_prepend_target = is_loop_latch
            && pred_count[target] == 1
            && !function.blocks[target].landing
            && target != 0
            && target > b + 1
            && function.blocks[target].count > 0
            && function.locations.is_empty();
        prepends.clear();
        let mut prepend_written = 0u32;
        let mut prepend_read = 0u32;
        let mut touched_in_latch = 0u32;
        let mut leading = 0u32;

        for mov_idx in l_first..l_end {
            let mov_inst = function.insts[mov_idx as usize];
            let mop = opcode(&mov_inst);
            if mop == Op::Nop {
                continue;
            }
            if mop != Op::Mov
                || leading >= 4
                || mov_inst.flags & MF_VOLATILE.0 != 0
                || mov_inst.nops != 2
                || !plain_gpr(&mov_inst.ops[0])
                || !plain_gpr(&mov_inst.ops[1])
            {
                break;
            }
            leading += 1;
            let reg = mov_inst.ops[0].reg;
            let tmp = mov_inst.ops[1].reg;
            let live_after = live_after_latch[(mov_idx - l_first) as usize];
            if reg == RSP
                || reg == tmp
                || (touched_in_latch & (gpr_bit(reg) | gpr_bit(tmp))) != 0
                || (live_after & gpr_bit(tmp)) != 0
            {
                touched_in_latch |= gpr_bit(reg) | gpr_bit(tmp);
                continue;
            }
            let tmp_live_on_target = (target_live_in & gpr_bit(tmp)) != 0;
            if tmp_live_on_target
                && (!can_prepend_target
                    || (prepend_written & gpr_bit(reg)) != 0
                    || (prepend_read & gpr_bit(tmp)) != 0)
            {
                touched_in_latch |= gpr_bit(reg) | gpr_bit(tmp);
                continue;
            }
            // Scan backwards in `b` from `jcc_idx` for `lea tmp, [reg + disp]`.
            let mut found_lea = None;
            let mut scanned = 0u32;
            for k in (blk.first..jcc_idx).rev() {
                let cand = function.insts[k as usize];
                if opcode(&cand) == Op::Nop {
                    continue;
                }
                scanned += 1;
                if scanned > 16 {
                    break;
                }
                if let Some((lea_tmp, lea_reg, disp, lea_ty)) = is_step_lea(&cand)
                    && lea_tmp == tmp
                    && lea_reg == reg
                {
                    if let Some(new_ty) = lea_mov_result_type(lea_ty, mov_inst.r#type) {
                        found_lea = Some((k, disp, new_ty, cand));
                    }
                    break;
                }
                if inst_blocks_lea_sink(&cand, reg, tmp) {
                    break;
                }
            }
            if let Some((lea_idx, disp, new_ty, lea_inst)) = found_lea {
                if tmp_live_on_target {
                    prepends.push(lea_inst);
                    prepend_written |= gpr_bit(tmp);
                    prepend_read |= gpr_bit(reg);
                }
                let lea_slot = &mut function.insts[lea_idx as usize];
                lea_slot.op = Op::Nop;
                lea_slot.nops = 0;
                lea_slot.ops[0] = Operand::default();
                lea_slot.ops[1] = Operand::default();
                lea_slot.ops[2] = Operand::default();

                let mov_slot = &mut function.insts[mov_idx as usize];
                mov_slot.op = Op::Lea;
                mov_slot.r#type = new_ty;
                mov_slot.nops = 2;
                mov_slot.ops[0] = Operand::make_reg(reg);
                mov_slot.ops[1] = Operand::make_mem(reg, disp, kNoReg, 1);

                touched_in_latch |= gpr_bit(reg) | gpr_bit(tmp);
                changed = changed.wrapping_add(1);
            } else {
                touched_in_latch |= gpr_bit(reg) | gpr_bit(tmp);
            }
        }

        if !prepends.is_empty() {
            let tb = function.blocks[target];
            let new_first = function.insts.len() as u32;
            let extra = prepends.len() as u32;
            function.insts.reserve((extra + tb.count) as usize);
            for inst in &prepends {
                function.insts.push(*inst);
            }
            for k in tb.first..tb.first.wrapping_add(tb.count) {
                let copy = function.insts[k as usize];
                function.insts.push(copy);
            }
            function.blocks[target].first = new_first;
            function.blocks[target].count = tb.count.wrapping_add(extra);
        }
    }
    changed
}

fn sweep_dead_gpr_block(
    function: &mut Function,
    block: Block,
    live_in: &[u32],
    mut live: u32,
    held: u32,
) -> u32 {
    let end = block.first.wrapping_add(block.count);
    let mut removed = 0u32;
    let mut flags_live = true;
    for i in (block.first..end).rev() {
        let inst = function.insts[i as usize];
        let op = opcode(&inst);
        if op == Op::Nop {
            continue;
        }
        let dead = inst.flags & MF_VOLATILE.0 == 0
            && if !flags_live && matches!(op, Op::Cmp | Op::Test | Op::Bt) {
                inst.nops >= 2
                    && (0..inst.nops as usize)
                        .all(|k| matches!(inst.ops[k].kind, OperandKind::Reg | OperandKind::Imm))
            } else if op == Op::Cqo {
                (live & gpr_bit(RDX)) == 0
            } else if inst.nops >= 1
                && plain_gpr(&inst.ops[0])
                && inst.ops[0].reg != RSP
                && (live & gpr_bit(inst.ops[0].reg)) == 0
            {
                match op {
                    Op::Mov => {
                        inst.nops >= 2
                            && (inst.ops[1].kind == OperandKind::Reg
                                || inst.ops[1].kind == OperandKind::Imm
                                || (inst.ops[1].kind == OperandKind::Symbol
                                    && matches!(
                                        inst.ops[1].access,
                                        SymbolAccess::Direct | SymbolAccess::Got
                                    )))
                    }
                    Op::Lea => inst.nops >= 2,
                    Op::Movzx | Op::Cmov => inst.nops >= 2 && plain_gpr(&inst.ops[1]),
                    Op::Sext => inst.nops == 1 || (inst.nops >= 2 && plain_gpr(&inst.ops[1])),
                    Op::Zext if inst.r#type != TypeKind::I1 => {
                        inst.nops == 1 || (inst.nops >= 2 && plain_gpr(&inst.ops[1]))
                    }
                    Op::Not | Op::Setcc => true,
                    Op::Bswap if inst.r#type != TypeKind::I16 && inst.r#type != TypeKind::U16 => {
                        true
                    }
                    Op::FMov => {
                        inst.nops >= 2
                            && inst.ops[1].kind == OperandKind::Reg
                            && is_xmm(inst.ops[1].reg)
                    }
                    Op::Zext if !flags_live => inst.nops == 1,
                    Op::Add
                    | Op::Sub
                    | Op::And
                    | Op::Or
                    | Op::Xor
                    | Op::Shl
                    | Op::Shr
                    | Op::Sar
                    | Op::Rol
                    | Op::Ror
                        if !flags_live =>
                    {
                        inst.nops >= 2
                            && matches!(inst.ops[1].kind, OperandKind::Reg | OperandKind::Imm)
                    }
                    Op::Neg | Op::Bswap if !flags_live => true,
                    Op::Imul if !flags_live => {
                        inst.nops >= 2
                            && (1..inst.nops as usize).all(|k| {
                                matches!(inst.ops[k].kind, OperandKind::Reg | OperandKind::Imm)
                            })
                    }
                    Op::Bsf | Op::Bsr | Op::Popcnt if !flags_live => {
                        inst.nops >= 2 && plain_gpr(&inst.ops[1])
                    }
                    _ => false,
                }
            } else {
                false
            };
        if dead {
            let slot = &mut function.insts[i as usize];
            slot.op = Op::Nop;
            slot.nops = 0;
            slot.ops[0] = Operand::default();
            slot.ops[1] = Operand::default();
            slot.ops[2] = Operand::default();
            removed = removed.wrapping_add(1);
            continue;
        }
        if op == Op::Mov
            && inst.flags & MF_VOLATILE.0 == 0
            && inst.nops == 2
            && plain_gpr(&inst.ops[0])
            && plain_gpr(&inst.ops[1])
            && inst.ops[0].reg != RSP
            && inst.ops[0].reg != inst.ops[1].reg
            && (live & gpr_bit(inst.ops[1].reg)) == 0
        {
            let dst = inst.ops[0].reg;
            let src = inst.ops[1].reg;
            let mut p = i;
            while p > block.first && opcode(&function.insts[(p - 1) as usize]) == Op::Nop {
                p -= 1;
            }
            if p > block.first
                && can_retarget_dead_copy_producer(&function.insts[(p - 1) as usize], src)
            {
                let prod = &mut function.insts[(p - 1) as usize];
                prod.ops[0].reg = dst;
                if opcode(prod) == Op::Mov
                    && prod.nops == 2
                    && plain_gpr(&prod.ops[1])
                    && prod.ops[1].reg == dst
                {
                    prod.op = Op::Nop;
                    prod.nops = 0;
                    prod.ops[0] = Operand::default();
                    prod.ops[1] = Operand::default();
                    removed = removed.wrapping_add(1);
                }
                let slot = &mut function.insts[i as usize];
                slot.op = Op::Nop;
                slot.nops = 0;
                slot.ops[0] = Operand::default();
                slot.ops[1] = Operand::default();
                slot.ops[2] = Operand::default();
                removed = removed.wrapping_add(1);
                continue;
            }
            // Intra-block step sinking: `lea tmp, [reg + disp]; ...; mov reg, tmp`
            // (with `tmp` dead after `mov` and untouched in between) -> `lea reg, [reg + disp]`.
            let mut found_lea = None;
            let mut scanned = 0u32;
            for k in (block.first..i).rev() {
                let cand = function.insts[k as usize];
                if opcode(&cand) == Op::Nop {
                    continue;
                }
                scanned += 1;
                if scanned > 16 {
                    break;
                }
                if let Some((lea_tmp, lea_reg, disp, lea_ty)) = is_step_lea(&cand)
                    && lea_tmp == src
                    && lea_reg == dst
                {
                    if let Some(new_ty) = lea_mov_result_type(lea_ty, inst.r#type) {
                        found_lea = Some((k, disp, new_ty));
                    }
                    break;
                }
                if inst_blocks_lea_sink(&cand, dst, src) {
                    break;
                }
            }
            if let Some((lea_idx, disp, new_ty)) = found_lea {
                let lea_slot = &mut function.insts[lea_idx as usize];
                lea_slot.op = Op::Nop;
                lea_slot.nops = 0;
                lea_slot.ops[0] = Operand::default();
                lea_slot.ops[1] = Operand::default();
                lea_slot.ops[2] = Operand::default();
                let mov_slot = &mut function.insts[i as usize];
                mov_slot.op = Op::Lea;
                mov_slot.r#type = new_ty;
                mov_slot.nops = 2;
                mov_slot.ops[0] = Operand::make_reg(dst);
                mov_slot.ops[1] = Operand::make_mem(dst, disp, kNoReg, 1);
                removed = removed.wrapping_add(1);
                let updated = function.insts[i as usize];
                live = gpr_live_before(
                    &updated,
                    &function.eh.landings,
                    &function.jump_targets,
                    live_in,
                    live,
                ) | held;
                continue;
            }
        }
        let mut inst = inst;
        if inst.nops == 2 && matches!(op, Op::Store | Op::Load | Op::Cmp) {
            let mem_idx = match op {
                Op::Store if inst.ops[0].kind == OperandKind::Mem => Some(0usize),
                Op::Load if inst.ops[1].kind == OperandKind::Mem => Some(1usize),
                Op::Cmp if inst.ops[0].kind == OperandKind::Mem => Some(0usize),
                Op::Cmp if inst.ops[1].kind == OperandKind::Mem => Some(1usize),
                _ => None,
            };
            if let Some(mi) = mem_idx {
                let m = inst.ops[mi];
                let other = inst.ops[1 - mi];
                if m.reg < 16 && m.reg != RSP && m.index == kNoReg && m.symbol == kNoId {
                    let dst = m.reg;
                    let dst_dead = if op == Op::Load {
                        (live & gpr_bit(dst)) == 0 || (plain_gpr(&other) && other.reg == dst)
                    } else {
                        (live & gpr_bit(dst)) == 0 && !other.uses_reg(dst)
                    };
                    if dst_dead {
                        let mut p = i;
                        while p > block.first
                            && opcode(&function.insts[(p - 1) as usize]) == Op::Nop
                        {
                            p -= 1;
                        }
                        if p > block.first {
                            let prod = function.insts[(p - 1) as usize];
                            if opcode(&prod) == Op::Lea
                                && prod.flags & MF_VOLATILE.0 == 0
                                && prod.nops >= 2
                                && wide_kind(prod.r#type)
                                && plain_gpr(&prod.ops[0])
                                && prod.ops[0].reg == dst
                            {
                                let src = prod.ops[1];
                                if src.kind == OperandKind::Mem
                                    && src.symbol == kNoId
                                    && src.reg < 16
                                    && src.reg != RSP
                                    && (src.index == kNoReg || (src.index < 16 && src.index != RSP))
                                    && matches!(src.scale, 1 | 2 | 4 | 8)
                                    && let Some(disp) = src.disp.checked_add(m.disp)
                                {
                                    let mut folded = src;
                                    folded.disp = disp;
                                    function.insts[i as usize].ops[mi] = folded;
                                    let slot = &mut function.insts[(p - 1) as usize];
                                    slot.op = Op::Nop;
                                    slot.nops = 0;
                                    slot.ops[0] = Operand::default();
                                    slot.ops[1] = Operand::default();
                                    slot.ops[2] = Operand::default();
                                    removed = removed.wrapping_add(1);
                                    inst = function.insts[i as usize];
                                }
                            }
                        }
                    }
                }
            }
        }
        live = gpr_live_before(
            &inst,
            &function.eh.landings,
            &function.jump_targets,
            live_in,
            live,
        ) | held;
        match op {
            Op::Nop
            | Op::Mov
            | Op::Load
            | Op::Store
            | Op::Lea
            | Op::Movzx
            | Op::Sext
            | Op::Not
            | Op::FMov
            | Op::Prologue
            | Op::Cqo => {}
            Op::Zext if inst.r#type != TypeKind::I1 => {}
            Op::Add | Op::Sub | Op::Or | Op::Xor
                if inst.nops >= 2
                    && inst.ops[1].kind == OperandKind::Imm
                    && matches!(inst.ops[1].imm, -1..=1) =>
            {
                flags_live = true;
            }
            Op::Zext
            | Op::Cmp
            | Op::Test
            | Op::FCmp
            | Op::Add
            | Op::Sub
            | Op::And
            | Op::Or
            | Op::Xor
            | Op::Neg
            | Op::Call
            | Op::Ret
            | Op::FRet
            | Op::TailJump
            | Op::Jmp
            | Op::JumpTable
            | Op::IndirectJump
            | Op::Trap => flags_live = false,
            _ => flags_live = true,
        }
    }
    removed
}

pub fn drop_dead_gpr_writes(function: &mut Function) -> u32 {
    if function.word_bytes != 8
        || !function.assembly.is_null()
        || function.eh_records_pushed
        || !function.code_labels.is_empty()
        || function.blocks.is_empty()
        || (function.preserve_mask & kCallerSavedGprs) != 0
    {
        return 0;
    }
    let held = gpr_bit(RSP)
        | if function.omit_frame_pointer {
            0
        } else {
            gpr_bit(RBP)
        }
        | reserved_gprs(function);
    if function.blocks.len() == 1 {
        let block = function.blocks[0];
        let live = if block_falls_through(&function.insts, &block) {
            kAllGprs
        } else {
            0
        } | held;
        return sweep_dead_gpr_block(function, block, &[], live, held);
    }
    let mut removed = 0u32;
    for sweep in 0..2 {
        let live_in = compute_gpr_live_in(function);
        if live_in.is_empty() {
            break;
        }
        let mut sweep_removed = if sweep == 0 {
            sink_lea_steps_across_jcc(function, &live_in, held)
        } else {
            0
        };
        let live_in = if sweep_removed != 0 {
            compute_gpr_live_in(function)
        } else {
            live_in
        };
        if live_in.is_empty() {
            removed = removed.wrapping_add(sweep_removed);
            break;
        }
        for b in (0..function.blocks.len()).rev() {
            let block = function.blocks[b];
            let live = if block_falls_through(&function.insts, &block) {
                live_entry(&live_in, (b as u32).wrapping_add(1))
            } else {
                0
            } | held;
            sweep_removed = sweep_removed
                .wrapping_add(sweep_dead_gpr_block(function, block, &live_in, live, held));
        }
        removed = removed.wrapping_add(sweep_removed);
        if sweep_removed == 0 {
            break;
        }
    }
    removed
}

pub(super) fn forward_register_copy(
    insts: &mut [Inst],
    i: u32,
    end: u32,
    o2_plus: bool,
    live_in: &[u32],
    live_out: u32,
) -> bool {
    let d = insts[i as usize].ops[0].reg;
    let s = insts[i as usize].ops[1].reg;
    if d == s || d == RSP || d == RBP || s == RSP || s == RBP || s == R10 || s == R11 {
        return false;
    }
    let mut dirty = false;
    let mut killed = false;
    let mut last = i;
    let mut j = i + 1;
    while j < end && j - i <= 24 && !killed {
        let next = &insts[j as usize];
        if opcode(next) == Op::Nop {
            j += 1;
            continue;
        }
        if o2_plus && !live_in.is_empty() {
            match opcode(next) {
                Op::Jcc => {
                    if next.ops[0].kind == OperandKind::Label
                        && (live_entry(live_in, next.ops[0].symbol) & gpr_bit(d)) == 0
                    {
                        j += 1;
                        continue;
                    }
                    return false;
                }
                Op::Jmp => {
                    if next.ops[0].kind == OperandKind::Label
                        && (live_entry(live_in, next.ops[0].symbol) & gpr_bit(d)) == 0
                    {
                        killed = true;
                        break;
                    }
                    return false;
                }
                Op::Ret => {
                    if d != RAX && d != RDX && !reads_reg(next, d) {
                        killed = true;
                        break;
                    }
                    return false;
                }
                Op::FRet | Op::Trap => {
                    if !reads_reg(next, d) {
                        killed = true;
                        break;
                    }
                    return false;
                }
                Op::Call => {
                    if next.eh == 0
                        && kCallerSavedGprs & gpr_bit(d) != 0
                        && (next.aux & gpr_bit(d)) == 0
                        && !next.ops[0].uses_reg(d)
                    {
                        killed = true;
                        break;
                    }
                    return false;
                }
                _ => {}
            }
        }
        let ok_non_simple = o2_plus
            && next.flags & MF_VOLATILE.0 == 0
            && ((opcode(next) == Op::Mov
                && next.nops == 2
                && plain_gpr(&next.ops[0])
                && next.ops[1].kind == OperandKind::Symbol
                && matches!(next.ops[1].access, SymbolAccess::Direct | SymbolAccess::Got))
                || (opcode(next) == Op::FMov
                    && next.ops[0].kind == OperandKind::Reg
                    && is_xmm(next.ops[0].reg)));
        if !simple_inst(next) && !ok_non_simple {
            return false;
        }
        let counted = opcode(next) >= Op::Shl
            && opcode(next) <= Op::Ror
            && next.ops[1].kind != OperandKind::Imm;
        let w = written_reg(next);
        if reads_reg(next, d) || (counted && d == RCX) {
            if dirty || counted || (w == d && reads_destination(next)) {
                return false;
            }
            last = j;
        }
        killed = w == d;
        dirty = dirty || w == s;
        j += 1;
    }
    if !killed && o2_plus && !live_in.is_empty() && j == end && (live_out & gpr_bit(d)) == 0 {
        killed = true;
    }
    if !killed {
        return false;
    }
    for k in i + 1..=last {
        let next = &mut insts[k as usize];
        let writes = written_reg(next) == d;
        for n in 0..next.nops as usize {
            let op = &mut next.ops[n];
            if op.kind == OperandKind::Mem {
                if op.reg == d {
                    op.reg = s;
                }
                if op.index == d {
                    op.index = s;
                }
            } else if op.kind == OperandKind::Reg && op.reg == d && !(n == 0 && writes) {
                op.reg = s;
            }
        }
    }
    insts[i as usize].op = Op::Nop;
    insts[i as usize].nops = 0;
    insts[i as usize].ops[0] = Operand::default();
    insts[i as usize].ops[1] = Operand::default();
    true
}
pub(super) fn narrow_to_u32(insts: &mut [Inst], k: u32, r: Reg, end: u32) -> bool {
    let w = insts[k as usize];
    if !simple_inst(&w) || written_reg(&w) != r || w.flags & MF_VOLATILE.0 != 0 {
        return false;
    }
    let src = w.ops[1];
    match opcode(&w) {
        Op::Mov => {
            if src.kind == OperandKind::Reg && src.reg < 16 {
                insts[k as usize].op = Op::Zext;
                insts[k as usize].r#type = TypeKind::U32;
                return true;
            }
            if src.kind != OperandKind::Imm {
                return false;
            }
            insts[k as usize].ops[1].imm = src.imm as u32 as i64;
            true
        }
        Op::Load => {
            if register_bytes(w.r#type) < 4
                || w.r#type == TypeKind::F32
                || w.r#type == TypeKind::F64
            {
                return false;
            }
            insts[k as usize].r#type = TypeKind::U32;
            true
        }
        Op::Lea => {
            if !wide_kind(w.r#type) {
                return false;
            }
            insts[k as usize].r#type = TypeKind::I32;
            true
        }
        Op::Shl | Op::Add | Op::Sub | Op::And | Op::Or | Op::Xor | Op::Imul | Op::Neg | Op::Not => {
            if opcode(&w) == Op::Shl
                && (src.kind != OperandKind::Imm || src.imm < 0 || src.imm >= 32)
            {
                return false;
            }
            if !wide_kind(w.r#type) || !flags_dead_after(insts, k, end) {
                return false;
            }
            insts[k as usize].r#type = TypeKind::U32;
            true
        }
        _ => false,
    }
}
pub fn fuse_adds_and_extensions(function: &mut Function, returns: bool, o2_plus: bool) -> u32 {
    let omit_fp = function.omit_frame_pointer;
    let live_in = if returns {
        compute_gpr_live_in(function)
    } else {
        Vec::new()
    };
    let insts = &mut function.insts;
    let exits = if returns { &function.blocks[..] } else { &[] };
    let mut removed = 0u32;
    for (b, block) in function.blocks.iter().enumerate() {
        let end = block.first + block.count;
        let live_out = if live_in.is_empty() {
            kAllGprs
        } else if block_falls_through(insts, block) {
            live_entry(&live_in, (b as u32).wrapping_add(1))
        } else {
            0
        };
        let mut known = 0u32;
        for i in block.first..end {
            if fold_load_address(insts, i, end, omit_fp, exits, o2_plus, &live_in, live_out) {
                removed = removed.wrapping_add(1);
                continue;
            }
            let scaled = if plain_gpr(&insts[i as usize].ops[0]) {
                insts[i as usize].ops[0].reg
            } else {
                kNoReg
            };
            if fuse_scaled_add(insts, i, end, exits, o2_plus) {
                known &= !(1u32 << scaled);
                removed = removed.wrapping_add(1);
                continue;
            }
            let mut inst = insts[i as usize];
            let mut j = i + 1;
            if opcode(&inst) == Op::Add && plain_gpr(&inst.ops[0]) {
                while j < end
                    && !reads_or_writes(&insts[j as usize], inst.ops[0].reg)
                    && opcode(&insts[j as usize]) != Op::Jcc
                    && opcode(&insts[j as usize]) != Op::Setcc
                    && opcode(&insts[j as usize]) != Op::Jmp
                    && opcode(&insts[j as usize]) != Op::Call
                {
                    j += 1;
                }
            }
            if fuse_add_pair(insts, i, j, end) {
                removed = removed.wrapping_add(1);
                continue;
            }
            if opcode(&inst) == Op::Lea
                && plain_gpr(&inst.ops[0])
                && inst.ops[1].kind == OperandKind::Mem
                && inst.ops[1].index == kNoReg
                && inst.ops[1].symbol == kNoId
                && inst.ops[1].reg < 16
                && inst.ops[1].reg != inst.ops[0].reg
            {
                let b = inst.ops[0].reg;
                let a = inst.ops[1].reg;
                let mut k = i + 1;
                while k < end
                    && !reads_or_writes(&insts[k as usize], b)
                    && written_reg(&insts[k as usize]) != a
                    && opcode(&insts[k as usize]) != Op::Jcc
                    && opcode(&insts[k as usize]) != Op::Setcc
                    && opcode(&insts[k as usize]) != Op::Jmp
                    && opcode(&insts[k as usize]) != Op::Call
                    && simple_inst(&insts[k as usize])
                {
                    k += 1;
                }
                let narrow = inst.r#type == TypeKind::I32;
                if k < end
                    && opcode(&insts[k as usize]) == Op::Add
                    && plain_gpr(&insts[k as usize].ops[0])
                    && insts[k as usize].ops[0].reg == b
                    && plain_gpr(&insts[k as usize].ops[1])
                    && insts[k as usize].ops[1].reg != b
                    && insts[k as usize].ops[1].reg != RSP
                    && (if narrow {
                        narrow_kind(insts[k as usize].r#type)
                    } else {
                        inst.r#type == TypeKind::Void && wide_kind(insts[k as usize].r#type)
                    })
                    && flags_dead_after(insts, k, end)
                {
                    let other = &mut insts[k as usize];
                    let r = other.ops[1].reg;
                    other.op = Op::Lea;
                    other.r#type = inst.r#type;
                    other.ops[1] = Operand::make_mem(a, inst.ops[1].disp, r, 1);
                    let inst = &mut insts[i as usize];
                    inst.op = Op::Nop;
                    inst.nops = 0;
                    inst.ops[0] = Operand::default();
                    inst.ops[1] = Operand::default();
                    removed = removed.wrapping_add(1);
                    continue;
                }
            }
            if (opcode(&inst) == Op::Mov || (opcode(&inst) == Op::Zext && narrow_kind(inst.r#type)))
                && inst.nops == 2
                && plain_gpr(&inst.ops[0])
                && plain_gpr(&inst.ops[1])
                && (opcode(&inst) == Op::Mov || (known >> inst.ops[1].reg) & 1 != 0)
            {
                if forward_register_copy(insts, i, end, o2_plus, &live_in, live_out) {
                    removed = removed.wrapping_add(1);
                    continue;
                }
                if opcode(&inst) == Op::Zext && fuse_copy_into_lea(insts, i, end, o2_plus) {
                    removed = removed.wrapping_add(1);
                }
                inst = insts[i as usize];
            }
            let in_place_zext = opcode(&inst) == Op::Zext
                && narrow_kind(inst.r#type)
                && plain_gpr(&inst.ops[0])
                && (inst.nops == 1
                    || (inst.ops[1].kind == OperandKind::Reg
                        && inst.ops[1].reg == inst.ops[0].reg));
            let following_narrow =
                in_place_zext && j < end && consumes_low32(&insts[j as usize], inst.ops[0].reg);
            let mut w = i;
            if in_place_zext && (known >> inst.ops[0].reg) & 1 == 0 {
                while w > block.first
                    && i - w < 16
                    && !reads_or_writes(&insts[w as usize - 1], inst.ops[0].reg)
                {
                    w -= 1;
                }
            }
            if in_place_zext
                && ((known >> inst.ops[0].reg) & 1 != 0
                    || (w > block.first && narrow_to_u32(insts, w - 1, inst.ops[0].reg, end))
                    || following_narrow)
            {
                if !following_narrow && inst.ops[0].reg != R10 && inst.ops[0].reg != R11 {
                    known |= 1u32 << inst.ops[0].reg;
                }
                let inst = &mut insts[i as usize];
                inst.op = Op::Nop;
                inst.nops = 0;
                inst.ops[0] = Operand::default();
                inst.ops[1] = Operand::default();
                removed = removed.wrapping_add(1);
                continue;
            }
            match opcode(&inst) {
                Op::Store | Op::Cmp | Op::Test | Op::Bt | Op::Nop | Op::Jcc | Op::Jmp => {}
                Op::Mov
                | Op::Load
                | Op::Lea
                | Op::Add
                | Op::Sub
                | Op::And
                | Op::Or
                | Op::Xor
                | Op::Imul
                | Op::Neg
                | Op::Not
                | Op::Shl
                | Op::Shr
                | Op::Sar
                | Op::Rol
                | Op::Ror
                | Op::Cmov
                | Op::Movzx
                | Op::Sext
                | Op::Zext
                | Op::Setcc
                | Op::Bsf
                | Op::Bsr
                | Op::Popcnt
                | Op::Bswap
                | Op::Vector => {
                    if plain_gpr(&inst.ops[0]) {
                        let w = inst.ops[0].reg;
                        let zero = if opcode(&inst) == Op::Setcc {
                            known >> w & 1 != 0
                        } else {
                            zeroes_upper(&inst, known)
                        };
                        known = if zero && w != R10 && w != R11 {
                            known | (1u32 << w)
                        } else {
                            known & !(1u32 << w)
                        };
                    } else if inst.ops[0].kind == OperandKind::Reg && inst.ops[0].reg < 16 {
                        known = 0;
                    }
                }
                _ => known = 0,
            }
        }
    }
    if function.o3_layout && function.word_bytes == 8 {
        removed = removed.wrapping_add(narrow_high_word_loads(function));
    }
    if function.o3_layout
        && function.word_bytes == 8
        && function.assembly.is_null()
        && !function.eh_records_pushed
        && function.code_labels.is_empty()
        && function.blocks.len() > 1
    {
        removed = removed.wrapping_add(eliminate_redundant_cross_block_moves(function));
    }
    removed
}
fn fuse_add_pair(insts: &mut [Inst], i: u32, j: u32, end: u32) -> bool {
    let inst = insts[i as usize];
    if opcode(&inst) == Op::Add
        && j < end
        && plain_gpr(&inst.ops[0])
        && opcode(&insts[j as usize]) == Op::Add
        && plain_gpr(&insts[j as usize].ops[0])
        && insts[j as usize].ops[0].reg == inst.ops[0].reg
        && ((narrow_kind(inst.r#type) && narrow_kind(insts[j as usize].r#type))
            || (wide_kind(inst.r#type) && wide_kind(insts[j as usize].r#type)))
        && flags_dead_after(insts, j, end)
    {
        let other = insts[j as usize];
        let b = inst.ops[0].reg;
        let imm = if inst.ops[1].kind == OperandKind::Imm {
            inst.ops[1]
        } else {
            other.ops[1]
        };
        let reg = if inst.ops[1].kind == OperandKind::Imm {
            other.ops[1]
        } else {
            inst.ops[1]
        };
        let narrow = narrow_kind(inst.r#type);
        if imm.kind == OperandKind::Imm
            && (narrow || (imm.imm >= i32::MIN as i64 && imm.imm <= i32::MAX as i64))
            && plain_gpr(&reg)
            && reg.reg != b
            && reg.reg != RSP
            && (j == i + 1 || inst.ops[1].kind == OperandKind::Imm)
        {
            let disp = imm.imm as u32 as i32;
            let other = &mut insts[j as usize];
            other.op = Op::Lea;
            other.r#type = if narrow {
                TypeKind::I32
            } else {
                TypeKind::Void
            };
            other.ops[1] =
                Operand::make_mem(b, if narrow { disp } else { imm.imm as i32 }, reg.reg, 1);
            let inst = &mut insts[i as usize];
            inst.op = Op::Nop;
            inst.nops = 0;
            inst.ops[0] = Operand::default();
            inst.ops[1] = Operand::default();
            return true;
        }
    }

    false
}

// Narrow `mov 0xN(base), %r64; ...; shr $32, %r64` into a zero-extending
// 32-bit load `mov 0xN+4(base), %r32` when `%r64` is untouched in between
// and flags are dead after the shift.
fn narrow_high_word_loads(function: &mut Function) -> u32 {
    let mut removed = 0u32;
    let block_count = function.blocks.len();
    for b in 0..block_count {
        let block = function.blocks[b];
        let start = block.first;
        let end = start.wrapping_add(block.count);
        let mut i = start;
        while i < end {
            let load = function.insts[i as usize];
            if opcode(&load) == Op::Load
                && load.flags & MF_VOLATILE.0 == 0
                && matches!(load.r#type, TypeKind::I64 | TypeKind::Ptr)
                && load.nops >= 2
                && plain_gpr(&load.ops[0])
                && load.ops[1].kind == OperandKind::Mem
                && load.ops[1].symbol == kNoId
                && load.ops[1].disp <= i32::MAX - 4
            {
                let reg = load.ops[0].reg;
                let limit = end.min(i.wrapping_add(6));
                let mut j = i.wrapping_add(1);
                while j < limit {
                    let cand = function.insts[j as usize];
                    if opcode(&cand) == Op::Shr
                        && cand.r#type == TypeKind::I64
                        && cand.nops >= 2
                        && plain_gpr(&cand.ops[0])
                        && cand.ops[0].reg == reg
                        && cand.ops[1].kind == OperandKind::Imm
                        && cand.ops[1].imm == 32
                        && flags_dead_after_o2(&function.insts, j, end, true)
                    {
                        let ld = &mut function.insts[i as usize];
                        ld.r#type = TypeKind::U32;
                        ld.ops[1].disp = ld.ops[1].disp.wrapping_add(4);
                        let sh = &mut function.insts[j as usize];
                        sh.op = Op::Nop;
                        sh.nops = 0;
                        sh.ops[0] = Operand::default();
                        sh.ops[1] = Operand::default();
                        removed = removed.wrapping_add(1);
                        break;
                    }
                    if opcode(&cand) == Op::Nop {
                        j = j.wrapping_add(1);
                        continue;
                    }
                    if !simple_inst(&cand) || reads_reg(&cand, reg) || written_reg(&cand) == reg {
                        break;
                    }
                    j = j.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
    }
    removed
}

fn eliminate_redundant_cross_block_moves(function: &mut Function) -> u32 {
    const NO_EQ: u8 = 0xff;
    let count = function.blocks.len();
    let mut pred_count = Vec::new();
    if vector::resize(&mut pred_count, count, 0u16).is_err() {
        return 0;
    }
    pred_count[0] = 1;
    for landing in &function.eh.landings {
        for target in [landing.pad, landing.select] {
            if target != kNoId && (target as usize) < count {
                pred_count[target as usize] = pred_count[target as usize].saturating_add(2);
            }
        }
    }
    for b in 0..count {
        let block = &function.blocks[b];
        let end = block.first.wrapping_add(block.count);
        for i in block.first..end {
            let inst = &function.insts[i as usize];
            match opcode(inst) {
                Op::Jcc | Op::Jmp if inst.ops[0].kind == OperandKind::Label => {
                    let t = inst.ops[0].symbol as usize;
                    if t < count {
                        pred_count[t] = pred_count[t].saturating_add(1);
                    }
                }
                Op::JumpTable => {
                    let first = inst.ops[1].imm as usize;
                    let n = inst.aux as usize;
                    for &t in &function.jump_targets[first..first + n] {
                        if (t as usize) < count {
                            pred_count[t as usize] = pred_count[t as usize].saturating_add(1);
                        }
                    }
                }
                _ => {}
            }
        }
        if block_falls_through(&function.insts, block) && b + 1 < count {
            pred_count[b + 1] = pred_count[b + 1].saturating_add(1);
        }
    }
    let mut in_eq = Vec::new();
    if vector::resize(&mut in_eq, count, [NO_EQ; 16]).is_err() {
        return 0;
    }
    let invalidate = |eq: &mut [u8; 16], r: u8| {
        eq[r as usize] = NO_EQ;
        for slot in eq.iter_mut() {
            if *slot == r {
                *slot = NO_EQ;
            }
        }
    };
    let mut removed = 0u32;
    for b in 0..count {
        let block = function.blocks[b];
        let end = block.first.wrapping_add(block.count);
        let mut eq = if pred_count[b] == 1 {
            in_eq[b]
        } else {
            [NO_EQ; 16]
        };
        for i in block.first..end {
            let inst = function.insts[i as usize];
            match opcode(&inst) {
                Op::Nop | Op::Cmp | Op::Test | Op::Bt | Op::Store => {}
                Op::Jcc | Op::Jmp => {
                    if inst.ops[0].kind == OperandKind::Label {
                        let t = inst.ops[0].symbol as usize;
                        if t > b && t < count && pred_count[t] == 1 {
                            in_eq[t] = eq;
                        }
                    }
                }
                Op::Mov
                    if inst.nops == 2
                        && plain_gpr(&inst.ops[0])
                        && plain_gpr(&inst.ops[1])
                        && wide_kind(inst.r#type) =>
                {
                    let d = inst.ops[0].reg;
                    let s = inst.ops[1].reg;
                    if d == s || eq[d as usize] == s || eq[s as usize] == d {
                        let slot = &mut function.insts[i as usize];
                        slot.op = Op::Nop;
                        slot.nops = 0;
                        slot.ops[0] = Operand::default();
                        slot.ops[1] = Operand::default();
                        removed = removed.wrapping_add(1);
                    } else {
                        invalidate(&mut eq, d);
                        if d != RSP && s != RSP && d != R10 && d != R11 && s != R10 && s != R11 {
                            eq[d as usize] = s;
                        }
                    }
                }
                Op::Mov
                | Op::Load
                | Op::Lea
                | Op::Add
                | Op::Sub
                | Op::And
                | Op::Or
                | Op::Xor
                | Op::Imul
                | Op::Neg
                | Op::Not
                | Op::Shl
                | Op::Shr
                | Op::Sar
                | Op::Rol
                | Op::Ror
                | Op::Cmov
                | Op::Movzx
                | Op::Sext
                | Op::Zext
                | Op::Setcc
                | Op::Bsf
                | Op::Bsr
                | Op::Popcnt
                | Op::Bswap
                | Op::Vector => {
                    if inst.nops > 0 && inst.ops[0].kind == OperandKind::Reg {
                        let w = inst.ops[0].reg;
                        if w < 16 {
                            invalidate(&mut eq, w);
                        }
                    } else if inst.nops > 0 && inst.ops[0].kind != OperandKind::Mem {
                        eq = [NO_EQ; 16];
                    }
                }
                _ => {
                    eq = [NO_EQ; 16];
                }
            }
        }
        if block_falls_through(&function.insts, &block) && b + 1 < count && pred_count[b + 1] == 1 {
            in_eq[b + 1] = eq;
        }
    }
    removed
}
pub(super) fn fixed_frame(op: &Operand) -> bool {
    op.kind == OperandKind::Mem && op.reg == kFrame && op.index == kNoReg && op.symbol == kNoId
}
pub(super) fn frame_based(op: &Operand) -> bool {
    op.kind == OperandKind::Mem && (op.reg == kFrame || op.index == kFrame || op.reg == RSP)
}
pub(super) fn compose_halves(
    insts: &[Inst],
    src: &[ByteSource; 8],
    load: &Inst,
    out: &mut Vec<Inst>,
) -> Result<bool, BadAlloc> {
    let mut half = [Operand::default(); 2];
    for h in 0..2 {
        let s = src[4 * h];
        let mut value = 0u64;
        for p in 0..4 {
            let b = src[4 * h + p];
            if b.kind != s.kind
                || (if s.kind == ByteSourceKind::Imm {
                    false
                } else {
                    s.kind != ByteSourceKind::FromReg
                        || b.writer != s.writer
                        || b.offset != p as i32
                })
            {
                return Ok(false);
            }
            if s.kind == ByteSourceKind::Imm {
                value |= (b.value as u64) << (8 * p);
            }
        }
        if s.kind == ByteSourceKind::Imm {
            half[h] = Operand::make_imm(value as i64, 0);
        } else if register_bytes(insts[s.writer as usize].r#type) == 4 {
            half[h] = insts[s.writer as usize].ops[1];
        } else {
            return Ok(false);
        }
    }
    let to = load.ops[0].reg;
    let mut high = R11;
    if half[0].uses_reg(R11) || to == R11 {
        high = R10;
    }
    if half[0].uses_reg(high) || to == high {
        return Ok(false);
    }
    let mut inst = |op: Op, t: TypeKind, a: Operand, b: Operand| {
        let defaults = Inst::default();
        let mut i = Inst {
            op,
            r#type: t,
            nops: 2,
            ..defaults
        };
        i.ops[0] = a;
        i.ops[1] = b;
        vector::push(out, i)
    };
    let high_zero = half[1].kind == OperandKind::Imm && half[1].imm == 0;
    if !high_zero {
        if half[1].kind == OperandKind::Imm {
            let value = ((half[1].imm as u64) << 32) as i64;
            crate::compat::cpp_try!(inst(
                Op::Mov,
                TypeKind::Void,
                Operand::make_reg(high),
                Operand::make_imm(value, if value < 0 { -1 } else { 0 }),
            ));
        } else {
            crate::compat::cpp_try!(inst(
                Op::Mov,
                TypeKind::Void,
                Operand::make_reg(high),
                half[1],
            ));
            crate::compat::cpp_try!(inst(
                Op::Shl,
                TypeKind::I64,
                Operand::make_reg(high),
                Operand::make_imm(32, 0),
            ));
        }
    }
    if half[0].kind == OperandKind::Imm {
        crate::compat::cpp_try!(inst(Op::Mov, TypeKind::Void, load.ops[0], half[0]));
    } else {
        crate::compat::cpp_try!(inst(Op::Zext, TypeKind::U32, load.ops[0], half[0]));
    }
    if !high_zero {
        crate::compat::cpp_try!(inst(
            Op::Or,
            TypeKind::I64,
            load.ops[0],
            Operand::make_reg(high),
        ));
    }
    Ok(true)
}
pub(super) fn resolve_return_load(
    f: &Function,
    first: u32,
    end: u32,
    load: &Inst,
    (writes, escapes): (&mut Option<crate::compat::owned::Owned<FrameWrites>>, bool),
    out: &mut Inst,
    composed: Option<&mut Vec<Inst>>,
) -> Result<bool, BadAlloc> {
    let insts = &f.insts;
    let a = load.ops[1].disp;
    let w = register_bytes(load.r#type);
    let mut src = [ByteSource {
        kind: ByteSourceKind::Open,
        value: 0,
        writer: 0,
        offset: 0,
    }; 8];
    let mut open = w;
    let mut clobbered = 0u32;
    let mut memory_written = false;
    let overlaps = |lo: i32, hi: i32| lo < a.wrapping_add(w as i32) && a < hi;
    let mut i = end;
    while i > first && open != 0 {
        i -= 1;
        let inst = &insts[i as usize];
        if opcode(inst) == Op::Nop {
            continue;
        }
        if inst.flags & MF_VOLATILE.0 != 0 {
            break;
        }
        let store = opcode(inst) == Op::Store && fixed_frame(&inst.ops[0]);
        let zero = opcode(inst) == Op::ZeroBytes && fixed_frame(&inst.ops[0]);
        let copy = opcode(inst) == Op::CopyBytes
            && inst.flags & MF_COPY_DYNAMIC.0 == 0
            && inst.aux <= 16
            && fixed_frame(&inst.ops[0]);
        if store || zero || copy {
            let x = inst.ops[0].disp;
            let bytes = if store {
                register_bytes(inst.r#type) as i32
            } else {
                inst.aux as i32
            };
            let from = &inst.ops[1];
            let copy_ok = copy
                && !frame_based(from)
                && !memory_written
                && !(from.kind == OperandKind::Reg
                    && (from.reg >= 16 || clobbered & (1u32 << from.reg) != 0))
                && !(from.kind == OperandKind::Mem
                    && ((from.reg != kNoReg
                        && (from.reg >= 16 || clobbered & (1u32 << from.reg) != 0))
                        || (from.index != kNoReg
                            && (from.index >= 16 || clobbered & (1u32 << from.index) != 0))));
            for (p, source_byte) in src[..w as usize].iter_mut().enumerate() {
                let byte = a.wrapping_add(p as i32);
                if source_byte.kind != ByteSourceKind::Open
                    || byte < x
                    || byte >= x.wrapping_add(bytes)
                {
                    continue;
                }
                open -= 1;
                let s = source_byte;
                s.offset = byte - x;
                s.writer = i;
                if zero {
                    s.kind = ByteSourceKind::Imm;
                    s.value = 0;
                } else if copy {
                    s.kind = if copy_ok {
                        ByteSourceKind::FromCopy
                    } else {
                        ByteSourceKind::Bad
                    };
                } else if inst.ops[1].kind == OperandKind::Imm {
                    s.kind = ByteSourceKind::Imm;
                    s.value = ((inst.ops[1].imm as u64) >> (8 * s.offset)) as u8;
                } else if inst.ops[1].kind == OperandKind::Reg
                    && inst.ops[1].reg < 16
                    && clobbered & (1u32 << inst.ops[1].reg) == 0
                {
                    s.kind = ByteSourceKind::FromReg;
                } else {
                    s.kind = ByteSourceKind::Bad;
                }
            }
            if copy {
                clobbered |= kCopyScratch;
            }
            continue;
        }
        if !simple_inst(inst) {
            break;
        }
        if inst.ops[0].kind == OperandKind::Mem
            && opcode(inst) != Op::Cmp
            && opcode(inst) != Op::Test
            && opcode(inst) != Op::Bt
        {
            let to = &inst.ops[0];
            if fixed_frame(to) {
                if overlaps(
                    to.disp,
                    to.disp.wrapping_add(register_bytes(inst.r#type) as i32),
                ) {
                    break;
                }
            } else if frame_based(to) || escapes {
                // Once a frame address has been taken, a write through any
                // pointer may be a write to the bytes the load reads.
                break;
            } else {
                memory_written = true;
            }
        }
        let wr = written_reg(inst);
        if wr != kNoReg && wr < 16 {
            clobbered |= 1u32 << wr;
        }
    }
    for (p, source_byte) in src[..w as usize].iter_mut().enumerate() {
        if source_byte.kind != ByteSourceKind::Open {
            continue;
        }
        if writes.is_none() {
            *writes = Some(crate::compat::cpp_try!(
                crate::compat::owned::Owned::try_new_with(|| FrameWrites::new(f))
            ));
        }
        if writes
            .as_ref()
            .unwrap()
            .get()
            .written(a.wrapping_add(p as i32))
        {
            return Ok(false);
        }
        source_byte.kind = ByteSourceKind::Imm;
        source_byte.value = 0;
    }
    let kind = src[0].kind;
    for p in 0..w as usize {
        if src[p].kind != kind
            || src[p].kind == ByteSourceKind::Bad
            || (kind != ByteSourceKind::Imm
                && (src[p].writer != src[0].writer || src[p].offset != src[0].offset + p as i32))
        {
            return if w == 8 {
                if let Some(composed) = composed {
                    compose_halves(insts, &src, load, composed)
                } else {
                    Ok(false)
                }
            } else {
                Ok(false)
            };
        }
    }
    *out = Inst::default();
    out.nops = 2;
    out.ops[0] = load.ops[0];
    if kind == ByteSourceKind::Imm {
        let mut v = 0u64;
        for (p, source_byte) in src[..w as usize].iter().enumerate() {
            v |= (source_byte.value as u64) << (8 * p);
        }
        out.op = Op::Mov;
        out.r#type = TypeKind::Void;
        out.ops[1] = Operand::make_imm(v as i64, if (v as i64) < 0 { -1 } else { 0 });
        return Ok(true);
    }
    let writer = &insts[src[0].writer as usize];
    if src[0].offset != 0 && kind == ByteSourceKind::FromReg {
        return Ok(false);
    }
    if kind == ByteSourceKind::FromReg {
        out.ops[1] = writer.ops[1];
        if w == 8 {
            out.op = Op::Mov;
            out.r#type = TypeKind::Void;
        } else {
            out.op = Op::Zext;
            out.r#type = TypeKind::U32;
        }
        return Ok(true);
    }
    let from = &writer.ops[1];
    out.op = Op::Load;
    out.r#type = load.r#type;
    out.ops[1] = (if from.kind == OperandKind::Reg {
        Operand::make_mem(from.reg, 0, kNoReg, 1)
    } else {
        *from
    })
    .displaced(src[0].offset);
    Ok(true)
}
pub(super) fn forward_return_slots_once(function: &mut Function) -> Result<u32, BadAlloc> {
    // C++ retains a raw new pointer and deletes it only on normal return.
    // Preserve that lifetime on allocation exceptions after construction, too.
    let mut writes = std::mem::ManuallyDrop::new(None);
    let mut removed = 0u32;
    let mut escapes = function.variadic || function.eh_records_pushed;
    for inst in &function.insts {
        escapes = escapes
            || (opcode(inst) == Op::Lea && frame_based(&inst.ops[1]))
            || opcode(inst) == Op::EhPush;
    }
    for b in 0..function.blocks.len() {
        let block = function.blocks[b];
        if block.count == 0
            || opcode(&function.insts[(block.first + block.count - 1) as usize]) != Op::Ret
            || function.insts[(block.first + block.count - 1) as usize].flags & MF_FRAMELESS.0 != 0
        {
            continue;
        }
        let mut ret = block.first + block.count - 1;
        let mut at = [0u32; 2];
        let mut count = 0usize;
        let mut start = ret;
        let mut i = ret;
        while i > block.first {
            i -= 1;
            let inst = &function.insts[i as usize];
            if opcode(inst) == Op::Nop {
                continue;
            }
            if count == 2
                || (opcode(inst) != Op::Load && opcode(inst) != Op::Mov && opcode(inst) != Op::Zext)
                || inst.nops != 2
                || inst.ops[0].kind != OperandKind::Reg
                || (inst.ops[0].reg != RAX && inst.ops[0].reg != RDX)
                || (count == 1 && function.insts[at[0] as usize].ops[0].reg == inst.ops[0].reg)
                || inst.flags & MF_VOLATILE.0 != 0
                || (count == 1 && function.insts[at[0] as usize].ops[1].uses_reg(inst.ops[0].reg))
            {
                break;
            }
            at[count] = i;
            count += 1;
            start = i;
        }
        let mut now = [Inst::default(); 2];
        let mut changed = false;
        let mut composed = Vec::new();
        for k in 0..count {
            let inst = function.insts[at[k] as usize];
            now[k] = inst;
            if opcode(&inst) == Op::Load
                && fixed_frame(&inst.ops[1])
                && (register_bytes(inst.r#type) == 8 || inst.r#type == TypeKind::U32)
                && crate::compat::cpp_try!(resolve_return_load(
                    function,
                    block.first,
                    start,
                    &inst,
                    (&mut writes, escapes),
                    &mut now[k],
                    if count == 1 {
                        Some(&mut composed)
                    } else {
                        None
                    },
                ))
            {
                changed = true;
            }
        }
        if !changed {
            continue;
        }
        if !composed.is_empty() {
            let moved = function.insts.len() as u32;
            let capacity = function.insts.len() + block.count as usize + composed.len();
            crate::compat::cpp_try!(vector::reserve(&mut function.insts, capacity));
            for i in block.first..=ret {
                if i != at[0] {
                    let v = function.insts[i as usize];
                    crate::compat::cpp_try!(vector::push(&mut function.insts, v));
                } else {
                    crate::compat::cpp_try!(vector::insert_copy(&mut function.insts, &composed,));
                }
            }
            for i in block.first..=ret {
                function.insts[i as usize] = Inst::default();
                function.insts[i as usize].op = Op::Nop;
            }
            function.blocks[b].first = moved;
            function.blocks[b].count = function.insts.len() as u32 - moved;
            ret = function.blocks[b].first + function.blocks[b].count - 1;
            count = 0;
        }
        let reads = |inst: &Inst, r: Reg| {
            if inst.ops[1].kind == OperandKind::Reg {
                inst.ops[1].reg == r
            } else {
                inst.ops[1].uses_reg(r)
            }
        };
        if count == 2 {
            let first = now[1];
            let second = now[0];
            if reads(&second, first.ops[0].reg) {
                if !reads(&first, second.ops[0].reg) {
                    now.swap(0, 1);
                } else if opcode(&function.insts[at[0] as usize]) == Op::Load
                    && fixed_frame(&function.insts[at[0] as usize].ops[1])
                {
                    now[0] = function.insts[at[0] as usize];
                } else if opcode(&function.insts[at[1] as usize]) == Op::Load
                    && fixed_frame(&function.insts[at[1] as usize].ops[1])
                {
                    now[1] = function.insts[at[1] as usize];
                    now.swap(0, 1);
                } else {
                    continue;
                }
            }
        }
        for k in 0..count {
            function.insts[at[k] as usize] = now[k];
        }
        let mut read: Vec<(i32, i32)> = Vec::new();
        let read_overlaps = |lo: i32, hi: i32, read: &[(i32, i32)]| {
            for r in read {
                if lo < r.1 && r.0 < hi {
                    return true;
                }
            }
            false
        };
        let mut i = ret;
        while i > function.blocks[b].first {
            i -= 1;
            let inst = &mut function.insts[i as usize];
            if opcode(inst) == Op::Nop {
                continue;
            }
            if inst.flags & MF_VOLATILE.0 != 0 {
                break;
            }
            let store = opcode(inst) == Op::Store && fixed_frame(&inst.ops[0]);
            let zero = opcode(inst) == Op::ZeroBytes && fixed_frame(&inst.ops[0]);
            let copy = opcode(inst) == Op::CopyBytes
                && inst.flags & MF_COPY_DYNAMIC.0 == 0
                && fixed_frame(&inst.ops[0]);
            if store || zero || copy {
                let x = inst.ops[0].disp;
                let bytes = if store {
                    register_bytes(inst.r#type) as i32
                } else {
                    inst.aux as i32
                };
                if !read_overlaps(x, x.wrapping_add(bytes), &read) {
                    *inst = Inst::default();
                    inst.op = Op::Nop;
                    removed = removed.wrapping_add(1);
                    continue;
                }
                if !copy {
                    continue;
                }
                if fixed_frame(&inst.ops[1]) {
                    crate::compat::cpp_try!(vector::push(
                        &mut read,
                        (inst.ops[1].disp, inst.ops[1].disp.wrapping_add(bytes)),
                    ));
                } else if escapes || frame_based(&inst.ops[1]) {
                    break;
                }
                continue;
            }
            if !simple_inst(inst) {
                break;
            }
            let mut stop = false;
            let mut k = 0;
            while k < inst.nops as usize && !stop {
                let op = &inst.ops[k];
                if op.kind != OperandKind::Mem
                    || (k == 0 && opcode(inst) == Op::Store)
                    || (k == 1 && opcode(inst) == Op::Lea)
                {
                    k += 1;
                    continue;
                }
                if fixed_frame(op) {
                    crate::compat::cpp_try!(vector::push(
                        &mut read,
                        (
                            op.disp,
                            op.disp.wrapping_add(register_bytes(inst.r#type) as i32),
                        ),
                    ));
                } else {
                    stop = escapes || frame_based(op);
                }
                k += 1;
            }
            if stop {
                break;
            }
        }
    }
    drop(std::mem::ManuallyDrop::into_inner(writes));
    Ok(removed)
}
pub fn forward_return_slots(function: &mut Function) -> Result<u32, BadAlloc> {
    let removed = crate::compat::cpp_try!(forward_return_slots_once(function));
    if removed == 0 {
        Ok(0)
    } else {
        Ok(removed.wrapping_add(crate::compat::cpp_try!(
            forward_return_slots_once(function,)
        )))
    }
}
pub fn drop_unused_frame(function: &mut Function) -> bool {
    if !removable_frame_storage(function, false) {
        return false;
    }
    function.stack_size = 0;
    true
}
pub(super) fn decided_condition(cond: Cond, test: bool, mut a: u64, mut b: u64, bytes: u32) -> i32 {
    let mask = if bytes >= 8 {
        !0u64
    } else {
        (1u64 << (8 * bytes)) - 1
    };
    let sign = 1u64 << (8 * bytes - 1);
    a &= mask;
    b &= mask;
    let r = if test {
        a & b
    } else {
        a.wrapping_sub(b) & mask
    };
    let zf = r == 0;
    let sf = r & sign != 0;
    let cf = !test && a < b;
    let of = !test && ((a ^ b) & (a ^ r) & sign) != 0;
    match cond {
        CC_O => of as i32,
        CC_NO => (!of) as i32,
        CC_B => cf as i32,
        CC_AE => (!cf) as i32,
        CC_E => zf as i32,
        CC_NE => (!zf) as i32,
        CC_BE => (cf || zf) as i32,
        CC_A => (!cf && !zf) as i32,
        CC_S => sf as i32,
        CC_NS => (!sf) as i32,
        CC_L => (sf != of) as i32,
        CC_GE => (sf == of) as i32,
        CC_LE => (zf || sf != of) as i32,
        CC_G => (!zf && sf == of) as i32,
        _ => -1,
    }
}
pub(super) fn left_value(
    f: &Function,
    program: &Program,
    block: &Block,
    r: Reg,
    value: &mut u64,
    nonzero: &mut bool,
) -> bool {
    let defined = |symbol: u32, access: SymbolAccess| {
        if access != SymbolAccess::Direct || symbol as usize >= program.symbols.len() {
            return false;
        }
        let kind = program.symbols[symbol as usize].kind;
        kind == super::super::lowir_program_h::SymbolKind::GlobalDefinition
            || kind == super::super::lowir_program_h::SymbolKind::FunctionDefinition
    };
    let mut i = block.first + block.count - 1;
    while i > block.first {
        i -= 1;
        let inst = &f.insts[i as usize];
        let writes = inst.nops != 0 && inst.ops[0].kind == OperandKind::Reg && inst.ops[0].reg == r;
        if writes && opcode(inst) == Op::Mov {
            *nonzero = inst.ops[1].kind == OperandKind::Symbol
                && defined(inst.ops[1].symbol, inst.ops[1].access);
            *value = inst.ops[1].imm as u64;
            return *nonzero || inst.ops[1].kind == OperandKind::Imm;
        }
        if writes && opcode(inst) == Op::Lea {
            let m = &inst.ops[1];
            *nonzero = (inst.r#type == TypeKind::Void
                || inst.r#type == TypeKind::Ptr
                || inst.r#type == TypeKind::I64)
                && m.index == kNoReg
                && (if m.symbol != kNoId {
                    defined(m.symbol, m.access)
                } else {
                    // Frame references use kFrame. With frame pointer omission,
                    // RBP can hold a counter and lea [rbp-1] can yield zero.
                    frame_based(m)
                });
            return *nonzero;
        }
        if if simple_inst(inst) {
            written_reg(inst) == r
        } else {
            reads_or_writes(inst, r)
        } {
            return false;
        }
    }
    false
}
pub(super) fn copy_through(
    f: &mut Function,
    b: u32,
    t: u32,
    decided: &impl Fn(&Function, u32, &Block, u32) -> u32,
) -> Result<bool, BadAlloc> {
    let blocks = f.blocks.len() as u32;
    if t == b
        || t >= blocks
        || f.blocks[t as usize].landing
        || f.blocks[t as usize].count < 3
        || f.blocks[t as usize].count > kCopyThrough
    {
        return Ok(false);
    }
    let from = f.blocks[b as usize];
    let test = f.blocks[t as usize];
    let jcc = f.insts[(test.first + test.count - 2) as usize];
    let jmp = f.insts[(test.first + test.count - 1) as usize];
    if opcode(&jcc) != Op::Jcc
        || jcc.ops[0].kind != OperandKind::Label
        || opcode(&jmp) != Op::Jmp
        || jmp.ops[0].kind != OperandKind::Label
    {
        return Ok(false);
    }
    for i in test.first..test.first + test.count - 2 {
        if !simple_inst(&f.insts[i as usize]) {
            return Ok(false);
        }
    }
    let at = f.insts.len() as u32;
    for i in from.first..from.first + from.count - 1 {
        let v = f.insts[i as usize];
        crate::compat::cpp_try!(vector::push(&mut f.insts, v));
    }
    for i in test.first..test.first + test.count {
        let v = f.insts[i as usize];
        crate::compat::cpp_try!(vector::push(&mut f.insts, v));
    }
    let mut view = from;
    view.first = at;
    view.count = f.insts.len() as u32 - at - 1;
    let on_jump = decided(f, b, &view, jmp.ops[0].symbol);
    let on_jcc = decided(f, b, &view, jcc.ops[0].symbol);
    if on_jump == kNoTarget && on_jcc == kNoTarget {
        f.insts.truncate(at as usize);
        return Ok(false);
    }
    if on_jump != kNoTarget {
        f.insts.last_mut().unwrap().ops[0].symbol = on_jump;
    }
    if on_jcc != kNoTarget {
        let at = f.insts.len() - 2;
        f.insts[at].ops[0].symbol = on_jcc;
    }
    f.blocks[b as usize].first = at;
    f.blocks[b as usize].count = f.insts.len() as u32 - at;
    Ok(true)
}

#[cfg(test)]
mod dead_gpr_tests {
    use super::*;

    fn mk(op: Op, ty: TypeKind, ops: &[Operand]) -> Inst {
        let mut inst = Inst {
            op,
            r#type: ty,
            nops: ops.len() as u8,
            ..Default::default()
        };
        for (idx, &o) in ops.iter().enumerate() {
            inst.ops[idx] = o;
        }
        inst
    }

    #[test]
    fn a_return_load_stays_behind_a_write_through_a_pointer_into_the_frame() {
        let blk = |first: u32, count: u32| Block {
            name: kNoId,
            edge_from: kNoId,
            edge_to: kNoId,
            first,
            count,
            landing: false,
            fallen_into: false,
            r#loop: false,
            counted: false,
        };
        let slot = || Operand::make_mem(kFrame, -24, kNoReg, 1);
        let body = |taken: bool| {
            let mut f = Function::default();
            f.word_bytes = 8;
            f.omit_frame_pointer = true;
            f.insts.push(mk(
                Op::Store,
                TypeKind::I64,
                &[slot(), Operand::make_reg(RDX)],
            ));
            // The pointer written through is an address inside the slot, or
            // one that came in a register.
            f.insts.push(if taken {
                mk(
                    Op::Lea,
                    TypeKind::Ptr,
                    &[
                        Operand::make_reg(RSI),
                        Operand::make_mem(kFrame, -24, RSI, 1),
                    ],
                )
            } else {
                mk(
                    Op::Mov,
                    TypeKind::I64,
                    &[Operand::make_reg(RSI), Operand::make_reg(RDI)],
                )
            });
            f.insts.push(mk(
                Op::Store,
                TypeKind::U8,
                &[
                    Operand::make_mem(RSI, 0, kNoReg, 1),
                    Operand::make_imm(1, 0),
                ],
            ));
            f.insts.push(mk(
                Op::Load,
                TypeKind::I64,
                &[Operand::make_reg(RAX), slot()],
            ));
            f.insts.push(mk(Op::Ret, TypeKind::Void, &[]));
            f.blocks.push(blk(0, 5));
            f
        };
        // `mov %rdx,-24(frame); lea -24(frame,%rsi),%rsi; movb $1,(%rsi);
        // mov -24(frame),%rax; ret`: the byte store may land in the slot, so
        // the load reads memory and the slot's store stays.
        let mut taken = body(true);
        assert_eq!(forward_return_slots(&mut taken).unwrap(), 0);
        assert_eq!(taken.insts[0].opcode(), Op::Store);
        assert_eq!(taken.insts[3].opcode(), Op::Load);
        // With no frame address taken the byte store cannot reach the slot:
        // the load becomes a copy of the stored register and the store goes.
        let mut apart = body(false);
        assert_eq!(forward_return_slots(&mut apart).unwrap(), 1);
        assert_eq!(apart.insts[0].opcode(), Op::Nop);
        assert_eq!(apart.insts[3].opcode(), Op::Mov);
        assert_eq!(apart.insts[3].ops[1].reg, RDX);
    }

    #[test]
    fn drop_dead_gpr_writes_removes_dead_zeroes_and_preserves_live_flags() {
        let mut f = Function::default();
        f.word_bytes = 8;
        f.omit_frame_pointer = true;
        f.insts.push(mk(
            Op::Cmp,
            TypeKind::I64,
            &[Operand::make_reg(RDI), Operand::make_imm(0, 0)],
        ));
        f.insts.push(mk(
            Op::Mov,
            TypeKind::I64,
            &[Operand::make_reg(RCX), Operand::make_imm(0, 0)],
        ));
        f.insts.push(mk(
            Op::Add,
            TypeKind::I64,
            &[Operand::make_reg(R8), Operand::make_imm(5, 0)],
        ));
        f.insts
            .push(mk(Op::Jcc, TypeKind::Void, &[Operand::make_label(1)]));
        f.insts.push(mk(
            Op::Mov,
            TypeKind::I64,
            &[Operand::make_reg(RSI), Operand::make_imm(0, 0)],
        ));
        f.insts.push(mk(
            Op::Add,
            TypeKind::I64,
            &[Operand::make_reg(RSI), Operand::make_imm(3, 0)],
        ));
        f.insts.push(mk(
            Op::Mov,
            TypeKind::I64,
            &[Operand::make_reg(RAX), Operand::make_reg(RDI)],
        ));
        f.insts.push(mk(Op::Ret, TypeKind::Void, &[]));
        let blk = |first: u32, count: u32| Block {
            name: kNoId,
            edge_from: kNoId,
            edge_to: kNoId,
            first,
            count,
            landing: false,
            fallen_into: false,
            r#loop: false,
            counted: false,
        };
        f.blocks.push(blk(0, 4));
        f.blocks.push(blk(4, 4));

        let removed = drop_dead_gpr_writes(&mut f);
        assert_eq!(removed, 4);
        // Dead Cmp overwritten by Add R8, 5 is removed; dead Mov RCX, 0 is removed;
        // dead Add R8, 5 is kept because Jcc reads its flags.
        assert_eq!(f.insts[0].opcode(), Op::Nop);
        assert_eq!(f.insts[1].opcode(), Op::Nop);
        assert_eq!(f.insts[2].opcode(), Op::Add);
        // Dead Mov RSI, 0 and dead Add RSI, 3 before Ret (flags dead) are both removed.
        assert_eq!(f.insts[4].opcode(), Op::Nop);
        assert_eq!(f.insts[5].opcode(), Op::Nop);
        assert_eq!(f.insts[6].opcode(), Op::Mov);
    }

    #[test]
    fn drop_dead_gpr_writes_coalesces_dead_copy_producer_and_matches_summary_liveness() {
        // Single-block fast path: `tzcnt %rcx, %rax; mov %rax, %rsi; shr $3, %rsi; mov %rsi, %rax; ret`
        // should retarget `tzcnt` directly into `%rsi` and delete `mov %rax, %rsi`.
        let mut f = Function::default();
        f.word_bytes = 8;
        f.omit_frame_pointer = true;
        f.insts.push(mk(
            Op::Bsf,
            TypeKind::I64,
            &[Operand::make_reg(RAX), Operand::make_reg(RCX)],
        ));
        f.insts.push(mk(
            Op::Mov,
            TypeKind::I64,
            &[Operand::make_reg(RSI), Operand::make_reg(RAX)],
        ));
        f.insts.push(mk(
            Op::Shr,
            TypeKind::I64,
            &[Operand::make_reg(RSI), Operand::make_imm(3, 0)],
        ));
        f.insts.push(mk(
            Op::Mov,
            TypeKind::I64,
            &[Operand::make_reg(RAX), Operand::make_reg(RSI)],
        ));
        f.insts.push(mk(Op::Ret, TypeKind::Void, &[]));
        f.blocks.push(Block {
            name: kNoId,
            edge_from: kNoId,
            edge_to: kNoId,
            first: 0,
            count: 5,
            landing: false,
            fallen_into: false,
            r#loop: false,
            counted: false,
        });

        let removed = drop_dead_gpr_writes(&mut f);
        assert_eq!(removed, 1);
        assert_eq!(f.insts[0].opcode(), Op::Bsf);
        assert_eq!(f.insts[0].ops[0].reg, RSI);
        assert_eq!(f.insts[1].opcode(), Op::Nop);

        // Multi-block loop: verify summary-based liveness keeps live-across-backedge %r8
        // and prevents coalescing when `src` (%rax) stays live into the loop header.
        let mut g = Function::default();
        g.word_bytes = 8;
        g.omit_frame_pointer = true;
        // block 0: entry -> loop (block 1)
        g.insts.push(mk(
            Op::Mov,
            TypeKind::I64,
            &[Operand::make_reg(R8), Operand::make_reg(RDI)],
        ));
        g.insts.push(mk(
            Op::Bsf,
            TypeKind::I64,
            &[Operand::make_reg(RAX), Operand::make_reg(RCX)],
        ));
        g.insts.push(mk(
            Op::Mov,
            TypeKind::I64,
            &[Operand::make_reg(RSI), Operand::make_reg(RAX)],
        ));
        // block 1: loop body reads %rax, %rsi, %r8; loops back to 1 or falls to 2.
        g.insts.push(mk(
            Op::Add,
            TypeKind::I64,
            &[Operand::make_reg(RAX), Operand::make_reg(RSI)],
        ));
        g.insts.push(mk(
            Op::Sub,
            TypeKind::I64,
            &[Operand::make_reg(R8), Operand::make_imm(1, 0)],
        ));
        g.insts
            .push(mk(Op::Jcc, TypeKind::Void, &[Operand::make_label(1)]));
        // block 2: ret (returns %rax)
        g.insts.push(mk(Op::Ret, TypeKind::Void, &[]));
        let blk = |first: u32, count: u32| Block {
            name: kNoId,
            edge_from: kNoId,
            edge_to: kNoId,
            first,
            count,
            landing: false,
            fallen_into: false,
            r#loop: false,
            counted: false,
        };
        g.blocks.push(blk(0, 3));
        g.blocks.push(blk(3, 3));
        g.blocks.push(blk(6, 1));

        let live_in = compute_gpr_live_in(&g);
        assert_ne!(live_in[1] & gpr_bit(RAX), 0);
        assert_ne!(live_in[1] & gpr_bit(RSI), 0);
        assert_ne!(live_in[1] & gpr_bit(R8), 0);
        assert_eq!(drop_dead_gpr_writes(&mut g), 0);
        assert_eq!(g.insts[1].ops[0].reg, RAX);
        assert_eq!(g.insts[2].opcode(), Op::Mov);
    }

    #[test]
    fn drop_dead_gpr_writes_folds_dead_lea_into_store_load_and_cmp() {
        let blk = |first: u32, count: u32| Block {
            name: kNoId,
            edge_from: kNoId,
            edge_to: kNoId,
            first,
            count,
            landing: false,
            fallen_into: false,
            r#loop: false,
            counted: false,
        };
        // Dead Lea into Store: `lea (%rcx,%rax,4), %rcx; mov %edx, (%rcx); ret`
        let mut f = Function::default();
        f.word_bytes = 8;
        f.omit_frame_pointer = true;
        f.insts.push(mk(
            Op::Lea,
            TypeKind::Ptr,
            &[Operand::make_reg(RCX), Operand::make_mem(RCX, 0, RAX, 4)],
        ));
        f.insts.push(mk(
            Op::Store,
            TypeKind::U32,
            &[Operand::make_mem(RCX, 0, kNoReg, 1), Operand::make_reg(RDX)],
        ));
        f.insts.push(mk(Op::Ret, TypeKind::Void, &[]));
        f.blocks.push(blk(0, 3));
        assert_eq!(drop_dead_gpr_writes(&mut f), 1);
        assert_eq!(f.insts[0].opcode(), Op::Nop);
        assert_eq!(f.insts[1].ops[0].reg, RCX);
        assert_eq!(f.insts[1].ops[0].index, RAX);
        assert_eq!(f.insts[1].ops[0].scale, 4);

        // Self-overwriting Load: `lea 8(%rdi,%r8,8), %rsi; mov 4(%rsi), %esi; mov %rsi, %rax; ret`
        let mut g = Function::default();
        g.word_bytes = 8;
        g.omit_frame_pointer = true;
        g.insts.push(mk(
            Op::Lea,
            TypeKind::Ptr,
            &[Operand::make_reg(RSI), Operand::make_mem(RDI, 8, R8, 8)],
        ));
        g.insts.push(mk(
            Op::Load,
            TypeKind::U32,
            &[Operand::make_reg(RSI), Operand::make_mem(RSI, 4, kNoReg, 1)],
        ));
        g.insts.push(mk(
            Op::Mov,
            TypeKind::I64,
            &[Operand::make_reg(RAX), Operand::make_reg(RSI)],
        ));
        g.insts.push(mk(Op::Ret, TypeKind::Void, &[]));
        g.blocks.push(blk(0, 4));
        assert!(drop_dead_gpr_writes(&mut g) >= 1);
        assert_eq!(g.insts[0].opcode(), Op::Nop);
        assert_eq!(g.insts[1].ops[1].reg, RDI);
        assert_eq!(g.insts[1].ops[1].index, R8);
        assert_eq!(g.insts[1].ops[1].scale, 8);
        assert_eq!(g.insts[1].ops[1].disp, 12);

        // Live destination of Lea (also returned or stored as value) must NOT fold.
        let mut h = Function::default();
        h.word_bytes = 8;
        h.omit_frame_pointer = true;
        h.insts.push(mk(
            Op::Lea,
            TypeKind::Ptr,
            &[Operand::make_reg(RCX), Operand::make_mem(RDI, 0, RAX, 4)],
        ));
        h.insts.push(mk(
            Op::Store,
            TypeKind::I64,
            &[Operand::make_mem(RCX, 0, kNoReg, 1), Operand::make_reg(RCX)],
        ));
        h.insts.push(mk(Op::Ret, TypeKind::Void, &[]));
        h.blocks.push(blk(0, 3));
        assert_eq!(drop_dead_gpr_writes(&mut h), 0);
        assert_eq!(h.insts[0].opcode(), Op::Lea);
    }

    #[test]
    fn drop_dead_gpr_writes_sinks_lea_steps_intra_block_and_across_jcc() {
        let blk = |first: u32, count: u32| Block {
            name: kNoId,
            edge_from: kNoId,
            edge_to: kNoId,
            first,
            count,
            landing: false,
            fallen_into: false,
            r#loop: false,
            counted: false,
        };

        // Pattern A (intra-block): `lea rcx, [rbx + 1]; store [rbx], eax; mov rbx, rcx; cmp rbx, r12; jne 0`
        // should delete `lea rcx` and turn `mov rbx, rcx` into `lea rbx, [rbx + 1]` while keeping `[rbx]` store intact.
        let mut a = Function::default();
        a.word_bytes = 8;
        a.omit_frame_pointer = true;
        a.insts.push(mk(
            Op::Lea,
            TypeKind::Ptr,
            &[Operand::make_reg(RCX), Operand::make_mem(RBX, 1, kNoReg, 1)],
        ));
        a.insts.push(mk(
            Op::Store,
            TypeKind::U8,
            &[Operand::make_mem(RBX, 0, kNoReg, 1), Operand::make_reg(RAX)],
        ));
        a.insts.push(mk(
            Op::Mov,
            TypeKind::Ptr,
            &[Operand::make_reg(RBX), Operand::make_reg(RCX)],
        ));
        a.insts.push(mk(
            Op::Cmp,
            TypeKind::Ptr,
            &[Operand::make_reg(RBX), Operand::make_reg(R12)],
        ));
        a.insts
            .push(mk(Op::Jcc, TypeKind::Void, &[Operand::make_label(0)]));
        a.insts.push(mk(Op::Ret, TypeKind::Void, &[]));
        a.blocks.push(blk(0, 5));
        a.blocks.push(blk(5, 1));
        assert_eq!(drop_dead_gpr_writes(&mut a), 1);
        assert_eq!(a.insts[0].opcode(), Op::Nop);
        assert_eq!(a.insts[1].opcode(), Op::Store);
        assert_eq!(a.insts[2].opcode(), Op::Lea);
        assert_eq!(a.insts[2].ops[0].reg, RBX);
        assert_eq!(a.insts[2].ops[1].reg, RBX);
        assert_eq!(a.insts[2].ops[1].disp, 1);

        // Pattern B1 (cross-Jcc, dead on target): `b` has `lea r11, [r10 + 8]; cmp [r10], 0; je 2`,
        // `b+1` has `mov r10, r11; cmp r10, r12; jne 0`, `target` (2) returns `rax` without reading `r11`.
        let mut b1 = Function::default();
        b1.word_bytes = 8;
        b1.omit_frame_pointer = true;
        b1.insts.push(mk(
            Op::Lea,
            TypeKind::Ptr,
            &[Operand::make_reg(R11), Operand::make_mem(R10, 8, kNoReg, 1)],
        ));
        b1.insts.push(mk(
            Op::Cmp,
            TypeKind::U32,
            &[
                Operand::make_mem(R10, 0, kNoReg, 1),
                Operand::make_imm(0, 0),
            ],
        ));
        b1.insts
            .push(mk(Op::Jcc, TypeKind::Void, &[Operand::make_label(2)]));
        b1.insts.push(mk(
            Op::Mov,
            TypeKind::Ptr,
            &[Operand::make_reg(R10), Operand::make_reg(R11)],
        ));
        b1.insts.push(mk(
            Op::Cmp,
            TypeKind::Ptr,
            &[Operand::make_reg(R10), Operand::make_reg(R12)],
        ));
        b1.insts
            .push(mk(Op::Jcc, TypeKind::Void, &[Operand::make_label(0)]));
        b1.insts.push(mk(Op::Ret, TypeKind::Void, &[]));
        b1.blocks.push(blk(0, 3));
        b1.blocks.push(blk(3, 3));
        b1.blocks.push(blk(6, 1));
        assert_eq!(drop_dead_gpr_writes(&mut b1), 1);
        assert_eq!(b1.insts[0].opcode(), Op::Nop);
        assert_eq!(b1.insts[3].opcode(), Op::Lea);
        assert_eq!(b1.insts[3].ops[0].reg, R10);
        assert_eq!(b1.insts[3].ops[1].reg, R10);
        assert_eq!(b1.insts[3].ops[1].disp, 8);
        assert_eq!(b1.blocks[2].count, 1);

        // Pattern B2 (cross-Jcc, live on dedicated target, 2 simultaneous steps + 32-bit narrow mov):
        // `b` (0): `lea r11, [r10 + 8]; lea r13, [r12 + 1]; cmp [r10], 0; je 3`
        // `b+1` (1): `mov r10, r11; mov.u32 r12, r13; cmp r10, r14; jne 0` (falls through to exit 2)
        // `exit` (2): `ret`
        // `target` (3): `mov rax, r11; add rax, r13; jmp 0` (sole pred = 0, > b+1).
        let mut b2 = Function::default();
        b2.word_bytes = 8;
        b2.omit_frame_pointer = true;
        b2.insts.push(mk(
            Op::Lea,
            TypeKind::Ptr,
            &[Operand::make_reg(R11), Operand::make_mem(R10, 8, kNoReg, 1)],
        ));
        b2.insts.push(mk(
            Op::Lea,
            TypeKind::I64,
            &[Operand::make_reg(R13), Operand::make_mem(R12, 1, kNoReg, 1)],
        ));
        b2.insts.push(mk(
            Op::Cmp,
            TypeKind::U32,
            &[
                Operand::make_mem(R10, 0, kNoReg, 1),
                Operand::make_imm(0, 0),
            ],
        ));
        b2.insts
            .push(mk(Op::Jcc, TypeKind::Void, &[Operand::make_label(3)]));
        b2.insts.push(mk(
            Op::Mov,
            TypeKind::Ptr,
            &[Operand::make_reg(R10), Operand::make_reg(R11)],
        ));
        b2.insts.push(mk(
            Op::Mov,
            TypeKind::U32,
            &[Operand::make_reg(R12), Operand::make_reg(R13)],
        ));
        b2.insts.push(mk(
            Op::Cmp,
            TypeKind::Ptr,
            &[Operand::make_reg(R10), Operand::make_reg(R14)],
        ));
        b2.insts
            .push(mk(Op::Jcc, TypeKind::Void, &[Operand::make_label(0)]));
        b2.insts.push(mk(Op::Ret, TypeKind::Void, &[]));
        b2.insts.push(mk(
            Op::Mov,
            TypeKind::I64,
            &[Operand::make_reg(RAX), Operand::make_reg(R11)],
        ));
        b2.insts.push(mk(
            Op::Add,
            TypeKind::I64,
            &[Operand::make_reg(RAX), Operand::make_reg(R13)],
        ));
        b2.insts
            .push(mk(Op::Jmp, TypeKind::Void, &[Operand::make_label(0)]));
        b2.blocks.push(blk(0, 4));
        b2.blocks.push(blk(4, 4));
        b2.blocks.push(blk(8, 1));
        b2.blocks.push(blk(9, 3));
        assert_eq!(drop_dead_gpr_writes(&mut b2), 2);
        assert_eq!(b2.insts[0].opcode(), Op::Nop);
        assert_eq!(b2.insts[1].opcode(), Op::Nop);
        assert_eq!(b2.insts[4].opcode(), Op::Lea);
        assert_eq!(b2.insts[4].ops[0].reg, R10);
        assert_eq!(b2.insts[4].ops[1].disp, 8);
        assert_eq!(b2.insts[5].opcode(), Op::Lea);
        assert_eq!(b2.insts[5].r#type, TypeKind::I32);
        assert_eq!(b2.insts[5].ops[0].reg, R12);
        assert_eq!(b2.insts[5].ops[1].disp, 1);
        assert_eq!(b2.blocks[3].count, 5);
        let t0 = b2.blocks[3].first as usize;
        assert_eq!(b2.insts[t0].opcode(), Op::Lea);
        assert_eq!(b2.insts[t0].ops[0].reg, R11);
        assert_eq!(b2.insts[t0 + 1].opcode(), Op::Lea);
        assert_eq!(b2.insts[t0 + 1].ops[0].reg, R13);

        // Negative case: shared target (`pred_count[target] == 2`) with live `tmp` must NOT sink.
        let mut neg = Function::default();
        neg.word_bytes = 8;
        neg.omit_frame_pointer = true;
        // block 0: jcc 3 -> extra pred for block 3
        neg.insts.push(mk(
            Op::Cmp,
            TypeKind::I64,
            &[Operand::make_reg(RDI), Operand::make_imm(0, 0)],
        ));
        neg.insts
            .push(mk(Op::Jcc, TypeKind::Void, &[Operand::make_label(3)]));
        // block 1: lea r11, [r10 + 8]; cmp [r10], 0; je 3
        neg.insts.push(mk(
            Op::Lea,
            TypeKind::Ptr,
            &[Operand::make_reg(R11), Operand::make_mem(R10, 8, kNoReg, 1)],
        ));
        neg.insts.push(mk(
            Op::Cmp,
            TypeKind::U32,
            &[
                Operand::make_mem(R10, 0, kNoReg, 1),
                Operand::make_imm(0, 0),
            ],
        ));
        neg.insts
            .push(mk(Op::Jcc, TypeKind::Void, &[Operand::make_label(3)]));
        // block 2: mov r10, r11; cmp r10, r12; jne 1
        neg.insts.push(mk(
            Op::Mov,
            TypeKind::Ptr,
            &[Operand::make_reg(R10), Operand::make_reg(R11)],
        ));
        neg.insts.push(mk(
            Op::Cmp,
            TypeKind::Ptr,
            &[Operand::make_reg(R10), Operand::make_reg(R12)],
        ));
        neg.insts
            .push(mk(Op::Jcc, TypeKind::Void, &[Operand::make_label(1)]));
        // block 3: mov rax, r11; ret
        neg.insts.push(mk(
            Op::Mov,
            TypeKind::I64,
            &[Operand::make_reg(RAX), Operand::make_reg(R11)],
        ));
        neg.insts.push(mk(Op::Ret, TypeKind::Void, &[]));
        neg.blocks.push(blk(0, 2));
        neg.blocks.push(blk(2, 3));
        neg.blocks.push(blk(5, 3));
        neg.blocks.push(blk(8, 2));
        assert_eq!(drop_dead_gpr_writes(&mut neg), 0);
        assert_eq!(neg.insts[2].opcode(), Op::Lea);
        assert_eq!(neg.insts[5].opcode(), Op::Mov);
    }
}
