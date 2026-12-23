//! The library comparison methods' procedures: an instance of a
//! `PartialEq`, `PartialOrd` or `Ord` method without a source body, as
//! the reference lowers it (fixtures `comparison/`, `ordering/`,
//! `ord-helpers/`; [`crate::types::CmpBody`]).
//!
//! - A primitive's `eq`, `ne`, `lt`, `le`, `gt` and `ge` read both
//!   referents and return the builtin comparison; its `partial_cmp`
//!   tests `<`, `==`, then `>`, building `Some(Less)`, `Some(Equal)`,
//!   `Some(Greater)` or `None` in the result; its `cmp` is closure
//!   typing's.
//! - A reference's method reads both referents' addresses and calls the
//!   referents' same method.
//! - A provided method calls the required one: `ne` is `!eq`; `lt`,
//!   `le`, `gt` and `ge` match `partial_cmp`'s `Option<Ordering>`; `min`
//!   and `max` match `cmp`'s `Ordering` (an equal pair gives `min` its
//!   first input, `max` its second); `clamp` asserts `min <= max`, then
//!   tests `self < min` and `self > max`, aborting on invalid bounds.
//!
//! Each procedure's callees are the instances mono demanded for it
//! ([`crate::monomorphization::Mono::lib_callees`]), in call order.

use super::aggr::Repr;
use super::{LResult, Lower, LowerError, UNSUPPORTED};
use crate::lowered::{Inst, Operand, Pred, Term, Ty};
use crate::names::NONE;
use crate::names::library::{CMP_ORD, CMP_PARTIAL_EQ, CMP_PARTIAL_ORD};
use crate::syntax::BinOp;
use crate::types::CmpBody;
use crate::types::ty::{TyId, TyKind};

/// `Ordering`'s bits: `Less`, `Equal`, `Greater`.
const LESS: u128 = 0xFF;
const EQUAL: u128 = 0;
const GREATER: u128 = 1;

/// How a value of a type passes and is held.
#[derive(Clone, Copy)]
pub(super) enum Held {
    /// A scalar in a scalar slot.
    Scalar(Ty),
    /// A field-less enum passed as its integer in an object slot.
    Abi(Ty, u64, u32),
    /// An object passed by address.
    Obj(u64, u32),
}

