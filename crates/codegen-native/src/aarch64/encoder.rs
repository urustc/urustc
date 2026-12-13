#![forbid(unsafe_code)]
//! Translation of dev/src/aarch64/encoder.cpp.
use super::aarch64_error_h::AArch64Error;
use super::aarch64_link_h::{AdrPrelLo21, Call26, CondBranch19, Jump26, TestBranch14};
use super::aarch64_mir_h::*;
use super::allocation_cpp::Error;
use super::elf_format_h::put32;
use super::lowir_instruction_h::kNoId;
use super::object_file_h::{AssemblyFragment, ObjectFile, Relocation, Section, Symbol};
use crate::compat::indexed::{DenseSlice, IndexSpace, ValidIdx};
use crate::compat::{
    BadAlloc, algorithm::lower_bound, byte_string::ByteString, sort::sort, vector,
};

const kNoLabel: u32 = kNoId;
// The most instructions before its conditional branch a copied test holds.
const kShortTest: u32 = 4;

impl Function {
    pub fn emit(&mut self, op: Op, rd: u32, rn: u32, rm: u32, field: u32) -> Result<(), BadAlloc> {
        vector::push(
            &mut self.code,
            Instruction {
                op,
                rd,
                rn,
                rm,
                field,
                fixup: Fixup::None,
                preserve_fenv: false,
                target: 0,
                addend: 0,
            },
        )
    }

    pub fn reference(
        &mut self,
        op: Op,
        fixup: Fixup,
        target: u32,
        rd: u32,
        rn: u32,
    ) -> Result<(), BadAlloc> {
        vector::push(
            &mut self.code,
            Instruction {
                op,
                rd,
                rn,
                rm: 0,
                field: 0,
                fixup,
                preserve_fenv: false,
                target,
                addend: 0,
            },
        )
    }

    pub fn bind(&mut self, label: u32) {
        let pc = self.code.len() as u32;
        if let Some(slot) = self.labels.get_mut(label as usize) {
            *slot = pc;
        }
        self.last_bound = pc;
    }
}

pub fn remove_instructions(f: &mut Function, removed: &[u32]) {
    let Some((&first_removed, rest)) = removed.split_first() else {
        return;
    };
    let mut written = first_removed as usize;
    let mut first = written + 1;
    for &end in rest {
        let end = end as usize;
        if first < end {
            f.code.copy_within(first..end, written);
            written += end - first;
        }
        first = end + 1;
    }
    let len = f.code.len();
    if first < len {
        f.code.copy_within(first..len, written);
        written += len - first;
    }
    f.code.truncate(written);
    let mapped = |pc| pc - lower_bound(removed, &pc, &|a, b| a < b) as u32;
    for label in &mut f.labels {
        if *label != kNoId {
            *label = mapped(*label);
        }
    }
    for event in &mut f.frame_events {
        event.pc = 4 * mapped(event.pc / 4);
    }
    for site in &mut f.sites {
        site.begin = 4 * mapped(site.begin / 4);
        site.end = 4 * mapped(site.end / 4);
    }
    for pad in &mut f.pads {
        if *pad != kNoId {
            *pad = 4 * mapped(*pad / 4);
        }
    }
}

// Puts added[i] after the instruction at places[i]; the places ascend.
pub fn insert_instructions(
    f: &mut Function,
    places: &[u32],
    added: &[Instruction],
) -> Result<(), BadAlloc> {
    if places.is_empty() {
        return Ok(());
    }
    let n = f.code.len();
    let mut code = Vec::new();
    vector::reserve(&mut code, n + places.len())?;
    let mut pending = places.iter().copied().zip(added.iter().copied()).peekable();
    for (at, &ins) in f.code.iter().enumerate() {
        vector::push(&mut code, ins)?;
        if let Some(&(place, extra)) = pending.peek()
            && place == at as u32
        {
            vector::push(&mut code, extra)?;
            pending.next();
        }
    }
    std::mem::swap(&mut f.code, &mut code);
    let mapped = |pc: u32| pc.wrapping_add(lower_bound(places, &pc, &|a, b| a < b) as u32);
    for label in &mut f.labels {
        if *label != kNoId {
            *label = mapped(*label);
        }
    }
    for event in &mut f.frame_events {
        event.pc = 4u32.wrapping_mul(mapped(event.pc / 4));
    }
    for site in &mut f.sites {
        site.begin = 4u32.wrapping_mul(mapped(site.begin / 4));
        site.end = 4u32.wrapping_mul(mapped(site.end / 4));
    }
    for pad in &mut f.pads {
        if *pad != kNoId {
            *pad = 4u32.wrapping_mul(mapped(*pad / 4));
        }
    }
    Ok(())
}

// Fuse only pairs in reach of a signed 14-bit word offset.
pub fn fold_bit_tests(f: &mut Function, tests: &[BitTest]) -> Result<(), BadAlloc> {
    let mut removed = Vec::new();
    for test in tests {
        let Some([mask, branch_ref]) = f
            .code
            .get_mut(test.pc as usize..)
            .and_then(|s| s.first_chunk_mut::<2>())
        else {
            continue;
        };
        let branch = *branch_ref;
        let zero = matches!(branch.op, Op::Cbz | Op::CbzW);
        if (!zero && branch.op != Op::Cbnz && branch.op != Op::CbnzW)
            || branch.fixup != Fixup::Block
            || branch.rd != mask.rd
        {
            continue;
        }
        let Some(&target_pc) = f.labels.get(branch.target as usize) else {
            continue;
        };
        let distance = i64::from(target_pc) - i64::from(test.pc);
        if !(-8192..8192).contains(&distance) {
            continue;
        }
        let reg = mask.rn;
        *mask = branch;
        mask.op = if zero { Op::Tbz } else { Op::Tbnz };
        mask.rd = reg;
        mask.field = ((test.bit & 32) << 26) | ((test.bit & 31) << 19);
        vector::push(&mut removed, test.pc + 1)?;
    }
    remove_instructions(f, &removed);
    Ok(())
}

