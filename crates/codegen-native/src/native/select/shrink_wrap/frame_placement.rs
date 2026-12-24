use super::block_placement_h::{place_blocks, reorder_blocks};
use super::bulk_policy_h::{always_direct_zero, direct_copy};
use super::lowir_instruction_h::kNoId;
use super::lowir_types_h::TypeKind;
use super::mir_h::*;
use super::shrink_region_h::{
    ShrinkGraph, ShrinkPlan, ShrinkRegion, exit_reaching, framed_blocks, shrink_region,
};
use super::type_kinds_h::{register_bytes, signed_narrow};
use crate::compat::{BadAlloc, vector};

const kCalleeSaved: [Reg; 6] = [RBX, RBP, R12, R13, R14, R15];
const kCallerSaved: [Reg; 7] = [RAX, RCX, RDX, RSI, RDI, R8, R9];
const kCallerSavedExt: [Reg; 9] = [RAX, RCX, RDX, RSI, RDI, R8, R9, R10, R11];
const kCopyBudget: u32 = 64;
const kReturnCopyCap: u32 = 4;
const kMinimalCopyBudgets: [u32; 3] = [16, 8, 4];

fn scratch_safe_in_frameless(f: &Function, region: &[u8], copied: &[u8], sunk: &[u32]) -> bool {
    if f.word_bytes != 8 || !f.o3_layout || !f.assembly.is_null() {
        return false;
    }
    let n = f.blocks.len();
    for b in 0..n {
        if region[b] == 0 && copied[b] == 0 {
            continue;
        }
        let block = &f.blocks[b];
        for i in block.first..block.first.wrapping_add(block.count) {
            let inst = &f.insts[i as usize];
            let op = inst.opcode();
            if op == Op::Nop {
                continue;
            }
            if op == Op::Store && sunk.contains(&i) {
                continue;
            }
            let safe_op = matches!(
                op,
                Op::Mov
                    | Op::Load
                    | Op::Store
                    | Op::Lea
                    | Op::Add
                    | Op::Sub
                    | Op::And
                    | Op::Or
                    | Op::Xor
                    | Op::Neg
                    | Op::Not
                    | Op::Shl
                    | Op::Shr
                    | Op::Sar
                    | Op::Rol
                    | Op::Ror
                    | Op::Movzx
                    | Op::Sext
                    | Op::Zext
                    | Op::Cmp
                    | Op::Test
                    | Op::Bt
                    | Op::Setcc
                    | Op::Cmov
                    | Op::Bsf
                    | Op::Bsr
                    | Op::Popcnt
                    | Op::Bswap
                    | Op::Jcc
                    | Op::Jmp
                    | Op::Ret
            );
            if !safe_op {
                return false;
            }
            for k in 0..inst.nops as usize {
                let operand = &inst.ops[k];
                match operand.kind {
                    OperandKind::Symbol => return false,
                    OperandKind::Imm => {
                        if operand.imm_high != 0
                            || operand.imm < i64::from(i32::MIN)
                            || operand.imm > i64::from(i32::MAX)
                        {
                            return false;
                        }
                    }
                    OperandKind::Mem if operand.symbol != kNoId => return false,
                    _ => {}
                }
            }
        }
    }
    true
}

