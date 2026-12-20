use crate::compat::byte_string::ByteString;
use crate::*;

pub(crate) fn build_library_wasm_object(
    program: &mut lowir_program_h::Program,
    target: target_h::Target,
    level: i32,
    object: &mut wasm_object_h::Object,
    dump: &mut ByteString,
    error: &mut ByteString,
) -> Result<bool, wasm_mir_h::Error> {
    let options = backend_options_h::Options {
        target,
        optimization_level: level,
        ..Default::default()
    };
    let mut cout = crate::compat::standard_streams::NullOutputStream;
    let mut stderr = crate::compat::standard_streams::StandardOutputBuffer::null();
    let mut cerr = crate::compat::standard_streams::StandardError::new(&mut stderr);
    wasm_backend_h::build_object(program, &options, object, dump, error, &mut cout, &mut cerr)
}