// Redirect an edge move to the identical move that falls through to its target.
pub fn share_edge_moves(f: &mut Function, tests: &mut [BitTest]) -> Result<(), BadAlloc> {
    let labels = f.labels.len() as u32;
    if labels < 2 || f.code.len() > (1 << 18) {
        return Ok(());
    }
    let mut redirect = Vec::new();
    for label in 0..labels as usize {
        let Some(&pc_u32) = f.labels.get(label) else {
            continue;
        };
        let pc = pc_u32 as usize;
        let Some(&[mov, branch]) = f.code.get(pc..).and_then(|s| s.first_chunk::<2>()) else {
            continue;
        };
        if mov.op != Op::Orr
            || mov.rn != 31
            || mov.field != 0
            || mov.fixup != Fixup::None
            || branch.op != Op::B
            || branch.fixup != Fixup::Block
        {
            continue;
        }
        let Some(&dest_u32) = f.labels.get(branch.target as usize) else {
            continue;
        };
        let dest = dest_u32 as usize;
        if dest == 0 || dest >= f.code.len() || dest - 1 == pc {
            continue;
        }
        let Some(previous) = f.code.get(dest - 1) else {
            continue;
        };
        if previous.op != mov.op
            || previous.rn != mov.rn
            || previous.rd != mov.rd
            || previous.rm != mov.rm
            || previous.field != 0
            || previous.fixup != Fixup::None
        {
            continue;
        }
        let address = 4 * dest as u32;
        let event = lower_bound(&f.frame_events, &address, &|e, address| e.pc < *address);
        if f.frame_events.get(event).is_some_and(|e| e.pc == address) {
            continue;
        }
        if redirect.is_empty() {
            vector::assign(&mut redirect, labels as usize, kNoId)?;
        }
        if let Some(slot) = redirect.get_mut(label) {
            *slot = f.labels.len() as u32;
        }
        vector::push(&mut f.labels, dest as u32 - 1)?;
    }
    if redirect.is_empty() {
        return Ok(());
    }
    for ins in &mut f.code {
        if ins.fixup == Fixup::Block
            && ins.op != Op::Adr
            && let Some(&redir) = redirect.get(ins.target as usize)
            && redir != kNoId
        {
            ins.target = redir;
        }
    }
    let n = f.code.len() as u32;
    let mut kept = Vec::new();
    vector::resize(&mut kept, n as usize + 1, 0u8)?;
    for ins in &f.code {
        if ins.fixup == Fixup::Block
            && let Some(&lbl) = f.labels.get(ins.target as usize)
            && lbl < n
            && let Some(slot) = kept.get_mut(lbl as usize)
        {
            *slot = 1;
        }
    }
    for event in &f.frame_events {
        if let Some(slot) = kept.get_mut(n.min(event.pc / 4) as usize) {
            *slot = 1;
        }
    }
    for &pad in &f.pads {
        if pad != kNoId
            && let Some(slot) = kept.get_mut(n.min(pad / 4) as usize)
        {
            *slot = 1;
        }
    }
    let mut removed = Vec::new();
    for (&pc, &redir) in f.labels.iter().zip(&redirect) {
        if redir == kNoId
            || pc == 0
            || kept.get(pc as usize).copied().unwrap_or(1) != 0
            || kept.get((pc + 1) as usize).copied().unwrap_or(1) != 0
        {
            continue;
        }
        let Some(prev) = f.code.get((pc - 1) as usize) else {
            continue;
        };
        if matches!(prev.op, Op::B | Op::Ret | Op::Br | Op::Brk) && !removed.contains(&pc) {
            vector::push(&mut removed, pc)?;
            vector::push(&mut removed, pc + 1)?;
        }
    }
    sort(&mut removed, |a, b| a < b);
    remove_instructions(f, &removed);
    for test in tests {
        test.pc -= lower_bound(&removed, &test.pc, &|a, b| a < b) as u32;
    }
    Ok(())
}

// The jumps of a table an ADR addresses stay one instruction wide.
fn mark_tables(f: &Function, table: &mut Vec<u8>) -> Result<(), BadAlloc> {
    for inst in &f.code {
        if inst.op == Op::Adr && inst.fixup == Fixup::Block && inst.addend != 0 {
            if table.is_empty() {
                vector::resize(table, f.code.len(), 0)?;
            }
            let Some(&start) = f.labels.get(inst.target as usize) else {
                continue;
            };
            let start = start as usize;
            if let (Some(code_tail), Some(table_tail)) =
                (f.code.get(start..), table.get_mut(start..))
            {
                for (code_ins, slot) in code_tail.iter().zip(table_tail) {
                    if code_ins.op != Op::B || *slot != 0 {
                        break;
                    }
                    *slot = 1;
                }
            }
        }
    }
    Ok(())
}

fn conditional_branch(ins: &Instruction) -> bool {
    ins.fixup == Fixup::Block
        && matches!(
            ins.op,
            Op::BCond | Op::Cbz | Op::Cbnz | Op::CbzW | Op::CbnzW | Op::Tbz | Op::Tbnz
        )
}

// Invert out-of-range branches over a new jump. Repeat after each insertion pass.
pub fn relax_branches(f: &mut Function) -> Result<(), BadAlloc> {
    if f.code.len() < (1 << 13) {
        return Ok(());
    }
    let mut far = Vec::new();
    let mut jumps = Vec::new();
    loop {
        far.clear();
        jumps.clear();
        for (at, branch) in f.code.iter_mut().enumerate() {
            let pc = at as u32;
            if !conditional_branch(branch) {
                continue;
            }
            let Some(&target_pc) = f.labels.get(branch.target as usize) else {
                continue;
            };
            let displacement = i64::from(target_pc) - i64::from(pc);
            let reach = 1i64
                << if matches!(branch.op, Op::Tbz | Op::Tbnz) {
                    13
                } else {
                    18
                };
            if displacement >= -reach && displacement < reach {
                continue;
            }
            let target = branch.target;
            match branch.op {
                Op::BCond => {
                    if branch.rd >= 14 {
                        *branch = Instruction {
                            op: Op::B,
                            rd: 0,
                            rn: 0,
                            rm: 0,
                            field: 0,
                            fixup: Fixup::Block,
                            preserve_fenv: false,
                            target,
                            addend: 0,
                        };
                        continue;
                    }
                    branch.rd ^= 1;
                }
                Op::Cbz => branch.op = Op::Cbnz,
                Op::Cbnz => branch.op = Op::Cbz,
                Op::CbzW => branch.op = Op::CbnzW,
                Op::CbnzW => branch.op = Op::CbzW,
                _ => {
                    branch.op = if branch.op == Op::Tbz {
                        Op::Tbnz
                    } else {
                        Op::Tbz
                    }
                }
            }
            branch.target = f.labels.len() as u32;
            vector::push(&mut f.labels, pc + 1)?;
            vector::push(&mut far, pc)?;
            vector::push(
                &mut jumps,
                Instruction {
                    op: Op::B,
                    rd: 0,
                    rn: 0,
                    rm: 0,
                    field: 0,
                    fixup: Fixup::Block,
                    preserve_fenv: false,
                    target,
                    addend: 0,
                },
            )?;
        }
        if far.is_empty() {
            return Ok(());
        }
        insert_instructions(f, &far, &jumps)?;
    }
}

fn repeatable(ins: &Instruction) -> bool {
    if ins.fixup != Fixup::None {
        return false;
    }
    !matches!(
        ins.op,
        Op::Br
            | Op::Blr
            | Op::Ret
            | Op::Svc
            | Op::Brk
            | Op::Adrp
            | Op::Ldar
            | Op::Stlr
            | Op::Ldxr
            | Op::Stxr
            | Op::Clrex
            | Op::Dmb
            | Op::ReadThreadPointer
    )
}

