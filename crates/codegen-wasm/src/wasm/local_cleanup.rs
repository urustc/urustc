//! Translation of dev/src/wasm/local_cleanup.cpp.

use super::{
    wasm_local_lifetimes_h::reuse_locals,
    wasm_mir_h::{Function, Op},
};
use crate::compat::{BadAlloc, vector};

fn local_operation(op: Op) -> bool {
    op == Op::LocalGet || op == Op::LocalSet || op == Op::LocalTee
}

fn count_reads(function: &Function, reads: &mut Vec<u32>) -> Result<(), BadAlloc> {
    vector::assign(reads, function.locals.len(), 0)?;
    for inst in &function.instructions {
        if inst.op == Op::LocalGet {
            let read = &mut reads[function.operands[inst.operands.first as usize] as usize];
            *read = read.wrapping_add(1);
        }
    }
    Ok(())
}

fn value_inputs(op: Op) -> i32 {
    let code = op.0;
    if op == Op::LocalGet || op == Op::I32Const || op == Op::I64Const {
        return 0;
    }
    if op == Op::I32Eqz
        || op == Op::I64Eqz
        || (0x67..=0x69).contains(&code)
        || (0x79..=0x7b).contains(&code)
        || op == Op::I32WrapI64
        || op == Op::I64ExtendI32S
        || op == Op::I64ExtendI32U
        || (0xc0..=0xc4).contains(&code)
    {
        return 1;
    }
    if (0x46..=0x4f).contains(&code)
        || (0x51..=0x5a).contains(&code)
        || (0x6a..=0x6c).contains(&code)
        || (0x71..=0x78).contains(&code)
        || (0x7c..=0x7e).contains(&code)
        || (0x83..=0x8a).contains(&code)
    {
        return 2;
    }
    -1
}

fn unread_value(
    function: &Function,
    end: usize,
    relocated: &mut [u8],
    reads: &mut [u32],
    stored: &mut bool,
) -> usize {
    let mut need = 1usize;
    let mut at = end;
    *stored = false;
    while need != 0 && at != 0 && !*stored {
        let op = function.instructions[at - 1].op;
        *stored = op == Op::LocalTee && need == 1 && at != end;
        if *stored {
            break;
        }
        let inputs = value_inputs(op);
        if inputs < 0 {
            return end;
        }
        need = need.wrapping_add(inputs as usize);
        need -= 1;
        at -= 1;
    }
    if need != 0 && !*stored {
        return end;
    }
    for i in at..end {
        let inst = &function.instructions[i];
        let first = inst.operands.first as usize;
        if inst.op == Op::LocalGet {
            let read = &mut reads[function.operands[first] as usize];
            *read = read.wrapping_sub(1);
        } else if inst.operands.count != 0 && relocated[first] != 0 {
            relocated[first] = 2;
        }
    }
    at
}

const kStackifyWindow: usize = 24;

fn find_local_store(function: &Function, local: u64, end: usize, limit: usize) -> usize {
    for i in (limit..end).rev() {
        let inst = &function.instructions[i];
        if inst.op == Op::LocalSet && function.operands[inst.operands.first as usize] == local {
            return i;
        }
        if inst.op != Op::LocalSet && value_inputs(inst.op) < 0 {
            break;
        }
    }
    end
}

fn overwritten(function: &Function, local: u64, begin: usize, end: usize) -> bool {
    for i in begin..end {
        let inst = &function.instructions[i];
        if inst.op == Op::LocalSet && function.operands[inst.operands.first as usize] == local {
            return true;
        }
    }
    false
}

fn stackifiable_value(
    function: &Function,
    relocated: &[u8],
    store: usize,
    end: usize,
    limit: usize,
) -> usize {
    let mut need = 1usize;
    for start in (limit..store).rev() {
        let inst = &function.instructions[start];
        let inputs = value_inputs(inst.op);
        let first = inst.operands.first as usize;
        if inputs < 0 || (inst.operands.count != 0 && relocated[first] != 0) {
            break;
        }
        if inst.op == Op::LocalGet && overwritten(function, function.operands[first], store, end) {
            break;
        }
        need = need.wrapping_add(inputs as usize).wrapping_sub(1);
        if need == 0 {
            return start;
        }
    }
    store
}

fn stackify_pure_values(function: &mut Function, reads: &[u32], relocated: &[u8]) {
    let mut kept = 0usize;
    for i in 0..function.instructions.len() {
        let inst = function.instructions[i];
        if inst.op == Op::LocalGet {
            let local = function.operands[inst.operands.first as usize];
            if reads[local as usize] == 1 {
                let limit = kept.saturating_sub(kStackifyWindow);
                let store = find_local_store(function, local, kept, limit);
                if store != kept {
                    let start = stackifiable_value(function, relocated, store, kept, limit);
                    if start != store {
                        function.instructions[start..kept].rotate_left(store + 1 - start);
                        kept -= 1;
                        continue;
                    }
                }
            }
        }
        function.instructions[kept] = inst;
        kept += 1;
    }
    function.instructions.truncate(kept);
}

fn inverse_comparison(op: Op) -> Op {
    const INVERSE: [u16; 10] = [1, 0, 8, 9, 6, 7, 4, 5, 2, 3];
    let code = op.0;
    if !(0x46..=0x5a).contains(&code) || code == 0x50 {
        return Op::Nop;
    }
    let base = if code > 0x50 { 0x51 } else { 0x46 };
    Op(base + INVERSE[(code - base) as usize])
}

fn leaves_truth(op: Op) -> bool {
    let code = op.0;
    (0x45..=0x66).contains(&code)
}

