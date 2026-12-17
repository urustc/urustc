use super::lowir_instruction_h::kNoId;
use super::lowir_types_h::TypeKind;
use super::mir_h::*;
use super::type_kinds_h::register_bytes;

const MAX_SPAN: usize = 256;

#[inline(always)]
fn store_bytes(inst: &Inst) -> u32 {
    if inst.opcode() == Op::ZeroBytes {
        inst.aux
    } else {
        register_bytes(inst.r#type)
    }
}

fn merge_zero_run(
    insts: &mut [Inst],
    (first, past): (u32, u32),
    base_mem: Operand,
    (lo, span): (i32, u32),
    value: &[u8; MAX_SPAN],
    written: &[u8; MAX_SPAN],
    wide: bool,
) -> bool {
    if !wide || span < 16 {
        return false;
    }
    for p in 0..span as usize {
        if written[p] == 0 || value[p] != 0 {
            return false;
        }
    }
    let zero = &mut insts[first as usize];
    zero.op = Op::ZeroBytes;
    zero.r#type = TypeKind::Void;
    zero.nops = 1;
    zero.ops[0] = base_mem;
    zero.ops[0].disp = lo;
    zero.aux = span;
    zero.aux2 = 1;
    for k in first + 1..past {
        insts[k as usize].op = Op::Nop;
        insts[k as usize].nops = 0;
    }
    true
}
fn merge_store_run(insts: &mut [Inst], first: u32, past: u32, wide: bool) {
    let base_mem = insts[first as usize].ops[0];
    let mut lo = i32::MAX;
    let mut hi = i32::MIN;
    for k in first..past {
        let inst = &insts[k as usize];
        let disp = inst.ops[0].disp;
        let bytes = store_bytes(inst) as i32;
        if disp > i32::MAX - bytes {
            return;
        }
        lo = lo.min(disp);
        hi = hi.max(disp + bytes);
    }
    if hi as i64 - lo as i64 > MAX_SPAN as i64 {
        return;
    }
    let mut value = [0u8; MAX_SPAN];
    let mut written = [0u8; MAX_SPAN];
    for k in first..past {
        let inst = &insts[k as usize];
        let at = (inst.ops[0].disp as i64 - lo as i64) as usize;
        if inst.opcode() == Op::ZeroBytes {
            for b in 0..inst.aux as usize {
                written[at + b] = 1;
                value[at + b] = 0;
            }
        } else {
            for b in 0..register_bytes(inst.r#type) as usize {
                let byte = ((inst.ops[1].imm as u64) >> (8 * b)) as u8;
                written[at + b] = 1;
                value[at + b] = byte;
            }
        }
    }
    let span = (hi - lo) as u32;
    if merge_zero_run(
        insts,
        (first, past),
        base_mem,
        (lo, span),
        &value,
        &written,
        wide,
    ) {
        return;
    }
    const TYPES: [TypeKind; 9] = [
        TypeKind::Void,
        TypeKind::I8,
        TypeKind::I16,
        TypeKind::Void,
        TypeKind::I32,
        TypeKind::Void,
        TypeKind::Void,
        TypeKind::Void,
        TypeKind::I64,
    ];
    let mut disps = [0i32; MAX_SPAN];
    let mut widths = [0u16; MAX_SPAN];
    let mut zeroes = [false; MAX_SPAN];
    let mut imms = [0i64; MAX_SPAN];
    let mut count = 0usize;
    let mut p = 0usize;
    while p < span as usize {
        if written[p] == 0 {
            p += 1;
            continue;
        }
        let mut end = p;
        if wide {
            while end < span as usize && written[end] != 0 && value[end] == 0 {
                end += 1;
            }
        }
        if end - p >= 16 {
            disps[count] = lo + p as i32;
            widths[count] = (end - p) as u16;
            imms[count] = 0;
            zeroes[count] = true;
            count += 1;
            p = end;
            continue;
        }
        let mut w = 8usize;
        let mut v = 0u64;
        while w > 1 {
            let mut ok = ((lo + p as i32) & (w as i32 - 1)) == 0 && p + w <= span as usize;
            let mut b = 0;
            while ok && b < w {
                ok = written[p + b] != 0;
                b += 1;
            }
            v = 0;
            b = 0;
            while ok && b < w {
                v |= (value[p + b] as u64) << (8 * b);
                b += 1;
            }
            if ok && (w < 8 || ((v as i64) >= i32::MIN as i64 && (v as i64) <= i32::MAX as i64)) {
                break;
            }
            w /= 2;
        }
        if w == 1 {
            v = value[p] as u64;
        }
        disps[count] = lo + p as i32;
        widths[count] = w as u16;
        imms[count] = v as i64;
        count += 1;
        p += w;
    }
    if count as u32 >= past - first {
        return;
    }
    for c in 0..count {
        let inst = &mut insts[first as usize + c];
        if zeroes[c] {
            inst.op = Op::ZeroBytes;
            inst.r#type = TypeKind::Void;
            inst.nops = 1;
            inst.ops[0] = base_mem;
            inst.ops[0].disp = disps[c];
            inst.aux = widths[c] as u32;
            inst.aux2 = 1;
            continue;
        }
        inst.op = Op::Store;
        inst.r#type = TYPES[widths[c] as usize];
        inst.nops = 2;
        inst.ops[0] = base_mem;
        inst.ops[0].disp = disps[c];
        inst.ops[1] = Operand::make_imm(imms[c], if imms[c] < 0 { -1 } else { 0 });
        inst.aux = 0;
        inst.aux2 = 0;
    }
    for k in first + count as u32..past {
        insts[k as usize].op = Op::Nop;
        insts[k as usize].nops = 0;
    }
}
pub fn merge_constant_stores(function: &mut Function) {
    let wide = function.wide_bulk;
    let insts = &mut function.insts;
    let mergeable = |inst: &Inst| {
        if inst.ops[0].kind != OperandKind::Mem
            || inst.ops[0].symbol != kNoId
            || inst.ops[0].reg == kNoReg
            || inst.flags & (MF_VOLATILE.0 | MF_COPY_DYNAMIC.0) != 0
        {
            return false;
        }
        match inst.opcode() {
            Op::Store => inst.ops[1].kind == OperandKind::Imm,
            Op::ZeroBytes => wide && inst.nops == 1 && inst.aux > 0 && inst.aux <= MAX_SPAN as u32,
            _ => false,
        }
    };
    for block in &function.blocks {
        let mut i = block.first;
        while i < block.first + block.count {
            let mut j = i;
            let mut lo = i32::MAX as i64;
            let mut hi = i32::MIN as i64;
            let base = insts[i as usize].ops[0];
            while j < block.first + block.count
                && mergeable(&insts[j as usize])
                && insts[j as usize].ops[0].reg == base.reg
                && insts[j as usize].ops[0].index == base.index
                && insts[j as usize].ops[0].scale == base.scale
            {
                let start = insts[j as usize].ops[0].disp as i64;
                let end = start + store_bytes(&insts[j as usize]) as i64;
                let next_lo = lo.min(start);
                let next_hi = hi.max(end);
                if next_hi - next_lo > MAX_SPAN as i64 {
                    break;
                }
                lo = next_lo;
                hi = next_hi;
                j += 1;
            }
            if j - i < 2 {
                i = if j == i { i + 1 } else { j };
                continue;
            }
            merge_store_run(insts, i, j, wide);
            i = j;
        }
    }
}
