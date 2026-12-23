//! Truth values in memory shared with other data.
//!
//! In a whole graph ([`super::compact`]) a `bool` in an object or behind a
//! pointer is loaded and stored as the byte it is, and converted where it
//! is read: another variant, or another field of a union, may keep a byte of
//! any value there, and what copies that must not see a truth value
//! (`pa32/README.md`, `hosted-shared-payload`; an `i1` access of the byte
//! tells the optimizer that one bit is all it holds). A slot of a `bool`
//! alone is an `i1`. The course's own units load and store an `i1` in
//! every place, as their references do.

use super::Lower;
use crate::lowir::{ConvOp, Inst, Operand, Ty};

impl Lower<'_> {
    /// Adds `inst` to the current block, its access of a truth value in
    /// an object or behind a pointer as a byte's.
    #[inline]
    pub(super) fn push_inst(&mut self, inst: Inst) {
        match inst {
            Inst::LoadPtr { ty: Ty::I1, .. }
            | Inst::StorePtr { ty: Ty::I1, .. }
            | Inst::Load { ty: Ty::I1, .. }
            | Inst::Store { ty: Ty::I1, .. }
                if self.whole_graph() =>
            {
                self.push_truth(inst);
            }
            inst => self.p.insts.push(inst),
        }
    }

    fn push_truth(&mut self, inst: Inst) {
        let own = |slot: u32| self.f.slot_types[slot as usize] == Ty::I1;
        match inst {
            Inst::Load { slot, .. } | Inst::Store { slot, .. } if own(slot) => {
                self.p.insts.push(inst);
            }
            Inst::Load { dst, slot, .. } => {
                let a = self.temp();
                let ty = Ty::U8;
                self.p.insts.push(Inst::Load { dst: a, ty, slot });
                self.push_bit(dst, a);
            }
            Inst::LoadPtr { dst, ptr, .. } => {
                let a = self.temp();
                let ty = Ty::U8;
                self.p.insts.push(Inst::LoadPtr { dst: a, ty, ptr });
                self.push_bit(dst, a);
            }
            Inst::Store { value, slot, .. } => {
                let (ty, value) = (Ty::U8, self.truth_byte(value));
                self.p.insts.push(Inst::Store { ty, value, slot });
            }
            Inst::StorePtr { value, ptr, .. } => {
                let (ty, value) = (Ty::U8, self.truth_byte(value));
                self.p.insts.push(Inst::StorePtr { ty, value, ptr });
            }
            inst => self.p.insts.push(inst),
        }
    }

    /// `dst` is the truth value of byte `a`.
    fn push_bit(&mut self, dst: u32, a: u32) {
        self.p.insts.push(Inst::Convert {
            dst,
            op: ConvOp::Trunc,
            to: Ty::I1,
            from: Ty::U8,
            a: Operand::Temp(a),
        });
    }

    /// The byte of truth value `value`.
    fn truth_byte(&mut self, value: Operand) -> Operand {
        if let Operand::Int(_) = value {
            return value;
        }
        let dst = self.temp();
        self.p.insts.push(Inst::Convert {
            dst,
            op: ConvOp::Zext,
            to: Ty::U8,
            from: Ty::I1,
            a: value,
        });
        Operand::Temp(dst)
    }
}
