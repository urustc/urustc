//! Translation of dev/src/syntax/syntax_unit.cpp.
#![forbid(unsafe_code)]
use super::ast_record_contracts::SyntaxParseParts;
use super::internal_error_h::InternalError;
use super::macro_expander_h::{ExpansionFailure, ExpansionFailureKind};
use super::parse_token_stream_h::{ParseTokenFailure, ParseTokenFailureKind};
use super::parser_state_h::{ParserFailure, ParserFailureKind};
use super::post_tokenizer_h::{PostTokenFailure, PostTokenFailureKind};
use super::preprocessor_h::PreprocessorOptions;
use super::source_buffer_h::{SourceFailure, SourceFailureKind};
use super::source_files_h::{SourceFilesFailure, SourceFilesFailureKind};
use super::source_language_h::SourceLanguage;
use super::syntax_unit_h::{SyntaxUnit, SyntaxUnitFailure};
use crate::compat::byte_string::ByteString;
use std::ffi::CStr;

// The exception objects named by parse's catch clauses, or the propagating
// failure when no clause names its object.
enum Caught {
    Parse(super::parse_token_stream_h::ParseError),
    Preprocess(super::preprocess_error_h::PreprocessError),
    Lexical(super::source_buffer_h::SourceError),
    Internal(InternalError),
    Other(SyntaxUnitFailure),
}
// Selects the PreprocessError or SourceError object of a producer or unit
// failure. A post-token diagnostic failure (`nested` false) is caught only as a
// direct PreprocessError. Any other object is thrown again as it was.
fn caught_expansion(error: ExpansionFailure, nested: bool) -> Result<Caught, ExpansionFailure> {
    match error.into_kind() {
        ExpansionFailureKind::Preprocess(e) => Ok(Caught::Preprocess(e)),
        ExpansionFailureKind::Files(files) if nested => match files.into_kind() {
            SourceFilesFailureKind::Preprocess(e) => Ok(Caught::Preprocess(e)),
            SourceFilesFailureKind::Source(source) => match source.into_kind() {
                SourceFailureKind::Lexical(e) => Ok(Caught::Lexical(e)),
                other => Err(ExpansionFailure::Files(SourceFilesFailure::Source(
                    SourceFailure::throw(other),
                ))),
            },
            other => Err(ExpansionFailure::Files(SourceFilesFailure::throw(other))),
        },
        ExpansionFailureKind::Source(source) if nested => match source.into_kind() {
            SourceFailureKind::Lexical(e) => Ok(Caught::Lexical(e)),
            other => Err(ExpansionFailure::Source(SourceFailure::throw(other))),
        },
        other => Err(ExpansionFailure::throw(other)),
    }
}

impl<'a, 'env: 'a, 'tu> SyntaxUnit<'a, 'env, 'tu> {
    // Wire the fully constructed unit in the source constructor's order.
    pub(super) fn configure(
        &mut self,
        pragmas: &'env super::parse_token_stream_h::PragmaLog,
        options: &PreprocessorOptions,
    ) -> Result<(), SyntaxUnitFailure> {
        self.connect(options, pragmas);
        if options.language == SourceLanguage::C {
            crate::compat::cpp_try!(self.connect_c(options, pragmas));
        }
        self.connect_prelude();
        Ok(())
    }

    pub(super) fn complete_parse(
        parts: SyntaxParseParts<'_, 'a, 'env, 'tu>,
        parsed: Result<(), SyntaxUnitFailure>,
    ) -> Result<bool, SyntaxUnitFailure> {
        let result = (|| {
            crate::compat::cpp_try!(parsed);
            if parts.tree.is_none() {
                *parts.error = crate::compat::cpp_try!(
                    parts
                        .report
                        .describe(parts.parser.state.error_location(), c"syntax error",)
                );
            }
            Ok::<(), SyntaxUnitFailure>(())
        })();
        // The handlers below are the source's four catch clauses. Each
        // exception object is taken out of its slots before a handler runs;
        // an object that no clause names is thrown again unchanged.
        let caught = match result {
            Ok(()) => return Ok(parts.tree.is_some()),
            Err(SyntaxUnitFailure::Parser(parser)) => match parser.into_kind() {
                ParserFailureKind::Tokens(tokens) => match tokens.into_kind() {
                    ParseTokenFailureKind::Parse(e) => Caught::Parse(e),
                    ParseTokenFailureKind::Input(input) => match input.into_kind() {
                        PostTokenFailureKind::Input(expansion) => {
                            match caught_expansion(expansion, true) {
                                Ok(caught) => caught,
                                Err(expansion) => Caught::Other(SyntaxUnitFailure::Parser(
                                    ParserFailure::Tokens(ParseTokenFailure::Input(
                                        PostTokenFailure::Input(expansion),
                                    )),
                                )),
                            }
                        }
                        PostTokenFailureKind::Diagnostic(expansion) => {
                            match caught_expansion(expansion, false) {
                                Ok(caught) => caught,
                                Err(expansion) => Caught::Other(SyntaxUnitFailure::Parser(
                                    ParserFailure::Tokens(ParseTokenFailure::Input(
                                        PostTokenFailure::Diagnostic(expansion),
                                    )),
                                )),
                            }
                        }
                        other => Caught::Other(SyntaxUnitFailure::Parser(ParserFailure::Tokens(
                            ParseTokenFailure::Input(PostTokenFailure::throw(other)),
                        ))),
                    },
                    other => Caught::Other(SyntaxUnitFailure::Parser(ParserFailure::Tokens(
                        ParseTokenFailure::throw(other),
                    ))),
                },
                other => Caught::Other(SyntaxUnitFailure::Parser(ParserFailure::throw(other))),
            },
            Err(SyntaxUnitFailure::Preprocess(expansion)) => {
                match caught_expansion(expansion, true) {
                    Ok(caught) => caught,
                    Err(expansion) => Caught::Other(SyntaxUnitFailure::Preprocess(expansion)),
                }
            }
            Err(SyntaxUnitFailure::Internal(e)) => Caught::Internal(e),
            Err(e) => Caught::Other(e),
        };
        match caught {
            Caught::Parse(e) => {
                *parts.error = crate::compat::cpp_try!(
                    parts.report.describe(e.location(), e.runtime_error.what(),)
                );
            }
            Caught::Preprocess(e) => {
                *parts.error =
                    crate::compat::cpp_try!(parts.report.preprocessor.describe_preprocess(&e));
            }
            Caught::Lexical(e) => {
                *parts.error =
                    crate::compat::cpp_try!(parts.report.preprocessor.describe_source(&e));
            }
            Caught::Internal(e) => {
                return Err(SyntaxUnitFailure::Internal(crate::compat::cpp_try!(
                    Self::locate_report(&e, |location, message| parts
                        .report
                        .describe(location, message))
                )));
            }
            Caught::Other(e) => return Err(e),
        }
        Ok(parts.tree.is_some())
    }

    /// Construct the original located error, without a reporting demand
    /// when the exception already carries no location.
    pub(super) fn locate_report(
        error: &InternalError,
        describe: impl FnOnce(u32, &CStr) -> Result<ByteString, SyntaxUnitFailure>,
    ) -> Result<InternalError, SyntaxUnitFailure> {
        if !error.has_location() {
            return Ok(error.clone());
        }
        let message = crate::compat::cpp_try!(describe(error.location(), error.logic_error.what()));
        Ok(crate::compat::cpp_try!(InternalError::from_string(
            message.as_bytes(),
            InternalError::kNoLocation
        )))
    }
}