impl Lower<'_> {
    /// Whether instance `i` is a library comparison method's.
    pub(super) fn is_cmp_instance(&self, i: u32) -> bool {
        self.mono.lib_callees.contains_key(&i)
    }

    /// Lowers library comparison instance `i`.
    pub(super) fn cmp_instance(&mut self, i: u32) -> LResult<()> {
        let unsupported = || LowerError::new(0, 0, UNSUPPORTED);
        let instance = self.mono.instances[i as usize];
        let proc = self
            .mono
            .lib_callees
            .get(&i)
            .cloned()
            .ok_or_else(unsupported)?;
        let (body, callees) = (proc.body, proc.callees);
        if matches!(
            body,
            CmpBody::Identity | CmpBody::IterForward | CmpBody::RangeNext
        ) {
            return self.iter_instance(i, body, &callees);
        }
        if matches!(
            body,
            CmpBody::SliceInto
                | CmpBody::ArrayInto
                | CmpBody::SliceNext
                | CmpBody::IterClone
                | CmpBody::CopyClone
        ) {
            return self.slice_iter_instance(i, body);
        }
        let (bit, index, _) = self
            .typed
            .cmp_method_of(instance.def)
            .ok_or_else(unsupported)?;
        let types = &self.typed.types;
        let TyKind::FnItem { sig, targs, .. } = types.kind(instance.item) else {
            return Err(unsupported());
        };
        let TyKind::Function { params, result, .. } = types.kind(sig) else {
            return Err(unsupported());
        };
        let params = types.list(params).to_vec();
        let self_ty = types.list(targs)[0];
        match body {
            CmpBody::Primitive | CmpBody::Discriminant if bit == CMP_ORD && index == 0 => {
                self.scalar_cmp(i, self_ty)
            }
            CmpBody::Primitive | CmpBody::Discriminant if bit == CMP_PARTIAL_ORD && index == 0 => {
                self.primitive_partial_cmp(i, self_ty, result)
            }
            CmpBody::Primitive | CmpBody::Discriminant => {
                self.primitive_relation(i, self_ty, relation(bit, index).ok_or_else(unsupported)?)
            }
            CmpBody::Forward => self.forward_cmp(i, (&params, result), &callees),
            CmpBody::Provided => match (bit, index) {
                (CMP_PARTIAL_EQ, 1) => self.provided_ne(i, &params, &callees),
                (CMP_PARTIAL_ORD, 1..=4) => self.provided_relation(i, index, &params, &callees),
                (CMP_ORD, 1 | 2) => {
                    self.provided_min_max(i, index == 2, (self_ty, proc.drop), &callees)
                }
                (CMP_ORD, 3) => self.provided_clamp(i, (self_ty, proc.drop), &callees),
                _ => Err(unsupported()),
            },
            CmpBody::Sequence => {
                let &[callee] = &callees[..] else {
                    return Err(unsupported());
                };
                self.sequence_cmp(i, bit, (&params, result), callee)
            }
            CmpBody::Derived => self.derived_eq(i, self_ty, &callees),
            _ => Err(unsupported()),
        }
    }

    /// Lowers a library iteration instance: the blanket `into_iter`
    /// returns its input (spilled, moved to a fresh slot, copied out:
    /// the reference's `@rg.<into_iter>.iN`); `&mut I`'s `next` reads
    /// the referent's address through its receiver and calls `I`'s
    /// `next` with it.
    fn iter_instance(&mut self, i: u32, body: CmpBody, callees: &[u32]) -> LResult<()> {
        let unsupported = || LowerError::new(0, 0, UNSUPPORTED);
        let instance = self.mono.instances[i as usize];
        let types = &self.typed.types;
        let TyKind::FnItem { sig, .. } = types.kind(instance.item) else {
            return Err(unsupported());
        };
        let TyKind::Function { params, result, .. } = types.kind(sig) else {
            return Err(unsupported());
        };
        let input = types.list(params)[0];
        if body == CmpBody::RangeNext {
            let TyKind::Reference { referent, .. } = types.kind(input) else {
                return Err(unsupported());
            };
            return self.range_next(i, (referent, result));
        }
        if body == CmpBody::Identity {
            if matches!(self.repr(input), Some(Repr::Zero)) {
                self.begin();
                let first = self.p.types.len() as u32;
                self.terminate(Term::ReturnVoid);
                self.finish(
                    crate::lowered::SYM_INST + i,
                    first,
                    0,
                    Ty::Void,
                    false,
                    false,
                );
                return Ok(());
            }
            let (held, first, slots) = self.begin_helper(input, 1)?;
            self.return_held(held, slots[0], (&slots, NONE));
            self.finish_helper(i, held, first, 1);
            return Ok(());
        }
        let &[callee] = callees else {
            return Err(unsupported());
        };
        let held = self.held(result)?;
        let out = u32::from(matches!(held, Held::Obj(..)));
        self.begin();
        let first = self.p.types.len() as u32;
        self.p
            .types
            .extend(std::iter::repeat_n(Ty::Ptr, out as usize + 1));
        let slot = self.slot(Ty::Ptr);
        self.store(Ty::Ptr, Operand::Param(out), slot);
        let at = self.load(Ty::Ptr, slot);
        let inner = self.temp();
        self.emit(Inst::LoadPtr {
            dst: inner,
            ty: Ty::Ptr,
            ptr: at,
        });
        match held {
            Held::Obj(size, align) => {
                let value = self.obj_slot(size, align);
                let dst = self.slot_addr(value);
                self.lib_call(callee, &[dst, Operand::Temp(inner)], Ty::Void);
                let src = self.slot_addr(value);
                self.copy_obj(size, align, src, Operand::Param(0));
                self.terminate(Term::ReturnVoid);
                self.finish(
                    crate::lowered::SYM_INST + i,
                    first,
                    2,
                    Ty::Void,
                    false,
                    false,
                );
            }
            held => {
                let ty = Self::passed(held);
                let value = self.lib_call(callee, &[Operand::Temp(inner)], ty);
                self.terminate(Term::Return { ty, value });
                self.finish(crate::lowered::SYM_INST + i, first, 1, ty, false, false);
            }
        }
        Ok(())
    }

    /// `Range<int>`'s `next` (the reference's procedure): the receiver
    /// spilled and read back; `start < end` steps the stored `start` by
    /// one (checked: the shared abort block) and returns `Some(start)`,
    /// else `None`, each built in its own slot and copied to the result.
    fn range_next(&mut self, i: u32, (range, result): (TyId, TyId)) -> LResult<()> {
        let unsupported = || LowerError::new(0, 0, UNSUPPORTED);
        let types = &self.typed.types;
        let TyKind::Adt { targs, .. } = types.kind(range) else {
            return Err(unsupported());
        };
        let int = types.list(targs)[0];
        let (Held::Scalar(vty), Held::Obj(size, align)) = (self.held(int)?, self.held(result)?)
        else {
            return Err(unsupported());
        };
        let end_offset = self.typed.layouts.offset(range, 1);
        let payload = self.typed.layouts.offset(result, 0);
        self.begin();
        let first = self.p.types.len() as u32;
        self.p.types.extend([Ty::Ptr, Ty::Ptr]);
        let receiver = self.slot(Ty::Ptr);
        self.store(Ty::Ptr, Operand::Param(1), receiver);
        let at = self.load(Ty::Ptr, receiver);
        let end_at = self.temp();
        self.emit(Inst::Index {
            dst: end_at,
            base: at,
            offset: Operand::Int(end_offset as u32),
        });
        let start = self.temp();
        self.emit(Inst::LoadPtr {
            dst: start,
            ty: vty,
            ptr: at,
        });
        let end = self.temp();
        self.emit(Inst::LoadPtr {
            dst: end,
            ty: vty,
            ptr: Operand::Temp(end_at),
        });
        let (start, end) = (Operand::Temp(start), Operand::Temp(end));
        let cond = self
            .scalar_op(BinOp::Lt, (int, vty, start), (int, vty, end))
            .ok_or_else(unsupported)?;
        let (none, some) = (self.label(), self.label());
        self.terminate(Term::Branch {
            cond,
            then: some,
            els: none,
        });
        self.start(none);
        let option = self.obj_slot(size, align);
        self.store(Ty::I64, Operand::Int(0), option);
        let src = self.slot_addr(option);
        self.copy_obj(size, align, src, Operand::Param(0));
        self.terminate(Term::ReturnVoid);
        self.start(some);
        let one = self.p.int(1);
        let next = self
            .scalar_op(BinOp::Add, (int, vty, start), (int, vty, one))
            .ok_or_else(unsupported)?;
        self.emit(Inst::StorePtr {
            ty: vty,
            value: next,
            ptr: at,
        });
        let option = self.obj_slot(size, align);
        self.store(Ty::I64, Operand::Int(1), option);
        let base = self.slot_addr(option);
        let dst = self.temp();
        self.emit(Inst::Index {
            dst,
            base,
            offset: Operand::Int(payload as u32),
        });
        self.emit(Inst::StorePtr {
            ty: vty,
            value: start,
            ptr: Operand::Temp(dst),
        });
        let src = self.slot_addr(option);
        self.copy_obj(size, align, src, Operand::Param(0));
        self.terminate(Term::ReturnVoid);
        self.panic_block();
        self.finish(
            crate::lowered::SYM_INST + i,
            first,
            2,
            Ty::Void,
            false,
            false,
        );
        Ok(())
    }

    /// How a value of type `t` is held.
    pub(super) fn held(&self, t: TyId) -> LResult<Held> {
        match self.repr(t) {
            Some(Repr::Scalar(ty)) => Ok(Held::Scalar(ty)),
            Some(Repr::Obj {
                size,
                align,
                abi: Some(ty),
            }) => Ok(Held::Abi(ty, size, align)),
            Some(Repr::Obj {
                size,
                align,
                abi: None,
            }) => Ok(Held::Obj(size, align)),
            _ => Err(LowerError::new(0, 0, UNSUPPORTED)),
        }
    }

    /// The parameter type a held value passes as.
    pub(super) fn passed(held: Held) -> Ty {
        match held {
            Held::Scalar(ty) | Held::Abi(ty, ..) => ty,
            Held::Obj(..) => Ty::Ptr,
        }
    }

    /// Spills parameter `param` holding a value held as `held` into a
    /// fresh slot.
    fn spill(&mut self, param: u32, held: Held) -> u32 {
        match held {
            Held::Scalar(ty) => {
                let slot = self.slot(ty);
                self.store(ty, Operand::Param(param), slot);
                slot
            }
            Held::Abi(ty, size, align) => {
                let slot = self.obj_slot(size, align);
                self.store(ty, Operand::Param(param), slot);
                slot
            }
            Held::Obj(size, align) => {
                let slot = self.obj_slot(size, align);
                let dst = self.slot_addr(slot);
                self.copy_obj(size, align, Operand::Param(param), dst);
                slot
            }
        }
    }

    pub(super) fn copy_obj(&mut self, size: u64, align: u32, src: Operand, dst: Operand) {
        let obj = self.p.objs.len() as u32;
        self.p.objs.push((size, align));
        self.emit(Inst::CopyObj { obj, src, dst });
    }

    /// A direct call of `sym` with `args`, returning `ret`.
    pub(super) fn lib_call(&mut self, sym: u32, args: &[Operand], ret: Ty) -> Operand {
        self.demand_proc(sym);
        self.p.args.extend_from_slice(args);
        let call = self.call_site(Operand::Sym(sym), args.len() as u32, u32::MAX, false);
        let dst = if ret == Ty::Void { 0 } else { self.temp() };
        self.emit(Inst::Call { dst, ret, call });
        Operand::Temp(dst)
    }

    /// `%dst = cmp eq ty a, bits` (no conversion: a branch condition).
    fn cmp_eq(&mut self, ty: Ty, a: Operand, bits: u128) -> Operand {
        let dst = self.temp();
        let b = self.p.int(bits);
        self.emit(Inst::Cmp {
            dst,
            pred: Pred::Eq,
            ty,
            a,
            b,
        });
        Operand::Temp(dst)
    }

    /// Two pointer parameters (from `first`) spilled to slots.
    fn spill_ptrs(&mut self, first: u32) -> [u32; 2] {
        let a = self.slot(Ty::Ptr);
        let b = self.slot(Ty::Ptr);
        self.store(Ty::Ptr, Operand::Param(first), a);
        self.store(Ty::Ptr, Operand::Param(first + 1), b);
        [a, b]
    }

    /// Begins a procedure over parameters `params` (after `out` result
    /// addresses), each spilled to its slot: `(first type, spilled)`.
    pub(super) fn begin_params(
        &mut self,
        out: u32,
        params: &[TyId],
    ) -> LResult<(u32, Vec<(u32, Held)>)> {
        let held: Vec<Held> = params
            .iter()
            .map(|&p| self.held(p))
            .collect::<LResult<_>>()?;
        self.begin();
        let first = self.p.types.len() as u32;
        self.p
            .types
            .extend(std::iter::repeat_n(Ty::Ptr, out as usize));
        self.p.types.extend(held.iter().map(|&h| Self::passed(h)));
        let spilled = held
            .iter()
            .enumerate()
            .map(|(k, &h)| (self.spill(out + k as u32, h), h))
            .collect();
        Ok((first, spilled))
    }

    /// A spilled parameter read as a call argument: a scalar loaded, an
    /// object (a wide reference) copied to a fresh slot, whose address
    /// [`Lower::arg_operand`] takes at the call.
    fn read_arg(&mut self, (slot, held): (u32, Held)) -> Result<Operand, u32> {
        match held {
            Held::Scalar(ty) | Held::Abi(ty, ..) => Ok(self.load(ty, slot)),
            Held::Obj(size, align) => {
                let copy = self.obj_slot(size, align);
                let src = self.slot_addr(slot);
                let dst = self.slot_addr(copy);
                self.copy_obj(size, align, src, dst);
                Err(copy)
            }
        }
    }

    /// The operand of argument `arg` read by [`Lower::read_arg`].
    fn arg_operand(&mut self, arg: Result<Operand, u32>) -> Operand {
        match arg {
            Ok(value) => value,
            Err(copy) => self.slot_addr(copy),
        }
    }

    /// The value pointed to by the pointer in `slot`.
    fn read_through(&mut self, slot: u32, ty: Ty) -> Operand {
        let ptr = self.load(Ty::Ptr, slot);
        let dst = self.temp();
        self.emit(Inst::LoadPtr { dst, ty, ptr });
        Operand::Temp(dst)
    }

    /// The values of both referents of type `t` whose pointers `slots`
    /// hold, as compared: a primitive read through its pointer; an
    /// `Ordering` copied to its own slot (both first), then read as the
    /// `i8` its comparisons use.
    fn read_pair(&mut self, t: TyId, slots: [u32; 2]) -> LResult<(TyId, Ty, Operand, Operand)> {
        match self.held(t)? {
            Held::Scalar(vty) => {
                let a = self.read_through(slots[0], vty);
                let b = self.read_through(slots[1], vty);
                Ok((t, vty, a, b))
            }
            Held::Abi(vty, size, align) => {
                let copies = slots.map(|slot| {
                    let ptr = self.load(Ty::Ptr, slot);
                    let copy = self.obj_slot(size, align);
                    let dst = self.slot_addr(copy);
                    self.copy_obj(size, align, ptr, dst);
                    copy
                });
                let a = self.load(vty, copies[0]);
                let b = self.load(vty, copies[1]);
                Ok((
                    crate::types::ty::int_ty(crate::literal::IntTy::I8),
                    vty,
                    a,
                    b,
                ))
            }
            Held::Obj(..) => Err(LowerError::new(0, 0, UNSUPPORTED)),
        }
    }

    /// A primitive's or `Ordering`'s `eq`, `ne`, `lt`, `le`, `gt` or
    /// `ge`: both referents read, then the builtin comparison.
    fn primitive_relation(&mut self, i: u32, t: TyId, op: BinOp) -> LResult<()> {
        self.begin();
        let first = self.p.types.len() as u32;
        self.p.types.extend([Ty::Ptr, Ty::Ptr]);
        let slots = self.spill_ptrs(0);
        let (t, vty, a, b) = self.read_pair(t, slots)?;
        let value = self
            .scalar_op(op, (t, vty, a), (t, vty, b))
            .ok_or_else(|| LowerError::new(0, 0, UNSUPPORTED))?;
        self.terminate(Term::Return { ty: Ty::I1, value });
        self.finish(crate::lowered::SYM_INST + i, first, 2, Ty::I1, false, false);
        Ok(())
    }

    /// A primitive's `partial_cmp`: `<`, `==`, then `>` select `Some` of
    /// `Less`, `Equal` or `Greater`, else `None` (a NaN), written to the
    /// result.
    fn primitive_partial_cmp(&mut self, i: u32, t: TyId, result: TyId) -> LResult<()> {
        let unsupported = || LowerError::new(0, 0, UNSUPPORTED);
        let Held::Obj(size, align) = self.held(result)? else {
            return Err(unsupported());
        };
        self.begin();
        let first = self.p.types.len() as u32;
        self.p.types.extend([Ty::Ptr, Ty::Ptr, Ty::Ptr]);
        let slots = self.spill_ptrs(1);
        let (t, vty, a, b) = self.read_pair(t, slots)?;
        self.partial_cmp_tail((t, vty, a, b), (size, align))?;
        self.finish(
            crate::lowered::SYM_INST + i,
            first,
            3,
            Ty::Void,
            false,
            false,
        );
        Ok(())
    }

    /// The tail of a `partial_cmp` of scalars `a` and `b` (type `t`,
    /// held as `vty`) from the current block: `<`, `==`, then `>` select
    /// `Some` of `Less`, `Equal` or `Greater`, else `None` (a NaN), written
    /// to the result parameter (an `Option<Ordering>` of `size` and
    /// `align`).
    pub(super) fn partial_cmp_tail(
        &mut self,
        (t, vty, a, b): (TyId, Ty, Operand, Operand),
        (size, align): (u64, u32),
    ) -> LResult<()> {
        let mut arms = Vec::new();
        for (op, bits) in [(BinOp::Lt, LESS), (BinOp::Eq, EQUAL), (BinOp::Gt, GREATER)] {
            let cond = self
                .scalar_op(op, (t, vty, a), (t, vty, b))
                .ok_or_else(|| LowerError::new(0, 0, UNSUPPORTED))?;
            let (then, els) = (self.label(), self.label());
            self.terminate(Term::Branch { cond, then, els });
            arms.push((then, bits));
            self.start(els);
        }
        // `None`, then the `Some` arms, the last test's first.
        let none = self.obj_slot(size, align);
        self.store(Ty::I64, Operand::Int(0), none);
        let src = self.slot_addr(none);
        self.copy_obj(size, align, src, Operand::Param(0));
        self.terminate(Term::ReturnVoid);
        for (label, bits) in arms.into_iter().rev() {
            self.start(label);
            self.write_some(bits, (size, align));
        }
        Ok(())
    }

    /// A primitive's or `Ordering`'s `cmp`.
    pub(super) fn scalar_cmp(&mut self, i: u32, t: TyId) -> LResult<()> {
        self.begin();
        let first = self.p.types.len() as u32;
        self.p.types.extend([Ty::Ptr, Ty::Ptr]);
        let slots = self.spill_ptrs(0);
        let pair = self.read_pair(t, slots)?;
        self.cmp_tail(pair)?;
        self.finish(crate::lowered::SYM_INST + i, first, 2, Ty::I8, false, false);
        Ok(())
    }

    /// The tail of a `cmp` of scalars `a` and `b` (type `t`, held as
    /// `vty`) from the current block: `a < b` returns `Less`, else `a ==
    /// b` `Equal`, else `Greater`, each built in its own `Ordering` slot
    /// and read back as the `i8` result.
    pub(super) fn cmp_tail(&mut self, (t, vty, a, b): (TyId, Ty, Operand, Operand)) -> LResult<()> {
        let unsupported = || LowerError::new(0, 0, UNSUPPORTED);
        let less = self
            .scalar_op(BinOp::Lt, (t, vty, a), (t, vty, b))
            .ok_or_else(unsupported)?;
        let (on_less, rest) = (self.label(), self.label());
        self.terminate(Term::Branch {
            cond: less,
            then: on_less,
            els: rest,
        });
        self.start(rest);
        let equal = self
            .scalar_op(BinOp::Eq, (t, vty, a), (t, vty, b))
            .ok_or_else(unsupported)?;
        let (on_equal, on_greater) = (self.label(), self.label());
        self.terminate(Term::Branch {
            cond: equal,
            then: on_equal,
            els: on_greater,
        });
        // `Greater`, `Equal`, then `Less`, each in its own slot.
        for (label, bits) in [(on_greater, GREATER), (on_equal, EQUAL), (on_less, LESS)] {
            self.start(label);
            let slot = self.obj_slot(1, 1);
            let value = self.p.int(bits);
            self.store(Ty::I8, value, slot);
            let value = self.load(Ty::I8, slot);
            self.terminate(Term::Return { ty: Ty::I8, value });
        }
        Ok(())
    }

    /// Writes `Some(ordering bits)` to the result parameter and returns.
    fn write_some(&mut self, bits: u128, (size, align): (u64, u32)) {
        let payload = self.obj_slot(1, 1);
        let value = self.p.int(bits);
        self.store(Ty::I8, value, payload);
        let option = self.obj_slot(size, align);
        self.store(Ty::I64, Operand::Int(1), option);
        let base = self.slot_addr(option);
        let dst = self.temp();
        self.emit(Inst::Index {
            dst,
            base,
            offset: Operand::Int(8),
        });
        let src = self.slot_addr(payload);
        self.copy_obj(1, 1, src, Operand::Temp(dst));
        let src = self.slot_addr(option);
        self.copy_obj(size, align, src, Operand::Param(0));
        self.terminate(Term::ReturnVoid);
    }

    /// A reference's method: the referents' same method on the
    /// references' targets. A wide target reference (a slice's) is read
    /// in parts, both first, then rebuilt in its own slot, passed by
    /// address.
    fn forward_cmp(
        &mut self,
        i: u32,
        (params, result): (&[TyId], TyId),
        callees: &[u32],
    ) -> LResult<()> {
        let &[callee] = callees else {
            return Err(LowerError::new(0, 0, UNSUPPORTED));
        };
        let held = self.held(result)?;
        let out = matches!(held, Held::Obj(..));
        let mut wide = Vec::with_capacity(params.len());
        for &p in params {
            let TyKind::Reference { referent, .. } = self.typed.types.kind(p) else {
                return Err(LowerError::new(0, 0, UNSUPPORTED));
            };
            wide.push(matches!(self.held(referent)?, Held::Obj(..)));
        }
        self.begin();
        let first = self.p.types.len() as u32;
        let count = if out { 3 } else { 2 };
        self.p
            .types
            .extend(std::iter::repeat_n(Ty::Ptr, count as usize));
        let slots = self.spill_ptrs(u32::from(out));
        let mut parts = Vec::with_capacity(2);
        for (slot, wide) in slots.into_iter().zip(wide) {
            let at = self.load(Ty::Ptr, slot);
            let dst = self.temp();
            self.emit(Inst::LoadPtr {
                dst,
                ty: Ty::Ptr,
                ptr: at,
            });
            let len = wide.then(|| self.wide_len(at));
            parts.push((Operand::Temp(dst), len));
        }
        let args: Vec<Result<Operand, u32>> = parts
            .into_iter()
            .map(|(data, len)| match len {
                None => Ok(data),
                Some(len) => {
                    let slot = self.obj_slot(16, 8);
                    self.store(Ty::Ptr, data, slot);
                    let base = self.slot_addr(slot);
                    let at = self.temp();
                    self.emit(Inst::Index {
                        dst: at,
                        base,
                        offset: Operand::Int(8),
                    });
                    self.emit(Inst::StorePtr {
                        ty: Ty::I64,
                        value: len,
                        ptr: Operand::Temp(at),
                    });
                    Err(slot)
                }
            })
            .collect();
        match held {
            Held::Obj(size, align) => {
                let slot = self.obj_slot(size, align);
                let dst = self.slot_addr(slot);
                let args: Vec<Operand> = std::iter::once(dst)
                    .chain(
                        args.into_iter()
                            .map(|a| self.arg_operand(a))
                            .collect::<Vec<_>>(),
                    )
                    .collect();
                self.lib_call(callee, &args, Ty::Void);
                let src = self.slot_addr(slot);
                self.copy_obj(size, align, src, Operand::Param(0));
                self.terminate(Term::ReturnVoid);
                self.finish(
                    crate::lowered::SYM_INST + i,
                    first,
                    count,
                    Ty::Void,
                    false,
                    false,
                );
            }
            held => {
                let ty = Self::passed(held);
                let args: Vec<Operand> = args.into_iter().map(|a| self.arg_operand(a)).collect();
                let mut value = self.lib_call(callee, &args, ty);
                // An `Ordering` passes through its slot.
                if let Held::Abi(_, size, align) = held {
                    let slot = self.obj_slot(size, align);
                    self.store(ty, value, slot);
                    value = self.load(ty, slot);
                }
                self.terminate(Term::Return { ty, value });
                self.finish(crate::lowered::SYM_INST + i, first, count, ty, false, false);
            }
        }
        Ok(())
    }

    /// The provided `ne`: `!self.eq(other)`.
    fn provided_ne(&mut self, i: u32, params: &[TyId], callees: &[u32]) -> LResult<()> {
        let &[eq] = callees else {
            return Err(LowerError::new(0, 0, UNSUPPORTED));
        };
        let (first, spilled) = self.begin_params(0, params)?;
        let a = self.read_arg(spilled[0]);
        let b = self.read_arg(spilled[1]);
        let (a, b) = (self.arg_operand(a), self.arg_operand(b));
        let equal = self.lib_call(eq, &[a, b], Ty::I1);
        let dst = self.temp();
        self.emit(Inst::Unary {
            dst,
            op: crate::lowered::UnOp::Not,
            ty: Ty::I1,
            a: equal,
        });
        self.terminate(Term::Return {
            ty: Ty::I1,
            value: Operand::Temp(dst),
        });
        self.finish(crate::lowered::SYM_INST + i, first, 2, Ty::I1, false, false);
        Ok(())
    }

    /// The provided `lt` (index 1), `le`, `gt` or `ge`: whether
    /// `partial_cmp` gives `Some` of the relation's orderings.
    fn provided_relation(
        &mut self,
        i: u32,
        index: usize,
        params: &[TyId],
        callees: &[u32],
    ) -> LResult<()> {
        let &[partial] = callees else {
            return Err(LowerError::new(0, 0, UNSUPPORTED));
        };
        let (size, align) = (16, 8);
        // The orderings each relation accepts, tested in order.
        let accepted: &[u128] = match index {
            1 => &[LESS],
            2 => &[LESS, EQUAL],
            3 => &[GREATER],
            _ => &[GREATER, EQUAL],
        };
        let (first, spilled) = self.begin_params(0, params)?;
        let scrutinee = self.obj_slot(size, align);
        let a = self.read_arg(spilled[0]);
        let b = self.read_arg(spilled[1]);
        let value = self.obj_slot(size, align);
        let out = self.slot_addr(value);
        let (a, b) = (self.arg_operand(a), self.arg_operand(b));
        self.lib_call(partial, &[out, a, b], Ty::Void);
        let src = self.slot_addr(value);
        let dst = self.slot_addr(scrutinee);
        self.copy_obj(size, align, src, dst);
        let tag = self.load(Ty::I64, scrutinee);
        let some = self.cmp_eq(Ty::I64, tag, 1);
        let on_some = self.label();
        // `lt`: ^b2 holds, ^b3 fails; `le`: ^b2 tests `Equal`, ^b3
        // holds, ^b4 fails.
        let labels: Vec<u32> = (0..=accepted.len()).map(|_| self.label()).collect();
        let (holds, fails) = (labels[accepted.len() - 1], labels[accepted.len()]);
        self.terminate(Term::Branch {
            cond: some,
            then: on_some,
            els: fails,
        });
        self.start(on_some);
        let base = self.slot_addr(scrutinee);
        let payload = self.temp();
        self.emit(Inst::Index {
            dst: payload,
            base,
            offset: Operand::Int(8),
        });
        for (k, &bits) in accepted.iter().enumerate() {
            let dst = self.temp();
            self.emit(Inst::LoadPtr {
                dst,
                ty: Ty::I8,
                ptr: Operand::Temp(payload),
            });
            let cond = self.cmp_eq(Ty::I8, Operand::Temp(dst), bits);
            let last = k + 1 == accepted.len();
            let els = if last { fails } else { labels[0] };
            self.terminate(Term::Branch {
                cond,
                then: holds,
                els,
            });
            if !last {
                self.start(labels[0]);
            }
        }
        self.start(fails);
        self.terminate(Term::Return {
            ty: Ty::I1,
            value: Operand::Int(0),
        });
        self.start(holds);
        self.terminate(Term::Return {
            ty: Ty::I1,
            value: Operand::Int(1),
        });
        self.finish(crate::lowered::SYM_INST + i, first, 2, Ty::I1, false, false);
        Ok(())
    }

    /// The result of a by-value helper: `slot`'s value returned, or
    /// copied through a fresh slot to the result parameter, the other
    /// inputs `slots` then dropped by recipe `drop` (the last first).
    pub(super) fn return_held(&mut self, held: Held, slot: u32, (slots, drop): (&[u32], u32)) {
        match held {
            Held::Scalar(ty) => {
                let value = self.load(ty, slot);
                self.terminate(Term::Return { ty, value });
            }
            // An `Ordering` moves through a fresh slot.
            Held::Abi(ty, size, align) => {
                let copy = self.obj_slot(size, align);
                let src = self.slot_addr(slot);
                let dst = self.slot_addr(copy);
                self.copy_obj(size, align, src, dst);
                let value = self.load(ty, copy);
                self.terminate(Term::Return { ty, value });
            }
            Held::Obj(size, align) => {
                let copy = self.obj_slot(size, align);
                let src = self.slot_addr(slot);
                let dst = self.slot_addr(copy);
                self.copy_obj(size, align, src, dst);
                if drop != NONE {
                    for &other in slots.iter().rev().filter(|&&s| s != slot) {
                        let ptr = self.slot_addr(other);
                        self.call_glue(drop, ptr);
                    }
                }
                let src = self.slot_addr(copy);
                self.copy_obj(size, align, src, Operand::Param(0));
                self.terminate(Term::ReturnVoid);
            }
        }
    }

    /// Begins a by-value helper of `count` inputs of type `t`: its
    /// parameters (the result's address first for an object) spilled.
    fn begin_helper(&mut self, t: TyId, count: u32) -> LResult<(Held, u32, Vec<u32>)> {
        let held = self.held(t)?;
        let out = u32::from(matches!(held, Held::Obj(..)));
        self.begin();
        let first = self.p.types.len() as u32;
        if out == 1 {
            self.p.types.push(Ty::Ptr);
        }
        let passed = Self::passed(held);
        self.p
            .types
            .extend(std::iter::repeat_n(passed, count as usize));
        let slots = (0..count).map(|k| self.spill(out + k, held)).collect();
        Ok((held, first, slots))
    }

    /// Ends a by-value helper of `count` inputs held as `held`.
    fn finish_helper(&mut self, i: u32, held: Held, first: u32, count: u32) {
        let (params, ret) = match held {
            Held::Obj(..) => (count + 1, Ty::Void),
            held => (count, Self::passed(held)),
        };
        self.finish(
            crate::lowered::SYM_INST + i,
            first,
            params,
            ret,
            false,
            false,
        );
    }

    /// The provided `min` or `max`: `cmp` decides; `Greater` gives `min`
    /// its second input and `max` its first.
    fn provided_min_max(
        &mut self,
        i: u32,
        max: bool,
        (t, drop): (TyId, u32),
        callees: &[u32],
    ) -> LResult<()> {
        let &[cmp] = callees else {
            return Err(LowerError::new(0, 0, UNSUPPORTED));
        };
        let (held, first, slots) = self.begin_helper(t, 2)?;
        let scrutinee = self.obj_slot(1, 1);
        let value = self.obj_slot(1, 1);
        let a = self.slot_addr(slots[0]);
        let b = self.slot_addr(slots[1]);
        let order = self.lib_call(cmp, &[a, b], Ty::I8);
        self.store(Ty::I8, order, value);
        let src = self.slot_addr(value);
        let dst = self.slot_addr(scrutinee);
        self.copy_obj(1, 1, src, dst);
        let tag = self.load(Ty::I8, scrutinee);
        let greater = self.cmp_eq(Ty::I8, tag, GREATER);
        let (then, els) = (self.label(), self.label());
        self.terminate(Term::Branch {
            cond: greater,
            then,
            els,
        });
        let (on_greater, otherwise) = if max {
            (slots[0], slots[1])
        } else {
            (slots[1], slots[0])
        };
        self.start(els);
        self.return_held(held, otherwise, (&slots, drop));
        self.start(then);
        self.return_held(held, on_greater, (&slots, drop));
        self.finish_helper(i, held, first, 2);
        Ok(())
    }

    /// The provided `clamp`: `assert!(min <= max)`, then `min` if `self
    /// < min`, `max` if `self > max`, else `self`.
    fn provided_clamp(&mut self, i: u32, (t, drop): (TyId, u32), callees: &[u32]) -> LResult<()> {
        let &[le, lt, gt] = callees else {
            return Err(LowerError::new(0, 0, UNSUPPORTED));
        };
        let (held, first, slots) = self.begin_helper(t, 3)?;
        let labels: Vec<u32> = (0..7).map(|_| self.label()).collect();
        let [ok, below, above, high, within, bad, abort] = [
            labels[0], labels[1], labels[2], labels[3], labels[4], labels[5], labels[6],
        ];
        let a = self.slot_addr(slots[1]);
        let b = self.slot_addr(slots[2]);
        let valid = self.lib_call(le, &[a, b], Ty::I1);
        self.terminate(Term::Branch {
            cond: valid,
            then: ok,
            els: bad,
        });
        self.start(bad);
        self.terminate(Term::Jump(abort));
        self.start(ok);
        let a = self.slot_addr(slots[0]);
        let b = self.slot_addr(slots[1]);
        let less = self.lib_call(lt, &[a, b], Ty::I1);
        self.terminate(Term::Branch {
            cond: less,
            then: below,
            els: above,
        });
        self.start(above);
        let a = self.slot_addr(slots[0]);
        let b = self.slot_addr(slots[2]);
        let more = self.lib_call(gt, &[a, b], Ty::I1);
        self.terminate(Term::Branch {
            cond: more,
            then: high,
            els: within,
        });
        self.start(within);
        self.return_held(held, slots[0], (&slots, drop));
        self.start(high);
        self.return_held(held, slots[2], (&slots, drop));
        self.start(below);
        self.return_held(held, slots[1], (&slots, drop));
        self.demand_special(crate::lowered::SYM_ABORT);
        self.start(abort);
        let call = self.call_site(Operand::Sym(crate::lowered::SYM_ABORT), 0, u32::MAX, true);
        self.emit(Inst::Call {
            dst: 0,
            ret: Ty::Void,
            call,
        });
        self.terminate(Term::Unreachable);
        self.finish_helper(i, held, first, 3);
        Ok(())
    }
}

/// The builtin comparison of comparison method `index` of trait `bit`.
fn relation(bit: u8, index: usize) -> Option<BinOp> {
    Some(match (bit, index) {
        (CMP_PARTIAL_EQ, 0) => BinOp::Eq,
        (CMP_PARTIAL_EQ, 1) => BinOp::Ne,
        (CMP_PARTIAL_ORD, 1) => BinOp::Lt,
        (CMP_PARTIAL_ORD, 2) => BinOp::Le,
        (CMP_PARTIAL_ORD, 3) => BinOp::Gt,
        (CMP_PARTIAL_ORD, 4) => BinOp::Ge,
        _ => return None,
    })
}
