//! Calls of the selected x86 LLVM intrinsics ([`crate::isa::llvmx86`]):
//! one assembly block per call, the row's patched machine code as
//! `.byte` text over its fixed registers.
//!
//! A vector operand travels by storage (`v128`, `obj<32x32>` or
//! `obj<64x64>` in its `xmm` group); a mask register holds a `u16`
//! (an 8-bit mask zero-extended, so `kmovw` moves it), `u32` or `i64`;
//! a general register its scalar. A vector result is written to the
//! call's result slot; a scalar result or field passes through its own
//! slot of the register's type, then is narrowed to its Rust type.
//!
//! A declaration must have the intrinsic's signature (its row's
//! `:PARAMS>RESULT`, [`llvmx86::SIGNATURE`]); a write prefetch outside a
//! `prfchw` function selects the read prefetch of its locality, as LLVM.

use super::aggr::Repr;
use super::func::Frame;
use super::{LResult, Lower, UNSUPPORTED};
use crate::configuration::Platform;
use crate::isa::llvmx86::{self, Bind, WHOLE};
use crate::lowered::{
    AsmDialect, AsmOperand, AsmPiece, AsmRegs, Assembly, BinOp, ConvOp, InlineAsm, Inst, Operand,
    Ty,
};
use crate::names::NONE;
use crate::types::ty::{TyId, TyKind};

/// A scalar output's slot, register type and result field.
struct Written {
    slot: u32,
    ty: Ty,
    field: u8,
}

