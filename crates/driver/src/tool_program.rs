use crate::*;
use crate::{
    compat::{
        BadAlloc,
        byte_string::{ByteString, StringError},
    },
    failure::Failure,
};

/// Unread storage for the standalone LowIR tool. The Program stays at its
/// original address through reading, optimization, output and any fallback.
pub(crate) struct ToolLowIr {
    program: lowir_program_h::Program,
    read_attempted: bool,
}

impl ToolLowIr {
    pub(crate) fn new() -> Result<Self, BadAlloc> {
        Ok(Self {
            program: lowir_program_h::Program::new()?,
            read_attempted: false,
        })
    }

    pub(crate) fn read(
        &mut self,
        files: &[ByteString],
        error: &mut ByteString,
    ) -> Result<Option<ReadLowIr<'_>>, lowir_text_parser_cpp::Error> {
        assert!(!self.read_attempted, "standalone LowIR input is read once");
        self.read_attempted = true;
        if !lowir_text_reader_cpp::read_program_files(&mut self.program, files, error, None)? {
            return Ok(None);
        }
        Ok(Some(ReadLowIr(&mut self.program)))
    }
}

/// Exclusive graph loan made only after the original text reader accepts it.
/// Operations either preserve the validated graph, consume the loan, or
/// return the narrower native fallback loan. They never disclose &mut Program.
pub(crate) struct ReadLowIr<'a>(&'a mut lowir_program_h::Program);

impl<'a> ReadLowIr<'a> {
    pub(crate) fn explicit_target(&self) -> Option<target_h::Target> {
        if self.0.explicit_target {
            Some(self.0.target)
        } else {
            None
        }
    }

    pub(crate) fn optimize(
        self,
        options: &optimizer_h::OptimizerOptions,
    ) -> Result<Self, StringError> {
        optimizer_h::optimize_program(self.0, options, None)?;
        Ok(self)
    }

    pub(crate) fn compile(
        self,
        options: &backend_options_h::Options<'_>,
        error: &mut ByteString,
        stats_line: Option<&mut ByteString>,
        cout: &mut dyn crate::compat::output_stream::OutputStream,
        cerr: &mut crate::compat::standard_streams::StandardError<'_>,
    ) -> Result<(bool, Option<NativeFallback<'a>>), Failure> {
        let mut native = false;
        let ok = backend_compile_h::compile_program::<Failure>(
            self.0,
            options,
            error,
            stats_line,
            cout,
            cerr,
            |program, options, error, stats_line| {
                native = true;
                backend_h::compile_program(program, options, error, stats_line)
            },
        )?;
        // Only the rejected native route can need the original graph for
        // the runtime-object fallback. Its compile observers have ended.
        Ok((
            ok,
            if native && !ok {
                Some(NativeFallback(self.0))
            } else {
                None
            },
        ))
    }
}

pub(crate) struct NativeFallback<'a>(&'a mut lowir_program_h::Program);

impl NativeFallback<'_> {
    pub(crate) fn recover_jump_thunks(self) -> Result<Self, allocation_cpp::Error> {
        object_compiler_h::recover_jump_thunks(self.0, mir_h::EhModel::Course)?;
        Ok(self)
    }

    pub(crate) fn compile_runtime_object(
        self,
        output: &mut object_file_h::ObjectFile,
        error: &mut ByteString,
        optimization_level: i32,
        target: target_h::Target,
    ) -> Result<bool, allocation_cpp::Error> {
        object_compiler_h::compile_object(
            self.0,
            output,
            error,
            None,
            (mir_h::EhModel::Course, optimization_level, false),
            (target, true, false),
            emitter_h::X86CodeOptions::default(),
        )
    }
}
