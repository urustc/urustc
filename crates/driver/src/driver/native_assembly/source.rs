//! Translation of dev/src/driver/native_assembly.cpp.
use super::{
    asm_model_h::Dialect,
    assembly_module_expand_h::ModuleExpander,
    assembly_module_text_h::{ModuleError, ModuleErrorKind, module_lines},
    native_asm_environment_h::EnvironmentError,
    native_asm_module_h::ModuleAssembler,
    object_file_h::ObjectFile,
    pp_token_h::{PPTokenKind, kHashPunctuator, kLeadingSpace, kStartOfLine},
    preprocessor_cpp::{AssemblyPreprocessor, with_assembly_input},
    preprocessor_h::PreprocessorOptions,
    source_language_h::SourceLanguage,
    target_h::Target,
    target_model_h::{describe, is_aarch64},
};
use crate::compat::{
    byte_string::{ByteString, StringError},
    output_stream::OutputStream,
    standard_streams::{StandardError, StandardInput},
};
use crate::{failure::Failure, parser_entry::copy_preprocessor_options};

pub(crate) fn assembly_source(
    preprocessor: &mut AssemblyPreprocessor<'_, '_, '_>,
    target: Target,
) -> Result<ByteString, Failure> {
    let mut source = ByteString::new();
    let mut comment = false;
    let hash_comment = !is_aarch64(target);
    loop {
        let token = preprocessor.next_token()?;
        if token.kind() == PPTokenKind::EndOfFile {
            return Ok(source);
        }
        if token.flags() & kStartOfLine != 0 {
            if !source.as_bytes().is_empty() {
                source.push_back(b'\n')?;
            }
            comment = false;
        }
        if hash_comment && token.punctuator() == kHashPunctuator {
            comment = true;
        }
        if comment
            || matches!(
                token.kind(),
                PPTokenKind::WhitespaceSequence | PPTokenKind::NewLine
            )
        {
            continue;
        }
        if token.flags() & kLeadingSpace != 0
            && !source.as_bytes().is_empty()
            && source.as_bytes().last() != Some(&b'\n')
        {
            source.push_back(b' ')?;
        }
        if !token.is_empty() {
            source.append(token.spelling())?;
        }
    }
}

pub fn assembly_preprocessor_options(
    base: &PreprocessorOptions,
) -> Result<PreprocessorOptions, StringError> {
    let mut options = copy_preprocessor_options(base)?;
    options.assembler = true;
    options.language = SourceLanguage::C;
    options.cxx_edition = 0;
    options.builtin_declarations.erase_suffix(0);
    Ok(options)
}

pub fn compile_native_assembly(
    path: &ByteString,
    base: &PreprocessorOptions,
    target: Target,
    (object, headers): (&mut ObjectFile, Option<&mut Vec<ByteString>>),
    include_system_headers: bool,
    code16gcc: bool,
    (cin, cout, cerr): (
        &mut StandardInput,
        &mut dyn OutputStream,
        &mut StandardError<'_>,
    ),
) -> Result<bool, Failure> {
    enum AssemblyFailure {
        Driver(Failure),
        Assembly(super::assembly_parser_h::AssemblyError),
    }
    impl From<Failure> for AssemblyFailure {
        fn from(error: Failure) -> Self {
            Self::Driver(error)
        }
    }
    impl From<ModuleError> for AssemblyFailure {
        fn from(error: ModuleError) -> Self {
            match error.into_kind() {
                ModuleErrorKind::Assembly(error) => Self::Assembly(error),
                ModuleErrorKind::Native(error) => Self::Driver(error.into()),
                ModuleErrorKind::Allocation(error) => Self::Driver(error.into()),
                ModuleErrorKind::String(error) => Self::Driver(error.into()),
            }
        }
    }
    impl From<EnvironmentError> for AssemblyFailure {
        fn from(error: EnvironmentError) -> Self {
            match error {
                EnvironmentError::Native(error) => Self::Driver(error.into()),
                EnvironmentError::Module(error) => error.into(),
            }
        }
    }

    let stdin = path.as_bytes() == b"-";
    let name = ByteString::from_bytes(if stdin { b"<stdin>" } else { path.as_bytes() })?;
    let result = (|| -> Result<bool, AssemblyFailure> {
        let options = assembly_preprocessor_options(base).map_err(Failure::from)?;
        with_assembly_input(
            &options,
            &name,
            stdin.then_some(cin),
            |error| AssemblyFailure::Driver(Failure::from(error)),
            |preprocessor| {
                let result = (|| -> Result<bool, AssemblyFailure> {
                    let dialect = if is_aarch64(target) {
                        Dialect::AArch64
                    } else {
                        Dialect::Att
                    };
                    let mut expander = ModuleExpander::with_dialect(dialect)?;
                    let input =
                        module_lines(&assembly_source(preprocessor, target)?, &[], &[], dialect)?;
                    object.path.assign(path.as_bytes()).map_err(Failure::from)?;
                    object.architecture = describe(target).architecture;
                    let mut assembler = ModuleAssembler::new(object, target, code16gcc)?;
                    assembler.begin(dialect)?;
                    if dialect == Dialect::AArch64 {
                        assembler.expand(&mut expander, &input)?;
                    } else {
                        let lines = expander.expand(&input, None)?;
                        for line in &lines {
                            assembler.declare(line)?;
                        }
                        for line in &lines {
                            assembler.append(line)?;
                        }
                    }
                    assembler.finish(None)?;
                    if let Some(headers) = headers {
                        *headers = preprocessor
                            .dependency_headers(include_system_headers)
                            .map_err(Failure::from)?;
                    }
                    Ok(true)
                })();
                match result {
                    Err(AssemblyFailure::Driver(Failure::Preprocess(failure))) => {
                        cerr.insert_bytes(cout, b"ERROR: ");
                        let message = preprocessor
                            .describe_preprocess(&failure)
                            .map_err(Failure::from)?;
                        cerr.insert_bytes(cout, message.as_bytes());
                        cerr.insert_char(cout, b'\n');
                        Ok(false)
                    }
                    result => result,
                }
            },
        )
    })();
    match result {
        Ok(success) => Ok(success),
        Err(AssemblyFailure::Assembly(error)) => {
            cerr.insert_bytes(cout, b"ERROR: ");
            cerr.insert_bytes(cout, path.as_bytes());
            cerr.insert_char(cout, b':');
            cerr.insert_size(cout, error.line as usize);
            cerr.insert_bytes(cout, b": ");
            cerr.insert_bytes(cout, error.message.as_bytes());
            cerr.insert_char(cout, b'\n');
            Ok(false)
        }
        Err(AssemblyFailure::Driver(failure)) => match failure {
            Failure::Backend(_) | Failure::Source(_) | Failure::Preprocess(_) => {
                cerr.insert_bytes(cout, b"ERROR: ");
                cerr.insert_bytes(cout, path.as_bytes());
                cerr.insert_bytes(cout, b": ");
                cerr.insert_bytes(cout, failure.what().to_bytes());
                cerr.insert_char(cout, b'\n');
                Ok(false)
            }
            failure => Err(failure),
        },
    }
}