impl Lower<'_> {
    /// A call of LLVM intrinsic `name` with call arguments `args` and
    /// result type `result`.
    pub(super) fn llvm_x86_call(
        &mut self,
        frame: Frame,
        name: &str,
        (args, result): (u32, TyId),
        node: u32,
    ) -> LResult<Option<(Option<Operand>, u32)>> {
        let error = |this: &Self, message| this.error(frame, node, message);
        let rows = llvmx86::rows(name).map_err(|m| error(self, m))?;
        if rows.is_empty() {
            return Ok(None);
        }
        let count = self.b.args[args as usize] as usize;
        let values: Vec<u32> = (0..count)
            .map(|at| self.b.args[args as usize + 1 + at])
            .collect();
        if let Some((params, out)) = rows[0].signature {
            let declared: Vec<TyId> = values.iter().map(|&v| self.val(frame, v).0).collect();
            let forms: Vec<&str> = params.split(',').filter(|p| !p.is_empty()).collect();
            let matches = |want: &str, t: TyId| want == "x" || self.llvm_form(t) == want;
            if forms.len() != count
                || !forms
                    .iter()
                    .zip(&declared)
                    .all(|(want, &t)| matches(want, t))
                || !matches(out, result)
            {
                return Err(error(self, llvmx86::SIGNATURE));
            }
        }
        let mut constants: Vec<Option<i64>> = vec![None; count];
        for param in rows.iter().flat_map(|row| row.constants()) {
            let at = usize::from(param);
            let &arg = values.get(at).ok_or_else(|| error(self, llvmx86::ROW))?;
            if constants[at].is_none() {
                constants[at] = self.constant_arg(frame, arg, node)?;
            }
        }
        // A write prefetch is `prefetchw` only under `prfchw`; elsewhere
        // LLVM selects the read prefetch of its locality.
        if name == "llvm.prefetch.p0"
            && constants.get(1) == Some(&Some(1))
            && !self.enables("prfchw")
        {
            constants[1] = Some(0);
        }
        if let Some(lowered) =
            self.x86_vector_call((frame, node), name, &constants, &values, result)?
        {
            return Ok(Some(lowered));
        }
        let value = |param: u8| constants.get(usize::from(param)).copied().flatten();
        let Some(row) = rows.iter().find(|row| row.applies(value)) else {
            return Err(error(self, llvmx86::CONSTANT));
        };
        let code = row.patched(value).map_err(|m| error(self, m))?;
        self.x86_row((frame, node), (row, &code), &values, result)
            .map(Some)
    }

    /// The machine code `code` over vector arguments `values` with the
    /// register bindings `binds`, both written as a row's.
    pub(super) fn x86_code(
        &mut self,
        (frame, node): (Frame, u32),
        (code, binds): (&str, &'static str),
        values: &[u32],
        result: TyId,
    ) -> LResult<(Option<Operand>, u32)> {
        let row = llvmx86::row(code, binds).map_err(|m| self.error(frame, node, m))?;
        self.x86_row((frame, node), (&row, &row.code), values, result)
    }

    /// The assembly block of `row`, whose constants are patched into
    /// `code`, with arguments `values` and a result of type `result`.
    fn x86_row(
        &mut self,
        (frame, node): (Frame, u32),
        (row, code): (&llvmx86::Row, &[u8]),
        values: &[u32],
        result: TyId,
    ) -> LResult<(Option<Operand>, u32)> {
        let error = |this: &Self, message| this.error(frame, node, message);
        let fields: Vec<TyId> = match self.typed.types.kind(result) {
            TyKind::Tuple(list) => self.typed.types.list(list).to_vec(),
            _ => vec![result],
        };
        let whole = self.repr_at(frame, result, node)?;
        let out = match whole {
            Repr::Obj { size, align, .. } => self.obj_slot(size, align),
            _ => NONE,
        };
        let start = self.p.args.len();
        let mut operands = Vec::with_capacity(row.regs.len());
        let mut written = Vec::new();
        for &(reg, bind) in &row.regs {
            let mut operand = AsmOperand {
                ty: None,
                bytes: 16,
                input: NONE,
                output: NONE,
                access: 0,
                storage: false,
                early: false,
                regs: AsmRegs::Fixed(reg),
            };
            let (param, field) = match bind {
                Bind::Input { param, out, .. } => (Some(param), out),
                Bind::Output(field) => (None, Some(field)),
                Bind::Pointer(param) => (Some(param), None),
                Bind::Clobber => (None, None),
            };
            if let Some(param) = param {
                let &arg = values
                    .get(usize::from(param))
                    .ok_or_else(|| error(self, llvmx86::ROW))?;
                let input = self.llvm_input(frame, reg, arg, node)?;
                (operand.ty, operand.bytes, operand.storage) =
                    (input.1, input.2, input.1.is_none());
                operand.input = (self.p.args.len() - start) as u32;
                operand.access |= 1;
                self.p.args.push(input.0);
            }
            if let Bind::Input {
                clobbered: true, ..
            }
            | Bind::Clobber = bind
            {
                operand.access |= 2;
                operand.early = param.is_none();
                if param.is_none() {
                    (operand.ty, operand.bytes) = clobber_type(reg);
                }
            }
            if let Some(field) = field {
                let t = match field {
                    WHOLE => result,
                    f => *fields
                        .get(usize::from(f))
                        .ok_or_else(|| error(self, llvmx86::ROW))?,
                };
                let (ty, bytes) = self.llvm_register_type(frame, reg, t, node)?;
                if param.is_some() && (ty, bytes) != (operand.ty, operand.bytes) {
                    // LLVM integers carry no sign: an input of the other
                    // sign is the output type's bits (`crc32.32.8` declared
                    // `(u32, u8) -> i32`, as rustc accepts;
                    // `llvmaudit/sign1`).
                    let narrow =
                        |t| matches!(t, Ty::I8 | Ty::U8 | Ty::I16 | Ty::U16 | Ty::I32 | Ty::U32);
                    match (operand.ty, ty) {
                        (Some(from), Some(to))
                            if bytes == operand.bytes
                                && narrow(from)
                                && narrow(to)
                                && from.bits(self.platform) == to.bits(self.platform) =>
                        {
                            let at = start + operand.input as usize;
                            self.p.args[at] = self.resize(from, false, to, self.p.args[at]);
                        }
                        _ => return Err(error(self, llvmx86::ROW)),
                    }
                }
                (operand.ty, operand.bytes) = (ty, bytes);
                operand.early = param.is_none();
                let address = match ty {
                    // A vector is written to its place in the result.
                    None => self.field_address(out, result, field),
                    Some(ty) => {
                        let slot = self.obj_slot(u64::from(ty_bytes(ty)), ty_bytes(ty));
                        written.push(Written { slot, ty, field });
                        self.slot_addr(slot)
                    }
                };
                operand.access |= 2;
                operand.output = (self.p.args.len() - start) as u32;
                self.p.args.push(address);
            }
            operands.push(operand);
        }
        let text: Vec<String> = code.iter().map(|b| format!("{b:#04x}")).collect();
        let pieces = match text.is_empty() {
            true => Vec::new(),
            false => vec![AsmPiece::Text(format!(".byte {}", text.join(", ")).into())],
        };
        let count = (self.p.args.len() - start) as u32;
        let wide = operands.iter().any(|o| o.bytes > 16);
        self.p.inline_asms.push(InlineAsm {
            dialect: AsmDialect::Intel,
            memory: row.memory,
            properties: 1,
            state_read: 24,
            state_write: 7,
            args: count,
            operands,
            clobbers: 0,
            pieces,
        });
        let asm = self.p.assemblies.len() as u32;
        self.p
            .assemblies
            .push(Assembly::Inline(self.p.inline_asms.len() as u32 - 1));
        self.emit(Inst::AsmCall {
            asm,
            args: start as u32,
            count,
        });
        if wide && self.enables("avx") {
            self.zero_upper_halves();
        }
        self.llvm_results(frame, (result, whole, out), &fields, written, node)
    }

    /// A scalar result's value, or the result slot after its scalar
    /// fields are stored.
    fn llvm_results(
        &mut self,
        frame: Frame,
        (result, whole, out): (TyId, Repr, u32),
        fields: &[TyId],
        written: Vec<Written>,
        node: u32,
    ) -> LResult<(Option<Operand>, u32)> {
        let mut value = None;
        for w in written {
            let t = match w.field {
                WHOLE => result,
                f => fields[usize::from(f)],
            };
            let to = match self.repr_at(frame, t, node)? {
                Repr::Scalar(to) => to,
                repr => Self::carried(repr).ok_or_else(|| self.error(frame, node, UNSUPPORTED))?,
            };
            let dst = self.temp();
            self.emit(Inst::Load {
                dst,
                ty: w.ty,
                slot: w.slot,
            });
            let loaded = match to == w.ty {
                true => Operand::Temp(dst),
                false => self.resize(w.ty, false, to, Operand::Temp(dst)),
            };
            match whole {
                Repr::Scalar(_) => value = Some(loaded),
                _ => {
                    let ptr = self.field_address(out, result, w.field);
                    self.emit(Inst::StorePtr {
                        ty: to,
                        value: loaded,
                        ptr,
                    });
                }
            }
        }
        Ok(match whole {
            Repr::Zero => (None, NONE),
            Repr::Scalar(_) => (
                Some(value.ok_or_else(|| self.error(frame, node, UNSUPPORTED))?),
                NONE,
            ),
            Repr::Obj { .. } => (None, out),
        })
    }

    /// The address of field `field` (or the whole) of result `result` in
    /// slot `out`.
    fn field_address(&mut self, out: u32, result: TyId, field: u8) -> Operand {
        let base = self.slot_addr(out);
        let offset = match field {
            WHOLE => 0,
            f => self.typed.layouts.offset(result, u32::from(f)),
        };
        if offset == 0 {
            return base;
        }
        let dst = self.temp();
        let offset = self.p.int(u128::from(offset));
        self.emit(Inst::Index { dst, base, offset });
        Operand::Temp(dst)
    }

    /// Argument `arg` for register `reg`: its LowIR argument, register
    /// type (`None` for a vector) and vector bytes.
    fn llvm_input(
        &mut self,
        frame: Frame,
        reg: &str,
        arg: u32,
        node: u32,
    ) -> LResult<(Operand, Option<Ty>, u8)> {
        let t = self.val(frame, arg).0;
        let (ty, bytes) = self.llvm_register_type(frame, reg, t, node)?;
        let Some(ty) = ty else {
            return Ok((self.object_address(frame, arg, node)?, None, bytes));
        };
        let (value, from) = match self.repr_at(frame, t, node)? {
            Repr::Scalar(from) => (self.operand(frame, arg, node)?, from),
            repr => {
                let from =
                    Self::carried(repr).ok_or_else(|| self.error(frame, node, UNSUPPORTED))?;
                let ptr = self.object_address(frame, arg, node)?;
                (self.load_ptr(from, ptr), from)
            }
        };
        let value = match from == ty {
            true => value,
            false => self.resize(from, false, ty, value),
        };
        Ok((value, Some(ty), bytes))
    }

    /// The register type of a value of type `t` in register `reg`: a
    /// vector's `None` and bytes, a mask's widened integer, a scalar's.
    fn llvm_register_type(
        &self,
        frame: Frame,
        reg: &str,
        t: TyId,
        node: u32,
    ) -> LResult<(Option<Ty>, u8)> {
        let repr = self.repr_at(frame, t, node)?;
        Ok(match (reg.as_bytes()[0], repr) {
            (b'x', Repr::Obj { size, .. }) if matches!(size, 16 | 32 | 64) => (None, size as u8),
            // A scalar float in a vector register; an `f16`'s bits
            // zero-extended (the low 16 bits are the value).
            (b'x', Repr::Scalar(ty @ (Ty::F32 | Ty::F64 | Ty::I32 | Ty::U32 | Ty::I64))) => {
                (Some(ty), 16)
            }
            (b'x', Repr::Obj { size: 2, .. }) => (Some(Ty::U32), 16),
            // The four `f16` lanes of half a register.
            (b'x', Repr::Obj { size: 8, .. }) => (Some(Ty::I64), 16),
            (b'k', Repr::Scalar(Ty::U8 | Ty::I8 | Ty::U16 | Ty::I16)) => (Some(Ty::U16), 16),
            (b'k', Repr::Scalar(Ty::U32 | Ty::I32)) => (Some(Ty::U32), 16),
            (b'k', Repr::Scalar(Ty::I64)) => (Some(Ty::I64), 16),
            (b'x' | b'k', _) => return Err(self.error(frame, node, UNSUPPORTED)),
            (_, Repr::Scalar(ty)) => (Some(ty), 16),
            _ => return Err(self.error(frame, node, UNSUPPORTED)),
        })
    }

    /// Type `t`'s LLVM-level form in a row's signature
    /// ([`crate::isa::llvmx86`]); `?` for a type outside the forms.
    fn llvm_form(&self, t: TyId) -> String {
        use crate::types::ty;
        let scalar = |t: TyId| -> Option<String> {
            if let Some(int) = ty::as_int(t) {
                return Some(format!("i{}", int.bits(self.platform)));
            }
            if let Some(float) = ty::as_float(t) {
                return Some(format!("f{}", float.bits()));
            }
            match self.typed.types.kind(t) {
                TyKind::Pointer { .. } | TyKind::Reference { .. } => Some("p".into()),
                _ => None,
            }
        };
        if let Some((elem, count)) = self.vector_shape(t) {
            return scalar(elem).map_or_else(|| "?".into(), |e| format!("{e}x{count}"));
        }
        if let TyKind::Tuple(list) = self.typed.types.kind(t) {
            let fields = self.typed.types.list(list).to_vec();
            return match fields.is_empty() {
                true => String::new(),
                false => {
                    let forms: Vec<String> = fields.iter().map(|&f| self.llvm_form(f)).collect();
                    format!("({})", forms.join(";"))
                }
            };
        }
        scalar(t).unwrap_or_else(|| "?".into())
    }

    /// Constant argument `arg` (sign-extended from its integer type), or
    /// `None` for a computed value.
    pub(super) fn constant_arg(
        &mut self,
        frame: Frame,
        arg: u32,
        node: u32,
    ) -> LResult<Option<i64>> {
        let t = self.val(frame, arg).0;
        let Some(int) = crate::types::ty::as_int(t) else {
            return Ok(None);
        };
        let operand = self.operand(frame, arg, node)?;
        let Some(bits) = self.folded(operand) else {
            return Ok(None);
        };
        let width = int.bits(self.platform).min(64);
        let value = match int.is_signed() {
            true => (((bits as u64) << (64 - width)) as i64) >> (64 - width),
            false => (bits as u64 & (u64::MAX >> (64 - width))) as i64,
        };
        Ok(Some(value))
    }
}

