// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Compiler command line and toolchain dispatch.
use super::*;
use crate::compat::{
    BadAlloc,
    byte_string::ByteString,
    file_output::FileOutput,
    host_metrics,
    output_stream::{ClassicOutputStream, OutputStream},
    owned::Owned,
    standard_streams::{StandardError, StandardInput},
    tool_boundary::Arguments,
    vector,
};
pub use crate::tool_arguments::{
    DriverMode, EmitMode, has_arg, has_help_arg, is_benign_driver_flag, is_debug_info_flag,
    is_optimization_flag, starts_with,
};
pub use crate::tool_io::RunNotImplementedBatchMode as run_not_implemented_batch_mode;
use crate::{failure::Failure, parser_entry::copy_preprocessor_options};
use analyzer_h::AnalysisMode;
use host_environment_h::{
    StandardIncludes, configure_target_environment, select_standard_includes,
};
use lowir_program_h::Program;
use lowir_text_writer_h::write_program_file;
use lowir_validator_h::{Diagnostic, describe, validate_constructed_program};
use optimizer_h::{OptimizerOptions, OptimizerStats, optimize_program, parse_inline_limit};
use preprocessor_h::{ExtensionWarnings, PreprocessorOptions, SourceLexOptions};
use program_lowering_h::LoweringCounters;
use semantic_unit_h::SemanticGraph;
use target_h::{Target, host_target, parse_target};
use toolchain_cpp::{
    DriverGraph, DriverLoweringFlags, DriverSource, cppgm_parser, with_driver_lowir,
    with_driver_source,
};
use toolchain_h::{
    CEnvironment, FloatContract, SourceExceptions, c_environment_option, configure_c_environment,
    configure_source_language, debug_info_request, debug_type_request, diagnostic_option,
    sse_option,
};
pub struct DriverInvocation {
    pub mode: DriverMode,
    pub query_index: usize,
}
impl Default for DriverInvocation {
    fn default() -> Self {
        Self::new()
    }
}

impl DriverInvocation {
    pub fn new() -> Self {
        Self {
            mode: DriverMode::Link,
            query_index: 0,
        }
    }
}
pub fn collect_args(argv: &Arguments<'_>) -> Result<Vec<ByteString>, Failure> {
    let mut args = Vec::new();
    for i in 1..argv.argc() {
        vector::push(
            &mut args,
            ByteString::from_bytes(argv.get(i as usize).to_bytes())?,
        )?;
    }
    Ok(args)
}
pub fn ends_with(value: &[u8], suffix: &[u8]) -> bool {
    value.len() >= suffix.len() && &value[value.len() - suffix.len()..] == suffix
}
pub fn is_query_driver_flag(arg: &[u8]) -> Result<bool, crate::compat::byte_string::StringError> {
    Ok(arg == b"--version"
        || arg == b"-v"
        || arg == b"-dumpmachine"
        || arg == b"-dumpversion"
        || arg == b"-print-search-dirs"
        || starts_with(
            arg,
            ByteString::from_bytes(b"-print-file-name=")?.as_bytes(),
        ))
}
pub fn missing_option_argument(option: &[u8], expected: &[u8]) -> Result<Failure, Failure> {
    crate::tool_arguments::missing_option_argument(option, expected, Failure::invocation)
}
pub fn consume_required_option_argument(
    args: &[ByteString],
    i: &mut usize,
    option: &[u8],
    expected: &[u8],
) -> Result<(), Failure> {
    crate::tool_arguments::consume_required_option_argument(
        args,
        i,
        option,
        expected,
        Failure::invocation,
    )
}
pub fn consume_joined_or_separate_option(
    args: &[ByteString],
    i: &mut usize,
    option: &[u8],
    expected: &[u8],
) -> Result<bool, Failure> {
    crate::tool_arguments::consume_joined_or_separate_option(
        args,
        i,
        option,
        expected,
        Failure::invocation,
    )
}
pub fn consume_emit_flag(
    args: &mut Vec<ByteString>,
    flag: &[u8],
    value: EmitMode,
    out: &mut EmitMode,
) -> Result<(), Failure> {
    crate::tool_arguments::consume_emit_flag(args, flag, value, out, Failure::invocation)
}
pub fn parse_emit_mode(args: &mut Vec<ByteString>) -> Result<EmitMode, Failure> {
    crate::tool_arguments::parse_emit_mode(args, Failure::invocation)
}
// Reverse owning fields retain C++ reverse-member destruction.
pub struct SourceOutputInvocation {
    pub source_lex: SourceLexOptions,
    pub ms_anonymous_structs: bool,
    pub warn_system_headers: bool,
    pub extension_warnings: ExtensionWarnings,
    pub optimize_size: bool,
    pub debug_optimization: bool,
    pub debug_types: bool,
    pub debug_info: bool,
    pub debug_level: bool,
    pub optimizer: OptimizerOptions,
    pub wasm_atomics_explicit: bool,
    pub wasm_atomics: bool,
    pub command_line: ByteString,
    pub system_include_paths: Vec<ByteString>,
    pub embed_paths: Vec<ByteString>,
    pub quote_include_paths: Vec<ByteString>,
    pub include_paths: Vec<ByteString>,
    pub rtti: bool,
    pub exceptions: SourceExceptions,
    pub c_environment: CEnvironment,
    pub float_contract: FloatContract,
    pub strict_aliasing: bool,
    pub zero_automatic_variables: bool,
    pub pie_level: u8,
    pub pic_level: u8,
    pub sse_level: u8,
    pub popcnt_explicit: bool,
    pub popcnt: bool,
    pub plain_char_unsigned: Option<bool>,
    pub gcc_install_dir: ByteString,
    pub includes: StandardIncludes,
    pub short_wchar: bool,
    pub hosted: bool,
    pub inputs: Vec<ByteString>,
    pub resource_directory: ByteString,
    pub sysroot: ByteString,
    pub language: ByteString,
    pub standard: ByteString,
    pub outfile: ByteString,
    pub target: Target,
}
impl SourceOutputInvocation {
    fn new() -> Self {
        Self {
            target: host_target(),
            outfile: ByteString::new(),
            standard: ByteString::new(),
            language: ByteString::new(),
            sysroot: ByteString::new(),
            resource_directory: ByteString::new(),
            inputs: Vec::new(),
            hosted: false,
            includes: StandardIncludes::All,
            short_wchar: false,
            extension_warnings: ExtensionWarnings::Disabled,
            warn_system_headers: false,
            gcc_install_dir: ByteString::new(),
            plain_char_unsigned: None,
            popcnt: false,
            popcnt_explicit: false,
            sse_level: 0,
            pic_level: 0,
            pie_level: 0,
            strict_aliasing: true,
            zero_automatic_variables: false,
            exceptions: SourceExceptions::Default,
            c_environment: CEnvironment::TargetDefault,
            float_contract: FloatContract::Off,
            rtti: true,
            include_paths: Vec::new(),
            quote_include_paths: Vec::new(),
            embed_paths: Vec::new(),
            source_lex: SourceLexOptions::default(),
            ms_anonymous_structs: false,
            system_include_paths: Vec::new(),
            command_line: ByteString::new(),
            wasm_atomics: true,
            wasm_atomics_explicit: false,
            optimizer: OptimizerOptions::default(),
            debug_level: false,
            debug_info: false,
            debug_types: false,
            debug_optimization: false,
            optimize_size: false,
        }
    }
}
pub fn optimization_level(arg: &ByteString) -> Result<i32, Failure> {
    if !starts_with(arg.as_bytes(), b"-O") {
        return Ok(-1);
    }
    let level = ByteString::from_bytes(&arg.as_bytes()[2..])?;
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
            return Err(Failure::invocation(
                ByteString::concat(b"unsupported option: ", arg.as_bytes())?.as_bytes(),
            )?);
        }
    }
    Ok(if level.len() > 1 || level.as_bytes()[0] > b'3' {
        3
    } else {
        (level.as_bytes()[0] - b'0') as i32
    })
}
pub fn parse_source_output_invocation(
    args: &[ByteString],
    allow_lowir_options: bool,
) -> Result<SourceOutputInvocation, Failure> {
    let mut merge_functions = None;
    let mut explicit_outfile = false;
    let mut forced_includes = ByteString::new();
    let mut invocation = SourceOutputInvocation::new();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_bytes();
        if a == b"--target" || starts_with(a, b"--target=") {
            let mut target = ByteString::new();
            if a == b"--target" {
                consume_required_option_argument(args, &mut i, b"--target", b"target")?;
                target.assign(args[i].as_bytes())?;
            } else {
                target.move_assign(ByteString::from_bytes(&a[9..])?);
            }
            if !parse_target(&target, &mut invocation.target)? {
                return Err(Failure::invocation(
                    ByteString::concat(b"unsupported target: ", target.as_bytes())?.as_bytes(),
                )?);
            }
            i += 1;
            continue;
        }
        if a == b"-o" {
            consume_required_option_argument(args, &mut i, b"-o", b"output file")?;
            invocation.outfile.assign(args[i].as_bytes())?;
            explicit_outfile = true;
            i += 1;
            continue;
        }
        if parse_source_option(args, &mut i, &mut invocation, allow_lowir_options)? {
            continue;
        }
        if parse_source_preprocessing_option(args, &mut i, &mut invocation, &mut forced_includes)? {
            continue;
        }
        if allow_lowir_options && is_optimization_flag(args[i].as_bytes()) {
            invocation.optimizer.level = optimization_level(&args[i])?;
            invocation.optimize_size = args[i].as_bytes() == b"-Os" || args[i].as_bytes() == b"-Oz";
            invocation.optimizer.minimize_size = args[i].as_bytes() == b"-Oz";
            invocation.debug_optimization = args[i].as_bytes() == b"-Og";
            i += 1;
            continue;
        }
        if allow_lowir_options && matches!(a, b"-fmerge-functions" | b"-fno-merge-functions") {
            merge_functions = Some(a == b"-fmerge-functions");
            i += 1;
            continue;
        }
        if args[i].as_bytes() == b"-fno-inline" || args[i].as_bytes() == b"-finline" {
            invocation.optimizer.optional_inlining = args[i].as_bytes() == b"-finline";
            i += 1;
            continue;
        }
        if allow_lowir_options && args[i].as_bytes() == b"--inline-limit" {
            consume_required_option_argument(args, &mut i, b"--inline-limit", b"limit")?;
            if !parse_inline_limit(&args[i], &mut invocation.optimizer.limits)? {
                return Err(Failure::invocation(
                    ByteString::concat(b"invalid --inline-limit: ", args[i].as_bytes())?.as_bytes(),
                )?);
            }
            i += 1;
            continue;
        }
        if allow_lowir_options && is_debug_info_flag(args[i].as_bytes()) {
            invocation.debug_level = true;
            let request = debug_info_request(&args[i]);
            if request >= 0 {
                invocation.debug_info = request != 0;
                invocation.debug_types = debug_type_request(&args[i]) != 0;
            }
            i += 1;
            continue;
        }
        if allow_lowir_options
            && (args[i].as_bytes() == b"--witness" || args[i].as_bytes() == b"--witness-debug")
        {
            let option = args[i].as_bytes();
            consume_required_option_argument(args, &mut i, option, b"output file")?;
            i += 1;
            continue;
        }
        if args[i].as_bytes() == b"-c"
            || args[i].as_bytes() == b"-E"
            || is_query_driver_flag(args[i].as_bytes())?
        {
            return Err(Failure::invocation(b"invalid usage")?);
        }
        if starts_with(args[i].as_bytes(), b"-") {
            return Err(Failure::invocation(
                ByteString::concat(b"unsupported option in emit mode: ", args[i].as_bytes())?
                    .as_bytes(),
            )?);
        }
        vector::push_string_copy(&mut invocation.inputs, &args[i])?;
        i += 1;
    }
    if !explicit_outfile || invocation.inputs.is_empty() {
        return Err(Failure::invocation(b"invalid usage")?);
    }
    invocation.command_line.append(forced_includes.as_bytes())?;
    if !invocation.popcnt_explicit {
        invocation.popcnt = invocation.sse_level >= 4;
    }
    if invocation.optimizer.level > 0 {
        invocation
            .command_line
            .insert_prefix(b"#define __OPTIMIZE__ 1\n")?;
    }
    if invocation.optimizer.level == 0 || !invocation.optimizer.optional_inlining {
        invocation
            .command_line
            .insert_prefix(b"#define __NO_INLINE__ 1\n")?;
    }
    if invocation.optimize_size {
        invocation
            .command_line
            .insert_prefix(b"#define __OPTIMIZE_SIZE__ 1\n")?;
    }
    if target_model_h::is_darwin(invocation.target) && invocation.pic_level == 0 {
        invocation.pic_level = 2;
    }
    if invocation.pic_level != 0 {
        let digit = [b'0' + invocation.pic_level];
        let mut text = ByteString::concat(b"#define __PIC__ ", &digit)?;
        text.append(b"\n#define __pic__ ")?;
        text.append(&digit)?;
        text.append(b"\n")?;
        invocation.command_line.insert_prefix(text.as_bytes())?;
    }
    if invocation.pie_level != 0 {
        let digit = [b'0' + invocation.pie_level];
        let mut text = ByteString::concat(b"#define __PIE__ ", &digit)?;
        text.append(b"\n#define __pie__ ")?;
        text.append(&digit)?;
        text.append(b"\n")?;
        invocation.command_line.insert_prefix(text.as_bytes())?;
    }
    if invocation.debug_optimization && invocation.debug_types {
        invocation.optimizer.level = 0;
    }
    invocation
        .optimizer
        .configure_function_merging(merge_functions);
    Ok(invocation)
}

