//! Translation of dev/src/support/internal_error.h.

use crate::compat::{BadAlloc, RuntimeError};
use std::ffi::CStr;

pub const CPPGM_EXIT_INTERNAL_ERROR: i32 = 70;

#[derive(Debug, Clone)]
pub struct InternalError {
    // The pinned logic_error and runtime_error own the same byte-message
    // representation. The enclosing type retains the distinct catch identity.
    pub logic_error: RuntimeError,
    location_: u32,
}

impl InternalError {
    pub const kNoLocation: u32 = 0xffff_ffff;

    pub fn from_cstr(message: &CStr, location: u32) -> Result<Self, BadAlloc> {
        Ok(Self {
            logic_error: RuntimeError::new(message.to_bytes())?,
            location_: location,
        })
    }

    pub fn from_string(message: &[u8], location: u32) -> Result<Self, BadAlloc> {
        Ok(Self {
            logic_error: RuntimeError::new(message)?,
            location_: location,
        })
    }

    pub fn has_location(&self) -> bool {
        self.location_ != Self::kNoLocation
    }

    pub fn location(&self) -> u32 {
        self.location_
    }
}
