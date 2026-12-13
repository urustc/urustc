use crate::compat::{BadAlloc, RuntimeError, byte_string::StringError};
use crate::*;
use std::ffi::CStr;

pub enum Failure {
    Allocation(BadAlloc),
    Read(lowir_text_parser_cpp::Error),
    Other(RuntimeError),
    Invocation(tool_errors_h::InvocationError),
    Preprocess(preprocess_error_h::PreprocessError),
    Source(source_buffer_h::SourceError),
    Io(tool_errors_h::InputOutputError),
    File(crate::compat::file_input::IoFailure),
    Internal(internal_error_h::InternalError),
    Semantic(semantic_graph_h::SemanticError),
    Lowering(program_lowering_h::LoweringError),
    Backend(backend_error_h::BackendError),
    Encoding(abi_encoding_error_h::EncodingError),
    Limit(tool_errors_h::LimitError),
}
impl Failure {
    pub fn what(&self) -> &CStr {
        match self {
            Self::Read(lowir_text_parser_cpp::Error::Failure(e)) => {
                CStr::from_bytes_until_nul(e.message.as_bytes_with_nul()).unwrap()
            }
            Self::Read(_) => unreachable!(),
            Self::Allocation(_) => c"std::bad_alloc",
            Self::Other(e) => e.what(),
            Self::Invocation(e) => e.0.what(),
            Self::Preprocess(e) => e.runtime_error.what(),
            Self::Source(e) => e.runtime_error.what(),
            Self::Io(e) => e.0.what(),
            Self::File(e) => e.what(),
            Self::Internal(e) => e.logic_error.what(),
            Self::Semantic(e) => e.base.what(),
            Self::Lowering(e) => e.what(),
            Self::Backend(e) => e.0.what(),
            Self::Encoding(e) => e.0.what(),
            Self::Limit(e) => e.0.what(),
        }
    }
    pub fn invocation(message: &[u8]) -> Result<Self, BadAlloc> {
        Ok(Self::Invocation(tool_errors_h::InvocationError(
            RuntimeError::new(message)?,
        )))
    }
}
macro_rules! direct {
    ($ty:ty,$variant:ident) => {
        impl From<$ty> for Failure {
            fn from(e: $ty) -> Self {
                Self::$variant(e)
            }
        }
    };
}
direct!(BadAlloc, Allocation);
direct!(RuntimeError, Other);
direct!(internal_error_h::InternalError, Internal);
direct!(program_lowering_h::LoweringError, Lowering);
impl From<StringError> for Failure {
    fn from(e: StringError) -> Self {
        match e {
            StringError::Allocation(e) => Self::Allocation(e),
            StringError::Length(e) => Self::Other(e),
        }
    }
}
impl From<identifier_table_h::InternError> for Failure {
    fn from(e: identifier_table_h::InternError) -> Self {
        match e.into_kind() {
            identifier_table_h::InternErrorKind::Allocation(e) => e.into(),
            identifier_table_h::InternErrorKind::Limit(e) => Self::Limit(e),
        }
    }
}
impl From<source_buffer_h::SourceFailure> for Failure {
    fn from(e: source_buffer_h::SourceFailure) -> Self {
        use source_buffer_h::SourceFailureKind as E;
        match e.into_kind() {
            E::Allocation(e) => e.into(),
            E::String(e) => e.into(),
            E::Limit(e) => Self::Limit(e),
            E::InputOutput(e) => Self::Io(e),
            E::Lexical(e) => Self::Source(e),
        }
    }
}
impl From<crate::compat::file_input::FileReadFailure> for Failure {
    fn from(e: crate::compat::file_input::FileReadFailure) -> Self {
        use crate::compat::file_input::FileReadFailure as E;
        match e {
            E::Allocation(e) => e.into(),
            E::String(e) => e.into(),
            E::Io(e) => Self::File(e),
        }
    }
}
impl From<source_files_h::SourceFilesFailure> for Failure {
    fn from(e: source_files_h::SourceFilesFailure) -> Self {
        use source_files_h::SourceFilesFailureKind as E;
        match e.into_kind() {
            E::Allocation(e) => e.into(),
            E::String(e) => e.into(),
            E::Source(e) => e.into(),
            E::File(e) => e.into(),
            E::Preprocess(e) => Self::Preprocess(e),
        }
    }
}
impl From<macro_expander_h::ExpansionFailure> for Failure {
    fn from(e: macro_expander_h::ExpansionFailure) -> Self {
        use macro_expander_h::ExpansionFailureKind as E;
        match e.into_kind() {
            E::Allocation(e) => e.into(),
            E::String(e) => e.into(),
            E::Source(e) => e.into(),
            E::Files(e) => e.into(),
            E::Intern(e) => e.into(),
            E::Preprocess(e) => Self::Preprocess(e),
        }
    }
}
impl From<post_tokenizer_h::PostTokenFailure<macro_expander_h::ExpansionFailure>> for Failure {
    fn from(e: post_tokenizer_h::PostTokenFailure<macro_expander_h::ExpansionFailure>) -> Self {
        use post_tokenizer_h::PostTokenFailureKind as E;
        match e.into_kind() {
            E::Input(e) | E::Diagnostic(e) => e.into(),
            E::String(e) => e.into(),
            E::Intern(e) => e.into(),
        }
    }
}
impl From<syntax_unit_h::SyntaxUnitFailure> for Failure {
    fn from(e: syntax_unit_h::SyntaxUnitFailure) -> Self {
        use syntax_unit_h::SyntaxUnitFailure as E;
        match e {
            E::Allocation(e) => e.into(),
            E::Internal(e) => e.into(),
            E::Preprocess(e) => e.into(),
            E::Parser(e) => {
                use parser_state_h::ParserFailureKind as P;
                match e.into_kind() {
                    P::Allocation(e) => e.into(),
                    P::String(e) => e.into(),
                    P::Intern(e) => e.into(),
                    P::Tokens(e) => {
                        use parse_token_stream_h::ParseTokenFailureKind as T;
                        match e.into_kind() {
                            T::Allocation(e) => e.into(),
                            T::Input(e) => e.into(),
                            T::Parse(e) => Self::Other(e.runtime_error),
                        }
                    }
                }
            }
        }
    }
}
impl From<analyzer_h::AnalyzerFailure> for Failure {
    fn from(e: analyzer_h::AnalyzerFailure) -> Self {
        use analyzer_h::AnalyzerFailureKind as E;
        match e.into_kind() {
            E::Allocation(e) => e.into(),
            E::Length(e) => Self::Other(e),
            E::Limit(e) => Self::Limit(e),
            E::Internal(e) => e.into(),
            E::Semantic(e) => Self::Semantic(e),
            E::Position(e) => e.into(),
        }
    }
}
impl From<allocation_cpp::Error> for Failure {
    fn from(e: allocation_cpp::Error) -> Self {
        use allocation_cpp::ErrorKind as E;
        match e.into_kind() {
            E::Allocation(e) => e.into(),
            E::String(e) => e.into(),
            E::Backend(e) => Self::Backend(e),
            E::Internal(e) => e.into(),
        }
    }
}
impl From<abi_graph_h::GraphError> for Failure {
    fn from(e: abi_graph_h::GraphError) -> Self {
        match e.into_kind() {
            abi_graph_h::GraphErrorKind::Allocation(e) => e.into(),
            abi_graph_h::GraphErrorKind::Internal(e) => e.into(),
        }
    }
}
impl From<abi_encoder_h::EncoderError> for Failure {
    fn from(e: abi_encoder_h::EncoderError) -> Self {
        use abi_encoder_h::EncoderErrorKind as E;
        match e.into_kind() {
            E::Allocation(e) => e.into(),
            E::String(e) => e.into(),
            E::Encoding(e) => Self::Encoding(e),
        }
    }
}
impl From<debug_info_h::DebugFailure> for Failure {
    fn from(e: debug_info_h::DebugFailure) -> Self {
        use debug_info_h::DebugFailureKind as E;
        match e.into_kind() {
            E::Allocation(e) => e.into(),
            E::Length(e) | E::OutOfRange(e) => Self::Other(e),
        }
    }
}
impl From<symbol_lowering_cpp::SymbolFailure> for Failure {
    fn from(e: symbol_lowering_cpp::SymbolFailure) -> Self {
        use symbol_lowering_cpp::SymbolFailureKind as E;
        match e.into_kind() {
            E::Allocation(e) => e.into(),
            E::String(e) => e.into(),
            E::Graph(e) => e.into(),
            E::Encoder(e) => e.into(),
            E::Lowering(e) => e.into(),
            E::Analysis(e) => e.into(),
            E::Internal(e) => e.into(),
            E::Debug(e) => e.into(),
            E::Stream(e) => e.into(),
            E::Exception(e) => Self::Other(e.0),
        }
    }
}
impl From<source_inlining_cpp::SourceInliningFailure> for Failure {
    fn from(e: source_inlining_cpp::SourceInliningFailure) -> Self {
        use source_inlining_cpp::SourceInliningFailure as E;
        match e {
            E::Allocation(e) => e.into(),
            E::Length(e) => Self::Other(e),
            E::Lowering(e) => e.into(),
        }
    }
}
impl From<program_lowering_cpp::ReleaseFailure> for Failure {
    fn from(e: program_lowering_cpp::ReleaseFailure) -> Self {
        use program_lowering_cpp::ReleaseFailureKind as E;
        match e.into_kind() {
            E::Symbol(e) => e.into(),
            E::Stream(e) => e.into(),
            E::Source(e) => e.into(),
        }
    }
}
impl From<function_lowering_cpp::EmissionFailure> for Failure {
    fn from(e: function_lowering_cpp::EmissionFailure) -> Self {
        use function_lowering_cpp::EmissionFailureKind as E;
        match e.into_kind() {
            E::Symbol(e) => e.into(),
            E::Stream(e) => e.into(),
            E::Debug(e) => e.into(),
            E::Release(e) => e.into(),
            E::Internal(e) => e.into(),
        }
    }
}
impl From<program_lowering_cpp::ProgramFailure> for Failure {
    fn from(e: program_lowering_cpp::ProgramFailure) -> Self {
        use program_lowering_cpp::ProgramFailureKind as E;
        match e.into_kind() {
            E::Symbol(e) => e.into(),
            E::Stream(e) => e.into(),
            E::Debug(e) => e.into(),
            E::Release(e) => e.into(),
            E::Emission(e) => e.into(),
            E::Asm(e) => {
                use asm_data_lowering_cpp::AsmDataLoweringFailure as A;
                match e {
                    A::Allocation(e) => e.into(),
                    A::Length(e) => Self::Other(e),
                    A::Internal(e) => e.into(),
                }
            }
        }
    }
}
impl From<lowir_text_parser_cpp::Error> for Failure {
    fn from(e: lowir_text_parser_cpp::Error) -> Self {
        use lowir_text_parser_cpp::Error as E;
        match e {
            E::Allocation(e) => e.into(),
            E::Length(e) => Self::Other(e),
            e @ E::Failure(_) => Self::Read(e),
        }
    }
}
