use super::frame_extraction_h::*;
use super::frame_layout_cpp::tracked_frame_objects;
use super::frame_layout_h::{FrameObject, FrameObjectIndex};
use super::lowir_instruction_h::kNoId;
use super::lowir_program_h::Program;
use super::lowir_types_h::TypeKind;
use super::mir_h::*;
use super::type_kinds_h::register_bytes;
use crate::compat::indexed::{IndexSpace, OwnedCsr};
use crate::compat::{BadAlloc, vector};

// Private to this module: every entry point requires producer-initialized MIR.
// New instructions are value initialized and assigned an opcode before use.
fn opcode(inst: &Inst) -> Op {
    inst.opcode()
}

const kRotateCap: u32 = 12;
// LowIR normally rotates loops at -O3. Keep ordinary copies to one
// instruction and two jumps. A short table lookup can still close
// an inner loop when jump threading has left it shared with the outer loop.
const kRotateCapO3: u32 = 3;
const kScanCap: u32 = 5;

// A lookup can load the table entry separately or test it in memory.
// Duplicating an ordinary load and compare can add a taken branch to
// each iteration of a loop carrying a value between two update paths.
fn table_lookup(code: &[Inst]) -> bool {
    let [load, lookup, ..] = code else {
        return false;
    };
    let key = load.ops[0];
    opcode(load) == Op::Load
        && plain_gpr(&key)
        && matches!(opcode(lookup), Op::Load | Op::Cmp | Op::Test)
        && lookup.ops[..lookup.nops as usize]
            .iter()
            .any(|op| op.is_mem() && op.uses_reg(key.reg))
}

fn closes_inner_loop(f: &Function, edge: u32, test: &Block) -> bool {
    let end = (test.first + test.count) as usize;
    f.insts[end - 2..end].iter().any(|branch| {
        let target = branch.ops[0];
        if target.kind != OperandKind::Label {
            return false;
        }
        let body = &f.blocks[target.symbol as usize];
        let end = (body.first + body.count) as usize;
        let code = &f.insts[body.first as usize..end];
        let [.., cond, jump] = code else {
            return false;
        };
        opcode(cond) == Op::Jcc
            && opcode(jump) == Op::Jmp
            && [cond, jump]
                .into_iter()
                .any(|inst| inst.ops[0].kind == OperandKind::Label && inst.ops[0].symbol == edge)
    })
}

fn rotatable(f: &Function, b: u32, edge: u32) -> bool {
    let block = &f.blocks[b as usize];
    let cap = if f.o3_layout { kScanCap } else { kRotateCap };
    if b == 0 || block.landing || block.count < 2 || block.count > cap {
        return false;
    }
    let count = block.count as usize;
    let insts = &f.insts[block.first as usize..block.first as usize + count];
    if opcode(&insts[count - 1]) != Op::Jmp || opcode(&insts[count - 2]) != Op::Jcc {
        return false;
    }
    // Copy onto a jump-only back edge only if the next iteration can
    // branch straight back. Keep the original bound for forward tests.
    if f.o3_layout
        && block.count > kRotateCapO3
        && !(f.word_bytes == 8
            && b < edge
            && f.blocks[edge as usize].count == 1
            && table_lookup(&insts[..count - 2])
            && closes_inner_loop(f, edge, block)
            && loaded_condition(f, block))
    {
        return false;
    }
    for inst in &insts[..count - 2] {
        match opcode(inst) {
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
            | Op::Setcc
            | Op::Movzx
            | Op::Sext
            | Op::Zext
            | Op::Nop => {}
            _ => return false,
        }
    }
    true
}
fn flags_dead_after(insts: &[Inst], i: u32, end: u32) -> bool {
    super::mir_facts_h::flags_dead_after(insts, i, end)
}
fn flags_dead_after_o2(insts: &[Inst], i: u32, end: u32, allow_fmov: bool) -> bool {
    super::mir_facts_h::flags_dead_after_o2(insts, i, end, allow_fmov)
}
fn plain_gpr(op: &Operand) -> bool {
    super::mir_facts_h::plain_gpr(op)
}
fn loaded_condition(f: &Function, block: &Block) -> bool {
    let mut loaded = 0u32;
    let mut loaded_flags = false;
    let insts = &f.insts[block.first as usize..(block.first + block.count) as usize];
    for inst in insts {
        let op = opcode(inst);
        if op == Op::Nop {
            continue;
        }
        if op == Op::Jcc {
            return loaded_flags;
        }
        let assignment = matches!(
            op,
            Op::Mov | Op::Load | Op::Lea | Op::Movzx | Op::Sext | Op::Zext
        );
        let mut depends = op == Op::Load || (op == Op::Setcc && loaded_flags);
        let start = if assignment || op == Op::Setcc { 1 } else { 0 };
        for operand in &inst.ops[start..inst.nops as usize] {
            if plain_gpr(operand) {
                depends = depends || loaded & (1u32 << operand.reg) != 0;
            } else if operand.kind == OperandKind::Mem {
                depends = depends
                    || op != Op::Lea
                    || loaded
                        & ((if operand.reg < 16 {
                            1u32 << operand.reg
                        } else {
                            0
                        }) | (if operand.index < 16 {
                            1u32 << operand.index
                        } else {
                            0
                        }))
                        != 0;
            }
        }
        let compare = matches!(op, Op::Cmp | Op::Test | Op::Bt);
        if !compare && inst.nops != 0 && plain_gpr(&inst.ops[0]) {
            loaded &= !(1u32 << inst.ops[0].reg);
            if depends {
                loaded |= 1u32 << inst.ops[0].reg;
            }
        }
        if !assignment && op != Op::Nop && op != Op::Setcc {
            loaded_flags = depends;
        }
    }
    false
}
fn dispatch_tail(f: &Function, b: u32, indirect: bool) -> bool {
    let block = &f.blocks[b as usize];
    if b == 0 || block.landing || block.count == 0 || block.count > kRotateCap {
        return false;
    }
    let count = block.count as usize;
    let insts = &f.insts[block.first as usize..block.first as usize + count];
    let table = &insts[count - 1];
    if if indirect {
        opcode(table) != Op::IndirectJump
    } else {
        opcode(table) != Op::JumpTable || table.aux2 == 0 || table.aux2 > kRotateCap - block.count
    } {
        return false;
    }
    for inst in &insts[..count - 1] {
        match opcode(inst) {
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
            | Op::Setcc
            | Op::Sext
            | Op::Zext
            | Op::Movzx
            | Op::Nop => {}
            _ => return false,
        }
    }
    true
}

// An addressed function can thread over an empty block or an unlabeled
// block containing only a jump.
fn passed_over(f: &Function, b: u32) -> bool {
    let block = &f.blocks[b as usize];
    if block.count == 0 {
        return true;
    }
    if block.count != 1 || opcode(&f.insts[block.first as usize]) != Op::Jmp {
        return false;
    }
    for label in &f.code_labels {
        if label.block == b {
            return false;
        }
    }
    true
}