fn frameless_inst(inst: &Inst) -> bool {
    let op = inst.opcode();
    if op == Op::Nop {
        return true;
    }
    match op {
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
        | Op::Setcc
        | Op::Cmov
        | Op::Movzx
        | Op::Sext
        | Op::Zext
        | Op::Cmp
        | Op::Test
        | Op::Bt
        | Op::Store
        | Op::Nop
        | Op::Jcc
        | Op::Jmp
        | Op::Bsf
        | Op::Bsr
        | Op::Popcnt
        | Op::Bswap
        | Op::JumpTable => {}
        Op::CopyBytes => {
            if inst.flags & MF_COPY_DYNAMIC.0 != 0
                || !direct_copy(inst.aux as u64, inst.aux2 as u64, true)
                || ((named(&inst.ops[0]) | named(&inst.ops[1])) & ((1u32 << R10) | (1u32 << R11)))
                    == ((1u32 << R10) | (1u32 << R11))
            {
                return false;
            }
        }
        Op::ZeroBytes => {
            if !always_direct_zero(inst.aux as u64, true) {
                return false;
            }
        }
        Op::Ret => {
            if inst.nops != 0 && !(inst.ops[0].kind == OperandKind::Reg && inst.ops[0].reg < 32) {
                return false;
            }
        }
        Op::TailJump => {
            if inst.nops == 0 || inst.ops[0].kind != OperandKind::Symbol {
                return false;
            }
        }
        Op::FMov
        | Op::Vector
        | Op::FAdd
        | Op::FSub
        | Op::FMul
        | Op::FDiv
        | Op::FNeg
        | Op::FAbs
        | Op::FCmp => {
            if inst.r#type == TypeKind::F80 {
                return false;
            }
        }
        _ => return false,
    }
    for k in 0..inst.nops as usize {
        let op = &inst.ops[k];
        if op.kind == OperandKind::Reg && (op.reg >= 32 || op.reg == RSP) {
            return false;
        }
        // Its resolver is called with an aligned stack.
        if op.kind == OperandKind::Symbol && op.access == SymbolAccess::TlsDescriptor {
            return false;
        }
        if op.kind == OperandKind::Mem
            && (op.reg == kFrame
                || op.reg == RSP
                || op.index == RSP
                || (op.reg != kNoReg && op.reg >= 16)
                || (op.index != kNoReg && op.index >= 16))
        {
            return false;
        }
    }
    true
}

fn named(op: &Operand) -> u32 {
    let mut bits = 0;
    if op.kind == OperandKind::Reg && op.reg < 16 {
        bits |= 1u32 << op.reg;
    }
    if op.kind == OperandKind::Mem {
        if op.reg != kNoReg && op.reg < 16 {
            bits |= 1u32 << op.reg;
        }
        if op.index != kNoReg && op.index < 16 {
            bits |= 1u32 << op.index;
        }
    }
    bits
}

fn successors(f: &Function, b: u32, out: &mut Vec<u32>) -> Result<(), BadAlloc> {
    out.clear();
    let block = &f.blocks[b as usize];
    let mut i = block.first;
    while i < block.first.wrapping_add(block.count) {
        let inst = &f.insts[i as usize];
        let op = inst.opcode();
        if (op == Op::Jcc || op == Op::Jmp) && inst.ops[0].kind == OperandKind::Label {
            crate::compat::cpp_try!(vector::push(out, inst.ops[0].symbol));
        } else if op == Op::JumpTable {
            let mut k = inst.aux;
            while k < inst.aux.wrapping_add(inst.aux2) {
                crate::compat::cpp_try!(vector::push(out, f.jump_targets[k as usize]));
                k = k.wrapping_add(1);
            }
        } else if op == Op::WideCmpBranch {
            crate::compat::cpp_try!(vector::push(out, inst.ops[2].symbol));
            crate::compat::cpp_try!(vector::push(out, inst.aux));
        }
        i = i.wrapping_add(1);
    }
    Ok(())
}

fn terminated(f: &Function, block: &Block) -> bool {
    if block.count == 0 {
        return false;
    }
    let op = f.insts[block.first.wrapping_add(block.count).wrapping_sub(1) as usize].opcode();
    op == Op::Jmp
        || op == Op::Ret
        || op == Op::TailJump
        || op == Op::FRet
        || op == Op::Trap
        || op == Op::JumpTable
        || op == Op::Throw
        || op == Op::Resume
        || op == Op::Exit
        || op == Op::WideCmpBranch
        || (op == Op::Call
            && f.insts[block.first.wrapping_add(block.count).wrapping_sub(1) as usize].flags
                & MF_NORETURN.0
                != 0)
}

struct FrameMoves<'a> {
    copies: &'a [(Reg, Reg)],
    spare: &'a [Reg],
    rename: &'a [Reg; 16],
}

