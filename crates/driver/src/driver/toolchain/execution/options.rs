use super::*;
pub(super) fn x86_float_option(
    arg: &ByteString,
    invocation: &mut Invocation,
) -> Result<bool, Failure> {
    let preprocessor = &mut invocation.preprocessor;
    let spelling = arg.as_bytes();
    match spelling {
        b"-mno-sse" => {
            preprocessor.sse = false;
            preprocessor.sse2 = false;
            preprocessor.sse_level = 0;
        }
        b"-mno-sse2" => {
            invocation.disable_sse2 = true;
            preprocessor.sse2 = false;
            preprocessor.sse_level = 0;
        }
        b"-msse" => {
            preprocessor.sse = true;
            preprocessor.sse2 = !invocation.disable_sse2;
        }
        b"-msse2" => {
            invocation.disable_sse2 = false;
            preprocessor.sse = true;
            preprocessor.sse2 = true;
        }
        b"-mno-80387" | b"-mno-x87" | b"-m80387" | b"-mx87" | b"-mhard-float" => {
            invocation.x86_code.x87 = matches!(spelling, b"-m80387" | b"-mx87" | b"-mhard-float");
        }
        b"-mno-fp-ret-in-387" | b"-mfp-ret-in-387" => {
            invocation.x86_code.x87_return = spelling == b"-mfp-ret-in-387";
        }
        b"-mno-mmx" | b"-mmmx" => invocation.disable_mmx = spelling == b"-mno-mmx",
        _ if sse_option(arg, &mut preprocessor.sse_level)? => {
            if preprocessor.sse_level != 0 {
                invocation.disable_sse2 = false;
                preprocessor.sse = true;
                preprocessor.sse2 = true;
            }
        }
        _ => return Ok(false),
    }
    invocation.x86_code_explicit = true;
    Ok(true)
}
pub(super) fn x86_code_option(
    arg: &ByteString,
    invocation: &mut Invocation,
) -> Result<bool, Failure> {
    let spelling = arg.as_bytes();
    match spelling {
        b"-mred-zone" | b"-mno-red-zone" => invocation.red_zone = spelling == b"-mred-zone",
        b"-fasynchronous-unwind-tables" | b"-fno-asynchronous-unwind-tables" => {
            invocation.asynchronous_unwind_tables = spelling == b"-fasynchronous-unwind-tables";
        }
        b"-funwind-tables" | b"-fno-unwind-tables" => {
            invocation.unwind_tables = spelling == b"-funwind-tables";
        }
        b"-fjump-tables" | b"-fno-jump-tables" => {
            invocation.x86_code.jump_tables = spelling == b"-fjump-tables";
        }
        _ if starts_with(arg, b"-mregparm=") => {
            if spelling.len() != 11 || !matches!(spelling[10], b'0'..=b'3') {
                return Err(Failure::invocation(
                    b"-mregparm requires a count between 0 and 3",
                )?);
            }
            invocation.x86_code.regparm = spelling[10] - b'0';
        }
        _ if starts_with(arg, b"-mpreferred-stack-boundary=") => {
            if spelling.len() != 28 || !matches!(spelling[27], b'2'..=b'4') {
                return Ok(true);
            }
            invocation.x86_code.stack_alignment = 1 << (spelling[27] - b'0');
        }
        b"-mcmodel=kernel" | b"-mcmodel=small" => {
            invocation.x86_code_explicit = true;
            invocation.x86_code.kernel_model = spelling == b"-mcmodel=kernel";
        }
        b"-mindirect-branch=keep"
        | b"-mindirect-branch=thunk-extern"
        | b"-mindirect-branch=thunk-inline" => {
            invocation.x86_code_explicit = true;
            invocation.x86_code.indirect_branch = match spelling {
                b"-mindirect-branch=thunk-extern" => IndirectBranch::ExternalThunk,
                b"-mindirect-branch=thunk-inline" => IndirectBranch::InlineThunk,
                _ => IndirectBranch::Keep,
            };
        }
        b"-mindirect-branch-register" | b"-mno-indirect-branch-register" => {
            invocation.x86_code_explicit = true;
            invocation.x86_code.indirect_register_only = spelling == b"-mindirect-branch-register";
        }
        b"-mindirect-branch-cs-prefix" | b"-mno-indirect-branch-cs-prefix" => {
            invocation.x86_code_explicit = true;
            invocation.x86_code.indirect_thunk_cs_prefix =
                spelling == b"-mindirect-branch-cs-prefix";
        }
        _ => return x86_float_option(arg, invocation),
    }
    Ok(true)
}
pub(super) fn configure_x86_code_options(invocation: &mut Invocation) -> Result<(), Failure> {
    if !invocation.x86_code_explicit {
        return Ok(());
    }
    if describe(invocation.target).architecture != Architecture::X86_64
        && !is_i386(invocation.target)
    {
        return Err(Failure::invocation(
            b"x86 machine options require an x86 target",
        )?);
    }
    if invocation.x86_code.indirect_branch == IndirectBranch::ExternalThunk
        && invocation.target != Target::Linux
    {
        return Err(Failure::invocation(
            b"external x86 indirect-branch thunks require an ELF target",
        )?);
    }
    if invocation.x86_code.kernel_model
        && (invocation.target != Target::Linux || invocation.position_independent)
    {
        return Err(Failure::invocation(
            b"the x86 kernel code model requires non-PIC ELF output",
        )?);
    }
    let preprocessor = &mut invocation.preprocessor;
    invocation.x86_code.sse2 = preprocessor.sse2;
    invocation.optimizer.vectorize = preprocessor.sse2;
    let mut macros = ByteString::new();
    if invocation.x86_code.kernel_model {
        macros.append(b"#define __code_model_kernel__ 1\n")?;
    }
    if !invocation.x86_code.x87 {
        macros.append(b"#define _SOFT_FLOAT 1\n")?;
    }
    if !preprocessor.sse2 {
        macros.append(b"#undef __SSE2_MATH__\n")?;
    }
    if !preprocessor.sse {
        macros.append(b"#undef __SSE_MATH__\n")?;
    }
    if invocation.disable_mmx {
        macros.append(b"#undef __MMX__\n")?;
    }
    preprocessor.command_line.insert_prefix(macros.as_bytes())?;
    Ok(())
}
pub(super) fn input_language(invocation: &mut Invocation) {
    if invocation.source_language.is_empty() {
        return;
    }
    for input in &mut invocation.inputs {
        if input.kind == InputKind::Source || input.kind == InputKind::Assembly {
            input.kind = if invocation.source_language.as_bytes() == b"assembler-with-cpp" {
                InputKind::Assembly
            } else {
                InputKind::Source
            };
        }
    }
}
pub(super) fn parse_wasm_stack_size(size: &ByteString) -> Result<u32, Failure> {
    let mut bytes = 0u64;
    for &digit in size.as_bytes() {
        if !digit.is_ascii_digit() || bytes > 0x7fffffffu64 / 10 {
            return Err(Failure::invocation(b"invalid Wasm stack size")?);
        }
        bytes = bytes * 10 + u64::from(digit - b'0');
    }
    if bytes == 0 || bytes > 0x7fffffff || !bytes.is_multiple_of(16) {
        return Err(Failure::invocation(
            b"Wasm stack size must be a positive multiple of 16 below 2 GiB",
        )?);
    }
    Ok(bytes as u32)
}
pub(super) fn configure_source_preprocessor(
    options: &mut PreprocessorOptions,
    (language, standard): (&ByteString, &ByteString),
    (exceptions, c_environment, float_contract): (SourceExceptions, CEnvironment, FloatContract),
    inferred_c: bool,
    (target, includes, gcc_install_dir): (Target, StandardIncludes, &ByteString),
    (preprocess_only, configure_headers): (
        bool,
        impl FnOnce(&mut PreprocessorOptions) -> Result<(), Failure>,
    ),
) -> Result<(), Failure> {
    configure_source_language(language, standard, exceptions, options, inferred_c)?;
    configure_c_environment(options, target, c_environment)?;
    options.c_contract_by_default = float_contract == FloatContract::Scoped;
    let mut host_error = ByteString::new();
    if !add_host_environment(options, target, includes, gcc_install_dir, &mut host_error)? {
        return Err(Failure::invocation(host_error.as_bytes())?);
    }
    configure_headers(options)?;
    prune_include_paths(options)?;
    if preprocess_only {
        options.builtin_declarations.erase_suffix(0);
    }
    Ok(())
}
pub(super) fn native_unwind_tables(invocation: &Invocation, options: &PreprocessorOptions) -> bool {
    invocation.asynchronous_unwind_tables || invocation.unwind_tables || options.modes.exceptions
}
pub(super) fn configure_preprocessor(
    invocation: &mut Invocation,
    includes: StandardIncludes,
    gcc_install_dir: &ByteString,
) -> Result<(), Failure> {
    let dependencies = &invocation.dependencies;
    if dependencies.mode == Mode::None
        && (dependencies.phony
            || !dependencies.file.as_bytes().is_empty()
            || !dependencies.targets.is_empty())
    {
        return Err(Failure::invocation(
            b"-MF, -MT, -MQ and -MP require a dependency generation mode",
        )?);
    }
    let preprocess_only = invocation.preprocess_only || dependencies.mode == Mode::Only;
    if !preprocess_only && (invocation.dump_macros || invocation.trace_includes) {
        return Err(Failure::invocation(b"-dM and -H require -E")?);
    }
    let infer_language = invocation.source_language.as_bytes().is_empty()
        && invocation.standard.as_bytes().is_empty();
    let mut has_c_source = false;
    let mut needs_default_language = false;
    for input in &mut invocation.inputs {
        if input.name.as_bytes() == b"-" && !preprocess_only && input.kind != InputKind::Assembly {
            return Err(Failure::invocation(
                b"standard input requires -E or -x assembler-with-cpp",
            )?);
        }
        if input.kind == InputKind::Assembly {
            invocation.preprocess_text = true;
        }
        if infer_language && !matches!(input.kind, InputKind::Object | InputKind::Library) {
            input.inferred_c = input.kind == InputKind::Source && c_source_filename(&input.name);
            has_c_source |= input.inferred_c;
            needs_default_language |= !input.inferred_c;
        }
    }
    if has_c_source && needs_default_language {
        invocation.c_preprocessor = Some(Owned::try_new_with(|| {
            copy_preprocessor_options(&invocation.preprocessor)
        })?);
    }
    let configure = |options: &mut PreprocessorOptions, inferred_c| {
        configure_source_preprocessor(
            options,
            (&invocation.source_language, &invocation.standard),
            (
                invocation.exceptions,
                invocation.c_environment,
                invocation.float_contract,
            ),
            inferred_c,
            (invocation.target, includes, gcc_install_dir),
            (preprocess_only, |options| {
                configure_target_headers(
                    options,
                    invocation.target,
                    &invocation.sysroot,
                    &invocation.resource_directory,
                    (invocation.wasm_atomics, invocation.wasm_atomics_explicit),
                    (invocation.wasm_stack_size, &invocation.wasm_link),
                    includes,
                )
            }),
        )
    };
    configure(
        &mut invocation.preprocessor,
        has_c_source && !needs_default_language,
    )?;
    if let Some(options) = &mut invocation.c_preprocessor {
        configure(options.get_mut(), true)?;
    }
    if invocation.target == Target::Linux {
        invocation.x86_code.unwind_tables =
            native_unwind_tables(invocation, &invocation.preprocessor);
    }
    invocation.optimizer.has_gnu_sincos = has_gnu_sincos(invocation.target);
    if is_darwin(invocation.target) {
        invocation.position_independent = true;
    }
    if is_wasm(invocation.target) && !invocation.sysroot.is_empty() {
        let path = ByteString::concat(invocation.sysroot.as_bytes(), b"/lib/wasm32-wasip1")?;
        vector::push(&mut invocation.library_paths, path)?;
    }
    Ok(())
}
pub(super) fn configure_compile_output(
    invocation: &mut Invocation,
    assembly_output: bool,
) -> Result<(), Failure> {
    if invocation.preprocessor.keep_comments
        && !invocation.preprocess_only
        && invocation.dependencies.mode != Mode::Only
    {
        return Err(Failure::invocation(b"-C requires preprocessing output")?);
    }
    if invocation.emit_lowir && !assembly_output {
        return Err(Failure::invocation(b"-emit-lowir requires -S")?);
    }
    invocation.compile_only |= assembly_output;
    invocation.x86_code.assembly_text = assembly_output && !invocation.emit_lowir;
    if invocation.x86_code.assembly_text
        && !matches!(invocation.target, Target::Linux | Target::AArch64Linux)
        && !is_wasm(invocation.target)
    {
        return Err(Failure::invocation(
            b"-S requires a Wasm, ELF x86-64 or ELF AArch64 target",
        )?);
    }
    Ok(())
}
pub(super) fn configure_x86_target(
    invocation: &mut Invocation,
    mode: u32,
    default_lto: bool,
    optimize_size: bool,
    inline_explicit: bool,
) -> Result<(), Failure> {
    if mode == 16 || mode == 32 {
        if invocation.target != Target::Linux && !is_i386(invocation.target) {
            return Err(Failure::invocation(
                b"legacy x86 modes require a Linux x86 target",
            )?);
        }
        invocation.target = Target::I386Linux;
        invocation.x86_code.code16gcc = mode == 16;
        if invocation.x86_code.code16gcc && optimize_size {
            invocation.optimizer.minimize_size = true;
            if !inline_explicit {
                invocation.optimizer.optional_inlining = false;
            }
        }
    }
    if default_lto && is_aarch64(invocation.target) {
        invocation.whole_source_lto = true;
    } else {
        invocation.wasm_link.fold_functions = default_lto;
    }
    input_language(invocation);
    Ok(())
}
pub(super) fn link_for_host(invocation: &Invocation) -> bool {
    !invocation.compile_only
        && !invocation.preprocess_only
        && !invocation.syntax_only
        && invocation.dependencies.mode != Mode::Only
        && !invocation.host_link.internal
        && host_link_available(invocation.target)
        && !invocation
            .inputs
            .iter()
            .any(|input| input.kind == InputKind::LowIR || input.course_object)
}
pub(super) fn position_option(arg: &ByteString, pic: &mut i32, pie: &mut u8) -> bool {
    let spelling = arg.as_bytes();
    if matches!(spelling, b"-fPIC" | b"-fpic" | b"-fPIE" | b"-fpie") {
        *pic = if spelling == b"-fPIC" || spelling == b"-fPIE" {
            2
        } else {
            1
        };
        *pie = if spelling == b"-fPIE" || spelling == b"-fpie" {
            *pic as u8
        } else {
            0
        };
    } else if matches!(
        spelling,
        b"-fno-PIC" | b"-fno-pic" | b"-fno-PIE" | b"-fno-pie"
    ) {
        *pie = 0;
        *pic = 0;
    } else {
        return false;
    }
    true
}
pub fn parse(args: &[ByteString], base: &PreprocessorOptions) -> Result<Invocation, Failure> {
    let mut invocation = crate::compat::cpp_try!(Invocation::new());
    crate::compat::cpp_try!(assign_options(&mut invocation.preprocessor, base));
    let mut value = ByteString::new();
    let mut forced_includes = ByteString::new();
    let mut gcc_install_dir = ByteString::new();
    let mut includes = StandardIncludes::All;
    let mut default_lto = false;
    let mut x86_mode = 0;
    let mut optimize_size = false;
    let mut merge_functions = None;
    let mut inline_explicit = false;
    let mut assembly_output = false;
    let mut popcnt_explicit = false;
    let mut plain_char_explicit = false;
    let mut pic_level = -1;
    let mut pie_level = 0;
    let base_defines = invocation.preprocessor.command_line.len();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        let a = arg.as_bytes();
        if a == b"-c" {
            invocation.compile_only = true;
        } else if a == b"-S" {
            assembly_output = true;
        } else if a == b"-emit-lowir" {
            invocation.emit_lowir = true;
        } else if matches!(a, b"-fno-lowir-passes" | b"-flowir-passes") {
            invocation.lowir_passes = a == b"-flowir-passes";
        } else if machine_code_option(arg, &mut invocation)?
            || position_option(arg, &mut pic_level, &mut pie_level)
        {
        } else if a == b"-ffunction-sections" || a == b"-fno-function-sections" {
            invocation.function_sections = a == b"-ffunction-sections";
        } else if a == b"-pthread" {
            invocation.pthread = true;
        } else if crate::compat::cpp_try!(parse_wasm_link_option(
            args,
            &mut i,
            &mut invocation.wasm_link
        )) {
            i += 1;
            continue;
        } else if a == b"-matomics" || a == b"-mno-atomics" {
            invocation.wasm_atomics = a == b"-matomics";
            invocation.wasm_atomics_explicit = true;
        } else if preprocess_option(arg, &mut invocation)
            || select_standard_includes(arg, &mut includes)
        {
        } else if starts_with(arg, b"--gcc-install-dir=") {
            gcc_install_dir = crate::compat::cpp_try!(ByteString::from_bytes(&a[18..]));
        } else if starts_with(arg, b"-Wl,-z,stack-size=") {
            let size = crate::compat::cpp_try!(ByteString::from_bytes(&a[18..]));
            invocation.wasm_stack_size = parse_wasm_stack_size(&size)?;
        } else if a == b"--sysroot"
            || starts_with(arg, b"--sysroot=")
            || a == b"-resource-dir"
            || starts_with(arg, b"-resource-dir=")
        {
            let root = starts_with(arg, b"--sysroot");
            let equal = a.iter().position(|&c| c == b'=');
            if equal.is_none() && i + 1 >= args.len() {
                return Err(message(b"missing directory after ", arg)?);
            }
            let directory = ByteString::from_bytes(match equal {
                Some(equal) => &a[equal + 1..],
                None => {
                    i += 1;
                    args[i].as_bytes()
                }
            })?;
            if directory.is_empty() {
                return Err(Failure::invocation(b"empty target directory")?);
            }
            if root {
                invocation.sysroot.assign(directory.as_bytes())?;
            } else {
                invocation.resource_directory.assign(directory.as_bytes())?;
            }
        } else if a == b"-nostdlib" || a == b"-nodefaultlibs" {
            invocation.no_standard_libraries = true;
            invocation.no_startfiles = invocation.no_startfiles || a == b"-nostdlib";
        } else if a == b"-nostartfiles" {
            invocation.no_startfiles = true;
        } else if a == b"-include" {
            if i + 1 >= args.len() {
                return Err(crate::compat::cpp_try!(Failure::invocation(
                    b"missing file after -include",
                )));
            }
            i += 1;
            let mut text =
                crate::compat::cpp_try!(ByteString::concat(b"#include \"", args[i].as_bytes(),));
            crate::compat::cpp_try!(text.append(b"\"\n"));
            crate::compat::cpp_try!(forced_includes.append(text.as_bytes()));
        } else if parse_language_option(
            args,
            &mut i,
            &mut invocation,
            &mut popcnt_explicit,
            &mut plain_char_explicit,
        )? {
        } else if crate::compat::cpp_try!(optimization_level(arg)) >= 0 {
            invocation.optimizer.level = crate::compat::cpp_try!(optimization_level(arg));
            optimize_size = a == b"-Os" || a == b"-Oz";
            invocation.optimizer.minimize_size = a == b"-Oz";
            invocation.debug_optimization = a == b"-Og";
        } else if matches!(a, b"-flto" | b"-flto=full" | b"-fno-lto") {
            default_lto = a == b"-flto";
            invocation.whole_source_lto = a == b"-flto=full";
        } else if matches!(a, b"-fmerge-functions" | b"-fno-merge-functions") {
            merge_functions = Some(a == b"-fmerge-functions");
        } else if a == b"-fno-inline" || a == b"-finline" {
            inline_explicit = true;
            invocation.optimizer.optional_inlining = a == b"-finline";
        } else if a == b"--inline-limit" {
            if i + 1 >= args.len() {
                return Err(crate::compat::cpp_try!(Failure::invocation(
                    b"invalid --inline-limit",
                )));
            }
            i += 1;
            if !crate::compat::cpp_try!(parse_inline_limit(
                &args[i],
                &mut invocation.optimizer.limits,
            )) {
                return Err(crate::compat::cpp_try!(Failure::invocation(
                    b"invalid --inline-limit",
                )));
            }
        } else if a == b"--verify-passes" {
            invocation.optimizer.verify_passes = true;
        }
        // Preserve the original 16-byte compare before taking the dump suffix.
        else if &a[..a.len().min(16)] == b"--verify-passes=" {
            invocation.optimizer.verify_passes = true;
            invocation.optimizer.verify_dump =
                crate::compat::cpp_try!(ByteString::from_bytes(&a[16..]));
        } else if a == b"-fsyntax-only" {
            invocation.syntax_only = true;
        } else if matches!(a, b"-m16" | b"-m32" | b"-m64") {
            x86_mode = if a == b"-m16" {
                16
            } else if a == b"-m32" {
                32
            } else {
                64
            };
        } else {
            parse_input_output_option(args, &mut i, &mut invocation, &mut value)?;
        }
        i += 1;
    }
    configure_x86_target(
        &mut invocation,
        x86_mode,
        default_lto,
        optimize_size,
        inline_explicit,
    )?;
    if invocation.inputs.is_empty() {
        return Err(crate::compat::cpp_try!(Failure::invocation(
            b"no input files",
        )));
    }
    configure_compile_output(&mut invocation, assembly_output)?;
    if invocation.pthread {
        crate::compat::cpp_try!(insert_text(
            &mut invocation.preprocessor.command_line,
            base_defines,
            b"#define _REENTRANT 1\n",
        ));
    }
    crate::compat::cpp_try!(
        invocation
            .preprocessor
            .command_line
            .append(forced_includes.as_bytes())
    );
    if !plain_char_explicit && invocation.target == Target::AArch64Linux {
        invocation.preprocessor.plain_char_unsigned = true;
    }
    if !popcnt_explicit {
        invocation.preprocessor.popcnt = invocation.preprocessor.sse_level >= 4;
    }
    if pic_level < 0
        && (invocation.host_link.shared || invocation.host_link.pie > 0)
        && link_for_host(&invocation)
    {
        pic_level = 2;
        pie_level = if invocation.host_link.shared { 0 } else { 2 };
    }
    invocation.position_independent = pic_level > 0;
    configure_mode_macros(
        &mut invocation,
        optimize_size,
        pic_level.max(0) as u8,
        pie_level,
    )?;
    configure_x86_code_options(&mut invocation)?;
    if invocation.debug_optimization && invocation.debug_types {
        invocation.optimizer.level = 0;
    }
    invocation
        .optimizer
        .configure_function_merging(merge_functions);
    configure_preprocessor(&mut invocation, includes, &gcc_install_dir)?;
    Ok(invocation)
}

