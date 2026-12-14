use super::emitter_h::EmitStats;
use super::lowir_program_h::DefinitionSink;
use super::object_compiler_cpp::ObjectCompiler;
use super::selector_h::SelectStats;
use super::telemetry_h::{Counter, Milliseconds};
use crate::compat::owned::Owned;
use std::convert::Infallible;

#[derive(Default)]
pub struct ObjectStats {
    pub clocks: bool,
    pub census: bool,
    pub census_lines: Vec<crate::compat::byte_string::ByteString>,
    pub select: SelectStats,
    pub emit: EmitStats,
    pub select_ms: Milliseconds,
    pub encode_ms: Milliseconds,
    pub sections: Counter,
    pub symbols: Counter,
    pub relocations: Counter,
    pub landings: Counter,
    pub lsdas: Counter,
    pub unwind_bytes: Counter,
    pub pruned_functions: Counter,
}
pub struct ObjectBuilder<'a> {
    pub(super) compiler_: Owned<ObjectCompiler<'a>>,
}
impl ObjectBuilder<'_> {
    pub fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }
    pub fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }
}
impl DefinitionSink for ObjectBuilder<'_> {
    type Error = super::allocation_cpp::Error;
    fn append(
        &mut self,
        program: &mut super::lowir_program_h::Program,
        function: u32,
    ) -> Result<(), Self::Error> {
        self.append_definition(program, function)
    }
    fn needs_boundaries(&self) -> bool {
        true
    }
    fn reads_jump_thunks(&self) -> bool {
        true
    }
}
pub use super::object_compiler_cpp::{compile_object, recover_jump_thunks};