fn needs_call_alignment(f: &Function) -> bool {
    if !f.assembly.is_null() {
        return false;
    }
    for inst in &f.insts {
        let op = inst.opcode();
        if op == Op::Call
            || (op == Op::Mov && inst.ops[1].access == SymbolAccess::TlsDescriptor)
            || op == Op::EhCatch
            || op == Op::Resume
            || op == Op::Throw
            || (op == Op::Wide
                && matches!(
                    WideOp(inst.sub),
                    WideOp::Div | WideOp::UDiv | WideOp::Mod | WideOp::UMod
                ))
            || (op == Op::Convert
                && (inst.r#type == TypeKind::I128 || inst.type2 == TypeKind::I128))
        {
            return true;
        }
    }
    false
}

pub fn shrink_wrap(f: &mut Function) -> Result<bool, BadAlloc> {
    let n = f.blocks.len() as u32;
    if !can_shrink_wrap(f, n) {
        return Ok(false);
    }
    let mut sunk = Vec::new();
    let mut slots = Vec::new();
    crate::compat::cpp_try!(collect_sunk_stores(f, &mut sunk, &mut slots));
    // Explicit function demand avoids retaining a shared borrow across later
    // writes and growth; the captured slots and sunk owners keep C++ scope.
    let reload_of = |f: &Function, i: u32| -> usize {
        let inst = &f.insts[i as usize];
        let op = inst.opcode();
        if op != Op::Load
            || inst.ops[1].kind != OperandKind::Mem
            || inst.ops[1].reg != kFrame
            || inst.ops[1].index != kNoReg
            || inst.ops[0].kind != OperandKind::Reg
            || inst.ops[0].reg >= 16
            || inst.r#type == TypeKind::I1
        {
            return sunk.len();
        }
        for (k, slot_entry) in slots.iter().enumerate() {
            if slot_entry.0 == inst.ops[1].disp && slot_entry.1 == register_bytes(inst.r#type) {
                return k;
            }
        }
        sunk.len()
    };
    let mut graph = ShrinkGraph::default();
    if !crate::compat::cpp_try!(build_shrink_graph(f, n, &sunk, reload_of, &mut graph)) {
        return Ok(false);
    }
    let mut framed = Vec::new();
    crate::compat::cpp_try!(framed_blocks(&graph, &mut framed));
    if framed[0] != 0 {
        return Ok(false);
    }
    let mut shrink = ShrinkRegion::default();
    let mut kept = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut kept, sunk.len(), 0u8));
    let mut copies = Vec::new();
    let mut spare = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut spare, sunk.len(), 0 as Reg));
    let mut rename = [0 as Reg; 16];
    let align_only = f.preserve_mask == 0 && f.stack_size == 0;
    let mut plan = |mode: ShrinkPlan, minimal_budget: u32| -> Result<bool, BadAlloc> {
        let copy_budget = if align_only { 0 } else { kCopyBudget };
        let min_budget = if align_only { 0 } else { minimal_budget };
        if !crate::compat::cpp_try!(shrink_region(
            &graph,
            &framed,
            mode,
            copy_budget,
            min_budget,
            &mut shrink
        )) {
            return Ok(false);
        }
        if shrink.exits.len() > 4 && (align_only || shrink.copied.iter().any(|&c| c != 0)) {
            return Ok(false);
        }
        let (region, copied) = (&shrink.region, &shrink.copied);
        let mut names = 0u32;
        for b in 0..n as usize {
            if region[b] == 0 && copied[b] == 0 {
                continue;
            }
            let block = &f.blocks[b];
            for i in block.first..block.first + block.count {
                let inst = &f.insts[i as usize];
                for k in 0..inst.nops as usize {
                    names |= named(&inst.ops[k]);
                }
                if inst.opcode() == Op::TailJump {
                    names |= inst.aux & 0xffff;
                }
            }
        }
        let mut to_exit = Vec::new();
        crate::compat::cpp_try!(exit_reaching(&graph, &shrink, &mut to_exit));
        let mut written = 0u32;
        let mut leaf_names = 0u32;
        let mut writes = [0u32; 16];
        let mut exit_writes = [0u32; 16];
        for b in 0..n as usize {
            if region[b] == 0 && copied[b] == 0 {
                continue;
            }
            let block = &f.blocks[b];
            let mut i = block.first;
            while i < block.first.wrapping_add(block.count) {
                let inst = &f.insts[i as usize];
                if to_exit[b] == 0 {
                    for k in 0..inst.nops as usize {
                        leaf_names |= named(&inst.ops[k]);
                    }
                    if inst.opcode() == Op::TailJump {
                        leaf_names |= inst.aux & 0xffff;
                    }
                }
                let op = inst.opcode();
                if inst.nops > 0
                    && inst.ops[0].kind == OperandKind::Reg
                    && inst.ops[0].reg < 16
                    && op != Op::Store
                    && op != Op::Cmp
                    && op != Op::Test
                    && op != Op::Bt
                    && op != Op::FCmp
                    && op != Op::Jcc
                    && op != Op::Jmp
                    && op != Op::Ret
                    && op != Op::TailJump
                    && op != Op::JumpTable
                {
                    let r = inst.ops[0].reg as usize;
                    if to_exit[b] != 0 {
                        written |= 1u32 << r;
                        exit_writes[r] = exit_writes[r].wrapping_add(1);
                    }
                    writes[r] = writes[r].wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
        }
        for k in 0..sunk.len() {
            kept[k] = (written & (1u32 << f.insts[sunk[k] as usize].ops[1].reg) != 0) as u8;
        }
        for b in 0..n as usize {
            if region[b] == 0 && copied[b] == 0 {
                continue;
            }
            let block = &f.blocks[b];
            let mut i = block.first;
            while i < block.first.wrapping_add(block.count) {
                if reload_of(f, i) != sunk.len() {
                    kept[reload_of(f, i)] = 1;
                }
                i = i.wrapping_add(1);
            }
        }
        let mut incoming = 0u32;
        for part in &f.parts {
            if part.reg != kNoReg && part.reg < 16 {
                incoming |= 1u32 << part.reg;
            }
        }
        for (r, rename_entry) in rename.iter_mut().enumerate() {
            *rename_entry = r as Reg;
        }
        copies.clear();
        let caller_pool: &[Reg] = if scratch_safe_in_frameless(f, region, copied, &sunk) {
            &kCallerSavedExt
        } else {
            &kCallerSaved
        };
        let mut next = 0usize;
        let entry = &f.blocks[0];
        for c in kCalleeSaved {
            if names & (1u32 << c) == 0 {
                continue;
            }
            let mut at = entry.first;
            while at < entry.first.wrapping_add(entry.count)
                && named(&f.insts[at as usize].ops[0]) & (1u32 << c) == 0
                && named(&f.insts[at as usize].ops[1]) & (1u32 << c) == 0
                && named(&f.insts[at as usize].ops[2]) & (1u32 << c) == 0
            {
                at = at.wrapping_add(1);
            }
            if at < entry.first.wrapping_add(entry.count) && exit_writes[c as usize] == 1 {
                let inst = &f.insts[at as usize];
                if inst.opcode() == Op::Mov
                    && inst.ops[0].kind == OperandKind::Reg
                    && inst.ops[0].reg == c
                    && inst.ops[1].kind == OperandKind::Reg
                    && inst.ops[1].reg < 16
                    && incoming & (1u32 << inst.ops[1].reg) != 0
                    && writes[inst.ops[1].reg as usize] == 0
                    && (writes[c as usize] == 1 || leaf_names & (1u32 << inst.ops[1].reg) == 0)
                {
                    rename[c as usize] = inst.ops[1].reg;
                    crate::compat::cpp_try!(vector::push(&mut copies, (c, rename[c as usize]),));
                    continue;
                }
            }
            while next < caller_pool.len() && (names | incoming) & (1u32 << caller_pool[next]) != 0
            {
                next += 1;
            }
            if next == caller_pool.len() {
                return Ok(false);
            }
            rename[c as usize] = caller_pool[next];
            next += 1;
            crate::compat::cpp_try!(vector::push(&mut copies, (c, rename[c as usize])));
        }
        crate::compat::cpp_try!(vector::assign(&mut spare, sunk.len(), kNoReg));
        for k in 0..sunk.len() {
            if kept[k] == 0 {
                continue;
            }
            while next < caller_pool.len() && (names | incoming) & (1u32 << caller_pool[next]) != 0
            {
                next += 1;
            }
            if next == caller_pool.len() {
                return Ok(false);
            }
            spare[k] = caller_pool[next];
            next += 1;
        }
        Ok(true)
    };
    if !crate::compat::cpp_try!(plan(ShrinkPlan::Wide, 0))
        && !crate::compat::cpp_try!(plan(ShrinkPlan::Narrow, 0))
        && !crate::compat::cpp_try!(plan(ShrinkPlan::Minimal, kMinimalCopyBudgets[0]))
        && !crate::compat::cpp_try!(plan(ShrinkPlan::Minimal, kMinimalCopyBudgets[1]))
        && !crate::compat::cpp_try!(plan(ShrinkPlan::Minimal, kMinimalCopyBudgets[2]))
    {
        return Ok(false);
    }
    apply_shrink_region(
        f,
        n,
        &shrink,
        &sunk,
        reload_of,
        FrameMoves {
            copies: &copies,
            spare: &spare,
            rename: &rename,
        },
    )
}
fn can_shrink_wrap(f: &Function, n: u32) -> bool {
    !(!f.omit_frame_pointer
        || f.variadic
        || f.eh_records_pushed
        || (f.preserve_mask & kCallerSavedGprs) != 0
        || n < 2
        || (f.preserve_mask == 0 && f.stack_size == 0 && !needs_call_alignment(f)))
}

fn place_frame_blocks(f: &mut Function) -> Result<bool, BadAlloc> {
    crate::compat::cpp_try!(place_blocks(f));
    let total = f.blocks.len() as u32;
    let mut part = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut part, total as usize, 2u8));
    for (b, part_byte) in part[..total as usize].iter_mut().enumerate() {
        if f.blocks[b].count != 0 && f.insts[f.blocks[b].first as usize].opcode() == Op::Prologue {
            *part_byte = 1;
        }
    }
    let mut next_blocks = Vec::new();
    part[0] = 0;
    let mut work = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut work, 1, 0));
    while let Some(b) = work.pop() {
        crate::compat::cpp_try!(successors(f, b, &mut next_blocks));
        for &s in &next_blocks {
            if s < total && part[s as usize] == 2 {
                part[s as usize] = 0;
                crate::compat::cpp_try!(vector::push(&mut work, s));
            }
        }
    }
    let mut hot = kNoId;
    let mut hot_target = kNoId;
    for b in 0..total {
        if part[b as usize] != 1 {
            continue;
        }
        let block = &f.blocks[b as usize];
        let jump = &f.insts[block.first.wrapping_add(block.count).wrapping_sub(1) as usize];
        if jump.ops[0].symbol < hot_target {
            hot = b;
            hot_target = jump.ops[0].symbol;
        }
    }
    let mut moved = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut moved, total as usize, 0u8));
    let mut order = Vec::new();
    for k in 0..3u8 {
        if k == 2 && hot != kNoId {
            moved[hot as usize] = 1;
            crate::compat::cpp_try!(vector::push(&mut order, hot));
            let mut b = hot_target;
            while b < total && part[b as usize] == 2 && moved[b as usize] == 0 {
                moved[b as usize] = 1;
                crate::compat::cpp_try!(vector::push(&mut order, b));
                let block = &f.blocks[b as usize];
                let end = &f.insts[block.first.wrapping_add(block.count).wrapping_sub(1) as usize];
                if end.opcode() != Op::Jmp
                    || end.ops[0].kind != OperandKind::Label
                    || end.ops[0].symbol != b.wrapping_add(1)
                {
                    break;
                }
                b = b.wrapping_add(1);
            }
        }
        for b in 0..total {
            if part[b as usize] == k && moved[b as usize] == 0 && b != hot {
                crate::compat::cpp_try!(vector::push(&mut order, b));
            }
        }
    }
    let mut entered = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut entered, total as usize, kNoId));
    for at in 1..order.len() {
        let b = order[at];
        if part[b as usize] != 1 || b == hot {
            continue;
        }
        let block = f.blocks[b as usize];
        let target = f.insts[(block.first + block.count - 1) as usize].ops[0].symbol;
        let place = order
            .iter()
            .position(|&x| x == target)
            .unwrap_or(order.len());
        if place == order.len() || place < at {
            continue;
        }
        crate::compat::cpp_try!(successors(f, order[place - 1], &mut next_blocks));
        if order[place - 1] == b || !next_blocks.contains(&target) {
            entered[target as usize] = b;
        }
    }
    let mut final_order = Vec::new();
    for &b in &order {
        let block = f.blocks[b as usize];
        if part[b as usize] == 1
            && b != hot
            && entered[f.insts[(block.first + block.count - 1) as usize].ops[0].symbol as usize]
                == b
        {
            continue;
        }
        if entered[b as usize] != kNoId {
            crate::compat::cpp_try!(vector::push(&mut final_order, entered[b as usize]));
        }
        crate::compat::cpp_try!(vector::push(&mut final_order, b));
    }
    let pre_split = f.cold_split_block;
    let is_cold_final = |f: &Function, orig_b: u32| -> bool {
        if pre_split == kNoId {
            return false;
        }
        match part[orig_b as usize] {
            2 => orig_b >= pre_split,
            1 => {
                let block = &f.blocks[orig_b as usize];
                block.count != 0 && {
                    let end =
                        &f.insts[block.first.wrapping_add(block.count).wrapping_sub(1) as usize];
                    end.opcode() == Op::Jmp
                        && end.ops[0].kind == OperandKind::Label
                        && end.ops[0].symbol >= pre_split
                }
            }
            _ => false,
        }
    };
    let mut final_cold_split = kNoId;
    if f.o3_layout && pre_split != kNoId {
        let mut split = final_order.len();
        while split > 1 && is_cold_final(f, final_order[split - 1]) {
            split -= 1;
        }
        if split < final_order.len() {
            final_cold_split = split as u32;
        }
    }
    crate::compat::cpp_try!(reorder_blocks(f, &final_order));
    f.cold_split_block = final_cold_split;
    f.shrink_wrapped = true;
    Ok(true)
}

