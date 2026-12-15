use super::{Failure, Invocation, SourceFiles};
use std::{ffi::OsString, io, process::ExitCode};
use urc_lowir::lowir_program_h::Program;

pub type CompileObject = fn(Program, u32) -> io::Result<Vec<u8>>;

/// A parsed request owns all crate, source graph and output options.
pub struct Request(Invocation);

pub struct CompileError(Failure);

impl Request {
    pub fn parse(args: impl Iterator<Item = OsString>) -> Result<Self, CompileError> {
        Invocation::parse(args).map(Self).map_err(CompileError)
    }

    /// The emitter receives the complete, owned graph only for object output.
    pub fn run(mut self, files: &dyn SourceFiles, emit: CompileObject) -> Result<(), CompileError> {
        self.0.compile_object = Some(emit);
        self.0.run(files).map_err(CompileError)
    }
}

impl CompileError {
    pub fn report(self) -> ExitCode {
        super::report(Err(self.0))
    }
}
