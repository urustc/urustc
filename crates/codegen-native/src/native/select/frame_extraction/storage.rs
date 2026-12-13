//! Translation of dev/src/native/select/frame_extraction.cpp.
use super::lowir_instruction_h::kNoId;
use super::lowir_types_h::TypeKind;
use super::mir_h::*;
use super::type_kinds_h::register_bytes;
use crate::compat::{BadAlloc, vector};
fn opcode(inst: &Inst) -> Op {
    inst.opcode()
}
pub fn has_direct_frame_read(function: &Function) -> bool {
    for inst in &function.insts {
        if inst.flags & MF_VOLATILE.0 != 0 || !matches!(opcode(inst), Op::Load | Op::Cmp | Op::Test)
        {
            continue;
        }
        for k in 0..inst.nops as usize {
            let operand = &inst.ops[k];
            if operand.kind == OperandKind::Mem
                && operand.reg == kFrame
                && operand.index == kNoReg
                && operand.symbol == kNoId
            {
                return true;
            }
        }
    }
    false
}
pub fn extract_integer_carrier(
    inst: &mut Inst,
    i: u32,
    mut holder: Reg,
    shift: u32,
    extractions: &mut Vec<(u32, Inst)>,
) -> Result<bool, BadAlloc> {
    let typ = inst.r#type;
    if !matches!(
        typ,
        TypeKind::I1
            | TypeKind::I8
            | TypeKind::U8
            | TypeKind::I16
            | TypeKind::U16
            | TypeKind::I32
            | TypeKind::U32
    ) {
        return Ok(false);
    }
    let bytes = register_bytes(typ);
    let dst = inst.ops[0].reg;
    let sign = matches!(typ, TypeKind::I8 | TypeKind::I16 | TypeKind::I32);
    if shift != 0 {
        let mut copy = *inst;
        copy.op = Op::Mov;
        copy.r#type = TypeKind::Void;
        copy.ops[1] = Operand::make_reg(holder);
        if dst != holder {
            crate::compat::cpp_try!(vector::push(extractions, (i, copy)));
        }
        inst.op = if sign && shift + bytes * 8 == 64 {
            Op::Sar
        } else {
            Op::Shr
        };
        inst.r#type = TypeKind::I64;
        inst.ops[1] = Operand::make_imm(shift as i64, 0);
        if shift + bytes * 8 == 64 {
            return Ok(true);
        }
        crate::compat::cpp_try!(vector::push(extractions, (i, *inst)));
        holder = dst;
    }
    inst.op = if sign { Op::Sext } else { Op::Zext };
    inst.r#type = if typ == TypeKind::I1 {
        TypeKind::U8
    } else {
        typ
    };
    inst.ops[1] = Operand::make_reg(holder);
    Ok(true)
}
pub fn insert_frame_extractions(
    function: &mut Function,
    extractions: &mut [(u32, Inst)],
) -> Result<(), BadAlloc> {
    if extractions.is_empty() {
        return Ok(());
    }
    let mut insts = Vec::new();
    crate::compat::cpp_try!(vector::reserve(
        &mut insts,
        function.insts.len() + extractions.len()
    ));
    let mut offsets = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut offsets, function.insts.len() + 1, 0u32));
    let mut next = 0;
    for (i, offset_entry) in offsets[..function.insts.len()].iter_mut().enumerate() {
        *offset_entry = insts.len() as u32;
        while next < extractions.len() && extractions[next].0 == i as u32 {
            crate::compat::cpp_try!(vector::push(&mut insts, extractions[next].1));
            next += 1;
        }
        crate::compat::cpp_try!(vector::push(&mut insts, function.insts[i]));
    }
    *offsets.last_mut().unwrap() = insts.len() as u32;
    for block in &mut function.blocks {
        let past = offsets[(block.first + block.count) as usize];
        block.first = offsets[block.first as usize];
        block.count = past - block.first;
    }
    vector::swap(&mut function.insts, &mut insts);
    Ok(())
}
pub fn frame_storage_elision_allowed(function: &Function) -> bool {
    function.preserve_mask == 0
        && function.stack_size != 0
        && function.scratch_bytes == 0
        && !function.variadic
        && !function.eh_records_pushed
        && function.eh.landings.is_empty()
        && function.debug_slots.is_empty()
        && function.aligned_base == 0
}
pub fn removable_frame_storage(function: &Function, dead_stores: bool) -> bool {
    if !frame_storage_elision_allowed(function) {
        return false;
    }
    for inst in &function.insts {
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
            | Op::Bswap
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
            | Op::Cqo
            | Op::Idiv
            | Op::Div
            | Op::Jcc
            | Op::Jmp
            | Op::CopyBytes
            | Op::ZeroBytes
            | Op::Ret
            | Op::FMov
            | Op::FAdd
            | Op::FSub
            | Op::FMul
            | Op::FDiv
            | Op::FNeg
            | Op::FAbs
            | Op::FCmp
            | Op::FSetcc
            | Op::Convert
            | Op::JumpTable
            | Op::MulWide
            | Op::ImulWide
            | Op::Trap => {}
            Op::Nop => continue,
            _ => return false,
        }
        let dst = &inst.ops[0];
        if dead_stores
            && opcode(inst) == Op::Store
            && inst.flags & MF_VOLATILE.0 == 0
            && dst.kind == OperandKind::Mem
            && dst.reg == kFrame
            && dst.index == kNoReg
            && dst.symbol == kNoId
            && dst.disp < 0
            && -(dst.disp as i64) <= function.stack_size as i64
            && dst.disp as i64 + register_bytes(inst.r#type) as i64 <= 0
        {
            continue;
        }
        for k in 0..inst.nops as usize {
            let operand = &inst.ops[k];
            if (operand.kind == OperandKind::Mem
                && (operand.reg == kFrame || operand.index == kFrame || operand.reg == RSP))
                || operand.uses_reg(RSP)
                || operand.uses_reg(RBP)
            {
                return false;
            }
        }
    }
    true
}
