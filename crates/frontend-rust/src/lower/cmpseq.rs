//! The library's sequence comparisons: an array's or slice's `eq`,
//! `partial_cmp` or `cmp` ([`crate::types::CmpBody::Sequence`]), as the
//! reference lowers them (fixtures `sequence-equality/`,
//! `sequence-ordering/`).
//!
//! Each operand is an array behind its pointer (its length a constant),
//! a slice whose wide reference is the parameter (spilled to an object
//! slot), or, on the right, a slice behind a reference to it. An index
//! slot counts from 0; each element is reached through a bounds check
//! of its own operand and the index scaled by its size; the index step
//! is checked for overflow; any failed check aborts.
//!
//! `str` compares as `[u8]`.
//!
//! - `eq` compares the lengths first, then returns `false` at the first
//!   pair whose `ne` holds, else `true`.
//! - `partial_cmp` and `cmp` walk while both operands have elements,
//!   returning the first pair's result that is not `Some(Equal)`
//!   (`Equal`); past the shorter operand the lengths' own comparison is
//!   the result.

use super::cmplib::Held;
use super::{LResult, Lower, LowerError, UNSUPPORTED};
use crate::lowered::{BinOp, Inst, Operand, Pred, Term, Ty};
use crate::names::library::{CMP_PARTIAL_EQ, CMP_PARTIAL_ORD};
use crate::types::ty::{STR, TyId, TyKind, U8, USIZE};

/// Where one operand's elements are.
#[derive(Clone, Copy)]
enum Side {
    /// An array of this length behind the pointer parameter.
    Array(u64),
    /// A slice whose wide reference is the parameter, in its slot.
    Slice,
    /// A slice behind the pointer parameter's wide reference.
    RefSlice,
}

/// One operand's elements: its data pointer, length and element size.
#[derive(Clone, Copy)]
struct Elements {
    data: Operand,
    len: Operand,
    size: u64,
}