fn parse_input_output_option(
    args: &[ByteString],
    i: &mut usize,
    invocation: &mut Invocation,
    value: &mut ByteString,
) -> Result<(), Failure> {
    let arg = &args[*i];
    let a = arg.as_bytes();
    if a == b"-o" {
        if *i + 1 >= args.len() {
            return Err(crate::compat::cpp_try!(Failure::invocation(
                b"missing output file after -o",
            )));
        }
        *i += 1;
        crate::compat::cpp_try!(invocation.output.assign(args[*i].as_bytes()));
    } else if a == b"--export"
        || starts_with(arg, b"--export=")
        || starts_with(arg, b"-Wl,--export=")
    {
        if a == b"--export" && *i + 1 >= args.len() {
            return Err(Failure::invocation(b"missing export name")?);
        }
        let name = ByteString::from_bytes(if a == b"--export" {
            *i += 1;
            args[*i].as_bytes()
        } else if starts_with(arg, b"-Wl,") {
            &a[13..]
        } else {
            &a[9..]
        })?;
        if name.is_empty() {
            return Err(Failure::invocation(b"missing export name")?);
        }
        vector::push_string_copy(&mut invocation.exports, &name)?;
    } else if a == b"--target" || starts_with(arg, b"--target=") {
        if a == b"--target" && *i + 1 >= args.len() {
            return Err(crate::compat::cpp_try!(Failure::invocation(
                b"missing target after --target",
            )));
        }
        let target = if a == b"--target" {
            *i += 1;
            crate::compat::cpp_try!(ByteString::from_bytes(args[*i].as_bytes()))
        } else {
            crate::compat::cpp_try!(ByteString::from_bytes(&a[9..]))
        };
        if !crate::compat::cpp_try!(parse_target(&target, &mut invocation.target)) {
            return Err(crate::compat::cpp_try!(message(
                b"unsupported target: ",
                &target,
            )));
        }
    } else if parse_include_option(args, i, &mut invocation.preprocessor)? {
    } else if crate::compat::cpp_try!(option_value(args, i, b"-D", value)) {
        append_macro_define(&mut invocation.preprocessor.command_line, value)?;
    } else if crate::compat::cpp_try!(option_value(args, i, b"-U", value)) {
        append_macro_undefine(&mut invocation.preprocessor.command_line, value)?;
    } else if crate::compat::cpp_try!(option_value(args, i, b"-L", value)) {
        crate::compat::cpp_try!(vector::push_string_copy(
            &mut invocation.library_paths,
            value,
        ));
    } else if crate::compat::cpp_try!(option_value(args, i, b"-l", value)) {
        crate::compat::cpp_try!(vector::push(
            &mut invocation.inputs,
            Input {
                kind: InputKind::Library,
                name: crate::compat::cpp_try!(ByteString::from_bytes(value.as_bytes(),)),
                inferred_c: false,
                course_object: false,
            },
        ));
    } else if parse_dependency_option(args, i, &mut invocation.dependencies)?
        || parse_host_link_option(
            args,
            i,
            invocation.inputs.len(),
            Some(&mut invocation.host_link),
        )?
    {
    } else if refused_flag(arg) {
        return Err(crate::compat::cpp_try!(message(
            b"unsupported option (it changes the program's meaning): ",
            arg,
        )));
    } else if accepted_flag(arg) {
        return Ok(());
    } else if a != b"-" && starts_with(arg, b"-") {
        return Err(crate::compat::cpp_try!(message(
            b"unsupported option: ",
            arg,
        )));
    } else {
        let input = crate::compat::cpp_try!(source_input(arg));
        crate::compat::cpp_try!(vector::push(&mut invocation.inputs, input));
    }

    Ok(())
}