pub fn duplicate_short_tails(
    f: &mut Function,
    addressed: bool,
    forward_tests: bool,
) -> Result<super::mir_cleanup_h::TailCopies, BadAlloc> {
    let mut copies = super::mir_cleanup_h::TailCopies::default();
    let blocks = f.blocks.len() as u32;
    for b in 0..blocks {
        let block = f.blocks[b as usize];
        if block.count == 0 || block.landing {
            continue;
        }
        let last = f.insts[(block.first + block.count - 1) as usize];
        if opcode(&last) != Op::Jmp || last.ops[0].kind != OperandKind::Label {
            continue;
        }
        let target = last.ops[0].symbol;
        let mut next = b + 1;
        while addressed && next < blocks && passed_over(f, next) {
            next += 1;
        }
        let before =
            &f.insts[(block.first + block.count - if block.count >= 2 { 2 } else { 1 }) as usize];
        let falls_below = opcode(before) == Op::Jcc
            && before.ops[0].kind == OperandKind::Label
            && before.ops[0].symbol == next;
        let dispatch = target != b
            && (!addressed || (target != next && !falls_below && !passed_over(f, b)))
            && dispatch_tail(f, target, addressed);
        if !dispatch {
            if addressed || target == b {
                continue;
            }
            // A conditional update often rejoins a chain of field tests.
            // Layout can place the updates together if each ends with the
            // next test. Bound growth to a compare and two setup operations.
            if target > b
                && !(forward_tests
                    && target == next
                    && before.ops[0].kind == OperandKind::Mem
                    && matches!(
                        opcode(before),
                        Op::Add | Op::Sub | Op::And | Op::Or | Op::Xor | Op::Store
                    )
                    && f.blocks[target as usize].count <= 5)
            {
                continue;
            }
            if !rotatable(f, target, b)
                || (target > b && !loaded_condition(f, &f.blocks[target as usize]))
            {
                continue;
            }
        }
        let tail = f.blocks[target as usize];
        let hint = if dispatch {
            0
        } else {
            f.insts[(tail.first + tail.count - 2) as usize].aux
        };
        if hint != 0 && hint != 500 && hint < 1000 {
            continue;
        }
        if !dispatch && block.count == 1 {
            let jump = &f.insts[(tail.first + tail.count - 1) as usize];
            let branch = &f.insts[(tail.first + tail.count - 2) as usize];
            if (jump.ops[0].kind == OperandKind::Label && jump.ops[0].symbol == b)
                || (branch.ops[0].kind == OperandKind::Label && branch.ops[0].symbol == b)
            {
                continue;
            }
        }
        let first = f.insts.len() as u32;
        let required = f.insts.len() + block.count as usize - 1 + tail.count as usize;
        if required > f.insts.capacity() {
            let capacity = required.max(f.insts.capacity() * 2);
            crate::compat::cpp_try!(vector::reserve(&mut f.insts, capacity));
        }
        for i in block.first..block.first + block.count - 1 {
            let copy = f.insts[i as usize];
            crate::compat::cpp_try!(vector::push(&mut f.insts, copy));
        }
        let loaded_test = !dispatch && !tail.counted && loaded_condition(f, &tail);
        for i in tail.first..tail.first + tail.count {
            let mut copy = f.insts[i as usize];
            if loaded_test && opcode(&copy) == Op::Jcc {
                copy.aux2 = (f.insts.len() as u32).wrapping_add(1);
            }
            if opcode(&copy) == Op::JumpTable || opcode(&copy) == Op::IndirectJump {
                let first_target = f.jump_targets.len() as u32;
                for k in 0..copy.aux2 {
                    let target = f.jump_targets[(copy.aux + k) as usize];
                    crate::compat::cpp_try!(vector::push(&mut f.jump_targets, target));
                }
                copy.aux = first_target;
            }
            crate::compat::cpp_try!(vector::push(&mut f.insts, copy));
        }
        f.blocks[b as usize].first = first;
        f.blocks[b as usize].count = f.insts.len() as u32 - first;
        if dispatch {
            copies.dispatches = copies.dispatches.wrapping_add(1);
        } else {
            copies.rotations = copies.rotations.wrapping_add(1);
        }
    }
    Ok(copies)
}
fn fuse_copy_into_lea(insts: &mut [Inst], i: u32, end: u32, o2_plus: bool) -> bool {
    if i + 1 >= end {
        return false;
    }
    let idx = i as usize;
    let [copy, next] = &insts[idx..idx + 2] else {
        unreachable!();
    };
    if !plain_gpr(&copy.ops[0]) || !plain_gpr(&copy.ops[1]) || copy.ops[0].reg == copy.ops[1].reg {
        return false;
    }
    let a = copy.ops[1].reg;
    let b = copy.ops[0].reg;
    if next.nops < 2 || !(next.ops[0].kind == OperandKind::Reg && next.ops[0].reg == b) {
        return false;
    }
    let next_op = opcode(next);
    let shift = next_op == Op::Shl;
    let narrow = next.r#type == TypeKind::U32 || (!shift && next.r#type == TypeKind::I32);
    let wide = if shift {
        !narrow
    } else {
        next.r#type == TypeKind::Void
            || next.r#type == TypeKind::Ptr
            || next.r#type == TypeKind::I64
    };
    let mut mem;
    let src = next.ops[1];
    if next_op == Op::Lea {
        if src.kind != OperandKind::Mem
            || src.symbol != kNoId
            || !(src.reg == b || src.index == b)
            || src.reg >= 16
            || (src.index != kNoReg && src.index >= 16)
        {
            return false;
        }
        if src.index == b && a == RSP {
            return false;
        }
        mem = src;
        if mem.reg == b {
            mem.reg = a;
        }
        if mem.index == b {
            mem.index = a;
        }
    } else {
        if (!wide && !narrow) || !flags_dead_after_o2(insts, i + 1, end, o2_plus) {
            return false;
        }
        if next_op == Op::Add
            && src.kind == OperandKind::Imm
            && (narrow || (src.imm >= i32::MIN as i64 && src.imm <= i32::MAX as i64))
        {
            mem = Operand::make_mem(a, src.imm as u32 as i32, kNoReg, 1);
        } else if next_op == Op::Sub
            && src.kind == OperandKind::Imm
            && (narrow || (src.imm > i32::MIN as i64 && src.imm <= i32::MAX as i64))
        {
            mem = Operand::make_mem(a, 0u32.wrapping_sub(src.imm as u32) as i32, kNoReg, 1);
        } else if next_op == Op::Add
            && plain_gpr(&src)
            && src.reg != b
            && (a != RSP || src.reg != RSP)
        {
            mem = if src.reg == RSP {
                Operand::make_mem(RSP, 0, a, 1)
            } else {
                Operand::make_mem(a, 0, src.reg, 1)
            };
        } else if a == RSP {
            return false;
        } else if next_op == Op::Shl && src.kind == OperandKind::Imm && src.imm == 1 {
            mem = Operand::make_mem(a, 0, a, 1);
        } else if next_op == Op::Shl
            && src.kind == OperandKind::Imm
            && (src.imm == 2 || src.imm == 3)
        {
            mem = Operand::make_mem(kNoReg, 0, a, (1u32 << src.imm) as u8);
        } else if next_op == Op::Imul && src.kind == OperandKind::Imm && src.imm == 2 {
            mem = Operand::make_mem(a, 0, a, 1);
        } else if next_op == Op::Imul
            && src.kind == OperandKind::Imm
            && (src.imm == 4 || src.imm == 8)
        {
            mem = Operand::make_mem(kNoReg, 0, a, src.imm as u8);
        } else if next_op == Op::Imul && wide && src.kind == OperandKind::Imm && src.imm > 0 {
            let mut odd = src.imm;
            let mut shift = 0;
            while odd & 1 == 0 {
                odd >>= 1;
                shift += 1;
            }
            if odd != 3 && odd != 5 && odd != 9 {
                return false;
            }
            let [copy_mut, next_mut] = &mut insts[idx..idx + 2] else {
                unreachable!();
            };
            copy_mut.op = Op::Lea;
            copy_mut.r#type = TypeKind::Void;
            copy_mut.ops[1] = Operand::make_mem(a, 0, a, (odd - 1) as u8);
            if shift != 0 {
                next_mut.op = Op::Shl;
                next_mut.r#type = TypeKind::Void;
                next_mut.ops[1] = Operand::make_imm(shift, 0);
            } else {
                next_mut.op = Op::Nop;
                next_mut.nops = 0;
                next_mut.ops[0] = Operand::default();
                next_mut.ops[1] = Operand::default();
            }
            return true;
        } else {
            return false;
        }
    }
    let [copy_mut, next_mut] = &mut insts[idx..idx + 2] else {
        unreachable!();
    };
    next_mut.op = Op::Lea;
    next_mut.nops = 2;
    next_mut.r#type = if narrow {
        TypeKind::I32
    } else {
        TypeKind::Void
    };
    next_mut.ops[1] = mem;
    copy_mut.op = Op::Nop;
    copy_mut.nops = 0;
    copy_mut.ops[0] = Operand::default();
    copy_mut.ops[1] = Operand::default();
    true
}
pub fn fuse_copies_into_lea(function: &mut Function, o2_plus: bool) -> u32 {
    let insts = &mut function.insts;
    let mut fused = 0u32;
    for block in &function.blocks {
        if block.count < 2 {
            continue;
        }
        let end = block.first + block.count;
        let limit = end - 1;
        let mut i = block.first;
        while let Some(rel) = insts[i as usize..limit as usize]
            .iter()
            .position(|inst| opcode(inst) == Op::Mov)
        {
            i += rel as u32;
            if fuse_copy_into_lea(insts, i, end, o2_plus) {
                fused = fused.wrapping_add(1);
            }
            i += 1;
        }
    }
    fused
}
fn narrow_kind(typ: TypeKind) -> bool {
    super::mir_facts_h::narrow_kind(typ)
}
fn reads_or_writes(inst: &Inst, r: Reg) -> bool {
    if opcode(inst) == Op::Asm {
        return (inst.aux | inst.aux2) & (1u32 << r) != 0;
    }
    match opcode(inst) {
        Op::Mov
        | Op::Load
        | Op::Store
        | Op::Lea
        | Op::Add
        | Op::Sub
        | Op::And
        | Op::Or
        | Op::Xor
        | Op::Imul
        | Op::Neg
        | Op::Not
        | Op::Cmp
        | Op::Test
        | Op::Bt
        | Op::Movzx
        | Op::Sext
        | Op::Zext
        | Op::Nop => {}
        Op::Shl | Op::Shr | Op::Sar | Op::Rol | Op::Ror => {
            if inst.ops[1].kind != OperandKind::Imm && r == RCX {
                return true;
            }
        }
        _ => return true,
    }
    for k in 0..inst.nops as usize {
        if inst.ops[k].uses_reg(r) {
            return true;
        }
    }
    false
}
fn wide_kind(typ: TypeKind) -> bool {
    super::mir_facts_h::wide_kind(typ)
}
fn zeroes_upper(inst: &Inst, known: u32) -> bool {
    let src = &inst.ops[1];
    match opcode(inst) {
        Op::Load => {
            inst.r#type == TypeKind::U8
                || inst.r#type == TypeKind::U16
                || inst.r#type == TypeKind::U32
        }
        Op::Mov => {
            if src.kind == OperandKind::Imm {
                return src.imm >= 0 && src.imm <= 0xffffffff;
            }
            src.kind == OperandKind::Reg && src.reg < 16 && ((known >> src.reg) & 1) != 0
        }
        Op::Add | Op::Sub | Op::Or | Op::Xor | Op::Imul | Op::Neg | Op::Not => {
            narrow_kind(inst.r#type)
        }
        Op::And => {
            narrow_kind(inst.r#type)
                || (src.kind == OperandKind::Imm && src.imm >= 0 && src.imm <= 0xffffffff)
        }
        Op::Lea => inst.r#type == TypeKind::I32,
        Op::Shl | Op::Sar | Op::Rol | Op::Ror => inst.r#type == TypeKind::U32,
        Op::Shr => {
            inst.r#type == TypeKind::U32 || (src.kind == OperandKind::Imm && (src.imm & 63) >= 32)
        }
        Op::Movzx => true,
        Op::Zext => register_bytes(inst.r#type) <= 4,
        Op::Bsf | Op::Bsr | Op::Popcnt => true,
        Op::Bswap => register_bytes(inst.r#type) == 4,
        Op::Vector => {
            super::lowir_types_h::shape_of(super::lowir_types_h::VectorOp(inst.sub))
                == super::lowir_types_h::VectorShape::Mask
        }
        Op::Cmov => {
            inst.ops[0].kind == OperandKind::Reg
                && inst.ops[0].reg < 16
                && ((known >> inst.ops[0].reg) & 1) != 0
                && src.kind == OperandKind::Reg
                && src.reg < 16
                && ((known >> src.reg) & 1) != 0
        }
        _ => false,
    }
}
#[inline(always)]
fn simple_inst(inst: &Inst) -> bool {
    super::mir_facts_h::simple_inst(inst)
}
fn written_reg(inst: &Inst) -> Reg {
    super::mir_facts_h::written_reg(inst)
}
fn reads_destination(inst: &Inst) -> bool {
    match opcode(inst) {
        Op::Mov | Op::Load | Op::Lea => false,
        Op::Sext | Op::Zext => inst.nops == 1,
        _ => true,
    }
}
fn reads_reg(inst: &Inst, r: Reg) -> bool {
    if opcode(inst) == Op::Asm {
        return inst.aux & (1u32 << r) != 0;
    }
    for k in 0..inst.nops as usize {
        let op = &inst.ops[k];
        if op.kind == OperandKind::Mem && (op.reg == r || op.index == r) {
            return true;
        }
        if op.kind == OperandKind::Reg
            && op.reg == r
            && (k != 0 || written_reg(inst) != r || reads_destination(inst))
        {
            return true;
        }
    }
    false
}

const kHoldsNothing: i64 = i64::MIN;
const kHoldsAny: i64 = i64::MAX;
fn held(offset: i32, bytes: u32) -> i64 {
    ((offset as i64) << 4) | (bytes.min(8) as i64)
}
fn held_home(h: i64) -> i32 {
    (h >> 4) as i32
}
fn held_bytes(h: i64) -> u32 {
    (h & 15) as u32
}
struct HomeForwarding<'a> {
    f_: &'a mut Function,
    n_: u32,
    homes_: Vec<i32>,
    succ_: OwnedCsr,
    pred_: OwnedCsr,
    cut_: Vec<u8>,
    order_: Vec<u32>,
    extractions_: Vec<(u32, Inst)>,
    field_reads_: Vec<(u32, Inst)>,
    removed_: u32,
}
impl<'a> HomeForwarding<'a> {
    fn new(f: &'a mut Function) -> Self {
        let n = f.blocks.len() as u32;
        Self {
            f_: f,
            n_: n,
            homes_: Vec::new(),
            succ_: OwnedCsr::new(),
            pred_: OwnedCsr::new(),
            cut_: Vec::new(),
            order_: Vec::new(),
            extractions_: Vec::new(),
            field_reads_: Vec::new(),
            removed_: 0,
        }
    }
    fn edges(&mut self) -> Result<(), BadAlloc> {
        let n = self.n_ as usize;
        crate::compat::cpp_try!(self.succ_.assign_offsets_zero(n));
        self.succ_.clear_targets();
        crate::compat::cpp_try!(vector::assign(&mut self.cut_, n, 0));
        IndexSpace::with(n, |blks| -> Result<(), BadAlloc> {
            {
                let blocks = blks.slice(&self.f_.blocks);
                let all_insts: &[Inst] = &self.f_.insts;
                let jump_targets: &[u32] = &self.f_.jump_targets;
                let mut cut = blks.slice_mut(&mut self.cut_);
                let mut seq = self.succ_.begin_sequential(blks, blks);
                let mut row_buf = Vec::new();
                for b in blks.iter() {
                    seq.begin_row(b);
                    let block = &blocks[b];
                    cut[b] = (cut[b] != 0 || b.raw() == 0 || block.landing) as u8;
                    let mut small = [b; 8];
                    let mut small_len = 0usize;
                    row_buf.clear();
                    let run = block.first..block.first + block.count;
                    let insts = if run.is_empty() {
                        &[]
                    } else {
                        &all_insts[run.start as usize..run.end as usize]
                    };
                    let add_target = |sym: u32,
                                      small: &mut [_; 8],
                                      small_len: &mut usize,
                                      row_buf: &mut Vec<_>|
                     -> Result<(), BadAlloc> {
                        let Some(target) = blks.get(sym) else {
                            return Ok(());
                        };
                        if row_buf.is_empty() && *small_len < small.len() {
                            small[*small_len] = target;
                            *small_len += 1;
                        } else {
                            if row_buf.is_empty() {
                                crate::compat::cpp_try!(vector::insert_copy(
                                    row_buf,
                                    &small[..*small_len],
                                ));
                            }
                            crate::compat::cpp_try!(vector::push(row_buf, target));
                        }
                        Ok(())
                    };
                    for inst in insts {
                        let op = opcode(inst);
                        if op == Op::JumpTable || op == Op::IndirectJump {
                            for &sym in
                                &jump_targets[inst.aux as usize..(inst.aux + inst.aux2) as usize]
                            {
                                crate::compat::cpp_try!(add_target(
                                    sym,
                                    &mut small,
                                    &mut small_len,
                                    &mut row_buf,
                                ));
                            }
                        } else if op == Op::WideCmpBranch {
                            crate::compat::cpp_try!(add_target(
                                inst.ops[2].symbol,
                                &mut small,
                                &mut small_len,
                                &mut row_buf,
                            ));
                            crate::compat::cpp_try!(add_target(
                                inst.aux,
                                &mut small,
                                &mut small_len,
                                &mut row_buf,
                            ));
                        } else if (op == Op::Jcc || op == Op::Jmp)
                            && inst.ops[0].kind == OperandKind::Label
                        {
                            crate::compat::cpp_try!(add_target(
                                inst.ops[0].symbol,
                                &mut small,
                                &mut small_len,
                                &mut row_buf,
                            ));
                        } else if op == Op::EhPush {
                            for operand in &inst.ops[..inst.nops as usize] {
                                if operand.kind == OperandKind::Label
                                    && let Some(target) = blks.get(operand.symbol)
                                {
                                    crate::compat::cpp_try!(add_target(
                                        target.raw(),
                                        &mut small,
                                        &mut small_len,
                                        &mut row_buf,
                                    ));
                                    cut[target] = 1;
                                }
                            }
                        }
                    }
                    if row_buf.is_empty() {
                        match small_len {
                            0 => {}
                            1 => {
                                crate::compat::cpp_try!(seq.push(small[0]));
                            }
                            2 => {
                                let (a, c) = (small[0], small[1]);
                                if a == c {
                                    crate::compat::cpp_try!(seq.push(a));
                                } else if a < c {
                                    crate::compat::cpp_try!(seq.push(a));
                                    crate::compat::cpp_try!(seq.push(c));
                                } else {
                                    crate::compat::cpp_try!(seq.push(c));
                                    crate::compat::cpp_try!(seq.push(a));
                                }
                            }
                            _ => {
                                let slice = &mut small[..small_len];
                                crate::compat::sort::sort(slice, |a, c| a < c);
                                let mut prev = slice[0];
                                crate::compat::cpp_try!(seq.push(prev));
                                for &t in &slice[1..] {
                                    if t != prev {
                                        prev = t;
                                        crate::compat::cpp_try!(seq.push(t));
                                    }
                                }
                            }
                        }
                    } else {
                        crate::compat::sort::sort(&mut row_buf, |a, c| a < c);
                        let mut prev = row_buf[0];
                        crate::compat::cpp_try!(seq.push(prev));
                        for &t in &row_buf[1..] {
                            if t != prev {
                                prev = t;
                                crate::compat::cpp_try!(seq.push(t));
                            }
                        }
                    }
                }
                seq.finish();
            }
            let mut fill = Vec::new();
            crate::compat::cpp_try!(self.pred_.build_transpose(&self.succ_, &mut fill));
            let succ = self.succ_.bind(blks, blks);
            let mut next_buf = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut next_buf, n, 0u32));
            let mut stack_buf = Vec::new();
            let mut seen_buf = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut seen_buf, n, 0u8));
            let mut next = blks.slice_mut(&mut next_buf);
            let mut seen = blks.slice_mut(&mut seen_buf);
            let mut stack = blks.bounded_vec(&mut stack_buf);
            let entry = blks.expect(0);
            crate::compat::cpp_try!(stack.push(entry));
            seen[entry] = 1;
            while let Some(&b) = stack.as_slice().last() {
                let row = succ.row(b);
                let cursor = &mut next[b];
                let idx = *cursor as usize;
                if idx < row.len() {
                    let t = row[idx];
                    *cursor += 1;
                    let mark = &mut seen[t];
                    if *mark == 0 {
                        *mark = 1;
                        crate::compat::cpp_try!(stack.push(t));
                    }
                    continue;
                }
                crate::compat::cpp_try!(vector::push(&mut self.order_, b.raw()));
                stack.pop();
            }
            self.order_.reverse();
            if self.f_.eh.landings.is_empty() {
                return Ok(());
            }
            let mut cut = blks.slice_mut(&mut self.cut_);
            for b in blks.iter() {
                if seen[b] == 0 {
                    for &t in succ.row(b) {
                        cut[t] |= seen[t];
                    }
                }
            }
            Ok(())
        })
    }
    fn forward_scratch(&mut self, i: u32, end: u32, holder: Reg) -> u32 {
        let insts = &mut self.f_.insts[i as usize..end as usize];
        let scratch = insts[0].ops[0].reg;
        let mut dirty = false;
        let mut last = 0usize;
        for (off, next) in insts[1..].iter().enumerate() {
            if opcode(next) == Op::Jcc {
                continue;
            }
            if !simple_inst(next) {
                let op = opcode(next);
                let ok_non_simple = next.flags & MF_VOLATILE.0 == 0
                    && matches!(op, Op::FMov | Op::Bsf | Op::Bsr | Op::Popcnt | Op::Bswap);
                if !ok_non_simple {
                    if op != Op::Jmp {
                        return 0;
                    }
                    break;
                }
            }
            let w = written_reg(next);
            if reads_reg(next, scratch) {
                if dirty || (w == scratch && reads_destination(next)) {
                    return 0;
                }
                last = off + 1;
            }
            if w == scratch {
                break;
            }
            if w == holder {
                dirty = true;
            }
        }
        for next in &mut insts[1..=last] {
            let writes = written_reg(next) == scratch;
            for (n, op) in next.ops[..next.nops as usize].iter_mut().enumerate() {
                if op.kind == OperandKind::Mem {
                    if op.reg == scratch {
                        op.reg = holder;
                    }
                    if op.index == scratch {
                        op.index = holder;
                    }
                } else if op.kind == OperandKind::Reg && op.reg == scratch && !(n == 0 && writes) {
                    op.reg = holder;
                }
            }
        }
        let copy = &mut insts[0];
        copy.op = Op::Nop;
        copy.nops = 0;
        copy.ops[0] = Operand::default();
        copy.ops[1] = Operand::default();
        1
    }
}
impl Drop for HomeForwarding<'_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.field_reads_));
        drop(std::mem::take(&mut self.extractions_));
        drop(std::mem::take(&mut self.order_));
        drop(std::mem::take(&mut self.cut_));
        drop(std::mem::take(&mut self.pred_));
        drop(std::mem::take(&mut self.succ_));
        drop(std::mem::take(&mut self.homes_));
    }
}

