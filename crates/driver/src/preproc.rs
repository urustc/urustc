// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Translation of dev/preproc.cpp.
use super::internal_error_h::InternalError;
use super::language_mode_h::{LanguageModeFailure, ReadLanguageMode};
use super::macro_expander_h::{ExpansionFailure, ExpansionFailureKind};
use super::post_token_h::PostTokenKind;
use super::post_token_writer_h::PostTokenWriter;
use super::post_tokenizer_h::{PostTokenFailure, PostTokenFailureKind};
use super::preprocess_error_h::PreprocessError;
use super::preprocessor_h::{PreprocessorCounters, PreprocessorOptions};
use super::source_buffer_h::{SourceError, SourceFailure, SourceFailureKind};
use super::source_files_h::{SourceFilesFailure, SourceFilesFailureKind};
use super::telemetry_h;
use super::tool_errors_h::InvocationError;
use crate::compat::BadAlloc;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::file_output::FileOutput;
use crate::compat::host_time::local_stamp;
use crate::compat::output_stream::{ClassicOutputStream, OutputStream};
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::tool_boundary::Arguments;
use crate::compat::vector;
use crate::token_input::with_standalone_preprocessor;
use std::ffi::CStr;

pub use super::tool_io::{HasBatchStdinArg, RunNotImplementedBatchMode};

pub fn SetBuildTime(options: &mut PreprocessorOptions) -> Result<(), StringError> {
    let stamp = local_stamp()?;
    let mut date = ByteString::from_bytes(&stamp.as_bytes()[4..11])?;
    let year = ByteString::from_bytes(&stamp.as_bytes()[20..24])?;
    date.append(year.as_bytes())?;
    options.date = date;
    options.time = ByteString::from_bytes(&stamp.as_bytes()[11..19])?;
    Ok(())
}

pub fn ReportCounters(
    path: &ByteString,
    counters: &PreprocessorCounters,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) {
    #[cfg(feature = "telemetry-off")]
    let _ = (path, counters, cout, cerr);
    #[cfg(not(feature = "telemetry-off"))]
    {
        cerr.insert_bytes(cout, b"preproc stats ");
        cerr.insert_bytes(cout, path.as_bytes());
        cerr.insert_bytes(cout, b": source_tokens=");
        cerr.insert_size(cout, counters.source_tokens as usize);
        cerr.insert_bytes(cout, b" directives=");
        cerr.insert_size(cout, counters.directives as usize);
        cerr.insert_bytes(cout, b" skipped_directives=");
        cerr.insert_size(cout, counters.skipped_directives as usize);
        cerr.insert_bytes(cout, b" includes=");
        cerr.insert_size(cout, counters.includes as usize);
        cerr.insert_bytes(cout, b" guarded_skips=");
        cerr.insert_size(cout, counters.guarded_skips as usize);
        cerr.insert_bytes(cout, b" files=");
        cerr.insert_size(cout, counters.files as usize);
        cerr.insert_bytes(cout, b" source_bytes=");
        cerr.insert_size(cout, counters.source_bytes as usize);
        cerr.insert_bytes(cout, b" identifiers=");
        cerr.insert_size(cout, counters.identifiers as usize);
        cerr.insert_bytes(cout, b" arena_bytes=");
        cerr.insert_size(cout, counters.arena_bytes as usize);
        cerr.insert_bytes(cout, b" invocations=");
        cerr.insert_size(cout, counters.expansion.invocations as usize);
        cerr.insert_bytes(cout, b" produced_tokens=");
        cerr.insert_size(cout, counters.expansion.produced_tokens as usize);
        cerr.insert_bytes(cout, b" stored_replacement_tokens=");
        cerr.insert_size(
            cout,
            counters
                .expansion
                .produced_tokens
                .wrapping_sub(counters.expansion.shared_replacement_tokens) as usize,
        );
        cerr.insert_bytes(cout, b" argument_tokens=");
        cerr.insert_size(cout, counters.expansion.argument_tokens as usize);
        cerr.insert_bytes(cout, b" argument_expansions=");
        cerr.insert_size(cout, counters.expansion.argument_expansions as usize);
        cerr.insert_bytes(cout, b" nested_collections=");
        cerr.insert_size(cout, counters.expansion.nested_collections as usize);
        cerr.insert_bytes(cout, b" pastes=");
        cerr.insert_size(cout, counters.expansion.pastes as usize);
        cerr.insert_bytes(cout, b" stringizes=");
        cerr.insert_size(cout, counters.expansion.stringizes as usize);
        cerr.insert_bytes(cout, b" raw_operands_hidden=");
        cerr.insert_size(cout, counters.expansion.raw_operands_hidden as usize);
        cerr.insert_bytes(cout, b" peak_contexts=");
        cerr.insert_size(cout, counters.expansion.peak_contexts as usize);
        cerr.insert_bytes(cout, b" peak_context_tokens=");
        cerr.insert_size(cout, counters.expansion.peak_context_tokens as usize);
        cerr.insert_bytes(cout, b" peak_invocations=");
        cerr.insert_size(cout, counters.expansion.peak_invocations as usize);
        cerr.endl(cout);
    }
}

