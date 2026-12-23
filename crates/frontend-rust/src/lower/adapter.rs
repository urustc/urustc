//! Closure call adapters: `rg.closure.adapter.K.iB`.
//!
//! A call through call trait `K` of a closure of another kind, or of
//! references to a closure, calls an adapter instead of the closure's
//! body. The adapter takes the subject by the trait's receiver (`&S` for
//! `Fn`, `&mut S` for `FnMut`, `S` for `FnOnce`), then the call's inputs,
//! after the result's output pointer. Its parameters enter slots as a
//! body's do. The closure's receiver is the subject's slot address for an
//! owned closure (whose environment is destroyed after the call), else the
//! loaded receiver dereferenced through the subject's references. The
//! inputs are reloaded from their slots (an object input moved to a fresh
//! slot), and an object result is written to a fresh slot and copied out
//! (`receiver-adapters/*`, `generic-receivers/*`, `callable-results/*`).
//! An indirect `FnOnce` adapter (a source core's object slot) takes the
//! object's data address instead and moves the environment out of it.
//!
//! In a whole graph the objects an adapter is passed are its own
//! ([`super::direct`]), so it passes them on as they are, and the body
//! writes the caller's result object.

use super::aggr::Repr;
use super::direct::RESULT_SLOT;
use super::{LResult, LowerError, UNSUPPORTED};
use crate::lowered::{Inst, Operand, Term, Ty};
use crate::names::NONE;
use crate::types::ty::{TyId, TyKind};

