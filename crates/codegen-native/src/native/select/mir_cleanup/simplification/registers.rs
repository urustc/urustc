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
    let mut sweeps = 0u32;
    let mut changed = true;
    while changed {
        if sweeps >= kGprLivenessSweeps {
            return Vec::new();
        }
        changed = false;
        for b in (0..count).rev() {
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
            if live & !live_in[b] != 0 {
                live_in[b] |= live;
                changed = true;
            }
        }
        sweeps += 1;
    }
    live_in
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
                    other.ops[1] = Operand::make_mem(
                        b,
                        if narrow { disp } else { imm.imm as i32 },
                        reg.reg,
                        1,
                    );
                    let inst = &mut insts[i as usize];
                    inst.op = Op::Nop;
                    inst.nops = 0;
                    inst.ops[0] = Operand::default();
                    inst.ops[1] = Operand::default();
                    removed = removed.wrapping_add(1);
                    continue;
                }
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
    writes: &mut Option<crate::compat::owned::Owned<FrameWrites>>,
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
            } else if frame_based(to) {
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
                    &mut writes,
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
