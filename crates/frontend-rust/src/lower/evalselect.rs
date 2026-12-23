//! `const_eval_select` (PA32): a source core's
//! `const_eval_select(args, called_in_const, called_at_rt)` calls its
//! runtime function with the argument tuple's fields at runtime, as the
//! reference does (probe `batch182/intrinsics`): the tuple is built as
//! any aggregate, then each field is read from its slot and passed. The
//! constant machine calls the compile-time function with the fields of
//! the tuple's value instead (`batch182/evalselect`). The monomorphizer
//! demands the runtime function's instance at the call, and the
//! compile-time function's after every other walk ([`crate::mono`]), so
//! only the machine's calls reach it.

use std::rc::Rc;

use super::aggr::Repr;
use super::consteval::{EResult, Eval, POINTER_BYTES, Stop, Value};
use super::func::Frame;
use super::{LResult, Lower, UNSUPPORTED};
use crate::lowir::{Inst, Operand, Ty};
use crate::names::{Crate, NONE};
use crate::types::ty::{self, TyId, TyKind};

/// Whether `def` is the declared intrinsic `const_eval_select`, bodiless
/// or written with a fallback body that no call runs (rustc's
/// `remap_mir_for_const_eval_select` rewrites every call of the
/// intrinsic; PA31 `const-eval-select-ctfe`).
pub fn is_eval_select(k: &Crate, typed: &crate::types::Typed, def: u32) -> bool {
    k.name(k.defs[def as usize].name) == "const_eval_select" && super::intrinsic_decl(k, typed, def)
}

impl Lower<'_> {
    /// The compile-time function's body of the constant machine's
    /// `const_eval_select` call with argument list `args` in evaluation
    /// `e`, and its arguments: the fields of the tuple's value.
    pub(super) fn eval_select_const(&self, e: &Eval, args: u32) -> EResult<(usize, Vec<Value>)> {
        let &[tuple, comptime, _] = self.arg_list(args) else {
            return Err(Stop::Unsupported);
        };
        let at = e.frame.values + comptime as usize;
        let body = self.sym_body(at, self.b.values[at].ty);
        let tuple_ty = self.b.values[e.frame.values + tuple as usize].ty;
        let (TyKind::Tuple(items), false) = (self.typed.types.kind(tuple_ty), body == NONE) else {
            return Err(Stop::Unsupported);
        };
        let whole = e.vals.get(&tuple).ok_or(Stop::Unsupported)?;
        let mut fields = Vec::new();
        for (at, &field) in self.typed.types.list(items).iter().enumerate() {
            let offset = self.typed.layouts.offset(tuple_ty, at as u32);
            let size = self.typed.layouts.get(field).size;
            let part = super::image::window(whole, false, offset, size)
                .ok_or(Stop::Fault(POINTER_BYTES))?;
            fields.push(Rc::new(part));
        }
        Ok((body as usize, fields))
    }

    /// The call of `const_eval_select` whose argument tuple is value
    /// `tuple` (of type `tuple_ty`) and whose runtime function is value
    /// `runtime` (of item type `runtime_ty`), with result type `result`.
    pub(super) fn const_eval_select(
        &mut self,
        frame: Frame,
        (tuple, tuple_ty): (u32, TyId),
        (runtime, runtime_ty): (u32, TyId),
        result: TyId,
        node: u32,
    ) -> LResult<(Option<Operand>, u32)> {
        let unsupported = |this: &Self| this.error(frame, node, UNSUPPORTED);
        let TyKind::Tuple(items) = self.typed.types.kind(tuple_ty) else {
            return Err(unsupported(self));
        };
        let sym = self
            .item_sym(frame.values + runtime as usize, runtime_ty)
            .ok_or_else(|| unsupported(self))?;
        let result_repr = self.sig_repr(frame, result, node, false)?.0;
        let out_pointer = result_repr.out_pointer();
        let out = match result_repr {
            Repr::Obj { size, align, .. } => self.obj_slot(size, align),
            _ => NONE,
        };
        let start = self.p.args.len();
        if out_pointer {
            let dst = self.temp();
            self.emit(Inst::SlotAddr { dst, slot: out });
            self.p.args.push(Operand::Temp(dst));
        }
        let fields: Vec<TyId> = self.typed.types.list(items).to_vec();
        match self.repr(tuple_ty).ok_or_else(|| unsupported(self))? {
            Repr::Zero => {}
            // One field is the tuple's whole value.
            Repr::Scalar(_) => {
                let operand = self.operand(frame, tuple, node)?;
                self.p.args.push(operand);
            }
            Repr::Obj { .. } => {
                let slot = self.f.val_slots[tuple as usize];
                for (at, &field) in fields.iter().enumerate() {
                    let offset = self.typed.layouts.offset(tuple_ty, at as u32);
                    self.push_field(frame, (slot, offset), field, node)?;
                }
            }
        }
        if self.tracks(sym) {
            let location = self.location_operand(frame, node)?;
            self.p.args.push(location);
        }
        let passed = (self.p.args.len() - start) as u32;
        let ret = if out_pointer { None } else { result_repr.abi() };
        self.demand_body(frame, sym, node)?;
        let call = self.call_site(Operand::Sym(sym), passed, u32::MAX, result == ty::NEVER);
        let ret = ret.unwrap_or(Ty::Void);
        let dst = if ret == Ty::Void { 0 } else { self.temp() };
        self.emit(Inst::Call { dst, ret, call });
        if let Repr::Obj { abi: Some(ty), .. } = result_repr {
            self.emit(Inst::Store {
                ty,
                value: Operand::Temp(dst),
                slot: out,
            });
            return Ok((None, out));
        }
        Ok(((ret != Ty::Void).then_some(Operand::Temp(dst)), out))
    }

    /// Passes the field of type `field` at `offset` in `slot`, as a value
    /// of its type is passed ([`Lower::push_arg`]): a scalar or small
    /// aggregate loaded, a larger aggregate by its address.
    fn push_field(
        &mut self,
        frame: Frame,
        (slot, offset): (u32, u64),
        field: TyId,
        node: u32,
    ) -> LResult<()> {
        let repr = self.sig_repr(frame, field, node, false)?.0;
        let ty = match repr {
            Repr::Zero => return Ok(()),
            Repr::Scalar(ty) | Repr::Obj { abi: Some(ty), .. } => Some(ty),
            Repr::Obj { abi: None, .. } => None,
        };
        let operand = match (ty, offset) {
            (Some(ty), 0) => self.load(ty, slot),
            (ty, offset) => {
                let base = self.slot_addr(slot);
                let at = match offset {
                    0 => base,
                    offset => {
                        let dst = self.temp();
                        self.emit(Inst::Index {
                            dst,
                            base,
                            offset: Operand::Int(offset as u32),
                        });
                        Operand::Temp(dst)
                    }
                };
                match ty {
                    Some(ty) => self.load_whole(field, ty, at),
                    None => at,
                }
            }
        };
        self.p.args.push(operand);
        Ok(())
    }
}