fn apply_shrink_region(
    f: &mut Function,
    n: u32,
    shrink: &ShrinkRegion,
    sunk: &[u32],
    reload_of: impl Fn(&Function, u32) -> usize,
    FrameMoves {
        copies,
        spare,
        rename,
    }: FrameMoves<'_>,
) -> Result<bool, BadAlloc> {
    let (region, copied, exits) = (&shrink.region, &shrink.copied, &shrink.exits);
    let mut target = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut target, n as usize, kNoId));
    for b in 0..n as usize {
        if copied[b] == 0 {
            continue;
        }
        let original = f.blocks[b];
        let mut block = original;
        block.first = f.insts.len() as u32;
        let mut i = original.first;
        while i < original.first.wrapping_add(original.count) {
            let inst = f.insts[i as usize];
            crate::compat::cpp_try!(vector::push(&mut f.insts, inst));
            i = i.wrapping_add(1);
        }
        target[b] = f.blocks.len() as u32;
        crate::compat::cpp_try!(vector::push(&mut f.blocks, block));
    }
    let frameless_end = f.blocks.len() as u32;
    for &s in exits {
        // C++ Block() value-initializes all aggregate members, including name.
        let mut block = Block {
            name: 0,
            edge_from: 0,
            edge_to: 0,
            first: f.insts.len() as u32,
            count: 0,
            landing: false,
            fallen_into: false,
            r#loop: false,
            counted: false,
        };
        let defaults = Inst::default();
        let prologue = Inst {
            op: Op::Prologue,
            ..defaults
        };
        crate::compat::cpp_try!(vector::push(&mut f.insts, prologue));
        for &(first, second) in copies {
            let defaults = Inst::default();
            let mut copy = Inst {
                op: Op::Mov,
                nops: 2,
                ..defaults
            };
            copy.ops[0] = Operand::make_reg(first);
            copy.ops[1] = Operand::make_reg(second);
            crate::compat::cpp_try!(vector::push(&mut f.insts, copy));
        }
        for k in 0..sunk.len() {
            let mut store = f.insts[sunk[k] as usize];
            if spare[k] != kNoReg {
                store.ops[1] = Operand::make_reg(spare[k]);
            }
            crate::compat::cpp_try!(vector::push(&mut f.insts, store));
        }
        let defaults = Inst::default();
        let mut jump = Inst {
            op: Op::Jmp,
            nops: 1,
            ..defaults
        };
        jump.ops[0] = Operand::make_label(s);
        crate::compat::cpp_try!(vector::push(&mut f.insts, jump));
        block.count = (f.insts.len() as u32).wrapping_sub(block.first);
        target[s as usize] = f.blocks.len() as u32;
        crate::compat::cpp_try!(vector::push(&mut f.blocks, block));
    }
    for k in 0..sunk.len() {
        let inst = &mut f.insts[sunk[k] as usize];
        if spare[k] != kNoReg {
            inst.op = Op::Mov;
            inst.r#type = TypeKind::Void;
            inst.ops[0] = Operand::make_reg(spare[k]);
            continue;
        }
        inst.op = Op::Nop;
        inst.nops = 0;
        inst.ops[0] = Operand::default();
        inst.ops[1] = Operand::default();
    }
    for b in 0..frameless_end {
        if b < n && region[b as usize] == 0 {
            continue;
        }
        let block = f.blocks[b as usize];
        let mut i = block.first;
        while i < block.first.wrapping_add(block.count) {
            let op = f.insts[i as usize].opcode();
            let reload = if op == Op::Load {
                reload_of(f, i)
            } else {
                sunk.len()
            };
            let inst = &mut f.insts[i as usize];
            if reload != sunk.len() {
                let wide = register_bytes(inst.r#type) == 8;
                inst.op = if wide {
                    Op::Mov
                } else if signed_narrow(inst.r#type) {
                    Op::Sext
                } else {
                    Op::Zext
                };
                if wide {
                    inst.r#type = TypeKind::Void;
                }
                inst.ops[1] = Operand::make_reg(spare[reload]);
            }
            let op = inst.opcode();
            if (op == Op::Jcc || op == Op::Jmp)
                && inst.ops[0].kind == OperandKind::Label
                && inst.ops[0].symbol < n
                && target[inst.ops[0].symbol as usize] != kNoId
            {
                inst.ops[0].symbol = target[inst.ops[0].symbol as usize];
            } else if op == Op::JumpTable {
                let mut k = inst.aux;
                while k < inst.aux.wrapping_add(inst.aux2) {
                    if f.jump_targets[k as usize] < n
                        && target[f.jump_targets[k as usize] as usize] != kNoId
                    {
                        f.jump_targets[k as usize] = target[f.jump_targets[k as usize] as usize];
                    }
                    k = k.wrapping_add(1);
                }
            }
            for k in 0..inst.nops as usize {
                let op = &mut inst.ops[k];
                if op.kind == OperandKind::Reg && op.reg < 16 {
                    op.reg = rename[op.reg as usize];
                } else if op.kind == OperandKind::Mem {
                    if op.reg != kNoReg && op.reg < 16 {
                        op.reg = rename[op.reg as usize];
                    }
                    if op.index != kNoReg && op.index < 16 {
                        op.index = rename[op.index as usize];
                    }
                }
            }
            if op == Op::Mov
                && inst.ops[0].kind == OperandKind::Reg
                && inst.ops[1].kind == OperandKind::Reg
                && inst.ops[0].reg == inst.ops[1].reg
            {
                inst.op = Op::Nop;
                inst.nops = 0;
                inst.ops[0] = Operand::default();
                inst.ops[1] = Operand::default();
            }
            if op == Op::Ret || op == Op::TailJump {
                inst.flags |= MF_FRAMELESS.0;
            }
            i = i.wrapping_add(1);
        }
    }

    place_frame_blocks(f)
}

