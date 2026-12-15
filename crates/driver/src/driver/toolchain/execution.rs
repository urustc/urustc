// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
use super::{
    aarch64_link_h::read_input as read_aarch64_input,
    analyzer_h::{AnalysisMode, Analyzer},
    backend_options_h::{Options, WasmLinkOptions},
    elf_object_h::{read_elf_object, write_elf_assembly, write_elf_object},
    emitter_h::{IndirectBranch, X86CodeOptions},
    host_environment_h::*,
    host_link_h::{
        HostLinkObjects, HostLinkOptions, host_link_available, parse_host_link_option,
        run_host_linker,
    },
    ir_symbol_model_h::{SV_DEFAULT, SymbolVisibility, source_visibility},
    language_mode_h::{LanguageModeFailure, ReadLanguageMode},
    linker_h::{LinkStats, link_executable},
    lowir_program_h::Program,
    lowir_text_reader_cpp::read_program_files,
    lowir_text_writer_cpp::write_program_file_definitions,
    lowir_text_writer_h::{DefinitionStream, write_program_file},
    macho_object_h::{read_macho_object, write_macho_object},
    make_dependencies_h::{MakeDependencies, Mode, quote_make_name, write_make_rule},
    mir_h::EhModel,
    native_assembly_h::{assembly_preprocessor_options, assembly_source, compile_native_assembly},
    number_literal_h::{NumberDialect, number_syntax},
    object_compiler_h::{ObjectBuilder, ObjectStats, compile_object, recover_jump_thunks},
    object_file_h::ObjectFile,
    optimizer_h::{OptimizerOptions, optimize_program, parse_inline_limit},
    post_token_h::PostTokenKind,
    post_token_writer_h::PostTokenWriter,
    post_tokenizer_h::PostTokenizer,
    pp_token_h::{PPTokenKind, kStartOfLine},
    preprocessor_h::{
        ExtensionWarnings, Preprocessor, PreprocessorOptions, SourceLexOptions, SourceOption,
    },
    program_lowering_h::{LoweringDefinitionSink, ProgramLowering},
    semantic_unit_h::SemanticGraph,
    source_language_h::{CEdition, SourceLanguage},
    syntax_unit_h::SyntaxUnit,
    target_h::{Target, host_target, parse_target},
    target_model_h::{
        Architecture, describe, has_gnu_sincos, is_aarch64, is_darwin, is_i386, is_wasm,
    },
    telemetry_h::Counter,
    toolchain_h::{CEnvironment, FloatContract, SourceExceptions},
    wasm_assembly_h::{AssemblyError, assemble},
    wasm_backend_h::{
        compile_object as compile_wasm_object, optimize_object_program, output_objects,
    },
    wasm_environment_h::add_wasm_headers,
    wasm_link_options_h::parse_wasm_link_option,
    wasm_mir_h::Error as WasmFailure,
    wasm_mir_h::ErrorKind as WasmFailureKind,
    wasm_object_h::{LinkInputs, Object as WasmObject, read_link_inputs},
};
use crate::compat::{
    BadAlloc,
    byte_string::{ByteString, StringError},
    file_input::{path_prefix, stat_path},
    file_output::FileOutput,
    host_metrics,
    output_stream::{ClassicOutputStream, OutputStream},
    owned::Owned,
    standard_streams::{StandardError, StandardInput},
    stdio, vector,
};
use crate::{
    failure::Failure,
    options_copy::copy_optimizer,
    parser_entry::{ParseUnit, assign_options, copy_preprocessor_options},
};

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InputKind {
    Source,
    Assembly,
    LowIR,
    Object,
    Library,
}
// Declaration order with C layout, so a vector<Input> element is the C++ 48
// bytes (kind, padding, name, two flags, padding).
#[repr(C)]
pub struct Input {
    pub kind: InputKind,
    pub name: ByteString,
    pub inferred_c: bool,
    pub course_object: bool,
}
// Owning fields reversed physically to preserve reverse C++ destruction.
pub struct Invocation {
    pub c_preprocessor: Option<Owned<PreprocessorOptions>>,
    pub preprocessor: PreprocessorOptions,
    pub exports: Vec<ByteString>,
    pub library_paths: Vec<ByteString>,
    pub inputs: Vec<Input>,
    pub wasm_link: WasmLinkOptions,
    pub wasm_atomics_explicit: bool,
    pub wasm_atomics: bool,
    pub wasm_stack_size: u32,
    pub host_link: HostLinkOptions,
    pub pthread: bool,
    pub no_startfiles: bool,
    pub no_standard_libraries: bool,
    pub resource_directory: ByteString,
    pub sysroot: ByteString,
    pub output: ByteString,
    pub optimizer: OptimizerOptions,
    pub whole_source_lto: bool,
    pub function_census: bool,
    pub strict_aliasing: bool,
    pub visibility: SymbolVisibility,
    pub visibility_inlines_hidden: bool,
    pub zero_automatic_variables: bool,
    pub lowir_passes: bool,
    pub emit_lowir: bool,
    pub stats: bool,
    pub debug_optimization: bool,
    pub debug_types: bool,
    pub debug_info: bool,
    pub ignore_narrowing: bool,
    pub constexpr_step_limit: u64,
    pub syntax_only: bool,
    pub dependencies: MakeDependencies,
    pub assembler_version: bool,
    pub trace_includes: bool,
    pub dump_macros: bool,
    pub preprocess_text: bool,
    pub preprocess_only: bool,
    pub exceptions: SourceExceptions,
    pub c_environment: CEnvironment,
    pub float_contract: FloatContract,
    pub fixed_x18: bool,
    pub general_regs_only: bool,
    pub position_independent: bool,
    pub red_zone: bool,
    pub x86_code: X86CodeOptions,
    pub x86_code_explicit: bool,
    pub asynchronous_unwind_tables: bool,
    pub unwind_tables: bool,
    pub disable_sse2: bool,
    pub disable_mmx: bool,
    pub function_sections: bool,
    pub compile_only: bool,
    pub target: Target,
    pub standard: ByteString,
    pub source_language: ByteString,
}
impl Invocation {
    fn new() -> Result<Self, StringError> {
        let source_language = ByteString::new();
        let standard = ByteString::new();
        let target = host_target();
        let optimizer = OptimizerOptions::default();
        let output = ByteString::new();
        let sysroot = ByteString::new();
        let resource_directory = ByteString::new();
        let host_link = HostLinkOptions::default();
        let wasm_link = WasmLinkOptions::default();
        let inputs = Vec::new();
        let library_paths = Vec::new();
        let exports = Vec::new();
        let preprocessor = PreprocessorOptions::new();
        Ok(Self {
            c_preprocessor: None,
            preprocessor,
            exports,
            library_paths,
            inputs,
            wasm_link,
            wasm_atomics_explicit: false,
            wasm_atomics: true,
            wasm_stack_size: 0,
            host_link,
            pthread: false,
            no_startfiles: false,
            no_standard_libraries: false,
            resource_directory,
            sysroot,
            output,
            optimizer,
            whole_source_lto: false,
            function_census: false,
            strict_aliasing: true,
            visibility: SV_DEFAULT,
            visibility_inlines_hidden: false,
            zero_automatic_variables: false,
            lowir_passes: true,
            emit_lowir: false,
            stats: false,
            debug_optimization: false,
            debug_types: false,
            debug_info: false,
            ignore_narrowing: false,
            constexpr_step_limit: Analyzer::default_constexpr_step_limit,
            syntax_only: false,
            dependencies: MakeDependencies::default(),
            assembler_version: false,
            trace_includes: false,
            dump_macros: false,
            preprocess_text: false,
            preprocess_only: false,
            exceptions: SourceExceptions::Default,
            c_environment: CEnvironment::TargetDefault,
            float_contract: FloatContract::Off,
            fixed_x18: false,
            general_regs_only: false,
            position_independent: false,
            red_zone: true,
            x86_code: X86CodeOptions::default(),
            x86_code_explicit: false,
            asynchronous_unwind_tables: true,
            unwind_tables: false,
            disable_sse2: false,
            disable_mmx: false,
            function_sections: false,
            compile_only: false,
            target,
            standard,
            source_language,
        })
    }

    fn source_preprocessor(&self, input: &Input) -> &PreprocessorOptions {
        if let Some(options) = &self.c_preprocessor
            && input.inferred_c
        {
            return options.get();
        }
        &self.preprocessor
    }
}
pub fn milliseconds_since(start: i64) -> f64 {
    (host_metrics::steady_now() - start) as f64 / 1_000_000.0
}
#[cfg(not(feature = "telemetry-off"))]
pub fn peak_rss_kb() -> i64 {
    host_metrics::peak_rss()
}
pub fn starts_with(value: &ByteString, prefix: &[u8]) -> bool {
    value.as_bytes().starts_with(prefix)
}
pub fn ends_with(value: &ByteString, suffix: &[u8]) -> bool {
    value.as_bytes().ends_with(suffix)
}
pub fn object_name(name: &ByteString) -> bool {
    ends_with(name, b".o")
        || ends_with(name, b".obj")
        || ends_with(name, b".a")
        || ends_with(name, b".so")
        || ends_with(name, b".dylib")
}
pub fn optimization_level(arg: &ByteString) -> Result<i32, Failure> {
    if !starts_with(arg, b"-O") {
        return Ok(-1);
    }
    let level = crate::compat::cpp_try!(ByteString::from_bytes(&arg.as_bytes()[2..]));
    if level.is_empty() || level.as_bytes() == b"g" {
        return Ok(1);
    }
    if level.as_bytes() == b"s" || level.as_bytes() == b"z" {
        return Ok(2);
    }
    if level.as_bytes() == b"fast" {
        return Ok(3);
    }
    for &c in level.as_bytes() {
        if !c.is_ascii_digit() {
            return Err(crate::compat::cpp_try!(message(
                b"unsupported option: ",
                arg,
            )));
        }
    }
    let n = crate::number_conversion::unsigned_long(&level);
    Ok(if n > 3 { 3 } else { n as i32 })
}
fn constexpr_step_limit(option: &ByteString) -> Result<u64, Failure> {
    let bytes = option.as_bytes();
    let first = bytes.iter().position(|&c| c == b'=').map_or(0, |i| i + 1);
    let mut value = 0;
    if first == bytes.len() {
        return Err(crate::compat::cpp_try!(message(
            b"missing operation limit in ",
            option
        )));
    }
    for &byte in &bytes[first..] {
        let digit = u64::from(byte.wrapping_sub(b'0'));
        if digit > 9 || value > (u64::MAX - digit) / 10 {
            return Err(crate::compat::cpp_try!(message(
                b"invalid operation limit in ",
                option
            )));
        }
        value = value * 10 + digit;
    }
    Ok(value)
}

