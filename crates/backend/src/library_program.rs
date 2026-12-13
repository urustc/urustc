use crate::compat::{
    BadAlloc,
    byte_string::{ByteString, StringError},
};
use crate::*;

/// The exclusively borrowed C-library program after successful validation.
/// Unlike the standalone fallback, it may still undergo its native optimizer
/// phase. No mutable graph reference escapes before the terminal backend call.
pub(crate) struct LibraryNative<'a>(&'a mut lowir_program_h::Program);

impl<'a> LibraryNative<'a> {
    pub(crate) fn new(program: &'a mut lowir_program_h::Program) -> Self {
        Self(program)
    }

    pub(crate) fn target(&self) -> target_h::Target {
        self.0.target
    }

    pub(crate) fn recover_jump_thunks(&mut self) -> Result<(), allocation_cpp::Error> {
        object_compiler_h::recover_jump_thunks(self.0, mir_h::EhModel::Host)
    }

    pub(crate) fn optimize(
        self,
        options: &optimizer_h::OptimizerOptions,
    ) -> Result<Self, StringError> {
        optimizer_h::optimize_program(self.0, options, None)?;
        Ok(self)
    }

    pub(crate) fn clear_jump_thunks(&mut self) {
        self.0.jump_thunks.clear();
    }

    pub(crate) fn into_program(self) -> &'a mut lowir_program_h::Program {
        self.0
    }

    pub(crate) fn compile_x86(
        self,
        output: &mut object_file_h::ObjectFile,
        error: &mut ByteString,
        level: i32,
        position_independent: bool,
        target: target_h::Target,
    ) -> Result<bool, allocation_cpp::Error> {
        object_compiler_h::compile_object(
            self.0,
            output,
            error,
            None,
            (mir_h::EhModel::Host, level, position_independent),
            (target, true, false),
            emitter_h::X86CodeOptions::default(),
        )
    }
}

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