fn parse_source_preprocessing_option(
    args: &[ByteString],
    i: &mut usize,
    invocation: &mut SourceOutputInvocation,
    forced_includes: &mut ByteString,
) -> Result<bool, Failure> {
    let a = args[*i].as_bytes();
    let option = *i;
    if select_standard_includes(&args[*i], &mut invocation.includes) {
        *i += 1;
        return Ok(true);
    }
    if starts_with(a, ByteString::from_bytes(b"--gcc-install-dir=")?.as_bytes()) {
        invocation
            .gcc_install_dir
            .move_assign(ByteString::from_bytes(&a[18..])?);
        *i += 1;
        return Ok(true);
    }
    if a == b"-include" {
        consume_required_option_argument(args, i, b"-include", b"file")?;
        let mut text = ByteString::concat(b"#include \"", args[*i].as_bytes())?;
        text.append(b"\"\n")?;
        forced_includes.append(text.as_bytes())?;
        *i += 1;
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-I", b"path")? {
        // The const vector operand makes this conditional a const string
        // prvalue: construct it before push_back's separate element copy.
        let path = ByteString::from_bytes(if *i == option {
            &args[*i].as_bytes()[2..]
        } else {
            args[*i].as_bytes()
        })?;
        vector::push_string_copy(&mut invocation.include_paths, &path)?;
        *i += 1;
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-iquote", b"path")? {
        let path = ByteString::from_bytes(if *i == option {
            &args[*i].as_bytes()[7..]
        } else {
            args[*i].as_bytes()
        })?;
        vector::push_string_copy(&mut invocation.quote_include_paths, &path)?;
        *i += 1;
        return Ok(true);
    }
    if toolchain_h::embed_directory_option(&args[*i], Some(&mut invocation.embed_paths))? {
        *i += 1;
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-isystem", b"path")? {
        let path = ByteString::from_bytes(if *i == option {
            &args[*i].as_bytes()[8..]
        } else {
            args[*i].as_bytes()
        })?;
        vector::push_string_copy(&mut invocation.system_include_paths, &path)?;
        *i += 1;
        return Ok(true);
    }
    if consume_joined_or_separate_option(
        args,
        i,
        b"-D",
        ByteString::from_bytes(b"macro definition")?.as_bytes(),
    )? {
        let value = ByteString::from_bytes(if *i == option {
            &args[*i].as_bytes()[2..]
        } else {
            args[*i].as_bytes()
        })?;
        toolchain_cpp::append_macro_define(&mut invocation.command_line, &value)?;
        *i += 1;
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-U", b"macro name")? {
        // The conditional has const prvalue type; literal + string takes
        // the const-reference overload, retaining a separate result owner.
        let value = ByteString::from_bytes(if *i == option {
            &args[*i].as_bytes()[2..]
        } else {
            args[*i].as_bytes()
        })?;
        toolchain_cpp::append_macro_undefine(&mut invocation.command_line, &value)?;
        *i += 1;
        return Ok(true);
    }

    Ok(false)
}

