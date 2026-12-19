use super::block_placement_h::reorder_blocks;
use super::lowir_types_h::TypeKind;
use super::mir_h::*;
use crate::compat::{BadAlloc, vector};

// All uses are dominated by narrow_variable_divides' initialized MIR contract.
fn divide_scratch(inst: &Inst) -> Reg {
    let op = inst.opcode();
    if (op != Op::Div && op != Op::Idiv) || inst.r#type != TypeKind::I64 || inst.nops != 1 {
        return kNoReg;
    }
    let divisor = &inst.ops[0];
    if divisor.kind != OperandKind::Reg && divisor.kind != OperandKind::Mem {
        return kNoReg;
    }
    for scratch in [R10, R11] {
        if !divisor.uses_reg(scratch) {
            return scratch;
        }
    }
    kNoReg
}

fn operation(op: Op, r#type: TypeKind, a: Operand, b: Operand) -> Inst {
    let defaults = Inst::default();
    let mut inst = Inst {
        op,
        r#type,
        nops: if b.kind == OperandKind::None { 1 } else { 2 },
        ..defaults
    };
    inst.ops[0] = a;
    inst.ops[1] = b;
    inst
}

pub fn narrow_variable_divides(function: &mut Function) -> Result<(), BadAlloc> {
    let mut candidate = false;
    for inst in &function.insts {
        candidate = candidate || divide_scratch(inst) != kNoReg;
    }
    if !candidate {
        return Ok(());
    }
    let mut original = Vec::new();
    std::mem::swap(&mut original, &mut function.insts);
    let count = function.blocks.len() as u32;
    let mut order = Vec::new();
    crate::compat::cpp_try!(vector::reserve(&mut order, count as usize));
    crate::compat::cpp_try!(vector::reserve(&mut function.insts, original.len()));
    for b in 0..count {
        let block = function.blocks[b as usize];
        let mut current = b;
        function.blocks[current as usize].first = function.insts.len() as u32;
        crate::compat::cpp_try!(vector::push(&mut order, current));
        for i in block.first..block.first + block.count {
            let divide = original[i as usize];
            let scratch = divide_scratch(&divide);
            if scratch == kNoReg {
                crate::compat::cpp_try!(vector::push(&mut function.insts, divide));
                continue;
            }
            let fast = function.blocks.len() as u32;
            let slow = fast + 1;
            let join = fast + 2;
            let mut added = block;
            added.name = 0;
            added.edge_from = 0;
            added.edge_to = 0;
            added.landing = false;
            added.fallen_into = false;
            let past = function.blocks.len();
            crate::compat::cpp_try!(vector::insert_fill(&mut function.blocks, past, 3, added));
            // Rust makes the two mutable lambda captures explicit arguments.
            // They still observe the same growing owners in source call order.
            let emit = |function: &mut Function, mut inst: Inst| -> Result<(), BadAlloc> {
                inst.location = divide.location;
                vector::push(&mut function.insts, inst)
            };
            let begin = |function: &mut Function,
                         current: &mut u32,
                         order: &mut Vec<u32>,
                         next: u32|
             -> Result<(), BadAlloc> {
                function.blocks[*current as usize].count =
                    function.insts.len() as u32 - function.blocks[*current as usize].first;
                *current = next;
                function.blocks[*current as usize].first = function.insts.len() as u32;
                vector::push(order, *current)
            };
            let work = Operand::make_reg(scratch);
            crate::compat::cpp_try!(emit(
                function,
                operation(Op::Mov, TypeKind::I64, work, Operand::make_reg(RAX))
            ));
            crate::compat::cpp_try!(emit(
                function,
                operation(Op::Or, TypeKind::I64, work, divide.ops[0])
            ));
            crate::compat::cpp_try!(emit(
                function,
                operation(Op::Shr, TypeKind::I64, work, Operand::make_imm(32, 0))
            ));
            let mut branch = operation(
                Op::Jcc,
                TypeKind::Void,
                Operand::make_label(slow),
                Operand::default(),
            );
            branch.sub = CC_NE.0;
            branch.aux = 1;
            crate::compat::cpp_try!(emit(function, branch));
            crate::compat::cpp_try!(emit(
                function,
                operation(
                    Op::Jmp,
                    TypeKind::Void,
                    Operand::make_label(fast),
                    Operand::default()
                )
            ));
            crate::compat::cpp_try!(begin(function, &mut current, &mut order, fast));
            let mut word = divide;
            word.op = Op::Div;
            word.r#type = TypeKind::I32;
            crate::compat::cpp_try!(emit(function, word));
            crate::compat::cpp_try!(emit(
                function,
                operation(
                    Op::Jmp,
                    TypeKind::Void,
                    Operand::make_label(join),
                    Operand::default()
                )
            ));
            crate::compat::cpp_try!(begin(function, &mut current, &mut order, slow));
            crate::compat::cpp_try!(emit(function, divide));
            crate::compat::cpp_try!(emit(
                function,
                operation(
                    Op::Jmp,
                    TypeKind::Void,
                    Operand::make_label(join),
                    Operand::default()
                )
            ));
            crate::compat::cpp_try!(begin(function, &mut current, &mut order, join));
        }
        function.blocks[current as usize].count =
            function.insts.len() as u32 - function.blocks[current as usize].first;
    }
    crate::compat::cpp_try!(reorder_blocks(function, &order));
    function.placement_valid = false;
    function.cold_split_block = crate::lowir_instruction_h::kNoId;
    Ok(())
}
