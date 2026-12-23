//! Runtime SIMD pointer and memory lanes, as the reference expands them
//! (`simd-arithmetic/arithmetic.rs`):
//!
//! - `simd_arith_offset::<T, U>(pointers, offsets)`: each pointer lane
//!   moved by its offset lane in elements of its pointee (wrapping);
//! - `simd_cast_ptr`, `simd_expose_provenance` and
//!   `simd_with_exposed_provenance`: each lane's pointer or address,
//!   unchanged;
//! - `simd_gather::<T, U, V>(values, pointers, mask)`: a copy of `values`
//!   whose lane `k` is read through pointer lane `k` where mask lane `k`
//!   is nonzero; `simd_scatter` writes value lane `k` through pointer
//!   lane `k` for each nonzero mask lane, in lane order;
//! - `simd_masked_load::<V, U, T, ALIGN>(mask, ptr, default)` and
//!   `simd_masked_store(mask, ptr, value)`: the same over the consecutive
//!   elements at `ptr` (its alignment is the caller's promise).
//!
//! Each masked lane is a branch around its read or write.

use super::func::Frame;
use super::simdintrinsic::Lanes;
use super::simdkernel::Lowered;
use super::{LResult, Lower, UNSUPPORTED};
use crate::lowered::{BinOp, Inst, Operand, Pred, Term};
use crate::names::NONE;
use crate::types::ty::{TyId, TyKind};

