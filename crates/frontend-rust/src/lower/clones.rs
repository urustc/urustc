//! rustc's own `Clone::clone` of a closure, tuple or function, which no
//! impl defines: the call site copies the argument's referent, then
//! clones each leaf that is not `Copy` into the copy, in field order.
//!
//! Under `--panic=unwind` each leaf's `clone` runs in a handler region
//! whose pad destroys the leaves cloned before it, latest first, then
//! continues through the call's own cleanup, as rustc's clone shim
//! does.

use super::aggr::Repr;
use super::cleanup::Step as Cleanup;
use super::func::Frame;
use super::{LResult, Lower};
use crate::lowered::{Inst, Operand, Ty};
use crate::monomorphization::CloneLeaf;
use crate::names::NONE;
use crate::types::ty::{TyId, TyKind};

/// A leaf of a builtin `Clone`: its type, its offset in the value and its
/// type's `clone`.
#[derive(Clone, Copy)]
struct Step {
    ty: TyId,
    offset: u64,
    target: u32,
}

/// The handler pad of a leaf's `clone` after others: the leaves cloned
/// before it, each the recipe of its destruction and its offset in the
/// copy's slot, and the cleanup the call's own pad goes to.
#[derive(Debug)]
pub struct ClonePad {
    label: u32,
    target: u32,
    slot: u32,
    cloned: Vec<(u32, u64)>,
}