impl Lower<'_> {
    /// The bits of `operand`: a constant, or a temporary the function
    /// computes from constants by integer conversions, copies, bitwise
    /// and shift operations, or a store and load of a slot in one block
    /// with nothing between that may write it (a slot whose address the
    /// function never takes, nor its body borrows, changes only by its
    /// stores; a wrapper's `let
    /// b = B as u8;`, `(STRATEGY >> 2) & 1`), folded at their types'
    /// widths.
    pub(super) fn folded(&self, operand: Operand) -> Option<u128> {
        let end = self.p.insts.len();
        self.fold_in(end, operand, 8)
    }

    /// The current function's first instruction.
    fn function_start(&self) -> usize {
        match self.p.blocks.get(self.f.blocks as usize) {
            Some(block) => block.first as usize,
            None => self.f.first as usize,
        }
    }

    /// The start of the current function's block that holds instruction
    /// `at`.
    fn block_start(&self, at: usize) -> usize {
        let first = self.f.first as usize;
        if at >= first {
            return first;
        }
        let blocks = &self.p.blocks[self.f.blocks as usize..];
        let holds = |block: &&crate::lowered::Block| block.first as usize <= at;
        let start = blocks.iter().filter(holds).map(|block| block.first).max();
        start.map_or(first, |start| start as usize)
    }

    /// [`Lower::folded`] of `operand` as instruction `end` reads it.
    fn fold_in(&self, end: usize, operand: Operand, depth: u8) -> Option<u128> {
        let t = match operand {
            Operand::Int(small) => return Some(u128::from(small)),
            Operand::Lit(at) => return Some(self.p.lits[at as usize].bits.get()),
            Operand::Temp(t) if depth > 0 => t,
            _ => return None,
        };
        // (A temporary has one definition.)
        let start = self.function_start();
        let at = self.p.insts[start..end]
            .iter()
            .rposition(|inst| match *inst {
                Inst::Convert { dst, .. }
                | Inst::Copy { dst, .. }
                | Inst::Binary { dst, .. }
                | Inst::Load { dst, .. } => dst == t,
                _ => false,
            })?;
        let at = start + at;
        let fold = |a| self.fold_in(at, a, depth - 1);
        Some(match self.p.insts[at] {
            Inst::Copy { ty, a, .. } => fold(a)? & mask(ty),
            Inst::Convert {
                op, to, from, a, ..
            } => {
                let value = fold(a)? & mask(from);
                match op {
                    ConvOp::Zext | ConvOp::Trunc | ConvOp::TruncExact => value & mask(to),
                    ConvOp::Sext => {
                        let shift = 128 - from.bits(self.platform);
                        (((value << shift) as i128) >> shift) as u128 & mask(to)
                    }
                    _ => return None,
                }
            }
            Inst::Binary { op, ty, a, b, .. } => {
                let (a, b) = (fold(a)? & mask(ty), fold(b)? & mask(ty));
                let value = match op {
                    BinOp::And => a & b,
                    BinOp::Or => a | b,
                    BinOp::Xor => a ^ b,
                    BinOp::Add => a.wrapping_add(b),
                    BinOp::Sub => a.wrapping_sub(b),
                    BinOp::Shl if b < u128::from(ty.bits(self.platform)) => a << b,
                    BinOp::UShr if b < u128::from(ty.bits(self.platform)) => a >> b,
                    BinOp::Shr if b < u128::from(ty.bits(self.platform)) => {
                        let shift = 128 - ty.bits(self.platform);
                        ((((a << shift) as i128) >> shift) >> b) as u128
                    }
                    _ => return None,
                };
                value & mask(ty)
            }
            Inst::Load { ty, slot, .. } => {
                let start = self.block_start(at);
                let block = &self.p.insts[start..];
                let before = &block[..at - start];
                // Only a store writes a slot whose address is not taken,
                // so far or by a borrow the body makes later (a loop's
                // later `&raw mut x` reaches the load on its next turn).
                let borrowed = (self.f.local_slots.iter().zip(&self.f.borrowed))
                    .any(|(&s, &borrowed)| s == slot && borrowed);
                let escaped = borrowed
                    || self.p.insts[self.function_start()..]
                        .iter()
                        .any(|inst| matches!(*inst, Inst::SlotAddr { slot: s, .. } if s == slot));
                let at = before.iter().rposition(|inst| match *inst {
                    Inst::Store { slot: s, .. }
                    | Inst::CopyObj {
                        dst: Operand::Slot(s),
                        ..
                    } => s == slot,
                    _ => escaped && may_write(block, inst, slot),
                })?;
                let Inst::Store {
                    ty: stored, value, ..
                } = before[at]
                else {
                    return None;
                };
                if stored != ty {
                    return None;
                }
                self.fold_in(start + at, value, depth - 1)? & mask(ty)
            }
            _ => return None,
        })
    }
}

