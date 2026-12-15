use super::{Failure, Invocation, SourceFiles};
use std::{ffi::OsString, io, path::Path, process::ExitCode};
use urc_common::target_model_h::Target;
use urc_lowir::lowir_program_h::Program;

/// A parsed request owns all crate, source graph and output options.
pub struct Request(Invocation);

pub struct CompileError(Failure);

impl Request {
    /// The Rust ABI and assembly checks currently support Linux x86-64.
    pub const TARGET: Target = Target::Linux;

    pub fn parse(args: impl Iterator<Item = OsString>) -> Result<Self, CompileError> {
        Invocation::parse(args).map(Self).map_err(CompileError)
    }

    /// The emitter receives the complete, owned graph only for object output.
    /// The caller owns object output. A missing path denotes standard output.
    pub fn run(
        self,
        files: &dyn SourceFiles,
        emit: impl FnOnce(Program, u32, Option<&Path>) -> io::Result<()>,
    ) -> Result<(), CompileError> {
        self.0
            .run(files, |writer, level, path| {
                emit(writer.into_program()?, level, path)
            })
            .map_err(CompileError)
    }
}

impl CompileError {
    pub fn report(self) -> ExitCode {
        super::report(Err(self.0))
    }
}