/// The register that the instruction compares with zero.
fn tested_register(test: &Inst) -> Option<Reg> {
    let zero = match opcode(test) {
        Op::Test => plain_gpr(&test.ops[1]) && test.ops[1].reg == test.ops[0].reg,
        Op::Cmp => test.ops[1].kind == OperandKind::Imm && test.ops[1].imm == 0,
        _ => false,
    };
    (zero && plain_gpr(&test.ops[0])).then_some(test.ops[0].reg)
}
pub fn drop_redundant_tests(function: &mut Function, signed_zero: bool) -> u32 {
    let insts = &mut function.insts;
    let alu_width = |inst: &Inst| {
        if inst.r#type == TypeKind::Void || inst.r#type == TypeKind::Ptr {
            8
        } else {
            register_bytes(inst.r#type)
        }
    };
    let mut removed = 0u32;
    for block in &function.blocks {
        let end = block.first + block.count;
        let mut upper_zero = 0u32;
        let mut known_at = block.first;
        for i in block.first + 1..end {
            let test = insts[i as usize];
            let Some(r) = tested_register(&test) else {
                continue;
            };
            let mut at = i - 1;
            while at > block.first
                && simple_inst(&insts[at as usize])
                && (opcode(&insts[at as usize]) == Op::Nop
                    || opcode(&insts[at as usize]) == Op::Store
                    || opcode(&insts[at as usize]) == Op::Lea
                    || opcode(&insts[at as usize]) == Op::Load
                    || (opcode(&insts[at as usize]) == Op::Mov
                        && !(insts[at as usize].ops[1].kind == OperandKind::Imm
                            && insts[at as usize].ops[1].imm == 0)))
                && written_reg(&insts[at as usize]) != r
            {
                at -= 1;
            }
            let prior = insts[at as usize];
            if prior.nops < 2 || !plain_gpr(&prior.ops[0]) || prior.ops[0].reg != r {
                continue;
            }
            let mut width = 0;
            let mut full = false;
            let mut zero_only = false;
            match opcode(&prior) {
                Op::And | Op::Or | Op::Xor => {
                    width = alu_width(&prior);
                    full = true;
                    if opcode(&prior) == Op::And
                        && width == 8
                        && prior.ops[1].kind == OperandKind::Imm
                        && prior.ops[1].imm >= 0
                        && prior.ops[1].imm <= 0xffffffff
                    {
                        width = 4;
                    }
                }
                Op::Add | Op::Sub => width = alu_width(&prior),
                Op::Shl | Op::Shr | Op::Sar => {
                    width = if prior.r#type == TypeKind::U32 { 4 } else { 8 };
                    if prior.ops[1].kind != OperandKind::Imm
                        || prior.ops[1].imm & (width as i64 * 8 - 1) == 0
                    {
                        width = 0;
                    }
                }
                _ => {}
            }
            let tested = register_bytes(test.r#type);
            let smaller = width.min(tested);
            if opcode(&prior) == Op::And
                && width != 0
                && width != tested
                && prior.ops[1].kind == OperandKind::Imm
                && prior.ops[1].imm >= 0
                && (prior.ops[1].imm as u64) < (1u64 << (smaller * 8 - 1))
            {
                width = tested;
            }
            if width == 8 && register_bytes(test.r#type) == 4 && opcode(&prior) == Op::And {
                while known_at < at {
                    let inst = &insts[known_at as usize];
                    if !simple_inst(inst) {
                        upper_zero = 0;
                        known_at += 1;
                        continue;
                    }
                    let w = written_reg(inst);
                    if w < 16 {
                        upper_zero = if zeroes_upper(inst, upper_zero) {
                            upper_zero | (1u32 << w)
                        } else {
                            upper_zero & !(1u32 << w)
                        };
                    }
                    known_at += 1;
                }
                let other = &prior.ops[1];
                if upper_zero >> r & 1 != 0
                    || (plain_gpr(other) && upper_zero >> other.reg & 1 != 0)
                {
                    width = 4;
                    zero_only = true;
                }
            }
            if width == 0 || width != register_bytes(test.r#type) {
                continue;
            }
            let mut ok = true;
            let mut k = i + 1;
            while k < end && ok {
                let reader = &insts[k as usize];
                if opcode(reader) == Op::Jcc
                    || opcode(reader) == Op::Setcc
                    || opcode(reader) == Op::Cmov
                {
                    let cond = Cond(reader.sub);
                    ok = if zero_only {
                        cond == CC_E || cond == CC_NE
                    } else {
                        full || cond == CC_E
                            || cond == CC_NE
                            || cond == CC_S
                            || cond == CC_NS
                            || (signed_zero && (cond == CC_L || cond == CC_GE))
                    };
                    k += 1;
                    continue;
                }
                if opcode(reader) == Op::Mov
                    || opcode(reader) == Op::Load
                    || opcode(reader) == Op::Store
                    || opcode(reader) == Op::Lea
                    || opcode(reader) == Op::Movzx
                    || opcode(reader) == Op::Sext
                    || opcode(reader) == Op::Zext
                    || opcode(reader) == Op::Nop
                {
                    k += 1;
                    continue;
                }
                if flags_dead_after(insts, k - 1, k + 1) {
                    break;
                }
                ok = false;
                k += 1;
            }
            if !ok {
                continue;
            }
            if !full && !zero_only {
                for k in i + 1..end {
                    let reader = &mut insts[k as usize];
                    if matches!(opcode(reader), Op::Jcc | Op::Setcc | Op::Cmov) {
                        if reader.sub == CC_L.0 {
                            reader.sub = CC_S.0;
                        } else if reader.sub == CC_GE.0 {
                            reader.sub = CC_NS.0;
                        }
                        continue;
                    }
                    if matches!(
                        opcode(reader),
                        Op::Mov
                            | Op::Load
                            | Op::Store
                            | Op::Lea
                            | Op::Movzx
                            | Op::Sext
                            | Op::Zext
                            | Op::Nop
                    ) {
                        continue;
                    }
                    break;
                }
            }
            let test = &mut insts[i as usize];
            test.op = Op::Nop;
            test.nops = 0;
            test.ops[0] = Operand::default();
            test.ops[1] = Operand::default();
            removed = removed.wrapping_add(1);
        }
    }
    removed
}
pub fn fold_call_targets(function: &mut Function) -> u32 {
    let insts = &mut function.insts;
    let mut removed = 0u32;
    for block in &function.blocks {
        for i in block.first..block.first + block.count {
            let call = insts[i as usize];
            if opcode(&call) != Op::Call || !plain_gpr(&call.ops[0]) {
                continue;
            }
            let target = call.ops[0].reg;
            if kCallerSavedGprs & (1u32 << target) == 0 || call.aux & (1u32 << target) != 0 {
                continue;
            }
            let mut written = 0u32;
            let mut j = i;
            let mut reach = 0;
            while j > block.first && reach < 6 {
                j -= 1;
                let prior = insts[j as usize];
                reach += 1;
                if opcode(&prior) == Op::Nop {
                    continue;
                }
                if opcode(&prior) == Op::Load
                    && wide_kind(prior.r#type)
                    && plain_gpr(&prior.ops[0])
                    && prior.ops[0].reg == target
                {
                    let from = prior.ops[1];
                    let mut clear =
                        from.kind == OperandKind::Mem && from.reg < 16 && from.reg != RSP;
                    for r in 0..16 {
                        clear = clear && !(written & (1u32 << r) != 0 && from.uses_reg(r));
                    }
                    if clear {
                        insts[i as usize].ops[0] = from;
                        let prior = &mut insts[j as usize];
                        prior.op = Op::Nop;
                        prior.nops = 0;
                        prior.ops[0] = Operand::default();
                        prior.ops[1] = Operand::default();
                        removed = removed.wrapping_add(1);
                    }
                    break;
                }
                let mov = (opcode(&prior) == Op::Mov || opcode(&prior) == Op::Lea)
                    && prior.nops == 2
                    && plain_gpr(&prior.ops[0])
                    && (opcode(&prior) == Op::Lea || prior.ops[1].kind != OperandKind::Mem);
                if !mov || reads_or_writes(&prior, target) {
                    break;
                }
                written |= 1u32 << prior.ops[0].reg;
            }
        }
    }
    removed
}
pub fn drop_redundant_copies(function: &mut Function) -> Result<u32, BadAlloc> {
    let insts = &mut function.insts;
    let mut removed = 0u32;
    let mut same: Vec<(Reg, Reg)> = Vec::new();
    for block in &function.blocks {
        same.clear();
        let run = block.first..block.first + block.count;
        if run.is_empty() {
            continue;
        }
        for inst in &mut insts[run.start as usize..run.end as usize] {
            if opcode(inst) == Op::Nop {
                continue;
            }
            if opcode(inst) == Op::Mov
                && inst.nops == 2
                && plain_gpr(&inst.ops[0])
                && plain_gpr(&inst.ops[1])
                && wide_kind(inst.r#type)
            {
                let d = inst.ops[0].reg;
                let s = inst.ops[1].reg;
                let mut known = d == s;
                for p in &same {
                    known = known || (p.0 == d && p.1 == s) || (p.0 == s && p.1 == d);
                }
                if known {
                    inst.op = Op::Nop;
                    inst.nops = 0;
                    inst.ops[0] = Operand::default();
                    inst.ops[1] = Operand::default();
                    removed = removed.wrapping_add(1);
                    continue;
                }
                let mut kept = 0;
                for k in 0..same.len() {
                    let p = same[k];
                    if p.0 != d && p.1 != d {
                        same[kept] = p;
                        kept += 1;
                    }
                }
                same.truncate(kept);
                crate::compat::cpp_try!(vector::push(&mut same, (d, s)));
                continue;
            }
            let mut kept = 0;
            for k in 0..same.len() {
                let p = same[k];
                if !reads_or_writes(inst, p.0) && !reads_or_writes(inst, p.1) {
                    same[kept] = p;
                    kept += 1;
                }
            }
            same.truncate(kept);
        }
    }
    Ok(removed)
}
pub fn drop_redundant_constants(function: &mut Function) -> u32 {
    let insts = &mut function.insts;
    let mut removed = 0u32;
    #[derive(Clone, Copy)]
    struct Held {
        known: bool,
        r#type: TypeKind,
        imm: i64,
    }
    let mut held = [Held {
        known: false,
        r#type: TypeKind::Void,
        imm: 0,
    }; 16];
    for block in &function.blocks {
        for h in &mut held {
            h.known = false;
        }
        let run = block.first..block.first + block.count;
        if run.is_empty() {
            continue;
        }
        let end = run.end;
        for i in run {
            let inst = insts[i as usize];
            let op = opcode(&inst);
            if op == Op::Nop || op == Op::Jcc {
                continue;
            }
            if op == Op::Mov
                && inst.nops == 2
                && plain_gpr(&inst.ops[0])
                && inst.ops[1].kind == OperandKind::Imm
            {
                let h = &mut held[inst.ops[0].reg as usize];
                if h.known && h.r#type == inst.r#type && h.imm == inst.ops[1].imm {
                    let slot = &mut insts[i as usize];
                    slot.op = Op::Nop;
                    slot.nops = 0;
                    slot.ops[0] = Operand::default();
                    slot.ops[1] = Operand::default();
                    removed = removed.wrapping_add(1);
                    continue;
                }
                h.known = true;
                h.r#type = inst.r#type;
                h.imm = inst.ops[1].imm;
                continue;
            }
            if matches!(op, Op::Mov | Op::Zext | Op::Sext)
                && inst.nops == 2
                && plain_gpr(&inst.ops[0])
                && plain_gpr(&inst.ops[1])
                && held[inst.ops[1].reg as usize].known
                && held[inst.ops[1].reg as usize].imm == 0
                && flags_dead_after(insts, i, end)
            {
                let dst = inst.ops[0].reg;
                let src = inst.ops[1].reg;
                let slot = &mut insts[i as usize];
                slot.op = Op::Mov;
                slot.r#type = TypeKind::Void;
                slot.ops[1] = Operand::make_imm(0, 0);
                held[dst as usize] = Held {
                    known: true,
                    r#type: TypeKind::Void,
                    imm: 0,
                };
                if dst != src && src != RAX && src != RDX && src != RSP && src != RBP {
                    let mut dead = false;
                    let mut k = i + 1;
                    while k < end && k - i <= 8 {
                        let nxt = &insts[k as usize];
                        if opcode(nxt) == Op::Nop {
                            k += 1;
                            continue;
                        }
                        if opcode(nxt) == Op::Ret
                            && (nxt.nops == 0 || (plain_gpr(&nxt.ops[0]) && nxt.ops[0].reg != src))
                        {
                            dead = true;
                            break;
                        }
                        if !simple_inst(nxt) || reads_reg(nxt, src) {
                            break;
                        }
                        if written_reg(nxt) == src {
                            dead = true;
                            break;
                        }
                        k += 1;
                    }
                    if dead && i > block.first {
                        let mut p = i - 1;
                        loop {
                            let prev = &mut insts[p as usize];
                            if opcode(prev) == Op::Nop {
                                if p == block.first {
                                    break;
                                }
                                p -= 1;
                                continue;
                            }
                            if opcode(prev) == Op::Mov
                                && prev.nops == 2
                                && plain_gpr(&prev.ops[0])
                                && prev.ops[0].reg == src
                                && prev.ops[1].kind == OperandKind::Imm
                                && prev.ops[1].imm == 0
                            {
                                prev.op = Op::Nop;
                                prev.nops = 0;
                                prev.ops[0] = Operand::default();
                                prev.ops[1] = Operand::default();
                                held[src as usize].known = false;
                                removed = removed.wrapping_add(1);
                            }
                            break;
                        }
                    }
                }
                continue;
            }
            if !simple_inst(&inst) {
                for h in &mut held {
                    h.known = false;
                }
                continue;
            }
            let w = written_reg(&inst);
            if w != kNoReg && w < 16 {
                held[w as usize].known = false;
            }
        }
    }
    removed
}
#[allow(clippy::too_many_arguments)]
fn fold_load_address(
    insts: &mut [Inst],
    i: u32,
    end: u32,
    omit_fp: bool,
    exits: &[Block],
    fold_lea: bool,
    live_in: &[u32],
    live_out: u32,
) -> bool {
    let first = insts[i as usize];
    if fold_lea
        && opcode(&first) == Op::Lea
        && wide_kind(first.r#type)
        && plain_gpr(&first.ops[0])
        && first.ops[1].kind == OperandKind::Mem
        && first.ops[1].symbol == kNoId
    {
        let address = first.ops[0].reg;
        let amem = first.ops[1];
        if address == RSP
            || (!omit_fp && address == RBP)
            || !(amem.reg == kNoReg || amem.reg == kFrame || amem.reg < 16)
            || !(amem.index == kNoReg || (amem.index < 16 && amem.index != RSP))
        {
            return false;
        }
        let mut j = i + 1;
        let limit = end.min(i + 8);
        while j < limit {
            let mid = &insts[j as usize];
            if opcode(mid) == Op::Nop {
                j += 1;
                continue;
            }
            if reads_or_writes(mid, address) {
                break;
            }
            if !simple_inst(mid) || matches!(opcode(mid), Op::Jcc | Op::Jmp | Op::Call | Op::Ret) {
                return false;
            }
            let w = written_reg(mid);
            if (amem.reg < 16 && w == amem.reg)
                || (amem.index < 16 && w == amem.index)
                || (amem.reg == kFrame && w == RSP)
            {
                return false;
            }
            j += 1;
        }
        if j >= limit {
            return false;
        }
        let use_inst = insts[j as usize];
        if use_inst.flags & MF_VOLATILE.0 != 0 {
            return false;
        }
        let dead_after_j = |insts: &[Inst], address: Reg, already_killed: bool| -> bool {
            let mut killed = already_killed;
            let addr_bit = 1u32 << address;
            let mut k = j + 1;
            let max_scan = if live_in.is_empty() { 16 } else { 32 };
            while !killed && k < end && k - j <= max_scan {
                let next = &insts[k as usize];
                let nop = opcode(next);
                if nop == Op::Nop {
                    k += 1;
                    continue;
                }
                if !live_in.is_empty() {
                    match nop {
                        Op::Jcc => {
                            if next.ops[0].kind == OperandKind::Label
                                && (next.ops[0].symbol as usize) < live_in.len()
                                && (live_in[next.ops[0].symbol as usize] & addr_bit) == 0
                            {
                                k += 1;
                                continue;
                            }
                            return false;
                        }
                        Op::Jmp => {
                            return next.ops[0].kind == OperandKind::Label
                                && (next.ops[0].symbol as usize) < live_in.len()
                                && (live_in[next.ops[0].symbol as usize] & addr_bit) == 0;
                        }
                        Op::Ret => {
                            return address != RAX && address != RDX && !reads_reg(next, address);
                        }
                        Op::FRet | Op::Trap => {
                            return !reads_reg(next, address);
                        }
                        _ => {}
                    }
                }
                if !exits.is_empty()
                    && address != RAX
                    && address != RDX
                    && scalar_return(insts, exits, next)
                {
                    killed = true;
                    break;
                }
                if nop == Op::Call
                    && kCallerSavedGprs & addr_bit != 0
                    && (next.aux & addr_bit) == 0
                    && !next.ops[0].uses_reg(address)
                {
                    killed = true;
                    break;
                }
                if address == RCX
                    && matches!(nop, Op::Shl | Op::Shr | Op::Sar | Op::Rol | Op::Ror)
                    && next.ops[1].kind != OperandKind::Imm
                {
                    return false;
                }
                if !simple_inst(next) || reads_reg(next, address) {
                    return false;
                }
                killed = written_reg(next) == address;
                k += 1;
            }
            if !killed && !live_in.is_empty() && k == end && (live_out & addr_bit) == 0 {
                killed = true;
            }
            killed
        };
        if opcode(&use_inst) == Op::Add
            && use_inst.nops == 2
            && wide_kind(use_inst.r#type)
            && amem.reg != kFrame
            && plain_gpr(&use_inst.ops[0])
            && flags_dead_after_o2(insts, j, end, true)
        {
            let mut combined = None;
            if use_inst.ops[0].reg == address && use_inst.ops[1].kind == OperandKind::Imm {
                let disp = i64::from(amem.disp) + use_inst.ops[1].imm;
                if disp >= i64::from(i32::MIN) && disp <= i64::from(i32::MAX) {
                    combined = Some(Operand::make_mem(
                        amem.reg,
                        disp as i32,
                        amem.index,
                        amem.scale,
                    ));
                }
            } else if plain_gpr(&use_inst.ops[1]) {
                let dst = use_inst.ops[0].reg;
                let rhs = use_inst.ops[1].reg;
                let (other, killed) = if dst == address && rhs != address {
                    (rhs, true)
                } else if rhs == address && dst != address {
                    (dst, dead_after_j(insts, address, false))
                } else {
                    (kNoReg, false)
                };
                if killed && other != kNoReg && other != RSP {
                    if amem.reg == kNoReg && amem.index != kNoReg {
                        combined =
                            Some(Operand::make_mem(other, amem.disp, amem.index, amem.scale));
                    } else if amem.reg != kNoReg && amem.index == kNoReg {
                        combined = Some(Operand::make_mem(amem.reg, amem.disp, other, 1));
                    }
                }
            }
            if let Some(fused) = combined {
                insts[j as usize].op = Op::Lea;
                insts[j as usize].r#type = TypeKind::Void;
                insts[j as usize].ops[1] = fused;
                insts[i as usize].op = Op::Nop;
                insts[i as usize].nops = 0;
                insts[i as usize].ops[0] = Operand::default();
                insts[i as usize].ops[1] = Operand::default();
                return true;
            }
        }
        let mem_idx = match opcode(&use_inst) {
            Op::Load | Op::Movzx | Op::Sext => {
                if !plain_gpr(&use_inst.ops[0]) || !simple_inst(&use_inst) {
                    return false;
                }
                1usize
            }
            Op::Lea => {
                if amem.reg == kFrame
                    || !wide_kind(use_inst.r#type)
                    || !plain_gpr(&use_inst.ops[0])
                    || use_inst.ops[1].kind != OperandKind::Mem
                {
                    return false;
                }
                1usize
            }
            Op::Cmov => {
                if !plain_gpr(&use_inst.ops[0])
                    || !simple_inst(&use_inst)
                    || use_inst.ops[0].uses_reg(address)
                {
                    return false;
                }
                1usize
            }
            Op::FMov => {
                if use_inst.ops[0].kind == OperandKind::Reg
                    && is_xmm(use_inst.ops[0].reg)
                    && use_inst.ops[1].kind == OperandKind::Mem
                {
                    1usize
                } else if use_inst.ops[0].kind == OperandKind::Mem
                    && !use_inst.ops[1].uses_reg(address)
                {
                    0usize
                } else {
                    return false;
                }
            }
            Op::FAdd | Op::FSub | Op::FMul | Op::FDiv | Op::FCmp => {
                if matches!(use_inst.r#type, TypeKind::F32 | TypeKind::F64)
                    && use_inst.ops[0].kind == OperandKind::Reg
                    && is_xmm(use_inst.ops[0].reg)
                    && use_inst.ops[1].kind == OperandKind::Mem
                {
                    1usize
                } else {
                    return false;
                }
            }
            Op::Store => {
                if !simple_inst(&use_inst) || use_inst.ops[1].uses_reg(address) {
                    return false;
                }
                0usize
            }
            Op::Cmp | Op::Test | Op::Add | Op::Sub | Op::And | Op::Or | Op::Xor => {
                if !simple_inst(&use_inst) {
                    return false;
                }
                if use_inst.ops[0].kind == OperandKind::Mem && !use_inst.ops[1].uses_reg(address) {
                    0usize
                } else if use_inst.ops[1].kind == OperandKind::Mem
                    && !use_inst.ops[0].uses_reg(address)
                {
                    1usize
                } else {
                    return false;
                }
            }
            _ => return false,
        };
        let mem = use_inst.ops[mem_idx];
        if mem.kind != OperandKind::Mem
            || mem.reg != address
            || mem.index != kNoReg
            || mem.symbol != kNoId
        {
            return false;
        }
        let combined_disp = i64::from(amem.disp) + i64::from(mem.disp);
        if combined_disp < i64::from(i32::MIN) || combined_disp > i64::from(i32::MAX) {
            return false;
        }
        if !dead_after_j(insts, address, written_reg(&use_inst) == address) {
            return false;
        }
        insts[j as usize].ops[mem_idx] =
            Operand::make_mem(amem.reg, combined_disp as i32, amem.index, amem.scale);
        insts[i as usize].op = Op::Nop;
        insts[i as usize].nops = 0;
        insts[i as usize].ops[0] = Operand::default();
        insts[i as usize].ops[1] = Operand::default();
        return true;
    }
    let add = first;
    if opcode(&add) != Op::Add
        || !wide_kind(add.r#type)
        || !plain_gpr(&add.ops[0])
        || !plain_gpr(&add.ops[1])
    {
        return false;
    }
    let address = add.ops[0].reg;
    let base = add.ops[1].reg;
    if address == base || address == RSP || address == RBP {
        return false;
    }
    let mut j = i + 1;
    while j < end && opcode(&insts[j as usize]) == Op::Nop {
        j += 1;
    }
    if j == end {
        return false;
    }
    let load = insts[j as usize];
    let mem = load.ops[1];
    if opcode(&load) != Op::Load
        || !plain_gpr(&load.ops[0])
        || !simple_inst(&load)
        || load.flags & MF_VOLATILE.0 != 0
        || mem.kind != OperandKind::Mem
        || mem.reg != address
        || mem.index != kNoReg
        || mem.symbol != kNoId
    {
        return false;
    }
    let mut killed = load.ops[0].reg == address;
    let mut k = j + 1;
    while !killed && k < end && k - j <= 16 {
        let next = &insts[k as usize];
        if !simple_inst(next) || reads_reg(next, address) {
            return false;
        }
        killed = written_reg(next) == address;
        k += 1;
    }
    if !killed || !flags_dead_after(insts, i, end) {
        return false;
    }
    insts[j as usize].ops[1] = Operand::make_mem(base, mem.disp, address, 1);
    insts[i as usize].op = Op::Nop;
    insts[i as usize].nops = 0;
    insts[i as usize].ops[0] = Operand::default();
    insts[i as usize].ops[1] = Operand::default();
    true
}
fn consumes_low32(inst: &Inst, r: Reg) -> bool {
    if !plain_gpr(&inst.ops[0]) || inst.ops[0].reg != r || !narrow_kind(inst.r#type) {
        return false;
    }
    for k in 1..inst.nops as usize {
        if inst.ops[k].kind != OperandKind::Imm && !plain_gpr(&inst.ops[k]) {
            return false;
        }
    }
    match opcode(inst) {
        Op::Add | Op::Sub | Op::And | Op::Or | Op::Xor | Op::Imul | Op::Neg | Op::Not => true,
        Op::Shl | Op::Shr | Op::Sar | Op::Rol | Op::Ror => {
            inst.r#type == TypeKind::U32
                && inst.ops[1].kind == OperandKind::Imm
                && inst.ops[1].imm & 31 != 0
        }
        _ => false,
    }
}
fn scalar_return(insts: &[Inst], blocks: &[Block], tail: &Inst) -> bool {
    let ret = if opcode(tail) == Op::Jmp && tail.ops[0].kind == OperandKind::Label {
        let Some(dest) = blocks.get(tail.ops[0].symbol as usize) else {
            return false;
        };
        if dest.count != 1 || dest.landing {
            return false;
        }
        &insts[dest.first as usize]
    } else {
        tail
    };
    opcode(ret) == Op::Ret && ret.nops == 1 && plain_gpr(&ret.ops[0]) && ret.ops[0].reg == RAX
}
fn fuse_scaled_add(insts: &mut [Inst], i: u32, end: u32, exits: &[Block], o2_plus: bool) -> bool {
    let inst = insts[i as usize];
    if (opcode(&inst) != Op::Shl && opcode(&inst) != Op::Imul)
        || inst.nops != 2
        || !plain_gpr(&inst.ops[0])
        || inst.ops[0].reg == RSP
        || inst.ops[1].kind != OperandKind::Imm
        || inst.ops[1].imm <= 0
        || (inst.r#type != TypeKind::U32 && !wide_kind(inst.r#type))
    {
        return false;
    }
    let mut odd = if opcode(&inst) == Op::Shl {
        1
    } else {
        inst.ops[1].imm
    };
    let mut shift = if opcode(&inst) == Op::Shl {
        inst.ops[1].imm as u32
    } else {
        0
    };
    while odd & 1 == 0 && shift < 4 {
        odd >>= 1;
        shift += 1;
    }
    if !(1..=3).contains(&shift) || (odd != 1 && odd != 3 && odd != 5 && odd != 9) {
        return false;
    }
    let b = inst.ops[0].reg;
    let limit = end.min(i + 16);
    let mut k = i + 1;
    while k < limit && !reads_or_writes(&insts[k as usize], b) {
        k += 1;
    }
    let narrow = inst.r#type == TypeKind::U32;
    if k == limit
        || opcode(&insts[k as usize]) != Op::Add
        || insts[k as usize].nops != 2
        || !plain_gpr(&insts[k as usize].ops[0])
        || !plain_gpr(&insts[k as usize].ops[1])
        || insts[k as usize].ops[0].reg == insts[k as usize].ops[1].reg
        || !(if narrow {
            narrow_kind(insts[k as usize].r#type)
        } else {
            wide_kind(insts[k as usize].r#type)
        })
        || !flags_dead_after_o2(insts, k, limit, o2_plus)
    {
        return false;
    }
    let add = insts[k as usize];
    let reversed = add.ops[0].reg != b;
    if reversed {
        if add.ops[1].reg != b {
            return false;
        }
        let mut killed = false;
        for j in k + 1..end.min(k + 16) {
            let next = &insts[j as usize];
            // A scalar return ends the scaled value's lifetime even
            // if there is no later definition. MIR may still jump to a
            // separate return block until branch layout runs.
            if !exits.is_empty() && b != RAX && b != RDX && scalar_return(insts, exits, next) {
                killed = true;
                break;
            }
            // A variable shift may read CL without naming it.
            if b == RCX
                && matches!(
                    opcode(next),
                    Op::Shl | Op::Shr | Op::Sar | Op::Rol | Op::Ror
                )
                && next.ops[1].kind != OperandKind::Imm
            {
                break;
            }
            if !simple_inst(next) || reads_reg(next, b) {
                break;
            }
            if written_reg(next) == b {
                killed = true;
                break;
            }
        }
        if !killed {
            return false;
        }
    }
    let typ = if narrow {
        TypeKind::I32
    } else {
        TypeKind::Void
    };
    insts[k as usize].op = Op::Lea;
    insts[k as usize].r#type = typ;
    insts[k as usize].ops[1] = Operand::make_mem(
        if reversed {
            add.ops[0].reg
        } else {
            add.ops[1].reg
        },
        0,
        b,
        (1u32 << shift) as u8,
    );
    insts[i as usize].op = if odd == 1 { Op::Nop } else { Op::Lea };
    insts[i as usize].nops = if odd == 1 { 0 } else { 2 };
    insts[i as usize].r#type = typ;
    insts[i as usize].ops[0] = if odd == 1 {
        Operand::default()
    } else {
        Operand::make_reg(b)
    };
    insts[i as usize].ops[1] = if odd == 1 {
        Operand::default()
    } else {
        Operand::make_mem(b, 0, b, (odd - 1) as u8)
    };
    true
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ByteSourceKind {
    Open,
    Bad,
    Imm,
    FromReg,
    FromCopy,
}
#[derive(Clone, Copy)]
struct ByteSource {
    kind: ByteSourceKind,
    value: u8,
    writer: u32,
    offset: i32,
}
const kCopyScratch: u32 = (1u32 << R10) | (1u32 << R11);
#[repr(C)]
struct FrameWrites {
    all_: bool,
    ranges_: Vec<(i32, i32)>,
}
impl FrameWrites {
    fn new(f: &Function) -> Result<Self, BadAlloc> {
        let mut this = Self {
            all_: false,
            ranges_: Vec::new(),
        };
        for inst in &f.insts {
            if opcode(inst) == Op::Nop {
                continue;
            }
            if opcode(inst) == Op::Load
                || opcode(inst) == Op::Cmp
                || opcode(inst) == Op::Test
                || opcode(inst) == Op::Bt
            {
                for k in 0..inst.nops as usize {
                    if frame_based(&inst.ops[k]) && !fixed_frame(&inst.ops[k]) {
                        this.all_ = true;
                    }
                }
                continue;
            }
            if opcode(inst) == Op::Lea && frame_based(&inst.ops[1]) {
                this.all_ = true;
            }
            for k in 0..inst.nops as usize {
                let op = &inst.ops[k];
                if !frame_based(op)
                    || (opcode(inst) == Op::CopyBytes && k == 1)
                    || (opcode(inst) == Op::Lea && k == 1)
                {
                    continue;
                }
                if !fixed_frame(op) {
                    this.all_ = true;
                    continue;
                }
                let mut width = 16;
                if opcode(inst) == Op::CopyBytes || opcode(inst) == Op::ZeroBytes {
                    width = inst.aux as i32;
                } else if simple_inst(inst) {
                    width = register_bytes(inst.r#type) as i32;
                }
                crate::compat::cpp_try!(vector::push(
                    &mut this.ranges_,
                    (op.disp, op.disp.wrapping_add(width)),
                ));
            }
        }
        Ok(this)
    }
    fn written(&self, byte: i32) -> bool {
        if self.all_ {
            return true;
        }
        for r in &self.ranges_ {
            if r.0 <= byte && byte < r.1 {
                return true;
            }
        }
        false
    }
}

const kNoTarget: u32 = 0xffffffff;
const kCopyThrough: u32 = 5;

pub fn drop_repeated_compares(f: &mut Function) -> Result<u32, BadAlloc> {
    let blocks = f.blocks.len() as u32;
    let unseen = kNoId;
    let mixed = kNoId - 1;
    let compare_of = |inst: &Inst| {
        (opcode(inst) == Op::Cmp || opcode(inst) == Op::Test)
            && inst.ops[0].is_reg()
            && (inst.ops[1].is_reg() || inst.ops[1].is_imm())
    };
    let same = |a: &Inst, b: &Inst| {
        opcode(a) == opcode(b)
            && a.r#type == b.r#type
            && a.ops[0].reg == b.ops[0].reg
            && a.ops[1].kind == b.ops[1].kind
            && a.ops[1].reg == b.ops[1].reg
            && a.ops[1].imm == b.ops[1].imm
    };
    let keeps = |inst: &Inst, compare: &Inst| {
        if opcode(inst) == Op::Nop {
            return true;
        }
        let quiet = matches!(opcode(inst), Op::Cmov | Op::Lea | Op::Load | Op::Store)
            || (opcode(inst) == Op::Mov && !(inst.ops[1].is_imm() && inst.ops[1].imm == 0));
        let w = written_reg(inst);
        quiet && w != compare.ops[0].reg && !(compare.ops[1].is_reg() && w == compare.ops[1].reg)
    };
    let mut left = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut left, blocks as usize, unseen));
    let edge = |t: u32, compare: u32, left: &mut [u32], f: &Function| {
        if t >= blocks {
            return;
        }
        if left[t as usize] == unseen {
            left[t as usize] = compare;
        } else if compare == mixed
            || left[t as usize] == mixed
            || !same(
                &f.insts[left[t as usize] as usize],
                &f.insts[compare as usize],
            )
        {
            left[t as usize] = mixed;
        }
    };
    if blocks != 0 {
        edge(0, mixed, &mut left, f);
    }
    for landing in &f.eh.landings {
        if landing.pad != kNoId {
            edge(landing.pad, mixed, &mut left, f);
        }
        if landing.select != kNoId {
            edge(landing.select, mixed, &mut left, f);
        }
    }
    for b in 0..blocks {
        let block = &f.blocks[b as usize];
        if block.landing {
            edge(b, mixed, &mut left, f);
        }
        let end = block.first + block.count;
        let tail = block.count >= 3
            && opcode(&f.insts[end as usize - 1]) == Op::Jmp
            && opcode(&f.insts[end as usize - 2]) == Op::Jcc
            && compare_of(&f.insts[end as usize - 3]);
        let mut last = Op::Nop;
        let insts = if block.first < end {
            &f.insts[block.first as usize..end as usize]
        } else {
            &[]
        };
        for (offset, inst) in insts.iter().enumerate() {
            let i = block.first + offset as u32;
            if opcode(inst) == Op::Nop {
                continue;
            }
            last = opcode(inst);
            if opcode(inst) == Op::JumpTable {
                for k in inst.aux..inst.aux + inst.aux2 {
                    edge(f.jump_targets[k as usize], mixed, &mut left, f);
                }
            }
            if opcode(inst) == Op::WideCmpBranch {
                edge(inst.aux, mixed, &mut left, f);
            }
            for k in 0..inst.nops as usize {
                if inst.ops[k].kind == OperandKind::Label {
                    edge(
                        inst.ops[k].symbol,
                        if tail && i + 2 >= end { end - 3 } else { mixed },
                        &mut left,
                        f,
                    );
                }
            }
        }
        if !(last == Op::Jmp
            || last == Op::Ret
            || last == Op::TailJump
            || last == Op::JumpTable
            || last == Op::Trap
            || last == Op::Resume
            || last == Op::Throw)
        {
            edge(b + 1, mixed, &mut left, f);
        }
    }
    let mut removed = 0u32;
    for block in &f.blocks {
        let mut earlier = unseen;
        for i in block.first..block.first + block.count {
            let inst = f.insts[i as usize];
            if compare_of(&inst) {
                if earlier == unseen || !same(&f.insts[earlier as usize], &inst) {
                    earlier = i;
                    continue;
                }
                f.insts[i as usize].op = Op::Nop;
                f.insts[i as usize].nops = 0;
                removed = removed.wrapping_add(1);
                continue;
            }
            if earlier != unseen && !keeps(&inst, &f.insts[earlier as usize]) {
                earlier = unseen;
            }
        }
    }
    for (b, left_entry) in left[..blocks as usize].iter().enumerate() {
        let block = &f.blocks[b];
        if block.count == 0 || *left_entry >= mixed {
            continue;
        }
        let entered = f.insts[*left_entry as usize];
        let mut at = block.first;
        while at + 1 < block.first + block.count
            && !compare_of(&f.insts[at as usize])
            && keeps(&f.insts[at as usize], &entered)
        {
            at += 1;
        }
        let first = &f.insts[at as usize];
        if compare_of(first) && same(first, &entered) && *left_entry != at {
            f.insts[at as usize].op = Op::Nop;
            f.insts[at as usize].nops = 0;
            removed = removed.wrapping_add(1);
        }
    }
    Ok(removed)
}
pub fn thread_decided_tests(f: &mut Function, program: &Program) -> Result<u32, BadAlloc> {
    let mut threaded = 0u32;
    let blocks = f.blocks.len() as u32;
    let decided = |f: &Function, b: u32, view: &Block, t: u32| {
        if t == b || t >= blocks || f.blocks[t as usize].count != 3 || f.blocks[t as usize].landing
        {
            return kNoTarget;
        }
        let at = f.blocks[t as usize].first as usize;
        let test = &f.insts[at];
        let jcc = &f.insts[at + 1];
        let jmp = &f.insts[at + 2];
        let is_test = opcode(test) == Op::Test;
        if (opcode(test) != Op::Cmp && !is_test)
            || test.ops[0].kind != OperandKind::Reg
            || test.ops[0].reg >= 16
            || opcode(jcc) != Op::Jcc
            || jcc.ops[0].kind != OperandKind::Label
            || opcode(jmp) != Op::Jmp
            || jmp.ops[0].kind != OperandKind::Label
        {
            return kNoTarget;
        }
        let r = test.ops[0].reg;
        let other = &test.ops[1];
        if !(other.kind == OperandKind::Imm
            || (is_test && other.kind == OperandKind::Reg && other.reg == r))
        {
            return kNoTarget;
        }
        let mut value = 0;
        let mut nonzero = false;
        if !left_value(f, program, view, r, &mut value, &mut nonzero) {
            return kNoTarget;
        }
        let bytes = register_bytes(test.r#type);
        let cond = Cond(jcc.sub);

        let holds = if !nonzero {
            decided_condition(
                cond,
                is_test,
                value,
                if other.kind == OperandKind::Imm {
                    other.imm as u64
                } else {
                    value
                },
                bytes,
            )
        } else if bytes != 8 || (other.kind == OperandKind::Imm && other.imm != 0) {
            -1
        } else {
            if cond == CC_NE || cond == CC_A || cond == CC_AE {
                1
            } else if cond == CC_E || cond == CC_BE || cond == CC_B {
                0
            } else {
                -1
            }
        };
        if holds < 0 {
            return kNoTarget;
        }
        if holds != 0 {
            jcc.ops[0].symbol
        } else {
            jmp.ops[0].symbol
        }
    };
    for b in 0..blocks {
        if f.blocks[b as usize].count == 0 {
            continue;
        }
        for _step in 0..4 {
            let at = (f.blocks[b as usize].first + f.blocks[b as usize].count - 1) as usize;
            let jump = f.insts[at];
            if opcode(&jump) != Op::Jmp || jump.ops[0].kind != OperandKind::Label {
                break;
            }
            let t = jump.ops[0].symbol;
            let to = decided(f, b, &f.blocks[b as usize], t);
            if to != kNoTarget {
                f.insts[at].ops[0].symbol = to;
                threaded = threaded.wrapping_add(1);
                continue;
            }
            if !crate::compat::cpp_try!(copy_through(f, b, t, &decided)) {
                break;
            }
            threaded = threaded.wrapping_add(1);
        }
    }
    Ok(threaded)
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct IntegerInterval {
    lo: i64,
    hi: i64,
    known: bool,
}
impl IntegerInterval {
    fn make(lo: i64, hi: i64) -> Self {
        Self {
            lo,
            hi,
            known: true,
        }
    }
}
type IntegerState = [IntegerInterval; 16];
fn interval_operand(op: &Operand, state: &IntegerState) -> IntegerInterval {
    if op.kind == OperandKind::Reg && op.reg < 16 {
        return state[op.reg as usize];
    }
    if op.kind == OperandKind::Imm {
        return IntegerInterval::make(op.imm, op.imm);
    }
    IntegerInterval::default()
}
fn interval_sum(a: IntegerInterval, b: IntegerInterval, scale: i64, disp: i64) -> IntegerInterval {
    if !a.known || !b.known {
        return IntegerInterval::default();
    }
    let lo = a.lo as i128 + b.lo as i128 * scale as i128 + disp as i128;
    let hi = a.hi as i128 + b.hi as i128 * scale as i128 + disp as i128;
    if lo < i64::MIN as i128 || hi > i64::MAX as i128 {
        return IntegerInterval::default();
    }
    IntegerInterval::make(lo as i64, hi as i64)
}
fn interval_extension(inst: &Inst) -> IntegerInterval {
    let bits = 8 * register_bytes(inst.r#type);
    if bits >= 64 {
        return IntegerInterval::default();
    }
    if opcode(inst) == Op::Sext {
        return IntegerInterval::make(-(1i64 << (bits - 1)), (1i64 << (bits - 1)) - 1);
    }
    IntegerInterval::make(0, (1i64 << bits) - 1)
}
fn transfer_integer_interval(inst: &Inst, state: &mut IntegerState, word_bytes: u8) {
    let op = opcode(inst);
    if matches!(op, Op::Nop | Op::Jcc | Op::Jmp | Op::Ret) {
        return;
    }
    if matches!(op, Op::Bsf | Op::Bsr | Op::Popcnt) {
        if plain_gpr(&inst.ops[0]) {
            let hi = (8 * register_bytes(inst.r#type)) as i64;
            state[inst.ops[0].reg as usize] = IntegerInterval::make(0, hi);
        }
        return;
    }
    if op == Op::Bswap {
        if plain_gpr(&inst.ops[0]) {
            state[inst.ops[0].reg as usize] = if register_bytes(inst.r#type) == 4 {
                IntegerInterval::make(0, u32::MAX as i64)
            } else {
                IntegerInterval::default()
            };
        }
        return;
    }
    if op == Op::Vector {
        let vop = super::lowir_types_h::VectorOp(inst.sub);
        if super::lowir_types_h::shape_of(vop) == super::lowir_types_h::VectorShape::Mask {
            if plain_gpr(&inst.ops[0]) {
                let hi = if vop == super::lowir_types_h::VectorOp::Movmskps {
                    15
                } else if vop == super::lowir_types_h::VectorOp::Movmskpd {
                    3
                } else {
                    65535
                };
                state[inst.ops[0].reg as usize] = IntegerInterval::make(0, hi);
            }
            return;
        }
        // Pure XMM vector ops do not write any GPR.
        if inst.nops >= 1
            && inst.ops[0].kind == OperandKind::Reg
            && inst.ops[0].reg >= 16
            && super::lowir_types_h::shape_of(vop) != super::lowir_types_h::VectorShape::ToScalar
            && super::lowir_types_h::shape_of(vop) != super::lowir_types_h::VectorShape::Test
        {
            return;
        }
    }
    if matches!(
        op,
        Op::FAdd | Op::FSub | Op::FMul | Op::FDiv | Op::FNeg | Op::FAbs | Op::FCmp
    ) || (op == Op::FMov && !(inst.nops >= 1 && plain_gpr(&inst.ops[0])))
    {
        return;
    }
    let variable_shift = matches!(op, Op::Shl | Op::Shr | Op::Sar | Op::Rol | Op::Ror)
        && inst.ops[1].kind != OperandKind::Imm;
    if !simple_inst(inst) || variable_shift {
        *state = IntegerState::default();
        return;
    }
    let d = written_reg(inst);
    if d >= 16 {
        return;
    }
    let mut value = IntegerInterval::default();
    let old = state[d as usize];
    match op {
        Op::Mov => {
            if wide_kind(inst.r#type) {
                value = interval_operand(&inst.ops[1], state);
            } else if word_bytes == 8 && matches!(inst.r#type, TypeKind::I32 | TypeKind::U32) {
                let src = interval_operand(&inst.ops[1], state);
                value = if src.known && src.lo >= 0 && src.hi <= u32::MAX as i64 {
                    src
                } else {
                    IntegerInterval::make(0, u32::MAX as i64)
                };
            }
        }
        Op::Load => match inst.r#type {
            TypeKind::U8 | TypeKind::U16 | TypeKind::U32 => {
                value = IntegerInterval::make(0, (1i64 << (8 * register_bytes(inst.r#type))) - 1)
            }
            TypeKind::I8 | TypeKind::I16 | TypeKind::I32 => {
                value = IntegerInterval::make(
                    -(1i64 << (8 * register_bytes(inst.r#type) - 1)),
                    (1i64 << (8 * register_bytes(inst.r#type) - 1)) - 1,
                )
            }
            _ => {}
        },
        Op::Sext | Op::Zext => value = interval_extension(inst),
        Op::Movzx => value = IntegerInterval::make(0, 255),
        Op::Lea => {
            if inst.ops[1].kind == OperandKind::Mem && inst.ops[1].symbol == kNoId {
                let m = &inst.ops[1];
                let a = if m.reg == kNoReg {
                    IntegerInterval::make(0, 0)
                } else if m.reg < 16 {
                    state[m.reg as usize]
                } else {
                    IntegerInterval::default()
                };
                let b = if m.index == kNoReg {
                    IntegerInterval::make(0, 0)
                } else if m.index < 16 {
                    state[m.index as usize]
                } else {
                    IntegerInterval::default()
                };
                value = interval_sum(a, b, m.scale as i64, m.disp as i64);
                if !wide_kind(inst.r#type)
                    && !(inst.r#type == TypeKind::I32
                        && value.known
                        && value.lo >= 0
                        && value.hi <= u32::MAX as i64)
                {
                    value = IntegerInterval::default();
                }
            }
        }
        Op::And => {
            if wide_kind(inst.r#type)
                || inst.r#type == TypeKind::I32
                || inst.r#type == TypeKind::U32
            {
                let lim = if wide_kind(inst.r#type) {
                    i64::MAX
                } else {
                    u32::MAX as i64
                };
                let rhs = interval_operand(&inst.ops[1], state);
                let lhs_ok = old.known && old.lo >= 0 && old.hi <= lim;
                let rhs_ok = rhs.known && rhs.lo >= 0 && rhs.hi <= lim;
                if lhs_ok && rhs_ok {
                    value = IntegerInterval::make(0, old.hi.min(rhs.hi));
                } else if lhs_ok {
                    value = IntegerInterval::make(0, old.hi);
                } else if rhs_ok {
                    value = IntegerInterval::make(0, rhs.hi);
                }
            }
        }
        Op::Add | Op::Sub
            if inst.ops[1].kind == OperandKind::Imm
                && (wide_kind(inst.r#type) || inst.r#type == TypeKind::U32) =>
        {
            let mut rhs = interval_operand(&inst.ops[1], state);
            if op == Op::Sub && rhs.lo != i64::MIN {
                rhs.lo = -rhs.lo;
                rhs.hi = -rhs.hi;
            } else if op == Op::Sub {
                rhs = IntegerInterval::default();
            }
            value = interval_sum(old, rhs, 1, 0);
            if inst.r#type == TypeKind::U32
                && value.known
                && (value.lo < 0 || value.hi > u32::MAX as i64)
            {
                value = IntegerInterval::default();
            }
        }
        _ => {}
    }
    state[d as usize] = value;
}
fn filter_integer_interval(value: IntegerInterval, bits: u32, lo: i64, hi: i64) -> IntegerInterval {
    if !value.known || bits >= 64 || lo > hi {
        return IntegerInterval::default();
    }
    let modulus = 1i64 << bits;
    let floor = |v: i64| {
        let q = v / modulus;
        q - i64::from(v < 0 && v % modulus != 0)
    };
    let first = floor(value.lo);
    let last = floor(value.hi);
    if last - first > 1 {
        return value;
    }
    let mut found = false;
    let (mut lower, mut upper) = (0, 0);
    let mut q = first;
    loop {
        let base = q as i128 * modulus as i128;
        let a = (value.lo as i128).max(base + lo as i128);
        let b = (value.hi as i128).min(base + hi as i128);
        if a <= b {
            if !found {
                lower = a as i64;
                upper = b as i64;
                found = true;
            } else {
                upper = b as i64;
            }
        }
        if q == last {
            break;
        }
        q += 1;
    }
    if found {
        IntegerInterval::make(lower, upper)
    } else {
        IntegerInterval::default()
    }
}
struct GuardedIntegerRanges<'a> {
    f_: &'a mut Function,
    inputs_: Vec<IntegerState>,
    reached_: Vec<u8>,
}
impl<'a> GuardedIntegerRanges<'a> {
    fn new(f: &'a mut Function) -> Result<Self, BadAlloc> {
        let mut inputs = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut inputs,
            f.blocks.len(),
            IntegerState::default()
        ));
        let mut reached = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut reached, f.blocks.len(), 0));
        Ok(Self {
            f_: f,
            inputs_: inputs,
            reached_: reached,
        })
    }
    fn push(&mut self, b: u32, state: &IntegerState, widen: bool) -> bool {
        let b = b as usize;
        if b >= self.inputs_.len() {
            return false;
        }
        if self.reached_[b] == 0 {
            self.inputs_[b] = *state;
            self.reached_[b] = 2;
            return true;
        }
        let mut changed = false;
        for (r, incoming) in state[..16].iter().enumerate() {
            let old = &mut self.inputs_[b][r];
            if !old.known {
                continue;
            }
            if !incoming.known {
                *old = IntegerInterval::default();
                changed = true;
            } else if incoming.lo < old.lo || incoming.hi > old.hi {
                if widen {
                    *old = IntegerInterval::default();
                } else {
                    old.lo = old.lo.min(incoming.lo);
                    old.hi = old.hi.max(incoming.hi);
                }
                changed = true;
            }
        }
        if changed {
            self.reached_[b] = 2;
        }
        changed
    }
    fn edge(
        &mut self,
        target: u32,
        state: &IntegerState,
        cmp: Option<Inst>,
        cond: Cond,
        widen: bool,
    ) -> bool {
        let mut refined = *state;
        if let Some(cmp) = cmp
            && opcode(&cmp) == Op::Cmp
            && plain_gpr(&cmp.ops[0])
            && cmp.ops[1].kind == OperandKind::Imm
        {
            let bits = 8 * register_bytes(cmp.r#type);
            if bits <= 32 {
                let mask = (1i64 << bits) - 1;
                let c = cmp.ops[1].imm & mask;
                let (mut lo, mut hi) = (0, mask);
                let mut supported = true;
                match cond {
                    CC_BE => hi = c,
                    CC_B => hi = c - 1,
                    CC_A => lo = c + 1,
                    CC_AE => lo = c,
                    CC_E => {
                        lo = c;
                        hi = c;
                    }
                    _ => supported = false,
                }
                if supported {
                    refined[cmp.ops[0].reg as usize] =
                        filter_integer_interval(state[cmp.ops[0].reg as usize], bits, lo, hi);
                }
            }
        }
        self.push(target, &refined, widen)
    }
    fn successors(&mut self, b: u32, state: &IntegerState, widen: bool) -> bool {
        let block = self.f_.blocks[b as usize];
        let mut tail = [None; 3];
        let (mut n, mut branches) = (0, 0);
        let mut i = block.first + block.count;
        while i > block.first {
            i -= 1;
            let inst = self.f_.insts[i as usize];
            if matches!(
                opcode(&inst),
                Op::Jcc | Op::Jmp | Op::WideCmpBranch | Op::JumpTable | Op::IndirectJump
            ) {
                branches += 1;
            }
            if opcode(&inst) != Op::Nop && n < 3 {
                tail[2 - n] = Some(inst);
                n += 1;
            }
        }
        if branches == 2
            && let (Some(j), Some(end)) = (tail[1], tail[2])
            && opcode(&j) == Op::Jcc
            && opcode(&end) == Op::Jmp
            && j.ops[0].kind == OperandKind::Label
            && end.ops[0].kind == OperandKind::Label
        {
            let a = self.edge(j.ops[0].symbol, state, tail[0], Cond(j.sub), widen);
            let c = self.edge(
                end.ops[0].symbol,
                state,
                tail[0],
                invert(Cond(j.sub)),
                widen,
            );
            return a || c;
        }
        if branches == 1
            && let Some(j) = tail[2]
            && opcode(&j) == Op::Jcc
            && j.ops[0].kind == OperandKind::Label
        {
            let a = self.edge(j.ops[0].symbol, state, tail[1], Cond(j.sub), widen);
            let c = self.edge(b + 1, state, tail[1], invert(Cond(j.sub)), widen);
            return a || c;
        }
        let no_fallthrough = tail[2].is_some_and(|i| {
            matches!(
                opcode(&i),
                Op::Ret
                    | Op::FRet
                    | Op::TailJump
                    | Op::Jmp
                    | Op::WideCmpBranch
                    | Op::JumpTable
                    | Op::IndirectJump
                    | Op::Trap
                    | Op::Resume
                    | Op::Throw
            )
        });
        if branches == 0 {
            return !no_fallthrough && self.push(b + 1, state, widen);
        }
        let one_terminal = branches == 1
            && tail[2]
                .is_some_and(|i| matches!(opcode(&i), Op::Jmp | Op::WideCmpBranch | Op::JumpTable));
        let outgoing = if one_terminal {
            *state
        } else {
            IntegerState::default()
        };
        let mut changed = false;
        for i in block.first..block.first + block.count {
            let inst = self.f_.insts[i as usize];
            if matches!(opcode(&inst), Op::Jcc | Op::Jmp) && inst.ops[0].kind == OperandKind::Label
            {
                changed |= self.push(inst.ops[0].symbol, &outgoing, widen);
            } else if opcode(&inst) == Op::WideCmpBranch {
                changed |= self.push(inst.ops[2].symbol, &outgoing, widen);
                changed |= self.push(inst.aux, &outgoing, widen);
            } else if opcode(&inst) == Op::JumpTable {
                for k in inst.aux..inst.aux + inst.aux2 {
                    changed |= self.push(self.f_.jump_targets[k as usize], &outgoing, widen);
                }
            }
        }
        if !no_fallthrough {
            changed |= self.push(b + 1, &IntegerState::default(), widen);
        }
        changed
    }
    fn run(&mut self) -> u32 {
        if self.f_.blocks.is_empty() {
            return 0;
        }
        let word_bytes = self.f_.word_bytes;
        let o3_layout = self.f_.o3_layout;
        self.propagate_intervals();
        let mut removed = 0u32;
        for b in 0..self.f_.blocks.len() {
            if self.reached_[b] == 0 {
                continue;
            }
            let mut state = self.inputs_[b];
            let block = self.f_.blocks[b];
            let end = block.first + block.count;
            for i in block.first..end {
                let op = opcode(&self.f_.insts[i as usize]);
                if matches!(op, Op::Sext | Op::Zext)
                    && self.f_.insts[i as usize].r#type >= TypeKind::I8
                    && self.f_.insts[i as usize].r#type <= TypeKind::U32
                    && plain_gpr(&self.f_.insts[i as usize].ops[0])
                {
                    let inst = self.f_.insts[i as usize];
                    let source = if inst.nops == 1 {
                        inst.ops[0]
                    } else {
                        inst.ops[1]
                    };
                    let value = interval_operand(&source, &state);
                    let range = interval_extension(&inst);
                    if plain_gpr(&source)
                        && value.known
                        && range.known
                        && value.lo >= range.lo
                        && value.hi <= range.hi
                    {
                        if source == inst.ops[0] {
                            let slot = &mut self.f_.insts[i as usize];
                            slot.op = Op::Nop;
                            slot.nops = 0;
                            slot.ops[1] = Operand::default();
                            slot.ops[0] = slot.ops[1];
                        } else {
                            let mut folded = false;
                            if o3_layout {
                                let dst = inst.ops[0].reg;
                                let mut next = i + 1;
                                while next < end && opcode(&self.f_.insts[next as usize]) == Op::Nop
                                {
                                    next += 1;
                                }
                                if next < end {
                                    let consumer = &mut self.f_.insts[next as usize];
                                    if matches!(opcode(consumer), Op::Bsf | Op::Bsr | Op::Popcnt)
                                        && consumer.nops == 2
                                        && plain_gpr(&consumer.ops[0])
                                        && plain_gpr(&consumer.ops[1])
                                        && consumer.ops[0].reg == dst
                                        && consumer.ops[1].reg == dst
                                    {
                                        consumer.ops[1] = source;
                                        let slot = &mut self.f_.insts[i as usize];
                                        slot.op = Op::Nop;
                                        slot.nops = 0;
                                        slot.ops[1] = Operand::default();
                                        slot.ops[0] = slot.ops[1];
                                        folded = true;
                                    }
                                }
                            }
                            if !folded {
                                let slot = &mut self.f_.insts[i as usize];
                                slot.op = Op::Mov;
                                slot.r#type = TypeKind::Void;
                                slot.nops = 2;
                                slot.ops[1] = source;
                            }
                        }
                        removed = removed.wrapping_add(1);
                    }
                } else if o3_layout
                    && word_bytes == 8
                    && ((op == Op::Test
                        && self.f_.insts[i as usize].nops == 2
                        && plain_gpr(&self.f_.insts[i as usize].ops[0])
                        && plain_gpr(&self.f_.insts[i as usize].ops[1])
                        && self.f_.insts[i as usize].ops[0].reg
                            == self.f_.insts[i as usize].ops[1].reg)
                        || (op == Op::Cmp
                            && self.f_.insts[i as usize].nops == 2
                            && plain_gpr(&self.f_.insts[i as usize].ops[0])
                            && self.f_.insts[i as usize].ops[1].kind == OperandKind::Imm
                            && self.f_.insts[i as usize].ops[1].imm == 0))
                {
                    let inst = self.f_.insts[i as usize];
                    let bytes = register_bytes(inst.r#type);
                    if bytes > 0 && bytes < 8 {
                        let r = inst.ops[0].reg;
                        let value = state[r as usize];
                        let max_val = (1i64 << (8 * bytes)) - 1;
                        if value.known && value.lo >= 0 && value.hi <= max_val {
                            let mut only_zf = true;
                            let mut k = i + 1;
                            while k < end {
                                let reader = &self.f_.insts[k as usize];
                                let rop = opcode(reader);
                                if matches!(rop, Op::Jcc | Op::Setcc | Op::Cmov) {
                                    let cond = Cond(reader.sub);
                                    if cond != CC_E && cond != CC_NE {
                                        only_zf = false;
                                        break;
                                    }
                                    k += 1;
                                    continue;
                                }
                                if matches!(
                                    rop,
                                    Op::Nop | Op::Load | Op::Store | Op::Lea | Op::Movzx | Op::Sext
                                ) || (rop == Op::Zext && reader.r#type != TypeKind::I1)
                                    || (rop == Op::Mov
                                        && !(reader.ops[1].kind == OperandKind::Imm
                                            && reader.ops[1].imm == 0))
                                {
                                    k += 1;
                                    continue;
                                }
                                if flags_dead_after(&self.f_.insts, k - 1, k + 1) {
                                    break;
                                }
                                only_zf = false;
                                break;
                            }
                            if only_zf {
                                let mut drop_test = false;
                                if i > block.first {
                                    let mut at = i - 1;
                                    while at > block.first
                                        && simple_inst(&self.f_.insts[at as usize])
                                        && (opcode(&self.f_.insts[at as usize]) == Op::Nop
                                            || opcode(&self.f_.insts[at as usize]) == Op::Store
                                            || opcode(&self.f_.insts[at as usize]) == Op::Lea
                                            || opcode(&self.f_.insts[at as usize]) == Op::Load
                                            || (opcode(&self.f_.insts[at as usize]) == Op::Mov
                                                && !(self.f_.insts[at as usize].ops[1].kind
                                                    == OperandKind::Imm
                                                    && self.f_.insts[at as usize].ops[1].imm == 0)))
                                        && written_reg(&self.f_.insts[at as usize]) != r
                                    {
                                        at -= 1;
                                    }
                                    let prior = self.f_.insts[at as usize];
                                    if prior.nops >= 2
                                        && plain_gpr(&prior.ops[0])
                                        && prior.ops[0].reg == r
                                        && matches!(
                                            opcode(&prior),
                                            Op::And | Op::Or | Op::Xor | Op::Add | Op::Sub
                                        )
                                    {
                                        let alu_width = if prior.r#type == TypeKind::Void
                                            || prior.r#type == TypeKind::Ptr
                                        {
                                            8
                                        } else {
                                            register_bytes(prior.r#type)
                                        };
                                        if alu_width == bytes || alu_width >= 4 {
                                            drop_test = true;
                                        }
                                    }
                                }
                                if drop_test {
                                    let slot = &mut self.f_.insts[i as usize];
                                    slot.op = Op::Nop;
                                    slot.nops = 0;
                                    slot.ops[0] = Operand::default();
                                    slot.ops[1] = Operand::default();
                                    removed = removed.wrapping_add(1);
                                } else if bytes == 2 {
                                    self.f_.insts[i as usize].r#type = TypeKind::U32;
                                    removed = removed.wrapping_add(1);
                                }
                            }
                        }
                    }
                }
                transfer_integer_interval(&self.f_.insts[i as usize], &mut state, word_bytes);
            }
        }
        removed
    }
    fn propagate_intervals(&mut self) {
        let word_bytes = self.f_.word_bytes;
        let o3_layout = self.f_.o3_layout;

        self.push(0, &IntegerState::default(), false);
        for b in 0..self.f_.blocks.len() as u32 {
            if self.f_.blocks[b as usize].landing {
                self.push(b, &IntegerState::default(), false);
            }
        }
        if o3_layout {
            if self.f_.blocks.len() > 1 {
                let mut converged = false;
                for sweep in 0..16u32 {
                    let widen = sweep >= 2;
                    let mut changed = false;
                    for b in 0..self.f_.blocks.len() as u32 {
                        if self.reached_[b as usize] != 2 {
                            continue;
                        }
                        self.reached_[b as usize] = 1;
                        let mut state = self.inputs_[b as usize];
                        let block = self.f_.blocks[b as usize];
                        for i in block.first..block.first + block.count {
                            transfer_integer_interval(
                                &self.f_.insts[i as usize],
                                &mut state,
                                word_bytes,
                            );
                        }
                        if self.successors(b, &state, widen) {
                            changed = true;
                        }
                    }
                    if !changed {
                        converged = true;
                        break;
                    }
                }
                if !converged {
                    self.inputs_.fill(IntegerState::default());
                    self.reached_.fill(0);
                    self.push(0, &IntegerState::default(), false);
                    for b in 0..self.f_.blocks.len() as u32 {
                        if self.f_.blocks[b as usize].landing {
                            self.push(b, &IntegerState::default(), false);
                        }
                    }
                    for b in 0..self.f_.blocks.len() as u32 {
                        let mut state = IntegerState::default();
                        let block = self.f_.blocks[b as usize];
                        for i in block.first..block.first + block.count {
                            transfer_integer_interval(
                                &self.f_.insts[i as usize],
                                &mut state,
                                word_bytes,
                            );
                        }
                        self.successors(b, &state, false);
                    }
                }
            }
        } else {
            for b in 0..self.f_.blocks.len() as u32 {
                let mut state = IntegerState::default();
                let block = self.f_.blocks[b as usize];
                for i in block.first..block.first + block.count {
                    transfer_integer_interval(&self.f_.insts[i as usize], &mut state, word_bytes);
                }
                self.successors(b, &state, false);
            }
        }
    }
}
impl Drop for GuardedIntegerRanges<'_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.reached_));
        drop(std::mem::take(&mut self.inputs_));
    }
}
pub fn drop_guarded_integer_extensions(f: &mut Function) -> Result<u32, BadAlloc> {
    let mut any = false;
    for inst in &f.insts {
        if opcode(inst) == Op::IndirectJump
            || (opcode(inst) == Op::Jmp && inst.ops[0].kind != OperandKind::Label)
        {
            return Ok(0);
        }
        any |= matches!(opcode(inst), Op::Sext | Op::Zext)
            || (f.word_bytes == 8
                && f.o3_layout
                && matches!(opcode(inst), Op::Test | Op::Cmp)
                && matches!(inst.r#type, TypeKind::I16 | TypeKind::U16));
    }
    if !any || f.blocks.len() > 65536 {
        return Ok(0);
    }
    let mut ranges = crate::compat::cpp_try!(GuardedIntegerRanges::new(f));
    Ok(ranges.run())
}

pub fn hoist_zeroes(function: &mut Function) -> u32 {
    let insts = &mut function.insts;
    let mut moved = 0u32;
    for block in &function.blocks {
        for i in block.first.wrapping_add(1)..block.first.wrapping_add(block.count) {
            let zero = &insts[i as usize];
            if opcode(zero) != Op::Mov
                || zero.nops != 2
                || !plain_gpr(&zero.ops[0])
                || !zero.ops[1].is_imm()
                || zero.ops[1].imm != 0
            {
                continue;
            }
            let r = zero.ops[0].reg;
            let mut k = i;
            while k > block.first {
                let above = &insts[(k - 1) as usize];
                let keeps = opcode(above) == Op::Mov
                    || opcode(above) == Op::Load
                    || opcode(above) == Op::Store
                    || opcode(above) == Op::Lea
                    || opcode(above) == Op::Nop;
                let compare = opcode(above) == Op::Cmp || opcode(above) == Op::Test;
                if (!keeps && !compare)
                    || !super::mir_facts_h::simple_inst(above)
                    || reads_or_writes(above, r)
                {
                    break;
                }
                k -= 1;
                if compare {
                    insts[k as usize..=i as usize].rotate_right(1);
                    moved = moved.wrapping_add(1);
                    break;
                }
            }
        }
    }
    moved
}

#[path = "simplification/counting_steps.rs"]
mod counting_steps;
pub use counting_steps::move_steps_to_tests;
#[path = "simplification/frame_copies.rs"]
mod frame_copies;
pub use frame_copies::{forward_float_homes, forward_frame_copies, forward_home_reloads};
#[path = "simplification/registers.rs"]
mod registers;
use registers::{copy_through, decided_condition, fixed_frame, frame_based, left_value};
pub use registers::{
    drop_dead_gpr_writes, drop_unused_frame, forward_return_slots, fuse_adds_and_extensions,
};

#[test]
fn distinguish_table_lookups_from_carried_value_comparisons() {
    let load = Inst {
        op: Op::Load,
        r#type: TypeKind::U32,
        nops: 2,
        ops: [
            Operand::make_reg(RCX),
            Operand::make_mem(RBX, 4, RAX, 4),
            Operand::default(),
        ],
        ..Inst::default()
    };
    let mut compare = Inst {
        op: Op::Cmp,
        ops: [
            Operand::make_reg(RDX),
            Operand::make_reg(RCX),
            Operand::default(),
        ],
        ..load
    };
    assert!(!table_lookup(&[load, compare]));
    compare.ops[1] = Operand::make_mem(RBX, 0, RAX, 4);
    assert!(!table_lookup(&[load, compare]));
    compare.ops[1] = Operand::make_mem(RBX, 0, RCX, 4);
    assert!(table_lookup(&[load, compare]));
}
