//! Translation of dev/src/wasm/backend.cpp.

use super::{
    backend_options_h::Options,
    lowir_program_h::Program,
    lowir_types_h::ExceptionAbi,
    target_model_h::Target,
    wasm_backend_h::build_object,
    wasm_bytes_h::Bytes,
    wasm_mir_h::{Error, ErrorKind, WasmError},
    wasm_object_h::{
        LinkInputs, Object, add_runtime_inputs, link_objects, read_link_inputs, write_assembly,
        write_object,
    },
    wasm_object_validation_cpp::validate_object,
};
use crate::compat::{
    byte_string::{ByteString, StringError},
    output_stream::OutputStream,
    standard_streams::StandardError,
    stdio, vector,
};

fn write_file(path: &ByteString, data: &[u8], error: &mut ByteString) -> Result<bool, StringError> {
    let Some(mut file) = stdio::Stream::open_terminated(path.as_bytes_with_nul(), c"wb") else {
        error.move_assign(ByteString::concat(b"cannot write ", path.as_bytes())?);
        return Ok(false);
    };
    let written = data.is_empty() || file.write(data) == data.len();
    // fclose consumes the stream even if its final flush fails.
    let closed = file.close() == 0;
    if !written || !closed {
        stdio::remove_terminated(path.as_bytes_with_nul());
        error.move_assign(ByteString::concat(b"cannot write ", path.as_bytes())?);
        return Ok(false);
    }
    Ok(true)
}

pub fn compile_object(
    program: &mut Program,
    options: &Options,
    object: &mut Object,
    dump: &mut ByteString,
    error: &mut ByteString,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<bool, Error> {
    Ok(
        build_object(program, options, object, dump, error, cout, cerr)?
            && (options.machine_ir.is_empty()
                || write_file(&options.machine_ir, dump.as_bytes(), error)?),
    )
}

pub fn output_objects(
    inputs: &mut LinkInputs,
    options: &Options,
    relocatable: bool,
    error: &mut ByteString,
) -> Result<bool, Error> {
    let result = (|| -> Result<bool, Error> {
        if !relocatable {
            if options.target == Target::Wasm64 {
                return Err(WasmError::from_literal(
                    b"use an external wasm64 linker to link these objects",
                )?
                .into());
            }
            add_runtime_inputs(inputs, options)?;
        }
        let objects = &inputs.objects;
        if options.assembly_text {
            if objects.len() != 1 || !relocatable {
                return Err(WasmError::from_literal(
                    b"one source input is required for Wasm assembly output",
                )?
                .into());
            }
            let mut text = ByteString::new();
            write_assembly(&objects[0], &mut text)?;
            return Ok(write_file(&options.output, text.as_bytes(), error)?);
        }
        for object in objects {
            validate_object(object)?;
        }
        let mut bytes = Bytes::default();
        if relocatable {
            if objects.len() != 1 {
                return Err(WasmError::from_literal(
                    b"one source input is required for a Wasm object output",
                )?
                .into());
            }
            write_object(&objects[0], &mut bytes)?;
        } else {
            link_objects(objects, options, &mut bytes)?;
        }
        Ok(options.output.is_empty() || write_file(&options.output, &bytes.data, error)?)
    })();
    match result.map_err(Error::into_kind) {
        Err(ErrorKind::Wasm(failure)) => {
            error.assign(failure.0.what().to_bytes())?;
            Ok(false)
        }
        Err(other) => Err(Error::throw(other)),
        Ok(value) => Ok(value),
    }
}

pub fn compile_program(
    program: &mut Program,
    options: &Options,
    error: &mut ByteString,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<bool, Error> {
    let mut object = Object::default();
    let mut dump = ByteString::from_bytes(if program.target == Target::Wasm64 {
        b"machine_ir wasm64 1\n"
    } else {
        b"machine_ir wasm32 1\n"
    })?;
    if !compile_object(program, options, &mut object, &mut dump, error, cout, cerr)? {
        return Ok(false);
    }
    let mut inputs = LinkInputs::default();
    // Keep the local object owned here until the destination can take it.
    vector::reserve_one(&mut inputs.objects)?;
    inputs.objects.push(object);
    let result = (|| -> Result<(), Error> {
        for path in &options.link_inputs {
            read_link_inputs(path, &mut inputs, false)?;
        }
        Ok(())
    })();
    match result.map_err(Error::into_kind) {
        Err(ErrorKind::Wasm(failure)) => {
            error.assign(failure.0.what().to_bytes())?;
            return Ok(false);
        }
        Err(other) => return Err(Error::throw(other)),
        Ok(()) => {}
    }
    // Copy fallible owned fields in C++ declaration order. The raw observers
    // keep their identities and survive this synchronous output demand.
    let mut link = Options {
        target: options.target,
        output: ByteString::from_bytes(options.output.as_bytes())?,
        machine_ir: ByteString::from_bytes(options.machine_ir.as_bytes())?,
        optimization_level: options.optimization_level,
        stats: options.stats,
        undefined_symbol: options.undefined_symbol,
        exports: vector::copy_strings(&options.exports)?,
        link_inputs: vector::copy_strings(&options.link_inputs)?,
        sysroot: ByteString::from_bytes(options.sysroot.as_bytes())?,
        resource_directory: ByteString::from_bytes(options.resource_directory.as_bytes())?,
        cxx_runtime: options.cxx_runtime,
        exceptions: options.exceptions,
        no_standard_libraries: options.no_standard_libraries,
        no_startfiles: options.no_startfiles,
        wasm_stack_size: options.wasm_stack_size,
        general_regs_only: options.general_regs_only,
        wasm_atomics: options.wasm_atomics,
        assembly_text: options.assembly_text,
        wasm_link: options.wasm_link.try_copy()?,
        optimizer: options.optimizer,
        lowir_passes: options.lowir_passes,
    };
    link.cxx_runtime = program.exception_abi == ExceptionAbi::Cxx;
    output_objects(&mut inputs, &link, false, error)
}