fn fold_truth_tests(function: &mut Function) {
    let mut kept = 0;
    for i in 0..function.instructions.len() {
        let inst = function.instructions[i];
        let last = if kept != 0 {
            function.instructions[kept - 1].op
        } else {
            Op::Nop
        };
        if inst.op == Op::I64Eqz && last == Op::I64ExtendI32U {
            function.instructions[kept - 1].op = Op::I32Eqz;
            continue;
        }
        if inst.op == Op::I32WrapI64 && (last == Op::I64ExtendI32U || last == Op::I64ExtendI32S) {
            kept -= 1;
            continue;
        }
        if inst.op == Op::I32Eqz && inverse_comparison(last) != Op::Nop {
            function.instructions[kept - 1].op = inverse_comparison(last);
            continue;
        }
        if inst.op == Op::I32Eqz
            && last == Op::I32Eqz
            && kept >= 2
            && leaves_truth(function.instructions[kept - 2].op)
        {
            kept -= 1;
            continue;
        }
        if (inst.op == Op::If || inst.op == Op::BrIf || inst.op == Op::Select)
            && kept >= 2
            && last == Op::I32Eqz
            && function.instructions[kept - 2].op == Op::I32Eqz
        {
            kept -= 2;
        }
        function.instructions[kept] = inst;
        kept += 1;
    }
    function.instructions.truncate(kept);
}

fn drop_branches_to_next(function: &mut Function) -> Result<(), BadAlloc> {
    let mut open = Vec::new();
    let mut kept = 0;
    for i in 0..function.instructions.len() {
        let inst = function.instructions[i];
        if inst.op == Op::Block
            || inst.op == Op::Loop
            || inst.op == Op::If
            || inst.op == Op::TryTable
        {
            vector::push(&mut open, inst.op)?;
        } else if inst.op == Op::End && !open.is_empty() {
            open.pop();
        } else if inst.op == Op::Br
            && function.operands[inst.operands.first as usize] == 0
            && !open.is_empty()
            && (open.last() == Some(&Op::Block) || open.last() == Some(&Op::If))
            && i + 1 < function.instructions.len()
            && function.instructions[i + 1].op == Op::End
        {
            continue;
        }
        function.instructions[kept] = inst;
        kept += 1;
    }
    function.instructions.truncate(kept);
    Ok(())
}

pub fn cleanup_locals(
    function: &mut Function,
    optimize: bool,
    minimize_size: bool,
) -> Result<(), BadAlloc> {
    let mut uses = Vec::new();
    if optimize {
        let mut relocated = Vec::new();
        vector::assign(&mut relocated, function.operands.len() + 1, 0)?;
        for relocation in &function.relocations {
            relocated[relocation.offset as usize] = 1;
        }
        count_reads(function, &mut uses)?;
        if minimize_size {
            stackify_pure_values(function, &uses, &relocated);
            count_reads(function, &mut uses)?;
        }
        let mut kept = 0;
        let mut i = 0;
        while i < function.instructions.len() {
            let mut inst = function.instructions[i];
            if inst.op == Op::LocalSet && i + 1 < function.instructions.len() {
                let next = &function.instructions[i + 1];
                let id = function.operands[inst.operands.first as usize];
                if next.op == Op::LocalGet && function.operands[next.operands.first as usize] == id
                {
                    i += 1;
                    if uses[id as usize] == 1 {
                        i += 1;
                        continue;
                    }
                    inst.op = Op::LocalTee;
                }
            }
            function.instructions[kept] = inst;
            kept += 1;
            i += 1;
        }
        function.instructions.truncate(kept);
        fold_truth_tests(function);
        drop_branches_to_next(function)?;
        count_reads(function, &mut uses)?;
        let mut again = true;
        while again {
            again = false;
            kept = 0;
            for i in 0..function.instructions.len() {
                let mut inst = function.instructions[i];
                if (inst.op == Op::LocalSet || inst.op == Op::LocalTee)
                    && uses[function.operands[inst.operands.first as usize] as usize] == 0
                {
                    if inst.op == Op::LocalTee {
                        continue;
                    }
                    let mut stored = false;
                    let begin =
                        unread_value(function, kept, &mut relocated, &mut uses, &mut stored);
                    if begin != kept {
                        kept = begin;
                        if stored {
                            function.instructions[kept - 1].op = Op::LocalSet;
                        }
                        again = true;
                        continue;
                    }
                    if kept != 0 && function.instructions[kept - 1].op == Op::LocalTee {
                        function.instructions[kept - 1].op = Op::LocalSet;
                        continue;
                    }
                    inst.op = Op::Drop;
                    inst.operands.count = 0;
                }
                function.instructions[kept] = inst;
                kept += 1;
            }
            function.instructions.truncate(kept);
        }
        let mut named = 0;
        for i in 0..function.relocations.len() {
            let relocation = function.relocations[i];
            if relocated[relocation.offset as usize] != 2 {
                function.relocations[named] = relocation;
                named += 1;
            }
        }
        function.relocations.truncate(named);
    }
    vector::assign(&mut uses, function.locals.len(), 0)?;
    for inst in &function.instructions {
        if local_operation(inst.op) {
            uses[function.operands[inst.operands.first as usize] as usize] = 1;
        }
    }
    let mut next = function.parameter_count;
    for (i, use_entry) in uses[..function.locals.len()].iter_mut().enumerate() {
        if i < function.parameter_count as usize {
            *use_entry = i as u32;
        } else if *use_entry != 0 {
            *use_entry = next;
            function.locals[next as usize] = function.locals[i];
            next = next.wrapping_add(1);
        }
    }
    function.locals.truncate(next as usize);
    for inst in &function.instructions {
        if local_operation(inst.op) {
            let operand = &mut function.operands[inst.operands.first as usize];
            *operand = uses[*operand as usize].into();
        }
    }
    if optimize {
        reuse_locals(function)?;
    }
    Ok(())
}
