//! The arguments' tuple of a call through a type's own callable impl
//! ([`crate::monomorphization::Mono::impl_calls`]): the rust-call convention passes
//! the call's arguments as one tuple value, after the callee.

use super::LResult;
use super::Lower;
use super::aggr::Repr;
use super::func::Frame;
use crate::lowered::{Inst, Operand};
use crate::names::NONE;
use crate::types::ty::TyId;

impl Lower<'_> {
    /// Passes call arguments `args` as one value of their tuple type
    /// `tuple`: a scalar tuple (one scalar among zero-sized items) as
    /// that scalar, an aggregate one built in a slot.
    pub(super) fn push_tuple(
        &mut self,
        frame: Frame,
        tuple: TyId,
        args: u32,
        node: u32,
    ) -> LResult<()> {
        let count = self.b.args[args as usize] as usize;
        let items: Vec<u32> = self.b.args[args as usize + 1..args as usize + 1 + count].to_vec();
        match self.sig_repr(frame, tuple, node, false)?.0 {
            Repr::Zero => {}
            Repr::Scalar(_) => {
                for arg in items {
                    self.push_arg(frame, arg, node, false)?;
                }
            }
            Repr::Obj { abi, .. } => {
                let slot = self.construct(frame, tuple, NONE, &items, node)?;
                let operand = match abi {
                    Some(ty) => self.load(ty, slot),
                    None => {
                        let dst = self.temp();
                        self.emit(Inst::SlotAddr { dst, slot });
                        Operand::Temp(dst)
                    }
                };
                self.p.args.push(operand);
            }
        }
        Ok(())
    }
}
