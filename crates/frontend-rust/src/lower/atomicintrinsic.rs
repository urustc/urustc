//! A source core's atomic and volatile intrinsics at runtime, as the
//! reference expands them in place (`batch189` probes):
//!
//! - an ordering argument is `intrinsics::AtomicOrdering`'s constant
//!   (`Relaxed`, `Release`, `Acquire`, `AcqRel`, `SeqCst`), the GNU
//!   order 0, 3, 2, 4, 5;
//! - `atomic_load`, `atomic_store`, `atomic_xchg`: their instructions;
//! - `atomic_xadd` and `atomic_xsub`: `atomic_add_fetch` of the delta or
//!   its negation, the old value recovered from the new;
//! - `atomic_and`, `atomic_nand`, `atomic_or`, `atomic_xor`,
//!   `atomic_max`, `atomic_min`, `atomic_umax`, `atomic_umin`: a relaxed
//!   load into a slot, then the update's compare-exchange under the
//!   order (failure relaxed) until it succeeds; the old value;
//! - `atomic_cxchg` and `atomic_cxchgweak` (a strong exchange is a valid
//!   weak one): the compare-exchange under both orders, the `(T, bool)`
//!   pair of the found value and the success;
//! - `atomic_fence`: on x86-64 `mfence` for `SeqCst`, else an empty
//!   assembly block; on AArch64 a fence of its order;
//!   `atomic_singlethreadfence` an empty block;
//! - `volatile_load` and `volatile_store`: raw memory lowering's
//!   volatile instructions on a scalar, its unit loop on an object,
//!   nothing on a zero-sized value; the `unaligned` ones alike, an
//!   object byte by byte;
//! - `volatile_copy_memory`, `volatile_copy_nonoverlapping_memory` and
//!   `volatile_set_memory`: a loop of volatile units
//!   ([`super::memintrinsic`]);
//! - a call of the foreign `llvm.x86.sse2.pause` (`hint::spin_loop`'s
//!   `_mm_pause`): the `pause` block in place, where the reference calls
//!   a local procedure of that block alone; `llvm.aarch64.isb`, that of
//!   AArch64, alike.
//!
//! Where a program has one thread ([`Lower::one_thread`]) each is a plain
//! load, a store or both, and a fence is nothing, as in LLVM.
//!
//! An arithmetic or bitwise update of a pointer (`AtomicPtr`'s) is that
//! of its address. An operand outside these shapes (a non-scalar value)
//! is outside the profile.

use super::aggr::Repr;
use super::func::Frame;
use super::{LResult, Lower, UNSUPPORTED};
use crate::configuration::Platform;
use crate::lowered::{
    Assembly, AtomicKind, AtomicOp, BinOp, ConvOp, Inst, Operand, Pred, Term, Ty,
};
use crate::names::NONE;
use crate::types::ty::{TyId, TyKind};

/// A call of a foreign LLVM intrinsic outside the lowered set.
const LLVM_INTRINSIC: &str = "selected LLVM intrinsic operation is not implemented";

/// The GNU order of each `AtomicOrdering` discriminant.
const GNU_ORDER: [u8; 5] = [0, 3, 2, 4, 5];

/// A read-modify-write loop's update of the old value by the operand.
#[derive(Clone, Copy)]
enum Update {
    Bin(BinOp),
    Nand,
    /// The operand where the old value compares so to it (a maximum
    /// takes it where the old is less).
    Select(Pred),
}

