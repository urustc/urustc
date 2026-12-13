//! Translation of dev/src/preprocess/source/source_buffer.h.

use super::tool_errors_h::{InputOutputError, LimitError};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::{BadAlloc, RuntimeError};

#[derive(Clone, Copy)]
pub struct SourceTranslation {
    pub c_line_endings: bool,
    pub trigraphs: bool,
    pub spaced_splices: bool,
}

impl Default for SourceTranslation {
    fn default() -> Self {
        Self {
            c_line_endings: false,
            trigraphs: true,
            spaced_splices: false,
        }
    }
}

pub struct SourceBuffer {
    pub(crate) bytes_: ByteString,
    pub(crate) begin_: u32,
    pub(crate) translation_: SourceTranslation,
}

impl SourceBuffer {
    #[inline]
    pub fn data(&self) -> &[u8] {
        self.bytes_.as_bytes_with_nul()
    }
    /// Scan source bytes using a class that excludes the terminating NUL.
    #[inline(always)]
    pub fn scan_classified(&self, offset: usize, classes: &[u8; 256], mask: u8) -> (usize, u8, u8) {
        self.bytes_.scan_classified(offset, classes, mask)
    }

    #[inline]
    pub fn size(&self) -> u32 {
        self.bytes_.len() as u32
    }
    #[inline]
    pub fn begin_offset(&self) -> u32 {
        self.begin_
    }
    pub fn translation(&self) -> SourceTranslation {
        self.translation_
    }
}

pub(crate) struct TokenTextTag;

#[repr(C)]
pub struct SourcePosition {
    pub line: usize,
    pub column: usize,
}

pub struct SourceLineCursor<'a> {
    pub(crate) source_: &'a SourceBuffer,
    pub(crate) offset_: u32,
    pub(crate) line_start_: u32,
    pub(crate) line_: usize,
}

#[derive(Debug)]
pub struct SourceError {
    pub runtime_error: RuntimeError,
    offset_: u32,
}

impl SourceError {
    #[cold]
    #[inline(never)]
    pub fn new(offset: u32, message: &[u8]) -> Result<Self, BadAlloc> {
        Ok(Self {
            runtime_error: RuntimeError::new(message)?,
            offset_: offset,
        })
    }
    pub fn offset(&self) -> u32 {
        self.offset_
    }
}

pub use super::source_buffer_cpp::FormatSourceError;

// Explicit exception sums replace C++ propagation without catch/exit changes.
// Result carries each family's zero-sized marker; the thrown object is its kind.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum SourceFailure as SourceFailureKind {
        Allocation(BadAlloc),
        String(StringError),
        Limit(LimitError),
        InputOutput(InputOutputError),
        Lexical(SourceError),
    }
}

crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum ReadSourceFailure<E: ReadSourceThrown> as ReadSourceFailureKind {
        Source(SourceFailure),
        Stream(E),
    }
}
// One slot per stream error type that an InputStreamBuffer in this crate reports.
crate::compat::thrown_slot!(
    crate::compat::file_input::FileReadFailure
        => ReadSourceFailureKind<crate::compat::file_input::FileReadFailure>
);
crate::compat::thrown_slot!(
    std::convert::Infallible => ReadSourceFailureKind<std::convert::Infallible>
);
// The validation probes read from a stream that reports a byte as its error.
crate::compat::thrown_slot!(u8 => ReadSourceFailureKind<u8>);