#[derive(Clone, Copy)]
struct TestCopy {
    at: u32,
    test: u32,
    length: u32,
    fall: u32,
}

fn find_test_copy<'pc>(
    code: DenseSlice<'pc, '_, Instruction>,
    labels: &[u32],
    blocked: DenseSlice<'pc, '_, u8>,
    pc: ValidIdx<'pc>,
) -> Option<TestCopy> {
    let n = code.len() as u32;
    let test = *labels.get(code[pc].target as usize)?;
    if test >= n || test == pc.raw() || test == pc.raw() + 1 {
        return None;
    }
    let code_tail = code.as_slice().get(test as usize..)?;
    let blocked_tail = blocked.as_slice().get(test as usize..)?;
    let mut length = 0usize;
    for (ins, &blk) in code_tail.iter().zip(blocked_tail) {
        if blk != 0 || length > kShortTest as usize || !repeatable(ins) {
            break;
        }
        length += 1;
    }
    if length > kShortTest as usize {
        return None;
    }
    let &[branch_ins, after, ..] = code_tail.get(length..)? else {
        return None;
    };
    if *blocked_tail.get(length)? != 0 || !conditional_branch(&branch_ins) {
        return None;
    }
    let branch = test + length as u32;
    let jumps = after.op == Op::B && after.fixup == Fixup::Block;
    let fall = if jumps {
        *labels.get(after.target as usize)?
    } else {
        branch + 1
    };
    if *labels.get(branch_ins.target as usize)? != pc.raw() + 1 && fall != pc.raw() + 1 {
        return None;
    }
    Some(TestCopy {
        at: pc.raw(),
        test,
        length: length as u32,
        fall: if jumps { after.target } else { kNoLabel },
    })
}

// A short branch keeps its original encodable displacement. Table entries
// remain one instruction wide even when their destination is adjacent.
pub fn simplify_branches(f: &mut Function) -> Result<(), BadAlloc> {
    let n_usize = f.code.len();
    if !(2..(1 << 18)).contains(&n_usize) {
        return Ok(());
    }
    let mut anchored = Vec::new();
    vector::resize(&mut anchored, n_usize + 1, 0u8)?;
    let mut table = Vec::new();
    for &pc in &f.labels {
        if let Some(slot) = anchored.get_mut(pc as usize) {
            *slot = 1;
        }
    }
    for event in &f.frame_events {
        if let Some(slot) = anchored.get_mut((event.pc / 4) as usize) {
            *slot = 1;
        }
    }
    for &pad in &f.pads {
        if pad != kNoId
            && let Some(slot) = anchored.get_mut((pad / 4) as usize)
        {
            *slot = 1;
        }
    }
    mark_tables(f, &mut table)?;
    let mut removed = Vec::new();
    IndexSpace::with(n_usize, |pcs| -> Result<(), BadAlloc> {
        let mut code_d = pcs.slice_mut(&mut f.code);
        let mut anchored_d = pcs.slice_mut(&mut anchored);
        let table_d = (!table.is_empty()).then(|| pcs.slice(&table));
        let labels = &mut f.labels;
        for pc in pcs.iter() {
            let ins = code_d[pc];
            if ins.fixup != Fixup::Block || ins.op == Op::Adr {
                continue;
            }
            let Some(&to_init) = labels.get(ins.target as usize) else {
                continue;
            };
            let Some(mut to) = pcs.get(to_init) else {
                continue;
            };
            let is_tb = matches!(ins.op, Op::Tbz | Op::Tbnz);
            let mut step = 0;
            while step < 8 && code_d[to].op == Op::B && code_d[to].fixup == Fixup::Block {
                let target = code_d[to].target;
                let Some(&dest_raw) = labels.get(target as usize) else {
                    break;
                };
                let Some(dest) = pcs.get(dest_raw) else {
                    break;
                };
                let distance = i64::from(dest.raw()) - i64::from(pc.raw());
                if dest == to || (is_tb && !(-8192..8192).contains(&distance)) {
                    break;
                }
                to = dest;
                code_d[pc].target = target;
                step += 1;
            }
            if ins.op != Op::B {
                continue;
            }
            let mut to_raw = to.raw();
            if pc.raw() != 0
                && anchored_d[pc] == 0
                && let Some(prev_pc) = pcs.get(pc.raw() - 1)
            {
                let prev = code_d[prev_pc];
                let test = code_d[to];
                if prev.op == Op::MovZ
                    && prev.rd != 31
                    && prev.fixup == Fixup::None
                    && prev.rd == test.rd
                    && test.fixup == Fixup::Block
                    && matches!(test.op, Op::Cbz | Op::CbzW | Op::Cbnz | Op::CbnzW)
                {
                    let value =
                        u64::from((prev.field >> 5) & 65535) << (16 * ((prev.field >> 21) & 3));
                    let is_zero = if matches!(test.op, Op::CbzW | Op::CbnzW) {
                        value as u32 == 0
                    } else {
                        value == 0
                    };
                    if is_zero == matches!(test.op, Op::Cbz | Op::CbzW) {
                        code_d[pc].target = test.target;
                        if let Some(&new_to) = labels.get(test.target as usize) {
                            to_raw = new_to;
                        }
                    } else if let Some(to_next) = pcs.get(to.raw() + 1) {
                        code_d[pc].target = labels.len() as u32;
                        vector::push(labels, to_next.raw())?;
                        anchored_d[to_next] = 1;
                        to_raw = to_next.raw();
                    }
                }
            }
            if table_d.is_some_and(|t| t[pc] != 0) {
                continue;
            }
            if to_raw == pc.raw() + 1 {
                vector::push(&mut removed, pc.raw())?;
                continue;
            }
            if pc.raw() == 0 || anchored_d[pc] != 0 {
                continue;
            }
            let jump_target = code_d[pc].target;
            let Some(prev_pc) = pcs.get(pc.raw() - 1) else {
                continue;
            };
            let cond = &mut code_d[prev_pc];
            if cond.fixup != Fixup::Block
                || labels.get(cond.target as usize).copied() != Some(pc.raw() + 1)
            {
                continue;
            }
            match cond.op {
                Op::BCond => cond.rd ^= 1,
                Op::Cbz => cond.op = Op::Cbnz,
                Op::Cbnz => cond.op = Op::Cbz,
                Op::CbzW => cond.op = Op::CbnzW,
                Op::CbnzW => cond.op = Op::CbzW,
                Op::Tbz | Op::Tbnz => {
                    let words = i64::from(to_raw) - i64::from(pc.raw() - 1);
                    if !(-8192..8192).contains(&words) {
                        continue;
                    }
                    cond.op = if cond.op == Op::Tbz {
                        Op::Tbnz
                    } else {
                        Op::Tbz
                    };
                }
                _ => continue,
            }
            cond.target = jump_target;
            vector::push(&mut removed, pc.raw())?;
        }
        Ok(())
    })?;
    if !removed.is_empty() {
        remove_instructions(f, &removed);
    }
    Ok(())
}

