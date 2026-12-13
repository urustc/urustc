//! Translation of dev/src/sema/constant_comparisons.cpp.
#![forbid(unsafe_code)]

use crate::analyzer_h::AnalyzerFailure;
use crate::ast_expressions_h::{BinaryExpr, Expr};
use crate::compat::cpp_try;
use crate::compat::node::Node;
use crate::constant_interpreter_h::ConstantInterpreter;
use crate::constant_values_h::ConstValueDraft;
use crate::token_kind_h::TokenKind;

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    /// Run the original category tests. The owner supplies the typed operand,
    /// scalar and target demands so this control sequence needs no raw access.
    #[inline(never)]
    pub(super) fn materialize_comparison(
        &mut self,
        expr: Node<'a, BinaryExpr>,
        values: [Option<Node<'a, Expr>>; 4],
        mut operand: impl FnMut(
            &mut Self,
            Option<Node<'a, Expr>>,
            &mut ConstValueDraft<'a>,
        ) -> Result<bool, AnalyzerFailure>,
        mut compare: impl FnMut(
            &mut Self,
            TokenKind,
            ConstValueDraft<'a>,
            ConstValueDraft<'a>,
            u32,
        ) -> Result<Option<bool>, AnalyzerFailure>,
        initialize: impl FnOnce(&mut Self, Option<Node<'a, Expr>>) -> Result<bool, AnalyzerFailure>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut left = ConstValueDraft::zero();
        let mut right = ConstValueDraft::zero();
        if !cpp_try!(operand(self, expr.get().left.get(), &mut left))
            || !cpp_try!(operand(self, expr.get().right.get(), &mut right))
        {
            return Ok(false);
        }
        let tests = [TokenKind::OP_EQ, TokenKind::OP_LT, TokenKind::OP_GT];
        let tested = if values[3].is_none() { 2 } else { 3 };
        let mut selected = 0;
        while selected < tested {
            let Some(matched) = cpp_try!(compare(
                self,
                tests[selected],
                left,
                right,
                expr.get().base_.location
            )) else {
                return Ok(false);
            };
            if matched {
                break;
            }
            selected += 1;
        }
        initialize(
            self,
            values[if selected < 2 { 1 - selected } else { selected }],
        )
    }
}