pub fn option_value(
    args: &[ByteString],
    i: &mut usize,
    option: &[u8],
    value: &mut ByteString,
) -> Result<bool, Failure> {
    let arg = &args[*i];
    if arg.as_bytes() == option {
        if *i + 1 >= args.len() {
            let mut m =
                crate::compat::cpp_try!(ByteString::from_bytes(b"missing argument after ",));
            crate::compat::cpp_try!(m.append(option));
            return Err(crate::compat::cpp_try!(Failure::invocation(m.as_bytes(),)));
        }
        *i += 1;
        crate::compat::cpp_try!(value.assign(args[*i].as_bytes()));
        return Ok(true);
    }
    if starts_with(arg, option) && arg.len() > option.len() {
        value.move_assign(crate::compat::cpp_try!(ByteString::from_bytes(
            &arg.as_bytes()[option.len()..],
        )));
        return Ok(true);
    }
    Ok(false)
}

fn parse_include_option(
    args: &[ByteString],
    i: &mut usize,
    options: &mut PreprocessorOptions,
) -> Result<bool, Failure> {
    let mut value = ByteString::new();
    if option_value(args, i, b"-iquote", &mut value)? {
        vector::push(&mut options.quote_include_paths, value)?;
    } else if option_value(args, i, b"-isystem", &mut value)? {
        vector::push(&mut options.system_include_paths, value)?;
    } else if option_value(args, i, b"-I", &mut value)? {
        vector::push(&mut options.include_paths, value)?;
    } else if embed_directory_option(&args[*i], Some(&mut options.embed_paths))? {
        return Ok(true);
    } else {
        return Ok(false);
    }
    Ok(true)
}
pub fn refused_flag(arg: &ByteString) -> bool {
    const FLAGS: &[&[u8]] = &[
        b"-fshort-enums",
        b"-fpack-struct",
        b"-funsigned-bitfields",
        b"-fno-signed-bitfields",
        b"-fno-elide-constructors",
        b"-mx32",
        b"-mlong-double-64",
        b"-mlong-double-128",
        b"-msoft-float",
        b"-mfpmath=387",
        b"-fstack-protector",
        b"-fstack-protector-strong",
        b"-fstack-protector-all",
        b"-fstack-protector-explicit",
        b"-fcf-protection",
        b"-fcf-protection=branch",
        b"-fcf-protection=return",
        b"-fcf-protection=full",
        b"-ftrivial-auto-var-init=zero",
        b"-ftrivial-auto-var-init=pattern",
        b"-fno-integrated-as",
    ];
    for flag in FLAGS {
        if arg.as_bytes() == *flag {
            return true;
        }
    }
    starts_with(arg, b"-fpack-struct=")
        || starts_with(arg, b"-mabi=")
        || (arg.as_bytes() != b"-fpatchable-function-entry=0"
            && starts_with(arg, b"-fpatchable-function-entry="))
        || (arg.as_bytes() != b"-mharden-sls=none" && starts_with(arg, b"-mharden-sls="))
        || (arg.as_bytes() != b"-mfunction-return=keep" && starts_with(arg, b"-mfunction-return="))
        || starts_with(arg, b"-mindirect-branch=")
        || (arg.as_bytes() != b"-mbranch-protection=none"
            && starts_with(arg, b"-mbranch-protection="))
        || (arg.as_bytes() != b"-msign-return-address=none"
            && starts_with(arg, b"-msign-return-address="))
        || (arg.as_bytes() != b"-fzero-call-used-regs=skip"
            && starts_with(arg, b"-fzero-call-used-regs="))
}
pub fn diagnostic_option(
    arg: &ByteString,
    warnings: &mut ExtensionWarnings,
    system_headers: &mut bool,
    ignore_narrowing: Option<&mut bool>,
) -> bool {
    let arg = arg.as_bytes();
    if arg == b"-pedantic-errors" {
        *warnings = ExtensionWarnings::Errors;
    } else if arg == b"-pedantic" {
        if *warnings != ExtensionWarnings::Errors {
            *warnings = ExtensionWarnings::Pedantic;
        }
    } else if arg == b"-Wsystem-headers" || arg == b"-Wno-system-headers" {
        *system_headers = arg == b"-Wsystem-headers";
    } else if let Some(ignore_narrowing) = ignore_narrowing
        && matches!(
            arg,
            b"-Wno-narrowing" | b"-Wnarrowing" | b"-Werror=narrowing"
        )
    {
        *ignore_narrowing = arg == b"-Wno-narrowing";
    } else {
        return false;
    }
    true
}

pub fn source_lex_option(arg: &ByteString, options: &mut SourceLexOptions) -> bool {
    let arg = arg.as_bytes();
    match arg {
        b"-trigraphs" | b"--trigraphs" | b"-ftrigraphs" => {
            options.trigraphs = SourceOption::Enabled
        }
        b"-fno-trigraphs" => options.trigraphs = SourceOption::Disabled,
        b"-w" => options.suppress_warnings = true,
        b"-Werror" | b"-Wno-error" => options.warnings_as_errors = arg == b"-Werror",
        b"-Wbackslash-newline-escape" | b"-Wno-backslash-newline-escape" => {
            options.warn_spaced_splices = arg == b"-Wbackslash-newline-escape";
        }
        b"-Werror=backslash-newline-escape" => {
            options.warn_spaced_splices = true;
            options.splice_errors = SourceOption::Enabled;
        }
        b"-Wno-error=backslash-newline-escape" => options.splice_errors = SourceOption::Disabled,
        _ => return false,
    }
    true
}

pub fn embed_directory_option(
    option: &ByteString,
    paths: Option<&mut Vec<ByteString>>,
) -> Result<bool, Failure> {
    let Some(path) = option.as_bytes().strip_prefix(b"--embed-dir=") else {
        return Ok(false);
    };
    if path.is_empty() {
        return Err(Failure::invocation(
            b"missing directory after --embed-dir=",
        )?);
    }
    if let Some(paths) = paths {
        vector::push(paths, ByteString::from_bytes(path)?)?;
    }
    Ok(true)
}

pub fn accepted_flag(arg: &ByteString) -> bool {
    starts_with(arg, b"-O")
        || starts_with(arg, b"-g")
        || starts_with(arg, b"-W")
        || starts_with(arg, b"-f")
        || starts_with(arg, b"-m")
        || arg.as_bytes() == b"-pedantic"
        || arg.as_bytes() == b"-pedantic-errors"
        || arg.as_bytes() == b"-w"
        || arg.as_bytes() == b"-pipe"
}

fn visibility_option(arg: &ByteString, invocation: &mut Invocation) -> Result<bool, Failure> {
    if starts_with(arg, b"-fvisibility=") {
        let spelling = ByteString::from_bytes(&arg.as_bytes()[13..])?;
        if !source_visibility(
            spelling.as_bytes(),
            spelling.len(),
            &mut invocation.visibility,
        ) {
            return Err(message(b"invalid symbol visibility: ", &spelling)?);
        }
    } else if arg.as_bytes() == b"-fvisibility-inlines-hidden"
        || arg.as_bytes() == b"-fno-visibility-inlines-hidden"
    {
        invocation.visibility_inlines_hidden = arg.as_bytes() == b"-fvisibility-inlines-hidden";
    } else {
        return Ok(false);
    }
    Ok(true)
}

fn parse_dependency_option(
    args: &[ByteString],
    i: &mut usize,
    options: &mut MakeDependencies,
) -> Result<bool, Failure> {
    let arg = &args[*i];
    let bytes = arg.as_bytes();
    if matches!(bytes, b"-M" | b"-MM" | b"-MD" | b"-MMD") {
        options.mode = if matches!(bytes, b"-M" | b"-MM") {
            Mode::Only
        } else {
            Mode::SideFile
        };
        options.include_system = matches!(bytes, b"-M" | b"-MD");
    } else if starts_with(arg, b"-Wp,-MD,") || starts_with(arg, b"-Wp,-MMD,") {
        options.mode = Mode::SideFile;
        options.include_system = starts_with(arg, b"-Wp,-MD,");
        let start = if options.include_system { 8 } else { 9 };
        options
            .file
            .move_assign(ByteString::from_bytes(&bytes[start..])?);
        if options.file.as_bytes().is_empty() {
            return Err(message(b"missing dependency output file after ", arg)?);
        }
    } else if bytes == b"-MP" {
        options.phony = true;
    } else if option_value(args, i, b"-MF", &mut options.file)? {
        if options.file.as_bytes().is_empty() {
            return Err(Failure::invocation(
                b"missing dependency output file after -MF",
            )?);
        }
    } else {
        let mut target = ByteString::new();
        let quoted = option_value(args, i, b"-MQ", &mut target)?;
        if !quoted && !option_value(args, i, b"-MT", &mut target)? {
            return Ok(false);
        }
        if target.as_bytes().is_empty() {
            return Err(Failure::invocation(b"empty dependency target")?);
        }
        vector::push(
            &mut options.targets,
            if quoted {
                quote_make_name(&target)?
            } else {
                target
            },
        )?;
    }
    Ok(true)
}

