//! Inline assembly blocks (PA32, [`crate::types`]' `asm`): each operand's
//! input is a value, each output a place the block writes, in source
//! order. A deferred binding an output initializes takes the output's
//! type with fresh regions, as a destructuring leaf takes its
//! component's.

use super::{Place, UNIT, Val, Walk};
use crate::syntax::{Kind, NodeId};
use crate::types::asm::operand_parts;

impl Walk<'_, '_> {
    /// Inline assembly block `node`.
    pub(super) fn inline_asm(&mut self, node: NodeId) -> Val {
        let Kind::InlineAsm { operands, .. } = self.ast.node(node).kind else {
            unreachable!("an inline assembly block");
        };
        for &raw in self.ast.list(operands) {
            let (input, output) = operand_parts(
                (self.rx.k, self.rx.typed, self.file),
                self.ast,
                NodeId::from_index(raw),
            );
            if let Some(input) = input
                && input_only(input, output)
            {
                self.expr(input, None);
            }
            let Some(place) = output else { continue };
            if let Some(def) = self.take_deferred(place) {
                let ty = match crate::regions::node_type(self.rx.typed, self.file, place) {
                    Some(t) => self.fresh_type(t),
                    None => UNIT,
                };
                self.locals.insert(def, ty);
            }
            self.eval(place, None);
        }
        Val {
            ty: self.node_type(node),
            place: Place::Local,
        }
    }
}

/// Whether an operand's input is not also its output place (an unsplit
/// `inout`, walked once as the place).
fn input_only(input: NodeId, output: Option<NodeId>) -> bool {
    output != Some(input)
}