impl Lower<'_> {
    /// Whether a program of the target has one thread alone, and with it no
    /// atomic instructions: WASI's without the feature `atomics`.
    fn one_thread(&self) -> bool {
        self.platform == Platform::Wasm32Wasi
    }

    /// A call of a declared atomic or volatile intrinsic `name` over
    /// `targs` and argument values `args`: its result, or `None` for
    /// another intrinsic.
    pub(super) fn atomic_intrinsic_call(
        &mut self,
        frame: Frame,
        name: &str,
        (targs, result): (&[TyId], TyId),
        args: &[u32],
        node: u32,
    ) -> LResult<Option<(Option<Operand>, u32)>> {
        let (volatile, unaligned) = match name.strip_prefix("unaligned_") {
            Some(volatile) => (volatile, true),
            None => (name, false),
        };
        if let Some(op) = volatile.strip_prefix("volatile_") {
            return self.volatile_call(frame, (op, unaligned), targs, args, node);
        }
        let Some(op) = name.strip_prefix("atomic_") else {
            return Ok(None);
        };
        let unsupported = |this: &Self| this.error(frame, node, UNSUPPORTED);
        // A fence orders its argument alone.
        if let ("fence" | "singlethreadfence", &[order], []) = (op, targs, args) {
            let order = self.gnu_order(order).ok_or_else(|| unsupported(self))?;
            if self.one_thread() {
                return Ok(Some((None, NONE)));
            }
            // x86-64 keeps the order of a weaker fence by itself.
            if self.platform == Platform::AArch64Linux && op == "fence" {
                let none = [Operand::Null; 3];
                self.atomic_op(AtomicKind::Fence, Ty::Void, none, (order, 0));
                return Ok(Some((None, NONE)));
            }
            let seq_cst = order == 5;
            let asm = self.assembly(if seq_cst && op == "fence" {
                Assembly::Fence
            } else {
                Assembly::Barrier
            });
            self.emit(Inst::Asm {
                asm,
                ptr: Operand::Null,
            });
            return Ok(Some((None, NONE)));
        }
        let Some(&t) = targs.first() else {
            return Ok(None);
        };
        let Some(Repr::Scalar(ty)) = self.repr(t) else {
            return Err(unsupported(self));
        };
        // The updates that compute do so on a pointer's address.
        let computes = !matches!(op, "load" | "store" | "xchg" | "cxchg" | "cxchgweak");
        let pointer = ty == Ty::Ptr && computes;
        let ty = if pointer { self.word } else { ty };
        let operands: Vec<Operand> = args
            .iter()
            .map(|&a| self.operand(frame, a, node))
            .collect::<LResult<_>>()?;
        let order = |this: &Self, at: usize| {
            targs
                .get(at)
                .and_then(|&o| this.gnu_order(o))
                .ok_or_else(|| unsupported(this))
        };
        let update = match op {
            "and" => Some(Update::Bin(BinOp::And)),
            "or" => Some(Update::Bin(BinOp::Or)),
            "xor" => Some(Update::Bin(BinOp::Xor)),
            "nand" => Some(Update::Nand),
            "max" => Some(Update::Select(Pred::Lt)),
            "min" => Some(Update::Select(Pred::Gt)),
            "umax" => Some(Update::Select(Pred::Ult)),
            "umin" => Some(Update::Select(Pred::Ugt)),
            _ => None,
        };
        let lowered = match (op, operands.as_slice()) {
            ("load", &[ptr]) => (
                Some(self.atomic_op(
                    AtomicKind::Load,
                    ty,
                    [ptr, Operand::Int(0), Operand::Int(0)],
                    (order(self, 1)?, 0),
                )),
                NONE,
            ),
            ("store", &[ptr, value]) => {
                self.atomic_op(
                    AtomicKind::Store,
                    ty,
                    [ptr, value, Operand::Int(0)],
                    (order(self, 1)?, 0),
                );
                (None, NONE)
            }
            ("xchg", &[ptr, value]) => (
                Some(self.atomic_op(
                    AtomicKind::Exchange,
                    ty,
                    [ptr, value, Operand::Int(0)],
                    (order(self, 1)?, 0),
                )),
                NONE,
            ),
            ("xadd" | "xsub", &[ptr, delta]) => {
                let gnu = order(self, 2)?;
                let step = match op {
                    "xadd" => delta,
                    _ => self.bin(BinOp::Sub, ty, Operand::Int(0), delta),
                };
                let new = self.atomic_op(
                    AtomicKind::AddFetch,
                    ty,
                    [ptr, step, Operand::Int(0)],
                    (gnu, 0),
                );
                (Some(self.bin(BinOp::Sub, ty, new, step)), NONE)
            }
            ("cxchg" | "cxchgweak", &[ptr, old, new]) => {
                let orders = (order(self, 1)?, order(self, 2)?);
                return self
                    .atomic_exchange(ty, result, [ptr, old, new], orders)
                    .map(Some)
                    .ok_or_else(|| unsupported(self));
            }
            (_, &[ptr, value]) if let Some(update) = update => {
                let gnu = order(self, targs.len() - 1)?;
                (
                    Some(self.atomic_update_loop(ty, update, (ptr, value), gnu)),
                    NONE,
                )
            }
            _ => return Err(unsupported(self)),
        };
        Ok(Some(match lowered {
            (Some(address), slot) if pointer => (Some(self.copy(Ty::Ptr, address)), slot),
            lowered => lowered,
        }))
    }

    /// Volatile intrinsic `op` over `targs` and argument values `args`, or
    /// `None` for another; `unaligned` as its name says.
    fn volatile_call(
        &mut self,
        frame: Frame,
        (op, unaligned): (&str, bool),
        targs: &[TyId],
        args: &[u32],
        node: u32,
    ) -> LResult<Option<(Option<Operand>, u32)>> {
        let &[t] = targs else {
            return Ok(None);
        };
        let done = match (op, args) {
            ("load", &[ptr]) => {
                return self
                    .volatile_load(frame, (t, unaligned), ptr, node)
                    .map(Some);
            }
            ("store", &[ptr, value]) => {
                self.volatile_store(frame, (t, unaligned), (ptr, value), node)?;
                Some(())
            }
            ("copy_memory" | "copy_nonoverlapping_memory", &[dst, src, count]) => {
                let (dst, src, count) = (
                    self.operand(frame, dst, node)?,
                    self.operand(frame, src, node)?,
                    self.operand(frame, count, node)?,
                );
                self.volatile_copy(op == "copy_memory", t, (src, dst), count)
            }
            ("set_memory", &[dst, byte, count]) => {
                let (dst, byte, count) = (
                    self.operand(frame, dst, node)?,
                    self.operand(frame, byte, node)?,
                    self.operand(frame, count, node)?,
                );
                self.volatile_fill(t, dst, byte, count)
            }
            _ => return Ok(None),
        };
        done.ok_or_else(|| self.error(frame, node, UNSUPPORTED))?;
        Ok(Some((None, NONE)))
    }

    /// `volatile_load::<T>(ptr)`: the value, its scalar or its slot.
    fn volatile_load(
        &mut self,
        frame: Frame,
        (t, unaligned): (TyId, bool),
        ptr: u32,
        node: u32,
    ) -> LResult<(Option<Operand>, u32)> {
        let ptr = self.operand(frame, ptr, node)?;
        match self.repr(t) {
            Some(Repr::Zero) => Ok((None, NONE)),
            Some(Repr::Scalar(ty)) => {
                let dst = self.temp();
                self.emit(Inst::LoadVolatile { dst, ty, ptr });
                Ok((Some(Operand::Temp(dst)), NONE))
            }
            Some(Repr::Obj { size, align, .. }) => {
                let slot = self.obj_slot(size, align);
                let to = self.slot_addr(slot);
                let align = if unaligned { 1 } else { align };
                self.volatile_units((size, align), (ptr, to), true);
                Ok((None, slot))
            }
            None => Err(self.error(frame, node, UNSUPPORTED)),
        }
    }

    /// `volatile_store::<T>(ptr, value)`.
    fn volatile_store(
        &mut self,
        frame: Frame,
        (t, unaligned): (TyId, bool),
        (ptr, value): (u32, u32),
        node: u32,
    ) -> LResult<()> {
        let ptr = self.operand(frame, ptr, node)?;
        match self.repr(t) {
            Some(Repr::Zero) => {}
            Some(Repr::Scalar(ty)) => {
                let value = self.operand(frame, value, node)?;
                self.emit(Inst::StoreVolatile { ty, value, ptr });
            }
            Some(Repr::Obj { size, align, .. }) if self.f.val_slots[value as usize] != NONE => {
                let from = self.slot_addr(self.f.val_slots[value as usize]);
                let align = if unaligned { 1 } else { align };
                self.volatile_units((size, align), (from, ptr), false);
            }
            _ => return Err(self.error(frame, node, UNSUPPORTED)),
        }
        Ok(())
    }

    /// The GNU order of constant `AtomicOrdering` argument `t`: its
    /// variant's discriminant (an aggregate value's interned variant).
    fn gnu_order(&self, t: TyId) -> Option<u8> {
        let types = &self.typed.types;
        let TyKind::ConstValue { ty, value } = types.kind(t) else {
            return None;
        };
        if !matches!(types.kind(ty), TyKind::Adt { .. }) {
            return None;
        }
        let (variant, _) = types.aggregate(u32::try_from(types.value(value)).ok()?);
        let discr = *self.typed.adts.discrs.get(variant as usize)?;
        GNU_ORDER.get(usize::try_from(discr).ok()?).copied()
    }

    /// An atomic operation of `ty` on `[ptr, a, b]` under GNU orders
    /// `(order, failure)`: its result (none for a store).
    fn atomic_op(
        &mut self,
        kind: AtomicKind,
        ty: Ty,
        [ptr, a, b]: [Operand; 3],
        (order, failure): (u8, u8),
    ) -> Operand {
        if self.one_thread() {
            return self.plain_op(kind, ty, ptr, a);
        }
        let at = self.p.atomics.len() as u32;
        self.p.atomics.push(AtomicOp {
            kind,
            ty,
            ptr,
            a,
            b,
            order,
            failure,
        });
        let dst = if kind.defines() { self.temp() } else { 0 };
        self.emit(Inst::Atomic { dst, at });
        Operand::Temp(dst)
    }

    /// [`Lower::atomic_op`] where nothing runs beside it. (The operations
    /// on an expected value have their own forms.)
    fn plain_op(&mut self, kind: AtomicKind, ty: Ty, ptr: Operand, a: Operand) -> Operand {
        let old = match kind {
            AtomicKind::Store => Operand::Null,
            _ => self.load_ptr(ty, ptr),
        };
        let (value, result) = match kind {
            AtomicKind::AddFetch => {
                let new = self.bin(BinOp::Add, ty, old, a);
                (new, new)
            }
            AtomicKind::Store | AtomicKind::Exchange => (a, old),
            _ => return old,
        };
        self.emit(Inst::StorePtr { ty, value, ptr });
        result
    }

    /// A read-modify-write loop: a relaxed load into a slot, then the
    /// update's compare-exchange under `gnu` until it succeeds; the old
    /// value.
    fn atomic_update_loop(
        &mut self,
        ty: Ty,
        update: Update,
        (ptr, value): (Operand, Operand),
        gnu: u8,
    ) -> Operand {
        if self.one_thread() {
            let old = self.load_ptr(ty, ptr);
            let new = self.updated(ty, update, old, value);
            self.emit(Inst::StorePtr {
                ty,
                value: new,
                ptr,
            });
            return old;
        }
        let state = self.slot(ty);
        let first = self.atomic_op(
            AtomicKind::Load,
            ty,
            [ptr, Operand::Int(0), Operand::Int(0)],
            (0, 0),
        );
        self.store(ty, first, state);
        let expected = self.slot_addr(state);
        let (head, done) = (self.label(), self.label());
        self.terminate(Term::Jump(head));
        self.start(head);
        let old = self.load(ty, state);
        let new = self.updated(ty, update, old, value);
        let swapped = self.atomic_op(
            AtomicKind::CompareExchange,
            ty,
            [ptr, expected, new],
            (gnu, 0),
        );
        self.terminate(Term::Branch {
            cond: swapped,
            then: done,
            els: head,
        });
        self.start(done);
        self.load(ty, state)
    }

    /// The value that `update` by `value` makes of `old`.
    fn updated(&mut self, ty: Ty, update: Update, old: Operand, value: Operand) -> Operand {
        match update {
            Update::Bin(op) => self.bin(op, ty, old, value),
            Update::Nand => {
                let both = self.bin(BinOp::And, ty, old, value);
                let ones = self.p.int(u128::MAX >> (128 - ty.bits(self.platform)));
                self.bin(BinOp::Xor, ty, both, ones)
            }
            Update::Select(pred) => {
                let take = self.cmp(pred, ty, old, value);
                let take = match ty.bits(self.platform) {
                    64 => take,
                    128 => self.convert(ConvOp::Zext, ty, Ty::I64, take),
                    _ => self.convert(ConvOp::TruncExact, ty, Ty::I64, take),
                };
                let mask = self.bin(BinOp::Sub, ty, Operand::Int(0), take);
                let diff = self.bin(BinOp::Xor, ty, old, value);
                let pick = self.bin(BinOp::And, ty, diff, mask);
                self.bin(BinOp::Xor, ty, old, pick)
            }
        }
    }

    /// A compare-exchange of `ty` under `orders`: the `(T, bool)` pair
    /// `result` of the found value and the success, in a slot.
    fn atomic_exchange(
        &mut self,
        ty: Ty,
        result: TyId,
        [ptr, old, new]: [Operand; 3],
        orders: (u8, u8),
    ) -> Option<(Option<Operand>, u32)> {
        if self.one_thread() {
            let found = self.load_ptr(ty, ptr);
            let same = self.cmp(Pred::Eq, ty, found, old);
            let (then, els) = (self.label(), self.label());
            let cond = same;
            self.terminate(Term::Branch { cond, then, els });
            self.start(then);
            self.emit(Inst::StorePtr {
                ty,
                value: new,
                ptr,
            });
            self.terminate(Term::Jump(els));
            self.start(els);
            let (slot, flag) = self.flagged_value(result, ty, found)?;
            let value = self.convert(ConvOp::TruncExact, Ty::I1, Ty::I64, same);
            self.emit(Inst::StorePtr {
                ty: Ty::I1,
                value,
                ptr: flag,
            });
            return Some((None, slot));
        }
        let state = self.slot(ty);
        self.store(ty, old, state);
        let expected = self.slot_addr(state);
        let swapped = self.atomic_op(
            AtomicKind::CompareExchange,
            ty,
            [ptr, expected, new],
            orders,
        );
        let found = self.load(ty, state);
        let (slot, flag) = self.flagged_value(result, ty, found)?;
        self.emit(Inst::StorePtr {
            ty: Ty::I1,
            value: swapped,
            ptr: flag,
        });
        Some((None, slot))
    }

    /// A call of function item `callee`, when it is a foreign LLVM
    /// intrinsic (declared here or imported from core): the
    /// `llvm.x86.sse2.pause` block, which no object defines; a selected
    /// intrinsic's code ([`super::llvmx86`], [`super::llvmarm`]). No object
    /// defines any other `llvm.` name either, so its call is rejected here
    /// rather than at link (`_xtest`).
    pub(super) fn spin_hint_call(
        &mut self,
        frame: Frame,
        (callee, result): (TyId, TyId),
        args: u32,
        node: u32,
    ) -> LResult<Option<(Option<Operand>, u32)>> {
        let TyKind::FnItem { def, .. } = self.typed.types.kind(callee) else {
            return Ok(None);
        };
        // A source declaration's name is its own; an imported one's its
        // provider's symbol.
        let imported = match self.k.defs[def as usize].kind {
            crate::names::DefKind::Function => self.k.imported.symbol(def),
            _ => None,
        };
        let name = match imported.map(std::str::from_utf8) {
            Some(Ok(symbol)) => Some(symbol),
            _ if self.k.foreign.contains_key(&def) => {
                self.p.symbols.named.get(&def).map(String::as_str)
            }
            _ => None,
        };
        let Some(name) = name.filter(|name| name.starts_with("llvm.")) else {
            return Ok(None);
        };
        let hint = match name {
            "llvm.x86.sse2.pause" => Some(Assembly::Pause),
            "llvm.aarch64.isb" => Some(Assembly::Isb),
            _ => None,
        };
        let Some(hint) = hint else {
            let name = name.to_owned();
            let lowered = match self.platform {
                Platform::X86_64Linux => self.llvm_x86_call(frame, &name, (args, result), node)?,
                Platform::AArch64Linux => self.llvm_arm_call(frame, &name, (args, result), node)?,
                Platform::Wasm32Wasi => self.llvm_wasm_call(frame, &name, (args, result), node)?,
            };
            return match lowered {
                Some(lowered) => Ok(Some(lowered)),
                None => Err(self.error(frame, node, LLVM_INTRINSIC)),
            };
        };
        let asm = self.assembly(hint);
        self.emit(Inst::Asm {
            asm,
            ptr: Operand::Null,
        });
        Ok(Some((None, NONE)))
    }
}