pub fn return_directly(f: &mut Function) -> Result<(), BadAlloc> {
    let mut table = Vec::new();
    mark_tables(f, &mut table)?;
    let n = f.code.len();
    IndexSpace::with(n, |pcs| {
        let mut code_d = pcs.slice_mut(&mut f.code);
        let table_d = (!table.is_empty()).then(|| pcs.slice(&table));
        let labels = &f.labels;
        for pc in pcs.iter() {
            let jump = code_d[pc];
            if jump.op != Op::B || jump.fixup != Fixup::Block || table_d.is_some_and(|t| t[pc] != 0)
            {
                continue;
            }
            let Some(&to_raw) = labels.get(jump.target as usize) else {
                continue;
            };
            let Some(to) = pcs.get(to_raw) else {
                continue;
            };
            let ret = code_d[to];
            if ret.op == Op::Ret && ret.fixup == Fixup::None {
                code_d[pc] = ret;
            }
        }
    });
    Ok(())
}

fn flag_compare(ins: &Instruction, count: &mut usize, regs: &mut [u32; 2]) -> bool {
    if ins.fixup != Fixup::None || ins.preserve_fenv {
        return false;
    }
    match ins.op {
        Op::Subs | Op::SubsW | Op::Fcmp => {
            regs[0] = ins.rn;
            regs[1] = ins.rm;
            *count = 2;
            ins.op == Op::Fcmp || ins.rd == 31
        }
        Op::SubsIW | Op::SubsIX | Op::AddsIW | Op::AddsIX | Op::FcmpZero => {
            regs[0] = ins.rn;
            *count = 1;
            ins.op == Op::FcmpZero || ins.rd == 31
        }
        _ => false,
    }
}

