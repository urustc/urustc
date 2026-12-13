//! Translation of dev/src/native/object/object_compiler.h.
use super::emitter_h::EmitStats;
use super::lowir_program_h::DefinitionSink;
use super::object_compiler_cpp::ObjectCompiler;
use super::selector_h::SelectStats;
use super::telemetry_h::{Counter, Milliseconds};
use crate::compat::owned::Owned;
use std::convert::Infallible;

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
impl Default for ObjectStats {
    fn default() -> Self {
        Self {
            clocks: false,
            census: false,
            census_lines: Vec::new(),
            select: SelectStats::default(),
            emit: EmitStats::default(),
            select_ms: zero_milliseconds(),
            encode_ms: zero_milliseconds(),
            sections: zero_counter(),
            symbols: zero_counter(),
            relocations: zero_counter(),
            landings: zero_counter(),
            lsdas: zero_counter(),
            unwind_bytes: zero_counter(),
            pruned_functions: zero_counter(),
        }
    }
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
// Source virtual inline bodies belong to this mapped header; the forwarding
// append body is supplied by object_compiler.cpp through append_definition.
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

fn zero_milliseconds() -> Milliseconds {
    #[cfg(not(feature = "telemetry-off"))]
    {
        0.0
    }
    #[cfg(feature = "telemetry-off")]
    {
        Milliseconds::from_value(0.0)
    }
}
fn zero_counter() -> Counter {
    #[cfg(not(feature = "telemetry-off"))]
    {
        0
    }
    #[cfg(feature = "telemetry-off")]
    {
        Counter::from_value(0)
    }
}