fn parse_source_option(
    args: &[ByteString],
    i: &mut usize,
    invocation: &mut SourceOutputInvocation,
    allow_lowir_options: bool,
) -> Result<bool, Failure> {
    let a = args[*i].as_bytes();
    if a == b"-x" {
        consume_required_option_argument(args, i, b"-x", b"language")?;
        invocation.language.assign(args[*i].as_bytes())?;
        if !matches!(invocation.language.as_bytes(), b"c" | b"c++") {
            return Err(Failure::invocation(
                ByteString::concat(b"unsupported language: ", invocation.language.as_bytes())?
                    .as_bytes(),
            )?);
        }
        *i += 1;
        return Ok(true);
    }
    if a == b"-std" || starts_with(a, b"-std=") {
        if a == b"-std" {
            consume_required_option_argument(
                args,
                i,
                b"-std",
                ByteString::from_bytes(b"language standard")?.as_bytes(),
            )?;
            invocation.standard.assign(args[*i].as_bytes())?;
        } else {
            invocation
                .standard
                .move_assign(ByteString::from_bytes(&a[5..])?);
        }
        *i += 1;
        return Ok(true);
    }
    if diagnostic_option(
        &args[*i],
        &mut invocation.extension_warnings,
        &mut invocation.warn_system_headers,
        None,
    ) || toolchain_h::source_lex_option(&args[*i], &mut invocation.source_lex)
    {
        *i += 1;
        return Ok(true);
    }
    if c_environment_option(&args[*i], &mut invocation.c_environment)
        || toolchain_h::ms_anonymous_structs_option(&args[*i], &mut invocation.ms_anonymous_structs)
    {
        *i += 1;
        return Ok(true);
    }
    if a == b"-matomics" || a == b"-mno-atomics" {
        invocation.wasm_atomics = a == b"-matomics";
        invocation.wasm_atomics_explicit = true;
        *i += 1;
        return Ok(true);
    }
    if a == b"--hosted" {
        invocation.hosted = true;
        *i += 1;
        return Ok(true);
    }
    if a == b"--sysroot"
        || starts_with(a, b"--sysroot=")
        || a == b"-resource-dir"
        || starts_with(a, b"-resource-dir=")
    {
        let root = starts_with(a, b"--sysroot");
        let mut directory = ByteString::new();
        if let Some(equal) = a.iter().position(|&c| c == b'=') {
            directory.move_assign(ByteString::from_bytes(&a[equal + 1..])?);
        } else {
            consume_required_option_argument(args, i, a, b"directory")?;
            directory.assign(args[*i].as_bytes())?;
        }
        if directory.is_empty() {
            return Err(Failure::invocation(b"empty target directory")?);
        }
        if root {
            invocation.sysroot.assign(directory.as_bytes())?;
        } else {
            invocation.resource_directory.assign(directory.as_bytes())?;
        }
        *i += 1;
        return Ok(true);
    }
    if matches!(a, b"-fPIC" | b"-fpic" | b"-fPIE" | b"-fpie") {
        invocation.pic_level = if a == b"-fPIC" || a == b"-fPIE" { 2 } else { 1 };
        invocation.pie_level = if a == b"-fPIE" || a == b"-fpie" {
            invocation.pic_level
        } else {
            0
        };
        *i += 1;
        return Ok(true);
    }
    if matches!(a, b"-fno-PIC" | b"-fno-pic" | b"-fno-PIE" | b"-fno-pie") {
        invocation.pie_level = 0;
        invocation.pic_level = 0;
        *i += 1;
        return Ok(true);
    }
    if a == b"-fno-exceptions" || a == b"-fexceptions" {
        invocation.exceptions = if a == b"-fexceptions" {
            SourceExceptions::Enabled
        } else {
            SourceExceptions::Disabled
        };
        *i += 1;
        return Ok(true);
    }
    if a == b"-fno-rtti" || a == b"-frtti" {
        invocation.rtti = a == b"-frtti";
        *i += 1;
        return Ok(true);
    }
    if toolchain_h::trivial_auto_var_init_option(
        &args[*i],
        &mut invocation.zero_automatic_variables,
    ) {
        *i += 1;
        return Ok(true);
    }
    if a == b"-fno-strict-aliasing" || a == b"-fstrict-aliasing" {
        invocation.strict_aliasing = a == b"-fstrict-aliasing";
        *i += 1;
        return Ok(true);
    }
    if a == b"-mpopcnt" || a == b"-mno-popcnt" {
        invocation.popcnt = a == b"-mpopcnt";
        invocation.popcnt_explicit = true;
        *i += 1;
        return Ok(true);
    }
    if sse_option(&args[*i], &mut invocation.sse_level)? {
        *i += 1;
        return Ok(true);
    }
    if allow_lowir_options
        && (toolchain_h::float_contract_option(&args[*i], &mut invocation.float_contract)
            || toolchain_h::fixed_x18_option(&args[*i], None)?
            || a == b"-mgeneral-regs-only")
    {
        *i += 1;
        return Ok(true);
    }
    if a == b"-funsigned-char"
        || a == b"-fno-signed-char"
        || a == b"-fsigned-char"
        || a == b"-fno-unsigned-char"
    {
        invocation.plain_char_unsigned = Some(a == b"-funsigned-char" || a == b"-fno-signed-char");
        *i += 1;
        return Ok(true);
    }
    if a == b"-fshort-wchar" || a == b"-fno-short-wchar" {
        invocation.short_wchar = a == b"-fshort-wchar";
        *i += 1;
        return Ok(true);
    }

    Ok(false)
}