// Check each incoming path up to the last compare, allowing only
// conditional branches and moves that do not write its operands.
#[allow(clippy::too_many_arguments)]
fn flags_hold<'pc>(
    pcs: IndexSpace<'pc>,
    code: DenseSlice<'pc, '_, Instruction>,
    first0: DenseSlice<'pc, '_, u32>,
    first1: DenseSlice<'pc, '_, u32>,
    from: &[ValidIdx<'pc>],
    entered: DenseSlice<'pc, '_, u8>,
    at: ValidIdx<'pc>,
    compare: &Instruction,
    regs: &[u32; 2],
    count: usize,
) -> bool {
    let same = |ins: &Instruction| {
        ins.op == compare.op
            && ins.rd == compare.rd
            && ins.rn == compare.rn
            && ins.rm == compare.rm
            && ins.field == compare.field
            && ins.fixup == Fixup::None
    };
    let passes = |ins: &Instruction| {
        if conditional_branch(ins) {
            return true;
        }
        if (ins.op != Op::Orr && ins.op != Op::OrrW) || ins.fixup != Fixup::None {
            return false;
        }
        if count != 0 && (ins.rd == regs[0] || (count > 1 && ins.rd == regs[1])) {
            return false;
        }
        true
    };
    let mut stack = [at; 32];
    let mut seen = [at; 32];
    let mut depth = 1usize;
    let mut visited = 1usize;
    let visit = |point: ValidIdx<'pc>,
                 stack: &mut [ValidIdx<'pc>; 32],
                 depth: &mut usize,
                 seen: &mut [ValidIdx<'pc>; 32],
                 visited: &mut usize| {
        if seen.iter().take(*visited).any(|&x| x == point) {
            return true;
        }
        let Some(seen_slot) = seen.get_mut(*visited) else {
            return false;
        };
        if entered[point] != 0 {
            return false;
        }
        let Some(stack_slot) = stack.get_mut(*depth) else {
            return false;
        };
        *seen_slot = point;
        *visited += 1;
        *stack_slot = point;
        *depth += 1;
        true
    };
    while depth != 0 {
        depth -= 1;
        let Some(&point) = stack.get(depth) else {
            break;
        };
        let start = first0[point] as usize;
        let end = first1[point] as usize;
        if let Some(preds) = from.get(start..end) {
            for &pred in preds {
                if !visit(pred, &mut stack, &mut depth, &mut seen, &mut visited) {
                    return false;
                }
            }
        }
        if point.raw() == 0 {
            return false;
        }
        let Some(prev) = pcs.get(point.raw() - 1) else {
            return false;
        };
        let before = &code[prev];
        if matches!(before.op, Op::B | Op::Ret | Op::Br | Op::Brk) || same(before) {
            continue;
        }
        if !passes(before) || !visit(prev, &mut stack, &mut depth, &mut seen, &mut visited) {
            return false;
        }
    }
    true
}

pub fn drop_repeated_compares(f: &mut Function) -> Result<(), BadAlloc> {
    let n = f.code.len();
    if !(3..(1 << 18)).contains(&n) {
        return Ok(());
    }
    let mut removed = Vec::new();
    IndexSpace::with(n, |pcs| -> Result<(), BadAlloc> {
        let mut candidates_storage = Vec::new();
        let mut candidates = pcs.bounded_vec(&mut candidates_storage);
        for (pc, [before, ins]) in pcs.range(1, pcs.len_u32()).zip(f.code.array_windows::<2>()) {
            let mut regs = [0; 2];
            let mut count = 0;
            if flag_compare(ins, &mut count, &mut regs)
                && (matches!(
                    before.op,
                    Op::B | Op::Ret | Op::Br | Op::Brk | Op::Orr | Op::OrrW
                ) || conditional_branch(before)
                    || flag_compare(before, &mut count, &mut regs))
            {
                candidates.push(pc)?;
            }
        }
        if candidates.is_empty() {
            return Ok(());
        }
        let mut entered = Vec::new();
        vector::resize(&mut entered, n + 1, 0u8)?;
        let mut table = Vec::new();
        for &pad in &f.pads {
            if pad != kNoId
                && let Some(slot) = entered.get_mut(n.min((pad / 4) as usize))
            {
                *slot = 1;
            }
        }
        mark_tables(f, &mut table)?;
        for (e, &t) in entered.iter_mut().zip(&table) {
            *e |= t;
        }
        let mut first = Vec::new();
        vector::resize(&mut first, n + 2, 0u32)?;
        if let Some(first_counts_raw) = first.get_mut(1..=n) {
            let mut first_counts = pcs.slice_mut(first_counts_raw);
            for ins in &f.code {
                if ins.fixup == Fixup::Block
                    && let Some(&raw_t) = f.labels.get(ins.target as usize)
                    && let Some(t) = pcs.get(raw_t)
                {
                    first_counts[t] += 1;
                }
            }
        }
        let mut prefix = 0u32;
        for slot in &mut first {
            prefix += *slot;
            *slot = prefix;
        }
        let Some((&total, init)) = first.split_last() else {
            return Ok(());
        };
        let mut from = Vec::new();
        IndexSpace::with(total as usize, |edges| -> Result<(), BadAlloc> {
            let mut from_d = edges.assign_zero_valid_table(pcs, &mut from)?;
            let mut fill = Vec::new();
            vector::assign_copy(&mut fill, init)?;
            let code_d = pcs.slice(&f.code);
            let table_d = (!table.is_empty()).then(|| pcs.slice(&table));
            {
                let mut entered_d = pcs.slice_mut(&mut entered);
                let mut fill_d = pcs.slice_mut(&mut fill);
                for pc in pcs.iter() {
                    let ins = &code_d[pc];
                    if ins.fixup == Fixup::Block
                        && let Some(&raw_t) = f.labels.get(ins.target as usize)
                        && let Some(target) = pcs.get(raw_t)
                    {
                        if ins.op == Op::Adr || table_d.is_some_and(|t| t[pc] != 0) {
                            entered_d[target] = 1;
                        }
                        let slot = fill_d[target];
                        fill_d[target] = slot + 1;
                        if let Some(edge) = edges.get(slot) {
                            from_d[edge] = pc;
                        }
                    }
                }
            }
            let mut blocked = Vec::new();
            vector::assign_copy(&mut blocked, &entered)?;
            for event in &f.frame_events {
                if let Some(slot) = blocked.get_mut(n.min((event.pc / 4) as usize)) {
                    *slot = 1;
                }
            }
            let entered_d = pcs.slice(&entered);
            let blocked_d = pcs.slice(&blocked);
            let first0 = pcs.slice(&first);
            let first1 = pcs.slice(first.get(1..).unwrap_or(&[]));
            let from_slice = from_d.as_slice();
            for &pc in candidates.as_slice() {
                let mut regs = [0; 2];
                let mut count = 0;
                let compare = &code_d[pc];
                if blocked_d[pc] == 0
                    && flag_compare(compare, &mut count, &mut regs)
                    && flags_hold(
                        pcs, code_d, first0, first1, from_slice, entered_d, pc, compare, &regs,
                        count,
                    )
                {
                    vector::push(&mut removed, pc.raw())?;
                }
            }
            Ok(())
        })
    })?;
    remove_instructions(f, &removed);
    Ok(())
}

fn conditional_form(compare: &Instruction, condition: u32, flags: u32) -> Option<Instruction> {
    if compare.fixup != Fixup::None
        || compare.preserve_fenv
        || compare.rd != if compare.op == Op::Fcmp { 0 } else { 31 }
    {
        return None;
    }
    let mut out = Instruction {
        op: compare.op,
        rd: flags,
        rn: compare.rn,
        rm: compare.rm,
        field: condition << 12,
        fixup: Fixup::None,
        preserve_fenv: false,
        target: 0,
        addend: 0,
    };
    let valid = match compare.op {
        Op::Subs | Op::SubsW => {
            out.op = if compare.op == Op::Subs {
                Op::Ccmp
            } else {
                Op::CcmpW
            };
            compare.field == 0
        }
        Op::SubsIX | Op::SubsIW => {
            // Immediate CMP reads SP as register 31; CCMP reads XZR.
            out.op = if compare.op == Op::SubsIX {
                Op::CcmpI
            } else {
                Op::CcmpIW
            };
            out.rm = compare.field >> 10;
            compare.rn != 31 && compare.field < (32 << 10) && compare.field & 1023 == 0
        }
        Op::Fcmp => {
            out.op = Op::Fccmp;
            out.field |= compare.field;
            compare.field & !(1 << 22) == 0
        }
        _ => false,
    };
    valid.then_some(out)
}

// Place the more frequent edge on the conditional branch when neither
// destination falls through.
pub fn orient_branches(f: &mut Function, estimates: &[BranchEstimate]) -> Result<(), BadAlloc> {
    let n_usize = f.code.len();
    let n = n_usize as u32;
    let blocks = estimates.len().min(f.labels.len());
    if !(2..(1 << 18)).contains(&n_usize) || blocks == 0 {
        return Ok(());
    }
    let pairs = f.code.array_windows::<2>().any(|[cond, jump]| {
        jump.op == Op::B && jump.fixup == Fixup::Block && conditional_branch(cond)
    });
    if !pairs {
        return Ok(());
    }
    let mut anchored = Vec::new();
    vector::resize(&mut anchored, n_usize + 1, 0u8)?;
    let mut table = Vec::new();
    let mut block_at = Vec::new();
    vector::resize(&mut block_at, n_usize + 1, kNoId)?;
    for &pc in &f.labels {
        if let Some(slot) = anchored.get_mut(pc as usize) {
            *slot = 1;
        }
    }
    for event in &f.frame_events {
        if let Some(slot) = anchored.get_mut((event.pc / 4) as usize) {
            *slot = 1;
        }
    }
    for &pad in &f.pads {
        if pad != kNoId
            && let Some(slot) = anchored.get_mut((pad / 4) as usize)
        {
            *slot = 1;
        }
    }
    mark_tables(f, &mut table)?;
    // A forwarding block can share the label of the block with the branch.
    for (block, (&label, est)) in f.labels.iter().zip(estimates).enumerate() {
        if label < n
            && let Some(slot) = block_at.get_mut(label as usize)
            && (*slot == kNoId || est.yes != kNoId)
        {
            *slot = block as u32;
        }
    }
    IndexSpace::with2(n_usize - 1, blocks, |win, blks| {
        let block_at0 = win.slice(&block_at);
        let anchored1 = win.slice(anchored.get(1..).unwrap_or(&[]));
        let table1 = (!table.is_empty()).then(|| win.slice(table.get(1..).unwrap_or(&[])));
        let estimates_d = blks.slice(estimates);
        let mut current = kNoId;
        for pc in win.iter() {
            if block_at0[pc] != kNoId {
                current = block_at0[pc];
            }
            let Some([cond, jump]) = f
                .code
                .get_mut(pc.usize()..)
                .and_then(|s| s.first_chunk_mut::<2>())
            else {
                break;
            };
            let Some(cur) = blks.get(current) else {
                continue;
            };
            if anchored1[pc] != 0
                || table1.is_some_and(|t| t[pc] != 0)
                || jump.op != Op::B
                || jump.fixup != Fixup::Block
                || cond.fixup != Fixup::Block
                || (cond.op == Op::BCond && cond.rd >= 14)
            {
                continue;
            }
            let e = &estimates_d[cur];
            let taken = cond.target;
            let other = jump.target;
            if !((taken == e.yes && other == e.no) || (taken == e.no && other == e.yes)) {
                continue;
            }
            let (Some(&taken_pc), Some(&other_pc)) =
                (f.labels.get(taken as usize), f.labels.get(other as usize))
            else {
                continue;
            };
            if taken_pc == pc.raw() + 2
                || other_pc == pc.raw() + 2
                || (if other == e.yes { e.to_yes } else { e.to_no })
                    <= (if taken == e.yes { e.to_yes } else { e.to_no })
            {
                continue;
            }
            match cond.op {
                Op::BCond => cond.rd ^= 1,
                Op::Cbz => cond.op = Op::Cbnz,
                Op::Cbnz => cond.op = Op::Cbz,
                Op::CbzW => cond.op = Op::CbnzW,
                Op::CbnzW => cond.op = Op::CbzW,
                _ => continue,
            }
            cond.target = other;
            jump.target = taken;
        }
    });
    Ok(())
}

// Merge adjacent compares when the second test has no external entry and
// its block runs at least half as often as the first block.
pub fn conditional_compares(f: &mut Function, block_frequency: &[u64]) -> Result<(), BadAlloc> {
    let n_usize = f.code.len();
    let blocks = block_frequency.len().min(f.labels.len());
    if !(3..(1 << 18)).contains(&n_usize) || blocks == 0 {
        return Ok(());
    }
    let mut entered = Vec::new();
    vector::resize(&mut entered, n_usize + 1, 0u8)?;
    let mut starts = Vec::new();
    vector::resize(&mut starts, n_usize + 1, 0u8)?;
    let mut frequency = Vec::new();
    vector::resize(&mut frequency, n_usize + 1, 0u64)?;
    for event in &f.frame_events {
        if let Some(slot) = entered.get_mut((event.pc / 4) as usize) {
            *slot = 1;
        }
    }
    for &pad in &f.pads {
        if pad != kNoId
            && let Some(slot) = entered.get_mut((pad / 4) as usize)
        {
            *slot = 1;
        }
    }
    IndexSpace::with(n_usize, |pcs| {
        let mut entered_d = pcs.slice_mut(&mut entered);
        let mut starts_d = pcs.slice_mut(&mut starts);
        let mut freq_d = pcs.slice_mut(&mut frequency);
        for ins in &f.code {
            if ins.fixup == Fixup::Block
                && let Some(&lbl) = f.labels.get(ins.target as usize)
                && let Some(p) = pcs.get(lbl)
            {
                entered_d[p] = 1;
            }
        }
        for (&label, &bfreq) in f.labels.iter().zip(block_frequency) {
            if let Some(p) = pcs.get(label) {
                starts_d[p] = 1;
                freq_d[p] = freq_d[p].max(bfreq);
            }
        }
    });
    let mut removed = Vec::new();
    IndexSpace::with(n_usize - 2, |win| -> Result<(), BadAlloc> {
        let starts0 = win.slice(&starts);
        let freq0 = win.slice(&frequency);
        let entered1 = win.slice(entered.get(1..).unwrap_or(&[]));
        let entered2 = win.slice(entered.get(2..).unwrap_or(&[]));
        let starts1 = win.slice(starts.get(1..).unwrap_or(&[]));
        let freq1 = win.slice(frequency.get(1..).unwrap_or(&[]));
        let mut current = 0u64;
        let mut pc = 0u32;
        while let Some(w) = win.get(pc) {
            if starts0[w] != 0 {
                current = freq0[w];
            }
            let Some([first, compare, second]) = f
                .code
                .get_mut(w.usize()..)
                .and_then(|s| s.first_chunk_mut::<3>())
            else {
                break;
            };
            if first.op != Op::BCond
                || first.fixup != Fixup::Block
                || first.rd >= 14
                || second.op != Op::BCond
                || second.fixup != Fixup::Block
                || second.rd >= 14
                || entered1[w] != 0
                || entered2[w] != 0
                || starts1[w] == 0
                || freq1[w] < current - current / 2
            {
                pc += 1;
                continue;
            }
            let (Some(&taken), Some(&other)) = (
                f.labels.get(first.target as usize),
                f.labels.get(second.target as usize),
            ) else {
                pc += 1;
                continue;
            };
            if taken != other && taken != pc + 3 {
                pc += 1;
                continue;
            }
            let Some(merged) = conditional_form(
                compare,
                first.rd ^ 1,
                nzcv_satisfying(if taken == other {
                    second.rd
                } else {
                    second.rd ^ 1
                }),
            ) else {
                pc += 1;
                continue;
            };
            *compare = merged;
            vector::push(&mut removed, pc)?;
            // The merged branch may start the next pair with the same estimate.
            pc += 2;
        }
        Ok(())
    })?;
    remove_instructions(f, &removed);
    Ok(())
}

pub fn copy_short_tests(f: &mut Function) -> Result<(), BadAlloc> {
    let n_usize = f.code.len();
    let n = n_usize as u32;
    if !(3..(1 << 17)).contains(&n_usize) {
        return Ok(());
    }
    let mut blocked = Vec::new();
    vector::resize(&mut blocked, n_usize + 1, 0u8)?;
    let mut table = Vec::new();
    for event in &f.frame_events {
        if let Some(slot) = blocked.get_mut((event.pc / 4) as usize) {
            *slot = 1;
        }
    }
    for &pad in &f.pads {
        if pad != kNoId
            && let Some(slot) = blocked.get_mut((pad / 4) as usize)
        {
            *slot = 1;
        }
    }
    mark_tables(f, &mut table)?;
    let mut copies = Vec::new();
    let mut growth = 0;
    let mut bit_tests = false;
    IndexSpace::with(n_usize, |pcs| -> Result<(), BadAlloc> {
        let code_d = pcs.slice(&f.code);
        let blocked_d = pcs.slice(&blocked);
        let table_d = (!table.is_empty()).then(|| pcs.slice(&table));
        let labels = &f.labels;
        for pc in pcs.iter() {
            let ins = &code_d[pc];
            bit_tests |= matches!(ins.op, Op::Tbz | Op::Tbnz);
            if ins.op != Op::B || ins.fixup != Fixup::Block || table_d.is_some_and(|t| t[pc] != 0) {
                continue;
            }
            let Some(copy) = find_test_copy(code_d, labels, blocked_d, pc) else {
                continue;
            };
            vector::push(&mut copies, copy)?;
            growth += copy.length + 1;
        }
        Ok(())
    })?;
    if copies.is_empty() || n + growth >= (1 << 18) || (bit_tests && n + growth >= 8192) {
        return Ok(());
    }
    let mut moved = Vec::new();
    vector::resize(&mut moved, n_usize + 1, 0u32)?;
    let mut code = Vec::new();
    vector::reserve(&mut code, (n + growth) as usize)?;
    let mut pending = copies.iter().peekable();
    for (at, (offset, ins)) in moved.iter_mut().zip(&f.code).enumerate() {
        let pc = at as u32;
        *offset = code.len() as u32;
        let Some(&&copy) = pending.peek() else {
            vector::push(&mut code, *ins)?;
            continue;
        };
        if copy.at != pc {
            vector::push(&mut code, *ins)?;
            continue;
        }
        pending.next();
        let end = copy.test + copy.length + 1;
        if let Some(span) = f.code.get(copy.test as usize..end as usize) {
            vector::insert_copy(&mut code, span)?;
        }
        let mut fall = copy.fall;
        if fall == kNoLabel {
            fall = f.labels.len() as u32;
            vector::push(&mut f.labels, end)?;
        }
        vector::push(
            &mut code,
            Instruction {
                op: Op::B,
                rd: 0,
                rn: 0,
                rm: 0,
                field: 0,
                fixup: Fixup::Block,
                preserve_fenv: false,
                target: fall,
                addend: 0,
            },
        )?;
    }
    if let Some(last) = moved.last_mut() {
        *last = code.len() as u32;
    }
    std::mem::swap(&mut f.code, &mut code);
    for label in &mut f.labels {
        if *label != kNoId
            && let Some(&m) = moved.get(*label as usize)
        {
            *label = m;
        }
    }
    for event in &mut f.frame_events {
        if let Some(&m) = moved.get((event.pc / 4) as usize) {
            event.pc = 4 * m;
        }
    }
    for site in &mut f.sites {
        if let Some(&m) = moved.get((site.begin / 4) as usize) {
            site.begin = 4 * m;
        }
        if let Some(&m) = moved.get((site.end / 4) as usize) {
            site.end = 4 * m;
        }
    }
    for pad in &mut f.pads {
        if *pad != kNoId
            && let Some(&m) = moved.get((*pad / 4) as usize)
        {
            *pad = 4 * m;
        }
    }
    Ok(())
}

// Favor backward paths that touch fewer 64-byte instruction-cache lines.
pub fn place_short_loops(function: &Function, text: &mut Section) -> Result<(), BadAlloc> {
    let base = (text.bytes.len() / 4) as u32;
    let mut savings = [0u32; 4];
    let mut planned = false;
    for (at, ins) in function.code.iter().enumerate() {
        let end = at as u32;
        if ins.fixup != Fixup::Block || ins.op == Op::Adr {
            continue;
        }
        let Some(&start) = function.labels.get(ins.target as usize) else {
            continue;
        };
        if start >= end || end - start >= 96 {
            continue;
        }
        let distance = end - start;
        let best = distance / 16;
        let weight = if distance < 16 {
            4
        } else if distance < 48 {
            2
        } else {
            1
        };
        for (pad, saving) in savings.iter_mut().enumerate() {
            if (((base.wrapping_add(start).wrapping_add(pad as u32)) & 15) + distance) / 16 == best
            {
                *saving = saving.wrapping_add(weight);
                planned = true;
            }
        }
    }
    if !planned {
        return Ok(());
    }
    let mut pad = 0;
    for i in 1..4 {
        if savings[pad] < savings[i] {
            pad = i;
        }
    }
    text.align = text.align.max(64);
    for _ in 0..pad {
        put32(&mut text.bytes, 0xd503201f)?;
    }
    Ok(())
}

// Pack two jump-table distances per word when both fit in halfwords.
pub fn pack_tables(f: &mut Function) -> Result<(), BadAlloc> {
    let n = f.code.len() as u32;
    if n >= (1 << 15) {
        return Ok(());
    }
    let mut removed = Vec::new();
    let mut pc = 0;
    while pc + 3 < n {
        let at = pc as usize;
        pc += 1;
        let Some([adr, load, add]) = f.code.get_mut(at..).and_then(|s| s.first_chunk_mut::<3>())
        else {
            break;
        };
        if adr.op != Op::Adr
            || adr.fixup != Fixup::Block
            || adr.addend <= 1
            || load.op != Op::LdrSWReg
            || load.rd != 17
            || load.rn != 16
            || add.op != Op::Add
            || add.rd != 16
            || add.rn != 16
            || add.rm != 17
            || add.field != 0
        {
            continue;
        }
        let Some(&start) = f.labels.get(adr.target as usize) else {
            continue;
        };
        let count = adr.addend as u32;
        load.op = Op::LdrSHXReg; // the same extend, scaled by two
        add.field = 2 << 10;
        adr.addend = -adr.addend;
        if let Some(table) = f.code.get_mut(start as usize..) {
            let mut k = 0usize;
            while 2 * k < count as usize {
                let first_target = table.get(2 * k).map_or(0, |e| e.target);
                let second_addend = if 2 * k + 1 < count as usize {
                    table.get(2 * k + 1).map_or(-1, |e| e.target as i32)
                } else {
                    -1
                };
                if let Some(dst) = table.get_mut(k) {
                    dst.target = first_target;
                    dst.addend = second_addend;
                }
                k += 1;
            }
        }
        for k in count.div_ceil(2)..count {
            vector::push(&mut removed, start + k)?;
        }
    }
    sort(&mut removed, |a, b| a < b);
    remove_instructions(f, &removed);
    Ok(())
}

// A table entry holds a byte distance from the table as a word, or two
// word distances as halfwords. Labels remain instruction indices.
pub fn encode(
    function: &Function,
    symbols: &[u32],
    object: &mut ObjectFile,
    section: u32,
    resume: u32,
    placements: Option<&mut Vec<AssemblyPlacement>>,
) -> Result<(), Error> {
    let text = &mut object.sections[section as usize];
    let assembly_text = object.assembly_text;
    let object_symbols = &mut object.symbols;
    let assembly_fragments = &mut object.assembly_fragments;
    let start = text.bytes.len() as u64;
    let n_usize = function.code.len();
    let n = n_usize as u32;
    let mut table_at = Vec::new();
    let mut halves = Vec::new();
    let mut labels = Vec::new();
    let mut packet_offsets = Vec::new();
    IndexSpace::with2(
        n_usize,
        function.labels.len(),
        |pcs, lbls| -> Result<(), Error> {
            let code_d = pcs.slice(&function.code);
            let fn_labels_d = lbls.slice(&function.labels);
            for ins in code_d.iter() {
                if ins.op == Op::Adr && ins.fixup == Fixup::Block && ins.addend != 0 {
                    if table_at.is_empty() {
                        vector::assign(&mut table_at, n_usize, kNoLabel)?;
                    }
                    let start = fn_labels_d[lbls.expect(ins.target)];
                    let packed = ins.addend < 0;
                    if packed && halves.is_empty() {
                        vector::assign(&mut halves, n_usize, 0u8)?;
                    }
                    let entries = if packed {
                        -i64::from(ins.addend)
                    } else {
                        i64::from(ins.addend)
                    } as u32;
                    let count = if packed { entries.div_ceil(2) } else { entries };
                    if start > n || count > n - start {
                        return Err(AArch64Error::new(&ByteString::from_bytes(
                            b"AArch64 jump table entry is not a jump",
                        )?)?
                        .into());
                    }
                    let mut table_at_mut = pcs.slice_mut(&mut table_at);
                    let mut halves_mut = packed.then(|| pcs.slice_mut(&mut halves));
                    for idx in pcs.range(start, start + count) {
                        let entry = &code_d[idx];
                        if entry.op != Op::B || entry.fixup != Fixup::Block {
                            return Err(AArch64Error::new(&ByteString::from_bytes(
                                b"AArch64 jump table entry is not a jump",
                            )?)?
                            .into());
                        }
                        table_at_mut[idx] = start;
                        if let Some(ref mut h) = halves_mut {
                            h[idx] = 1;
                        }
                    }
                }
            }
            if assembly_text && !function.assembly.is_empty() {
                if !table_at.is_empty() {
                    return Err(AArch64Error::new(&ByteString::from_bytes(
                        b"AArch64 source assembly with a generated jump table is unsupported",
                    )?)?
                    .into());
                }
                vector::assign(&mut labels, lbls.len(), kNoLabel)?;
            }
            if placements.is_some() {
                vector::resize(&mut packet_offsets, function.assembly.len(), start)?;
            }
            let table_at_d = (!table_at.is_empty()).then(|| pcs.slice(&table_at));
            let halves_d = (!halves.is_empty()).then(|| pcs.slice(&halves));
            let mut labels_d = (!labels.is_empty()).then(|| lbls.slice_mut(&mut labels));
            for pc in pcs.iter() {
                let ins = &code_d[pc];
                let mut word = ins.op.0 | ins.rd | (ins.rn << 5) | (ins.rm << 16) | ins.field;
                let table_base = table_at_d.map_or(kNoLabel, |t| t[pc]);
                if table_base != kNoLabel {
                    let first = i64::from(lbls.get(ins.target).map_or(0, |t| fn_labels_d[t]))
                        - i64::from(table_base);
                    if halves_d.is_none_or(|h| h[pc] == 0) {
                        word = (4 * first) as u32;
                    } else {
                        let second = if ins.addend < 0 {
                            0
                        } else {
                            i64::from(lbls.get(ins.addend as u32).map_or(0, |t| fn_labels_d[t]))
                                - i64::from(table_base)
                        };
                        if first < i64::from(i16::MIN)
                            || first > i64::from(i16::MAX)
                            || second < i64::from(i16::MIN)
                            || second > i64::from(i16::MAX)
                        {
                            return Err(AArch64Error::new(&ByteString::from_bytes(
                                b"AArch64 jump table entry out of range",
                            )?)?
                            .into());
                        }
                        word = u32::from(first as u16) | (u32::from(second as u16) << 16);
                    }
                } else if ins.fixup == Fixup::Assembly {
                    if let Some(packet) = function.assembly.get(ins.target as usize) {
                        if let Some(module) = packet.module.as_deref() {
                            if ins.addend == 0
                                && let Some(slot) = packet_offsets.get_mut(ins.target as usize)
                            {
                                *slot = text.bytes.len() as u64;
                            }
                            let bytes = (ins.addend as u64).wrapping_mul(4) as usize;
                            if let Some(word_bytes) = module.main().bytes.get(bytes..bytes + 4) {
                                vector::insert_copy(&mut text.bytes, word_bytes)?;
                            }
                            continue;
                        }
                        let fragment = AssemblyFragment {
                            section,
                            offset: text.bytes.len() as u64,
                            text: ByteString::from_bytes(packet.listing.as_bytes())?,
                        };
                        vector::push(assembly_fragments, fragment)?;
                    }
                } else if ins.fixup == Fixup::Block && labels_d.is_some() {
                    if let Some(ref mut labels_mut) = labels_d
                        && let Some(t) = lbls.get(ins.target)
                    {
                        let target = &mut labels_mut[t];
                        if *target == kNoLabel {
                            let symbol = Symbol {
                                section,
                                value: start.wrapping_add(u64::from(fn_labels_d[t]) * 4),
                                ..Symbol::default()
                            };
                            vector::push(object_symbols, symbol)?;
                            *target = object_symbols.len().wrapping_sub(1) as u32;
                        }
                        let kind = match ins.op {
                            Op::B => Jump26,
                            Op::Adr => AdrPrelLo21,
                            Op::Tbz | Op::Tbnz => TestBranch14,
                            _ => CondBranch19,
                        };
                        vector::push(
                            &mut text.relocations,
                            Relocation {
                                offset: text.bytes.len() as u64,
                                r#type: kind,
                                symbol: *target,
                                addend: 0,
                            },
                        )?;
                    }
                } else if ins.fixup == Fixup::Block {
                    let target_pc = lbls.get(ins.target).map_or(0, |t| fn_labels_d[t]);
                    let displacement = i64::from(target_pc) - i64::from(pc.raw());
                    // Local ADR targets have two zero low byte-offset bits.
                    let bits = match ins.op {
                        Op::B => 26,
                        Op::Tbz | Op::Tbnz => 14,
                        _ => 19,
                    };
                    let limit = 1i64 << (bits - 1);
                    if displacement < -limit || displacement >= limit {
                        return Err(AArch64Error::new(&ByteString::from_bytes(
                            b"AArch64 branch displacement out of range",
                        )?)?
                        .into());
                    }
                    word |= (displacement as u32 & ((1 << bits) - 1))
                        << if ins.op == Op::B { 0 } else { 5 };
                } else if ins.fixup == Fixup::Resume {
                    vector::push(
                        &mut text.relocations,
                        Relocation {
                            offset: text.bytes.len() as u64,
                            r#type: Call26,
                            symbol: resume,
                            addend: 0,
                        },
                    )?;
                } else if ins.fixup != Fixup::None {
                    let Some(&sym) = symbols.get(ins.target as usize) else {
                        return Err(AArch64Error::new(&ByteString::from_bytes(
                            b"unresolved AArch64 relocation symbol",
                        )?)?
                        .into());
                    };
                    if sym == kNoId {
                        return Err(AArch64Error::new(&ByteString::from_bytes(
                            b"unresolved AArch64 relocation symbol",
                        )?)?
                        .into());
                    }
                    let kind = ins.fixup as u32;
                    vector::push(
                        &mut text.relocations,
                        Relocation {
                            offset: text.bytes.len() as u64,
                            r#type: kind,
                            symbol: sym,
                            addend: i64::from(ins.addend),
                        },
                    )?;
                }
                for shift in (0..32).step_by(8) {
                    vector::push(&mut text.bytes, (word >> shift) as u8)?;
                }
            }
            Ok(())
        },
    )?;
    text.size = text.bytes.len() as u64;
    if let Some(placements) = placements {
        for (asm, &offset) in function.assembly.iter().zip(&packet_offsets) {
            vector::push(
                placements,
                AssemblyPlacement {
                    module: asm.module.clone(),
                    section,
                    offset,
                },
            )?;
        }
    }
    Ok(())
}