fn build_shrink_graph(
    f: &Function,
    n: u32,
    sunk: &[u32],
    reload_of: impl Fn(&Function, u32) -> usize,
    graph: &mut ShrinkGraph,
) -> Result<bool, BadAlloc> {
    crate::compat::cpp_try!(vector::assign(&mut graph.needs, n as usize, 0));
    crate::compat::cpp_try!(vector::assign(&mut graph.tabled, n as usize, 0));
    crate::compat::cpp_try!(vector::assign(&mut graph.returns, n as usize, 0));
    crate::compat::cpp_try!(vector::assign(&mut graph.short_return, n as usize, 0));
    crate::compat::cpp_try!(vector::assign(&mut graph.counts, n as usize, 0));
    crate::compat::cpp_try!(vector::resize_default(&mut graph.succs, n as usize));
    for b in 0..n {
        let block = &f.blocks[b as usize];
        if !terminated(f, block) {
            return Ok(false);
        }
        graph.tabled[b as usize] =
            u8::from(f.insts[(block.first + block.count - 1) as usize].opcode() == Op::JumpTable);
        let mut i = block.first;
        while i < block.first.wrapping_add(block.count) && graph.needs[b as usize] == 0 {
            graph.needs[b as usize] = (!frameless_inst(&f.insts[i as usize])
                && !sunk.contains(&i)
                && reload_of(f, i) == sunk.len()) as u8;
            i = i.wrapping_add(1);
        }
        for i in block.first..block.first + block.count {
            let op = f.insts[i as usize].opcode();
            graph.returns[b as usize] |= u8::from(op == Op::Ret || op == Op::TailJump);
        }
        graph.counts[b as usize] = block.count;
        graph.short_return[b as usize] = u8::from(
            graph.needs[b as usize] == 0
                && block.count <= kReturnCopyCap
                && matches!(
                    f.insts[(block.first + block.count - 1) as usize].opcode(),
                    Op::Ret | Op::TailJump
                ),
        );
        let successors = successors(f, b, &mut graph.succs[b as usize]);
        crate::compat::cpp_try!(successors);
    }

    Ok(true)
}

