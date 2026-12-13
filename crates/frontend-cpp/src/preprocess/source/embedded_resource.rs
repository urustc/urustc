//! Translation of dev/src/preprocess/source/embedded_resource.h.

use super::pp_token_h::StablePPToken;
use super::preprocess_error_h::PreprocessError;
use crate::compat::BadAlloc;
use std::fs::File;

// An owned File replaces the descriptor and its negative sentinel. The
// stabilized token records borrow source/arena spellings for `'a`.
pub struct EmbeddedResource<'a> {
    pub(super) suffix_: Vec<StablePPToken<'a>>,
    pub(super) prefix_: Vec<StablePPToken<'a>>,
    pub(super) fd_: Option<File>,
    pub(super) unread_: u64,
    pub(super) location_: u32,
    pub(super) parameter_cursor_: usize,
    pub(super) byte_cursor_: usize,
    pub(super) bytes_buffered_: usize,
    pub(super) bytes_: [u8; 4096],
    pub(super) needs_comma_: bool,
    pub(super) first_: bool,
}

impl EmbeddedResource<'_> {
    pub fn deleted_copy_construct(_other: &Self, unavailable: std::convert::Infallible) -> Self {
        match unavailable {}
    }

    pub fn deleted_copy_assign(
        &mut self,
        _other: &Self,
        unavailable: std::convert::Infallible,
    ) -> &mut Self {
        match unavailable {}
    }
}

/// The two exceptions a resource open or refill can produce.
#[derive(Debug)]
pub enum EmbeddedResourceFailure {
    Allocation(BadAlloc),
    Preprocess(PreprocessError),
}

impl From<BadAlloc> for EmbeddedResourceFailure {
    fn from(error: BadAlloc) -> Self {
        Self::Allocation(error)
    }
}

impl From<PreprocessError> for EmbeddedResourceFailure {
    fn from(error: PreprocessError) -> Self {
        Self::Preprocess(error)
    }
}
