//! Translation of dev/src/aarch64/narrow.cpp.
use super::aarch64_abi_cpp::memory_value;
use super::aarch64_selector_h::Selector;
use super::lowir_instruction_h::{Instruction, Value, kNoId};
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{
    BinaryOp, ConvertOp, Opcode, Type, TypeKind, UnaryOp, ValueKind, integer_bits, storage_bytes,
};
use crate::compat::{BadAlloc, sort, vector};

fn narrow(ty: Type) -> bool {
    matches!(integer_bits(ty.kind()), 8 | 16 | 32)
}

// Whether the subtraction begins a narrow range test, which reads a normalized operand.
fn range_test(body: &FunctionBody, sub: &Instruction) -> bool {
    let width = integer_bits(sub.r#type.kind());
    if (width != 8 && width != 16) || sub.ops[1].kind != ValueKind::Integer || sub.next == kNoId {
        return false;
    }
    let cmp = &body.instructions[sub.next as usize];
    cmp.op == Opcode::Compare
        && cmp.r#type == sub.r#type
        && cmp.ops[0] == Value::temp(sub.result)
        && cmp.ops[1].kind == ValueKind::Integer
        && cmp.next != kNoId
        && body.instructions[cmp.next as usize].op == Opcode::Branch
}

// Whether the selected instruction reads only the low bits in operand slot k.
fn low_bits(body: &FunctionBody, inst: &Instruction, k: u32, ty: Type) -> bool {
    let bits = integer_bits(ty.kind());
    match inst.op {
        Opcode::Binary => {
            if inst.r#type != ty || k > 1 {
                return false;
            }
            match BinaryOp(inst.sub) {
                BinaryOp::Sub => !range_test(body, inst),
                BinaryOp::Add | BinaryOp::Or | BinaryOp::Xor => true,
                BinaryOp::And => {
                    bits == 32 || inst.ops[(1 - k) as usize].kind == ValueKind::Integer
                }
                BinaryOp::Mul => bits == 32,
                BinaryOp::Shl | BinaryOp::UShr => {
                    bits == 32 || (k == 0 && inst.ops[1].kind == ValueKind::Integer)
                }
                BinaryOp::Shr | BinaryOp::Div | BinaryOp::UDiv | BinaryOp::Mod | BinaryOp::UMod => {
                    bits == 32
                }
                _ => false,
            }
        }
        Opcode::Compare => inst.r#type == ty && k <= 1 && bits == 32,
        Opcode::Select => {
            if bits != 32
                || memory_value(inst.r#type)
                || inst.ops[1].kind == ValueKind::Symbol
                || inst.ops[2].kind == ValueKind::Symbol
            {
                return false;
            }
            k == 0 || (inst.r#type == ty && k <= 2)
        }
        Opcode::Branch => k == 0 && bits == 32,
        Opcode::Index => {
            k == 1 && bits == 32 && (ty.kind() == TypeKind::I32 || storage_bytes(inst.r#type) <= 16)
        }
        Opcode::Unary => {
            inst.r#type == ty
                && k == 0
                && matches!(UnaryOp(inst.sub), UnaryOp::Neg | UnaryOp::BitNot)
        }
        Opcode::Store => inst.r#type == ty && k == 0,
        Opcode::Convert => {
            if k != 0 {
                return false;
            }
            if inst.sub == ConvertOp::Trunc.0 {
                return true;
            }
            let def = body.temps[inst.ops[0].index as usize].def;
            inst.sub == ConvertOp::SExt.0
                && (def == kNoId
                    || body.instructions[def as usize].op != Opcode::Convert
                    || body.instructions[def as usize].sub != ConvertOp::ZExt.0)
        }
        _ => false,
    }
}

pub fn loose_values(
    body: &FunctionBody,
    word_accesses: &[u8],
    before_allocation: bool,
) -> Result<Vec<u8>, BadAlloc> {
    let mut loose = Vec::new();
    crate::compat::cpp_try!(vector::resize(&mut loose, body.temps.len(), 0));
    let mut any = false;
    for (t, temp) in body.temps.iter().enumerate() {
        if narrow(temp.r#type) {
            loose[t] = 1;
            any = true;
        }
    }
    if !any {
        return Ok(loose);
    }
    let mut transfers = Vec::new();
    let mut strict = Vec::new();
    let mark = |loose: &mut [u8], strict: &mut Vec<u32>, t: u32| -> Result<(), BadAlloc> {
        if loose[t as usize] != 0 {
            loose[t as usize] = 0;
            crate::compat::cpp_try!(vector::push(strict, t));
        }
        Ok(())
    };
    for block in &body.blocks {
        let mut i = block.first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            let object_word = if before_allocation {
                inst.op == Opcode::Store
            } else {
                !word_accesses.is_empty() && word_accesses[i as usize] != 0
            };
            let transfer = inst.op == Opcode::Phi || inst.op == Opcode::Copy;
            let mut visit = {
                #[inline(always)]
                |v: Value, k| -> Result<(), BadAlloc> {
                    if v.kind != ValueKind::Temp || loose[v.index as usize] == 0 {
                        return Ok(());
                    }
                    if transfer
                        && inst.result != kNoId
                        && narrow(body.temps[inst.result as usize].r#type)
                        && integer_bits(body.temps[inst.result as usize].r#type.kind())
                            == integer_bits(body.temps[v.index as usize].r#type.kind())
                    {
                        crate::compat::cpp_try!(vector::push(
                            &mut transfers,
                            (inst.result, v.index)
                        ));
                    } else if object_word
                        || !low_bits(body, inst, k, body.temps[v.index as usize].r#type)
                    {
                        crate::compat::cpp_try!(mark(&mut loose, &mut strict, v.index));
                    }
                    Ok(())
                }
            };
            for k in 0..3 {
                crate::compat::cpp_try!(visit(inst.ops[k as usize], k));
            }
            for k in 0..inst.extra_count {
                crate::compat::cpp_try!(visit(
                    body.operands[inst.extra_first.wrapping_add(k) as usize],
                    3u32.wrapping_add(k),
                ));
            }
            i = inst.next;
        }
    }
    if transfers.is_empty() {
        return Ok(loose);
    }
    sort::sort(&mut transfers, |a, b| a < b);
    while let Some(t) = strict.pop() {
        let start = transfers.partition_point(|&copy| copy < (t, 0));
        for &(result, input) in &transfers[start..] {
            if result != t {
                break;
            }
            crate::compat::cpp_try!(mark(&mut loose, &mut strict, input));
        }
    }
    Ok(loose)
}

impl Selector<'_> {
    pub fn find_loose_values(&mut self) -> Result<(), BadAlloc> {
        self.loose_.clear();
        if self.level_ != 0 {
            self.loose_ =
                crate::compat::cpp_try!(loose_values(self.body_, &self.word_accesses_, false));
        }
        Ok(())
    }
}