pub fn consume_preprocess_option(args: &[ByteString], i: &mut usize) -> Result<bool, Failure> {
    if consume_joined_or_separate_option(
        args,
        i,
        b"-D",
        ByteString::from_bytes(b"macro definition")?.as_bytes(),
    )? {
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-U", b"macro name")? {
        return Ok(true);
    }
    if args[*i].as_bytes() == b"-include" {
        consume_required_option_argument(args, i, b"-include", b"file")?;
        return Ok(true);
    }
    if args[*i].as_bytes() == b"-nostdinc"
        || args[*i].as_bytes() == b"-nostdinc++"
        || starts_with(
            args[*i].as_bytes(),
            ByteString::from_bytes(b"--gcc-install-dir=")?.as_bytes(),
        )
    {
        return Ok(true);
    }
    if args[*i].as_bytes() == b"-x" {
        consume_required_option_argument(args, i, b"-x", b"language")?;
        return Ok(true);
    }
    Ok(false)
}
pub fn consume_search_option(args: &[ByteString], i: &mut usize) -> Result<bool, Failure> {
    if toolchain_h::embed_directory_option(&args[*i], None)? {
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-I", b"path")? {
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-isystem", b"path")?
        || consume_joined_or_separate_option(args, i, b"-iquote", b"path")?
    {
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-L", b"path")? {
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-l", b"library name")? {
        return Ok(true);
    }
    Ok(false)
}
pub fn consume_dependency_option(args: &[ByteString], i: &mut usize) -> Result<bool, Failure> {
    if matches!(
        args[*i].as_bytes(),
        b"-M" | b"-MM" | b"-MMD" | b"-MD" | b"-MP"
    ) {
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-MF", b"depfile path")? {
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-MT", b"target")? {
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-MQ", b"target")? {
        return Ok(true);
    }
    Ok(false)
}
pub fn consume_toolchain_option(args: &[ByteString], i: &mut usize) -> Result<bool, Failure> {
    if args[*i].as_bytes() == b"-trigraphs" || args[*i].as_bytes() == b"--trigraphs" {
        return Ok(true);
    }
    let mut link_options = backend_options_h::WasmLinkOptions::default();
    if wasm_link_options_h::parse_wasm_link_option(args, i, &mut link_options)? {
        return Ok(true);
    }
    if host_link_h::parse_host_link_option(args, i, 0, None)? {
        return Ok(true);
    }
    let arg = args[*i].as_bytes();
    if arg == b"--sysroot" || arg == b"-resource-dir" {
        consume_required_option_argument(args, i, arg, b"directory")?;
        return Ok(true);
    }
    if starts_with(arg, b"--sysroot=")
        || starts_with(arg, b"-resource-dir=")
        || matches!(
            arg,
            b"-nostdlib" | b"-nodefaultlibs" | b"-nostartfiles" | b"-matomics" | b"-mno-atomics"
        )
    {
        return Ok(true);
    }
    if arg == b"--export" {
        consume_required_option_argument(args, i, b"--export", b"export name")?;
        return Ok(true);
    }
    if starts_with(arg, b"--export=") {
        if arg.len() == 9 {
            return Err(Failure::invocation(b"missing export name")?);
        }
        return Ok(true);
    }
    if is_debug_info_flag(args[*i].as_bytes()) {
        return Ok(true);
    }
    if is_optimization_flag(args[*i].as_bytes()) {
        return Ok(true);
    }
    if args[*i].as_bytes() == b"--inline-limit" {
        consume_required_option_argument(args, i, b"--inline-limit", b"limit")?;
        return Ok(true);
    }
    if args[*i].as_bytes() == b"--target" {
        consume_required_option_argument(args, i, b"--target", b"target")?;
        return Ok(true);
    }
    if starts_with(args[*i].as_bytes(), b"--target=") {
        if args[*i].len() == b"--target=".len() {
            return Err(missing_option_argument(b"--target", b"target")?);
        }
        return Ok(true);
    }
    if args[*i].as_bytes() == b"-std" {
        consume_required_option_argument(
            args,
            i,
            b"-std",
            ByteString::from_bytes(b"language standard")?.as_bytes(),
        )?;
        return Ok(true);
    }
    if args[*i].as_bytes() == b"-stdlib" {
        consume_required_option_argument(
            args,
            i,
            b"-stdlib",
            ByteString::from_bytes(b"standard library name")?.as_bytes(),
        )?;
        return Ok(true);
    }
    if starts_with(args[*i].as_bytes(), b"-stdlib=") {
        return Ok(true);
    }
    if args[*i].as_bytes() == b"-pthread" {
        return Ok(true);
    }
    Ok(false)
}
pub fn parse_driver_invocation(args: &[ByteString]) -> Result<DriverInvocation, Failure> {
    if args.is_empty() {
        return Err(Failure::invocation(b"invalid usage")?);
    }
    let mut invocation = DriverInvocation::new();
    let first = usize::from(args.len() == 2 && args[0].as_bytes() == b"-fintegrated-as");
    if is_query_driver_flag(args[first].as_bytes())? {
        if args.len() != 1
            && first == 0
            && !(args.len() == 2 && args[1].as_bytes() == b"-fintegrated-as")
        {
            return Err(Failure::invocation(
                b"query flag must be used as a direct invocation",
            )?);
        }
        invocation.mode = DriverMode::Query;
        invocation.query_index = first;
        return Ok(invocation);
    }
    let mut compile_only = false;
    let mut preprocess_only = false;
    let mut explicit_outfile = false;
    let mut lto = false;
    let mut inputs = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if is_query_driver_flag(args[i].as_bytes())? {
            return Err(Failure::invocation(
                b"query flag must be used as a direct invocation",
            )?);
        }
        if matches!(args[i].as_bytes(), b"-c" | b"-S") {
            compile_only = true;
            i += 1;
            continue;
        }
        if matches!(
            args[i].as_bytes(),
            b"-emit-lowir" | b"-fno-lowir-passes" | b"-flowir-passes"
        ) {
            i += 1;
            continue;
        }
        if args[i].as_bytes() == b"--stats"
            || args[i].as_bytes() == b"--stats-functions"
            || starts_with(args[i].as_bytes(), b"--verify-passes")
        {
            i += 1;
            continue;
        }
        if matches!(args[i].as_bytes(), b"-dM" | b"-H" | b"-P" | b"-C") {
            i += 1;
            continue;
        }
        if args[i].as_bytes() == b"-E" {
            preprocess_only = true;
            i += 1;
            continue;
        }
        if args[i].as_bytes() == b"-o" {
            consume_required_option_argument(args, &mut i, b"-o", b"output file")?;
            explicit_outfile = true;
            i += 1;
            continue;
        }
        if matches!(args[i].as_bytes(), b"-flto=full" | b"-flto" | b"-fno-lto") {
            lto = args[i].as_bytes() != b"-fno-lto";
            i += 1;
            continue;
        }
        if consume_preprocess_option(args, &mut i)?
            || consume_search_option(args, &mut i)?
            || consume_dependency_option(args, &mut i)?
            || consume_toolchain_option(args, &mut i)?
            || is_benign_driver_flag(args[i].as_bytes())
        {
            i += 1;
            continue;
        }
        if args[i].as_bytes() != b"-" && starts_with(args[i].as_bytes(), b"-") {
            let message = ByteString::concat(b"unsupported driver option: ", args[i].as_bytes())?;
            return Err(Failure::invocation(message.as_bytes())?);
        }
        vector::push_string_copy(&mut inputs, &args[i])?;
        i += 1;
    }
    if compile_only && preprocess_only {
        return Err(Failure::invocation(b"cannot combine -c and -E")?);
    }
    if inputs.is_empty() {
        return Err(Failure::invocation(b"invalid usage")?);
    }
    if (preprocess_only || (compile_only && !lto)) && explicit_outfile && inputs.len() != 1 {
        return Err(Failure::invocation(
            b"cannot specify -o when generating multiple output files",
        )?);
    }
    invocation.mode = if preprocess_only {
        DriverMode::Preprocess
    } else if compile_only {
        DriverMode::Compile
    } else {
        DriverMode::Link
    };
    Ok(invocation)
}
pub fn source_preprocessor_options() -> Result<PreprocessorOptions, Failure> {
    let mut options = PreprocessorOptions::new();
    let stamp = crate::compat::host_time::local_stamp()?;
    let mut date = ByteString::from_bytes(&stamp.as_bytes()[4..11])?;
    let year = ByteString::from_bytes(&stamp.as_bytes()[20..24])?;
    date.append(year.as_bytes())?;
    options.date = date;
    options.time = ByteString::from_bytes(&stamp.as_bytes()[11..19])?;
    options.author.assign(b"Vish Abrams")?;
    options.literals = number_literal_h::NumberDialect::Gnu;
    Ok(options)
}
fn add_host_environment(
    options: &mut PreprocessorOptions,
    invocation: &SourceOutputInvocation,
) -> Result<(), Failure> {
    let mut error = ByteString::new();
    if !host_environment_h::add_host_environment(
        options,
        invocation.target,
        invocation.includes,
        &invocation.gcc_install_dir,
        &mut error,
    )? {
        return Err(Failure::invocation(error.as_bytes())?);
    }
    Ok(())
}

pub fn source_preprocessor_options_invocation(
    invocation: &SourceOutputInvocation,
    base: &PreprocessorOptions,
    inferred_c: bool,
) -> Result<PreprocessorOptions, Failure> {
    let mut options = copy_preprocessor_options(base)?;
    options.include_paths = vector::copy_strings(&invocation.include_paths)?;
    options.quote_include_paths = vector::copy_strings(&invocation.quote_include_paths)?;
    options.embed_paths = vector::copy_strings(&invocation.embed_paths)?;
    options.system_include_paths = vector::copy_strings(&invocation.system_include_paths)?;
    options
        .command_line
        .assign(invocation.command_line.as_bytes())?;
    options.extension_warnings = invocation.extension_warnings;
    options.warn_system_headers = invocation.warn_system_headers;
    options.source_lex = invocation.source_lex;
    options.ms_anonymous_structs = invocation.ms_anonymous_structs;
    options.c_contract_by_default = invocation.float_contract == FloatContract::Scoped;
    configure_source_language(
        &invocation.language,
        &invocation.standard,
        invocation.exceptions,
        &mut options,
        inferred_c,
    )?;
    configure_c_environment(&mut options, invocation.target, invocation.c_environment)?;
    options.plain_char_unsigned = invocation
        .plain_char_unsigned
        .unwrap_or(invocation.target == Target::AArch64Linux);
    options.short_wchar = invocation.short_wchar;
    options.popcnt = invocation.popcnt;
    options.modes.rtti = invocation.rtti;
    options.sse_level = invocation.sse_level;
    if invocation.hosted {
        add_host_environment(&mut options, invocation)?;
    }
    configure_target_environment(&mut options, invocation.target, invocation.wasm_atomics)?;
    if !target_model_h::is_wasm(invocation.target)
        && invocation.wasm_atomics_explicit
        && invocation.wasm_atomics
    {
        return Err(Failure::invocation(b"-matomics requires a Wasm target")?);
    }
    if target_model_h::is_wasm(invocation.target) {
        wasm_environment_h::add_wasm_headers(
            &mut options,
            &invocation.sysroot,
            &invocation.resource_directory,
            invocation.includes,
        )?;
    } else if target_model_h::is_aarch64(invocation.target) {
        aarch64_environment_h::add_aarch64_headers(
            &mut options,
            &invocation.sysroot,
            &invocation.resource_directory,
            invocation.includes,
        )?;
    } else if !invocation.sysroot.is_empty() || !invocation.resource_directory.is_empty() {
        return Err(Failure::invocation(
            b"target header directories currently require a Wasm target",
        )?);
    }
    if !options.quote_include_paths.is_empty() {
        host_environment_h::prune_include_paths(&mut options)?;
    }
    Ok(options)
}

struct SourcePreprocessors<'a> {
    alternate_: Option<Owned<PreprocessorOptions>>,
    first_: PreprocessorOptions,
    base_: PreprocessorOptions,
    first_c_: bool,
    infer_language_: bool,
    invocation_: &'a SourceOutputInvocation,
}

impl<'a> SourcePreprocessors<'a> {
    fn new(invocation: &'a SourceOutputInvocation) -> Result<Self, Failure> {
        let infer_language = invocation.language.is_empty() && invocation.standard.is_empty();
        let first_c = infer_language && toolchain_h::c_source_filename(&invocation.inputs[0]);
        let base = source_preprocessor_options()?;
        let first = source_preprocessor_options_invocation(invocation, &base, first_c)?;
        Ok(Self {
            invocation_: invocation,
            infer_language_: infer_language,
            first_c_: first_c,
            base_: base,
            first_: first,
            alternate_: None,
        })
    }