impl Lower<'_> {
    /// A call of rustc's own `Clone::clone` of a closure, tuple or
    /// function through callee value `callee`
    /// ([`crate::monomorphization::Mono::copy_clones`]): a copy of the argument's
    /// referent, a value of type `result`, and its leaves' clones;
    /// zero-sized ones run too.
    pub(super) fn copy_clone_call(
        &mut self,
        frame: Frame,
        (callee, result): (u32, TyId),
        args: u32,
        node: u32,
    ) -> LResult<Option<(Option<Operand>, u32)>> {
        let Some(leaves) = self.mono.copy_clones.get(&(frame.values as u32 + callee)) else {
            return Ok(None);
        };
        let mut steps = Vec::with_capacity(leaves.len());
        for leaf in leaves {
            steps.push(
                self.clone_step(result, leaf)
                    .ok_or_else(|| self.error(frame, node, super::UNSUPPORTED))?,
            );
        }
        let ptr = self.operand(frame, self.b.args[args as usize + 1], node)?;
        // The cleanup of the call's unwind edge, if it has one.
        let cleanup = std::mem::replace(&mut self.f.eh.target, NONE);
        let unwinds = cleanup != NONE && leaves.iter().any(|leaf| !leaf.cloned.is_empty());
        let layout = *self.typed.layouts.get(result);
        let repr = self.repr(result);
        // A copy of no object has storage only for a leaf's unwinding.
        let slot = match repr {
            Some(Repr::Obj { size, align, .. }) => {
                let slot = self.call_slot(size, align);
                let dst = self.slot_addr(slot);
                let obj = self.p.objs.len() as u32;
                self.p.objs.push((size, align));
                self.emit(Inst::CopyObj { obj, src: ptr, dst });
                slot
            }
            Some(_) if unwinds => self.obj_slot(layout.size.max(1), layout.align),
            Some(_) => NONE,
            None => return Err(self.error(frame, node, super::UNSUPPORTED)),
        };
        let mut scalar = None;
        for (step, leaf) in steps.into_iter().zip(leaves) {
            let src = self.offset_ptr(ptr, step.offset);
            let field = match slot {
                NONE => None,
                _ => {
                    let base = self.slot_addr(slot);
                    Some(self.offset_ptr(base, step.offset))
                }
            };
            self.f.eh.target = cleanup;
            if unwinds && self.shares_cleanup() {
                for &(recipe, offset) in &leaf.cloned {
                    let step = Cleanup::Leaf {
                        slot,
                        offset,
                        recipe,
                    };
                    self.f.eh.target = self.list_before(step, node, self.f.eh.target);
                }
                self.eh_begin();
            } else if unwinds && !leaf.cloned.is_empty() {
                self.f.eh.target = NONE;
                let label = self.label();
                self.eh_region(label);
                self.f.eh.clones.push(ClonePad {
                    label,
                    target: cleanup,
                    slot,
                    cloned: leaf.cloned.clone(),
                });
            } else {
                self.eh_begin();
            }
            let value = self.clone_leaf(frame, step, src, field, node)?;
            self.eh_after();
            scalar = value.or(scalar);
        }
        Ok(Some(match repr {
            // One field holds the scalar; the others are zero-sized. A
            // cloned one yields it, else the copy loads it.
            Some(Repr::Scalar(ty)) => {
                let value = scalar.unwrap_or_else(|| {
                    let dst = self.temp();
                    self.emit(Inst::LoadPtr { dst, ty, ptr });
                    Operand::Temp(dst)
                });
                (Some(value), NONE)
            }
            Some(Repr::Zero) => (None, NONE),
            _ => (None, slot),
        }))
    }

    /// The type, offset and `clone` of leaf `leaf` of a value of closure
    /// or tuple type `ty`.
    fn clone_step(&self, mut ty: TyId, leaf: &CloneLeaf) -> Option<Step> {
        let types = &self.typed.types;
        let mut offset = 0;
        for &at in &leaf.path {
            offset += self.typed.layouts.offset(ty, at);
            ty = match types.kind(ty) {
                TyKind::Closure { id, targs, .. } => {
                    *types.closure_env(id, targs)?.get(at as usize)?
                }
                TyKind::Tuple(items) => *types.list(items).get(at as usize)?,
                _ => return None,
            };
        }
        Some(Step {
            ty,
            offset,
            target: leaf.target,
        })
    }

    /// Leaf `step`'s `clone(src)` into `field` of the copy, if it has
    /// one; a scalar result.
    fn clone_leaf(
        &mut self,
        frame: Frame,
        step: Step,
        src: Operand,
        field: Option<Operand>,
        node: u32,
    ) -> LResult<Option<Operand>> {
        self.demand_body(frame, step.target, node)?;
        let repr = self.repr(step.ty);
        let start = self.p.args.len();
        let out = field.filter(|_| matches!(repr, Some(Repr::Obj { abi: None, .. })));
        // In a whole graph a result has storage of its own
        // ([`super::facts`]), from which it is copied.
        let own = match repr {
            Some(Repr::Obj { size, align, .. }) if out.is_some() && self.whole_graph() => {
                self.obj_slot(size, align)
            }
            _ => NONE,
        };
        let to = match own {
            NONE => out,
            slot => Some(self.slot_addr(slot)),
        };
        self.p.args.extend(to);
        self.p.args.push(src);
        let passed = (self.p.args.len() - start) as u32;
        let call = self.call_site(Operand::Sym(step.target), passed, u32::MAX, false);
        let ret = match repr {
            _ if out.is_some() => Ty::Void,
            Some(Repr::Scalar(ty) | Repr::Obj { abi: Some(ty), .. }) => ty,
            Some(Repr::Zero) => Ty::Void,
            _ => return Err(self.error(frame, node, super::UNSUPPORTED)),
        };
        let dst = if ret == Ty::Void { 0 } else { self.temp() };
        self.emit(Inst::Call { dst, ret, call });
        if let (Some(field), true) = (out, own != NONE) {
            let from = self.slot_addr(own);
            let align = self.typed.layouts.get(step.ty).align;
            self.transfer(step.ty, from, align, field, align);
        }
        let value = (ret != Ty::Void).then_some(Operand::Temp(dst));
        if let (Some(value), Some(ptr)) = (value, field) {
            self.store_whole(step.ty, ret, value, ptr);
        }
        Ok(value)
    }

    /// The pads of the body's leaf clones: each saves the exception,
    /// destroys the leaves cloned before it in a region whose handler
    /// aborts, then goes to the call's cleanup.
    pub(super) fn clone_pads(&mut self) {
        for pad in std::mem::take(&mut self.f.eh.clones) {
            self.eh_pad(pad.label);
            let handler = self.label();
            self.emit(Inst::EhTry { handler });
            for &(recipe, offset) in pad.cloned.iter().rev() {
                let base = self.slot_addr(pad.slot);
                let ptr = self.offset_ptr(base, offset);
                self.call_glue(recipe, ptr);
            }
            self.emit(Inst::EhEnd);
            self.terminate(crate::lowered::Term::Jump(pad.target));
            self.eh_aborts(handler);
        }
    }
}
