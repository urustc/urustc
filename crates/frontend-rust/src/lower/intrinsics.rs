//! Raw memory lowering's intrinsic calls and procedures: a call of a
//! published `ptr` function or atomic method is `call
//! @rg.intrinsic.NAME.tN`, one procedure per function item (its element
//! type's, for a `ptr` function), numbered in order of first demand
//! ([`super::helperids`]). A direct `read_volatile` or `write_volatile`
//! call of a scalar is the volatile access itself, of a zero-sized
//! element nothing; an object's, or a reified one, names its procedure.
//! A direct copy or fill of no bytes (a zero-sized element, or a count
//! written as zero) is nothing after its operands.
//!
//! The procedures are the reference's:
//!
//! - `read`, `read_unaligned`, `read_volatile`: a scalar's load (volatile
//!   for the last), an object's copy into the result (byte-aligned for the
//!   unaligned one); `write` and its twins the store or copy; a
//!   zero-sized element's procedure returns at once;
//! - `copy_nonoverlapping`: an element loop (a scalar's load and store, an
//!   object's copy); `copy`: a byte loop forward, or backward when the
//!   destination follows the source; `write_bytes`: a byte loop after the
//!   count's overflow check (unreachable past `isize::MAX` bytes);
//! - each atomic method: one block per ordering the method accepts,
//!   selected by the ordering's tag in declaration order, an invalid one
//!   aborting; the read-modify-write methods without an instruction of
//!   their own (`fetch_and` to `fetch_max`) loop on a relaxed load and a
//!   compare-exchange. The orderings print in the GNU encoding.

use super::aggr::Repr;
use super::func::Frame;
use super::helperids::Proc;
use super::{LResult, Lower, Sym, UNSUPPORTED};
use crate::lowered::{AtomicKind, AtomicOp, BinOp, ConvOp, Inst, Operand, Pred, Term, Ty};
use crate::names::NONE;
use crate::names::library::{
    ATOMIC_METHODS, PTR_COPY, PTR_COPY_NONOVERLAPPING, PTR_FNS, PTR_READ, PTR_READ_UNALIGNED,
    PTR_READ_VOLATILE, PTR_WRITE_BYTES, PTR_WRITE_UNALIGNED, PTR_WRITE_VOLATILE,
};
use crate::types::ty::{TyId, TyKind};

/// The GNU memory order of each atomic `Ordering` by its tag (`Relaxed`,
/// `Release`, `Acquire`, `AcqRel`, `SeqCst`).
const GNU_ORDER: [u8; 5] = [0, 3, 2, 4, 5];
/// The orderings a load, a store and a compare-exchange's failure accept;
/// the read-modify-write methods accept all five.
const LOAD_ORDERS: &[u8] = &[0, 2, 4];
const STORE_ORDERS: &[u8] = &[0, 1, 4];
const ALL_ORDERS: &[u8] = &[0, 1, 2, 3, 4];

/// An intrinsic's element: zero-sized, a scalar or an object.
#[derive(Clone, Copy)]
enum Elem {
    Zero,
    Scalar(Ty),
    Obj(u64, u32),
}

/// What an atomic read-modify-write loop computes from the old value and
/// the operand.
#[derive(Clone, Copy)]
enum Update {
    Bin(BinOp),
    Nand,
    /// The minimum (`Ugt` selects the operand) or maximum (`Ult`).
    Select(Pred),
}

