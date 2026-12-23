//! `builtin # offset_of(T, path)` ([`crate::types`]'s `offsetof`):
//! rustc 1.98's desugaring, one call of the `offset_of` language
//! intrinsic per step of the path (`offset_of::<C>(variant, field)`,
//! its two arguments constants), summed left to right. The constant
//! machine and the lowering evaluate each call by kernel.

use super::Rvalue;
use super::build::Builder;
use crate::names::NONE;
use crate::syntax::{BinOp, NodeId};
use crate::types::ty::{self, TyKind};
use crate::types::{Bits, Fact, Scalar};

impl Builder<'_> {
    /// The value of `builtin # offset_of` expression `node`.
    pub(super) fn offset_of(&mut self, node: NodeId) {
        let usize_ty = self.ty(node);
        let mut sum = NONE;
        let facts = self.facts(node);
        for &(_, fact) in facts {
            let Fact::OffsetStep {
                callee,
                variant,
                field,
            } = fact
            else {
                continue;
            };
            let TyKind::FnItem { def, sig, .. } = self.typed.types.kind(callee) else {
                unreachable!("type checking selected the intrinsic");
            };
            let function = self.value(callee, Rvalue::Function(def), node);
            let variant = self.scalar_value(
                ty::U32,
                Scalar::Integer(Bits::new(u128::from(variant))),
                node,
            );
            let field =
                self.scalar_value(ty::U32, Scalar::Integer(Bits::new(u128::from(field))), node);
            if !self.live() {
                continue;
            }
            let at = self.out.args.len() as u32;
            self.out.args.extend_from_slice(&[2, variant, field]);
            let call = self.value(
                usize_ty,
                Rvalue::Call {
                    signature: sig,
                    callee: function,
                    args: at,
                },
                node,
            );
            sum = match sum {
                NONE => call,
                left => self.value(
                    usize_ty,
                    Rvalue::Binary {
                        op: BinOp::Add,
                        left,
                        right: call,
                    },
                    node,
                ),
            };
        }
        self.finish(node, sum);
    }
}