fn collect_sunk_stores(
    f: &Function,
    sunk: &mut Vec<u32>,
    slots: &mut Vec<(i32, u32)>,
) -> Result<(), BadAlloc> {
    let entry = &f.blocks[0];
    let mut i = entry.first;
    while i < entry.first.wrapping_add(entry.count) {
        let inst = &f.insts[i as usize];
        let op = inst.opcode();
        if op != Op::Store
            || inst.ops[0].kind != OperandKind::Mem
            || inst.ops[0].reg != kFrame
            || inst.ops[0].index != kNoReg
            || inst.ops[1].kind != OperandKind::Reg
            || inst.ops[1].reg >= 16
            || inst.ops[1].reg == RSP
        {
            i = i.wrapping_add(1);
            continue;
        }
        let bytes = register_bytes(inst.r#type) as i32;
        let mut alone = true;
        let mut j = entry.first;
        while j < entry.first.wrapping_add(entry.count) && alone {
            if j == i {
                j = j.wrapping_add(1);
                continue;
            }
            let other = &f.insts[j as usize];
            let other_op = other.opcode();
            let slot = if other_op == Op::Store { 1 } else { 0 };
            let gpr = (other_op == Op::Store || other_op == Op::Load)
                && other.nops == 2
                && other.ops[slot].kind == OperandKind::Reg
                && other.ops[slot].reg < 16;
            let width = if gpr {
                register_bytes(other.r#type) as i32
            } else {
                16
            };
            for k in 0..other.nops as usize {
                if other.ops[k].kind == OperandKind::Mem && other.ops[k].reg == kFrame {
                    alone = alone
                        && other.ops[k].index == kNoReg
                        && (other.ops[k].disp.wrapping_add(width) <= inst.ops[0].disp
                            || inst.ops[0].disp.wrapping_add(bytes) <= other.ops[k].disp);
                }
            }
            j = j.wrapping_add(1);
        }
        if alone {
            crate::compat::cpp_try!(vector::push(sunk, i));
        }
        i = i.wrapping_add(1);
    }
    for &i in sunk.iter() {
        crate::compat::cpp_try!(vector::push(
            slots,
            (
                f.insts[i as usize].ops[0].disp,
                register_bytes(f.insts[i as usize].r#type),
            ),
        ));
    }

    Ok(())
}
