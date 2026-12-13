//! Translation of dev/src/native/mir/mir_writer.h.
use crate::compat::byte_string::ByteString;
use crate::file_handle_h::FileHandle;
use crate::lowir_program_h::Program;

pub use crate::mir_writer_cpp::append_mir_float;

// Rust callers spell the C++ header's default target (Target::Linux) explicitly.

// The writer borrows the program and the FILE owner through Drop. The owner
// holds a null FILE when machine-IR output is disabled.
pub struct MirWriter<'a> {
    pub(super) program_: &'a Program,
    pub(super) file_: &'a mut FileHandle,
    pub(super) text_: ByteString,
    pub(super) ok_: bool,
}