pub fn PreprocessSource(
    options: &PreprocessorOptions,
    path: &ByteString,
    output: &mut PostTokenWriter<'_>,
    stats: bool,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<bool, ToolFailure> {
    let mut sof = ByteString::new();
    sof.reserve(4 + path.len())?;
    sof.append(b"sof ")?;
    sof.append(path.as_bytes())?;
    output.write_line(&sof)?;
    // A Result scope preserves the outer try/catch. The original temporary
    // "sof " + path is destroyed at the end of its full expression.
    drop(sof);
    let result = with_standalone_preprocessor(options, path, |preprocessor| {
        let result = (|| -> Result<bool, ToolFailure> {
            let mut tokens = preprocessor.tokens();
            loop {
                // Stationary producer and source spellings survive this
                // demand and its writer call; no prior view is retained.
                let token = tokens.next_token()?;
                if token.record().kind == PostTokenKind::Invalid {
                    cerr.insert_bytes(cout, b"ERROR: ");
                    cerr.insert_bytes(cout, path.as_bytes());
                    cerr.insert_bytes(cout, b": invalid phase-7 token");
                    cerr.endl(cout);
                    if stats {
                        drop(tokens);
                        let counters = preprocessor.counters();
                        ReportCounters(path, &counters, cout, cerr);
                    }
                    return Ok(false);
                }
                output.write_produced(token)?;
                if token.record().kind == PostTokenKind::EndOfFile {
                    break;
                }
            }
            Ok(true)
        })();
        match result {
            Err(error) if error.preprocess().is_some() => {
                cerr.insert_bytes(cout, b"ERROR: ");
                let message = preprocessor.describe_preprocess(error.preprocess().unwrap())?;
                cerr.insert_bytes(cout, message.as_bytes());
                cerr.endl(cout);
                if stats {
                    let counters = preprocessor.counters();
                    ReportCounters(path, &counters, cout, cerr);
                }
                return Ok(false);
            }
            Err(error) if error.lexical().is_some() => {
                cerr.insert_bytes(cout, b"ERROR: ");
                let message = preprocessor.describe_source(error.lexical().unwrap())?;
                cerr.insert_bytes(cout, message.as_bytes());
                cerr.endl(cout);
                if stats {
                    let counters = preprocessor.counters();
                    ReportCounters(path, &counters, cout, cerr);
                }
                return Ok(false);
            }
            Err(error) => return Err(error),
            Ok(false) => return Ok(false),
            Ok(true) => {}
        }
        if stats {
            let counters = preprocessor.counters();
            ReportCounters(path, &counters, cout, cerr);
        }
        Ok(true)
    });
    match result {
        Err(error) if error.preprocess().is_some() => {
            cerr.insert_bytes(cout, b"ERROR: ");
            cerr.insert_bytes(cout, path.as_bytes());
            cerr.insert_bytes(cout, b": ");
            cerr.insert_bytes(cout, error.what().to_bytes());
            cerr.endl(cout);
            Ok(false)
        }
        other => other,
    }
}

pub fn main(
    argv: &Arguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> i32 {
    super::tool_io::finish(
        main_body(argv, cin, cout, cerr),
        cout,
        cerr,
        |error| matches!(error, ToolFailure::Internal(_)),
        ToolFailure::what,
    )
}
fn main_body(
    argv: &Arguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, ToolFailure> {
    if HasBatchStdinArg(argv)? {
        return Ok(RunNotImplementedBatchMode(cin, cout));
    }
    let mut options = PreprocessorOptions::new();
    SetBuildTime(&mut options)?;
    options.author.assign(b"Course Solution")?;
    let mut args = Vec::new();
    for i in 1..argv.len() {
        vector::emplace_string_bytes(&mut args, argv.get(i).to_bytes())?;
    }
    let stats = !args.is_empty() && args[0].as_bytes() == b"--stats";
    if stats && !telemetry_h::kEnabled {
        return Err(ToolFailure::Invocation(InvocationError::from_cstr(
            telemetry_h::kUnavailable,
        )?));
    }
    if stats {
        args.remove(0);
    }
    if !args.is_empty() && args[0].as_bytes().starts_with(b"-std=") {
        let mode = ReadLanguageMode(&ByteString::from_bytes(&args[0].as_bytes()[5..])?)?;
        options.cxx_edition = mode.edition;
        options.strict = mode.strict;
        options.literals = mode.literals;
        args.remove(0);
    }
    if args.len() < 3 || args[0].as_bytes() != b"-o" {
        return Err(ToolFailure::Invocation(InvocationError::from_cstr(
            c"invalid usage",
        )?));
    }
    let outfile = ByteString::from_bytes(args[1].as_bytes())?;
    let nsrcfiles = args.len() - 2;
    let mut out_buffer = FileOutput::open(&outfile)?;
    let state = if out_buffer.is_open() { 0 } else { 4 };
    let mut out = ClassicOutputStream::with_state(&mut out_buffer, state);
    let mut output = PostTokenWriter::borrow(&mut out);
    let mut digits = [0u8; 20];
    let mut first = digits.len();
    let mut value = nsrcfiles;
    loop {
        first -= 1;
        digits[first] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    let number = ByteString::from_bytes(&digits[first..])?;
    let mut header = ByteString::from_bytes(b"preproc ")?;
    header.append(number.as_bytes())?;
    output.write_line(&header)?;
    drop(header);
    drop(number);
    for i in 0..nsrcfiles {
        if !PreprocessSource(&options, &args[i + 2], &mut output, stats, cout, cerr)? {
            return Ok(1);
        }
    }
    output.flush();
    Ok(0)
}

pub enum ToolFailure {
    Internal(InternalError),
    Expansion(Expansion),
    Invocation(InvocationError),
}
// The thrown objects behind an ExpansionFailure marker and the markers nested
// in it, taken from their slots when the exception reaches this boundary. The
// tool inspects a held exception by reference while it reports it.
pub enum Expansion {
    Allocation(BadAlloc),
    String(StringError),
    Source(SourceFailureKind),
    Files(Files),
    Intern(super::identifier_table_h::InternErrorKind),
    Preprocess(PreprocessError),
}
pub enum Files {
    Allocation(BadAlloc),
    String(StringError),
    Source(SourceFailureKind),
    File(crate::compat::file_input::FileReadFailure),
    Preprocess(PreprocessError),
}
impl From<LanguageModeFailure> for ToolFailure {
    fn from(e: LanguageModeFailure) -> Self {
        match e {
            LanguageModeFailure::String(e) => e.into(),
            LanguageModeFailure::Allocation(e) => e.into(),
            LanguageModeFailure::Invocation(e) => Self::Invocation(e),
        }
    }
}
impl From<ExpansionFailure> for ToolFailure {
    fn from(e: ExpansionFailure) -> Self {
        Self::Expansion(match e.into_kind() {
            ExpansionFailureKind::Allocation(e) => Expansion::Allocation(e),
            ExpansionFailureKind::String(e) => Expansion::String(e),
            ExpansionFailureKind::Source(e) => Expansion::Source(e.into_kind()),
            ExpansionFailureKind::Files(e) => Expansion::Files(match e.into_kind() {
                SourceFilesFailureKind::Allocation(e) => Files::Allocation(e),
                SourceFilesFailureKind::String(e) => Files::String(e),
                SourceFilesFailureKind::Source(e) => Files::Source(e.into_kind()),
                SourceFilesFailureKind::File(e) => Files::File(e),
                SourceFilesFailureKind::Preprocess(e) => Files::Preprocess(e),
            }),
            ExpansionFailureKind::Intern(e) => Expansion::Intern(e.into_kind()),
            ExpansionFailureKind::Preprocess(e) => Expansion::Preprocess(e),
        })
    }
}
impl From<StringError> for ToolFailure {
    fn from(e: StringError) -> Self {
        ExpansionFailure::String(e).into()
    }
}
impl From<BadAlloc> for ToolFailure {
    fn from(e: BadAlloc) -> Self {
        ExpansionFailure::Allocation(e).into()
    }
}
impl From<PostTokenFailure<ExpansionFailure>> for ToolFailure {
    fn from(e: PostTokenFailure<ExpansionFailure>) -> Self {
        match e.into_kind() {
            PostTokenFailureKind::Input(e) | PostTokenFailureKind::Diagnostic(e) => e.into(),
            PostTokenFailureKind::String(e) => e.into(),
            PostTokenFailureKind::Intern(e) => ExpansionFailure::Intern(e).into(),
        }
    }
}
impl ToolFailure {
    fn preprocess(&self) -> Option<&PreprocessError> {
        match self {
            Self::Expansion(Expansion::Preprocess(e)) => Some(e),
            Self::Expansion(Expansion::Files(Files::Preprocess(e))) => Some(e),
            _ => None,
        }
    }
    fn lexical(&self) -> Option<&SourceError> {
        match self {
            Self::Expansion(Expansion::Source(SourceFailureKind::Lexical(e))) => Some(e),
            Self::Expansion(Expansion::Files(Files::Source(SourceFailureKind::Lexical(e)))) => {
                Some(e)
            }
            _ => None,
        }
    }
    fn what(&self) -> &CStr {
        use super::identifier_table_h::InternErrorKind;
        use crate::compat::file_input::FileReadFailure;
        fn string(e: &StringError) -> &CStr {
            match e {
                StringError::Allocation(_) => c"std::bad_alloc",
                StringError::Length(e) => e.what(),
            }
        }
        fn source(e: &SourceFailureKind) -> &CStr {
            match e {
                SourceFailureKind::Allocation(_) => c"std::bad_alloc",
                SourceFailureKind::String(e) => string(e),
                SourceFailureKind::Limit(e) => e.0.what(),
                SourceFailureKind::InputOutput(e) => e.0.what(),
                SourceFailureKind::Lexical(e) => e.runtime_error.what(),
            }
        }
        match self {
            Self::Internal(e) => e.logic_error.what(),
            Self::Invocation(e) => e.0.what(),
            Self::Expansion(e) => match e {
                Expansion::Allocation(_) => c"std::bad_alloc",
                Expansion::String(e) => string(e),
                Expansion::Source(e) => source(e),
                Expansion::Preprocess(e) => e.runtime_error.what(),
                Expansion::Intern(InternErrorKind::Allocation(_)) => c"std::bad_alloc",
                Expansion::Intern(InternErrorKind::Limit(e)) => e.0.what(),
                Expansion::Files(e) => match e {
                    Files::Allocation(_) => c"std::bad_alloc",
                    Files::String(e) => string(e),
                    Files::Source(e) => source(e),
                    Files::Preprocess(e) => e.runtime_error.what(),
                    Files::File(e) => match e {
                        FileReadFailure::Allocation(_) => c"std::bad_alloc",
                        FileReadFailure::String(e) => string(e),
                        FileReadFailure::Io(e) => e.what(),
                    },
                },
            },
        }
    }
}
