use super::{
    asm_model_h::{AO_EXIT_TAG, AO_FLAG, AP_NORETURN, kNoId},
    backend_options_h::Options,
    lowir_program_h::{Program, order_as_written},
    lowir_types_h::storage_bytes,
    machine_wide_helpers_h::legalize_wide_helpers,
    optimizer_cpp::optimize_program,
    optimizer_h::{OptimizerOptions, OptimizerStats},
    target_model_h::{Target, has_gnu_sincos},
    wasm_mir_h::{Error, ErrorKind, WasmError},
    wasm_object_h::{Object, make_object, prepare_finalizers},
};
use crate::compat::{
    byte_string::{ByteString, StringError},
    output_stream::OutputStream,
    standard_streams::StandardError,
};
use crate::options_copy::copy_optimizer;
#[cfg(not(feature = "telemetry-off"))]
use crate::{compat::host_metrics, optimizer_cpp::describe_stats};

fn only_empty_assembly(program: &Program) -> bool {
    if program.assembly.is_null() {
        return true;
    }
    let assembly = program.assembly.get().unwrap();
    if !assembly.functions.is_empty() || !assembly.globals.is_empty() {
        return false;
    }
    for definition in &assembly.templates {
        let definition = &definition.base_;
        if definition.clobber_count != 0
            || definition.piece_count != 0
            || definition.properties & AP_NORETURN != 0
        {
            return false;
        }
        for i in 0..definition.operand_count {
            let operand = &assembly.operands[definition.first_operand.wrapping_add(i) as usize];
            let base = &operand.base_;
            if base.output != kNoId
                && (base.input == kNoId
                    || base.input_storage
                    || base.flags & (AO_FLAG | AO_EXIT_TAG) != 0
                    || storage_bytes(operand.r#type) > 8)
            {
                return false;
            }
        }
    }
    true
}

pub fn optimize_object_program(
    program: &mut Program,
    options: &Options,
    stats: Option<&mut OptimizerStats>,
) -> Result<(), StringError> {
    order_as_written(program)?;
    if !options.lowir_passes {
        return Ok(());
    }
    let mut optimization = OptimizerOptions::default();
    if let Some(options) = options.optimizer {
        optimization = copy_optimizer(options)?;
    }
    optimization.level = options.optimization_level;
    optimization.has_gnu_sincos = has_gnu_sincos(program.target);
    optimize_program(program, &optimization, stats)?;
    order_as_written(program)?;
    Ok(())
}

pub fn build_object(
    program: &mut Program,
    options: &Options,
    object: &mut Object,
    dump: &mut ByteString,
    error: &mut ByteString,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<bool, Error> {
    if !program.explicit_target || program.target != options.target {
        error.assign(b"Wasm compilation requires a matching explicit LowIR target profile")?;
        return Ok(false);
    }
    if options.target != Target::Wasm64 && !options.assembly_text && !only_empty_assembly(program) {
        error.assign(b"assembly is not supported by this Wasm profile")?;
        return Ok(false);
    }
    #[cfg(feature = "telemetry-off")]
    let _ = (cout, cerr);
    let result = (|| -> Result<bool, Error> {
        let mut stats = OptimizerStats::default();
        optimize_object_program(program, options, Some(&mut stats))?;
        #[cfg(not(feature = "telemetry-off"))]
        let object_start = host_metrics::steady_now();
        prepare_finalizers(program)?;
        if !legalize_wide_helpers(program)? {
            return Err(
                WasmError::from_literal(b"conflicting Wasm arithmetic helper identity")?.into(),
            );
        }
        make_object(program, options, object, dump)?;
        #[cfg(not(feature = "telemetry-off"))]
        if options.stats {
            cerr.insert_bytes(cout, describe_stats(&stats)?.as_bytes());
            cerr.endl(cout);
            let object_ms =
                host_metrics::steady_now().wrapping_sub(object_start) as f64 / 1_000_000.0;
            let mut buffer = [0; 64];
            cerr.insert_bytes(cout, b"cppgm wasm object stats: functions=");
            cerr.insert_size(cout, object.functions.len());
            cerr.insert_bytes(cout, b" optimize_ms=");
            cerr.insert_bytes(
                cout,
                host_metrics::default_float(stats.optimize_ms, &mut buffer),
            );
            cerr.insert_bytes(cout, b" object_ms=");
            cerr.insert_bytes(cout, host_metrics::default_float(object_ms, &mut buffer));
            cerr.endl(cout);
        }
        Ok(true)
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
