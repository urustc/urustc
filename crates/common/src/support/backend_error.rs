//! Translation of dev/src/native/backend_error.h.
use crate::compat::{BadAlloc, RuntimeError};
use std::ffi::CStr;

#[derive(Debug, Clone)]
pub struct BackendError(pub RuntimeError);
impl BackendError {
    pub fn from_cstr(message: &CStr) -> Result<Self, BadAlloc> {
        Ok(Self(RuntimeError::new(message.to_bytes())?))
    }
    pub fn from_string(message: &[u8]) -> Result<Self, BadAlloc> {
        Ok(Self(RuntimeError::new(message)?))
    }
}
