//! Translation of dev/src/aarch64/error.h.
use super::backend_error_h::BackendError;
use crate::compat::BadAlloc;
use crate::compat::byte_string::ByteString;

#[derive(Debug)]
pub struct AArch64Error(BackendError);

impl AArch64Error {
    pub fn new(message: &ByteString) -> Result<Self, BadAlloc> {
        Ok(Self(BackendError::from_string(message.as_bytes())?))
    }
}

impl From<AArch64Error> for super::allocation_cpp::Error {
    fn from(error: AArch64Error) -> Self {
        Self::Backend(error.0)
    }
}
