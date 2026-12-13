//! Failures shared by assembly input and code generation.
use super::backend_error_h::BackendError;
use super::internal_error_h::InternalError;
use crate::compat::BadAlloc;
use crate::compat::byte_string::StringError;

// Preserve the original distinct exception identities across explicit propagation.
// Result carries the zero-sized marker; the thrown object is the kind.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum Error as ErrorKind {
        Allocation(BadAlloc),
        Backend(BackendError),
        Internal(InternalError),
        String(StringError),
    }
}
impl From<BadAlloc> for Error {
    fn from(e: BadAlloc) -> Self {
        Self::Allocation(e)
    }
}
impl From<BackendError> for Error {
    fn from(e: BackendError) -> Self {
        Self::Backend(e)
    }
}
impl From<InternalError> for Error {
    fn from(e: InternalError) -> Self {
        Self::Internal(e)
    }
}
impl From<StringError> for Error {
    fn from(e: StringError) -> Self {
        match e {
            StringError::Allocation(e) => Self::Allocation(e),
            e => Self::String(e),
        }
    }
}
