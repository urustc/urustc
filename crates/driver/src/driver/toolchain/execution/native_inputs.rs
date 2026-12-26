use super::*;
pub(super) fn lower_source(
    input: &Input,
    invocation: &Invocation,
    lowering: &ProgramLowering<'_>,
    work: &mut UnitWork,
    (front_ms, start): (&mut f64, i64),
    parse_unit: ParseUnit,
    (cout, cerr): (&mut dyn OutputStream, &mut StandardError<'_>),
) -> Result<bool, Failure> {
    let path = &input.name;
    let options = invocation.source_preprocessor(input);
    lowering.set_optimized_c_source(
        options.language == SourceLanguage::C
            && invocation.optimizer.level != 0
            && invocation.lowir_passes,
    );
    lowering.set_exceptions(options.modes.exceptions);
    lowering.set_zero_automatic_variables(invocation.zero_automatic_variables);
    SyntaxUnit::with_unit(options, path, |u| {
        if !crate::compat::cpp_try!(parse_unit.parse(u)) {
            error_line(u.error().as_bytes(), cout, cerr);
            return Ok(false);
        }
        let bindings = u.counters().bindings;
        let identifiers = u.identifiers_ref();
        let positions = u.positions();
        let result: Result<(), Failure> = (|| -> Result<(), Failure> {
            let mut storage = crate::compat::arena_h::MonotonicArenaStorage::new();
            let graph = crate::compat::cpp_try!(SemanticGraph::new_in(
                storage.monotonic(),
                options.plain_char_unsigned,
                invocation.target,
            ));
            crate::compat::cpp_try!(graph.reserve_names(bindings));
            Analyzer::with_init::<(), Failure>(
                &graph,
                identifiers,
                AnalysisMode::Semantics,
                |mut a| {
                    Analyzer::configure(&a, |analyzer| -> Result<(), Failure> {
                        analyzer.set_source_language(options);
                        analyzer.set_atomics_enabled(options.atomics_enabled);
                        if options.language == SourceLanguage::Cxx {
                            analyzer.set_number_dialect(options.literals);
                        }
                        analyzer.set_hosted(options.hosted);
                        analyzer.set_host_objects(lowering.host_objects());
                        crate::compat::cpp_try!(analyzer.set_cxx_edition(
                            options.cxx_edition,
                            options.diagnose_cxx_extensions(),
                        ));
                        analyzer.set_exceptions(options.modes.exceptions);
                        analyzer.set_constexpr_step_limit(invocation.constexpr_step_limit);
                        analyzer.set_ignore_narrowing(invocation.ignore_narrowing);
                        analyzer.set_source_positions(Some(positions));
                        Ok(())
                    })?;
                    crate::compat::cpp_try!(Analyzer::analyze(&a, u.parsed_tree()));
                    if invocation.dependencies.mode == Mode::SideFile {
                        write_side_dependencies(
                            invocation,
                            path,
                            &u.dependency_headers(invocation.dependencies.include_system)?,
                            cout,
                        )?;
                    }
                    *front_ms += milliseconds_since(start);
                    if invocation.syntax_only {
                        return Ok(());
                    }
                    crate::compat::cpp_try!(lowering.lower_unit(u.parsed_tree(), &graph, &mut a,));
                    #[cfg(not(feature = "telemetry-off"))]
                    {
                        work.specializations = work
                            .specializations
                            .wrapping_add(graph.specializations.get());
                        work.instantiated_classes = work
                            .instantiated_classes
                            .wrapping_add(graph.instantiated_classes.get());
                        work.instantiated_functions = work
                            .instantiated_functions
                            .wrapping_add(graph.instantiated_functions.get());
                        work.instantiated_variables = work
                            .instantiated_variables
                            .wrapping_add(graph.instantiated_variables.get());
                        work.constant_evaluations = work
                            .constant_evaluations
                            .wrapping_add(graph.constant_evaluations.get());
                        work.resolutions = work.resolutions.wrapping_add(graph.resolutions.get());
                        work.candidates = work.candidates.wrapping_add(graph.candidates.get());
                    }
                    #[cfg(feature = "telemetry-off")]
                    {
                        work.specializations
                            .add_counter(graph.specializations.as_ptr());
                        work.instantiated_classes
                            .add_counter(graph.instantiated_classes.as_ptr());
                        work.instantiated_functions
                            .add_counter(graph.instantiated_functions.as_ptr());
                        work.instantiated_variables
                            .add_counter(graph.instantiated_variables.as_ptr());
                        work.constant_evaluations
                            .add_counter(graph.constant_evaluations.as_ptr());
                        work.resolutions.add_counter(graph.resolutions.as_ptr());
                        work.candidates.add_counter(graph.candidates.as_ptr());
                    }
                    Ok(())
                },
            )
        })();
        match result {
            Ok(()) => {}
            Err(Failure::Semantic(e)) => {
                let text = crate::compat::cpp_try!(u.describe(e.location(), e.base.what(),));
                error_line(text.as_bytes(), cout, cerr);
                return Ok(false);
            }
            Err(Failure::Lowering(e)) => {
                let text = crate::compat::cpp_try!(u.describe(e.location(), e.what()));
                error_line(text.as_bytes(), cout, cerr);
                return Ok(false);
            }
            Err(Failure::Internal(e)) => {
                return Err(crate::compat::cpp_try!(u.locate(&e)).into());
            }
            Err(e) => return Err(e),
        }
        Ok(true)
    })
}
pub(super) fn write_unit_lowir(
    program: &Program,
    definitions: Option<&mut DefinitionStream>,
    output: &ByteString,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<bool, Failure> {
    let written = if let Some(definitions) = definitions {
        write_program_file_definitions(program, definitions, output)?
    } else {
        write_program_file(program, output)?
    };
    if !written {
        let text = ByteString::concat(b"cannot write ", output.as_bytes())?;
        error_line(text.as_bytes(), cout, cerr);
    }
    Ok(written)
}
pub(super) fn compile_native_sources(
    sources: &[Input],
    invocation: &Invocation,
    eh_model: EhModel,
    object: &mut ObjectFile,
    lowir_output: Option<&ByteString>,
    parse_unit: ParseUnit,
    (cout, cerr): (&mut dyn OutputStream, &mut StandardError<'_>),
) -> Result<bool, Failure> {
    let start = host_metrics::steady_now();
    let mut program = crate::compat::cpp_try!(Program::new());
    let mut stats = ObjectStats::default();
    stats.clocks = invocation.stats;
    stats.census = invocation.function_census;
    let arm = is_aarch64(invocation.target);
    let options = source_group_preprocessor(sources, invocation);
    let mut front_ms = 0.0;
    let mut work = UnitWork::default();
    let mut input = &sources[0];
    let result = {
        let mut builder = if !arm {
            let mut code = invocation.x86_code;
            if invocation.c_preprocessor.is_some() && invocation.target == Target::Linux {
                code.unwind_tables = native_unwind_tables(invocation, options);
            }
            Some(Owned::try_new_with(|| {
                ObjectBuilder::new(
                    &mut stats,
                    eh_model,
                    (invocation.optimizer.level, invocation.position_independent),
                    invocation.target,
                    invocation.red_zone,
                    invocation.function_sections,
                    code,
                )
            })?)
        } else {
            None
        };
        let mut definitions = DefinitionStream::new();
        let streaming = invocation.optimizer.level == 0 && (!arm || lowir_output.is_some());
        (|| -> Result<bool, Failure> {
            {
                let lowering = crate::compat::cpp_try!(ProgramLowering::new(&mut program));
                if streaming {
                    let stream: &mut dyn LoweringDefinitionSink = if lowir_output.is_some() {
                        &mut definitions
                    } else {
                        builder.as_mut().unwrap().get_mut()
                    };
                    lowering.set_definition_stream(Some(stream));
                }
                lowering.set_object_mode(true);
                lowering.set_c_constant_demand(!invocation.debug_info);
                lowering.set_debug_locations(invocation.debug_info);
                lowering.set_debug_types(invocation.debug_types);
                lowering.set_host_objects(eh_model == EhModel::Host);
                lowering.set_macho_objects(is_darwin(invocation.target));
                lowering.set_optimizing(true);
                lowering.set_strict_aliasing(invocation.strict_aliasing);
                lowering.set_symbol_visibility(
                    invocation.visibility,
                    invocation.visibility_inlines_hidden,
                );
                lowering.set_popcnt(options.popcnt);
                if invocation.whole_source_lto {
                    lowering.merge_inline_variables();
                }
                let mut unit_start = start;
                for (index, source) in sources.iter().enumerate() {
                    input = source;
                    if !lower_source(
                        input,
                        invocation,
                        &lowering,
                        &mut work,
                        (&mut front_ms, unit_start),
                        parse_unit,
                        (cout, cerr),
                    )? {
                        return Ok(false);
                    }
                    if index + 1 != sources.len() {
                        unit_start = host_metrics::steady_now();
                    }
                }
                if invocation.syntax_only {
                    return Ok(true);
                }
                crate::compat::cpp_try!(lowering.finish());
            }
            crate::compat::cpp_try!(optimize_unit(
                &mut program,
                invocation,
                eh_model,
                options.language,
                cout,
                cerr,
            ));
            if let Some(output) = lowir_output {
                return write_unit_lowir(
                    &program,
                    streaming.then_some(&mut definitions),
                    output,
                    cout,
                    cerr,
                );
            }
            crate::compat::cpp_try!(object.path.assign(sources[0].name.as_bytes()));
            object.assembly_text = invocation.x86_code.assembly_text;
            if arm {
                super::super::aarch64_backend_h::compile_object(
                    &mut program,
                    object,
                    (invocation.optimizer.level, invocation.position_independent),
                    None,
                    super::super::aarch64_backend_h::ObjectOptions {
                        function_sections: invocation.function_sections,
                        host: eh_model == EhModel::Host,
                        minimize_size: invocation.optimizer.minimize_size,
                        contract_float: invocation.float_contract == FloatContract::Fast,
                        fixed_x18: invocation.fixed_x18,
                        general_regs_only: invocation.general_regs_only,
                        loaded: false,
                        movable: false,
                        unwind_tables: native_unwind_tables(invocation, options),
                    },
                )?;
            } else {
                builder
                    .as_mut()
                    .unwrap()
                    .get_mut()
                    .finish(&mut program, object)?;
            }
            Ok(true)
        })()
    };
    match result {
        Err(e)
            if matches!(
                e,
                Failure::Preprocess(_)
                    | Failure::Lowering(_)
                    | Failure::Backend(_)
                    | Failure::Encoding(_)
                    | Failure::Limit(_)
            ) =>
        {
            path_error(&input.name, &e, cout, cerr);
            return Ok(false);
        }
        Err(e) => return Err(e),
        Ok(false) => return Ok(false),
        Ok(true) if invocation.syntax_only || lowir_output.is_some() => return Ok(true),
        Ok(true) => {}
    }
    if invocation.stats {
        report_unit(
            &object.path,
            (front_ms, milliseconds_since(start) - front_ms),
            &stats,
            &work,
            object,
            (cout, cerr),
        );
    }
    report_census(&stats, cout, cerr);
    Ok(true)
}
pub fn compile_lowir_unit(
    path: &ByteString,
    invocation: &Invocation,
    eh_model: EhModel,
    object: &mut ObjectFile,
    lowir_output: Option<&ByteString>,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<bool, Failure> {
    let mut program = crate::compat::cpp_try!(Program::new());
    let mut error = ByteString::new();
    let mut files = Vec::new();
    crate::compat::cpp_try!(files.try_reserve_exact(1).map_err(|_| BadAlloc));
    files.push(crate::compat::cpp_try!(ByteString::from_bytes(
        path.as_bytes(),
    )));
    let read = crate::compat::cpp_try!(read_program_files(
        &mut program,
        files.as_slice(),
        &mut error,
        None
    ));
    // The original vector(1,path) temporary dies at the end of the condition's
    // full expression, including a false read, before diagnostic stream work.
    drop(files);
    if !read {
        error_line(error.as_bytes(), cout, cerr);
        return Ok(false);
    }
    if program.explicit_target && program.target != invocation.target {
        return Err(Failure::invocation(
            b"input and output target profiles differ",
        )?);
    }
    program.target = invocation.target;
    if !is_aarch64(invocation.target) {
        crate::compat::cpp_try!(recover_jump_thunks(&mut program, eh_model));
    }
    crate::compat::cpp_try!(optimize_unit(
        &mut program,
        invocation,
        eh_model,
        invocation.preprocessor.language,
        cout,
        cerr,
    ));
    if let Some(output) = lowir_output {
        return write_unit_lowir(&program, None, output, cout, cerr);
    }
    let mut stats = ObjectStats::default();
    stats.clocks = invocation.stats;
    stats.census = invocation.function_census;
    crate::compat::cpp_try!(object.path.assign(path.as_bytes()));
    object.assembly_text = invocation.x86_code.assembly_text;
    if is_aarch64(invocation.target) {
        let result = super::super::aarch64_backend_h::compile_object(
            &mut program,
            object,
            (invocation.optimizer.level, invocation.position_independent),
            None,
            super::super::aarch64_backend_h::ObjectOptions {
                function_sections: invocation.function_sections,
                host: eh_model == EhModel::Host,
                minimize_size: invocation.optimizer.minimize_size,
                contract_float: invocation.float_contract == FloatContract::Fast,
                fixed_x18: invocation.fixed_x18,
                general_regs_only: invocation.general_regs_only,
                loaded: false,
                movable: false,
                unwind_tables: native_unwind_tables(invocation, &invocation.preprocessor),
            },
        );
        return match result.map_err(super::super::codegen_error::Error::into_kind) {
            Ok(()) => Ok(true),
            Err(super::super::codegen_error::ErrorKind::Backend(error)) => {
                Err(Failure::invocation(error.0.what().to_bytes())?)
            }
            Err(error) => Err(super::super::codegen_error::Error::throw(error).into()),
        };
    }
    if !crate::compat::cpp_try!(compile_object(
        &mut program,
        object,
        &mut error,
        Some(&mut stats),
        (
            eh_model,
            invocation.optimizer.level,
            invocation.position_independent
        ),
        (
            invocation.target,
            invocation.red_zone,
            invocation.function_sections
        ),
        invocation.x86_code,
    )) {
        cerr.insert_bytes(cout, b"ERROR: ");
        cerr.insert_bytes(cout, path.as_bytes());
        cerr.insert_bytes(cout, b": ");
        cerr.insert_bytes(cout, error.as_bytes());
        cerr.endl(cout);
        return Ok(false);
    }
    report_census(&stats, cout, cerr);
    Ok(true)
}
pub fn compile_input(
    input: &Input,
    invocation: &Invocation,
    eh_model: EhModel,
    object: &mut ObjectFile,
    lowir_output: Option<&ByteString>,
    parse_unit: ParseUnit,
    (cin, cout, cerr): (
        &mut StandardInput,
        &mut dyn OutputStream,
        &mut StandardError<'_>,
    ),
) -> Result<bool, Failure> {
    if input.kind == InputKind::Assembly {
        if is_aarch64(invocation.target) && is_darwin(invocation.target) {
            return Err(Failure::invocation(
                b"integrated AArch64 Mach-O assembly is unavailable",
            )?);
        }
        let dependencies = &invocation.dependencies;
        let side_file = dependencies.mode == Mode::SideFile;
        let mut headers = Vec::new();
        if !compile_native_assembly(
            &input.name,
            &invocation.preprocessor,
            invocation.target,
            (object, side_file.then_some(&mut headers)),
            dependencies.include_system,
            invocation.x86_code.code16gcc,
            (cin, cout, cerr),
        )? {
            return Ok(false);
        }
        if side_file {
            write_side_dependencies(invocation, &input.name, &headers, cout)?;
        }
        return Ok(true);
    }
    if input.kind == InputKind::LowIR {
        compile_lowir_unit(
            &input.name,
            invocation,
            eh_model,
            object,
            lowir_output,
            cout,
            cerr,
        )
    } else {
        compile_native_sources(
            std::slice::from_ref(input),
            invocation,
            eh_model,
            object,
            lowir_output,
            parse_unit,
            (cout, cerr),
        )
    }
}
pub fn regular_file(path: &ByteString) -> bool {
    stat_path(path_prefix(path)).is_some_and(|s| s.mode & 0o170000 == 0o100000)
}
pub fn check_output(invocation: &Invocation, output: &ByteString) -> Result<(), Failure> {
    let Some(out) = stat_path(path_prefix(output)) else {
        return Ok(());
    };
    if out.mode & 0o170000 != 0o100000 {
        return Ok(());
    }
    for input in &invocation.inputs {
        if input.kind != InputKind::Library
            && let Some(info) = stat_path(path_prefix(&input.name))
            && info.device == out.device
            && info.inode == out.inode
        {
            let mut text =
                crate::compat::cpp_try!(ByteString::concat(b"input file ", input.name.as_bytes(),));
            crate::compat::cpp_try!(text.append(b" is the same as the output file"));
            return Err(crate::compat::cpp_try!(Failure::invocation(
                text.as_bytes(),
            )));
        }
    }
    Ok(())
}
pub(super) fn compile_output_suffix(invocation: &Invocation) -> &'static [u8] {
    if invocation.emit_lowir {
        b".lowir"
    } else if invocation.x86_code.assembly_text {
        b".s"
    } else {
        b".o"
    }
}
pub(super) fn default_output_name(
    invocation: &Invocation,
    input: &Input,
) -> Result<ByteString, StringError> {
    if !invocation.output.is_empty() {
        return ByteString::from_bytes(invocation.output.as_bytes());
    }
    output_name(&input.name, compile_output_suffix(invocation))
}
pub fn default_object_name(source: &ByteString) -> Result<ByteString, StringError> {
    output_name(source, b".o")
}
pub(super) fn output_name(source: &ByteString, suffix: &[u8]) -> Result<ByteString, StringError> {
    let start = if source.as_bytes().iter().rposition(|&c| c == b'/').is_none() {
        0
    } else {
        source.as_bytes().iter().rposition(|&c| c == b'/').unwrap() + 1
    };
    let mut name = crate::compat::cpp_try!(ByteString::from_bytes(&source.as_bytes()[start..]));
    if let Some(dot) = name.as_bytes().iter().rposition(|&c| c == b'.')
        && dot != 0
    {
        name.erase_suffix(dot);
    }
    let mut result = ByteString::from_bytes(name.as_bytes())?;
    result.append(suffix)?;
    Ok(result)
}
pub(super) fn write_side_dependencies(
    invocation: &Invocation,
    path: &ByteString,
    headers: &[ByteString],
    cout: &mut dyn OutputStream,
) -> Result<(), Failure> {
    let options = &invocation.dependencies;
    let source = ByteString::from_bytes(if path.as_bytes() == b"-" {
        b""
    } else {
        path.as_bytes()
    })?;
    let default_target = output_name(path, compile_output_suffix(invocation))?;
    let output = &invocation.output;
    let target = if output.as_bytes().is_empty() || invocation.preprocess_only {
        &default_target
    } else {
        output
    };
    let mut file = ByteString::from_bytes(options.file.as_bytes())?;
    if file.as_bytes().is_empty() {
        file = if output.as_bytes().is_empty() {
            output_name(path, b".d")?
        } else {
            let prefix = output
                .as_bytes()
                .iter()
                .rposition(|&c| c == b'/')
                .map_or(0, |i| i + 1);
            ByteString::concat(
                &output.as_bytes()[..prefix],
                output_name(output, b".d")?.as_bytes(),
            )?
        };
    }
    if file.as_bytes() == b"-" {
        write_make_rule(cout, options, target, &source, headers)?;
        if cout.rdstate() & 5 != 0 {
            return Err(Failure::Io(super::super::tool_errors_h::InputOutputError(
                crate::compat::RuntimeError::new(b"cannot write dependencies to standard output")?,
            )));
        }
        return Ok(());
    }
    if file.as_bytes() == output.as_bytes()
        || (!invocation.preprocess_only && file.as_bytes() == target.as_bytes())
    {
        return Err(Failure::invocation(
            b"dependency file is the same as the primary output",
        )?);
    }
    check_output(invocation, &file)?;
    let mut stream = FileOutput::open(&file)?;
    let written = {
        let mut out = ClassicOutputStream::new(&mut stream);
        write_make_rule(&mut out, options, target, &source, headers)?;
        out.rdstate() & 5 == 0
    };
    if !stream.close() || !written {
        let message = ByteString::concat(b"cannot write ", file.as_bytes())?;
        return Err(Failure::Io(super::super::tool_errors_h::InputOutputError(
            crate::compat::RuntimeError::new(message.as_bytes())?,
        )));
    }
    Ok(())
}
pub fn object_eh_model(output: &ByteString) -> EhModel {
    if ends_with(output, b".obj") {
        EhModel::Course
    } else {
        EhModel::Host
    }
}
pub(super) fn write_native_output(
    object: &ObjectFile,
    output: &ByteString,
    invocation: &Invocation,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<bool, Failure> {
    let mut error = ByteString::new();
    let written = if invocation.x86_code.assembly_text {
        write_elf_assembly(object, output, &mut error, cout)?
    } else if is_darwin(invocation.target) {
        write_macho_object(object, output, &mut error)?
    } else {
        write_elf_object(object, output, &mut error)?
    };
    if written {
        return Ok(true);
    }
    error_line(error.as_bytes(), cout, cerr);
    Ok(false)
}
pub(super) fn compile_lto_object(
    invocation: &Invocation,
    parse_unit: ParseUnit,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, Failure> {
    let sources = source_lto_inputs(invocation)?;
    let output = &invocation.output;
    if output.is_empty() || sources.begin != 0 || sources.end != invocation.inputs.len() {
        return Err(Failure::invocation(
            b"-flto=full -c requires source inputs and an explicit -o",
        )?);
    }
    check_output(invocation, output)?;
    let mut object = ObjectFile::new()?;
    let eh_model = if invocation.x86_code.assembly_text {
        EhModel::Host
    } else {
        object_eh_model(output)
    };
    if !compile_native_sources(
        &invocation.inputs[sources.begin..sources.end],
        invocation,
        eh_model,
        &mut object,
        None,
        parse_unit,
        (cout, cerr),
    )? {
        return Ok(1);
    }
    Ok(
        if write_native_output(&object, output, invocation, cout, cerr)? {
            0
        } else {
            1
        },
    )
}
pub fn compile_mode(
    invocation: &Invocation,
    parse_unit: ParseUnit,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, Failure> {
    if invocation.whole_source_lto {
        return compile_lto_object(invocation, parse_unit, cout, cerr);
    }
    let mut sources = 0usize;
    for input in &invocation.inputs {
        sources += if input.kind != InputKind::Library {
            1
        } else {
            0
        };
    }
    if sources != 1 && !invocation.output.is_empty() {
        return Err(crate::compat::cpp_try!(Failure::invocation(
            b"cannot specify -o with -c and several inputs",
        )));
    }
    for input in &invocation.inputs {
        if input.kind == InputKind::Library {
            continue;
        }
        if input.kind == InputKind::Object {
            return Err(crate::compat::cpp_try!(message(
                b"-c needs source, assembly or LowIR inputs: ",
                &input.name,
            )));
        }
        let mut object = crate::compat::cpp_try!(ObjectFile::new());
        let output = crate::compat::cpp_try!(default_output_name(invocation, input));
        if invocation.emit_lowir {
            crate::compat::cpp_try!(check_output(invocation, &output));
            if !crate::compat::cpp_try!(compile_input(
                input,
                invocation,
                EhModel::Host,
                &mut object,
                Some(&output),
                parse_unit,
                (cin, cout, cerr),
            )) {
                return Ok(1);
            }
            continue;
        }
        if !crate::compat::cpp_try!(compile_input(
            input,
            invocation,
            if invocation.x86_code.assembly_text {
                EhModel::Host
            } else {
                object_eh_model(&output)
            },
            &mut object,
            None,
            parse_unit,
            (cin, cout, cerr),
        )) {
            return Ok(1);
        }
        crate::compat::cpp_try!(check_output(invocation, &output));
        if !write_native_output(&object, &output, invocation, cout, cerr)? {
            return Ok(1);
        }
    }
    Ok(0)
}
pub fn find_library(invocation: &Invocation, name: &ByteString) -> Result<ByteString, Failure> {
    for directory in &invocation.library_paths {
        let mut base = crate::compat::cpp_try!(ByteString::concat(
            directory.as_bytes(),
            if ends_with(directory, b"/") {
                b""
            } else {
                b"/"
            },
        ));
        crate::compat::cpp_try!(base.append(b"lib"));
        crate::compat::cpp_try!(base.append(name.as_bytes()));
        for suffix in [b".o" as &[u8], b".obj", b".a"] {
            if suffix == b".a" && !is_wasm(invocation.target) && !is_aarch64(invocation.target) {
                continue;
            }
            let regular = {
                let path = crate::compat::cpp_try!(ByteString::concat(base.as_bytes(), suffix));
                regular_file(&path)
            };
            if regular {
                return Ok(crate::compat::cpp_try!(ByteString::concat(
                    base.as_bytes(),
                    suffix,
                )));
            }
        }
    }
    Err(crate::compat::cpp_try!(message(
        b"library not found: -l",
        name,
    )))
}
pub(super) fn host_link_mode(
    invocation: &Invocation,
    parse_unit: ParseUnit,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, Failure> {
    let output = ByteString::from_bytes(if invocation.output.is_empty() {
        b"a.out"
    } else {
        invocation.output.as_bytes()
    })?;
    check_output(invocation, &output)?;
    let mut command = host_link_command()?;
    if !is_darwin(invocation.target)
        && !invocation.host_link.shared
        && invocation.host_link.pie == 0
    {
        vector::emplace_string_bytes(&mut command, b"-no-pie")?;
    }
    if invocation.pthread {
        vector::emplace_string_bytes(&mut command, b"-pthread")?;
    }
    if invocation.no_startfiles && invocation.no_standard_libraries {
        vector::emplace_string_bytes(&mut command, b"-nostdlib")?;
    } else if invocation.no_standard_libraries {
        vector::emplace_string_bytes(&mut command, b"-nodefaultlibs")?;
    } else if invocation.no_startfiles {
        vector::emplace_string_bytes(&mut command, b"-nostartfiles")?;
    }
    for directory in &invocation.library_paths {
        vector::push(
            &mut command,
            ByteString::concat(b"-L", directory.as_bytes())?,
        )?;
    }
    vector::emplace_string_bytes(&mut command, b"-o")?;
    vector::push_string_copy(&mut command, &output)?;

    let sources = source_lto_inputs(invocation)?;
    let options = &invocation.host_link.arguments;
    let mut option = 0;
    let append_options = |before: usize,
                          option: &mut usize,
                          command: &mut Vec<ByteString>|
     -> Result<(), StringError> {
        while *option < options.len() && options[*option].before_input == before {
            let value = &options[*option].value;
            *option += 1;
            vector::push_string_copy(command, value)?;
        }
        Ok(())
    };
    let mut temporary = HostLinkObjects::default();
    let mut next = 0;
    while next != invocation.inputs.len() {
        append_options(next, &mut option, &mut command)?;
        let input = &invocation.inputs[next];
        if input.kind == InputKind::Object || input.kind == InputKind::Library {
            let argument = if input.kind == InputKind::Library {
                ByteString::concat(b"-l", input.name.as_bytes())?
            } else {
                ByteString::from_bytes(input.name.as_bytes())?
            };
            vector::push(&mut command, argument)?;
            next += 1;
            continue;
        }
        let mut object = ObjectFile::new()?;
        if next == sources.begin {
            if option < options.len() && options[option].before_input < sources.end {
                return Err(Failure::invocation(
                    b"-flto=full cannot combine sources separated by link flags",
                )?);
            }
            if !compile_native_sources(
                &invocation.inputs[sources.begin..sources.end],
                invocation,
                EhModel::Host,
                &mut object,
                None,
                parse_unit,
                (cout, cerr),
            )? {
                return Ok(1);
            }
            next = sources.end;
        } else {
            if !compile_input(
                input,
                invocation,
                EhModel::Host,
                &mut object,
                None,
                parse_unit,
                (cin, cout, cerr),
            )? {
                return Ok(1);
            }
            next += 1;
        }
        let path = temporary.add()?;
        if !write_native_output(&object, path, invocation, cout, cerr)? {
            return Ok(1);
        }
        vector::push_string_copy(&mut command, path)?;
    }
    append_options(invocation.inputs.len(), &mut option, &mut command)?;
    run_host_linker(&command)
}
