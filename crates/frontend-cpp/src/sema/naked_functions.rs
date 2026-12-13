#![forbid(unsafe_code)]
//! Translation of dev/src/sema/naked_functions.cpp.
use super::analyzer_h::{Analyzer, AnalyzerFailure};
use super::ast_declarations_h::FunctionBody;
use super::ast_statements_h::{AsmStmt, CompoundStmt, ExpressionStmt, Stmt, compound_statements};
use super::function_records_h::FunctionEntity;
use crate::compat::node::Must as _;
use crate::compat::node::Node;

fn invalid_statement(statement: Node<'_, Stmt>) -> Option<Node<'_, Stmt>> {
    if let Some(compound) = statement.downcast::<CompoundStmt>() {
        for child in compound_statements(compound) {
            if let Some(invalid) = invalid_statement(child) {
                return Some(invalid);
            }
        }
        return None;
    }
    if statement
        .downcast::<ExpressionStmt>()
        .is_some_and(|expr| expr.expression.is_null())
    {
        return None;
    }
    if statement
        .downcast::<AsmStmt>()
        .is_some_and(|asm| !asm.is_extended && !asm.is_goto)
    {
        return None;
    }
    Some(statement)
}

impl Analyzer<'_> {
    #[inline(never)]
    pub(super) fn check_naked_definition(
        &self,
        function: &FunctionEntity,
        body: &FunctionBody,
    ) -> Result<(), AnalyzerFailure> {
        if function.constructor.get()
            || function.destructor.get()
            || function.always_inline().get()
            || function.is_constexpr.get()
            || !body.ctor_initializer.is_null()
            || !body.try_block.is_null()
        {
            return Err(Self::error(
                self,
                body.body.get().must().base_.location,
                super::analyzer_h::Message::new(
                    c"naked function cannot require C++ entry, exit or inline machinery",
                ),
            ));
        }
        if let Some(invalid) = invalid_statement(body.body.get().must().upcast()) {
            return Err(Self::error(
                self,
                invalid.location,
                super::analyzer_h::Message::new(
                    c"naked function permits only basic asm and empty statements",
                ),
            ));
        }
        Ok(())
    }
}
