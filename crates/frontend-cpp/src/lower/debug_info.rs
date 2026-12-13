//! Translation of dev/src/lower/debug_info.h.
//! PointerMap owners are reversed physically to retain C++ member destruction
//! order. The active unit lowering is passed explicitly to each demand so
//! DebugInfo holds no back-pointer or raw loan.
#![forbid(unsafe_code)]
use super::pointer_map_h::PointerMap;
use crate::compat::{BadAlloc, RuntimeError, byte_string::StringError};

pub struct DebugInfo {
    pub(super) aliases_: PointerMap,
    pub(super) scopes_: PointerMap,
    pub(super) types_: PointerMap,
}

// Result carries the zero-sized marker; the thrown object is the kind.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum DebugFailure as DebugFailureKind {
        Allocation(BadAlloc),
        Length(RuntimeError),
        OutOfRange(RuntimeError),
    }
}
impl From<BadAlloc> for DebugFailure {
    fn from(e: BadAlloc) -> Self {
        Self::Allocation(e)
    }
}
impl From<StringError> for DebugFailure {
    fn from(e: StringError) -> Self {
        match e {
            StringError::Allocation(e) => Self::Allocation(e),
            StringError::Length(e) => Self::Length(e),
        }
    }
}
