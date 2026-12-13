//! Translation of dev/src/native/object/function_census.cpp.
use super::lowir_program_h::Program;
use super::mir_h::*;
use super::selector_h::SelectStats;
use crate::compat::bit_vector::BitVector;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::{decimal, sort_move, vector};

fn frame_operand(operand: &Operand) -> bool {
    operand.kind == OperandKind::Mem
        && operand.reg == kFrame
        && operand.symbol == super::lowir_instruction_h::kNoId
}
fn unconditional(inst: &Inst) -> bool {
    match inst.opcode() {
        Op::Jmp
        | Op::Ret
        | Op::FRet
        | Op::TailJump
        | Op::JumpTable
        | Op::WideCmpBranch
        | Op::Throw
        | Op::Resume
        | Op::Exit
        | Op::Trap => true,
        Op::Call => inst.flags & MF_NORETURN.0 != 0,
        _ => false,
    }
}
fn add_successor(successors: &mut Vec<u32>, block: u32) -> Result<(), StringError> {
    if !successors.contains(&block) {
        crate::compat::cpp_try!(vector::push(successors, block));
    }
    Ok(())
}
fn block_successors(
    f: &Function,
    block: u32,
    successors: &mut Vec<u32>,
) -> Result<(), StringError> {
    let count = f.blocks.len() as u32;
    let b = &f.blocks[block as usize];
    let mut falls_through = true;
    let mut i = b.first;
    while i < b.first.wrapping_add(b.count) {
        let inst = &f.insts[i as usize];
        let op = inst.opcode();
        if op == Op::JumpTable {
            let mut k = inst.aux;
            while k < inst.aux.wrapping_add(inst.aux2) {
                crate::compat::cpp_try!(add_successor(successors, f.jump_targets[k as usize],));
                k = k.wrapping_add(1);
            }
        } else if op == Op::Jcc || op == Op::Jmp || op == Op::EhPush || op == Op::WideCmpBranch {
            for k in 0..inst.nops as usize {
                if inst.ops[k].kind == OperandKind::Label && inst.ops[k].symbol < count {
                    crate::compat::cpp_try!(add_successor(successors, inst.ops[k].symbol));
                }
            }
            if op == Op::WideCmpBranch && inst.aux < count {
                crate::compat::cpp_try!(add_successor(successors, inst.aux));
            }
        }
        falls_through = falls_through && !unconditional(inst);
        i = i.wrapping_add(1);
    }
    if falls_through && block.wrapping_add(1) < count {
        crate::compat::cpp_try!(add_successor(successors, block.wrapping_add(1)));
    }
    Ok(())
}
fn reaches_without(
    successors: &[Vec<u32>],
    target: u32,
    omitted: u32,
) -> Result<bool, StringError> {
    if successors.is_empty() || omitted == 0 {
        return Ok(false);
    }
    let mut seen = BitVector::new();
    crate::compat::cpp_try!(seen.resize(successors.len(), false));
    let mut work = Vec::new();
    crate::compat::cpp_try!(vector::resize(&mut work, 1, 0));
    seen.set(0, true);
    while !work.is_empty() {
        let block = *work.last().unwrap();
        work.pop();
        if block == target {
            return Ok(true);
        }
        for &next in &successors[block as usize] {
            if next == omitted || seen.get(next as usize) {
                continue;
            }
            seen.set(next as usize, true);
            crate::compat::cpp_try!(vector::push(&mut work, next));
        }
    }
    Ok(false)
}
struct Loop {
    header: u32,
    members: BitVector,
}
impl Default for Loop {
    fn default() -> Self {
        Self {
            header: 0,
            members: BitVector::new(),
        }
    }
}
fn field(line: &mut ByteString, name: &[u8], value: u64) -> Result<(), StringError> {
    crate::compat::cpp_try!(line.push_back(b' '));
    crate::compat::cpp_try!(line.append(name));
    crate::compat::cpp_try!(line.push_back(b'='));
    crate::compat::cpp_try!(
        line.append(crate::compat::cpp_try!(decimal::unsigned(value)).as_bytes())
    );
    Ok(())
}
fn append_loops(
    program: &Program,
    f: &Function,
    symbol: &ByteString,
    lines: &mut Vec<ByteString>,
) -> Result<(), StringError> {
    let count = f.blocks.len() as u32;
    let mut successors = Vec::new();
    crate::compat::cpp_try!(vector::resize_default(&mut successors, count as usize));
    let mut predecessors = Vec::new();
    crate::compat::cpp_try!(vector::resize_default(&mut predecessors, count as usize));
    for b in 0..count {
        crate::compat::cpp_try!(block_successors(f, b, &mut successors[b as usize]));
        for &next in &successors[b as usize] {
            crate::compat::cpp_try!(vector::push(&mut predecessors[next as usize], b));
        }
    }
    let mut reachable = BitVector::new();
    crate::compat::cpp_try!(reachable.resize(count as usize, false));
    let mut work = Vec::new();
    if count != 0 {
        reachable.set(0, true);
        crate::compat::cpp_try!(vector::push(&mut work, 0));
    }
    while !work.is_empty() {
        let b = *work.last().unwrap();
        work.pop();
        for &next in &successors[b as usize] {
            if !reachable.get(next as usize) {
                reachable.set(next as usize, true);
                crate::compat::cpp_try!(vector::push(&mut work, next));
            }
        }
    }
    let mut loops: Vec<Loop> = Vec::new();
    for latch in 0..count {
        if !reachable.get(latch as usize) {
            continue;
        }
        for &header in &successors[latch as usize] {
            if header != latch
                && crate::compat::cpp_try!(reaches_without(&successors, latch, header))
            {
                continue;
            }
            let mut r#loop = 0;
            while r#loop < loops.len() && loops[r#loop].header != header {
                r#loop += 1;
            }
            if r#loop == loops.len() {
                let mut members = BitVector::new();
                crate::compat::cpp_try!(members.resize(count as usize, false));
                crate::compat::cpp_try!(vector::push(&mut loops, Loop { header, members },));
            }
            let members = &mut loops[r#loop].members;
            members.set(header as usize, true);
            if !members.get(latch as usize) {
                members.set(latch as usize, true);
                if latch != header {
                    crate::compat::cpp_try!(vector::push(&mut work, latch));
                }
            }
            while !work.is_empty() {
                let b = *work.last().unwrap();
                work.pop();
                for &previous in &predecessors[b as usize] {
                    if members.get(previous as usize) {
                        continue;
                    }
                    members.set(previous as usize, true);
                    crate::compat::cpp_try!(vector::push(&mut work, previous));
                }
            }
        }
    }
    sort_move::sort(&mut loops, |a, b| a.header < b.header);
    let callee_saved = f.preserve_mask.count_ones();
    for r#loop in 0..loops.len() {
        let members = &loops[r#loop].members;
        let (mut blocks, mut instructions, mut calls, mut eh, mut frame_operands) =
            (0u64, 0u64, 0u64, 0u64, 0u64);
        for b in 0..count {
            if !members.get(b as usize) {
                continue;
            }
            blocks = blocks.wrapping_add(1);
            let mut i = f.blocks[b as usize].first;
            while i < f.blocks[b as usize]
                .first
                .wrapping_add(f.blocks[b as usize].count)
            {
                let inst = &f.insts[i as usize];
                let op = inst.opcode();
                if op == Op::Nop {
                    i = i.wrapping_add(1);
                    continue;
                }
                instructions = instructions.wrapping_add(1);
                if op == Op::Call || op == Op::TailJump {
                    calls = calls.wrapping_add(1);
                }
                if (op >= Op::EhPush && op <= Op::CatchAll) || inst.eh != 0 {
                    eh = eh.wrapping_add(1);
                }
                for k in 0..inst.nops as usize {
                    frame_operands =
                        frame_operands.wrapping_add(frame_operand(&inst.ops[k]) as u64);
                }
                i = i.wrapping_add(1);
            }
        }
        let mut depth = 0u64;
        for (outer, loop_entry) in loops.iter().enumerate() {
            if outer == r#loop {
                continue;
            }
            let (mut contains, mut larger) = (true, false);
            for b in 0..count as usize {
                contains = contains && (!members.get(b) || loop_entry.members.get(b));
                larger = larger || (loop_entry.members.get(b) && !members.get(b));
            }
            depth = depth.wrapping_add((contains && larger) as u64);
        }
        let header = loops[r#loop].header;
        let name = f.blocks[header as usize].name;
        let mut line = {
            let label = if name != 0 {
                crate::compat::cpp_try!(ByteString::from_bytes(
                    program.spelling_cstr(name).to_bytes()
                ))
            } else {
                let mut text = crate::compat::cpp_try!(decimal::unsigned(header as u64));
                crate::compat::cpp_try!(text.insert_prefix(b"block_"));
                text
            };
            let mut line = crate::compat::cpp_try!(ByteString::concat(
                b"loop_census symbol=",
                symbol.as_bytes(),
            ));
            crate::compat::cpp_try!(line.append(b" header_label="));
            crate::compat::cpp_try!(line.append(label.as_bytes()));
            line
        };
        crate::compat::cpp_try!(field(&mut line, b"header", header as u64));
        crate::compat::cpp_try!(field(&mut line, b"blocks", blocks));
        crate::compat::cpp_try!(field(&mut line, b"mir", instructions));
        crate::compat::cpp_try!(field(&mut line, b"calls", calls));
        crate::compat::cpp_try!(field(&mut line, b"eh", eh));
        crate::compat::cpp_try!(field(&mut line, b"depth", depth));
        crate::compat::cpp_try!(field(&mut line, b"frame_operands", frame_operands));
        crate::compat::cpp_try!(field(&mut line, b"frame_bindings", f.bindings.len() as u64,));
        crate::compat::cpp_try!(field(&mut line, b"callee_saved", callee_saved as u64));
        crate::compat::cpp_try!(vector::push_string_copy(lines, &line));
    }
    Ok(())
}
#[cfg(not(feature = "telemetry-off"))]
pub fn append_function_census(
    program: &Program,
    mir: &Function,
    before: &SelectStats,
    after: &SelectStats,
    lines: &mut Vec<ByteString>,
) -> Result<(), StringError> {
    let (mut loads, mut stores, mut copies) = (0u64, 0u64, 0u64);
    for block in &mir.blocks {
        let mut i = block.first;
        while i < block.first.wrapping_add(block.count) {
            let inst = &mir.insts[i as usize];
            let op = inst.opcode();
            let r#move = op == Op::Mov || op == Op::FMov;
            if (op == Op::Load || op == Op::FMov)
                && inst.ops[0].is_reg()
                && frame_operand(&inst.ops[1])
            {
                loads = loads.wrapping_add(1);
            } else if (op == Op::Store || op == Op::FMov) && frame_operand(&inst.ops[0]) {
                stores = stores.wrapping_add(1);
            } else if r#move
                && inst.ops[0].is_reg()
                && inst.ops[1].is_reg()
                && inst.ops[0].reg != inst.ops[1].reg
            {
                copies = copies.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    let symbol = crate::compat::cpp_try!(ByteString::from_bytes(
        program
            .spelling_cstr(program.symbols[mir.symbol as usize].name)
            .to_bytes(),
    ));
    let mut line = crate::compat::cpp_try!(ByteString::concat(
        b"function_census symbol=",
        symbol.as_bytes(),
    ));
    crate::compat::cpp_try!(field(
        &mut line,
        b"mir",
        after.mir_instructions.wrapping_sub(before.mir_instructions),
    ));
    crate::compat::cpp_try!(field(&mut line, b"mov_loads", loads));
    crate::compat::cpp_try!(field(&mut line, b"mov_stores", stores));
    crate::compat::cpp_try!(field(&mut line, b"mov_copies", copies));
    crate::compat::cpp_try!(field(
        &mut line,
        b"planned",
        after.global_registers.wrapping_sub(before.global_registers),
    ));
    crate::compat::cpp_try!(field(
        &mut line,
        b"grants",
        after.register_grants.wrapping_sub(before.register_grants),
    ));
    crate::compat::cpp_try!(field(
        &mut line,
        b"releases",
        after
            .register_releases
            .wrapping_sub(before.register_releases),
    ));
    crate::compat::cpp_try!(field(
        &mut line,
        b"spills",
        after.spills.wrapping_sub(before.spills),
    ));
    crate::compat::cpp_try!(field(
        &mut line,
        b"liveness_fallbacks",
        after.hull_fallbacks.wrapping_sub(before.hull_fallbacks),
    ));
    crate::compat::cpp_try!(field(
        &mut line,
        b"frame_homes",
        after.homes.wrapping_sub(before.homes),
    ));
    crate::compat::cpp_try!(field(
        &mut line,
        b"grant_busy",
        after.grant_busy.wrapping_sub(before.grant_busy),
    ));
    crate::compat::cpp_try!(field(
        &mut line,
        b"grant_busy_parameters",
        after
            .grant_busy_parameters
            .wrapping_sub(before.grant_busy_parameters),
    ));
    crate::compat::cpp_try!(field(
        &mut line,
        b"grant_busy_values",
        after
            .grant_busy_values
            .wrapping_sub(before.grant_busy_values),
    ));
    crate::compat::cpp_try!(field(
        &mut line,
        b"defined_in_plan",
        after.defined_in_plan.wrapping_sub(before.defined_in_plan),
    ));
    crate::compat::cpp_try!(field(
        &mut line,
        b"defined_frame",
        after.defined_frame.wrapping_sub(before.defined_frame),
    ));
    crate::compat::cpp_try!(field(
        &mut line,
        b"defined_other_register",
        after
            .defined_other_register
            .wrapping_sub(before.defined_other_register),
    ));
    crate::compat::cpp_try!(vector::push_string_copy(lines, &line));
    append_loops(program, mir, &symbol, lines)
}
// The source telemetry-off body reads no input, allocates nothing and does
// not demand initialized opcodes, symbols or names.
#[cfg(feature = "telemetry-off")]
pub fn append_function_census_disabled(
    _program: &Program,
    _mir: &Function,
    _before: &SelectStats,
    _after: &SelectStats,
    _lines: &mut Vec<ByteString>,
) -> Result<(), StringError> {
    Ok(())
}