fn parse_language_option(
    args: &[ByteString],
    i: &mut usize,
    invocation: &mut Invocation,
    popcnt_explicit: &mut bool,
    plain_char_explicit: &mut bool,
) -> Result<bool, Failure> {
    let arg = &args[*i];
    let a = arg.as_bytes();
    if starts_with(arg, b"-std=") {
        invocation.standard = crate::compat::cpp_try!(ByteString::from_bytes(&a[5..]));
    } else if starts_with(arg, b"-fconstexpr-ops-limit=") {
        invocation.constexpr_step_limit = crate::compat::cpp_try!(constexpr_step_limit(arg));
    } else if starts_with(arg, b"-stdlib=") {
        if !crate::compat::cpp_try!(host_stdlib_selected(&crate::compat::cpp_try!(
            ByteString::from_bytes(&a[8..])
        ),))
        {
            let mut text = crate::compat::cpp_try!(ByteString::concat(
                b"this compiler was not built for ",
                a,
            ));
            crate::compat::cpp_try!(text.append(b" (CPPGM_STDLIB_FLAGS)"));
            return Err(crate::compat::cpp_try!(Failure::invocation(
                text.as_bytes(),
            )));
        }
    } else if a == b"-x" {
        if *i + 1 >= args.len() {
            return Err(crate::compat::cpp_try!(Failure::invocation(
                b"missing language after -x",
            )));
        }
        *i += 1;
        invocation.source_language.assign(args[*i].as_bytes())?;
    } else if a == b"-fno-exceptions" || a == b"-fexceptions" {
        invocation.exceptions = if a == b"-fexceptions" {
            SourceExceptions::Enabled
        } else {
            SourceExceptions::Disabled
        };
    } else if visibility_option(arg, invocation)? {
    } else if a == b"-fno-strict-aliasing" || a == b"-fstrict-aliasing" {
        invocation.strict_aliasing = a == b"-fstrict-aliasing";
    } else if a == b"-mpopcnt" || a == b"-mno-popcnt" {
        invocation.preprocessor.popcnt = a == b"-mpopcnt";
        *popcnt_explicit = true;
    } else if x86_code_option(arg, invocation)? {
    } else if a == b"-fno-rtti" || a == b"-frtti" {
        invocation.preprocessor.modes.rtti = a == b"-frtti";
    } else if a == b"-fshort-wchar" || a == b"-fno-short-wchar" {
        invocation.preprocessor.short_wchar = a == b"-fshort-wchar";
    } else if a == b"-funsigned-char"
        || a == b"-fno-signed-char"
        || a == b"-fsigned-char"
        || a == b"-fno-unsigned-char"
    {
        *plain_char_explicit = true;
        invocation.preprocessor.plain_char_unsigned =
            a == b"-funsigned-char" || a == b"-fno-signed-char";
    } else if c_environment_option(arg, &mut invocation.c_environment)
        || trivial_auto_var_init_option(arg, &mut invocation.zero_automatic_variables)
        || ms_anonymous_structs_option(arg, &mut invocation.preprocessor.ms_anonymous_structs)
        || source_lex_option(arg, &mut invocation.preprocessor.source_lex)
        || diagnostic_option(
            arg,
            &mut invocation.preprocessor.extension_warnings,
            &mut invocation.preprocessor.warn_system_headers,
            Some(&mut invocation.ignore_narrowing),
        )
    {
    } else if a == b"--stats" {
        invocation.stats = true;
    } else if a == b"--stats-functions" {
        invocation.function_census = true;
    } else if starts_with(arg, b"-g") {
        let request = debug_info_request(arg);
        if request >= 0 {
            invocation.debug_info = request != 0;
            invocation.debug_types = debug_type_request(arg) != 0;
        }
    } else {
        return Ok(false);
    }
    Ok(true)
}

