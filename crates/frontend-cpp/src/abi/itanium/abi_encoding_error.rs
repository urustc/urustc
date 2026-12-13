//! Translation of dev/src/abi/itanium/abi_encoding_error.h.
use crate::compat::{BadAlloc, RuntimeError};
use std::ffi::CStr;

#[derive(Debug, Clone)]
pub struct EncodingError(pub RuntimeError);
impl EncodingError {
    pub fn from_cstr(message: &CStr) -> Result<Self, BadAlloc> {
        Ok(Self(RuntimeError::new(message.to_bytes())?))
    }
    pub fn from_string(message: &[u8]) -> Result<Self, BadAlloc> {
        Ok(Self(RuntimeError::new(message)?))
    }
}
