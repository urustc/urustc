//! Inline assembly blocks ([`crate::types`]' `asm`): a call of the
//! block's [`Rvalue::Asm`] callee, of signature `unsafe fn(inputs) ->
//! (outputs)`, then one store per output place of the result's field,
//! left to right. Each operand's input value, then its output's place (a
//! projection's, formed after the value), evaluate in source order
//! before the call (rustc's MIR `InlineAsm` operands): a place is formed
//! by its own task ([`Task::AsmPlace`]), so the places stack in operand
//! order whether direct (`s.a`, `*p`) or evaluated (`a[i]`). An unsplit
//! `inout` forms its place once and reads it for the input (rustc's
//! `InOut { in_value: copy place, out_place: place }`: `*next()` calls
//! `next` once). The stores are the block's: an immutable local's second
//! write or a loan conflict is reported at it. A `const` operand is an
//! inline constant, a `sym` function its item's value; a `sym` static is
//! no input. The value of a block with labels is the result's last field,
//! the number of its exit, else `()`.

use super::Rvalue;
use super::build::{Builder, Task};
use super::{Place, ProjKind};
use crate::names::NONE;
use crate::syntax::{Kind, NodeId};
use crate::types::Fact;
use crate::types::asm::operand_parts as parts;
use crate::types::ty::TyKind;

impl Builder<'_> {
    /// Starts block `node`: its operands, in order, then [`Task::Asm`].
    pub(super) fn asm_start(&mut self, node: NodeId) {
        let Kind::InlineAsm { operands, .. } = self.ast.node(node).kind else {
            unreachable!("an inline assembly block");
        };
        self.push(Task::Asm(node));
        let ops: Vec<NodeId> = self
            .ast
            .list(operands)
            .iter()
            .map(|&raw| NodeId::from_index(raw))
            .collect();
        for &o in ops.iter().rev() {
            let (input, output) = parts((self.k, self.typed, self.file), self.ast, o);
            if let Some(place) = output
                && !self.is_local_place(place)
            {
                self.push(Task::AsmPlace(place));
                if input == output {
                    continue;
                }
            }
            if let Some(input) = input {
                // A `const` operand's inline constant is read as a
                // constant of its own in LowIR ([`super::Outline`]).
                if let Kind::AsmOperand {
                    dir: crate::syntax::AsmDir::Const,
                    ..
                } = self.ast.node(o).kind
                {
                    let key = crate::names::node_key(self.file, input.index());
                    self.asm_consts.insert(key, ());
                }
                self.push(Task::Expr(input));
            }
        }
    }

    /// Calls block `node` and stores its outputs.
    pub(super) fn asm_end(&mut self, node: NodeId) {
        let Kind::InlineAsm { operands, .. } = self.ast.node(node).kind else {
            unreachable!("an inline assembly block");
        };
        let ops: Vec<NodeId> = self
            .ast
            .list(operands)
            .iter()
            .map(|&raw| NodeId::from_index(raw))
            .collect();
        let (mut inputs, mut places) = (Vec::new(), Vec::new());
        // The unsplit `inout` places read for their inputs, by input.
        let mut reads = Vec::new();
        for &o in ops.iter().rev() {
            let (input, output) = parts((self.k, self.typed, self.file), self.ast, o);
            if let Some(at) = output
                && input == output
                && !self.is_local_place(at)
            {
                let place = self.pop_place();
                places.push(place);
                reads.push((inputs.len(), place, self.ty(at)));
                inputs.push(NONE);
                continue;
            }
            if let Some(place) = output {
                let place = match self.is_local_place(place) {
                    true => {
                        let def = self.fact(place, |fact| match fact {
                            Fact::Assign { def, .. } => Some(def),
                            _ => None,
                        });
                        self.local_place(def, node)
                    }
                    false => self.pop_place(),
                };
                places.push(place);
            }
            if input.is_some() {
                inputs.push(self.pop_result());
            }
        }
        for &(at, place, ty) in reads.iter().rev() {
            inputs[at] = self.value(ty, Rvalue::Read(place), node);
        }
        inputs.reverse();
        places.reverse();
        let (signature, record) = self.fact(node, |fact| match fact {
            Fact::Asm { signature, record } => Some((signature, record)),
            _ => None,
        });
        let TyKind::Function { result, .. } = self.typed.types.kind(signature) else {
            unreachable!("an assembly signature");
        };
        let callee = self.value(signature, Rvalue::Asm(record), node);
        let at = self.out.args.len() as u32;
        self.out.args.push(inputs.len() as u32);
        self.out.args.extend_from_slice(&inputs);
        let call = self.value(
            result,
            Rvalue::Call {
                signature,
                callee,
                args: at,
            },
            node,
        );
        let fields: Vec<_> = match self.typed.types.kind(result) {
            TyKind::Tuple(list) => self.typed.types.list(list).to_vec(),
            _ => Vec::new(),
        };
        let outputs = places.len();
        let field = |this: &mut Self, k: usize, ty| {
            let p =
                this.push_projection(ty, Place::Temporary(call), ProjKind::Field(k as u32), node);
            let from = if p == NONE {
                Place::Temporary(call)
            } else {
                Place::Projection(p)
            };
            this.value(ty, Rvalue::Read(from), node)
        };
        for (k, (place, &ty)) in places.into_iter().zip(&fields).enumerate() {
            let v = field(self, k, ty);
            self.store(place, v, node);
        }
        let v = match fields.get(outputs) {
            Some(&exit) => field(self, outputs, exit),
            None => self.unit(node),
        };
        self.finish(node, v);
    }
}