/// Whether `inst` of `block` may write slot `slot` through memory: a
/// store or copy through a pointer other than another slot's address, a
/// call, an assembly block, an atomic or exception step.
fn may_write(block: &[Inst], inst: &Inst, slot: u32) -> bool {
    let other_slot = |ptr: Operand| match ptr {
        Operand::Slot(s) => s != slot,
        Operand::Temp(t) => block.iter().any(|i| match *i {
            Inst::SlotAddr { dst, slot: s } => dst == t && s != slot,
            _ => false,
        }),
        _ => false,
    };
    match *inst {
        Inst::StorePtr { ptr, .. } | Inst::CopyObj { dst: ptr, .. } => !other_slot(ptr),
        Inst::StoreVolatile { .. }
        | Inst::VaStart { .. }
        | Inst::VaArg { .. }
        | Inst::Atomic { .. }
        | Inst::Asm { .. }
        | Inst::AsmCall { .. }
        | Inst::Call { .. }
        | Inst::EhTry { .. }
        | Inst::EhCleanup { .. }
        | Inst::EhEnd
        | Inst::EhCatchAll { .. }
        | Inst::Exception { .. } => true,
        _ => false,
    }
}

/// The value mask of scalar type `ty`.
fn mask(ty: Ty) -> u128 {
    match ty.bits(Platform::X86_64Linux) {
        128.. => u128::MAX,
        w => (1u128 << w) - 1,
    }
}

/// A clobbered register's operand type: a vector register's `v128`, a
/// mask register's `u16`, a general register's `i64`.
fn clobber_type(reg: &str) -> (Option<Ty>, u8) {
    match reg.as_bytes()[0] {
        b'x' => (None, 16),
        b'k' => (Some(Ty::U16), 16),
        _ => (Some(Ty::I64), 16),
    }
}

/// A scalar register type's bytes.
fn ty_bytes(ty: Ty) -> u32 {
    match ty {
        Ty::I1 | Ty::I8 | Ty::U8 => 1,
        Ty::I16 | Ty::U16 => 2,
        Ty::I32 | Ty::U32 | Ty::F32 => 4,
        Ty::I128 => 16,
        _ => 8,
    }
}
