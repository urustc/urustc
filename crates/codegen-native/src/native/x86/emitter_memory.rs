use crate::assembler_h::{RM, fits_i8, fits_i32, kNoLabel};
use crate::backend_error_h::BackendError;
use crate::bulk_policy_h::{always_direct_zero, direct_copy, loop_copy};
use crate::eh_record_h::*;
use crate::emitter_cpp::Error;
use crate::emitter_h::Emitting;
use crate::lowir_instruction_h::kNoId;
use crate::lowir_model_h::{
    ComparePredicate, EB_INTEGER, EB_NONE, EB_SSE, EB_SSEUP, OC_MEMORY, eightbyte_class,
};
use crate::lowir_types_h::TypeKind;
use crate::mir_h::{EhModel, Inst, MF_COPY_DYNAMIC, MF_VOLATILE, Op, Operand, OperandKind, WideOp};
use crate::registers_h::*;
use crate::type_kinds_h::signed_integer;

const kX15: Reg = XMM0 + 15;
fn rm_extra(rm: &RM) -> u32 {
    if rm.is_reg {
        return 0;
    }
    if rm.ip_relative || rm.label != kNoLabel {
        return 4;
    }
    if rm.base == kNoReg {
        return 5;
    }
    let extra = if rm.index != kNoReg || (rm.base & 7) == 4 {
        1
    } else {
        0
    };
    if rm.disp == 0 && (rm.base & 7) != 5 {
        return extra;
    }
    extra + if fits_i8(rm.disp) { 1 } else { 4 }
}
fn needs_rex(rm: &RM) -> bool {
    !rm.is_reg
        && ((rm.base != kNoReg && rm.base & 8 != 0) || (rm.index != kNoReg && rm.index & 8 != 0))
}
fn zero_store_bytes(rm: &RM, w: u32) -> u32 {
    let imm = if w == 8 { 4 } else { w };
    (if w == 2 { 1 } else { 0 })
        + (if w == 8 || needs_rex(rm) { 1 } else { 0 })
        + 2
        + rm_extra(rm)
        + imm
}
fn strict_high(pred: ComparePredicate) -> Cond {
    match pred {
        ComparePredicate::Lt | ComparePredicate::Le => CC_L,
        ComparePredicate::Gt | ComparePredicate::Ge => CC_G,
        ComparePredicate::Ult | ComparePredicate::Ule => CC_B,
        _ => CC_A,
    }
}
fn low_cond(pred: ComparePredicate) -> Cond {
    match pred {
        ComparePredicate::Lt | ComparePredicate::Ult => CC_B,
        ComparePredicate::Le | ComparePredicate::Ule => CC_BE,
        ComparePredicate::Gt | ComparePredicate::Ugt => CC_A,
        _ => CC_AE,
    }
}
impl<'q> Emitting<'q> {
    pub(crate) fn copy_chunk_limit(&self, src: &Operand, bytes: u32) -> u32 {
        let kWindow = 16;
        let base = if src.kind == OperandKind::Reg || src.kind == OperandKind::Mem {
            src.reg
        } else {
            kNoReg
        };
        if base == kNoReg
            || (src.kind == OperandKind::Mem && (src.symbol != kNoId || src.index != kNoReg))
        {
            return 16;
        }
        let disp = if src.kind == OperandKind::Mem {
            src.disp
        } else {
            0
        };
        let mut limit = 16;
        let stop = if self.inst_index_ > self.block_first_.wrapping_add(kWindow) {
            self.inst_index_ - kWindow
        } else {
            self.block_first_
        };
        let mut k = self.inst_index_;
        while k > stop {
            k -= 1;
            let prior = &(&self.function().insts)[k as usize];
            if prior.opcode() == Op::Call {
                break;
            }
            let bulk = (prior.opcode() == Op::CopyBytes || prior.opcode() == Op::ZeroBytes)
                && prior.flags & MF_COPY_DYNAMIC.0 == 0;
            if !bulk
                && ((prior.opcode() != Op::Store && prior.opcode() != Op::FMov)
                    || prior.ops[0].kind != OperandKind::Mem)
            {
                continue;
            }
            let at = &prior.ops[0];
            if if at.kind == OperandKind::Reg {
                at.reg != base || disp != 0
            } else {
                at.reg != base || at.index != kNoReg || at.symbol != kNoId
            } {
                continue;
            }
            let width = if bulk {
                if prior.aux >= 8 { 8 } else { 4 }
            } else if prior.r#type == TypeKind::Ptr || prior.r#type == TypeKind::F64 {
                8
            } else {
                crate::type_kinds_h::register_bytes(prior.r#type)
            };
            let extent = if bulk { prior.aux as i32 } else { width as i32 };
            if width < limit && at.disp < disp + bytes as i32 && disp < at.disp + extent {
                limit = if width < 4 { 4 } else { width };
            }
            continue;
        }
        limit
    }
    pub(crate) fn bulk_register(&mut self) -> Reg {
        if self.bulk_ != kNoReg {
            return self.bulk_;
        }
        self.bulk_ = kX15;
        {
            if !self.function().assembly.is_null() {
                return self.bulk_;
            }
            let mut named = 0u32;
            for inst in &self.function().insts {
                if inst.opcode() == Op::Call || inst.opcode() == Op::TailJump {
                    named |= inst.aux;
                }
                for k in 0..inst.nops as usize {
                    if inst.ops[k].kind == OperandKind::Reg && is_xmm(inst.ops[k].reg) {
                        named |= 1u32 << inst.ops[k].reg;
                    }
                }
            }
            for r in (2..=7).rev() {
                if named & (1u32 << (XMM0 + r)) == 0 {
                    self.bulk_ = XMM0 + r;
                    break;
                }
            }
        }
        self.bulk_
    }
    pub(crate) fn copy_bytes(&mut self, inst: &Inst) -> Result<(), Error> {
        if inst.flags & MF_COPY_DYNAMIC.0 != 0 {
            crate::compat::cpp_try!(self.asm_.mov_rr(RCX, RDX));
            if self.asm_.word_mode() == 16 {
                crate::compat::cpp_try!(self.asm_.byte(0x67));
            }
            crate::compat::cpp_try!(self.asm_.byte(0xf3));
            crate::compat::cpp_try!(self.asm_.byte(0xa4));
            return Ok(());
        }
        let bytes = inst.aux;
        let align = inst.aux2;
        let dst = &inst.ops[0];
        let src = &inst.ops[1];
        let location = |this: &Self, op: &Operand| -> Result<RM, Error> {
            if op.kind == OperandKind::Reg {
                Ok(RM::m(op.reg, 0, kNoReg, 1))
            } else {
                this.rm(op)
            }
        };
        if direct_copy(bytes as u64, align as u64, self.function().wide_bulk) {
            let mut to = crate::compat::cpp_try!(location(self, dst));
            let mut from = crate::compat::cpp_try!(location(self, src));
            let mut offset = 0;
            let limit = if self.i386() {
                4
            } else if !self.code_options_.sse2 {
                8
            } else if self.function().wide_bulk {
                self.copy_chunk_limit(src, bytes)
            } else {
                16
            };
            let x = if limit >= 16 {
                self.bulk_register()
            } else {
                kNoReg
            };
            while limit >= 16 && bytes - offset >= 16 {
                crate::compat::cpp_try!(self.asm_.sse(
                    0,
                    0x10,
                    x,
                    &from.displaced(offset as i32),
                    false,
                ));
                crate::compat::cpp_try!(self.asm_.sse_store(
                    0,
                    0x11,
                    &to.displaced(offset as i32),
                    x,
                ));
                offset += 16;
            }
            if offset == bytes {
                return Ok(());
            }
            let mut s = kNoReg;
            let candidates = [self.emit_scratch(), self.select_scratch()];
            let mut c = 0;
            while c < 2 && s == kNoReg {
                if !to.uses(candidates[c]) && !from.uses(candidates[c]) {
                    s = candidates[c];
                }
                c += 1;
            }
            let saved = s == kNoReg;
            if saved {
                let spares = [RAX, RCX, RDX];
                let mut c = 0;
                while c < 3 && s == kNoReg {
                    if !to.uses(spares[c]) && !from.uses(spares[c]) {
                        s = spares[c];
                    }
                    c += 1;
                }
                crate::compat::cpp_try!(self.asm_.push(s));
                if to.base == RSP {
                    to.disp += if self.i386() { 4 } else { 8 };
                }
                if from.base == RSP {
                    from.disp += if self.i386() { 4 } else { 8 };
                }
            }
            let widths = [8, 4, 2, 1];
            for width_entry in widths.iter() {
                while *width_entry <= limit && bytes - offset >= *width_entry {
                    crate::compat::cpp_try!(self.asm_.mov_load(
                        s,
                        &from.displaced(offset as i32),
                        *width_entry,
                        false,
                    ));
                    crate::compat::cpp_try!(self.asm_.mov_store(
                        &to.displaced(offset as i32),
                        s,
                        *width_entry,
                    ));
                    offset += *width_entry;
                }
            }
            if saved {
                crate::compat::cpp_try!(self.asm_.pop(s));
            }
            return Ok(());
        }
        let src_uses_rdi = src.uses_reg(RDI);
        let dst_uses_rsi = dst.uses_reg(RSI);
        if !src_uses_rdi {
            crate::compat::cpp_try!(self.address_into(RDI, dst));
            crate::compat::cpp_try!(self.address_into(RSI, src));
        } else if !dst_uses_rsi {
            crate::compat::cpp_try!(self.address_into(RSI, src));
            crate::compat::cpp_try!(self.address_into(RDI, dst));
        } else {
            crate::compat::cpp_try!(self.address_into(RCX, dst));
            crate::compat::cpp_try!(self.address_into(RSI, src));
            crate::compat::cpp_try!(self.asm_.mov_rr(RDI, RCX));
        }
        if self.code_options_.sse2
            && loop_copy(bytes as u64, align as u64, self.function().wide_bulk)
        {
            return self.copy_loop(bytes);
        }
        crate::compat::cpp_try!(self.asm_.mov_ri(RCX, bytes as i64));
        if self.asm_.word_mode() == 16 {
            crate::compat::cpp_try!(self.asm_.byte(0x67));
        }
        crate::compat::cpp_try!(self.asm_.byte(0xf3));
        crate::compat::cpp_try!(self.asm_.byte(0xa4));
        Ok(())
    }
    // RDI and RSI hold the two addresses, as for the string instruction, and
    // RCX counts the 64-byte steps: the same three registers are lost. The
    // flags go too, as they do in the string form of a zero fill.
    fn copy_loop(&mut self, bytes: u32) -> Result<(), Error> {
        let x = self.bulk_register();
        let from = RM::m(RSI, 0, kNoReg, 1);
        let to = RM::m(RDI, 0, kNoReg, 1);
        crate::compat::cpp_try!(self.asm_.mov_ri(RCX, i64::from(bytes / 64)));
        let top = crate::compat::cpp_try!(self.asm_.new_label());
        self.asm_.bind(top);
        for step in 0..4 {
            crate::compat::cpp_try!(self.asm_.sse(0, 0x10, x, &from.displaced(16 * step), false));
            crate::compat::cpp_try!(self.asm_.sse_store(0, 0x11, &to.displaced(16 * step), x));
        }
        crate::compat::cpp_try!(self.asm_.alu_ri(0, &RM::r(RSI), 64, 8));
        crate::compat::cpp_try!(self.asm_.alu_ri(0, &RM::r(RDI), 64, 8));
        crate::compat::cpp_try!(self.asm_.alu_ri(5, &RM::r(RCX), 1, 4));
        crate::compat::cpp_try!(self.asm_.jcc_short(CC_NE, top));
        let rest = (bytes % 64) as i32;
        let mut offset = 0;
        while rest - offset >= 16 {
            crate::compat::cpp_try!(self.asm_.sse(0, 0x10, x, &from.displaced(offset), false));
            crate::compat::cpp_try!(self.asm_.sse_store(0, 0x11, &to.displaced(offset), x));
            offset += 16;
        }
        if offset < rest {
            // The last bytes travel with the sixteen that end the object;
            // the loop has copied at least sixty-four in front of them.
            crate::compat::cpp_try!(self.asm_.sse(0, 0x10, x, &from.displaced(rest - 16), false));
            crate::compat::cpp_try!(self.asm_.sse_store(0, 0x11, &to.displaced(rest - 16), x));
        }
        Ok(())
    }
    // The bulk XMM register is fixed for this function. A preceding
    // vector zero leaves it clear across GPR/integer operations that do
    // not touch XMM registers. Stop at every other instruction and never
    // look beyond this basic block.
    fn bulk_already_zero(&self) -> bool {
        // Stop at the previous zero as well, so these walks never overlap.
        let start = self.block_first_;
        let o3 = self.function().o3_layout;
        for index in (start..self.inst_index_).rev() {
            let prior = &self.function().insts[index as usize];
            match prior.opcode() {
                Op::ZeroBytes => return (16..=256).contains(&prior.aux),
                Op::Store | Op::Nop => {}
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
                | Op::Imul
                | Op::Neg
                | Op::Not
                | Op::Cmp
                | Op::Test
                | Op::Bt
                | Op::Setcc
                | Op::Cmov
                | Op::Movzx
                | Op::Sext
                | Op::Zext
                | Op::Bsf
                | Op::Bsr
                | Op::Popcnt
                | Op::Bswap
                    if o3
                        && !prior.ops[..prior.nops as usize].iter().any(|op| {
                            (op.kind == OperandKind::Reg && is_xmm(op.reg))
                                || (op.kind == OperandKind::Symbol && op.access.is_thread_local())
                        }) => {}
                _ => break,
            }
        }
        false
    }

