//! Translation of dev/src/syntax/syntax_unit.h.
use super::ast_h::TranslationUnit;
use super::identifier_table_h::IdentifierTable;
use super::internal_error_h::InternalError;
use super::macro_expander_h::ExpansionFailure;
use super::parser_h::ParserOwner as Parser;
use super::parser_state_h::{ParserCounters, ParserFailure};
use super::preprocessor_h::{PreprocessorCore, PreprocessorCounters, SourcePositions};
use crate::compat::BadAlloc;
use crate::compat::byte_string::ByteString;

// Exception identity survives propagation through the existing grammar callback
// representation. Only the source's four named categories are caught by parse.
#[derive(Debug)]
pub enum SyntaxUnitFailure {
    Parser(ParserFailure<ExpansionFailure>),
    Preprocess(ExpansionFailure),
    Internal(InternalError),
    Allocation(BadAlloc),
}
impl From<ParserFailure<ExpansionFailure>> for SyntaxUnitFailure {
    fn from(error: ParserFailure<ExpansionFailure>) -> Self {
        Self::Parser(error)
    }
}
impl From<ExpansionFailure> for SyntaxUnitFailure {
    fn from(error: ExpansionFailure) -> Self {
        Self::Preprocess(error)
    }
}
impl From<BadAlloc> for SyntaxUnitFailure {
    fn from(error: BadAlloc) -> Self {
        Self::Allocation(error)
    }
}

/// The parser borrows the stack-owned token stream and arenas. The
/// preprocessor's core remains shared while the tokenizer holds the cursor.
pub struct SyntaxUnit<'a, 'env: 'a, 'tu> {
    pub(super) error_: ByteString,
    pub(super) tree_: Option<crate::compat::node::RefNode<'a, TranslationUnit>>,
    pub(super) parser_: Parser<'a, ExpansionFailure>,
    pub(super) preprocessor_: &'env PreprocessorCore<'env, 'tu>,
}
impl<'a, 'env, 'tu> SyntaxUnit<'a, 'env, 'tu> {
    pub fn error(&self) -> &ByteString {
        &self.error_
    }
    /// The identifier-table address owned by the unit's preprocessor scope.
    pub fn identifiers(&self) -> *mut IdentifierTable<'tu> {
        self.preprocessor_.identifiers_ptr()
    }
    /// Safe shared borrow of the identifier table owned by the preprocessor scope.
    pub fn identifiers_ref(&self) -> &'env IdentifierTable<'tu> {
        self.preprocessor_.identifiers()
    }
    pub fn positions(&self) -> &'env dyn SourcePositions {
        self.preprocessor_.positions()
    }
    pub fn counters(&self) -> ParserCounters {
        self.parser_.counters()
    }
    pub fn preprocessor_counters(&self) -> PreprocessorCounters {
        self.preprocessor_
            .counters_with(self.parser_.state.source_tokens())
    }

    pub fn dependency_headers(
        &self,
        include_system: bool,
    ) -> Result<Vec<ByteString>, ExpansionFailure> {
        self.preprocessor_.dependency_headers(include_system)
    }
    pub fn spelling_bytes(&self) -> u64 {
        self.parser_.state.spelling_bytes()
    }
}
