//! Translation of dev/src/opt/null_edges.cpp.
use super::function_ir_h::*;
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::integer_bits;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use super::scalar_fold_h::literal_constant;
use crate::compat::{BadAlloc, vector};
const kNullUseScan: u32 = 32;
const kExpectTrace: u32 = 8;
const EMPTY: Constant = Constant {
    kind: ValueKind::None,
    float_kind: TypeKind::Void,
    bits: Literal { low: 0, high: 0 },
};
fn completes(inst: &Instruction) -> bool {
    matches!(
        inst.op,
        Opcode::Const
            | Opcode::Copy
            | Opcode::Addr
            | Opcode::Load
            | Opcode::Index
            | Opcode::Unary
            | Opcode::Binary
            | Opcode::Compare
            | Opcode::Select
            | Opcode::Convert
            | Opcode::Vector
            | Opcode::Store
            | Opcode::CopyObject
            | Opcode::ZeroInit
    )
}
fn requires_object_instruction(
    program: &Program,
    body: &FunctionBody,
    inst: &Instruction,
    pointer: Value,
) -> bool {
    match inst.op {
        Opcode::Copy => inst.flags & IF_NONNULL.0 != 0 && inst.ops[0] == pointer,
        Opcode::Load => {
            inst.flags & IF_VOLATILE.0 == 0 && accessed_pointer(body, inst.ops[0]) == pointer
        }
        Opcode::Store => {
            inst.flags & IF_VOLATILE.0 == 0 && accessed_pointer(body, inst.ops[1]) == pointer
        }
        Opcode::Call => {
            let Some(callee) = program.call_signature(inst) else {
                return false;
            };
            let first = callee.first_parameter as usize;
            for k in 0..inst.extra_count.min(callee.parameter_count) {
                if body.operands[(inst.extra_first + k) as usize] == pointer
                    && program.parameters[first + k as usize].metadata.object_bytes != 0
                    && program.parameters[first + k as usize].r#type.is_pointer()
                {
                    return true;
                }
            }
            false
        }
        _ => false,
    }
}
fn requires_object_block(
    program: &Program,
    body: &FunctionBody,
    block: BlockId,
    pointer: Value,
) -> bool {
    let mut seen = 0;
    let mut i = body.blocks[block as usize].first;
    while i != kNoId && seen < kNullUseScan {
        let inst = &body.instructions[i as usize];
        if inst.op == Opcode::Phi {
            i = body.instructions[i as usize].next;
            continue;
        }
        seen += 1;
        if requires_object_instruction(program, body, inst, pointer) {
            return true;
        }
        if !completes(inst) {
            return false;
        }
        i = body.instructions[i as usize].next;
    }
    false
}
fn IsZero(body: &FunctionBody, value: Value) -> bool {
    let mut constant = EMPTY;
    literal_constant(body, value, &mut constant)
        && constant.kind == ValueKind::Integer
        && (constant.bits.low | constant.bits.high) == 0
}
fn IntegerOrPointer(body: &FunctionBody, value: Value) -> bool {
    value.is(ValueKind::Temp)
        && (body.temps[value.index as usize].r#type.is_integer()
            || body.temps[value.index as usize].r#type.is_pointer())
}
fn TestedValue(
    body: &FunctionBody,
    mut value: Value,
    expected: &mut bool,
    bits: &mut u32,
) -> Value {
    *bits = 128;
    for _ in 0..kExpectTrace {
        if !IntegerOrPointer(body, value) {
            break;
        }
        let def = body.temps[value.index as usize].def;
        if def == kNoId {
            break;
        }
        let inst = &body.instructions[def as usize];
        let predicate = ComparePredicate(inst.sub);
        let conversion = ConvertOp(inst.sub);
        if inst.op == Opcode::Copy && IntegerOrPointer(body, inst.ops[0]) {
            value = inst.ops[0];
        } else if inst.op == Opcode::Convert
            && IntegerOrPointer(body, inst.ops[0])
            && (conversion == ConvertOp::ZExt
                || conversion == ConvertOp::SExt
                || conversion == ConvertOp::Trunc)
        {
            if conversion == ConvertOp::Trunc && integer_bits(inst.r#type.kind()) < *bits {
                *bits = integer_bits(inst.r#type.kind());
            }
            value = inst.ops[0];
        } else if inst.op == Opcode::Compare
            && (predicate == ComparePredicate::Eq || predicate == ComparePredicate::Ne)
            && (IsZero(body, inst.ops[0]) || IsZero(body, inst.ops[1]))
        {
            *expected = *expected == (predicate == ComparePredicate::Ne);
            *bits = 128;
            value = if IsZero(body, inst.ops[1]) {
                inst.ops[0]
            } else {
                inst.ops[1]
            };
        } else {
            break;
        }
    }
    value
}
fn TruthAt(constant: &Constant, bits: u32) -> bool {
    let low = if bits >= 64 {
        constant.bits.low
    } else {
        constant.bits.low & ((1u64 << bits) - 1)
    };
    let high = if bits >= 128 {
        constant.bits.high
    } else if bits > 64 {
        constant.bits.high & ((1u64 << (bits - 64)) - 1)
    } else {
        0
    };
    (low | high) != 0
}
fn DecidingBranch(
    body: &FunctionBody,
    cfg: &Cfg,
    mut from: BlockId,
    mut to: BlockId,
    target: &mut BlockId,
) -> BlockId {
    for step in 0..2 {
        let t = body.blocks[from as usize].last;
        if t == kNoId {
            return kNoId;
        }
        let term = &body.instructions[t as usize];
        if term.op == Opcode::Branch
            && term.ops[1].index != term.ops[2].index
            && (term.ops[1].index == to || term.ops[2].index == to)
        {
            *target = to;
            return from;
        }
        if step != 0 || term.op != Opcode::Jump || cfg.pred_count(from) != 1 {
            return kNoId;
        }
        to = from;
        from = cfg.pred.targets()[cfg.pred.offsets()[from as usize] as usize];
    }
    kNoId
}
pub static DROP_NULL_EDGES: PassFunction = PassFunction {
    run: drop_null_edges,
};
pub static PREDICT_CONSTANT_EDGES: PassFunction = PassFunction {
    run: predict_constant_edges,
};
pub fn drop_null_edges(c: &mut FunctionContext) -> Result<bool, BadAlloc> {
    // The CFG demand ends before the body is borrowed. Read-only helper
    // borrows end before edits; phi removal does not relocate instructions.
    crate::compat::cpp_try!(c.ensure_cfg_light());
    let mut changed = false;
    let mut dead = Vec::new();
    for bi in 0..c.body.layout.len() {
        let body = &*c.body;
        let cfg = &c.cfg;
        let block = body.layout[bi];
        let first = body.blocks[block as usize].first;
        let instructions = InstructionWindow::new(body);
        if !instructions
            .link(first)
            .is_some_and(|inst| inst.op == Opcode::Phi)
            || !cfg.reachable(block)
            || cfg.flags[block as usize] & BF_HANDLER != 0
        {
            continue;
        }
        dead.clear();
        let mut i = first;
        while let Some(inst) = instructions.link(i)
            && inst.op == Opcode::Phi
        {
            let phi = *inst;
            if !phi.r#type.is_pointer() || phi.extra_count < 4 {
                i = body.instructions[i as usize].next;
                continue;
            }
            let mut null = false;
            let mut required = false;
            for k in (0..phi.extra_count).step_by(2) {
                let pred = body.operands[(phi.extra_first + k) as usize].index;
                let mut zero = EMPTY;
                if pred == block
                    || !literal_constant(
                        body,
                        body.operands[(phi.extra_first + k + 1) as usize],
                        &mut zero,
                    )
                    || zero.kind != ValueKind::Integer
                    || (zero.bits.low | zero.bits.high) != 0
                {
                    continue;
                }
                if !null {
                    required =
                        requires_object_block(c.program(), body, block, Value::temp(phi.result));
                }
                null = true;
                if !required {
                    break;
                }
                let mut listed = false;
                for &d in &dead {
                    listed = listed || d == pred;
                }
                if !listed {
                    crate::compat::cpp_try!(vector::push(&mut dead, pred));
                }
            }
            i = body.instructions[i as usize].next;
        }
        for &pred in &dead {
            let body = &mut *c.body;
            let t = body.blocks[pred as usize].last;
            if t == kNoId || !c.cfg.reachable(pred) {
                continue;
            }
            {
                let term = &mut body.instructions[t as usize];
                if term.op == Opcode::Jump {
                    term.op = Opcode::Unreachable;
                } else if term.op == Opcode::Branch && term.ops[1].index != term.ops[2].index {
                    term.op = Opcode::Jump;
                    term.sub = 0;
                    term.flags = 0;
                    term.r#type = Type::scalar(TypeKind::Void);
                    term.ops[1] = if term.ops[1].index == block {
                        term.ops[2]
                    } else {
                        term.ops[1]
                    };
                } else {
                    continue;
                }
                term.ops[0] = if term.op == Opcode::Jump {
                    term.ops[1]
                } else {
                    Value::none()
                };
                term.ops[1] = Value::none();
                term.ops[2] = Value::none();
            }
            remove_phi_incoming(body, block, pred);
            changed = true;
        }
    }
    if changed {
        c.invalidate_cfg();
    }
    Ok(changed)
}
pub fn predict_constant_edges(c: &mut FunctionContext) -> Result<bool, BadAlloc> {
    // Only initialized branch subfields change after the CFG demand; copies
    // preserve reads across worklist pushes.
    let mut work = Vec::new();
    {
        let body = &*c.body;
        let instructions = InstructionWindow::new(body);
        for &b in &body.layout {
            let t = body.blocks[b as usize].last;
            if let Some(inst) = instructions.link(t)
                && inst.op == Opcode::Branch
                && BranchPrediction(inst.sub) != BranchPrediction::None
            {
                crate::compat::cpp_try!(vector::push(&mut work, b));
            }
        }
    }
    if work.is_empty() {
        return Ok(false);
    }
    crate::compat::cpp_try!(c.ensure_cfg_light());
    let cfg = &c.cfg;
    let body = &mut *c.body;
    let mut changed = false;
    while let Some(b) = work.pop() {
        let branch = body.instructions[body.blocks[b as usize].last as usize];
        let mut expected = BranchPrediction(branch.sub) == BranchPrediction::Likely;
        let mut bits = 128;
        let tested = TestedValue(body, branch.ops[0], &mut expected, &mut bits);
        let mut phi = body.blocks[b as usize].first;
        while phi != kNoId
            && body.instructions[phi as usize].op == Opcode::Phi
            && !(tested.is(ValueKind::Temp)
                && body.instructions[phi as usize].result == tested.index)
        {
            phi = body.instructions[phi as usize].next;
        }
        if phi == kNoId || body.instructions[phi as usize].op != Opcode::Phi || !cfg.reachable(b) {
            continue;
        }
        let mut k = 0;
        while k < body.instructions[phi as usize].extra_count {
            let at = body.instructions[phi as usize].extra_first + k;
            let mut constant = EMPTY;
            if !literal_constant(body, body.operands[(at + 1) as usize], &mut constant)
                || constant.kind != ValueKind::Integer
                || TruthAt(&constant, bits) == expected
            {
                k += 2;
                continue;
            }
            let mut target = kNoId;
            let from = DecidingBranch(body, cfg, body.operands[at as usize].index, b, &mut target);
            if from == kNoId {
                k += 2;
                continue;
            }
            let t = body.blocks[from as usize].last;
            if BranchPrediction(body.instructions[t as usize].sub) != BranchPrediction::None {
                k += 2;
                continue;
            }
            let decider = &mut body.instructions[t as usize];
            decider.sub = if decider.ops[1].index == target {
                BranchPrediction::Unlikely.0
            } else {
                BranchPrediction::Likely.0
            };
            crate::compat::cpp_try!(vector::push(&mut work, from));
            changed = true;
            k += 2;
        }
    }
    Ok(changed)
}
