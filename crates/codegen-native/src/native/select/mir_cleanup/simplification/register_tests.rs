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
