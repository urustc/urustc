//! Translation of dev/src/support/tool_errors.h.

use crate::compat::{BadAlloc, RuntimeError};
use std::ffi::CStr;

#[derive(Debug)]
pub struct InvocationError(pub RuntimeError);

impl InvocationError {
    pub fn from_cstr(message: &CStr) -> Result<Self, BadAlloc> {
        Ok(Self(RuntimeError::new(message.to_bytes())?))
    }

    pub fn from_string(message: &[u8]) -> Result<Self, BadAlloc> {
        Ok(Self(RuntimeError::new(message)?))
    }
}

#[derive(Debug)]
pub struct InputOutputError(pub RuntimeError);

impl InputOutputError {
    pub fn from_cstr(message: &CStr) -> Result<Self, BadAlloc> {
        Ok(Self(RuntimeError::new(message.to_bytes())?))
    }

    pub fn from_string(message: &[u8]) -> Result<Self, BadAlloc> {
        Ok(Self(RuntimeError::new(message)?))
    }
}

#[derive(Debug)]
pub struct LimitError(pub RuntimeError);

impl LimitError {
    pub fn from_cstr(message: &CStr) -> Result<Self, BadAlloc> {
        Ok(Self(RuntimeError::new(message.to_bytes())?))
    }

    pub fn from_string(message: &[u8]) -> Result<Self, BadAlloc> {
        Ok(Self(RuntimeError::new(message)?))
    }
}
