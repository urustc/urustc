//! Translation of dev/src/sema/comparison_operators.cpp.
#![forbid(unsafe_code)]

use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::analyzer_operators_cpp::comparison_boundary::{
    ComparisonArguments, ComparisonCandidate, ComparisonGraph, ComparisonScope, ComparisonSyntax,
};
use super::expression_facts_h::{ExprFacts, kImplicit};
use super::token_kind_h::TokenKind;
use crate::compat::cpp_try;

impl<'g, 'id> ComparisonGraph<'g, '_, 'id> {
    #[inline(never)]
    pub(super) fn resolve_comparison(
        &self,
        expr: ComparisonSyntax<'g, 'id>,
        op: TokenKind,
        operands: ComparisonArguments<'_, 'g, 'id>,
        scope: ComparisonScope<'g, 'id>,
        class_operand: bool,
    ) -> Result<Option<&'g ExprFacts>, AnalyzerFailure> {
        self.begin_overload_resolution();
        let mut reverse = operands.ordered(true);
        let relational = matches!(
            op,
            TokenKind::OP_LT | TokenKind::OP_LE | TokenKind::OP_GT | TokenKind::OP_GE
        );
        let rewriting = if relational {
            TokenKind::OP_SPACESHIP
        } else if op == TokenKind::OP_NE {
            TokenKind::OP_EQ
        } else {
            op
        };
        cpp_try!(self.collect_comparison(op, operands, scope, class_operand, 0));
        if relational || op == TokenKind::OP_NE {
            cpp_try!(self.collect_comparison(rewriting, operands, scope, class_operand, 1));
        }
        if op == TokenKind::OP_EQ
            || op == TokenKind::OP_NE
            || relational
            || op == TokenKind::OP_SPACESHIP
        {
            cpp_try!(reverse.with_arguments(|arguments| {
                self.collect_comparison(rewriting, arguments, scope, class_operand, 3)
            }));
        }
        if self.analyzer().failed() || self.overload_count() == 0 {
            return Ok(None);
        }
        let mut best = 0;
        let mut i = 1;
        while i < self.overload_count() {
            let current = self.overload_at(i);
            let chosen = self.overload_at(best);
            if cpp_try!(self.rank_overloads(current, chosen)) > 0 {
                best = i;
            }
            i += 1;
        }
        i = 0;
        while i < self.overload_count() {
            if i != best {
                let chosen = self.overload_at(best);
                let current = self.overload_at(i);
                if cpp_try!(self.rank_overloads(chosen, current)) <= 0 {
                    cpp_try!(Analyzer::substitution_error(
                        self.analyzer(),
                        expr.location(),
                        Message::new(c"ambiguous overloaded comparison"),
                        false
                    ));
                    return Ok(None);
                }
            }
            i += 1;
        }
        let chosen = self.overload_at(best);
        if chosen.rewrite() != 0 {
            return self.rewrite_comparison(expr, op, operands, chosen, scope);
        }
        if chosen.has_function() {
            return self.select_overload(expr, op, operands, chosen, scope);
        }
        let converters = [
            self.builtin_converter(chosen, 0),
            self.builtin_converter(chosen, 1),
        ];
        for (i, converter) in converters.into_iter().enumerate() {
            if let Some(converter) = converter
                && !converter.is_constructor()
            {
                cpp_try!(self.convert_builtin_operand(operands, i, converter));
            }
        }
        Ok(None)
    }

    fn collect_comparison(
        &self,
        token: TokenKind,
        arguments: ComparisonArguments<'_, 'g, 'id>,
        scope: ComparisonScope<'g, 'id>,
        class_operand: bool,
        kind: u8,
    ) -> Result<(), AnalyzerFailure> {
        cpp_try!(self.lookup_overloads(token, arguments, scope));
        self.record_overload_candidates();
        let first_candidate = self.overload_count();
        let same_enum = cpp_try!(self.function_overloads(token, arguments, class_operand, kind));
        if class_operand {
            cpp_try!(self.class_overloads(token, arguments));
        } else if let Some(parameters) = cpp_try!(self.builtin_pair(token, arguments, same_enum)) {
            let sequences = cpp_try!(self.reserve_pair());
            if cpp_try!(self.implicit_operand(arguments, parameters, sequences, 0))
                && cpp_try!(self.implicit_operand(arguments, parameters, sequences, 1))
            {
                cpp_try!(self.push_builtin_pair(sequences, kind));
            } else {
                self.discard_pair(sequences);
            }
        }
        for i in first_candidate..self.overload_count() {
            self.mark_overload(i, kind);
            if kind & 2 != 0 {
                self.swap_pair(self.overload_at(i).sequences());
            }
        }
        Ok(())
    }

    fn rewrite_comparison(
        &self,
        expr: ComparisonSyntax<'g, 'id>,
        op: TokenKind,
        operands: ComparisonArguments<'_, 'g, 'id>,
        chosen: ComparisonCandidate<'id>,
        scope: ComparisonScope<'g, 'id>,
    ) -> Result<Option<&'g ExprFacts>, AnalyzerFailure> {
        let reversed = chosen.rewrite() & 2 != 0;
        let mut pair = operands.ordered(reversed);
        pair.with_arguments(|arguments| {
            if reversed {
                self.swap_pair(chosen.sequences());
            }
            let selected_op = if op == TokenKind::OP_EQ || op == TokenKind::OP_NE {
                TokenKind::OP_EQ
            } else {
                TokenKind::OP_SPACESHIP
            };
            let location = expr.location();
            let call = cpp_try!(self.synthetic_call(arguments, selected_op, location));
            let call_syntax = call.syntax();
            if chosen.has_function() {
                if cpp_try!(self.select_overload(
                    call_syntax,
                    selected_op,
                    arguments,
                    chosen,
                    scope
                ))
                .is_none()
                {
                    return Ok(None);
                }
            } else if cpp_try!(self.compare_three_way(call.builtin_operands(), scope)).is_none() {
                return Ok(None);
            }
            call_syntax.flag(kImplicit);
            if (op == TokenKind::OP_EQ || op == TokenKind::OP_NE) && !self.returns_bool(call_syntax)
            {
                cpp_try!(Analyzer::substitution_error(
                    self.analyzer(),
                    location,
                    Message::new(
                        c"a rewritten equality comparison requires operator== returning bool"
                    ),
                    false
                ));
                return Ok(None);
            }
            let replacement = if op == TokenKind::OP_NE {
                cpp_try!(self.negate_comparison(call_syntax, location))
            } else if op != TokenKind::OP_EQ {
                cpp_try!(self.compare_with_zero(call_syntax, op, reversed, location))
            } else {
                call_syntax
            };
            self.publish_rewrite(expr, replacement, scope)
        })
    }
}