impl super::Lower<'_> {
    /// Lowers adapter instance `i`.
    pub(super) fn adapter_instance(&mut self, i: u32) -> LResult<()> {
        let adapter = self.mono.adapters[&i];
        let unsupported = || LowerError::new(0, 0, UNSUPPORTED);
        // The closure body's signature: its receiver, inputs and result.
        let body = self
            .closure_target_body(adapter.closure)
            .ok_or_else(unsupported)?;
        let crate::bodies::BodyKind::Function { signature } = self.b.bodies[body as usize].kind
        else {
            return Err(unsupported());
        };
        let TyKind::Function { params, result, .. } = self.typed.types.kind(signature) else {
            return Err(unsupported());
        };
        let inputs: Vec<TyId> = self.typed.types.list(params).to_vec();
        let env = match self.typed.types.kind(inputs[0]) {
            TyKind::Reference { referent, .. } => referent,
            _ => inputs[0],
        };
        let result_ty = result;
        let result = self.repr(result_ty).ok_or_else(unsupported)?;
        // An indirect adapter's subject is the object's data address.
        let receiver_ty = match adapter.trait_kind {
            2 if !adapter.indirect => adapter.subject,
            _ => crate::names::NONE,
        };
        let receiver = match receiver_ty {
            NONE => Repr::Scalar(Ty::Ptr),
            t => self.repr(t).ok_or_else(unsupported)?,
        };
        let mut reprs = vec![receiver];
        for &input in &inputs[1..] {
            reprs.push(self.repr(input).ok_or_else(unsupported)?);
        }
        self.begin();
        let first = self.p.types.len() as u32;
        let out = result.out_pointer();
        if out {
            self.push_result(result_ty);
        }
        for (at, r) in reprs.iter().enumerate() {
            let Some(ty) = r.abi() else { continue };
            match at {
                0 if receiver_ty == NONE => {}
                0 => self.state_param(receiver_ty, *r),
                _ => self.state_param(inputs[at], *r),
            }
            self.p.types.push(ty);
        }
        let whole = self.whole_graph();
        let count = self.p.types.len() as u32 - first;
        // The parameters enter their slots.
        let mut param = u32::from(out);
        let mut slots = Vec::with_capacity(reprs.len());
        // An owned zero-sized subject the closure borrows (or destroys)
        // has aligned storage of its own (`generic-receivers/drop-once`:
        // `move || { let _ = &x; }` with `x: Token`).
        let owned = adapter.trait_kind == 2 && adapter.depth == 0 && !adapter.indirect;
        let stored = owned
            && (matches!(self.typed.types.kind(inputs[0]), TyKind::Reference { .. })
                || self.typed.layouts.get(adapter.subject).needs_drop());
        for (at, r) in reprs.iter().enumerate() {
            let slot = match *r {
                Repr::Zero if at == 0 && stored => {
                    let align = self.typed.layouts.get(adapter.subject).align;
                    self.obj_slot(u64::from(align), align)
                }
                Repr::Zero => NONE,
                Repr::Scalar(ty) | Repr::Obj { abi: Some(ty), .. } => {
                    let slot = self.slot(ty);
                    self.emit(Inst::Store {
                        ty,
                        value: Operand::Param(param),
                        slot,
                    });
                    slot
                }
                Repr::Obj { abi: None, .. } if whole => RESULT_SLOT - param,
                Repr::Obj {
                    size,
                    align,
                    abi: None,
                } => {
                    let slot = self.obj_slot(size, align);
                    let dst = self.slot_addr(slot);
                    let obj = self.p.objs.len() as u32;
                    self.p.objs.push((size, align));
                    self.emit(Inst::CopyObj {
                        obj,
                        src: Operand::Param(param),
                        dst,
                    });
                    slot
                }
            };
            if r.abi().is_some() {
                param += 1;
            }
            slots.push(slot);
        }
        // The closure's receiver.
        let target = if owned {
            (slots[0] != NONE).then(|| self.slot_addr(slots[0]))
        } else if adapter.indirect {
            self.indirect_env(inputs[0], slots[0])?
        } else {
            let mut target = self.load(Ty::Ptr, slots[0]);
            let loads = adapter.depth - u32::from(adapter.trait_kind == 2);
            for _ in 0..loads {
                let dst = self.temp();
                self.emit(Inst::LoadPtr {
                    dst,
                    ty: Ty::Ptr,
                    ptr: target,
                });
                target = Operand::Temp(dst);
            }
            Some(target)
        };
        // The inputs in order: a scalar loaded, an object moved to a fresh
        // slot whose address is taken after the result's
        // (`captured-dispatch/aggregate`, `captured-callback-reference`).
        let mut inputs = Vec::with_capacity(reprs.len());
        for (r, &slot) in reprs.iter().zip(&slots).skip(1) {
            inputs.push(match *r {
                Repr::Zero => None,
                Repr::Scalar(ty) | Repr::Obj { abi: Some(ty), .. } => Some(Ok(self.load(ty, slot))),
                Repr::Obj { abi: None, .. } if whole => Some(Err(slot)),
                Repr::Obj {
                    size,
                    align,
                    abi: None,
                } => {
                    let src = self.slot_addr(slot);
                    let moved = self.obj_slot(size, align);
                    let dst = self.slot_addr(moved);
                    let obj = self.p.objs.len() as u32;
                    self.p.objs.push((size, align));
                    self.emit(Inst::CopyObj { obj, src, dst });
                    Some(Err(moved))
                }
            });
        }
        let mut args = Vec::with_capacity(reprs.len() + 1);
        let result_slot = match result {
            _ if out && whole => RESULT_SLOT,
            Repr::Obj { size, align, .. } if out => self.obj_slot(size, align),
            _ => NONE,
        };
        if out {
            args.push(self.slot_addr(result_slot));
        }
        if !self.env_omitted(env)
            && let Some(target) = target
        {
            args.push(target);
        }
        for input in inputs.into_iter().flatten() {
            match input {
                Ok(operand) => args.push(operand),
                Err(moved) => args.push(self.slot_addr(moved)),
            }
        }
        let start = self.p.args.len();
        self.p.args.extend(args);
        let passed = (self.p.args.len() - start) as u32;
        self.demand_proc(adapter.closure);
        let call = self.call_site(Operand::Sym(adapter.closure), passed, u32::MAX, false);
        let ret = if out { None } else { result.abi() };
        // Under `--panic=unwind` an environment the adapter destroys after
        // the call is destroyed when the body unwinds too (rustc's
        // `FnOnce` shim of an `Fn` closure drops `self` in cleanup).
        let destroys = (owned && slots[0] != NONE || adapter.indirect) && adapter.drop != NONE;
        let pad = (self.unwind && destroys).then(|| self.adapter_region());
        let value = match ret {
            Some(ty) => {
                let dst = self.temp();
                self.emit(Inst::Call { dst, ret: ty, call });
                Some((ty, Operand::Temp(dst)))
            }
            None => {
                self.emit(Inst::Call {
                    dst: 0,
                    ret: Ty::Void,
                    call,
                });
                None
            }
        };
        if pad.is_some() {
            self.emit(Inst::EhEnd);
        }
        self.adapter_drop(adapter, (owned, slots[0]))?;
        if out && !whole {
            let src = self.slot_addr(result_slot);
            let Repr::Obj { size, align, .. } = result else {
                unreachable!("an output pointer returns an object");
            };
            let obj = self.p.objs.len() as u32;
            self.p.objs.push((size, align));
            self.emit(Inst::CopyObj {
                obj,
                src,
                dst: Operand::Param(0),
            });
        }
        self.terminate(match value {
            Some((ty, value)) => Term::Return { ty, value },
            None => Term::ReturnVoid,
        });
        if let Some(pad) = pad {
            self.adapter_pad(pad, |this| this.adapter_drop(adapter, (owned, slots[0])))?;
        }
        let sym = crate::lowered::SYM_INST + i;
        self.finish(sym, first, count, ret.unwrap_or(Ty::Void), false, false);
        Ok(())
    }

    /// The body a closure symbol (a concrete closure's or a generic
    /// closure instance's) lowers.
    fn closure_target_body(&self, sym: u32) -> Option<u32> {
        if crate::lowered::is_closure(sym) {
            let at = self.closure_body[(sym - crate::lowered::SYM_CLOSURE) as usize];
            return (at != NONE).then_some(at);
        }
        let i = sym.checked_sub(crate::lowered::SYM_INST)?;
        let body = self.mono.instances.get(i as usize)?.body;
        (body != NONE).then_some(body)
    }

    /// The closure's receiver from an indirect adapter's data address in
    /// `slot`: the address for a borrowed environment, else the
    /// environment the body takes by value moved out of it (an object's
    /// by its address, which the body copies), none when zero-sized.
    fn indirect_env(&mut self, receiver: TyId, slot: u32) -> LResult<Option<Operand>> {
        let data = self.load(Ty::Ptr, slot);
        if matches!(self.typed.types.kind(receiver), TyKind::Reference { .. }) {
            return Ok(Some(data));
        }
        Ok(
            match self
                .repr(receiver)
                .ok_or_else(|| LowerError::new(0, 0, UNSUPPORTED))?
            {
                Repr::Zero => None,
                Repr::Scalar(ty) | Repr::Obj { abi: Some(ty), .. } => {
                    let dst = self.temp();
                    self.emit(Inst::LoadPtr { dst, ty, ptr: data });
                    Some(Operand::Temp(dst))
                }
                Repr::Obj { abi: None, .. } => Some(data),
            },
        )
    }

    /// Destroys the subject in `slot` after the call: an owned one's
    /// environment, or an indirect one's in the object's data, which
    /// the body borrowed.
    fn adapter_drop(
        &mut self,
        adapter: crate::monomorphization::Adapter,
        (owned, slot): (bool, u32),
    ) -> LResult<()> {
        if owned && slot != NONE {
            self.adapter_drop_env(adapter, slot)?;
        } else if adapter.indirect && adapter.drop != NONE {
            let data = self.load(Ty::Ptr, slot);
            self.call_glue(adapter.drop, data);
        }
        Ok(())
    }

    /// Destroys an owned adapter's subject in `slot` after the call, by
    /// the recipe mono constructed for it.
    fn adapter_drop_env(
        &mut self,
        adapter: crate::monomorphization::Adapter,
        slot: u32,
    ) -> LResult<()> {
        if adapter.drop != NONE {
            let ptr = self.slot_addr(slot);
            self.call_glue(adapter.drop, ptr);
        } else if self.typed.layouts.get(adapter.subject).needs_drop() {
            return Err(LowerError::new(0, 0, UNSUPPORTED));
        }
        Ok(())
    }
}