pub(crate) fn append_macro_undefine(
    command_line: &mut ByteString,
    value: &ByteString,
) -> Result<(), Failure> {
    let mut text = ByteString::concat(b"#undef ", value.as_bytes())?;
    text.append(b"\n")?;
    command_line.append(text.as_bytes())?;
    Ok(())
}

pub(crate) fn append_macro_define(
    command_line: &mut ByteString,
    value: &ByteString,
) -> Result<(), Failure> {
    let equals = value.as_bytes().iter().position(|&c| c == b'=');
    let mut text = if let Some(equals) = equals {
        // GCC evaluates the right substr operand before the left one.
        let right = ByteString::from_bytes(&value.as_bytes()[equals + 1..])?;
        let mut left = ByteString::from_bytes(&value.as_bytes()[..equals])?;
        left.append(b" ")?;
        left.append(right.as_bytes())?;
        left
    } else {
        ByteString::concat(value.as_bytes(), b" 1")?
    };
    text.insert_prefix(b"#define ")?;
    text.append(b"\n")?;
    command_line.append(text.as_bytes())?;
    Ok(())
}

pub(super) fn configure_mode_macros(
    invocation: &mut Invocation,
    optimize_size: bool,
    mut pic_level: u8,
    pie_level: u8,
) -> Result<(), StringError> {
    let mut mode_macros = ByteString::from_bytes(if invocation.optimizer.level > 0 {
        b"#define __OPTIMIZE__ 1\n"
    } else {
        b""
    })?;
    if invocation.optimizer.level == 0 || !invocation.optimizer.optional_inlining {
        mode_macros.append(b"#define __NO_INLINE__ 1\n")?;
    }
    if optimize_size {
        mode_macros.append(b"#define __OPTIMIZE_SIZE__ 1\n")?;
    }
    if is_darwin(invocation.target) && pic_level == 0 {
        pic_level = 2;
    }
    if pic_level != 0 {
        let digit = [b'0' + pic_level];
        let mut text = ByteString::concat(b"#define __PIC__ ", &digit)?;
        text.append(b"\n#define __pic__ ")?;
        text.append(&digit)?;
        text.append(b"\n")?;
        mode_macros.append(text.as_bytes())?;
    }
    if pie_level != 0 {
        let digit = [b'0' + pie_level];
        let mut text = ByteString::concat(b"#define __PIE__ ", &digit)?;
        text.append(b"\n#define __pie__ ")?;
        text.append(&digit)?;
        text.append(b"\n")?;
        mode_macros.append(text.as_bytes())?;
    }
    invocation
        .preprocessor
        .command_line
        .insert_prefix(mode_macros.as_bytes())?;
    Ok(())
}
pub(super) fn source_group_preprocessor<'a>(
    sources: &[Input],
    invocation: &'a Invocation,
) -> &'a PreprocessorOptions {
    if let Some(options) = &invocation.c_preprocessor
        && sources.iter().all(|input| input.inferred_c)
    {
        return options.get();
    }
    &invocation.preprocessor
}