impl Lower<'_> {
    /// SIMD pointer or memory intrinsic `name`; `None` for another.
    pub(super) fn simd_memory_call(
        &mut self,
        at: (Frame, u32),
        name: &str,
        (targs, result): (&[TyId], TyId),
        args: &[u32],
    ) -> LResult<Option<Lowered>> {
        let (frame, node) = at;
        let unsupported = |this: &Self| this.error(frame, node, UNSUPPORTED);
        let lowered = match (name, targs, args) {
            ("simd_arith_offset", &[t, u], &[p, o]) => {
                let (Some(pointers), Some(offsets)) = (self.lanes(t), self.lanes(u)) else {
                    return Err(unsupported(self));
                };
                let size = self.pointee_size(t).ok_or_else(|| unsupported(self))?;
                let inputs = [(p, pointers), (o, offsets)];
                self.lane_map(at, (pointers, t), &inputs, |this, l| {
                    let count =
                        this.resize(offsets.ty, offsets.signed, crate::lowered::Ty::I64, l[1]);
                    let step = this.p.int(u128::from(size));
                    let offset = this.bin(BinOp::Mul, crate::lowered::Ty::I64, count, step);
                    let dst = this.temp();
                    this.emit(Inst::Index {
                        dst,
                        base: l[0],
                        offset,
                    });
                    Some(Operand::Temp(dst))
                })?
            }
            (
                "simd_cast_ptr" | "simd_expose_provenance" | "simd_with_exposed_provenance",
                &[t, _],
                &[v],
            ) => {
                let (Some(from), Some(to)) = (self.lanes(t), self.lanes(result)) else {
                    return Err(unsupported(self));
                };
                self.lane_map(at, (to, result), &[(v, from)], |this, l| {
                    Some(this.copy(to.ty, l[0]))
                })?
            }
            ("simd_gather" | "simd_scatter", &[t, u, v], &[values, pointers, mask]) => {
                let (Some(values_l), Some(pointers_l), Some(mask_l)) =
                    (self.moved_lanes(t), self.lanes(u), self.lanes(v))
                else {
                    return Err(unsupported(self));
                };
                let lanes = [values_l, pointers_l, mask_l];
                self.masked_lanes(at, name == "simd_gather", lanes, [values, pointers, mask])?
            }
            ("simd_masked_load" | "simd_masked_store", &[v, _, t, _], &[mask, ptr, values]) => {
                let (Some(mask_l), Some(values_l)) = (self.lanes(v), self.moved_lanes(t)) else {
                    return Err(unsupported(self));
                };
                let ptr = self.operand(frame, ptr, node)?;
                let load = name == "simd_masked_load";
                self.contiguous_lanes(at, load, (mask_l, values_l, t), (mask, ptr, values))?
            }
            _ => return Ok(None),
        };
        Ok(Some(lowered))
    }

    /// The byte size of the pointee of pointer vector `t`'s lanes.
    fn pointee_size(&self, t: TyId) -> Option<u64> {
        let (elem, _) = self.vector_shape(t)?;
        let TyKind::Pointer { pointee, .. } = self.typed.types.kind(elem) else {
            return None;
        };
        let layout = self.typed.layouts.get(pointee);
        layout.is_sized().then_some(layout.size)
    }

    /// `simd_gather` (`gather`) or `simd_scatter` over vectors of
    /// `[values, pointers, mask]` lanes.
    fn masked_lanes(
        &mut self,
        at: (Frame, u32),
        gather: bool,
        [values_l, pointers_l, mask_l]: [Lanes; 3],
        [values, pointers, mask]: [u32; 3],
    ) -> LResult<Lowered> {
        let (frame, node) = at;
        if pointers_l.count != values_l.count || mask_l.count != values_l.count {
            return Err(self.error(frame, node, UNSUPPORTED));
        }
        let t = self.b.values[frame.values + values as usize].ty;
        let out = match gather {
            true => Some(
                self.lane_map(at, (values_l, t), &[(values, values_l)], |_, l| Some(l[0]))?
                    .1,
            ),
            false => None,
        };
        let (values, pointers, mask) = (
            self.vector_addr(frame, values, node)?,
            self.vector_addr(frame, pointers, node)?,
            self.vector_addr(frame, mask, node)?,
        );
        for k in 0..values_l.count {
            let join = self.mask_branch(mask, mask_l, k);
            let ptr = self.lane(pointers, pointers_l, k);
            self.transfer_lane(out, (values, values_l, k), ptr);
            self.terminate(Term::Jump(join));
            self.start(join);
        }
        Ok((None, out.unwrap_or(NONE)))
    }

    /// `simd_masked_load` (`load`) or `simd_masked_store` over vectors of
    /// `mask` and `values` lanes and the elements at `ptr`.
    fn contiguous_lanes(
        &mut self,
        at: (Frame, u32),
        load: bool,
        (mask_l, values_l, t): (Lanes, Lanes, TyId),
        (mask, ptr, values): (u32, Operand, u32),
    ) -> LResult<Lowered> {
        let (frame, node) = at;
        if mask_l.count != values_l.count {
            return Err(self.error(frame, node, UNSUPPORTED));
        }
        let out = match load {
            true => Some(
                self.lane_map(at, (values_l, t), &[(values, values_l)], |_, l| Some(l[0]))?
                    .1,
            ),
            false => None,
        };
        let (values, mask) = (
            self.vector_addr(frame, values, node)?,
            self.vector_addr(frame, mask, node)?,
        );
        for k in 0..values_l.count {
            let join = self.mask_branch(mask, mask_l, k);
            let lane = self.lane_addr(ptr, values_l, k);
            self.transfer_lane(out, (values, values_l, k), lane);
            self.terminate(Term::Jump(join));
            self.start(join);
        }
        Ok((None, out.unwrap_or(NONE)))
    }

    /// Branches on mask lane `k` of the vector at `mask`: the current block
    /// continues in a new block for a nonzero lane; the returned label
    /// joins the two.
    fn mask_branch(&mut self, mask: Operand, lanes: Lanes, k: u64) -> u32 {
        let m = self.lane(mask, lanes, k);
        let set = self.cmp(Pred::Ne, lanes.ty, m, Operand::Int(0));
        let (then, join) = (self.label(), self.label());
        self.terminate(Term::Branch {
            cond: set,
            then,
            els: join,
        });
        self.start(then);
        join
    }

    /// Reads the element at `ptr` into lane `k` of slot `out` (a gather or
    /// load), else writes lane `k` of the vector at `values` to `ptr`.
    fn transfer_lane(
        &mut self,
        out: Option<u32>,
        (values, lanes, k): (Operand, Lanes, u64),
        ptr: Operand,
    ) {
        match out {
            Some(slot) => {
                let dst = self.temp();
                self.emit(Inst::LoadPtr {
                    dst,
                    ty: lanes.ty,
                    ptr,
                });
                let base = self.slot_addr(slot);
                self.set_lane(base, lanes, k, Operand::Temp(dst));
            }
            None => {
                let value = self.lane(values, lanes, k);
                self.emit(Inst::StorePtr {
                    ty: lanes.ty,
                    value,
                    ptr,
                });
            }
        }
    }
}
