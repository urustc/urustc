//! Translation of dev/src/lowir/text_writer.h.
//! Canonical phases end with object aliases and equivalent-entry facts in declaration order.
use super::lowir_program_h::DefinitionSink;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::vector;
use std::convert::Infallible;
use std::ffi::c_void;

pub use super::lowir_text_writer_cpp::{
    write_program, write_program_file, write_program_file_definitions,
};

pub struct DefinitionStream {
    pub(super) buffer_: ByteString,
    pub(super) spill_: Option<crate::compat::stdio::Stream>,
    pub(super) spilled_: u64,
    pub(super) starts_: Vec<u64>,
    pub(super) order_: Vec<u32>,
    pub(super) failed_: bool,
}
impl Default for DefinitionStream {
    fn default() -> Self {
        Self::new()
    }
}

impl DefinitionStream {
    pub fn new() -> Self {
        Self {
            buffer_: ByteString::new(),
            spill_: None,
            spilled_: 0,
            starts_: Vec::new(),
            order_: Vec::new(),
            failed_: false,
        }
    }
    pub fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }
    pub fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }
    pub fn empty(&self) -> bool {
        self.buffer_.is_empty() && self.spill_.is_none()
    }
}
impl DefinitionSink for DefinitionStream {
    type Error = StringError;
    fn append(
        &mut self,
        program: &mut super::lowir_program_h::Program,
        function: u32,
    ) -> Result<(), StringError> {
        self.append(program, function)
    }
    fn reorder(&mut self, appends: &[u32]) -> Result<(), StringError> {
        vector::assign_copy(&mut self.order_, appends).map_err(StringError::from)
    }
}