    pub(crate) fn zero_bytes(&mut self, inst: &Inst) -> Result<(), Error> {
        let bytes = inst.aux;
        let dst = &inst.ops[0];
        let to = if dst.kind == OperandKind::Reg {
            RM::m(dst.reg, 0, kNoReg, 1)
        } else {
            crate::compat::cpp_try!(self.rm(dst))
        };
        if !self.i386()
            && (bytes == 16 || (self.function().wide_bulk && bytes > 16 && bytes <= 256))
            && self.code_options_.sse2
        {
            let x = self.bulk_register();
            if !self.function().wide_bulk || !self.bulk_already_zero() {
                crate::compat::cpp_try!(self.asm_.sse(0, 0x57, x, &RM::r(x), false));
            }
            let mut offset = 0;
            while bytes - offset >= 16 {
                crate::compat::cpp_try!(self.asm_.sse_store(
                    0,
                    0x11,
                    &to.displaced(offset as i32),
                    x,
                ));
                offset += 16;
            }
            let widths = [8, 4, 2, 1];
            for width_entry in widths.iter() {
                while bytes - offset >= *width_entry {
                    crate::compat::cpp_try!(self.asm_.mov_store_imm(
                        &to.displaced(offset as i32),
                        0,
                        *width_entry,
                    ));
                    offset += *width_entry;
                }
            }
            return Ok(());
        }
        let setup = (if dst.kind == OperandKind::Reg {
            if dst.reg == RDI { 0 } else { 3 }
        } else {
            3 + rm_extra(&to) + 1
        }) + 2
            + (if bytes as u64 <= 0xffff_ffff { 5 } else { 10 })
            + 2;
        let mut direct: u32 = 0;
        {
            let mut offset = 0;
            let widths = [8, 4, 2, 1];
            for width_entry in widths.iter() {
                while bytes - offset >= *width_entry
                    && direct <= setup
                    && *width_entry <= if self.i386() { 4 } else { 8 }
                {
                    direct = direct
                        .wrapping_add(zero_store_bytes(&to.displaced(offset as i32), *width_entry));
                    offset += *width_entry;
                }
            }
        }
        if always_direct_zero(bytes as u64, self.function().wide_bulk) || direct <= setup {
            let mut offset = 0;
            let widths = [8, 4, 2, 1];
            for width_entry in widths.iter() {
                while bytes - offset >= *width_entry
                    && *width_entry <= if self.i386() { 4 } else { 8 }
                {
                    crate::compat::cpp_try!(self.asm_.mov_store_imm(
                        &to.displaced(offset as i32),
                        0,
                        *width_entry,
                    ));
                    offset += *width_entry;
                }
            }
            return Ok(());
        }
        crate::compat::cpp_try!(self.address_into(RDI, dst));
        crate::compat::cpp_try!(self.asm_.op(
            0,
            false,
            (0x33, 1),
            RAX as u32,
            &RM::r(RAX),
            (false, 0),
        ));
        crate::compat::cpp_try!(self.asm_.mov_ri(RCX, bytes as i64));
        if self.asm_.word_mode() == 16 {
            crate::compat::cpp_try!(self.asm_.byte(0x67));
        }
        crate::compat::cpp_try!(self.asm_.byte(0xf3));
        crate::compat::cpp_try!(self.asm_.byte(0xaa));
        Ok(())
    }
    pub(crate) fn wide_half(&mut self, dst: Reg, op: &Operand, half: u32) -> Result<(), Error> {
        if op.kind == OperandKind::Imm {
            crate::compat::cpp_try!(self.move_imm(
                dst,
                if half != 0 { op.imm_high } else { op.imm },
                true,
            ));
        } else if op.kind == OperandKind::Reg {
            crate::compat::cpp_try!(self.asm_.mov_rr(dst, op.reg));
        } else {
            let src = crate::compat::cpp_try!(self.rm(op)).displaced(8 * half as i32);
            crate::compat::cpp_try!(self.asm_.mov_load(dst, &src, 8, false));
        }
        Ok(())
    }
    pub(crate) fn wide_alu(
        &mut self,
        digit: u32,
        dst: Reg,
        op: &Operand,
        half: u32,
    ) -> Result<(), Error> {
        if op.kind == OperandKind::Imm {
            let value = if half != 0 { op.imm_high } else { op.imm };
            if fits_i32(value) {
                crate::compat::cpp_try!(self.asm_.alu_ri(digit, &RM::r(dst), value, 8));
            } else {
                let other = if dst == R10 { R11 } else { R10 };
                crate::compat::cpp_try!(self.move_imm(other, value, true));
                crate::compat::cpp_try!(self.asm_.alu_rr(digit, dst, &RM::r(other), 8));
            }
            return Ok(());
        }
        let src = crate::compat::cpp_try!(self.rm(op)).displaced(8 * half as i32);
        crate::compat::cpp_try!(self.asm_.alu_rr(digit, dst, &src, 8));
        Ok(())
    }
    pub(crate) fn wide(&mut self, inst: &Inst) -> Result<(), Error> {
        let op = WideOp(inst.sub);
        let d = &inst.ops[0];
        let a = &inst.ops[1];
        let b = &inst.ops[2];
        if inst.flags & MF_VOLATILE.0 != 0 && inst.aux != 0 {
            return self.wide_update(inst);
        }
        let to = crate::compat::cpp_try!(self.rm(d));
        match op {
            WideOp::Move => {
                if inst.flags & MF_VOLATILE.0 != 0 {
                    let src = crate::compat::cpp_try!(self.rm(a));
                    crate::compat::cpp_try!(self.asm_.lea(R11, &src));
                    let home = crate::compat::cpp_try!(self.scratch_rm());
                    crate::compat::cpp_try!(self.asm_.mov_store(&home, RBX, 8));
                    crate::compat::cpp_try!(self.asm_.op(
                        0,
                        false,
                        (0x33, 1),
                        RAX as u32,
                        &RM::r(RAX),
                        (false, 0),
                    ));
                    crate::compat::cpp_try!(self.asm_.op(
                        0,
                        false,
                        (0x33, 1),
                        RDX as u32,
                        &RM::r(RDX),
                        (false, 0),
                    ));
                    crate::compat::cpp_try!(self.asm_.op(
                        0,
                        false,
                        (0x33, 1),
                        RCX as u32,
                        &RM::r(RCX),
                        (false, 0),
                    ));
                    crate::compat::cpp_try!(self.asm_.op(
                        0,
                        false,
                        (0x33, 1),
                        RBX as u32,
                        &RM::r(RBX),
                        (false, 0),
                    ));
                    crate::compat::cpp_try!(self.asm_.byte(0xf0));
                    crate::compat::cpp_try!(self.asm_.op(
                        0,
                        true,
                        (0x0fc7, 2),
                        1,
                        &RM::m(R11, 0, kNoReg, 1),
                        (false, 0),
                    ));
                    let home = crate::compat::cpp_try!(self.scratch_rm());
                    crate::compat::cpp_try!(self.asm_.mov_load(RBX, &home, 8, false));
                    crate::compat::cpp_try!(self.asm_.mov_store(&to, RAX, 8));
                    crate::compat::cpp_try!(self.asm_.mov_store(&to.displaced(8), RDX, 8));
                    return Ok(());
                }
                for half in 0..2 {
                    crate::compat::cpp_try!(self.wide_half(R11, a, half));
                    crate::compat::cpp_try!(self.asm_.mov_store(
                        &to.displaced(8 * half as i32),
                        R11,
                        8,
                    ));
                }
                return Ok(());
            }
            WideOp::Add | WideOp::Sub | WideOp::And | WideOp::Or | WideOp::Xor => {
                let low_digit = [0, 0, 5, 0, 4, 1, 6];
                let high_digit = [0, 2, 3, 0, 4, 1, 6];
                let index = op.0 as usize;
                crate::compat::cpp_try!(self.wide_half(R11, a, 0));
                crate::compat::cpp_try!(self.wide_alu(low_digit[index], R11, b, 0));
                crate::compat::cpp_try!(self.asm_.mov_store(&to, R11, 8));
                crate::compat::cpp_try!(self.wide_half(R11, a, 1));
                crate::compat::cpp_try!(self.wide_alu(high_digit[index], R11, b, 1));
                crate::compat::cpp_try!(self.asm_.mov_store(&to.displaced(8), R11, 8));
                return Ok(());
            }
            WideOp::Div | WideOp::UDiv | WideOp::Mod | WideOp::UMod => {
                crate::compat::cpp_try!(self.wide_half(RDI, a, 0));
                crate::compat::cpp_try!(self.wide_half(RSI, a, 1));
                crate::compat::cpp_try!(self.wide_half(RDX, b, 0));
                crate::compat::cpp_try!(self.wide_half(RCX, b, 1));
                self.loop_barrier()?;
                let symbol = self.runtime().wide_division[(op.0 - WideOp::Div.0) as usize];
                crate::compat::cpp_try!(self.asm_.call_symbol(symbol));
                crate::compat::cpp_try!(self.asm_.mov_store(&to, RAX, 8));
                crate::compat::cpp_try!(self.asm_.mov_store(&to.displaced(8), RDX, 8));
                return Ok(());
            }
            WideOp::Mul => {
                crate::compat::cpp_try!(self.wide_half(RAX, a, 0));
                if b.kind == OperandKind::Imm {
                    crate::compat::cpp_try!(self.move_imm(R11, b.imm, true));
                    crate::compat::cpp_try!(self.asm_.unary(4, &RM::r(R11), 8));
                } else {
                    let src = crate::compat::cpp_try!(self.rm(b));
                    crate::compat::cpp_try!(self.asm_.unary(4, &src, 8));
                }
                crate::compat::cpp_try!(self.wide_half(R11, a, 0));
                if b.kind == OperandKind::Imm {
                    crate::compat::cpp_try!(self.move_imm(R10, b.imm_high, true));
                    crate::compat::cpp_try!(self.asm_.imul_rr(R11, &RM::r(R10), 8));
                } else {
                    let src = crate::compat::cpp_try!(self.rm(b)).displaced(8);
                    crate::compat::cpp_try!(self.asm_.imul_rr(R11, &src, 8));
                }
                crate::compat::cpp_try!(self.asm_.alu_rr(0, RDX, &RM::r(R11), 8));
                crate::compat::cpp_try!(self.wide_half(R11, a, 1));
                if b.kind == OperandKind::Imm {
                    crate::compat::cpp_try!(self.move_imm(R10, b.imm, true));
                    crate::compat::cpp_try!(self.asm_.imul_rr(R11, &RM::r(R10), 8));
                } else {
                    let src = crate::compat::cpp_try!(self.rm(b));
                    crate::compat::cpp_try!(self.asm_.imul_rr(R11, &src, 8));
                }
                crate::compat::cpp_try!(self.asm_.alu_rr(0, RDX, &RM::r(R11), 8));
                crate::compat::cpp_try!(self.asm_.mov_store(&to, RAX, 8));
                crate::compat::cpp_try!(self.asm_.mov_store(&to.displaced(8), RDX, 8));
                return Ok(());
            }
            WideOp::Shl | WideOp::Shr | WideOp::Sar => {
                crate::compat::cpp_try!(self.wide_half(R10, a, 0));
                crate::compat::cpp_try!(self.wide_half(R11, a, 1));
                let left = op == WideOp::Shl;
                if b.kind == OperandKind::Imm {
                    let k = (b.imm & 127) as u32;
                    if k >= 64 {
                        if left {
                            crate::compat::cpp_try!(self.asm_.mov_rr(R11, R10));
                            if k > 64 {
                                crate::compat::cpp_try!(self.asm_.shift_ri(
                                    4,
                                    &RM::r(R11),
                                    k - 64,
                                    8,
                                ));
                            }
                            crate::compat::cpp_try!(self.asm_.op(
                                0,
                                false,
                                (0x33, 1),
                                R10 as u32,
                                &RM::r(R10),
                                (false, 0),
                            ));
                        } else {
                            crate::compat::cpp_try!(self.asm_.mov_rr(R10, R11));
                            if k > 64 {
                                crate::compat::cpp_try!(self.asm_.shift_ri(
                                    if op == WideOp::Sar { 7 } else { 5 },
                                    &RM::r(R10),
                                    k - 64,
                                    8,
                                ));
                            }
                            if op == WideOp::Sar {
                                crate::compat::cpp_try!(self.asm_.shift_ri(7, &RM::r(R11), 63, 8,));
                            } else {
                                crate::compat::cpp_try!(self.asm_.op(
                                    0,
                                    false,
                                    (0x33, 1),
                                    R11 as u32,
                                    &RM::r(R11),
                                    (false, 0),
                                ));
                            }
                        }
                    } else if k != 0 {
                        if left {
                            crate::compat::cpp_try!(self.asm_.op(
                                0,
                                true,
                                (0x0fa4, 2),
                                R10 as u32,
                                &RM::r(R11),
                                (false, 1),
                            ));
                            crate::compat::cpp_try!(self.asm_.imm(k as i64, 1));
                            crate::compat::cpp_try!(self.asm_.shift_ri(4, &RM::r(R10), k, 8,));
                        } else {
                            crate::compat::cpp_try!(self.asm_.op(
                                0,
                                true,
                                (0x0fac, 2),
                                R11 as u32,
                                &RM::r(R10),
                                (false, 1),
                            ));
                            crate::compat::cpp_try!(self.asm_.imm(k as i64, 1));
                            crate::compat::cpp_try!(self.asm_.shift_ri(
                                if op == WideOp::Sar { 7 } else { 5 },
                                &RM::r(R11),
                                k,
                                8,
                            ));
                        }
                    }
                } else {
                    let done = crate::compat::cpp_try!(self.asm_.new_label());
                    if left {
                        crate::compat::cpp_try!(self.asm_.op(
                            0,
                            true,
                            (0x0fa5, 2),
                            R10 as u32,
                            &RM::r(R11),
                            (false, 0),
                        ));
                        crate::compat::cpp_try!(self.asm_.shift_cl(4, &RM::r(R10), 8));
                    } else {
                        crate::compat::cpp_try!(self.asm_.op(
                            0,
                            true,
                            (0x0fad, 2),
                            R11 as u32,
                            &RM::r(R10),
                            (false, 0),
                        ));
                        crate::compat::cpp_try!(self.asm_.shift_cl(
                            if op == WideOp::Sar { 7 } else { 5 },
                            &RM::r(R11),
                            8,
                        ));
                    }
                    crate::compat::cpp_try!(self.asm_.op(
                        0,
                        false,
                        (0xf6, 1),
                        0,
                        &RM::r(RCX),
                        (true, 1),
                    ));
                    crate::compat::cpp_try!(self.asm_.imm(64, 1));
                    crate::compat::cpp_try!(self.asm_.jcc_short(CC_E, done));
                    if left {
                        crate::compat::cpp_try!(self.asm_.mov_rr(R11, R10));
                        crate::compat::cpp_try!(self.asm_.op(
                            0,
                            false,
                            (0x33, 1),
                            R10 as u32,
                            &RM::r(R10),
                            (false, 0),
                        ));
                    } else {
                        crate::compat::cpp_try!(self.asm_.mov_rr(R10, R11));
                        if op == WideOp::Sar {
                            crate::compat::cpp_try!(self.asm_.shift_ri(7, &RM::r(R11), 63, 8,));
                        } else {
                            crate::compat::cpp_try!(self.asm_.op(
                                0,
                                false,
                                (0x33, 1),
                                R11 as u32,
                                &RM::r(R11),
                                (false, 0),
                            ));
                        }
                    }
                    self.asm_.bind(done);
                }
                crate::compat::cpp_try!(self.asm_.mov_store(&to, R10, 8));
                crate::compat::cpp_try!(self.asm_.mov_store(&to.displaced(8), R11, 8));
                return Ok(());
            }
            WideOp::Neg | WideOp::Not => {
                crate::compat::cpp_try!(self.wide_half(R10, a, 0));
                crate::compat::cpp_try!(self.wide_half(R11, a, 1));
                if op == WideOp::Neg {
                    crate::compat::cpp_try!(self.asm_.unary(3, &RM::r(R10), 8));
                    crate::compat::cpp_try!(self.asm_.alu_ri(2, &RM::r(R11), 0, 8));
                    crate::compat::cpp_try!(self.asm_.unary(3, &RM::r(R11), 8));
                } else {
                    crate::compat::cpp_try!(self.asm_.unary(2, &RM::r(R10), 8));
                    crate::compat::cpp_try!(self.asm_.unary(2, &RM::r(R11), 8));
                }
                crate::compat::cpp_try!(self.asm_.mov_store(&to, R10, 8));
                crate::compat::cpp_try!(self.asm_.mov_store(&to.displaced(8), R11, 8));
                return Ok(());
            }
            WideOp::SExt => {
                crate::compat::cpp_try!(self.asm_.mov_rr(R11, a.reg));
                crate::compat::cpp_try!(self.asm_.mov_store(&to, R11, 8));
                crate::compat::cpp_try!(self.asm_.shift_ri(7, &RM::r(R11), 63, 8));
                crate::compat::cpp_try!(self.asm_.mov_store(&to.displaced(8), R11, 8));
                return Ok(());
            }
            WideOp::ZExt => {
                crate::compat::cpp_try!(self.asm_.mov_store(&to, a.reg, 8));
                crate::compat::cpp_try!(self.asm_.mov_store_imm(&to.displaced(8), 0, 8));
                return Ok(());
            }
            _ => {}
        }
        Ok(())
    }
    pub(crate) fn wide_compare(&mut self, inst: &Inst) -> Result<(), Error> {
        let branching = inst.opcode() == Op::WideCmpBranch;
        let a = if branching {
            &inst.ops[0]
        } else {
            &inst.ops[1]
        };
        let b = if branching {
            &inst.ops[1]
        } else {
            &inst.ops[2]
        };
        let pred = ComparePredicate(inst.sub);
        let d = if branching { kNoReg } else { inst.ops[0].reg };
        let on_true = if branching {
            self.labels_[inst.ops[2].symbol as usize]
        } else {
            0
        };
        let on_false = if branching {
            self.labels_[inst.aux as usize]
        } else {
            0
        };
        if pred == ComparePredicate::Eq || pred == ComparePredicate::Ne {
            let cond = if pred == ComparePredicate::Eq {
                CC_E
            } else {
                CC_NE
            };
            crate::compat::cpp_try!(self.wide_half(R11, a, 0));
            crate::compat::cpp_try!(self.wide_alu(7, R11, b, 0));
            if branching {
                crate::compat::cpp_try!(self.branch(
                    CC_NE,
                    true,
                    if pred == ComparePredicate::Eq {
                        on_false
                    } else {
                        on_true
                    },
                ));
                crate::compat::cpp_try!(self.wide_half(R11, a, 1));
                crate::compat::cpp_try!(self.wide_alu(7, R11, b, 1));
                crate::compat::cpp_try!(self.branch(cond, true, on_true));
                crate::compat::cpp_try!(self.branch(CC_O, false, on_false));
                return Ok(());
            }
            let done = crate::compat::cpp_try!(self.asm_.new_label());
            crate::compat::cpp_try!(self.asm_.jcc_short(CC_NE, done));
            crate::compat::cpp_try!(self.wide_half(R11, a, 1));
            crate::compat::cpp_try!(self.wide_alu(7, R11, b, 1));
            self.asm_.bind(done);
            crate::compat::cpp_try!(self.asm_.setcc(cond, d));
            crate::compat::cpp_try!(self.asm_.movzx_rr8(d, d));
            return Ok(());
        }
        crate::compat::cpp_try!(self.wide_half(R11, a, 1));
        crate::compat::cpp_try!(self.wide_alu(7, R11, b, 1));
        if branching {
            crate::compat::cpp_try!(self.branch(strict_high(pred), true, on_true));
            crate::compat::cpp_try!(self.branch(CC_NE, true, on_false));
            crate::compat::cpp_try!(self.wide_half(R11, a, 0));
            crate::compat::cpp_try!(self.wide_alu(7, R11, b, 0));
            crate::compat::cpp_try!(self.branch(low_cond(pred), true, on_true));
            crate::compat::cpp_try!(self.branch(CC_O, false, on_false));
            return Ok(());
        }
        let high = crate::compat::cpp_try!(self.asm_.new_label());
        let done = crate::compat::cpp_try!(self.asm_.new_label());
        crate::compat::cpp_try!(self.asm_.jcc_short(CC_NE, high));
        crate::compat::cpp_try!(self.wide_half(R11, a, 0));
        crate::compat::cpp_try!(self.wide_alu(7, R11, b, 0));
        crate::compat::cpp_try!(self.asm_.setcc(low_cond(pred), d));
        crate::compat::cpp_try!(self.asm_.jmp_short(done));
        self.asm_.bind(high);
        crate::compat::cpp_try!(self.asm_.setcc(strict_high(pred), d));
        self.asm_.bind(done);
        crate::compat::cpp_try!(self.asm_.movzx_rr8(d, d));
        Ok(())
    }
    /// Replace the sixteen bytes in memory by the operand, or by their sum
    /// with it. `cmpxchg16b` compares with `rdx:rax`, writes `rcx:rbx` and
    /// reads the current bytes again when they differ.
    fn wide_update(&mut self, inst: &Inst) -> Result<(), Error> {
        let store = inst.nops == 2;
        let add = WideOp(inst.sub) == WideOp::Add;
        let target = &inst.ops[usize::from(!store)];
        let value = &inst.ops[if store { 1 } else { 2 }];
        self.address_into(R11, target)?;
        let home = self.scratch_rm()?;
        self.asm_.mov_store(&home, RBX, 8)?;
        if !add {
            self.wide_half(RBX, value, 0)?;
            self.wide_half(RCX, value, 1)?;
        }
        self.asm_
            .mov_load(RAX, &RM::m(R11, 0, kNoReg, 1), 8, false)?;
        self.asm_
            .mov_load(RDX, &RM::m(R11, 8, kNoReg, 1), 8, false)?;
        let retry = self.asm_.new_label()?;
        self.asm_.bind(retry);
        if add {
            self.asm_.mov_rr(RBX, RAX)?;
            self.asm_.mov_rr(RCX, RDX)?;
            // A large immediate takes r10, and r11 holds the address.
            self.wide_alu(0, RBX, value, 0)?;
            self.wide_alu(2, RCX, value, 1)?;
        }
        self.asm_.byte(0xf0)?;
        self.asm_.op(
            0,
            true,
            (0x0fc7, 2),
            1,
            &RM::m(R11, 0, kNoReg, 1),
            (false, 0),
        )?;
        self.asm_.jcc_short(CC_NE, retry)?;
        if !store {
            let to = self.rm(&inst.ops[0])?;
            let (low, high) = if add { (RBX, RCX) } else { (RAX, RDX) };
            self.asm_.mov_store(&to, low, 8)?;
            self.asm_.mov_store(&to.displaced(8), high, 8)?;
        }
        let home = self.scratch_rm()?;
        self.asm_.mov_load(RBX, &home, 8, false)?;
        Ok(())
    }
    pub(crate) fn cmpxchg16b(&mut self, inst: &Inst) -> Result<(), Error> {
        let d = inst.aux as Reg;
        let desired = &inst.ops[2];
        crate::compat::cpp_try!(self.address_into(RCX, &inst.ops[1]));
        crate::compat::cpp_try!(self.address_into(R11, &inst.ops[0]));
        crate::compat::cpp_try!(self.asm_.mov_rr(R10, RCX));
        let home = crate::compat::cpp_try!(self.scratch_rm());
        crate::compat::cpp_try!(self.asm_.mov_store(&home, RBX, 8));
        crate::compat::cpp_try!(
            self.asm_
                .mov_load(RAX, &RM::m(R10, 0, kNoReg, 1), 8, false,)
        );
        crate::compat::cpp_try!(
            self.asm_
                .mov_load(RDX, &RM::m(R10, 8, kNoReg, 1), 8, false,)
        );
        crate::compat::cpp_try!(self.wide_half(RBX, desired, 0));
        crate::compat::cpp_try!(self.wide_half(RCX, desired, 1));
        crate::compat::cpp_try!(self.asm_.byte(0xf0));
        crate::compat::cpp_try!(self.asm_.op(
            0,
            true,
            (0x0fc7, 2),
            1,
            &RM::m(R11, 0, kNoReg, 1),
            (false, 0),
        ));
        crate::compat::cpp_try!(self.asm_.mov_store(&RM::m(R10, 0, kNoReg, 1), RAX, 8));
        crate::compat::cpp_try!(self.asm_.mov_store(&RM::m(R10, 8, kNoReg, 1), RDX, 8));
        let home = crate::compat::cpp_try!(self.scratch_rm());
        crate::compat::cpp_try!(self.asm_.mov_load(RBX, &home, 8, false));
        crate::compat::cpp_try!(self.asm_.setcc(CC_E, d));
        crate::compat::cpp_try!(self.asm_.movzx_rr8(d, d));
        Ok(())
    }
    pub(crate) fn variadic_argument(&mut self, inst: &Inst) -> Result<(), Error> {
        if self.i386() {
            let list = crate::compat::cpp_try!(self.rm(&inst.ops[1]));
            let cursor = if list.uses(self.select_scratch()) {
                self.emit_scratch()
            } else {
                self.select_scratch()
            };
            if list.uses(cursor) {
                return Err(BackendError::from_cstr(
                    c"unsupported i386 variadic argument storage",
                )?
                .into());
            }
            let pair = inst.r#type == TypeKind::I64;
            let bytes = if pair {
                8
            } else {
                self.operand_bytes(inst.r#type)
            };
            crate::compat::cpp_try!(self.asm_.mov_load(cursor, &list, 4, false));
            crate::compat::cpp_try!(self.asm_.alu_ri(0, &list, i64::from((bytes + 3) & !3), 4));
            if pair {
                let mut copy = Inst {
                    op: Op::CopyBytes,
                    nops: 2,
                    aux: 8,
                    aux2: 4,
                    ..Inst::default()
                };
                copy.ops[0] = inst.ops[0];
                copy.ops[1] = Operand::make_reg(cursor);
                self.copy_bytes(&copy)?;
            } else {
                crate::compat::cpp_try!(self.asm_.mov_load(
                    inst.ops[0].reg,
                    &RM::m(cursor, 0, kNoReg, 1),
                    bytes,
                    signed_integer(inst.r#type),
                ));
            }
            return Ok(());
        }
        if inst.r#type == TypeKind::Obj {
            crate::compat::cpp_try!(self.va_arg_object(inst));
            return Ok(());
        }
        let to_memory = inst.ops[0].kind != OperandKind::Reg;
        let d = if to_memory {
            XMM0 + 15
        } else {
            inst.ops[0].reg
        };
        let wide = inst.r#type == TypeKind::I128;
        let floating = inst.r#type == TypeKind::F32 || inst.r#type == TypeKind::F64 || wide;
        let scratch_result = !floating && (d == R10 || d == R11);
        let address = if floating {
            R10
        } else if scratch_result {
            RAX
        } else {
            d
        };
        let src = crate::compat::cpp_try!(self.rm(&inst.ops[1]));
        crate::compat::cpp_try!(self.asm_.lea(R11, &src));
        let offset_reg = if floating { RAX } else { R10 };
        if floating || scratch_result {
            crate::compat::cpp_try!(self.asm_.push(RAX));
        }
        let field: i32 = if floating { 4 } else { 0 };
        let limit: i32 = if floating { 176 } else { 48 };
        let step: i32 = if floating { 16 } else { 8 };
        let stack = crate::compat::cpp_try!(self.asm_.new_label());
        let load = crate::compat::cpp_try!(self.asm_.new_label());
        crate::compat::cpp_try!(self.asm_.mov_load(
            offset_reg,
            &RM::m(R11, field, kNoReg, 1),
            4,
            false,
        ));
        crate::compat::cpp_try!(self.asm_.alu_ri(7, &RM::r(offset_reg), limit as i64, 4));
        crate::compat::cpp_try!(self.asm_.jcc_short(CC_AE, stack));
        crate::compat::cpp_try!(
            self.asm_
                .mov_load(address, &RM::m(R11, 16, kNoReg, 1), 8, false,)
        );
        crate::compat::cpp_try!(self.asm_.alu_rr(0, address, &RM::r(offset_reg), 8));
        crate::compat::cpp_try!(self.asm_.alu_ri(0, &RM::r(offset_reg), step as i64, 4));
        crate::compat::cpp_try!(
            self.asm_
                .mov_store(&RM::m(R11, field, kNoReg, 1), offset_reg, 4,)
        );
        crate::compat::cpp_try!(self.asm_.jmp_short(load));
        self.asm_.bind(stack);
        crate::compat::cpp_try!(
            self.asm_
                .mov_load(address, &RM::m(R11, 8, kNoReg, 1), 8, false,)
        );
        if wide {
            crate::compat::cpp_try!(self.asm_.alu_ri(0, &RM::r(address), 15, 8));
            crate::compat::cpp_try!(self.asm_.alu_ri(4, &RM::r(address), -16, 8));
        }
        crate::compat::cpp_try!(self.asm_.lea(
            offset_reg,
            &RM::m(address, if wide { 16 } else { 8 }, kNoReg, 1),
        ));
        crate::compat::cpp_try!(
            self.asm_
                .mov_store(&RM::m(R11, 8, kNoReg, 1), offset_reg, 8,)
        );
        self.asm_.bind(load);
        if floating {
            crate::compat::cpp_try!(self.asm_.pop(RAX));
            let prefix = if inst.r#type == TypeKind::F32 {
                0xf3
            } else if wide {
                0
            } else {
                0xf2
            };
            crate::compat::cpp_try!(self.asm_.sse(
                prefix,
                0x10,
                d,
                &RM::m(address, 0, kNoReg, 1),
                false,
            ));
            if to_memory {
                let to = crate::compat::cpp_try!(self.rm(&inst.ops[0]));
                crate::compat::cpp_try!(self.asm_.sse_store(prefix, 0x11, &to, d));
            }
            return Ok(());
        }
        let kind = inst.r#type;
        let sign = kind == TypeKind::I8
            || kind == TypeKind::I16
            || kind == TypeKind::I32
            || kind == TypeKind::I64
            || kind == TypeKind::Ptr;
        let width = if kind == TypeKind::I8 || kind == TypeKind::U8 || kind == TypeKind::I1 {
            1
        } else if kind == TypeKind::I16 || kind == TypeKind::U16 {
            2
        } else if kind == TypeKind::I32 || kind == TypeKind::U32 {
            4
        } else {
            8
        };
        crate::compat::cpp_try!(
            self.asm_
                .mov_load(d, &RM::m(address, 0, kNoReg, 1), width, sign,)
        );
        if scratch_result {
            crate::compat::cpp_try!(self.asm_.pop(RAX));
        }
        Ok(())
    }
    pub(crate) fn va_copy_bytes(
        &mut self,
        home: &RM,
        source: i32,
        offset: u32,
        bytes: u32,
    ) -> Result<(), Error> {
        if !self.code_options_.sse2 {
            let mut to = home.displaced(offset as i32);
            if to.base == RSP {
                to.disp += 8;
            }
            crate::compat::cpp_try!(self.asm_.push(RAX));
            let mut width = 8;
            let mut source = source;
            let mut bytes = bytes;
            while width != 0 {
                while bytes >= width {
                    crate::compat::cpp_try!(self.asm_.mov_load(
                        RAX,
                        &RM::m(R10, source, kNoReg, 1),
                        width,
                        false,
                    ));
                    crate::compat::cpp_try!(self.asm_.mov_store(&to, RAX, width));
                    source += width as i32;
                    to.disp += i64::from(width);
                    bytes -= width;
                }
                width /= 2;
            }
            crate::compat::cpp_try!(self.asm_.pop(RAX));
            return Ok(());
        }
        let x = XMM0 + 15;
        let mut done = 0;
        while bytes - done >= 16 {
            crate::compat::cpp_try!(self.asm_.sse(
                0,
                0x10,
                x,
                &RM::m(R10, source + done as i32, kNoReg, 1),
                false,
            ));
            crate::compat::cpp_try!(self.asm_.sse_store(
                0,
                0x11,
                &home.displaced(offset.wrapping_add(done) as i32),
                x,
            ));
            done += 16;
        }
        if bytes - done >= 8 {
            crate::compat::cpp_try!(self.asm_.sse(
                0xf2,
                0x10,
                x,
                &RM::m(R10, source + done as i32, kNoReg, 1),
                false,
            ));
            crate::compat::cpp_try!(self.asm_.sse_store(
                0xf2,
                0x11,
                &home.displaced(offset.wrapping_add(done) as i32),
                x,
            ));
            done += 8;
        }
        if done == bytes {
            return Ok(());
        }
        crate::compat::cpp_try!(self.asm_.mov_load(
            R10,
            &RM::m(R10, source + done as i32, kNoReg, 1),
            8,
            false,
        ));
        let mut width = 4;
        while width != 0 {
            if bytes - done < width {
                width /= 2;
                continue;
            }
            crate::compat::cpp_try!(self.asm_.mov_store(
                &home.displaced(offset.wrapping_add(done) as i32),
                R10,
                width,
            ));
            done += width;
            if done != bytes {
                crate::compat::cpp_try!(self.asm_.shift_ri(5, &RM::r(R10), width * 8, 8));
            }
            width /= 2;
        }
        Ok(())
    }
    pub(crate) fn va_arg_object(&mut self, inst: &Inst) -> Result<(), Error> {
        let home = crate::compat::cpp_try!(self.rm(&inst.ops[0]));
        let classes = inst.sub;
        let bytes = inst.aux;
        let align = inst.aux2;
        let src = crate::compat::cpp_try!(self.rm(&inst.ops[1]));
        crate::compat::cpp_try!(self.asm_.lea(R11, &src));
        let stack = crate::compat::cpp_try!(self.asm_.new_label());
        let end = crate::compat::cpp_try!(self.asm_.new_label());
        if classes & OC_MEMORY.0 == 0 {
            let eightbytes = bytes.wrapping_add(7) / 8;
            let mut gprs: i32 = 0;
            let mut xmms: i32 = 0;
            for k in 0..eightbytes {
                gprs += if eightbyte_class(classes, k) == EB_INTEGER {
                    1
                } else {
                    0
                };
                xmms += if eightbyte_class(classes, k) == EB_SSE {
                    1
                } else {
                    0
                };
            }
            if gprs != 0 {
                crate::compat::cpp_try!(self.asm_.mov_load(
                    R10,
                    &RM::m(R11, 0, kNoReg, 1),
                    4,
                    false,
                ));
                crate::compat::cpp_try!(self.asm_.alu_ri(
                    7,
                    &RM::r(R10),
                    (48 - 8 * gprs) as i64,
                    4,
                ));
                crate::compat::cpp_try!(self.asm_.jcc(CC_A, stack));
            }
            if xmms != 0 {
                crate::compat::cpp_try!(self.asm_.mov_load(
                    R10,
                    &RM::m(R11, 4, kNoReg, 1),
                    4,
                    false,
                ));
                crate::compat::cpp_try!(self.asm_.alu_ri(
                    7,
                    &RM::r(R10),
                    (176 - 16 * xmms) as i64,
                    4,
                ));
                crate::compat::cpp_try!(self.asm_.jcc(CC_A, stack));
            }
            for k in 0..eightbytes {
                let cls = eightbyte_class(classes, k);
                if cls == EB_NONE || cls == EB_SSEUP {
                    continue;
                }
                let sse = cls == EB_SSE;
                let field = if sse { 4 } else { 0 };
                let mut part = if bytes - 8 * k < 8 { bytes - 8 * k } else { 8 };
                if sse && k + 1 < eightbytes && eightbyte_class(classes, k + 1) == EB_SSEUP {
                    part = bytes - 8 * k;
                }
                crate::compat::cpp_try!(self.asm_.mov_load(
                    R10,
                    &RM::m(R11, field, kNoReg, 1),
                    4,
                    false,
                ));
                crate::compat::cpp_try!(self.asm_.alu_rr(0, R10, &RM::m(R11, 16, kNoReg, 1), 8,));
                crate::compat::cpp_try!(self.asm_.alu_ri(
                    0,
                    &RM::m(R11, field, kNoReg, 1),
                    if sse { 16 } else { 8 },
                    4,
                ));
                crate::compat::cpp_try!(self.va_copy_bytes(&home, 0, 8 * k, part));
            }
            crate::compat::cpp_try!(self.asm_.jmp(end));
        }
        self.asm_.bind(stack);
        let rounded = (bytes.wrapping_add(7) & !7u32) as i32;
        crate::compat::cpp_try!(
            self.asm_
                .mov_load(R10, &RM::m(R11, 8, kNoReg, 1), 8, false,)
        );
        if align > 8 {
            crate::compat::cpp_try!(
                self.asm_
                    .alu_ri(0, &RM::r(R10), (align as i32 - 1) as i64, 8,)
            );
            crate::compat::cpp_try!(self.asm_.alu_ri(4, &RM::r(R10), -(align as i32) as i64, 8,));
        }
        crate::compat::cpp_try!(self.asm_.alu_ri(0, &RM::r(R10), rounded as i64, 8));
        crate::compat::cpp_try!(self.asm_.mov_store(&RM::m(R11, 8, kNoReg, 1), R10, 8));
        crate::compat::cpp_try!(self.va_copy_bytes(&home, -rounded, 0, bytes));
        self.asm_.bind(end);
        Ok(())
    }
    pub(crate) fn eh(&mut self, inst: &Inst) -> Result<(), Error> {
        match inst.opcode() {
            Op::EhPush => {
                let record = RM::m(R11, 0, kNoReg, 1);
                if self.function().eh_records_pushed {
                    crate::compat::cpp_try!(self.asm_.alu_ri(
                        5,
                        &RM::r(RSP),
                        kEhRecordBytes as i64,
                        8,
                    ));
                    crate::compat::cpp_try!(self.asm_.mov_store(&RM::r(R11), RSP, 8));
                } else {
                    crate::compat::cpp_try!(
                        self.asm_.lea(R11, &RM::m(RBP, inst.aux2 as i32, kNoReg, 1))
                    );
                }
                let symbol = self.runtime().eh_top;
                crate::compat::cpp_try!(self.asm_.mov_load(R10, &RM::rip(symbol, 0), 8, false,));
                crate::compat::cpp_try!(self.asm_.mov_store(&record.displaced(kEhPrev), R10, 8,));
                let defaults = RM::default();
                let handler = RM {
                    is_reg: false,
                    label: self.labels_[inst.ops[0].symbol as usize],
                    ..defaults
                };
                crate::compat::cpp_try!(self.asm_.lea(R10, &handler));
                crate::compat::cpp_try!(self.asm_.mov_store(&record.displaced(kEhTarget), R10, 8,));
                if inst.aux == kEhTry as u32 {
                    crate::compat::cpp_try!(
                        self.asm_.mov_store(&record.displaced(kEhRbp), RBP, 8,)
                    );
                } else {
                    crate::compat::cpp_try!(
                        self.asm_.lea(R10, &RM::m(RBP, inst.aux as i32, kNoReg, 1))
                    );
                    crate::compat::cpp_try!(
                        self.asm_.mov_store(&record.displaced(kEhRbp), R10, 8,)
                    );
                }
                crate::compat::cpp_try!(self.asm_.mov_store(&record.displaced(kEhRsp), RSP, 8,));
                let saved = [RBX, R12, R13, R14, R15];
                for (k, saved_entry) in saved.iter().enumerate() {
                    crate::compat::cpp_try!(self.asm_.mov_store(
                        &record.displaced(kEhSaved + 8 * k as i32),
                        *saved_entry,
                        8,
                    ));
                }
                let symbol = self.runtime().eh_top;
                crate::compat::cpp_try!(self.asm_.mov_store(&RM::rip(symbol, 0), R11, 8));
                Ok(())
            }
            Op::EhPop => {
                let prev = if self.function().eh_records_pushed {
                    R10
                } else {
                    R11
                };
                let symbol = self.runtime().eh_top;
                crate::compat::cpp_try!(self.asm_.mov_load(R11, &RM::rip(symbol, 0), 8, false,));
                crate::compat::cpp_try!(self.asm_.mov_load(
                    prev,
                    &RM::m(R11, kEhPrev, kNoReg, 1),
                    8,
                    false,
                ));
                let symbol = self.runtime().eh_top;
                crate::compat::cpp_try!(self.asm_.mov_store(&RM::rip(symbol, 0), prev, 8));
                if self.function().eh_records_pushed {
                    crate::compat::cpp_try!(
                        self.asm_
                            .lea(RSP, &RM::m(R11, kEhRecordBytes as i32, kNoReg, 1))
                    );
                }
                Ok(())
            }
            Op::Throw => {
                let v = &inst.ops[0];
                if v.kind == OperandKind::Reg {
                    let symbol = self.runtime().eh_payload;
                    crate::compat::cpp_try!(self.asm_.mov_store(&RM::rip(symbol, 0), v.reg, 8,));
                } else if v.kind == OperandKind::Imm && fits_i32(v.imm) {
                    let symbol = self.runtime().eh_payload;
                    crate::compat::cpp_try!(
                        self.asm_.mov_store_imm(&RM::rip(symbol, 0), v.imm, 8,)
                    );
                } else {
                    if v.kind == OperandKind::Imm {
                        crate::compat::cpp_try!(self.asm_.mov_ri(R11, v.imm));
                    } else {
                        let src = crate::compat::cpp_try!(self.rm(v));
                        crate::compat::cpp_try!(self.asm_.mov_load(R11, &src, 8, false));
                    }
                    let symbol = self.runtime().eh_payload;
                    crate::compat::cpp_try!(self.asm_.mov_store(&RM::rip(symbol, 0), R11, 8,));
                }
                let symbol = self.runtime().eh_dispatch;
                crate::compat::cpp_try!(self.asm_.jmp_symbol(symbol));
                Ok(())
            }
            Op::Resume => {
                if self.eh_model_ == EhModel::Host {
                    self.terminal_used_ = true;
                    let terminal = self.terminal_;
                    crate::compat::cpp_try!(self.branch(CC_O, false, terminal));
                    return Ok(());
                }
                let symbol = self.runtime().eh_dispatch;
                crate::compat::cpp_try!(self.asm_.jmp_symbol(symbol));
                Ok(())
            }
            Op::Landing => {
                let to = crate::compat::cpp_try!(self.rm(&inst.ops[0]));
                crate::compat::cpp_try!(self.asm_.mov_store(&to, RAX, 8));
                let to = crate::compat::cpp_try!(self.rm(&inst.ops[1]));
                crate::compat::cpp_try!(self.asm_.mov_store(&to, RDX, 8));
                if inst.nops == 3 {
                    let to = crate::compat::cpp_try!(self.rm(&inst.ops[2]));
                    crate::compat::cpp_try!(self.asm_.mov_store(&to, RDX, 8));
                }
                Ok(())
            }
            Op::EhSelect => {
                let landing = &(&self.function().eh.tables.landings)[inst.aux as usize];
                let done = crate::compat::cpp_try!(self.asm_.new_label());
                let src = crate::compat::cpp_try!(self.rm(&inst.ops[1]));
                crate::compat::cpp_try!(self.asm_.mov_load(R10, &src, 8, false));
                for k in 0..landing.map_count {
                    let next = crate::compat::cpp_try!(self.asm_.new_label());
                    let filter = (&self.function().eh.tables.map)
                        [landing.map_first.wrapping_add(2 * k) as usize];
                    crate::compat::cpp_try!(self.asm_.alu_ri(7, &RM::r(R10), filter as i64, 4,));
                    crate::compat::cpp_try!(self.asm_.jcc(CC_NE, next));
                    let to = crate::compat::cpp_try!(self.rm(&inst.ops[0]));
                    let selector = (&self.function().eh.tables.map)
                        [landing.map_first.wrapping_add(2 * k).wrapping_add(1) as usize];
                    crate::compat::cpp_try!(self.asm_.mov_store_imm(&to, selector as i64, 8,));
                    crate::compat::cpp_try!(self.asm_.jmp(done));
                    self.asm_.bind(next);
                }
                let to = crate::compat::cpp_try!(self.rm(&inst.ops[0]));
                crate::compat::cpp_try!(self.asm_.mov_store_imm(&to, 0, 8));
                self.asm_.bind(done);
                Ok(())
            }
            Op::CatchAll => {
                let skip = crate::compat::cpp_try!(self.asm_.new_label());
                let at = crate::compat::cpp_try!(self.rm(&inst.ops[0]));
                crate::compat::cpp_try!(self.asm_.alu_ri(7, &at, 0, 8));
                crate::compat::cpp_try!(self.asm_.jcc_short(CC_NE, skip));
                let to = crate::compat::cpp_try!(self.rm(&inst.ops[0]));
                crate::compat::cpp_try!(self.asm_.mov_store_imm(&to, inst.aux as i64, 8));
                self.asm_.bind(skip);
                Ok(())
            }
            Op::EhMark => {
                let skip = crate::compat::cpp_try!(self.asm_.new_label());
                let symbol = self.runtime().eh_top;
                crate::compat::cpp_try!(self.asm_.mov_load(R11, &RM::rip(symbol, 0), 8, false,));
                crate::compat::cpp_try!(self.asm_.op(
                    0,
                    true,
                    (0x85, 1),
                    R11 as u32,
                    &RM::r(R11),
                    (false, 0),
                ));
                crate::compat::cpp_try!(self.asm_.jcc_short(CC_E, skip));
                crate::compat::cpp_try!(
                    self.asm_
                        .lea(R10, &RM::m(RBP, (kEhTry | kEhActive) as i32, kNoReg, 1))
                );
                crate::compat::cpp_try!(self.asm_.alu_mr(
                    7,
                    &RM::m(R11, kEhRbp, kNoReg, 1),
                    R10,
                    8,
                ));
                crate::compat::cpp_try!(self.asm_.jcc_short(CC_NE, skip));
                crate::compat::cpp_try!(self.asm_.alu_ri(
                    1,
                    &RM::m(R11, kEhRbp, kNoReg, 1),
                    kEhCleanup as i64,
                    1,
                ));
                self.asm_.bind(skip);
                Ok(())
            }
            Op::EhCatch => {
                if inst.nops == 1 {
                    crate::compat::cpp_try!(
                        self.asm_
                            .lea(RDI, &RM::rip(inst.ops[0].symbol, inst.ops[0].disp))
                    );
                } else {
                    crate::compat::cpp_try!(self.asm_.op(
                        0,
                        false,
                        (0x33, 1),
                        RDI as u32,
                        &RM::r(RDI),
                        (false, 0),
                    ));
                }
                crate::compat::cpp_try!(self.asm_.op_plus(0, false, 0xb8, RSI));
                crate::compat::cpp_try!(self.asm_.imm(inst.aux as i64, 4));
                self.loop_barrier()?;
                let symbol = self.runtime().eh_catch;
                crate::compat::cpp_try!(self.asm_.call_symbol(symbol));
                Ok(())
            }
            Op::LoadSelector => {
                let symbol = self.runtime().eh_selector;
                crate::compat::cpp_try!(self.asm_.mov_load(
                    inst.ops[0].reg,
                    &RM::rip(symbol, 0),
                    4,
                    false,
                ));
                Ok(())
            }
            _ => {
                let taken = crate::compat::cpp_try!(self.asm_.new_label());
                let symbol = self.runtime().eh_top;
                crate::compat::cpp_try!(self.asm_.mov_load(R11, &RM::rip(symbol, 0), 8, false,));
                crate::compat::cpp_try!(self.asm_.op(
                    0,
                    true,
                    (0x85, 1),
                    R11 as u32,
                    &RM::r(R11),
                    (false, 0),
                ));
                crate::compat::cpp_try!(self.asm_.jcc_short(CC_E, taken));
                crate::compat::cpp_try!(
                    self.asm_
                        .lea(R10, &RM::m(RBP, (kEhTry | kEhActive) as i32, kNoReg, 1))
                );
                crate::compat::cpp_try!(self.asm_.alu_mr(
                    7,
                    &RM::m(R11, kEhRbp, kNoReg, 1),
                    R10,
                    8,
                ));
                crate::compat::cpp_try!(self.asm_.jcc_short(CC_NE, taken));
                let prev = if self.function().eh_records_pushed {
                    R10
                } else {
                    R11
                };
                crate::compat::cpp_try!(self.asm_.mov_load(
                    prev,
                    &RM::m(R11, kEhPrev, kNoReg, 1),
                    8,
                    false,
                ));
                let symbol = self.runtime().eh_top;
                crate::compat::cpp_try!(self.asm_.mov_store(&RM::rip(symbol, 0), prev, 8));
                if self.function().eh_records_pushed {
                    crate::compat::cpp_try!(
                        self.asm_
                            .lea(RSP, &RM::m(R11, kEhRecordBytes as i32, kNoReg, 1))
                    );
                }
                self.asm_.bind(taken);
                let kind = inst.r#type;
                let sign = kind == TypeKind::I8 || kind == TypeKind::I16 || kind == TypeKind::I32;
                let width = if kind == TypeKind::I8 || kind == TypeKind::U8 || kind == TypeKind::I1
                {
                    1
                } else if kind == TypeKind::I16 || kind == TypeKind::U16 {
                    2
                } else if kind == TypeKind::I32 || kind == TypeKind::U32 {
                    4
                } else {
                    8
                };
                let symbol = self.runtime().eh_payload;
                crate::compat::cpp_try!(self.asm_.mov_load(
                    inst.ops[0].reg,
                    &RM::rip(symbol, 0),
                    width,
                    sign,
                ));
                Ok(())
            }
        }
    }
}
