//! Translation of dev/src/preprocess/preprocess_error.h.

use crate::compat::{BadAlloc, RuntimeError};
use std::ffi::CStr;

#[derive(Debug)]
pub struct PreprocessError {
    pub runtime_error: RuntimeError,
    location_: u32,
}

impl PreprocessError {
    pub fn new(location: u32, message: &CStr) -> Result<Self, BadAlloc> {
        Ok(Self {
            runtime_error: RuntimeError::new(message.to_bytes())?,
            location_: location,
        })
    }

    pub fn location(&self) -> u32 {
        self.location_
    }
}
