//! Translation of dev/src/lower/comparison_lowering.cpp.
#![forbid(unsafe_code)]
use super::ast_expressions_h::Expr;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, RValue};
use super::lowir_local_kinds_h::BlockKind;
use super::token_kind_h::TokenKind;
use crate::compat::cpp_try;
use crate::compat::node::{Must as _, Node};

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    /// Emit the comparison branches in their original order. The owning
    /// lowering demand handles the linked operands and result expressions.
    #[inline(never)]
    pub(super) fn materialize_comparison(
        &self,
        values: [Option<Node<'u, Expr>>; 4],
        mut compare: impl FnMut(TokenKind) -> Result<RValue, EmissionFailure>,
        mut initialize: impl FnMut(Node<'u, Expr>) -> Result<(), EmissionFailure>,
    ) -> Result<(), EmissionFailure> {
        let end = cpp_try!(self.new_block(BlockKind::CondEnd));
        let tests = [TokenKind::OP_EQ, TokenKind::OP_LT, TokenKind::OP_GT];
        let tested = if values[3].is_none() { 2 } else { 3 };
        for i in 0..tested {
            let selected = cpp_try!(self.new_block(BlockKind::CondThen));
            let next = cpp_try!(self.new_block(BlockKind::CondElse));
            let comparison = cpp_try!(compare(tests[i]));
            cpp_try!(self.branch(&comparison, selected, next));
            cpp_try!(self.place(selected));
            cpp_try!(initialize(values[if i < 2 { 1 - i } else { i }].must()));
            cpp_try!(self.jump(end));
            cpp_try!(self.place(next));
        }
        cpp_try!(initialize(values[tested].must()));
        cpp_try!(self.jump(end));
        self.place(end)
    }
}
