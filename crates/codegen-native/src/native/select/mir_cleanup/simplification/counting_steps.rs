//! The step of a counter in front of the test that looks at it.
use super::*;

/// How many instructions a step is moved over.
const kReach: usize = 8;

/// Whether the instruction neither names `r` nor reads the flags, and names
/// all it reads and writes.
fn passes(inst: &Inst, r: Reg) -> bool {
    let named = |op: &Operand| match op.kind {
        OperandKind::Reg => op.reg == r,
        OperandKind::Mem => op.reg == r || op.index == r,
        _ => false,
    };
    let known = match opcode(inst) {
        Op::Shl | Op::Shr | Op::Sar => inst.ops[1].kind == OperandKind::Imm,
        Op::Setcc | Op::Cmov | Op::Rol | Op::Ror => false,
        _ => simple_inst(inst),
    };
    known && !inst.ops[..inst.nops as usize].iter().any(named)
}

/// Puts the step of a counter right in front of the test for zero at the end
/// of its block. Where a loop has several counters, the steps of the others
/// stand between the two and set the flags; moved, the step sets the flags
/// that the test would.
pub fn move_steps_to_tests(function: &mut Function) -> u32 {
    let mut moved = 0;
    for block in &function.blocks {
        let first = block.first as usize;
        let insts = &mut function.insts[first..first + block.count as usize];
        let jump = |inst: &Inst| matches!(opcode(inst), Op::Jcc | Op::Jmp | Op::Nop);
        let Some(at) = insts.iter().rposition(|inst| !jump(inst)) else {
            continue;
        };
        let Some(r) = tested_register(&insts[at]) else {
            continue;
        };
        let equality =
            |inst: &Inst| opcode(inst) != Op::Jcc || matches!(Cond(inst.sub), CC_E | CC_NE);
        if !insts[at + 1..].iter().all(equality) {
            continue;
        }
        let before = insts[..at].iter().rev().take(kReach);
        let over = before.take_while(|inst| passes(inst, r)).count();
        if over == 0 || over == at {
            continue;
        }
        let from = at - over - 1;
        let step = &insts[from];
        if matches!(opcode(step), Op::Add | Op::Sub)
            && plain_gpr(&step.ops[0])
            && step.ops[0].reg == r
            && step.ops[1].kind == OperandKind::Imm
        {
            insts[from..at].rotate_left(1);
            moved += 1;
        }
    }
    moved
}

#[test]
fn a_step_moves_to_its_test_over_what_does_not_use_it() {
    let make = |op: Op, sub: u8, ops: &[Operand]| {
        let mut inst = Inst {
            op,
            sub,
            r#type: TypeKind::I64,
            nops: ops.len() as u8,
            ..Inst::default()
        };
        inst.ops[..ops.len()].copy_from_slice(ops);
        inst
    };
    let (reg, imm) = (Operand::make_reg, |n| Operand::make_imm(n, 0));
    // The step of the rest, what stands behind it, and the test of the rest.
    let steps = |between: Inst, cond: Cond| {
        let mut f = Function::default();
        f.word_bytes = 8;
        f.insts.push(make(Op::Sub, 0, &[reg(RCX), imm(1)]));
        f.insts.push(between);
        f.insts.push(make(Op::Test, 0, &[reg(RCX), reg(RCX)]));
        f.insts
            .push(make(Op::Jcc, cond.0, &[Operand::make_label(0)]));
        f.blocks.push(Block {
            name: kNoId,
            edge_from: kNoId,
            edge_to: kNoId,
            first: 0,
            count: 4,
            landing: false,
            fallen_into: false,
            r#loop: true,
            counted: false,
        });
        let moved = move_steps_to_tests(&mut f);
        (moved, drop_redundant_tests(&mut f, true))
    };
    let other = make(Op::Add, 0, &[reg(RAX), imm(1)]);
    assert_eq!(steps(other, CC_NE), (1, 1));
    // The rest is read behind its step.
    let read = make(Op::Add, 0, &[reg(RAX), reg(RCX)]);
    assert_eq!(steps(read, CC_NE), (0, 0));
    let address = Operand::make_mem(RDX, 0, RCX, 8);
    assert_eq!(steps(make(Op::Add, 0, &[reg(RAX), address]), CC_NE), (0, 0));
    // The step's own flags are read before the test.
    assert_eq!(steps(make(Op::Setcc, CC_B.0, &[reg(RAX)]), CC_NE), (0, 0));
    // An order of the rest is not the order of the step.
    assert_eq!(steps(other, CC_G), (0, 0));
}