impl Lower<'_> {
    /// The raw memory lowering intrinsic procedure function item `ty`
    /// names, made on its first use and demanded.
    pub(super) fn pa28_sym(&mut self, ty: TyId) -> Option<Sym> {
        let sym = self.pa28_item(ty)?;
        self.demand_intrinsic(sym);
        Some(sym)
    }

    /// The procedure symbol of function item value `at` of type `ty` in
    /// constant data: a raw memory lowering intrinsic's, demanded with
    /// the data's other procedures ([`Lower::demand_named`]), or
    /// [`Lower::item_sym`]'s.
    pub(super) fn data_item_sym(&mut self, at: usize, ty: TyId) -> Option<Sym> {
        self.pa28_item(ty).or_else(|| self.item_sym(at, ty))
    }

    /// Demands intrinsic `sym` once; an atomic method's abort first.
    pub(super) fn demand_intrinsic(&mut self, sym: Sym) {
        let k = (sym - crate::lowered::SYM_INTRINSIC) as usize;
        if self.demand.intrinsics.len() <= k {
            self.demand.intrinsics.resize(k + 1, false);
        }
        if std::mem::replace(&mut self.demand.intrinsics[k], true) {
            return;
        }
        self.p.symbols.intrinsics[k].1 = self.helpers.demanded;
        self.helpers.demanded += 1;
        if matches!(self.helpers.procs[k], Proc::Atomic(_)) {
            self.demand_special(crate::lowered::SYM_ABORT);
        }
        self.demand.queue.push_back(sym);
    }

    /// The raw memory lowering intrinsic procedure function item `ty`
    /// names, made on its first use.
    fn pa28_item(&mut self, ty: TyId) -> Option<Sym> {
        let TyKind::FnItem { def, targs, .. } = self.typed.types.kind(ty) else {
            return None;
        };
        let (name, proc) = match self.k.ptr_fn_index(def) {
            Some(k) => (
                PTR_FNS[k],
                Proc::Ptr(k, *self.typed.types.list(targs).first()?),
            ),
            None => {
                let k = self.k.atomic_method_index(def)?;
                (ATOMIC_METHODS[k], Proc::Atomic(k))
            }
        };
        let k = match self.helpers.items.get(&ty) {
            Some(&k) => k,
            None => {
                let k = self.p.symbols.intrinsics.len() as u32;
                self.p.symbols.intrinsics.push((name, NONE));
                self.helpers.procs.push(proc);
                self.helpers.items.insert(ty, k);
                k
            }
        };
        Some(crate::lowered::SYM_INTRINSIC + k)
    }

    /// A direct `read_volatile` or `write_volatile` call of a scalar: the
    /// volatile access itself; of a zero-sized element: its operands alone,
    /// no access (`volatile/zero-size`). An object's (a field-less enum's
    /// integer too) calls its procedure. A copy or fill of no bytes is its
    /// operands alone too (`byte-fill/runtime-zero-zst`).
    pub(super) fn inline_ptr_call(
        &mut self,
        frame: Frame,
        callee: TyId,
        args: u32,
        node: u32,
    ) -> LResult<Option<(Option<Operand>, u32)>> {
        let TyKind::FnItem { def, targs, .. } = self.typed.types.kind(callee) else {
            return Ok(None);
        };
        let k = self.k.ptr_fn_index(def);
        if matches!(
            k,
            Some(PTR_COPY | PTR_COPY_NONOVERLAPPING | PTR_WRITE_BYTES)
        ) {
            let elem = self.typed.types.list(targs)[0];
            let none = self.typed.layouts.get(elem).size == 0
                || self.operand(frame, self.b.args[args as usize + 3], node)? == Operand::Int(0);
            return Ok(none.then_some((None, NONE)));
        }
        if k != Some(PTR_READ_VOLATILE) && k != Some(PTR_WRITE_VOLATILE) {
            return Ok(None);
        }
        let elem = self.typed.types.list(targs)[0];
        let ty = match self.repr(elem) {
            Some(Repr::Scalar(ty)) => Some(ty),
            Some(Repr::Zero) => None,
            _ => return Ok(None),
        };
        // The operands are lowered already; a zero-sized value has none.
        let ptr = self.operand(frame, self.b.args[args as usize + 1], node)?;
        let Some(ty) = ty else {
            return Ok(Some((None, NONE)));
        };
        if k == Some(PTR_READ_VOLATILE) {
            let dst = self.temp();
            self.emit(Inst::LoadVolatile { dst, ty, ptr });
            return Ok(Some((Some(Operand::Temp(dst)), NONE)));
        }
        let value = self.operand(frame, self.b.args[args as usize + 2], node)?;
        self.emit(Inst::StoreVolatile { ty, value, ptr });
        Ok(Some((None, NONE)))
    }

    /// Element type `t`'s kind of value.
    fn elem(&self, t: TyId) -> Option<Elem> {
        Some(match self.repr(t)? {
            Repr::Zero => Elem::Zero,
            Repr::Scalar(ty) => Elem::Scalar(ty),
            Repr::Obj {
                size,
                abi: Some(ty),
                ..
            } if ty.size(self.platform) == size => Elem::Scalar(ty),
            Repr::Obj { abi: Some(_), .. } => return None,
            Repr::Obj {
                size,
                align,
                abi: None,
            } => Elem::Obj(size, align),
        })
    }

    /// Raw memory lowering intrinsic procedure `sym`.
    pub(super) fn pa28_procedure(&mut self, sym: Sym, proc: Proc) -> LResult<()> {
        self.begin();
        match proc {
            Proc::Ptr(k, elem) => {
                let unsupported = || super::LowerError::new(0, 0, UNSUPPORTED);
                let size = self.typed.layouts.get(elem).size;
                let elem = self.elem(elem).ok_or_else(unsupported)?;
                match k {
                    PTR_COPY_NONOVERLAPPING | PTR_COPY | PTR_WRITE_BYTES => {
                        self.ptr_loop(sym, k, elem, size)
                    }
                    _ => self.ptr_access(sym, k, elem),
                }
            }
            Proc::Atomic(k) => self.atomic_procedure(sym, k),
            Proc::SliceRead(..) => unreachable!("a slice read's procedure is its own"),
        }
        Ok(())
    }

    /// A `read` or `write` procedure (`k` even reads).
    fn ptr_access(&mut self, sym: Sym, k: usize, elem: Elem) {
        let first = self.p.types.len() as u32;
        let volatile = k <= PTR_WRITE_VOLATILE;
        let reads = matches!(k, PTR_READ_VOLATILE | PTR_READ | PTR_READ_UNALIGNED);
        let unaligned = k == PTR_READ_UNALIGNED || k == PTR_WRITE_UNALIGNED;
        let ret = match elem {
            Elem::Zero => {
                self.p.types.push(Ty::Ptr);
                self.terminate(Term::ReturnVoid);
                Ty::Void
            }
            Elem::Scalar(ty) if reads => {
                self.p.types.push(Ty::Ptr);
                let dst = self.temp();
                let ptr = Operand::Param(0);
                self.emit(match volatile {
                    true => Inst::LoadVolatile { dst, ty, ptr },
                    false => Inst::LoadPtr { dst, ty, ptr },
                });
                self.terminate(Term::Return {
                    ty,
                    value: Operand::Temp(dst),
                });
                ty
            }
            Elem::Scalar(ty) => {
                self.p.types.extend([Ty::Ptr, ty]);
                let (value, ptr) = (Operand::Param(1), Operand::Param(0));
                self.emit(match volatile {
                    true => Inst::StoreVolatile { ty, value, ptr },
                    false => Inst::StorePtr { ty, value, ptr },
                });
                self.terminate(Term::ReturnVoid);
                Ty::Void
            }
            Elem::Obj(size, align) => {
                match reads {
                    true => self.push_result_place(),
                    false => self.p.types.push(Ty::Ptr),
                }
                self.p.types.push(Ty::Ptr);
                if volatile {
                    let transfer = (Operand::Param(1), Operand::Param(0));
                    self.volatile_units((size, align), transfer, reads);
                } else {
                    let align = if unaligned { 1 } else { align };
                    self.copy_obj(size, align, Operand::Param(1), Operand::Param(0));
                }
                self.terminate(Term::ReturnVoid);
                Ty::Void
            }
        };
        let count = self.p.types.len() as u32 - first;
        self.finish(sym, first, count, ret, false, false);
    }

    /// A volatile transfer of an object from address `from` to `to`: a
    /// loop over its units, integers of its alignment (at most 8 bytes),
    /// each load (`reads`) or store volatile (the reference's: `index
    /// u32 %p1, %i`).
    pub(super) fn volatile_units(
        &mut self,
        (size, align): (u64, u32),
        (from, to): (Operand, Operand),
        reads: bool,
    ) {
        let unit = match align {
            1 => Ty::U8,
            2 => Ty::U16,
            4 => Ty::U32,
            _ => Ty::I64,
        };
        let count = self.p.int(u128::from(size / u64::from(align.min(8))));
        let counter = self.slot(self.word);
        let (head, body, exit) = (self.label(), self.label(), self.label());
        self.store(self.word, Operand::Int(0), counter);
        self.terminate(Term::Jump(head));
        self.start(head);
        let i = self.load(self.word, counter);
        let more = self.cmp(Pred::Ult, self.word, i, count);
        self.terminate(Term::Branch {
            cond: more,
            then: body,
            els: exit,
        });
        self.start(body);
        let [src, dst] = [from, to].map(|base| {
            let dst = self.temp();
            self.emit(Inst::IndexOf {
                dst,
                ty: unit,
                base,
                offset: i,
            });
            Operand::Temp(dst)
        });
        let dst_value = self.temp();
        self.emit(match reads {
            true => Inst::LoadVolatile {
                dst: dst_value,
                ty: unit,
                ptr: src,
            },
            false => Inst::LoadPtr {
                dst: dst_value,
                ty: unit,
                ptr: src,
            },
        });
        let value = Operand::Temp(dst_value);
        self.emit(match reads {
            true => Inst::StorePtr {
                ty: unit,
                value,
                ptr: dst,
            },
            false => Inst::StoreVolatile {
                ty: unit,
                value,
                ptr: dst,
            },
        });
        let next = self.bin(BinOp::Add, self.word, i, Operand::Int(1));
        self.store(self.word, next, counter);
        self.terminate(Term::Jump(head));
        self.start(exit);
    }

    /// A `copy_nonoverlapping`, `copy` or `write_bytes` procedure over
    /// `size`-byte elements.
    fn ptr_loop(&mut self, sym: Sym, k: usize, elem: Elem, size: u64) {
        let first = self.p.types.len() as u32;
        let fill = if k == PTR_WRITE_BYTES {
            Ty::U8
        } else {
            Ty::Ptr
        };
        self.p.types.extend([Ty::Ptr, fill, self.word]);
        match elem {
            Elem::Zero => self.terminate(Term::ReturnVoid),
            _ if k == PTR_COPY_NONOVERLAPPING => self.copy_elements(elem, size),
            _ if k == PTR_COPY => self.copy_bytes(size),
            _ => self.fill_bytes(size),
        }
        self.finish(sym, first, 3, Ty::Void, false, false);
    }

    /// `copy_nonoverlapping`'s loop: element `i` of `%p2` at `i * size`.
    fn copy_elements(&mut self, elem: Elem, size: u64) {
        let counter = self.slot(self.word);
        let (head, body, exit) = (self.label(), self.label(), self.label());
        self.store(self.word, Operand::Int(0), counter);
        self.terminate(Term::Jump(head));
        self.start(head);
        let i = self.load(self.word, counter);
        let more = self.cmp(Pred::Ult, self.word, i, Operand::Param(2));
        self.terminate(Term::Branch {
            cond: more,
            then: body,
            els: exit,
        });
        self.start(body);
        let size = self.p.int(u128::from(size));
        let offset = self.bin(BinOp::Mul, self.word, i, size);
        let src = self.index(Operand::Param(0), offset);
        let dst = self.index(Operand::Param(1), offset);
        match elem {
            Elem::Scalar(ty) => {
                // The copy is of bytes, whatever they are: a `bool`'s is
                // its byte, which a load as a truth value would reduce
                // to its low bit.
                let ty = if ty == Ty::I1 { Ty::U8 } else { ty };
                let value = self.load_ptr(ty, src);
                self.emit(Inst::StorePtr {
                    ty,
                    value,
                    ptr: dst,
                });
            }
            Elem::Obj(size, align) => self.copy_obj(size, align, src, dst),
            Elem::Zero => {}
        }
        let next = self.bin(BinOp::Add, self.word, i, Operand::Int(1));
        self.store(self.word, next, counter);
        self.terminate(Term::Jump(head));
        self.start(exit);
        self.terminate(Term::ReturnVoid);
    }

    /// `copy`'s byte loops: forward, or backward when the destination
    /// follows the source.
    fn copy_bytes(&mut self, size: u64) {
        let counter = self.slot(self.word);
        let [
            exit,
            some,
            forward,
            backward,
            f_head,
            f_body,
            b_head,
            b_body,
        ] = [(); 8].map(|()| self.label());
        let size = self.p.int(u128::from(size));
        let bytes = self.bin(BinOp::Mul, self.word, Operand::Param(2), size);
        let none = self.cmp(Pred::Eq, self.word, bytes, Operand::Int(0));
        self.terminate(Term::Branch {
            cond: none,
            then: exit,
            els: some,
        });
        self.start(some);
        let after = self.cmp(Pred::Ugt, Ty::Ptr, Operand::Param(1), Operand::Param(0));
        self.terminate(Term::Branch {
            cond: after,
            then: backward,
            els: forward,
        });
        self.start(forward);
        self.store(self.word, Operand::Int(0), counter);
        self.terminate(Term::Jump(f_head));
        self.start(f_head);
        let i = self.load(self.word, counter);
        let more = self.cmp(Pred::Ult, self.word, i, bytes);
        self.terminate(Term::Branch {
            cond: more,
            then: f_body,
            els: exit,
        });
        self.start(f_body);
        self.copy_byte(i);
        let next = self.bin(BinOp::Add, self.word, i, Operand::Int(1));
        self.store(self.word, next, counter);
        self.terminate(Term::Jump(f_head));
        self.start(backward);
        self.store(self.word, bytes, counter);
        self.terminate(Term::Jump(b_head));
        self.start(b_head);
        let left = self.load(self.word, counter);
        let more = self.cmp(Pred::Ne, self.word, left, Operand::Int(0));
        self.terminate(Term::Branch {
            cond: more,
            then: b_body,
            els: exit,
        });
        self.start(b_body);
        let i = self.bin(BinOp::Sub, self.word, left, Operand::Int(1));
        self.copy_byte(i);
        self.store(self.word, i, counter);
        self.terminate(Term::Jump(b_head));
        self.start(exit);
        self.terminate(Term::ReturnVoid);
    }

    /// Copies byte `i` of `%p0` to `%p1`.
    fn copy_byte(&mut self, i: Operand) {
        let src = self.index(Operand::Param(0), i);
        let dst = self.index(Operand::Param(1), i);
        let byte = self.load_ptr(Ty::U8, src);
        self.emit(Inst::StorePtr {
            ty: Ty::U8,
            value: byte,
            ptr: dst,
        });
    }

    /// `write_bytes`'s byte loop after the count's overflow check.
    fn fill_bytes(&mut self, size: u64) {
        let counter = self.slot(self.word);
        let [overflow, fits, head, body, exit] = [(); 5].map(|()| self.label());
        let limit = self.p.int(u128::from(i64::MAX as u64 / size));
        let over = self.cmp(Pred::Ugt, self.word, Operand::Param(2), limit);
        self.terminate(Term::Branch {
            cond: over,
            then: overflow,
            els: fits,
        });
        self.start(overflow);
        self.terminate(Term::Unreachable);
        self.start(fits);
        let size = self.p.int(u128::from(size));
        let bytes = self.bin(BinOp::Mul, self.word, Operand::Param(2), size);
        self.store(self.word, Operand::Int(0), counter);
        self.terminate(Term::Jump(head));
        self.start(head);
        let i = self.load(self.word, counter);
        let more = self.cmp(Pred::Ult, self.word, i, bytes);
        self.terminate(Term::Branch {
            cond: more,
            then: body,
            els: exit,
        });
        self.start(body);
        let dst = self.index(Operand::Param(0), i);
        self.emit(Inst::StorePtr {
            ty: Ty::U8,
            value: Operand::Param(1),
            ptr: dst,
        });
        let next = self.bin(BinOp::Add, self.word, i, Operand::Int(1));
        self.store(self.word, next, counter);
        self.terminate(Term::Jump(head));
        self.start(exit);
        self.terminate(Term::ReturnVoid);
    }

    /// Atomic method `k`'s procedure: a block per accepted ordering, an
    /// invalid one aborting.
    fn atomic_procedure(&mut self, sym: Sym, k: usize) {
        let first = self.p.types.len() as u32;
        self.f.panic = self.label();
        let name = ATOMIC_METHODS[k];
        let (params, ret): (&[Ty], Ty) = match name {
            "load" => (&[Ty::Ptr, Ty::U8], Ty::U32),
            "store" => (&[Ty::Ptr, Ty::U32, Ty::U8], Ty::Void),
            "compare_exchange" | "compare_exchange_weak" => (
                &[Ty::Ptr, Ty::Ptr, Ty::U32, Ty::U32, Ty::U8, Ty::U8],
                Ty::Void,
            ),
            _ => (&[Ty::Ptr, Ty::U32, Ty::U8], Ty::U32),
        };
        self.p.types.extend_from_slice(params);
        if ret == Ty::Void && name != "store" {
            self.compare_exchange_procedure();
        } else {
            let orders = match name {
                "load" => LOAD_ORDERS,
                "store" => STORE_ORDERS,
                _ => ALL_ORDERS,
            };
            let update = match name {
                "fetch_and" => Some(Update::Bin(BinOp::And)),
                "fetch_or" => Some(Update::Bin(BinOp::Or)),
                "fetch_xor" => Some(Update::Bin(BinOp::Xor)),
                "fetch_nand" => Some(Update::Nand),
                "fetch_min" => Some(Update::Select(Pred::Ugt)),
                "fetch_max" => Some(Update::Select(Pred::Ult)),
                _ => None,
            };
            let state = update.map(|_| self.slot(Ty::U32));
            let order = Operand::Param(params.len() as u32 - 1);
            for &tag in orders {
                let (take, next) = (self.label(), self.label());
                let selected = self.cmp(Pred::Eq, Ty::U8, order, Operand::Int(u32::from(tag)));
                self.terminate(Term::Branch {
                    cond: selected,
                    then: take,
                    els: next,
                });
                self.start(take);
                let gnu = GNU_ORDER[tag as usize];
                match (update, state) {
                    (Some(update), Some(state)) => self.atomic_loop(update, state, gnu),
                    _ => self.atomic_access(name, gnu),
                }
                self.start(next);
            }
        }
        let abort = self.f.panic;
        self.terminate(Term::Jump(abort));
        self.panic_block();
        let count = params.len() as u32;
        self.finish(sym, first, count, ret, false, false);
    }

    /// An atomic access with its own instruction under GNU order `gnu`.
    fn atomic_access(&mut self, name: &str, gnu: u8) {
        let (ptr, value) = (Operand::Param(0), Operand::Param(1));
        let result = match name {
            "load" => self.atomic(
                AtomicKind::Load,
                [ptr, Operand::Int(0), Operand::Int(0)],
                (gnu, 0),
            ),
            "store" => {
                self.atomic(AtomicKind::Store, [ptr, value, Operand::Int(0)], (gnu, 0));
                self.terminate(Term::ReturnVoid);
                return;
            }
            "swap" => self.atomic(
                AtomicKind::Exchange,
                [ptr, value, Operand::Int(0)],
                (gnu, 0),
            ),
            "fetch_add" => {
                let new = self.atomic(
                    AtomicKind::AddFetch,
                    [ptr, value, Operand::Int(0)],
                    (gnu, 0),
                );
                self.bin(BinOp::Sub, Ty::U32, new, value)
            }
            _ => {
                let negated = self.bin(BinOp::Sub, Ty::U32, Operand::Int(0), value);
                let new = self.atomic(
                    AtomicKind::AddFetch,
                    [ptr, negated, Operand::Int(0)],
                    (gnu, 0),
                );
                self.bin(BinOp::Add, Ty::U32, new, value)
            }
        };
        self.terminate(Term::Return {
            ty: Ty::U32,
            value: result,
        });
    }

    /// A read-modify-write loop: a relaxed load into `state`, then the
    /// update's compare-exchange under `gnu` until it succeeds.
    fn atomic_loop(&mut self, update: Update, state: u32, gnu: u8) {
        let (ptr, value) = (Operand::Param(0), Operand::Param(1));
        let (head, done) = (self.label(), self.label());
        let old = self.atomic(
            AtomicKind::Load,
            [ptr, Operand::Int(0), Operand::Int(0)],
            (0, 0),
        );
        self.store(Ty::U32, old, state);
        let expected = self.slot_addr(state);
        self.terminate(Term::Jump(head));
        self.start(head);
        let old = self.load(Ty::U32, state);
        let new = match update {
            Update::Bin(op) => self.bin(op, Ty::U32, old, value),
            Update::Nand => {
                let both = self.bin(BinOp::And, Ty::U32, old, value);
                self.bin(BinOp::Xor, Ty::U32, both, Operand::Int(u32::MAX))
            }
            Update::Select(pred) => {
                let take = self.cmp(pred, Ty::U32, old, value);
                let take = self.convert(ConvOp::TruncExact, Ty::U32, Ty::I64, take);
                let mask = self.bin(BinOp::Sub, Ty::U32, Operand::Int(0), take);
                let diff = self.bin(BinOp::Xor, Ty::U32, old, value);
                let pick = self.bin(BinOp::And, Ty::U32, diff, mask);
                self.bin(BinOp::Xor, Ty::U32, old, pick)
            }
        };
        let swapped = self.atomic(AtomicKind::CompareExchange, [ptr, expected, new], (gnu, 0));
        self.terminate(Term::Branch {
            cond: swapped,
            then: done,
            els: head,
        });
        self.start(done);
        self.terminate(Term::Return {
            ty: Ty::U32,
            value: old,
        });
    }

    /// `compare_exchange`'s body: a block per accepted (success, failure)
    /// pair, writing the `Result<u32, u32>` through `%p0`.
    fn compare_exchange_procedure(&mut self) {
        let state = self.slot(Ty::U32);
        self.store(Ty::U32, Operand::Param(2), state);
        let expected = self.slot_addr(state);
        for &success in ALL_ORDERS {
            for &failure in LOAD_ORDERS {
                let (take, next) = (self.label(), self.label());
                let s = self.cmp(
                    Pred::Eq,
                    Ty::U8,
                    Operand::Param(4),
                    Operand::Int(u32::from(success)),
                );
                let f = self.cmp(
                    Pred::Eq,
                    Ty::U8,
                    Operand::Param(5),
                    Operand::Int(u32::from(failure)),
                );
                let both = self.bin(BinOp::And, Ty::I64, s, f);
                self.terminate(Term::Branch {
                    cond: both,
                    then: take,
                    els: next,
                });
                self.start(take);
                let (ok, err) = (self.label(), self.label());
                let orders = (GNU_ORDER[success as usize], GNU_ORDER[failure as usize]);
                let swapped = self.atomic(
                    AtomicKind::CompareExchange,
                    [Operand::Param(1), expected, Operand::Param(3)],
                    orders,
                );
                let found = self.load(Ty::U32, state);
                self.terminate(Term::Branch {
                    cond: swapped,
                    then: ok,
                    els: err,
                });
                for (label, tag) in [(ok, 0), (err, 1)] {
                    self.start(label);
                    self.emit(Inst::StorePtr {
                        ty: Ty::I64,
                        value: Operand::Int(tag),
                        ptr: Operand::Param(0),
                    });
                    let payload = self.index(Operand::Param(0), Operand::Int(8));
                    self.emit(Inst::StorePtr {
                        ty: Ty::U32,
                        value: found,
                        ptr: payload,
                    });
                    self.terminate(Term::ReturnVoid);
                }
                self.start(next);
            }
        }
    }

    /// An atomic operation on `[ptr, a, b]` under GNU orders `(order,
    /// failure)`; its result (none for a store).
    fn atomic(
        &mut self,
        kind: AtomicKind,
        [ptr, a, b]: [Operand; 3],
        (order, failure): (u8, u8),
    ) -> Operand {
        let at = self.p.atomics.len() as u32;
        self.p.atomics.push(AtomicOp {
            kind,
            ty: Ty::U32,
            ptr,
            a,
            b,
            order,
            failure,
        });
        let dst = if kind == AtomicKind::Store {
            0
        } else {
            self.temp()
        };
        self.emit(Inst::Atomic { dst, at });
        Operand::Temp(dst)
    }

    fn index(&mut self, base: Operand, offset: Operand) -> Operand {
        let dst = self.temp();
        self.emit(Inst::Index { dst, base, offset });
        Operand::Temp(dst)
    }

    pub(super) fn load_ptr(&mut self, ty: Ty, ptr: Operand) -> Operand {
        let dst = self.temp();
        self.emit(Inst::LoadPtr { dst, ty, ptr });
        Operand::Temp(dst)
    }
}
