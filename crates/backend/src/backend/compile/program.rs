use super::{
    aarch64_backend_h, aarch64_link_h,
    backend_options_h::Options,
    codegen_error::{Error, ErrorKind},
    file_handle_h::FileHandle,
    linker_h::link_executable,
    lowir_program_h::Program,
    object_file_h::ObjectFile,
    optimizer_h::{OptimizerOptions, optimize_program},
    target_model_h::{is_aarch64, is_darwin, is_wasm},
    wasm_backend_h,
    wasm_mir_h::Error as WasmError,
    wasm_mir_h::ErrorKind as WasmErrorKind,
};
use crate::compat::{
    BadAlloc, byte_string::ByteString, decimal, output_stream::OutputStream,
    standard_streams::StandardError,
};

/// Dispatch the selected target. The native entry is supplied by the owner
/// of the validated program, and is only demanded on the original x86 path.
pub fn compile_program<E>(
    program: &mut Program,
    options: &Options,
    error: &mut ByteString,
    stats_line: Option<&mut ByteString>,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
    compile_native: impl FnOnce(
        &mut Program,
        &Options<'_>,
        &mut ByteString,
        Option<&mut ByteString>,
    ) -> Result<bool, Error>,
) -> Result<bool, E>
where
    E: From<BadAlloc>
        + From<crate::compat::byte_string::StringError>
        + From<Error>
        + From<crate::compat::RuntimeError>,
{
    if program.explicit_target && program.target != options.target {
        error.assign(b"input and output target profiles differ")?;
        return Ok(false);
    }
    if is_aarch64(options.target) {
        if !options.exports.is_empty() || options.wasm_link.requested() {
            error.assign(b"Wasm exports and imports require a Wasm target")?;
            return Ok(false);
        }
        program.target = options.target;
        let result = (|| -> Result<bool, Error> {
            if options.optimization_level != 0 && options.lowir_passes {
                let mut optimization = OptimizerOptions::default();
                if let Some(options) = options.optimizer {
                    optimization = crate::options_copy::copy_optimizer(options)?;
                }
                optimization.level = options.optimization_level;
                if options.general_regs_only {
                    optimization.vectorize = false;
                }
                optimize_program(program, &optimization, None)?;
            }
            let mut objects = Vec::new();
            objects.try_reserve_exact(1).map_err(|_| BadAlloc)?;
            objects.push(ObjectFile::new()?);
            let mut dump = ByteString::new();
            if !options.machine_ir.is_empty() {
                dump.assign(b"machine_ir aarch64 1\n")?;
            }
            let darwin = is_darwin(options.target);
            aarch64_backend_h::compile_object(
                program,
                &mut objects[0],
                (options.optimization_level, darwin),
                (!dump.is_empty()).then_some(&mut dump),
                aarch64_backend_h::ObjectOptions {
                    function_sections: false,
                    host: darwin,
                    minimize_size: options
                        .optimizer
                        .is_some_and(|options| options.minimize_size),
                    contract_float: false,
                    fixed_x18: false,
                    general_regs_only: options.general_regs_only,
                    loaded: false,
                    movable: false,
                    unwind_tables: true,
                },
            )?;
            if !dump.is_empty() {
                let mut file =
                    FileHandle::open_terminated(options.machine_ir.as_bytes_with_nul(), c"wb");
                if file.get().is_null()
                    || file.write(dump.as_bytes()) != dump.len()
                    || !file.close()
                {
                    error.move_assign(ByteString::concat(
                        b"cannot write ",
                        options.machine_ir.as_bytes(),
                    )?);
                    return Ok(false);
                }
            }
            if let Some(stats_line) = stats_line {
                let count = decimal::unsigned((objects[0].symbols.len() - 1) as u64)?;
                stats_line.move_assign(ByteString::concat(
                    b"aarch64 object symbols=",
                    count.as_bytes(),
                )?);
            }
            if options.output.is_empty() {
                return Ok(true);
            }
            for path in &options.link_inputs {
                if !aarch64_link_h::read_input(
                    path,
                    &mut objects,
                    error,
                    is_darwin(options.target),
                )? {
                    return Ok(false);
                }
            }
            link_executable(
                &mut objects,
                &options.output,
                error,
                None,
                options.target,
                !options.no_startfiles,
                true,
            )
        })();
        return match result.map_err(Error::into_kind) {
            Err(ErrorKind::Backend(failure)) => {
                error.assign(failure.0.what().to_bytes())?;
                Ok(false)
            }
            Err(other) => Err(Error::throw(other).into()),
            Ok(value) => Ok(value),
        };
    }
    if is_wasm(options.target) {
        return match wasm_backend_h::compile_program(program, options, error, cout, cerr)
            .map_err(WasmError::into_kind)
        {
            Ok(success) => Ok(success),
            Err(WasmErrorKind::Allocation(failure)) => Err(failure.into()),
            Err(WasmErrorKind::Length(failure)) => Err(E::from(failure)),
            Err(WasmErrorKind::Wasm(failure)) => Err(E::from(failure.0)),
        };
    }
    if !options.sysroot.is_empty()
        || !options.resource_directory.is_empty()
        || options.no_standard_libraries
        || options.no_startfiles
    {
        error.assign(b"target runtime directory/options currently require a Wasm target")?;
        return Ok(false);
    }
    if !options.link_inputs.is_empty() {
        error.assign(b"additional object inputs require a Wasm target")?;
        return Ok(false);
    }
    if !options.exports.is_empty() {
        error.assign(b"explicit function exports require a Wasm target")?;
        return Ok(false);
    }
    compile_native(program, options, error, stats_line).map_err(Into::into)
}