fn preprocess_option(arg: &ByteString, invocation: &mut Invocation) -> bool {
    match arg.as_bytes() {
        b"-E" => invocation.preprocess_only = true,
        b"-P" => invocation.preprocess_text = true,
        b"-C" => {
            invocation.preprocess_text = true;
            invocation.preprocessor.keep_comments = true;
        }
        b"-dM" => invocation.dump_macros = true,
        b"-H" => invocation.trace_includes = true,
        b"-Wa,--version" => invocation.assembler_version = true,
        b"-fintegrated-as" | b"-Wa,--fatal-warnings" | b"-Wa,--no-fatal-warnings" => {}
        _ => return false,
    }
    true
}
pub fn language_standard(
    standard: &ByteString,
    options: &mut PreprocessorOptions,
) -> Result<(), Failure> {
    const C_MODES: &[(&[u8], CEdition, bool)] = &[
        (b"c90", CEdition::C90, true),
        (b"c89", CEdition::C90, true),
        (b"iso9899:1990", CEdition::C90, true),
        (b"iso9899:199409", CEdition::C95, true),
        (b"gnu90", CEdition::C90, false),
        (b"gnu89", CEdition::C90, false),
        (b"c99", CEdition::C99, true),
        (b"gnu99", CEdition::C99, false),
        (b"c11", CEdition::C11, true),
        (b"gnu11", CEdition::C11, false),
        (b"c17", CEdition::C17, true),
        (b"gnu17", CEdition::C17, false),
        (b"c18", CEdition::C17, true),
        (b"gnu18", CEdition::C17, false),
        (b"iso9899:1999", CEdition::C99, true),
        (b"iso9899:2011", CEdition::C11, true),
        (b"iso9899:2017", CEdition::C17, true),
        (b"iso9899:2018", CEdition::C17, true),
        (b"c23", CEdition::C23, true),
        (b"gnu23", CEdition::C23, false),
        (b"c2x", CEdition::C23, true),
        (b"gnu2x", CEdition::C23, false),
        (b"iso9899:2024", CEdition::C23, true),
    ];
    for &(spelling, edition, strict) in C_MODES {
        if standard.as_bytes() == spelling {
            options.language = SourceLanguage::C;
            options.cxx_edition = 0;
            options.c_edition = edition;
            options.strict = strict;
            options.literals = if edition >= CEdition::C23 {
                NumberDialect::GnuC
            } else {
                NumberDialect::GnuCBeforeC23
            };
            return Ok(());
        }
    }
    options.language = SourceLanguage::Cxx;
    let mode = crate::compat::cpp_try!(ReadLanguageMode(standard).map_err(|error| match error {
        LanguageModeFailure::String(error) => Failure::from(error),
        LanguageModeFailure::Allocation(error) => Failure::Allocation(error),
        LanguageModeFailure::Invocation(error) => Failure::Invocation(error),
    }));
    options.cxx_edition = mode.edition;
    options.strict = mode.strict;
    Ok(())
}

fn hosted_number_dialect(options: &PreprocessorOptions) -> NumberDialect {
    let pedantic = options.extension_warnings == ExtensionWarnings::Errors;
    if options.cxx_edition == 11 {
        return if pedantic {
            NumberDialect::StrictHostedCxx11
        } else {
            NumberDialect::HostedCxx11
        };
    }
    if options.cxx_edition == 14 && pedantic {
        return NumberDialect::StrictHostedCxx14;
    }
    NumberDialect::Gnu
}

pub fn trivial_auto_var_init_option(option: &ByteString, zero: &mut bool) -> bool {
    if option.as_bytes() == b"-ftrivial-auto-var-init=zero" {
        *zero = true;
    } else if option.as_bytes() == b"-ftrivial-auto-var-init=uninitialized" {
        *zero = false;
    } else {
        return false;
    }
    true
}

pub fn c_environment_option(option: &ByteString, environment: &mut CEnvironment) -> bool {
    *environment = match option.as_bytes() {
        b"-ffreestanding" | b"-fno-hosted" => CEnvironment::Freestanding,
        b"-fhosted" | b"-fno-freestanding" => CEnvironment::Hosted,
        _ => return false,
    };
    true
}

pub fn ms_anonymous_structs_option(option: &ByteString, enabled: &mut bool) -> bool {
    *enabled = match option.as_bytes() {
        b"-fms-anonymous-structs" | b"-fms-extensions" => true,
        b"-fno-ms-anonymous-structs" | b"-fno-ms-extensions" => false,
        _ => return false,
    };
    true
}

pub fn configure_c_environment(
    options: &mut PreprocessorOptions,
    target: Target,
    environment: CEnvironment,
) -> Result<(), Failure> {
    if options.language != SourceLanguage::C {
        if environment == CEnvironment::Freestanding {
            return Err(Failure::invocation(
                b"a freestanding environment is supported only for C input",
            )?);
        }
        return Ok(());
    }
    let bare_wasm = super::target_model_h::is_bare_wasm(target);
    if bare_wasm && environment == CEnvironment::Hosted {
        return Err(Failure::invocation(
            b"a hosted C environment requires WASI instead of the bare Wasm target",
        )?);
    }
    options.c_freestanding = bare_wasm || environment == CEnvironment::Freestanding;
    Ok(())
}

pub fn c_source_filename(path: &ByteString) -> bool {
    ends_with(path, b".c")
}

pub fn configure_source_language(
    language: &ByteString,
    standard: &ByteString,
    exceptions: SourceExceptions,
    options: &mut PreprocessorOptions,
    inferred_c: bool,
) -> Result<(), Failure> {
    if language.as_bytes() == b"assembler-with-cpp" {
        language_standard(&ByteString::from_bytes(b"gnu17")?, options)?;
        options.assembler = true;
        options.modes.exceptions = exceptions != SourceExceptions::Disabled;
        return Ok(());
    }
    if !standard.is_empty() {
        language_standard(standard, options)?;
    } else if language.as_bytes() == b"c" || (language.as_bytes().is_empty() && inferred_c) {
        language_standard(&ByteString::from_bytes(b"gnu17")?, options)?;
    }
    if !language.is_empty() && !matches!(language.as_bytes(), b"c" | b"c++") {
        return Err(message(b"unsupported language: ", language)?);
    }
    if !language.is_empty()
        && (language.as_bytes() == b"c") != (options.language == SourceLanguage::C)
    {
        return Err(message(b"language standard does not match -x ", language)?);
    }
    options.modes.exceptions = if exceptions == SourceExceptions::Default {
        options.language == SourceLanguage::Cxx
    } else {
        exceptions == SourceExceptions::Enabled
    };
    if options.language == SourceLanguage::Cxx {
        options.literals = hosted_number_dialect(options);
        if options.strict {
            options.literals = NumberDialect(options.literals.0 & !number_syntax::QuadSuffix);
        }
    }
    Ok(())
}

pub fn fixed_x18_option(
    option: &ByteString,
    fixed: Option<&mut bool>,
) -> Result<bool, StringError> {
    if option.as_bytes() != b"-ffixed-x18" {
        if !starts_with(option, b"-fsanitize=") {
            return Ok(false);
        }
        let mut list = ByteString::from_bytes(&option.as_bytes()[11..])?;
        list.insert_prefix(b",")?;
        list.push_back(b',')?;
        let shadow = b",shadow-call-stack,";
        if !list
            .as_bytes()
            .windows(shadow.len())
            .any(|entry| entry == shadow)
        {
            return Ok(false);
        }
    }
    if let Some(fixed) = fixed {
        *fixed = true;
    }
    Ok(true)
}

pub fn float_contract_option(option: &ByteString, mode: &mut FloatContract) -> bool {
    let spelling = option.as_bytes();
    let fast = matches!(spelling, b"-ffast-math" | b"-ffp-contract=fast");
    if !fast
        && spelling != b"-fno-fast-math"
        && !starts_with(option, b"-ffp-contract=")
        && !matches!(
            spelling,
            b"-frounding-math"
                | b"-ftrapping-math"
                | b"-ffp-exception-behavior=strict"
                | b"-ffp-exception-behavior=maytrap"
                | b"-ffp-model=strict"
                | b"-ffp-model=precise"
        )
    {
        return false;
    }
    *mode = if fast {
        FloatContract::Fast
    } else if matches!(
        spelling,
        b"-ffp-contract=on" | b"-ffp-contract=fast-honor-pragmas"
    ) {
        FloatContract::Scoped
    } else {
        FloatContract::Off
    };
    true
}

fn machine_code_option(
    option: &ByteString,
    invocation: &mut Invocation,
) -> Result<bool, StringError> {
    if option.as_bytes() != b"-mgeneral-regs-only" {
        return Ok(
            float_contract_option(option, &mut invocation.float_contract)
                || fixed_x18_option(option, Some(&mut invocation.fixed_x18))?,
        );
    }
    invocation.general_regs_only = true;
    invocation.optimizer.vectorize = false;
    Ok(true)
}

pub fn sse_option(option: &ByteString, level: &mut u8) -> Result<bool, StringError> {
    let disable = starts_with(option, b"-mno-");
    if !disable && !starts_with(option, b"-m") {
        return Ok(false);
    }
    let feature = ByteString::from_bytes(&option.as_bytes()[if disable { 5 } else { 2 }..])?;
    let names: [&[u8]; 4] = [b"sse3", b"ssse3", b"sse4.1", b"sse4.2"];
    for i in 0..4u8 {
        if feature.as_bytes() == names[i as usize]
            || (feature.as_bytes() == b"sse4" && i == if disable { 2 } else { 3 })
        {
            *level = if disable {
                (*level).min(i)
            } else {
                (*level).max(i + 1)
            };
            return Ok(true);
        }
    }
    Ok(false)
}

fn configure_target_headers(
    options: &mut PreprocessorOptions,
    target: Target,
    sysroot: &ByteString,
    resource_directory: &ByteString,
    (wasm_atomics, wasm_atomics_explicit): (bool, bool),
    (wasm_stack_size, wasm_link): (u32, &WasmLinkOptions),
    includes: StandardIncludes,
) -> Result<(), Failure> {
    configure_target_environment(options, target, wasm_atomics)?;
    if is_wasm(target) {
        add_wasm_headers(options, sysroot, resource_directory, includes)?;
    } else if is_aarch64(target)
        && !wasm_link.requested()
        && wasm_stack_size == 0
        && !wasm_atomics_explicit
    {
        super::aarch64_environment_h::add_aarch64_headers(
            options,
            sysroot,
            resource_directory,
            includes,
        )?;
    } else if !sysroot.is_empty()
        || !resource_directory.is_empty()
        || wasm_stack_size != 0
        || (wasm_atomics_explicit && wasm_atomics)
        || wasm_link.requested()
    {
        return Err(Failure::invocation(
            b"target runtime directory/options currently require a Wasm target",
        )?);
    }
    Ok(())
}

fn source_input(name: &ByteString) -> Result<Input, StringError> {
    let kind = if object_name(name) {
        InputKind::Object
    } else if ends_with(name, b".S") {
        InputKind::Assembly
    } else if ends_with(name, b".lowir") {
        InputKind::LowIR
    } else {
        InputKind::Source
    };
    Ok(Input {
        kind,
        name: ByteString::from_bytes(name.as_bytes())?,
        inferred_c: false,
        course_object: kind == InputKind::Object && ends_with(name, b".obj"),
    })
}

struct SourceInputs {
    begin: usize,
    end: usize,
}