    fn for_input(&mut self, path: &ByteString) -> Result<&PreprocessorOptions, Failure> {
        let inferred_c = self.infer_language_ && toolchain_h::c_source_filename(path);
        if inferred_c == self.first_c_ {
            return Ok(&self.first_);
        }
        if self.alternate_.is_none() {
            self.alternate_ = Some(Owned::try_new_with(|| {
                source_preprocessor_options_invocation(self.invocation_, &self.base_, inferred_c)
            })?);
        }
        Ok(self.alternate_.as_ref().unwrap().get())
    }
}
pub fn milliseconds_since(start: i64) -> f64 {
    (host_metrics::steady_now() - start) as f64 / 1_000_000.0
}
pub fn run_emit_ast_mode(
    mut args: Vec<ByteString>,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, Failure> {
    let mut stats = false;
    for i in 0..args.len() {
        if args[i].as_bytes() == b"--stats" {
            stats = true;
            args.remove(i);
            break;
        }
    }
    let invocation = parse_source_output_invocation(&args, false)?;
    let mut preprocessors = SourcePreprocessors::new(&invocation)?;
    let mut file = FileOutput::open(&invocation.outfile)?;
    let state = if file.is_open() { 0 } else { 4 };
    let mut out = ClassicOutputStream::with_state(&mut file, state);
    out.insert_size(invocation.inputs.len());
    out.insert_bytes(b" translation units\n");
    for i in 0..invocation.inputs.len() {
        let result = (|| -> Result<i32, Failure> {
            let parse_start = host_metrics::steady_now();
            let options = preprocessors.for_input(&invocation.inputs[i])?;
            with_driver_source(options, &invocation.inputs[i], true, |unit| {
                if !unit.parsed() {
                    error_line(unit.error().as_bytes(), cout, cerr);
                    if stats {
                        report_ast_stats(
                            &invocation.inputs[i],
                            &unit,
                            milliseconds_since(parse_start),
                            0.0,
                            cout,
                            cerr,
                        );
                    }
                    return Ok(1);
                }
                let parse_ms = milliseconds_since(parse_start);
                let print_start = host_metrics::steady_now();
                out.insert_bytes(b"start translation unit ");
                out.insert_size(i + 1);
                out.insert_bytes(b"\n");
                unit.print_ast(&mut out)?;
                out.insert_bytes(b"end translation unit\n");
                if stats {
                    report_ast_stats(
                        &invocation.inputs[i],
                        &unit,
                        parse_ms,
                        milliseconds_since(print_start),
                        cout,
                        cerr,
                    );
                }
                Ok(0)
            })
        })();
        match result {
            Err(e @ Failure::Preprocess(_)) => {
                path_error(&invocation.inputs[i], &e, cout, cerr);
                return Ok(1);
            }
            Ok(0) => {}
            other => return other,
        }
    }
    out.flush();
    Ok(if out.rdstate() & 5 == 0 { 0 } else { 1 })
}
pub fn consume_stats_flag(args: &mut Vec<ByteString>) -> bool {
    for i in 0..args.len() {
        if args[i].as_bytes() == b"--stats" {
            args.remove(i);
            return true;
        }
    }
    false
}
pub fn run_emit_types_mode(
    args: Vec<ByteString>,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, Failure> {
    run_emit_analyzed_mode(args, false, cout, cerr)
}

pub fn run_emit_semantics_mode(
    args: Vec<ByteString>,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, Failure> {
    run_emit_analyzed_mode(args, true, cout, cerr)
}

fn run_emit_analyzed_mode(
    mut args: Vec<ByteString>,
    semantics: bool,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, Failure> {
    let stats = consume_stats_flag(&mut args);
    let invocation = parse_source_output_invocation(&args, false)?;
    let mut preprocessors = SourcePreprocessors::new(&invocation)?;
    let mut file = FileOutput::open(&invocation.outfile)?;
    let state = if file.is_open() { 0 } else { 4 };
    let mut out = ClassicOutputStream::with_state(&mut file, state);
    out.insert_size(invocation.inputs.len());
    out.insert_bytes(b" translation units\n");
    for i in 0..invocation.inputs.len() {
        let result = (|| -> Result<i32, Failure> {
            let parse_start = host_metrics::steady_now();
            let options = preprocessors.for_input(&invocation.inputs[i])?;
            with_driver_source(options, &invocation.inputs[i], false, |unit| {
                if !unit.parsed() {
                    error_line(unit.error().as_bytes(), cout, cerr);
                    return Ok(1);
                }
                let parse_ms = milliseconds_since(parse_start);
                let analyze_start = host_metrics::steady_now();
                unit.with_graph(|mut graph| {
                    let mode = if semantics {
                        AnalysisMode::Semantics
                    } else {
                        AnalysisMode::Types
                    };
                    let result = graph.with_analyzer(mode, |analyzer| analyzer.analyze());
                    match result {
                        Err(Failure::Semantic(e)) => {
                            let text = unit.describe(e.location(), e.base.what())?;
                            error_line(text.as_bytes(), cout, cerr);
                            return Ok(1);
                        }
                        Err(Failure::Internal(e)) => return Err(unit.locate(&e)?.into()),
                        other => other?,
                    }
                    let analyze_ms = milliseconds_since(analyze_start);
                    let print_start = host_metrics::steady_now();
                    out.insert_bytes(b"start translation unit ");
                    out.insert_size(i + 1);
                    out.insert_bytes(b"\n");
                    graph.print(semantics, &mut out)?;
                    out.insert_bytes(b"end translation unit\n");
                    if stats {
                        report_types_stats(
                            &invocation.inputs[i],
                            &unit,
                            &graph,
                            (parse_ms, analyze_ms, milliseconds_since(print_start)),
                            (cout, cerr),
                        );
                        if semantics {
                            report_semantics_stats(
                                &invocation.inputs[i],
                                graph.graph(),
                                cout,
                                cerr,
                            );
                        }
                    }
                    Ok(0)
                })
            })
        })();
        match result {
            Err(e @ Failure::Preprocess(_)) => {
                path_error(&invocation.inputs[i], &e, cout, cerr);
                return Ok(1);
            }
            Ok(0) => {}
            other => return other,
        }
    }
    out.flush();
    Ok(if out.rdstate() & 5 == 0 { 0 } else { 1 })
}
pub fn consume_flag(args: &mut Vec<ByteString>, flag: &[u8]) -> bool {
    for i in 0..args.len() {
        if args[i].as_bytes() == flag {
            args.remove(i);
            return true;
        }
    }
    false
}
pub fn run_emit_lowir_mode(
    mut args: Vec<ByteString>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, Failure> {
    let given = vector::copy_strings(&args)?;
    let stats = consume_stats_flag(&mut args);
    let validate = consume_flag(&mut args, b"--validate");
    let mut invocation = parse_source_output_invocation(&args, true)?;
    invocation.optimizer.configure_target(invocation.target);
    if invocation.debug_level && ends_with(invocation.outfile.as_bytes(), b".lowir") {
        return emit_debug_lowir(&given, validate, cin, cout, cerr);
    }
    invocation.hosted = true;
    let mut preprocessors = SourcePreprocessors::new(&invocation)?;
    let optimizing = invocation.optimizer.level > 0;
    with_driver_lowir(
        invocation.zero_automatic_variables,
        !validate && !optimizing,
        (cout, cerr),
        |lowering, (cout, cerr)| {
            lowering.configure(DriverLoweringFlags {
                macho_objects: target_model_h::is_darwin(invocation.target),
                optimizing: invocation.optimizer.level >= 2,
                strict_aliasing: invocation.strict_aliasing,
                popcnt: invocation.popcnt,
                debug_info: invocation.debug_info,
                debug_types: invocation.debug_types,
            });
            let mut front_ms = 0.0;
            let mut lower_ms = 0.0;
            for i in 0..invocation.inputs.len() {
                let result = (|| -> Result<i32, Failure> {
                    let front_start = host_metrics::steady_now();
                    let options = preprocessors.for_input(&invocation.inputs[i])?;
                    lowering.set_exceptions(options.modes.exceptions);
                    with_driver_source(options, &invocation.inputs[i], false, |unit| {
                        if !unit.parsed() {
                            error_line(unit.error().as_bytes(), cout, cerr);
                            return Ok(1);
                        }
                        unit.with_graph(|mut graph| {
                            graph.with_analyzer(AnalysisMode::Semantics, |analyzer| {
                                match analyzer.analyze() {
                                    Err(Failure::Semantic(e)) => {
                                        let text = unit.describe(e.location(), e.base.what())?;
                                        error_line(text.as_bytes(), cout, cerr);
                                        return Ok(1);
                                    }
                                    Err(Failure::Internal(e)) => {
                                        return Err(unit.locate(&e)?.into());
                                    }
                                    other => other?,
                                }
                                front_ms += milliseconds_since(front_start);
                                let lower_start = host_metrics::steady_now();
                                let lowered = analyzer.lower(lowering);
                                match lowered {
                                    Err(Failure::Lowering(e)) => {
                                        let text = unit.describe(e.location(), e.what())?;
                                        error_line(text.as_bytes(), cout, cerr);
                                        return Ok(1);
                                    }
                                    Err(Failure::Semantic(e)) => {
                                        let text = unit.describe(e.location(), e.base.what())?;
                                        error_line(text.as_bytes(), cout, cerr);
                                        return Ok(1);
                                    }
                                    Err(Failure::Internal(e)) => {
                                        return Err(unit.locate(&e)?.into());
                                    }
                                    other => other?,
                                }
                                {
                                    let graph = analyzer.graph();
                                    macro_rules! accumulate {
                                        ($field:ident) => {{
                                            let counters = lowering.counters();
                                            #[cfg(not(feature = "telemetry-off"))]
                                            counters.$field.set(
                                                counters
                                                    .$field
                                                    .get()
                                                    .wrapping_add(graph.$field.get()),
                                            );
                                            #[cfg(feature = "telemetry-off")]
                                            {
                                                let mut value = counters.$field.get();
                                                value.add_counter(graph.$field.as_ptr());
                                                counters.$field.set(value);
                                            }
                                        }};
                                    }
                                    accumulate!(override_steps);
                                    accumulate!(virtual_slots);
                                    accumulate!(specializations);
                                    accumulate!(instantiated_classes);
                                    accumulate!(instantiated_functions);
                                    accumulate!(instantiated_arguments);
                                    accumulate!(instantiated_variables);
                                    accumulate!(value_substitutions);
                                    accumulate!(partial_candidates);
                                    accumulate!(substitution_failures);
                                    #[cfg(not(feature = "telemetry-off"))]
                                    {
                                        let counters = lowering.counters();
                                        counters.limited_lookups.set(
                                            counters
                                                .limited_lookups
                                                .get()
                                                .wrapping_add(graph.names.limited_lookups()),
                                        );
                                    }
                                    #[cfg(feature = "telemetry-off")]
                                    {
                                        let value = graph.names.limited_lookups();
                                        let counters = lowering.counters();
                                        let mut merged = counters.limited_lookups.get();
                                        merged.add_counter(std::ptr::addr_of!(value));
                                        counters.limited_lookups.set(merged);
                                    }
                                    accumulate!(constant_evaluations);
                                    accumulate!(constant_steps);
                                    accumulate!(constant_call_builds);
                                    accumulate!(constant_call_reuses);
                                    accumulate!(function_order_builds);
                                    accumulate!(function_order_reuses);
                                    accumulate!(base_steps);
                                }
                                lower_ms += milliseconds_since(lower_start);
                                Ok(0)
                            })
                        })
                    })
                })();
                match result {
                    Err(e @ Failure::Preprocess(_)) => {
                        path_error(&invocation.inputs[i], &e, cout, cerr);
                        return Ok(std::ops::ControlFlow::Break(1));
                    }
                    Ok(0) => {}
                    Ok(status) => return Ok(std::ops::ControlFlow::Break(status)),
                    Err(e) => return Err(e),
                }
            }
            Ok(std::ops::ControlFlow::Continue((
                (cout, cerr),
                (front_ms, lower_ms),
            )))
        },
        |mut finished, (cout, cerr), (front_ms, lower_ms)| {
            if validate {
                let mut diagnostic = Diagnostic::default();
                if !validate_constructed_program(finished.program(), &mut diagnostic, true)? {
                    let m = ByteString::concat(
                        b"invalid LowIR: ",
                        describe(finished.program(), &diagnostic)?.as_bytes(),
                    )?;
                    return Err(internal_error_h::InternalError::from_string(
                        m.as_bytes(),
                        internal_error_h::InternalError::kNoLocation,
                    )?
                    .into());
                }
            }
            let mut optimizer_stats = OptimizerStats::default();
            if optimizing {
                optimize_program(
                    finished.edit_program(),
                    &invocation.optimizer,
                    Some(&mut optimizer_stats),
                )?;
                let mut diagnostic = Diagnostic::default();
                if validate
                    && !validate_constructed_program(finished.program(), &mut diagnostic, true)?
                {
                    let m = ByteString::concat(
                        b"optimized LowIR is invalid: ",
                        describe(finished.program(), &diagnostic)?.as_bytes(),
                    )?;
                    return Err(internal_error_h::InternalError::from_string(
                        m.as_bytes(),
                        internal_error_h::InternalError::kNoLocation,
                    )?
                    .into());
                }
            }
            let write_start = host_metrics::steady_now();
            let written = if validate || optimizing {
                write_program_file(finished.program(), &invocation.outfile)?
            } else {
                finished.write_definitions(&invocation.outfile)?
            };
            if !written {
                cerr.insert_bytes(cout, b"ERROR: cannot write ");
                cerr.insert_bytes(cout, invocation.outfile.as_bytes());
                cerr.endl(cout);
                return Ok(1);
            }
            if stats {
                report_lowir_stats(
                    finished.counters(),
                    finished.program(),
                    front_ms,
                    lower_ms,
                    milliseconds_since(write_start),
                    cout,
                    cerr,
                );
                if optimizing {
                    cerr.insert_bytes(
                        cout,
                        optimizer_h::describe_stats(&optimizer_stats)?.as_bytes(),
                    );
                    cerr.endl(cout);
                }
            }
            Ok(0)
        },
    )
}

fn emit_debug_lowir(
    given: &[ByteString],
    validate: bool,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, Failure> {
    if validate {
        return Err(Failure::invocation(
            b"--validate checks the LowIR view, not an object compile's LowIR",
        )?);
    }
    let mut compile = Vec::new();
    compile.try_reserve_exact(2).map_err(|_| BadAlloc)?;
    vector::push(&mut compile, ByteString::from_bytes(b"-S")?)?;
    vector::push(&mut compile, ByteString::from_bytes(b"-emit-lowir")?)?;
    for arg in given {
        if arg.as_bytes() != b"--hosted" {
            vector::push_string_copy(&mut compile, arg)?;
        }
    }
    let parser = cppgm_parser();
    toolchain_cpp::run_toolchain(
        &compile,
        &source_preprocessor_options()?,
        parser,
        cin,
        cout,
        cerr,
    )
}

pub fn run_driver_mode(
    args: &[ByteString],
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, Failure> {
    let invocation = parse_driver_invocation(args)?;
    match invocation.mode {
        DriverMode::Query => toolchain_cpp::run_query(&args[invocation.query_index], cout),
        DriverMode::Preprocess | DriverMode::Compile | DriverMode::Link => {
            let parser = cppgm_parser();
            toolchain_cpp::run_toolchain(
                args,
                &source_preprocessor_options()?,
                parser,
                cin,
                cout,
                cerr,
            )
        }
    }
}
pub fn run_cppgm(
    raw_args: &[ByteString],
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, Failure> {
    if !telemetry_h::kEnabled
        && (has_arg(raw_args, b"--stats")
            || has_arg(
                raw_args,
                ByteString::from_bytes(b"--stats-functions")?.as_bytes(),
            ))
    {
        return Err(Failure::invocation(telemetry_h::kUnavailable.to_bytes())?);
    }
    if has_arg(raw_args, b"--batch-stdin") {
        return Ok(run_not_implemented_batch_mode(cin, cout));
    }
    if has_help_arg(raw_args) {
        cout.insert_bytes(tool_help::cppgm_help_text().to_bytes());
        cout.insert_bytes(b"\n");
        cout.insert_bytes(
            br#"this compiler's flags:
  -x rust, <file>.rs  run urustc, with rustc's options and -O0 to -O3
  -E -P              write preprocessed source without line markers
  -S -emit-lowir      write the LowIR that -c compiles, after the LowIR optimizer
                      (default output: <input>.lowir)
  -fno-lowir-passes   compile without the LowIR optimizer; the back end runs at the -O level
  -f[no-]merge-functions  fold identical functions before inlining (default at -O2 and above)
  -fconstexpr-ops-limit=<n>  set the work limit for one constant evaluation
  -Oz                optimize for smaller code
  -flto              fold identical Wasm functions; on AArch64, use full source LTO
  -flto=full         optimize consecutive sources together on Wasm, Linux x86-64 and AArch64
                      on supported native targets, -c with -o writes one combined object
"#,
        );
        return Ok(0);
    }
    let mut args = vector::copy_strings(raw_args)?;
    let mode = parse_emit_mode(&mut args)?;
    match mode {
        EmitMode::Ast => run_emit_ast_mode(vector::copy_strings(&args)?, cout, cerr),
        EmitMode::Types => run_emit_types_mode(vector::copy_strings(&args)?, cout, cerr),
        EmitMode::Semantics => run_emit_semantics_mode(vector::copy_strings(&args)?, cout, cerr),
        EmitMode::LowIR => run_emit_lowir_mode(vector::copy_strings(&args)?, cin, cout, cerr),
        EmitMode::None => run_driver_mode(&args, cin, cout, cerr),
    }
}
pub fn main(
    argv: &Arguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> i32 {
    let result = (|| {
        let args = collect_args(argv)?;
        crate::cpp::rust_command::run(&args)?;
        run_cppgm(&args, cin, cout, cerr)
    })();
    match result {
        Ok(status) => status,
        Err(e) => {
            let internal = matches!(e, Failure::Internal(_));
            cerr.insert_bytes(
                cout,
                if internal {
                    b"internal compiler error: "
                } else {
                    b"ERROR: "
                },
            );
            cerr.insert_bytes(cout, e.what().to_bytes());
            cerr.endl(cout);
            if internal {
                internal_error_h::CPPGM_EXIT_INTERNAL_ERROR
            } else {
                1
            }
        }
    }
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
fn report_ast_stats(
    path: &ByteString,
    unit: &DriverSource<'_, '_, '_, '_, '_>,
    parse_ms: f64,
    print_ms: f64,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) {
    #[cfg(feature = "telemetry-off")]
    let _ = (path, unit, parse_ms, print_ms, cout, cerr);
    #[cfg(not(feature = "telemetry-off"))]
    {
        {
            let parser = unit.counters();
            let preprocessor = unit.preprocessor_counters();
            let peak_rss = host_metrics::peak_rss();
            cerr.insert_bytes(cout, b"cppgm stats ");
            cerr.insert_bytes(cout, path.as_bytes());
            cerr.insert_bytes(cout, b": source_bytes=");
            cerr.insert_size(cout, (preprocessor.source_bytes) as usize);
            cerr.insert_bytes(cout, b" pp_tokens=");
            cerr.insert_size(cout, (preprocessor.source_tokens) as usize);
            cerr.insert_bytes(cout, b" invocations=");
            cerr.insert_size(cout, (preprocessor.expansion.invocations) as usize);
            cerr.insert_bytes(cout, b" tokens=");
            cerr.insert_size(cout, (parser.tokens) as usize);
            cerr.insert_bytes(cout, b" peak_window=");
            cerr.insert_size(cout, (parser.peak_window) as usize);
            cerr.insert_bytes(cout, b" checkpoints=");
            cerr.insert_size(cout, (parser.checkpoints) as usize);
            cerr.insert_bytes(cout, b" rewinds=");
            cerr.insert_size(cout, (parser.rewinds) as usize);
            cerr.insert_bytes(cout, b" deferred_bodies=");
            cerr.insert_size(cout, (parser.deferred_bodies) as usize);
            cerr.insert_bytes(cout, b" deferred_tokens=");
            cerr.insert_size(cout, (parser.deferred_tokens) as usize);
            cerr.insert_bytes(cout, b" deferred_lambdas=");
            cerr.insert_size(cout, (parser.deferred_lambdas) as usize);
            cerr.insert_bytes(cout, b" peak_run_bytes=");
            cerr.insert_size(cout, (parser.peak_run_bytes) as usize);
            cerr.insert_bytes(cout, b" lookups=");
            cerr.insert_size(cout, (parser.lookups) as usize);
            cerr.insert_bytes(cout, b" bindings=");
            cerr.insert_size(cout, (parser.bindings) as usize);
            cerr.insert_bytes(cout, b" kept_searches=");
            cerr.insert_size(cout, (parser.kept_searches) as usize);
            cerr.insert_bytes(cout, b" peak_nesting=");
            cerr.insert_size(cout, (parser.peak_nesting) as usize);
            cerr.insert_bytes(cout, b" syntax_arena_bytes=");
            cerr.insert_size(cout, (parser.arena_bytes) as usize);
            cerr.insert_bytes(cout, b" spelling_bytes=");
            cerr.insert_size(cout, (unit.spelling_bytes()) as usize);
            cerr.insert_bytes(cout, b" pp_arena_bytes=");
            cerr.insert_size(cout, (preprocessor.arena_bytes) as usize);
            cerr.insert_bytes(cout, b" parse_ms=");
            {
                let mut buffer = [0; 64];
                cerr.insert_bytes(cout, host_metrics::default_float(parse_ms, &mut buffer));
            }
            cerr.insert_bytes(cout, b" print_ms=");
            {
                let mut buffer = [0; 64];
                cerr.insert_bytes(cout, host_metrics::default_float(print_ms, &mut buffer));
            }
            cerr.insert_bytes(cout, b" peak_rss_kb=");
            cerr.insert_size(cout, (peak_rss) as usize);
            cerr.endl(cout);
        }
    }
}
fn report_types_stats(
    path: &ByteString,
    unit: &DriverSource<'_, '_, '_, '_, '_>,
    owner: &DriverGraph<'_, '_, '_, '_, '_, '_, '_>,
    (parse_ms, analyze_ms, print_ms): (f64, f64, f64),
    (cout, cerr): (&mut dyn OutputStream, &mut StandardError<'_>),
) {
    #[cfg(feature = "telemetry-off")]
    let _ = (
        path, unit, owner, parse_ms, analyze_ms, print_ms, cout, cerr,
    );
    #[cfg(not(feature = "telemetry-off"))]
    {
        {
            let graph = owner.graph();
            let peak_rss = host_metrics::peak_rss();
            cerr.insert_bytes(cout, b"cppgm stats ");
            cerr.insert_bytes(cout, path.as_bytes());
            cerr.insert_bytes(cout, b": tokens=");
            cerr.insert_size(cout, (unit.counters().tokens) as usize);
            cerr.insert_bytes(cout, b" scopes=");
            cerr.insert_size(cout, (graph.scopes.get()) as usize);
            cerr.insert_bytes(cout, b" bindings=");
            cerr.insert_size(cout, (graph.bindings.get()) as usize);
            cerr.insert_bytes(cout, b" entities=");
            cerr.insert_size(cout, (graph.entities.get()) as usize);
            cerr.insert_bytes(cout, b" types=");
            cerr.insert_size(cout, (graph.types.size()) as usize);
            cerr.insert_bytes(cout, b" names=");
            cerr.insert_size(cout, (graph.names.names()) as usize);
            cerr.insert_bytes(cout, b" lookups=");
            cerr.insert_size(cout, (graph.names.lookups()) as usize);
            cerr.insert_bytes(cout, b" member_cache=");
            cerr.insert_size(cout, (graph.names.cached_member_lookups()) as usize);
            cerr.insert_bytes(cout, b" parser_kept_searches=");
            cerr.insert_size(cout, (unit.counters().kept_searches) as usize);
            cerr.insert_bytes(cout, b" constant_evaluations=");
            cerr.insert_size(cout, (graph.constant_evaluations.get()) as usize);
            cerr.insert_bytes(cout, b" constant_steps=");
            cerr.insert_size(cout, (graph.constant_steps.get()) as usize);
            cerr.insert_bytes(cout, b" constant_call_builds=");
            cerr.insert_size(cout, (graph.constant_call_builds.get()) as usize);
            cerr.insert_bytes(cout, b" constant_call_reuses=");
            cerr.insert_size(cout, (graph.constant_call_reuses.get()) as usize);
            cerr.insert_bytes(cout, b" function_order_builds=");
            cerr.insert_size(cout, (graph.function_order_builds.get()) as usize);
            cerr.insert_bytes(cout, b" function_order_reuses=");
            cerr.insert_size(cout, (graph.function_order_reuses.get()) as usize);
            cerr.insert_bytes(cout, b" syntax_arena_bytes=");
            cerr.insert_size(cout, (unit.counters().arena_bytes) as usize);
            cerr.insert_bytes(cout, b" semantic_arena_bytes=");
            cerr.insert_size(cout, owner.arena_bytes());
            cerr.insert_bytes(cout, b" parse_ms=");
            {
                let mut buffer = [0; 64];
                cerr.insert_bytes(cout, host_metrics::default_float(parse_ms, &mut buffer));
            }
            cerr.insert_bytes(cout, b" analyze_ms=");
            {
                let mut buffer = [0; 64];
                cerr.insert_bytes(cout, host_metrics::default_float(analyze_ms, &mut buffer));
            }
            cerr.insert_bytes(cout, b" print_ms=");
            {
                let mut buffer = [0; 64];
                cerr.insert_bytes(cout, host_metrics::default_float(print_ms, &mut buffer));
            }
            cerr.insert_bytes(cout, b" peak_rss_kb=");
            cerr.insert_size(cout, (peak_rss) as usize);
            cerr.endl(cout);
        }
    }
}
pub fn report_semantics_stats(
    path: &ByteString,
    graph: &SemanticGraph<'_>,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) {
    #[cfg(feature = "telemetry-off")]
    let _ = (path, graph, cout, cerr);
    #[cfg(not(feature = "telemetry-off"))]
    {
        cerr.insert_bytes(cout, b"cppgm semantics ");
        cerr.insert_bytes(cout, path.as_bytes());
        cerr.insert_bytes(cout, b": expressions=");
        cerr.insert_size(cout, (graph.expressions.get()) as usize);
        cerr.insert_bytes(cout, b" conversions=");
        cerr.insert_size(cout, (graph.conversions.get()) as usize);
        cerr.insert_bytes(cout, b" resolutions=");
        cerr.insert_size(cout, (graph.resolutions.get()) as usize);
        cerr.insert_bytes(cout, b" candidates=");
        cerr.insert_size(cout, (graph.candidates.get()) as usize);
        cerr.insert_bytes(cout, b" specializations=");
        cerr.insert_size(cout, (graph.specializations.get()) as usize);
        cerr.insert_bytes(cout, b" demands=");
        cerr.insert_size(cout, (graph.demands.get()) as usize);
        cerr.insert_bytes(cout, b" override_steps=");
        cerr.insert_size(cout, (graph.override_steps.get()) as usize);
        cerr.insert_bytes(cout, b" virtual_slots=");
        cerr.insert_size(cout, (graph.virtual_slots.get()) as usize);
        cerr.insert_bytes(cout, b" instantiated_classes=");
        cerr.insert_size(cout, (graph.instantiated_classes.get()) as usize);
        cerr.insert_bytes(cout, b" instantiated_functions=");
        cerr.insert_size(cout, (graph.instantiated_functions.get()) as usize);
        cerr.insert_bytes(cout, b" instantiated_arguments=");
        cerr.insert_size(cout, (graph.instantiated_arguments.get()) as usize);
        cerr.insert_bytes(cout, b" instantiated_variables=");
        cerr.insert_size(cout, (graph.instantiated_variables.get()) as usize);
        cerr.insert_bytes(cout, b" value_substitutions=");
        cerr.insert_size(cout, (graph.value_substitutions.get()) as usize);
        cerr.insert_bytes(cout, b" partial_candidates=");
        cerr.insert_size(cout, (graph.partial_candidates.get()) as usize);
        cerr.insert_bytes(cout, b" substitution_failures=");
        cerr.insert_size(cout, (graph.substitution_failures.get()) as usize);
        cerr.insert_bytes(cout, b" limited_lookups=");
        let limited_lookups = graph.names.limited_lookups();
        cerr.insert_size(cout, (limited_lookups) as usize);
        cerr.insert_bytes(cout, b" base_steps=");
        cerr.insert_size(cout, (graph.base_steps.get()) as usize);
        cerr.endl(cout);
    }
}
pub fn report_lowir_stats(
    counters: &LoweringCounters,
    program: &Program,
    front_ms: f64,
    lower_ms: f64,
    write_ms: f64,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) {
    #[cfg(feature = "telemetry-off")]
    let _ = (counters, program, front_ms, lower_ms, write_ms, cout, cerr);
    #[cfg(not(feature = "telemetry-off"))]
    {
        let peak_rss = host_metrics::peak_rss();
        cerr.insert_bytes(cout, b"cppgm lowir stats: units=");
        cerr.insert_size(cout, (counters.units.get()) as usize);
        cerr.insert_bytes(cout, b" functions=");
        cerr.insert_size(cout, (counters.functions.get()) as usize);
        cerr.insert_bytes(cout, b" declarations=");
        cerr.insert_size(cout, (counters.declarations.get()) as usize);
        cerr.insert_bytes(cout, b" globals=");
        cerr.insert_size(cout, (counters.globals.get()) as usize);
        cerr.insert_bytes(cout, b" instructions=");
        cerr.insert_size(cout, (counters.instructions.get()) as usize);
        cerr.insert_bytes(cout, b" blocks=");
        cerr.insert_size(cout, (counters.blocks.get()) as usize);
        cerr.insert_bytes(cout, b" slots=");
        cerr.insert_size(cout, (counters.slots.get()) as usize);
        cerr.insert_bytes(cout, b" mangled_names=");
        cerr.insert_size(cout, (counters.mangled_names.get()) as usize);
        cerr.insert_bytes(cout, b" vtables=");
        cerr.insert_size(cout, (counters.vtables.get()) as usize);
        cerr.insert_bytes(cout, b" virtual_slots=");
        cerr.insert_size(cout, (counters.virtual_slots.get()) as usize);
        cerr.insert_bytes(cout, b" override_steps=");
        cerr.insert_size(cout, (counters.override_steps.get()) as usize);
        cerr.insert_bytes(cout, b" specializations=");
        cerr.insert_size(cout, (counters.specializations.get()) as usize);
        cerr.insert_bytes(cout, b" instantiated_classes=");
        cerr.insert_size(cout, (counters.instantiated_classes.get()) as usize);
        cerr.insert_bytes(cout, b" instantiated_functions=");
        cerr.insert_size(cout, (counters.instantiated_functions.get()) as usize);
        cerr.insert_bytes(cout, b" instantiated_arguments=");
        cerr.insert_size(cout, (counters.instantiated_arguments.get()) as usize);
        cerr.insert_bytes(cout, b" instantiated_variables=");
        cerr.insert_size(cout, (counters.instantiated_variables.get()) as usize);
        cerr.insert_bytes(cout, b" value_substitutions=");
        cerr.insert_size(cout, (counters.value_substitutions.get()) as usize);
        cerr.insert_bytes(cout, b" partial_candidates=");
        cerr.insert_size(cout, (counters.partial_candidates.get()) as usize);
        cerr.insert_bytes(cout, b" substitution_failures=");
        cerr.insert_size(cout, (counters.substitution_failures.get()) as usize);
        cerr.insert_bytes(cout, b" limited_lookups=");
        cerr.insert_size(cout, (counters.limited_lookups.get()) as usize);
        cerr.insert_bytes(cout, b" constant_evaluations=");
        cerr.insert_size(cout, (counters.constant_evaluations.get()) as usize);
        cerr.insert_bytes(cout, b" constant_steps=");
        cerr.insert_size(cout, (counters.constant_steps.get()) as usize);
        cerr.insert_bytes(cout, b" base_steps=");
        cerr.insert_size(cout, (counters.base_steps.get()) as usize);
        cerr.insert_bytes(cout, b" constant_call_builds=");
        cerr.insert_size(cout, (counters.constant_call_builds.get()) as usize);
        cerr.insert_bytes(cout, b" constant_call_reuses=");
        cerr.insert_size(cout, (counters.constant_call_reuses.get()) as usize);
        cerr.insert_bytes(cout, b" function_order_builds=");
        cerr.insert_size(cout, (counters.function_order_builds.get()) as usize);
        cerr.insert_bytes(cout, b" function_order_reuses=");
        cerr.insert_size(cout, (counters.function_order_reuses.get()) as usize);
        cerr.insert_bytes(cout, b" symbols=");
        cerr.insert_size(cout, program.symbols.len());
        cerr.insert_bytes(cout, b" names=");
        cerr.insert_size(cout, (program.names().size()) as usize);
        cerr.insert_bytes(cout, b" lowir_arena_bytes=");
        cerr.insert_size(cout, program.names().arena_bytes_reserved());
        cerr.insert_bytes(cout, b" front_ms=");
        {
            let mut buffer = [0; 64];
            cerr.insert_bytes(cout, host_metrics::default_float(front_ms, &mut buffer));
        }
        cerr.insert_bytes(cout, b" lower_ms=");
        {
            let mut buffer = [0; 64];
            cerr.insert_bytes(cout, host_metrics::default_float(lower_ms, &mut buffer));
        }
        cerr.insert_bytes(cout, b" write_ms=");
        {
            let mut buffer = [0; 64];
            cerr.insert_bytes(cout, host_metrics::default_float(write_ms, &mut buffer));
        }
        cerr.insert_bytes(cout, b" peak_rss_kb=");
        cerr.insert_size(cout, (peak_rss) as usize);
        cerr.endl(cout);
    }
}
