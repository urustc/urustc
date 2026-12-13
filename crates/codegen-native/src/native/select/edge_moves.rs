//! Translation of dev/src/native/select/edge_moves.cpp.
use super::mir_facts_h::{plain_gpr, simple_inst, wide_kind, written_reg};
use super::mir_h::*;
use crate::compat::{BadAlloc, vector};
const kEdgeMoves: u32 = 3;
const kOverwriteScan: u32 = 12;

// Private helpers are reached only through hoist_edge_moves' initialized MIR contract.
fn opcode(inst: &Inst) -> Op {
    inst.opcode()
}
fn transfer(inst: &Inst) -> bool {
    opcode(inst) == Op::Mov
        && inst.nops == 2
        && plain_gpr(&inst.ops[0])
        && (inst.ops[1].is_imm() || plain_gpr(&inst.ops[1]))
        && simple_inst(inst)
}
fn names(inst: &Inst, r: Reg) -> bool {
    for k in 0..inst.nops as usize {
        if inst.ops[k].uses_reg(r) {
            return true;
        }
    }
    let variable_shift = matches!(
        opcode(inst),
        Op::Shl | Op::Shr | Op::Sar | Op::Rol | Op::Ror
    ) && !inst.ops[1].is_imm();
    variable_shift && r == RCX
}
fn assigns(inst: &Inst, r: Reg) -> bool {
    if inst.nops != 2 || !plain_gpr(&inst.ops[0]) || inst.ops[0].reg != r || inst.ops[1].uses_reg(r)
    {
        return false;
    }
    matches!(
        opcode(inst),
        Op::Mov | Op::Load | Op::Lea | Op::Movzx | Op::Zext | Op::Sext
    )
}
fn overwrites(f: &Function, t: u32, r: Reg) -> bool {
    let block = &f.blocks[t as usize];
    let mut read = 0;
    for i in block.first..block.first.wrapping_add(block.count) {
        let inst = &f.insts[i as usize];
        if opcode(inst) == Op::Nop {
            continue;
        }
        read += 1;
        if read > kOverwriteScan || !simple_inst(inst) {
            return false;
        }
        if assigns(inst, r) {
            return true;
        }
        if names(inst, r) {
            return false;
        }
    }
    false
}
fn holds_already(test: &Inst, r#move: &Inst) -> bool {
    if !wide_kind(test.r#type) || !plain_gpr(&test.ops[0]) {
        return false;
    }
    let r = r#move.ops[0].reg;
    let value = &r#move.ops[1];
    if opcode(test) == Op::Test {
        return plain_gpr(&test.ops[1])
            && test.ops[1].reg == test.ops[0].reg
            && test.ops[0].reg == r
            && value.is_imm()
            && value.imm == 0;
    }
    if opcode(test) != Op::Cmp {
        return false;
    }
    if test.ops[1].is_imm() {
        return test.ops[0].reg == r && value.is_imm() && value.imm == test.ops[1].imm;
    }
    if !plain_gpr(&test.ops[1]) || !plain_gpr(value) {
        return false;
    }
    (test.ops[0].reg == r && test.ops[1].reg == value.reg)
        || (test.ops[1].reg == r && test.ops[0].reg == value.reg)
}
struct Edge {
    moves: [u32; kEdgeMoves as usize],
    hoisted: [bool; kEdgeMoves as usize],
    count: u32,
    jump: u32,
}
fn edge_block(f: &Function, e: u32, edge: &mut Edge) -> bool {
    let block = &f.blocks[e as usize];
    if block.count == 0 || block.landing {
        return false;
    }
    let last = block.first.wrapping_add(block.count).wrapping_sub(1);
    if opcode(&f.insts[last as usize]) != Op::Jmp
        || f.insts[last as usize].ops[0].kind != OperandKind::Label
    {
        return false;
    }
    edge.jump = last;
    for i in block.first..last {
        if opcode(&f.insts[i as usize]) == Op::Nop {
            continue;
        }
        if edge.count == kEdgeMoves || !transfer(&f.insts[i as usize]) {
            return false;
        }
        edge.moves[edge.count as usize] = i;
        edge.count += 1;
    }
    edge.count != 0
}