impl Lower<'_> {
    /// Lowers sequence comparison instance `i` (method `bit`'s first) over
    /// parameters `params`, calling the elements' `callee`.
    pub(super) fn sequence_cmp(
        &mut self,
        i: u32,
        bit: u8,
        (params, result): (&[TyId], TyId),
        callee: u32,
    ) -> LResult<()> {
        let unsupported = || LowerError::new(0, 0, UNSUPPORTED);
        let mut sides = Vec::with_capacity(2);
        for &p in params {
            sides.push(self.sequence_side(p).ok_or_else(unsupported)?);
        }
        let out = u32::from(bit == CMP_PARTIAL_ORD);
        let (first, spilled) = self.begin_params(out, params)?;
        let index = self.slot(self.word);
        // The result read back from each element pair's call.
        let scrutinee = match self.held(result)? {
            Held::Obj(size, align) | Held::Abi(_, size, align) if bit != CMP_PARTIAL_EQ => {
                Some(self.obj_slot(size, align))
            }
            _ => None,
        };
        self.store(self.word, Operand::Int(0), index);
        let mut elements = Vec::with_capacity(2);
        for (&(side, size), &(slot, _)) in sides.iter().zip(&spilled) {
            let (data, len) = self.sequence_read(side, slot);
            elements.push(Elements { data, len, size });
        }
        let [left, right] = [elements[0], elements.get(1).copied().unwrap_or(elements[0])];
        match (bit, scrutinee) {
            (CMP_PARTIAL_EQ, _) => self.sequence_eq(index, [left, right], callee)?,
            (_, Some(scrutinee)) => {
                self.sequence_order(index, [left, right], (callee, result, scrutinee))?
            }
            _ => return Err(unsupported()),
        }
        let (count, ret) = match self.held(result)? {
            Held::Obj(..) => (3, Ty::Void),
            held => (2, Self::passed(held)),
        };
        self.finish(
            crate::lowered::SYM_INST + i,
            first,
            count,
            ret,
            false,
            false,
        );
        Ok(())
    }

    /// How sequence comparison parameter `param` holds its operand, and
    /// the operand's element size.
    fn sequence_side(&self, param: TyId) -> Option<(Side, u64)> {
        let types = &self.typed.types;
        let TyKind::Reference { referent, .. } = types.kind(param) else {
            return None;
        };
        let (side, elem) = match types.kind(referent) {
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => (
                Side::Array(u64::from(len_lo) | u64::from(len_hi) << 32),
                elem,
            ),
            TyKind::Slice(elem) => (Side::Slice, elem),
            // `str` compares as `[u8]` (the reference's library).
            TyKind::Prim(_) if referent == STR => (Side::Slice, U8),
            TyKind::Reference { referent, .. } => match types.kind(referent) {
                TyKind::Slice(elem) => (Side::RefSlice, elem),
                _ => return None,
            },
            _ => return None,
        };
        Some((side, self.typed.layouts.get(elem).size))
    }

    /// An operand's data pointer and length from its spilled parameter.
    fn sequence_read(&mut self, side: Side, slot: u32) -> (Operand, Operand) {
        match side {
            Side::Array(len) => (self.load(Ty::Ptr, slot), self.p.int(u128::from(len))),
            Side::Slice => {
                let data = self.load(Ty::Ptr, slot);
                let base = self.slot_addr(slot);
                (data, self.wide_len(base))
            }
            Side::RefSlice => {
                let wide = self.load(Ty::Ptr, slot);
                let dst = self.temp();
                self.emit(Inst::LoadPtr {
                    dst,
                    ty: Ty::Ptr,
                    ptr: wide,
                });
                (Operand::Temp(dst), self.wide_len(wide))
            }
        }
    }

    /// The length word of the wide reference at `base`.
    pub(super) fn wide_len(&mut self, base: Operand) -> Operand {
        let at = self.temp();
        self.emit(Inst::Index {
            dst: at,
            base,
            offset: Operand::Int(self.word_align()),
        });
        let dst = self.temp();
        self.emit(Inst::LoadPtr {
            dst,
            ty: self.word,
            ptr: Operand::Temp(at),
        });
        Operand::Temp(dst)
    }

    /// The address of element `index` of `of`, after its bounds check
    /// (failing to `abort`, created at the first check).
    fn sequence_element(
        &mut self,
        of: Elements,
        index: Operand,
        abort: &mut Option<u32>,
    ) -> Operand {
        let out = self.cmp(Pred::Uge, self.word, index, of.len);
        let fail = *abort.get_or_insert_with(|| self.label());
        let ok = self.label();
        self.terminate(Term::Branch {
            cond: out,
            then: fail,
            els: ok,
        });
        self.start(ok);
        let size = self.p.int(u128::from(of.size));
        let offset = self.bin(BinOp::Mul, self.word, index, size);
        let dst = self.temp();
        self.emit(Inst::Index {
            dst,
            base: of.data,
            offset,
        });
        Operand::Temp(dst)
    }

    /// The index step from `index` (slot `slot`) back to `head`, checked
    /// for overflow (failing to `abort`); the abort block follows when
    /// `emit_abort`.
    fn sequence_step(&mut self, (slot, index): (u32, Operand), head: u32, abort: u32) {
        let next = self.bin(BinOp::Add, self.word, index, Operand::Int(1));
        let wrapped = self.cmp(Pred::Ult, self.word, next, index);
        let ok = self.label();
        self.terminate(Term::Branch {
            cond: wrapped,
            then: abort,
            els: ok,
        });
        self.start(ok);
        self.store(self.word, next, slot);
        self.terminate(Term::Jump(head));
    }

    /// The abort block `label`.
    fn sequence_abort(&mut self, label: u32) {
        self.demand_special(crate::lowered::SYM_ABORT);
        self.start(label);
        let call = self.call_site(Operand::Sym(crate::lowered::SYM_ABORT), 0, u32::MAX, true);
        self.emit(Inst::Call {
            dst: 0,
            ret: Ty::Void,
            call,
        });
        self.terminate(Term::Unreachable);
    }

    /// `eq`: the lengths, then each pair's `ne` (`callee`).
    fn sequence_eq(&mut self, slot: u32, [left, right]: [Elements; 2], callee: u32) -> LResult<()> {
        let unsupported = || LowerError::new(0, 0, UNSUPPORTED);
        let same = self
            .scalar_op(
                crate::syntax::BinOp::Eq,
                (USIZE, self.word, left.len),
                (USIZE, self.word, right.len),
            )
            .ok_or_else(unsupported)?;
        let [head, body, next, done, differ, abort] = [(); 6].map(|_| self.label());
        self.terminate(Term::Branch {
            cond: same,
            then: head,
            els: differ,
        });
        self.start(head);
        let index = self.load(self.word, slot);
        let more = self
            .scalar_op(
                crate::syntax::BinOp::Lt,
                (USIZE, self.word, index),
                (USIZE, self.word, left.len),
            )
            .ok_or_else(unsupported)?;
        self.terminate(Term::Branch {
            cond: more,
            then: body,
            els: done,
        });
        self.start(done);
        self.terminate(Term::Return {
            ty: Ty::I1,
            value: Operand::Int(1),
        });
        self.start(body);
        let mut fail = Some(abort);
        let a = self.sequence_element(left, index, &mut fail);
        let b = self.sequence_element(right, index, &mut fail);
        let unequal = self.lib_call(callee, &[a, b], Ty::I1);
        self.terminate(Term::Branch {
            cond: unequal,
            then: differ,
            els: next,
        });
        self.start(next);
        self.sequence_step((slot, index), head, abort);
        self.start(differ);
        self.terminate(Term::Return {
            ty: Ty::I1,
            value: Operand::Int(0),
        });
        self.sequence_abort(abort);
        Ok(())
    }

    /// `partial_cmp` or `cmp` (by `result`'s representation): each pair's
    /// `callee` result is read back in `scrutinee`; a result other than
    /// `Some(Equal)` (`Equal`) is returned; past the shorter operand, the
    /// lengths' comparison.
    fn sequence_order(
        &mut self,
        slot: u32,
        [left, right]: [Elements; 2],
        (callee, result, scrutinee): (u32, TyId, u32),
    ) -> LResult<()> {
        let unsupported = || LowerError::new(0, 0, UNSUPPORTED);
        let held = self.held(result)?;
        let [head, body, test, next, give, end] = [(); 6].map(|_| self.label());
        self.terminate(Term::Jump(head));
        self.start(head);
        let index = self.load(self.word, slot);
        let lt = crate::syntax::BinOp::Lt;
        let a_more = self
            .scalar_op(lt, (USIZE, self.word, index), (USIZE, self.word, left.len))
            .ok_or_else(unsupported)?;
        let b_more = self
            .scalar_op(lt, (USIZE, self.word, index), (USIZE, self.word, right.len))
            .ok_or_else(unsupported)?;
        let both = self.bin(BinOp::And, Ty::I1, a_more, b_more);
        self.terminate(Term::Branch {
            cond: both,
            then: body,
            els: end,
        });
        self.start(end);
        let lengths = (USIZE, self.word, left.len, right.len);
        match held {
            Held::Obj(size, align) => self.partial_cmp_tail(lengths, (size, align))?,
            _ => self.cmp_tail(lengths)?,
        }
        self.start(body);
        let mut abort = None;
        let a = self.sequence_element(left, index, &mut abort);
        let b = self.sequence_element(right, index, &mut abort);
        let abort = abort.expect("a bounds check");
        match held {
            Held::Obj(size, align) => {
                let value = self.obj_slot(size, align);
                let out = self.slot_addr(value);
                self.lib_call(callee, &[out, a, b], Ty::Void);
                let src = self.slot_addr(value);
                let dst = self.slot_addr(scrutinee);
                self.copy_obj(size, align, src, dst);
                let tag = self.load(Ty::I64, scrutinee);
                let some = self.cmp(Pred::Eq, Ty::I64, tag, Operand::Int(1));
                self.terminate(Term::Branch {
                    cond: some,
                    then: test,
                    els: give,
                });
                self.start(test);
                let base = self.slot_addr(scrutinee);
                let at = self.temp();
                self.emit(Inst::Index {
                    dst: at,
                    base,
                    offset: Operand::Int(8),
                });
                let order = self.temp();
                self.emit(Inst::LoadPtr {
                    dst: order,
                    ty: Ty::I8,
                    ptr: Operand::Temp(at),
                });
                let equal = self.cmp(Pred::Eq, Ty::I8, Operand::Temp(order), Operand::Int(0));
                self.terminate(Term::Branch {
                    cond: equal,
                    then: next,
                    els: give,
                });
                self.start(give);
                self.return_held(held, scrutinee, (&[], crate::names::NONE));
            }
            held => {
                let ty = Self::passed(held);
                let order = self.lib_call(callee, &[a, b], ty);
                let value = self.obj_slot(1, 1);
                self.store(ty, order, value);
                let src = self.slot_addr(value);
                let dst = self.slot_addr(scrutinee);
                self.copy_obj(1, 1, src, dst);
                self.terminate(Term::Jump(test));
                self.start(test);
                let order = self.load(ty, scrutinee);
                let equal = self.cmp(Pred::Eq, ty, order, Operand::Int(0));
                self.terminate(Term::Branch {
                    cond: equal,
                    then: next,
                    els: give,
                });
                self.start(give);
                self.return_held(held, scrutinee, (&[], crate::names::NONE));
            }
        }
        self.start(next);
        self.sequence_step((slot, index), head, abort);
        self.sequence_abort(abort);
        Ok(())
    }
}