fn source_lto_inputs(invocation: &Invocation) -> Result<SourceInputs, Failure> {
    let end = invocation.inputs.len();
    if !invocation.whole_source_lto {
        return Ok(SourceInputs { begin: end, end });
    }
    let is_source = |input: &Input| input.kind == InputKind::Source;
    let first = invocation.inputs.iter().position(is_source).unwrap_or(end);
    let after = invocation.inputs[first..]
        .iter()
        .position(|input| !is_source(input))
        .map_or(end, |offset| first + offset);
    if first == after || invocation.inputs[after..].iter().any(is_source) {
        return Err(Failure::invocation(
            b"-flto=full needs consecutive source inputs",
        )?);
    }
    Ok(SourceInputs {
        begin: first,
        end: after,
    })
}

pub struct UnitWork {
    pub specializations: Counter,
    pub instantiated_classes: Counter,
    pub instantiated_functions: Counter,
    pub instantiated_variables: Counter,
    pub constant_evaluations: Counter,
    pub resolutions: Counter,
    pub candidates: Counter,
}
impl Default for UnitWork {
    fn default() -> Self {
        #[cfg(not(feature = "telemetry-off"))]
        let z = 0;
        #[cfg(feature = "telemetry-off")]
        let z = Counter::from_value(0);
        Self {
            specializations: z,
            instantiated_classes: z,
            instantiated_functions: z,
            instantiated_variables: z,
            constant_evaluations: z,
            resolutions: z,
            candidates: z,
        }
    }
}
pub fn report_unit(
    path: &ByteString,
    (front_ms, back_ms): (f64, f64),
    stats: &ObjectStats,
    work: &UnitWork,
    object: &ObjectFile,
    (cout, cerr): (&mut dyn OutputStream, &mut StandardError<'_>),
) {
    #[cfg(feature = "telemetry-off")]
    let _ = (path, front_ms, back_ms, stats, work, object, cout, cerr);
    #[cfg(not(feature = "telemetry-off"))]
    {
        let mut bytes = 0u64;
        for section in &object.sections {
            bytes = bytes.wrapping_add(section.bytes.len() as u64);
        }
        cerr.insert_bytes(cout, b"cppgm compile stats ");
        cerr.insert_bytes(cout, path.as_bytes());
        cerr.insert_bytes(cout, b": functions=");
        cerr.insert_size(cout, stats.select.functions as usize);
        cerr.insert_bytes(cout, b" lowir_instructions=");
        cerr.insert_size(cout, stats.select.lowir_instructions as usize);
        cerr.insert_bytes(cout, b" mir_instructions=");
        cerr.insert_size(cout, stats.select.mir_instructions as usize);
        cerr.insert_bytes(cout, b" code_bytes=");
        cerr.insert_size(cout, stats.emit.code_bytes as usize);
        cerr.insert_bytes(cout, b" sections=");
        cerr.insert_size(cout, stats.sections as usize);
        cerr.insert_bytes(cout, b" symbols=");
        cerr.insert_size(cout, stats.symbols as usize);
        cerr.insert_bytes(cout, b" relocations=");
        cerr.insert_size(cout, stats.relocations as usize);
        cerr.insert_bytes(cout, b" landings=");
        cerr.insert_size(cout, stats.landings as usize);
        cerr.insert_bytes(cout, b" lsdas=");
        cerr.insert_size(cout, stats.lsdas as usize);
        cerr.insert_bytes(cout, b" unwind_bytes=");
        cerr.insert_size(cout, stats.unwind_bytes as usize);
        cerr.insert_bytes(cout, b" eh_walks=");
        cerr.insert_size(cout, stats.select.eh_walks as usize);
        cerr.insert_bytes(cout, b" eh_states=");
        cerr.insert_size(cout, stats.select.eh_states as usize);
        cerr.insert_bytes(cout, b" pruned_functions=");
        cerr.insert_size(cout, stats.pruned_functions as usize);
        cerr.insert_bytes(cout, b" specializations=");
        cerr.insert_size(cout, work.specializations as usize);
        cerr.insert_bytes(cout, b" instantiated_classes=");
        cerr.insert_size(cout, work.instantiated_classes as usize);
        cerr.insert_bytes(cout, b" instantiated_functions=");
        cerr.insert_size(cout, work.instantiated_functions as usize);
        cerr.insert_bytes(cout, b" instantiated_variables=");
        cerr.insert_size(cout, work.instantiated_variables as usize);
        cerr.insert_bytes(cout, b" constant_evaluations=");
        cerr.insert_size(cout, work.constant_evaluations as usize);
        cerr.insert_bytes(cout, b" resolutions=");
        cerr.insert_size(cout, work.resolutions as usize);
        cerr.insert_bytes(cout, b" candidates=");
        cerr.insert_size(cout, work.candidates as usize);
        cerr.insert_bytes(cout, b" section_bytes=");
        cerr.insert_size(cout, bytes as usize);
        cerr.insert_bytes(cout, b" front_ms=");
        insert_float(cout, cerr, front_ms);
        cerr.insert_bytes(cout, b" lower_and_object_ms=");
        insert_float(cout, cerr, back_ms);
        cerr.insert_bytes(cout, b" select_ms=");
        insert_float(cout, cerr, stats.select_ms);
        cerr.insert_bytes(cout, b" encode_ms=");
        insert_float(cout, cerr, stats.encode_ms);
        cerr.insert_bytes(cout, b" peak_rss_kb=");
        cerr.insert_size(cout, peak_rss_kb() as usize);
        cerr.endl(cout);
    }
}
pub fn report_census(
    stats: &ObjectStats,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) {
    if stats.census_lines.is_empty() {
        return;
    }
    for line in &stats.census_lines {
        cerr.insert_bytes(cout, line.as_bytes());
        cerr.insert_char(cout, b'\n');
    }
    cerr.flush(cout);
}
pub fn optimize_unit(
    program: &mut Program,
    invocation: &Invocation,
    eh_model: EhModel,
    language: SourceLanguage,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<(), Failure> {
    if invocation.optimizer.level == 0 || !invocation.lowir_passes {
        return Ok(());
    }
    let mut options = crate::compat::cpp_try!(copy_optimizer(&invocation.optimizer));
    options.inline_thunk_targets = eh_model == EhModel::Course;
    options.prune_private_c_data = language == SourceLanguage::C;
    let mut stats = (invocation.stats && options.merge_functions)
        .then(super::optimizer_h::OptimizerStats::default);
    crate::compat::cpp_try!(optimize_program(program, &options, stats.as_mut()));
    #[cfg(not(feature = "telemetry-off"))]
    if let Some(stats) = stats {
        let description = crate::compat::cpp_try!(super::optimizer_h::describe_stats(&stats));
        cerr.insert_bytes(cout, description.as_bytes());
        cerr.endl(cout);
    }
    #[cfg(feature = "telemetry-off")]
    let _ = (cout, cerr);
    program.jump_thunks.clear();
    if !super::target_model_h::is_aarch64(invocation.target) {
        crate::compat::cpp_try!(recover_jump_thunks(program, eh_model));
    }
    Ok(())
}

pub fn link_mode(
    invocation: &Invocation,
    parse_unit: ParseUnit,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, Failure> {
    let output = crate::compat::cpp_try!(ByteString::from_bytes(if invocation.output.is_empty() {
        b"a.out"
    } else {
        invocation.output.as_bytes()
    }));
    crate::compat::cpp_try!(check_output(invocation, &output));
    let mut objects = Vec::new();
    crate::compat::cpp_try!(
        objects
            .try_reserve_exact(invocation.inputs.len() + 2)
            .map_err(|_| BadAlloc)
    );
    let eh_model = if invocation.target == Target::AArch64MacOS {
        EhModel::Host
    } else {
        EhModel::Course
    };
    let sources = source_lto_inputs(invocation)?;
    let mut next = 0;
    while next != invocation.inputs.len() {
        if next == sources.begin {
            vector::push_with(&mut objects, ObjectFile::new)?;
            if !compile_native_sources(
                &invocation.inputs[sources.begin..sources.end],
                invocation,
                eh_model,
                objects.last_mut().unwrap(),
                None,
                parse_unit,
                (cout, cerr),
            )? {
                return Ok(1);
            }
            next = sources.end;
            continue;
        }
        let input = &invocation.inputs[next];
        next += 1;
        if matches!(
            input.kind,
            InputKind::Source | InputKind::LowIR | InputKind::Assembly
        ) {
            crate::compat::cpp_try!(vector::push_with(&mut objects, ObjectFile::new));
            if !crate::compat::cpp_try!(compile_input(
                input,
                invocation,
                eh_model,
                objects.last_mut().unwrap(),
                None,
                parse_unit,
                (cin, cout, cerr),
            )) {
                return Ok(1);
            }
            continue;
        }
        let path = if input.kind == InputKind::Library {
            crate::compat::cpp_try!(find_library(invocation, &input.name))
        } else {
            crate::compat::cpp_try!(ByteString::from_bytes(input.name.as_bytes()))
        };
        let mut error = ByteString::new();
        let loaded = if is_aarch64(invocation.target) {
            crate::compat::cpp_try!(read_aarch64_input(
                &path,
                &mut objects,
                &mut error,
                is_darwin(invocation.target),
            ))
        } else {
            crate::compat::cpp_try!(vector::push_with(&mut objects, ObjectFile::new));
            let object = objects.last_mut().unwrap();
            if is_darwin(invocation.target) {
                crate::compat::cpp_try!(read_macho_object(&path, object, &mut error))
            } else {
                crate::compat::cpp_try!(read_elf_object(&path, object, &mut error))
            }
        };
        if !loaded {
            error_line(error.as_bytes(), cout, cerr);
            return Ok(1);
        }
    }
    let mut stats = LinkStats::default();
    let mut error = ByteString::new();
    if !crate::compat::cpp_try!(link_executable(
        &mut objects,
        &output,
        &mut error,
        Some(&mut stats),
        invocation.target,
        !invocation.no_startfiles,
        !invocation.no_standard_libraries,
    )) {
        // Failure is ignored exactly as C++.
        stdio::remove_path(path_prefix(&output));
        error_line(error.as_bytes(), cout, cerr);
        return Ok(1);
    }
    #[cfg(not(feature = "telemetry-off"))]
    if invocation.stats {
        cerr.insert_bytes(cout, b"cppgm link stats: objects=");
        cerr.insert_size(cout, stats.objects as usize);
        cerr.insert_bytes(cout, b" sections=");
        cerr.insert_size(cout, stats.sections as usize);
        cerr.insert_bytes(cout, b" discarded_groups=");
        cerr.insert_size(cout, stats.discarded_groups as usize);
        cerr.insert_bytes(cout, b" symbols=");
        cerr.insert_size(cout, stats.symbols as usize);
        cerr.insert_bytes(cout, b" relocations=");
        cerr.insert_size(cout, stats.relocations as usize);
        cerr.insert_bytes(cout, b" got_slots=");
        cerr.insert_size(cout, stats.got_slots as usize);
        cerr.insert_bytes(cout, b" runtime_names=");
        cerr.insert_size(cout, stats.runtime_members as usize);
        cerr.insert_bytes(cout, b" text_bytes=");
        cerr.insert_size(cout, stats.text_bytes as usize);
        cerr.insert_bytes(cout, b" rodata_bytes=");
        cerr.insert_size(cout, stats.rodata_bytes as usize);
        cerr.insert_bytes(cout, b" data_bytes=");
        cerr.insert_size(cout, stats.data_bytes as usize);
        cerr.insert_bytes(cout, b" bss_bytes=");
        cerr.insert_size(cout, stats.bss_bytes as usize);
        cerr.insert_bytes(cout, b" runtime_ms=");
        insert_float(cout, cerr, stats.runtime_ms);
        cerr.insert_bytes(cout, b" link_ms=");
        insert_float(cout, cerr, stats.link_ms);
        cerr.insert_bytes(cout, b" peak_rss_kb=");
        cerr.insert_size(cout, peak_rss_kb() as usize);
        cerr.endl(cout);
    }
    Ok(0)
}
fn wasm_assembly(
    input: &Input,
    invocation: &Invocation,
    inputs: &mut LinkInputs,
    error: &mut ByteString,
) -> Result<bool, Failure> {
    let mut options = copy_preprocessor_options(&invocation.preprocessor)?;
    options.assembler = true;
    options.language = SourceLanguage::C;
    options.cxx_edition = 0;
    options.builtin_declarations.erase_suffix(0);
    enum WasmAsmError {
        Init(Failure),
        Run(Failure),
    }
    let outcome = Preprocessor::with_preprocessor(
        &options,
        &input.name,
        None,
        |err| WasmAsmError::Init(Failure::from(err)),
        |preprocessor| -> Result<bool, WasmAsmError> {
            let mut location = 0;
            let result = {
                let mut object = WasmObject::default();
                let tokens = crate::token_input::RetainedTokens::new(preprocessor.cursor_mut());
                match assemble(tokens, &mut object, invocation.target, &mut location) {
                    Ok(()) => {
                        vector::push(&mut inputs.objects, object)
                            .map_err(|e| WasmAsmError::Run(e.into()))?;
                        return Ok(true);
                    }
                    Err(failure) => failure,
                }
            };
            match result {
                AssemblyError::Wasm(wasm) => match wasm.into_kind() {
                    WasmFailureKind::Wasm(failure) => {
                        *error = preprocessor
                            .describe_location(location, failure.0.what())
                            .map_err(|e| WasmAsmError::Run(e.into()))?;
                    }
                    WasmFailureKind::Allocation(failure) => {
                        return Err(WasmAsmError::Run(failure.into()));
                    }
                    WasmFailureKind::Length(failure) => {
                        return Err(WasmAsmError::Run(Failure::Other(failure)));
                    }
                },
                AssemblyError::Expansion(failure) => match Failure::from(failure) {
                    Failure::Preprocess(failure) => {
                        *error = preprocessor
                            .describe_preprocess(&failure)
                            .map_err(|e| WasmAsmError::Run(e.into()))?;
                    }
                    Failure::Source(failure) => {
                        *error = preprocessor
                            .describe_source(&failure)
                            .map_err(|e| WasmAsmError::Run(e.into()))?;
                    }
                    failure => return Err(WasmAsmError::Run(failure)),
                },
            }
            Ok(false)
        },
    );
    match outcome {
        Ok(ok) => Ok(ok),
        Err(WasmAsmError::Init(failure @ (Failure::Preprocess(_) | Failure::Source(_)))) => {
            let mut message = ByteString::from_bytes(input.name.as_bytes())?;
            message.append(b": ")?;
            message.append(failure.what().to_bytes())?;
            *error = message;
            Ok(false)
        }
        Err(WasmAsmError::Init(failure) | WasmAsmError::Run(failure)) => Err(failure),
    }
}

fn configure_wasm_lowering(lowering: &ProgramLowering<'_>, invocation: &Invocation) {
    lowering.set_c_constant_demand(!invocation.debug_info);
    lowering.set_optimizing(true);
    lowering.set_strict_aliasing(invocation.strict_aliasing);
    lowering.set_symbol_visibility(invocation.visibility, invocation.visibility_inlines_hidden);
}

fn lower_wasm_source(
    input: &Input,
    invocation: &Invocation,
    lowering: &ProgramLowering<'_>,
    final_source: bool,
    parse_unit: ParseUnit,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<bool, Failure> {
    let mut work = UnitWork::default();
    let mut front_ms = 0.0;
    let start = host_metrics::steady_now();
    if !lower_source(
        input,
        invocation,
        lowering,
        &mut work,
        (&mut front_ms, start),
        parse_unit,
        (cout, cerr),
    )? {
        return Ok(false);
    }
    if final_source {
        lowering.finish()?;
    }
    #[cfg(not(feature = "telemetry-off"))]
    if invocation.stats {
        cerr.insert_bytes(cout, b"cppgm wasm frontend stats ");
        cerr.insert_bytes(cout, input.name.as_bytes());
        cerr.insert_bytes(cout, b": front_ms=");
        insert_float(cout, cerr, front_ms);
        cerr.insert_bytes(cout, b" lower_ms=");
        insert_float(cout, cerr, milliseconds_since(start) - front_ms);
        cerr.insert_bytes(cout, b" specializations=");
        cerr.insert_size(cout, work.specializations as usize);
        cerr.insert_bytes(cout, b" instantiated_functions=");
        cerr.insert_size(cout, work.instantiated_functions as usize);
        cerr.insert_bytes(cout, b" resolutions=");
        cerr.insert_size(cout, work.resolutions as usize);
        cerr.insert_bytes(cout, b" candidates=");
        cerr.insert_size(cout, work.candidates as usize);
        cerr.endl(cout);
    }
    Ok(true)
}

fn add_wasm_object(
    program: &mut Program,
    options: &Options,
    inputs: &mut LinkInputs,
    error: &mut ByteString,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<bool, Failure> {
    let mut dump = ByteString::from_bytes(if program.target == Target::Wasm64 {
        b"machine_ir wasm64 1\n"
    } else {
        b"machine_ir wasm32 1\n"
    })?;
    let mut object = WasmObject::default();
    let compiled = compile_wasm_object(program, options, &mut object, &mut dump, error, cout, cerr);
    match compiled.map_err(WasmFailure::into_kind) {
        Ok(false) => return Ok(false),
        Ok(true) => {}
        Err(WasmFailureKind::Allocation(failure)) => return Err(Failure::Allocation(failure)),
        Err(WasmFailureKind::Length(failure)) => return Err(Failure::Other(failure)),
        Err(WasmFailureKind::Wasm(failure)) => return Err(Failure::Other(failure.0)),
    }
    vector::push(&mut inputs.objects, object)?;
    Ok(true)
}

fn wasm_input(
    input: &Input,
    invocation: &Invocation,
    options: &Options,
    inputs: &mut LinkInputs,
    (error, lowir_output): (&mut ByteString, Option<&ByteString>),
    parse_unit: ParseUnit,
    (cout, cerr): (&mut dyn OutputStream, &mut StandardError<'_>),
) -> Result<bool, Failure> {
    if input.kind == InputKind::Assembly {
        return wasm_assembly(input, invocation, inputs, error);
    }
    if input.kind == InputKind::Object || input.kind == InputKind::Library {
        if invocation.compile_only {
            return Err(Failure::invocation(b"-c requires a source or LowIR input")?);
        }
        let result = {
            // The C++ conditional materializes a string on either branch.
            // It is destroyed before the error handler assigns a diagnostic.
            let path = if input.kind == InputKind::Library {
                find_library(invocation, &input.name)?
            } else {
                ByteString::from_bytes(input.name.as_bytes())?
            };
            read_link_inputs(&path, inputs, false)
        };
        return match result.map_err(WasmFailure::into_kind) {
            Ok(()) => Ok(true),
            Err(WasmFailureKind::Wasm(failure)) => {
                error.assign(failure.0.what().to_bytes())?;
                Ok(false)
            }
            Err(WasmFailureKind::Allocation(failure)) => Err(Failure::Allocation(failure)),
            Err(WasmFailureKind::Length(failure)) => Err(Failure::Other(failure)),
        };
    }
    let mut program = Program::new()?;
    if input.kind == InputKind::LowIR {
        let read = {
            // The C++ vector initializer list copies the name before allocating
            // and copying the vector's single element.
            let name = ByteString::from_bytes(input.name.as_bytes())?;
            let mut files = Vec::new();
            files.try_reserve_exact(1).map_err(|_| BadAlloc)?;
            files.push(ByteString::from_bytes(name.as_bytes())?);
            read_program_files(&mut program, files.as_slice(), error, None)?
        };
        if !read {
            return Ok(false);
        }
    } else {
        program.target = invocation.target;
        program.explicit_target = true;
        let lowering = ProgramLowering::new(&mut program)?;
        configure_wasm_lowering(&lowering, invocation);
        if !lower_wasm_source(input, invocation, &lowering, true, parse_unit, cout, cerr)? {
            return Ok(false);
        }
    }
    if let Some(output) = lowir_output {
        optimize_object_program(&mut program, options, None)?;
        if write_program_file(&program, output)? {
            return Ok(true);
        }
        error.move_assign(ByteString::concat(b"cannot write ", output.as_bytes())?);
        return Ok(false);
    }
    add_wasm_object(&mut program, options, inputs, error, cout, cerr)
}

fn compile_wasm_sources(
    sources: &[Input],
    invocation: &Invocation,
    options: &Options,
    inputs: &mut LinkInputs,
    error: &mut ByteString,
    parse_unit: ParseUnit,
    (cout, cerr): (&mut dyn OutputStream, &mut StandardError<'_>),
) -> Result<bool, Failure> {
    let mut program = Program::new()?;
    program.target = invocation.target;
    program.explicit_target = true;
    {
        let lowering = ProgramLowering::new(&mut program)?;
        configure_wasm_lowering(&lowering, invocation);
        lowering.merge_inline_variables();
        for (index, input) in sources.iter().enumerate() {
            if !lower_wasm_source(
                input,
                invocation,
                &lowering,
                index + 1 == sources.len(),
                parse_unit,
                cout,
                cerr,
            )? {
                return Ok(false);
            }
        }
    }
    add_wasm_object(&mut program, options, inputs, error, cout, cerr)
}

fn wasm_mode(
    invocation: &Invocation,
    parse_unit: ParseUnit,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, Failure> {
    if invocation.compile_only && invocation.inputs.len() != 1 && !invocation.output.is_empty() {
        return Err(Failure::invocation(
            b"cannot specify -o with -c and several inputs",
        )?);
    }
    let defaults = Options::default();
    let mut options = Options {
        target: invocation.target,
        ..defaults
    };
    {
        // The conditional's const string temporary is copied into output.
        let output = ByteString::from_bytes(if invocation.output.is_empty() {
            b"a.wasm"
        } else {
            invocation.output.as_bytes()
        })?;
        options.output.assign(output.as_bytes())?;
    }
    options.optimization_level = invocation.optimizer.level;
    options.stats = invocation.stats;
    options.exports = vector::copy_strings(&invocation.exports)?;
    options.sysroot.assign(invocation.sysroot.as_bytes())?;
    options
        .resource_directory
        .assign(invocation.resource_directory.as_bytes())?;
    options.cxx_runtime = true;
    options.exceptions = invocation.preprocessor.modes.exceptions;
    options.no_standard_libraries = invocation.no_standard_libraries;
    options.no_startfiles = invocation.no_startfiles;
    options.wasm_atomics = invocation.preprocessor.atomics_enabled;
    options.assembly_text = invocation.x86_code.assembly_text;
    options.wasm_link = invocation.wasm_link.try_copy()?;
    options.wasm_link.fold_functions |= invocation.whole_source_lto;
    options.wasm_link.compact_relocations = invocation.optimizer.minimize_size;
    if invocation.wasm_stack_size != 0 {
        options.wasm_stack_size = invocation.wasm_stack_size;
    }
    options.optimizer = Some(&invocation.optimizer);
    options.lowir_passes = invocation.lowir_passes;
    let mut error = ByteString::new();
    let mut objects = LinkInputs::default();
    let sources = source_lto_inputs(invocation)?;
    let output = |objects: &mut LinkInputs,
                  options: &Options,
                  relocatable,
                  error: &mut ByteString| {
        match output_objects(objects, options, relocatable, error).map_err(WasmFailure::into_kind) {
            Ok(success) => Ok(success),
            Err(WasmFailureKind::Allocation(failure)) => Err(Failure::Allocation(failure)),
            Err(WasmFailureKind::Length(failure)) => Err(Failure::Other(failure)),
            Err(WasmFailureKind::Wasm(failure)) => Err(Failure::Other(failure.0)),
        }
    };
    let mut next = 0;
    while next != invocation.inputs.len() {
        if next == sources.begin {
            if !compile_wasm_sources(
                &invocation.inputs[sources.begin..sources.end],
                invocation,
                &options,
                &mut objects,
                &mut error,
                parse_unit,
                (cout, cerr),
            )? {
                if !error.is_empty() {
                    error_line(error.as_bytes(), cout, cerr);
                }
                return Ok(1);
            }
            next = sources.end;
            continue;
        }
        let input = &invocation.inputs[next];
        next += 1;
        let lowir_output = if invocation.emit_lowir {
            let output = default_output_name(invocation, input)?;
            check_output(invocation, &output)?;
            Some(output)
        } else {
            None
        };
        if !wasm_input(
            input,
            invocation,
            &options,
            &mut objects,
            (&mut error, lowir_output.as_ref()),
            parse_unit,
            (cout, cerr),
        )? {
            error_line(error.as_bytes(), cout, cerr);
            return Ok(1);
        }
        if invocation.compile_only && !invocation.emit_lowir {
            options
                .output
                .move_assign(default_output_name(invocation, input)?);
            check_output(invocation, &options.output)?;
            if !output(&mut objects, &options, true, &mut error)? {
                error_line(error.as_bytes(), cout, cerr);
                return Ok(1);
            }
            objects.objects.clear();
        }
    }
    if !invocation.compile_only {
        check_output(invocation, &options.output)?;
        if !output(&mut objects, &options, false, &mut error)? {
            error_line(error.as_bytes(), cout, cerr);
            return Ok(1);
        }
    }
    Ok(0)
}

pub enum PreprocessOutputs<'a> {
    Stdout(PostTokenWriter<'a>),
    File {
        writer: PostTokenWriter<'a>,
        cout: &'a mut (dyn OutputStream + 'a),
    },
}

impl<'a> PreprocessOutputs<'a> {
    fn writer(&mut self) -> &mut PostTokenWriter<'a> {
        match self {
            Self::Stdout(writer) | Self::File { writer, .. } => writer,
        }
    }

    fn out(&mut self) -> &mut (dyn OutputStream + 'a) {
        self.writer().stream()
    }

    fn cout(&mut self) -> &mut (dyn OutputStream + 'a) {
        match self {
            Self::Stdout(writer) => writer.stream(),
            Self::File { cout, .. } => *cout,
        }
    }
}

fn preprocess_tokens<'env, 'tu>(
    preprocessor: &mut Preprocessor<'env, 'tu>,
    path: &ByteString,
    options: &PreprocessorOptions,
    outputs: &mut PreprocessOutputs<'_>,
    cerr: &mut StandardError<'_>,
) -> Result<bool, Failure> {
    let mut tokens = PostTokenizer::for_output(preprocessor, options);
    loop {
        let token = crate::compat::cpp_try!(tokens.next_writer());
        let kind = token.record().kind;
        if kind == PostTokenKind::Invalid {
            let cout = outputs.cout();
            cerr.insert_bytes(cout, b"ERROR: ");
            cerr.insert_bytes(cout, path.as_bytes());
            cerr.insert_bytes(cout, b": invalid phase-7 token");
            cerr.endl(cout);
            return Ok(false);
        }
        crate::compat::cpp_try!(outputs.writer().write_produced(token));
        if kind == PostTokenKind::EndOfFile {
            return Ok(true);
        }
    }
}

fn preprocess_source(
    preprocessor: &mut Preprocessor<'_, '_>,
    output: &mut dyn OutputStream,
) -> Result<(), Failure> {
    let mut after_token = false;
    loop {
        let token = preprocessor.next_stable()?;
        if token.kind() == PPTokenKind::EndOfFile {
            break;
        }
        if matches!(
            token.kind(),
            PPTokenKind::WhitespaceSequence | PPTokenKind::NewLine
        ) {
            continue;
        }
        if after_token {
            output.insert_char(if token.flags() & kStartOfLine != 0 {
                b'\n'
            } else {
                b' '
            });
        }
        output.write(token.spelling());
        after_token = true;
    }
    if after_token {
        output.insert_char(b'\n');
    }
    Ok(())
}

pub fn preprocess_unit(
    source: &Input,
    invocation: &Invocation,
    outputs: &mut PreprocessOutputs<'_>,
    cin: &mut StandardInput,
    cerr: &mut StandardError<'_>,
) -> Result<bool, Failure> {
    let input = &source.name;
    let stdin = input.as_bytes() == b"-";
    let path = ByteString::from_bytes(if stdin { b"<stdin>" } else { input.as_bytes() })?;
    let dependencies = &invocation.dependencies;
    let only_dependencies = dependencies.mode == Mode::Only;
    if !only_dependencies && !invocation.dump_macros && !invocation.preprocess_text {
        outputs
            .writer()
            .write_line(&ByteString::concat(b"sof ", path.as_bytes())?)?;
    }
    let result = (|| -> Result<bool, Failure> {
        let assembly = source.kind == InputKind::Assembly;
        let options = invocation.source_preprocessor(source);
        let assembly_options;
        let options = if assembly {
            assembly_options = assembly_preprocessor_options(options)?;
            &assembly_options
        } else {
            options
        };
        Preprocessor::with_preprocessor(
            options,
            &path,
            stdin.then_some(cin),
            Failure::from,
            |preprocessor| {
                let result = (|| -> Result<bool, Failure> {
                    if only_dependencies || invocation.dump_macros {
                        while preprocessor.next_stable()?.kind() != PPTokenKind::EndOfFile {}
                        if only_dependencies {
                            let headers =
                                preprocessor.dependency_headers(dependencies.include_system)?;
                            let source =
                                ByteString::from_bytes(if stdin { b"" } else { input.as_bytes() })?;
                            let target = output_name(input, b".o")?;
                            write_make_rule(
                                outputs.out(),
                                dependencies,
                                &target,
                                &source,
                                &headers,
                            )?;
                        } else {
                            preprocessor.dump_macros(outputs.out())?;
                        }
                    } else if assembly {
                        let mut cursor =
                            super::preprocessor_cpp::AssemblyPreprocessor::new(preprocessor);
                        let source = assembly_source(&mut cursor, invocation.target)?;
                        let out = outputs.out();
                        out.insert_bytes(source.as_bytes());
                        out.insert_char(b'\n');
                    } else if invocation.preprocess_text {
                        preprocess_source(preprocessor, outputs.out())?;
                    } else if !preprocess_tokens(preprocessor, &path, options, outputs, cerr)? {
                        return Ok(false);
                    }
                    if invocation.trace_includes {
                        preprocessor.trace_includes(cerr, outputs.cout())?;
                    }
                    if dependencies.mode == Mode::SideFile {
                        let headers =
                            preprocessor.dependency_headers(dependencies.include_system)?;
                        write_side_dependencies(invocation, input, &headers, outputs.cout())?;
                    }
                    Ok(true)
                })();
                match result {
                    Err(Failure::Preprocess(e)) => {
                        let text = preprocessor.describe_preprocess(&e)?;
                        error_line(text.as_bytes(), outputs.cout(), cerr);
                    }
                    Err(Failure::Source(e)) => {
                        let text = preprocessor.describe_source(&e)?;
                        error_line(text.as_bytes(), outputs.cout(), cerr);
                    }
                    other => return other,
                }
                Ok(false)
            },
        )
    })();
    match result {
        Err(e @ Failure::Preprocess(_)) => {
            path_error(&path, &e, outputs.cout(), cerr);
            Ok(false)
        }
        other => other,
    }
}

pub fn preprocess_mode(
    invocation: &Invocation,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, Failure> {
    let dependencies = &invocation.dependencies;
    let only_dependencies = dependencies.mode == Mode::Only;
    let path = if only_dependencies && !dependencies.file.as_bytes().is_empty() {
        &dependencies.file
    } else {
        &invocation.output
    };
    let mut sources = Vec::new();
    for input in &invocation.inputs {
        if matches!(input.kind, InputKind::Source | InputKind::Assembly) {
            vector::push(&mut sources, input)?;
        } else if only_dependencies || input.kind != InputKind::Library {
            return Err(message(
                b"preprocessing requires source inputs: ",
                &input.name,
            )?);
        }
    }
    if !only_dependencies && sources.len() != 1 && !path.as_bytes().is_empty() {
        return Err(Failure::invocation(
            b"cannot specify -o with -E and several inputs",
        )?);
    }
    let mut file = if !path.as_bytes().is_empty() && path.as_bytes() != b"-" {
        check_output(invocation, path)?;
        let file = FileOutput::open(path)?;
        if !file.is_open() {
            let message = ByteString::concat(b"cannot write ", path.as_bytes())?;
            return Err(Failure::Io(super::tool_errors_h::InputOutputError(
                crate::compat::RuntimeError::new(message.as_bytes())?,
            )));
        }
        Some(file)
    } else {
        None
    };
    let mut file_stream = file.as_mut().map(ClassicOutputStream::new);
    let mut outputs = match file_stream.as_mut() {
        Some(stream) => PreprocessOutputs::File {
            writer: PostTokenWriter::borrow(stream),
            cout,
        },
        None => PreprocessOutputs::Stdout(PostTokenWriter::borrow(cout)),
    };
    if !only_dependencies && !invocation.dump_macros && !invocation.preprocess_text {
        let mut line = crate::compat::decimal::unsigned(sources.len() as u64)?;
        line.insert_prefix(b"preproc ")?;
        outputs.writer().write_line(&line)?;
    }
    for source in sources {
        if !preprocess_unit(source, invocation, &mut outputs, cin, cerr)? {
            return Ok(1);
        }
    }
    outputs.writer().flush();
    let out = outputs.out();
    out.flush();
    let status = if out.rdstate() & 5 == 0 { 0 } else { 1 };
    drop(outputs);
    Ok(status)
}
pub fn debug_info_request(arg: &ByteString) -> i32 {
    if arg.as_bytes() == b"-g0" || arg.as_bytes() == b"-ggdb0" {
        return 0;
    }
    if starts_with(arg, b"-gno-")
        || starts_with(arg, b"-gz")
        || arg.as_bytes() == b"-gcolumn-info"
        || arg.as_bytes() == b"-gpubnames"
        || arg.as_bytes() == b"-gsplit-dwarf"
        || starts_with(arg, b"-gstrict-dwarf")
        || arg.as_bytes() == b"-grecord-gcc-switches"
    {
        return -1;
    }
    1
}
pub fn debug_type_request(arg: &ByteString) -> i32 {
    let level = debug_info_request(arg);
    if level <= 0 {
        return level;
    }
    if arg.as_bytes() == b"-gline-tables-only"
        || arg.as_bytes() == b"-g1"
        || arg.as_bytes() == b"-ggdb1"
    {
        0
    } else {
        1
    }
}
pub fn run_toolchain(
    args: &[ByteString],
    base: &PreprocessorOptions,
    parse_unit: ParseUnit,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, Failure> {
    let invocation = crate::compat::cpp_try!(parse(args, base));
    if invocation.assembler_version
        && !invocation.preprocess_only
        && invocation.dependencies.mode != Mode::Only
    {
        cout.insert_bytes(
            concat!("urc integrated assembler ", env!("CARGO_PKG_VERSION"), "\n").as_bytes(),
        );
    }
    if invocation.dependencies.mode == Mode::Only {
        return preprocess_mode(&invocation, cin, cout, cerr);
    }
    let wasm_target = is_wasm(invocation.target);
    if invocation.whole_source_lto {
        if !wasm_target && !is_aarch64(invocation.target) && invocation.target != Target::Linux {
            return Err(Failure::invocation(
                b"-flto=full requires an AArch64, Linux x86-64 or Wasm target",
            )?);
        }
        if invocation.preprocess_only
            || invocation.syntax_only
            || invocation.emit_lowir
            || (wasm_target && invocation.compile_only)
        {
            return Err(Failure::invocation(
                b"-flto=full requires a link command or a supported native object build",
            )?);
        }
    }
    for input in &invocation.inputs {
        if input.kind == InputKind::Assembly
            && (invocation.syntax_only
                || invocation.emit_lowir
                || invocation.x86_code.assembly_text)
        {
            return Err(Failure::invocation(
                b"assembly input requires a compile or link invocation",
            )?);
        }
    }
    if !wasm_target && !invocation.exports.is_empty() {
        return Err(Failure::invocation(
            b"explicit function exports require a Wasm target",
        )?);
    }
    if invocation.preprocess_only {
        return preprocess_mode(&invocation, cin, cout, cerr);
    }
    if is_i386(invocation.target) && !invocation.syntax_only && !invocation.compile_only {
        return Err(Failure::invocation(
            b"use an ELF i386 linker for this target",
        )?);
    }
    if invocation.syntax_only {
        for input in &invocation.inputs {
            let mut object = crate::compat::cpp_try!(ObjectFile::new());
            if input.kind == InputKind::Source
                && !crate::compat::cpp_try!(compile_native_sources(
                    std::slice::from_ref(input),
                    &invocation,
                    EhModel::Host,
                    &mut object,
                    None,
                    parse_unit,
                    (cout, cerr),
                ))
            {
                return Ok(1);
            }
        }
        return Ok(0);
    }
    if wasm_target {
        return wasm_mode(&invocation, parse_unit, cout, cerr);
    }
    if link_for_host(&invocation) {
        return host_link_mode(&invocation, parse_unit, cin, cout, cerr);
    }
    if invocation.compile_only {
        compile_mode(&invocation, parse_unit, cin, cout, cerr)
    } else {
        link_mode(&invocation, parse_unit, cin, cout, cerr)
    }
}
pub fn run_query(flag: &ByteString, cout: &mut dyn OutputStream) -> Result<i32, Failure> {
    cout.insert_bytes(crate::compat::cpp_try!(host_query(flag)).as_bytes());
    cout.flush();
    Ok(if cout.rdstate() & 5 == 0 { 0 } else { 1 })
}

// Representation-only helpers for exception construction and host insertions.
fn message(prefix: &[u8], arg: &ByteString) -> Result<Failure, Failure> {
    let m = crate::compat::cpp_try!(ByteString::concat(prefix, arg.as_bytes()));
    Ok(crate::compat::cpp_try!(Failure::invocation(m.as_bytes(),)))
}
fn insert_text(text: &mut ByteString, at: usize, value: &[u8]) -> Result<(), StringError> {
    text.insert_at(at, value)
}
fn error_line(text: &[u8], cout: &mut dyn OutputStream, cerr: &mut StandardError<'_>) {
    cerr.insert_bytes(cout, b"ERROR: ");
    cerr.insert_bytes(cout, text);
    cerr.endl(cout);
}
fn path_error(
    path: &ByteString,
    e: &Failure,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) {
    cerr.insert_bytes(cout, b"ERROR: ");
    cerr.insert_bytes(cout, path.as_bytes());
    cerr.insert_bytes(cout, b": ");
    cerr.insert_bytes(cout, e.what().to_bytes());
    cerr.endl(cout);
}
#[cfg(not(feature = "telemetry-off"))]
fn insert_float(cout: &mut dyn OutputStream, cerr: &mut StandardError<'_>, value: f64) {
    let mut buffer = [0; 64];
    cerr.insert_bytes(cout, host_metrics::default_float(value, &mut buffer));
}

// The source-output driver shares the stationary toolchain owners. The
// callbacks only see short phase loans; all raw admissions remain here.
mod source_output_owners {
    use super::*;
    use crate::compat::initialized_fields::Stationary;
    use crate::{
        ast_printer_h, internal_error_h::InternalError, parser_bindings, semantic_dump_h,
        semantics_dump_h,
    };
    use std::{cell::Cell, ffi::CStr, ops::ControlFlow};

    pub(crate) fn cppgm_parser() -> ParseUnit {
        ParseUnit::bind(parser_bindings::parse_unit)
    }

    pub(crate) struct DriverSource<'u, 's, 'e, 'tu, 'a> {
        unit: &'u SyntaxUnit<'s, 'e, 'tu>,
        options: &'a PreprocessorOptions,
        parsed: bool,
        graph_started: Cell<bool>,
    }

    pub(crate) fn with_driver_source<'a, R>(
        options: &'a PreprocessorOptions,
        path: &'a ByteString,
        syntax_only: bool,
        use_source: impl for<'u, 's, 'e, 'tu> FnOnce(
            DriverSource<'u, 's, 'e, 'tu, 'a>,
        ) -> Result<R, Failure>,
    ) -> Result<R, Failure> {
        SyntaxUnit::with_unit_syntax_only(options, path, syntax_only, |u| {
            let parsed = cppgm_parser().parse(u)?;
            let source = DriverSource {
                unit: u,
                options,
                parsed,
                graph_started: Cell::new(false),
            };
            use_source(source)
        })
    }

    impl DriverSource<'_, '_, '_, '_, '_> {
        pub(crate) fn parsed(&self) -> bool {
            self.parsed
        }

        pub(crate) fn error(&self) -> &ByteString {
            self.unit.error()
        }

        pub(crate) fn counters(&self) -> crate::parser_state_h::ParserCounters {
            self.unit.counters()
        }

        #[cfg(not(feature = "telemetry-off"))]
        pub(crate) fn preprocessor_counters(&self) -> crate::preprocessor_h::PreprocessorCounters {
            self.unit.preprocessor_counters()
        }

        #[cfg(not(feature = "telemetry-off"))]
        pub(crate) fn spelling_bytes(&self) -> u64 {
            self.unit.spelling_bytes()
        }

        pub(crate) fn describe(&self, location: u32, what: &CStr) -> Result<ByteString, Failure> {
            Ok(self.unit.describe(location, what)?)
        }

        pub(crate) fn locate(&self, error: &InternalError) -> Result<InternalError, Failure> {
            Ok(self.unit.locate(error)?)
        }

        pub(crate) fn print_ast(&self, out: &mut dyn OutputStream) -> Result<(), Failure> {
            assert!(
                self.parsed && !self.graph_started.get(),
                "standalone parsed syntax"
            );
            ast_printer_h::PrintTranslationUnit(self.unit.parsed_tree(), out)?;
            Ok(())
        }
    }

    pub(crate) struct DriverGraph<'g, 'r, 'u, 's, 'e, 'tu, 'a> {
        graph: &'g SemanticGraph<'g>,
        source: &'r DriverSource<'u, 's, 'e, 'tu, 'a>,
        _scope: std::marker::PhantomData<&'g &'r ()>,
        started: bool,
        analyzed: bool,
    }

    impl<'u, 's, 'e, 'tu, 'a> DriverSource<'u, 's, 'e, 'tu, 'a> {
        pub(crate) fn with_graph<'r, R>(
            &'r self,
            use_graph: impl for<'g> FnOnce(
                DriverGraph<'g, 'r, 'u, 's, 'e, 'tu, 'a>,
            ) -> Result<R, Failure>,
        ) -> Result<R, Failure> {
            assert!(self.parsed, "translation unit is parsed");
            assert!(
                !self.graph_started.replace(true),
                "one semantic graph per source"
            );
            let bindings = self.counters().bindings;
            let mut storage = crate::compat::arena_h::MonotonicArenaStorage::new();
            let graph = SemanticGraph::new_in(
                storage.monotonic(),
                self.options.plain_char_unsigned,
                self.options.target,
            )?;
            graph.reserve_names(bindings)?;
            use_graph(DriverGraph {
                graph: &graph,
                source: self,
                _scope: std::marker::PhantomData,
                started: false,
                analyzed: false,
            })
        }
    }

    #[derive(PartialEq, Eq)]
    enum AnalysisPhase {
        Fresh,
        Failed,
        Analyzed,
        Lowered,
    }

    pub(crate) struct DriverAnalysis<'a0, 'g, 'r, 'u, 's, 'e, 'tu, 'a> {
        analyzer: Stationary<'a0, Analyzer<'g>>,
        graph: &'g SemanticGraph<'g>,
        source: &'r DriverSource<'u, 's, 'e, 'tu, 'a>,
        _scope: std::marker::PhantomData<&'g &'r ()>,
        phase: AnalysisPhase,
    }

    impl<'g, 'r, 'u, 's, 'e, 'tu, 'a> DriverGraph<'g, 'r, 'u, 's, 'e, 'tu, 'a> {
        pub(crate) fn with_analyzer<R>(
            &mut self,
            mode: AnalysisMode,
            use_analyzer: impl for<'a0> FnOnce(
                &mut DriverAnalysis<'a0, 'g, 'r, 'u, 's, 'e, 'tu, 'a>,
            ) -> Result<R, Failure>,
        ) -> Result<R, Failure> {
            assert!(!self.started, "one analysis per semantic graph");
            self.started = true;
            let options = self.source.options;
            let identifiers = self.source.unit.identifiers_ref();
            let positions = self.source.unit.positions();
            let source = self.source;
            let mut analyzed = false;
            let result = Analyzer::with_init(self.graph, identifiers, mode, |analyzer| {
                Analyzer::configure(&analyzer, |a| -> Result<(), Failure> {
                    a.set_source_language(options);
                    a.set_atomics_enabled(options.atomics_enabled);
                    a.set_hosted(options.hosted);
                    a.set_cxx_edition(options.cxx_edition, options.diagnose_cxx_extensions())?;
                    a.set_exceptions(options.modes.exceptions);
                    a.set_source_positions(Some(positions));
                    Ok(())
                })?;
                let mut analysis = DriverAnalysis {
                    analyzer,
                    graph: self.graph,
                    source,
                    _scope: std::marker::PhantomData,
                    phase: AnalysisPhase::Fresh,
                };
                let result = use_analyzer(&mut analysis);
                analyzed = matches!(
                    analysis.phase,
                    AnalysisPhase::Analyzed | AnalysisPhase::Lowered
                );
                result
            });
            self.analyzed = analyzed;
            result
        }

        pub(crate) fn graph(&self) -> &'g SemanticGraph<'g> {
            self.graph
        }

        #[cfg(not(feature = "telemetry-off"))]
        pub(crate) fn arena_bytes(&self) -> usize {
            self.graph.arena.bytes_reserved()
        }

        pub(crate) fn print<O: OutputStream>(
            &self,
            semantics: bool,
            out: &mut O,
        ) -> Result<(), Failure> {
            assert!(self.analyzed, "semantic graph is analyzed");
            let graph = self.graph;
            if semantics {
                semantics_dump_h::PrintSemanticsDump(self.source.unit.parsed_tree(), graph, out)?;
            } else {
                semantic_dump_h::PrintTypesDump(graph, out)?;
            }
            Ok(())
        }
    }

    impl<'g> DriverAnalysis<'_, 'g, '_, '_, '_, '_, '_, '_> {
        pub(crate) fn analyze(&mut self) -> Result<(), Failure> {
            assert!(self.phase == AnalysisPhase::Fresh, "fresh analyzer");
            self.phase = AnalysisPhase::Failed;
            Analyzer::analyze(&self.analyzer, self.source.unit.parsed_tree())?;
            self.phase = AnalysisPhase::Analyzed;
            Ok(())
        }

        pub(crate) fn lower(&mut self, emit: &mut DriverLowir<'_>) -> Result<(), Failure> {
            assert!(
                self.phase == AnalysisPhase::Analyzed,
                "one lowering of analyzed source"
            );
            assert!(!emit.failed, "lowering phase is live");
            self.phase = AnalysisPhase::Failed;
            emit.failed = true;
            emit.lowering.lower_unit(
                self.source.unit.parsed_tree(),
                self.graph,
                &mut self.analyzer,
            )?;
            emit.failed = false;
            self.phase = AnalysisPhase::Lowered;
            Ok(())
        }

        pub(crate) fn graph(&self) -> &'g SemanticGraph<'g> {
            self.graph
        }
    }

    pub(crate) struct DriverLowir<'s> {
        lowering: ProgramLowering<'s>,
        failed: bool,
    }

    pub(crate) struct DriverLoweringFlags {
        pub(crate) macho_objects: bool,
        pub(crate) optimizing: bool,
        pub(crate) strict_aliasing: bool,
        pub(crate) popcnt: bool,
        pub(crate) debug_info: bool,
        pub(crate) debug_types: bool,
    }

    pub(crate) fn with_driver_lowir<C, R, S>(
        zero_automatic_variables: bool,
        stream: bool,
        ctx: C,
        lower_phase: impl for<'s> FnOnce(
            &mut DriverLowir<'s>,
            C,
        ) -> Result<ControlFlow<R, (C, S)>, Failure>,
        finish_phase: impl FnOnce(FinishedDriverLowir<'_>, C, S) -> Result<R, Failure>,
    ) -> Result<R, Failure> {
        let mut program = Program::new()?;
        let mut definitions = DefinitionStream::new();
        let (counters, ctx, state) = {
            let lowering = ProgramLowering::new(&mut program)?;
            lowering.set_zero_automatic_variables(zero_automatic_variables);
            if stream {
                lowering.set_definition_stream(Some(&mut definitions));
            }
            let mut owner = DriverLowir {
                lowering,
                failed: false,
            };
            match lower_phase(&mut owner, ctx)? {
                ControlFlow::Break(early) => return Ok(early),
                ControlFlow::Continue((ctx, state)) => {
                    assert!(!owner.failed, "lowering phase is live");
                    owner.lowering.finish()?;
                    (owner.lowering.counters_const().clone(), ctx, state)
                }
            }
        };
        finish_phase(
            FinishedDriverLowir {
                program: &mut program,
                definitions: &mut definitions,
                counters,
            },
            ctx,
            state,
        )
    }

    impl DriverLowir<'_> {
        pub(crate) fn configure(&self, flags: DriverLoweringFlags) {
            assert!(!self.failed, "lowering phase is live");
            self.lowering.set_macho_objects(flags.macho_objects);
            self.lowering.set_optimizing(flags.optimizing);
            self.lowering.set_strict_aliasing(flags.strict_aliasing);
            self.lowering.set_popcnt(flags.popcnt);
            self.lowering.set_debug_locations(flags.debug_info);
            self.lowering.set_debug_types(flags.debug_types);
        }

        pub(crate) fn set_exceptions(&self, enabled: bool) {
            assert!(!self.failed, "lowering phase is live");
            self.lowering.set_exceptions(enabled);
        }

        pub(crate) fn counters(&self) -> &crate::program_lowering_h::LoweringCounters {
            assert!(!self.failed, "lowering phase is live");
            self.lowering.counters_mut()
        }
    }

    pub(crate) struct FinishedDriverLowir<'s> {
        program: &'s mut Program,
        definitions: &'s mut DefinitionStream,
        counters: crate::program_lowering_h::LoweringCounters,
    }

    impl FinishedDriverLowir<'_> {
        pub(crate) fn program(&self) -> &Program {
            self.program
        }

        pub(crate) fn edit_program(&mut self) -> &mut Program {
            self.program
        }

        pub(crate) fn write_definitions(&mut self, output: &ByteString) -> Result<bool, Failure> {
            Ok(write_program_file_definitions(
                self.program,
                self.definitions,
                output,
            )?)
        }

        pub(crate) fn counters(&self) -> &crate::program_lowering_h::LoweringCounters {
            &self.counters
        }
    }
}

pub(super) use source_output_owners::{
    DriverGraph, DriverLoweringFlags, DriverSource, cppgm_parser, with_driver_lowir,
    with_driver_source,
};

#[path = "execution/options.rs"]
mod options;
pub use options::parse;
pub(crate) use options::{append_macro_define, append_macro_undefine};
use options::{link_for_host, native_unwind_tables, source_group_preprocessor};
#[path = "execution/native_inputs.rs"]
mod native_inputs;
pub use native_inputs::{
    check_output, compile_input, compile_lowir_unit, compile_mode, default_object_name,
    find_library, object_eh_model, regular_file,
};
use native_inputs::{
    compile_native_sources, default_output_name, host_link_mode, lower_source, output_name,
    write_side_dependencies,
};