pub fn hoist_edge_moves(f: &mut Function) -> Result<u32, BadAlloc> {
    {
        let n = f.blocks.len() as u32;
        if n < 3 || !f.code_labels.is_empty() {
            return Ok(0);
        }
        let mut entries = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut entries, n as usize, 0u8));
        let enter = |entries: &mut Vec<u8>, b: u32, branch: bool| {
            if b < n {
                entries[b as usize] = if branch && entries[b as usize] == 0 {
                    1
                } else {
                    2
                };
            }
        };
        enter(&mut entries, 0, false);
        for landing in &f.eh.landings {
            enter(&mut entries, landing.pad, false);
            enter(&mut entries, landing.select, false);
        }
        for b in 0..n {
            let block = f.blocks[b as usize];
            if block.landing {
                enter(&mut entries, b, false);
            }
            let mut last = Op::Nop;
            for i in block.first..block.first.wrapping_add(block.count) {
                let inst = &f.insts[i as usize];
                if opcode(inst) == Op::Nop {
                    continue;
                }
                last = opcode(inst);
                if opcode(inst) == Op::JumpTable || opcode(inst) == Op::IndirectJump {
                    for k in inst.aux..inst.aux.wrapping_add(inst.aux2) {
                        enter(&mut entries, f.jump_targets[k as usize], false);
                    }
                }
                if opcode(inst) == Op::WideCmpBranch {
                    enter(&mut entries, inst.aux, false);
                }
                for k in 0..inst.nops as usize {
                    if inst.ops[k].kind == OperandKind::Label {
                        enter(
                            &mut entries,
                            inst.ops[k].symbol,
                            opcode(inst) == Op::Jcc || opcode(inst) == Op::Jmp,
                        );
                    }
                }
            }
            if !matches!(
                last,
                Op::Jmp
                    | Op::Ret
                    | Op::FRet
                    | Op::TailJump
                    | Op::JumpTable
                    | Op::IndirectJump
                    | Op::Trap
                    | Op::Resume
                    | Op::Throw
            ) {
                enter(&mut entries, b.wrapping_add(1), false);
            }
        }
        let mut moved = 0u32;
        let mut hoisted = Vec::new();
        for b in 0..n {
            let block = f.blocks[b as usize];
            if block.count < 3 {
                continue;
            }
            let end = block.first.wrapping_add(block.count);
            let jump = f.insts[(end - 1) as usize];
            let jcc = f.insts[(end - 2) as usize];
            let test = f.insts[(end - 3) as usize];
            if opcode(&jump) != Op::Jmp
                || opcode(&jcc) != Op::Jcc
                || jump.ops[0].kind != OperandKind::Label
                || jcc.ops[0].kind != OperandKind::Label
                || !simple_inst(&test)
            {
                continue;
            }
            for side in 0..2 {
                let e = if side == 0 {
                    jcc.ops[0].symbol
                } else {
                    jump.ops[0].symbol
                };
                let t = if side == 0 {
                    jump.ops[0].symbol
                } else {
                    jcc.ops[0].symbol
                };
                // C++ leaves only the active prefix initialized. The fixed Rust
                // arrays use harmless zeros; count still bounds every read.
                let mut edge = Edge {
                    moves: [0; kEdgeMoves as usize],
                    hoisted: [false; kEdgeMoves as usize],
                    count: 0,
                    jump: 0,
                };
                if e >= n
                    || t >= n
                    || e == t
                    || e == b
                    || entries[e as usize] != 1
                    || !edge_block(f, e, &mut edge)
                {
                    continue;
                }
                let equal = if side == 0 { CC_E } else { CC_NE };
                let on_equal = jcc.sub == equal.0;
                let mut written = 0u32;
                let mut all = true;
                let mut k = 0;
                while k < edge.count && all {
                    let r#move = &f.insts[edge.moves[k as usize] as usize];
                    let r = r#move.ops[0].reg;
                    let read = if plain_gpr(&r#move.ops[1]) {
                        1u32 << r#move.ops[1].reg
                    } else {
                        0
                    };
                    edge.hoisted[k as usize] = !(on_equal
                        && (written & ((1u32 << r) | read)) == 0
                        && holds_already(&test, r#move));
                    if edge.hoisted[k as usize] {
                        all = !names(&test, r)
                            && (read == 0 || written_reg(&test) != r#move.ops[1].reg)
                            && overwrites(f, t, r);
                    }
                    written |= 1u32 << r;
                    k += 1;
                }
                if !all {
                    continue;
                }
                hoisted.clear();
                for k in 0..edge.count as usize {
                    if edge.hoisted[k] {
                        crate::compat::cpp_try!(vector::push(
                            &mut hoisted,
                            f.insts[edge.moves[k] as usize]
                        ));
                    }
                }
                if !hoisted.is_empty() {
                    let first = f.insts.len() as u32;
                    let capacity = f.insts.len() + block.count as usize + hoisted.len();
                    crate::compat::cpp_try!(vector::reserve(&mut f.insts, capacity));
                    for i in block.first..end - 3 {
                        let inst = f.insts[i as usize];
                        crate::compat::cpp_try!(vector::push(&mut f.insts, inst));
                    }
                    for inst in &hoisted {
                        crate::compat::cpp_try!(vector::push(&mut f.insts, *inst));
                    }
                    crate::compat::cpp_try!(vector::push(&mut f.insts, test));
                    crate::compat::cpp_try!(vector::push(&mut f.insts, jcc));
                    crate::compat::cpp_try!(vector::push(&mut f.insts, jump));
                    f.blocks[b as usize].first = first;
                    f.blocks[b as usize].count = (f.insts.len() as u32).wrapping_sub(first);
                }
                f.blocks[e as usize].first = edge.jump;
                f.blocks[e as usize].count = 1;
                moved = moved.wrapping_add(1);
                break;
            }
        }
        Ok(moved)
    }
}
