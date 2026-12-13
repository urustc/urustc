//! Flatten exception alternatives at the program/function recursive demand
//! boundary without boxing, allocating, changing payloads, or restoring state.
use crate::compat::byte_string::StringError;
use crate::{
    allocation_cpp::Error as StreamError,
    allocation_cpp::ErrorKind as StreamErrorKind,
    debug_info_h::{DebugFailure, DebugFailureKind},
    function_lowering_cpp::{EmissionFailure, EmissionFailureKind},
    program_lowering_cpp::{ReleaseFailure, ReleaseFailureKind},
    source_inlining_cpp::SourceInliningFailure,
    symbol_lowering_cpp::SymbolFailure,
};
impl From<ReleaseFailure> for SymbolFailure {
    fn from(value: ReleaseFailure) -> Self {
        match value.into_kind() {
            ReleaseFailureKind::Symbol(value) => value,
            ReleaseFailureKind::Stream(value) => value.into(),
            ReleaseFailureKind::Source(SourceInliningFailure::Allocation(value)) => {
                Self::Allocation(value)
            }
            ReleaseFailureKind::Source(SourceInliningFailure::Length(value)) => {
                Self::String(StringError::Length(value))
            }
            ReleaseFailureKind::Source(SourceInliningFailure::Lowering(value)) => {
                Self::Lowering(value)
            }
        }
    }
}
impl From<EmissionFailure> for SymbolFailure {
    fn from(value: EmissionFailure) -> Self {
        match value.into_kind() {
            EmissionFailureKind::Internal(value) => Self::Internal(value),
            EmissionFailureKind::Symbol(value) => value,
            EmissionFailureKind::Debug(value) => value.into(),
            EmissionFailureKind::Release(value) => value.into(),
            EmissionFailureKind::Stream(value) => value.into(),
        }
    }
}

impl From<DebugFailure> for SymbolFailure {
    fn from(value: DebugFailure) -> Self {
        match value.into_kind() {
            DebugFailureKind::Allocation(value) => Self::Allocation(value),
            DebugFailureKind::Length(value) => Self::String(StringError::Length(value)),
            value @ DebugFailureKind::OutOfRange(_) => Self::Debug(DebugFailure::throw(value)),
        }
    }
}
impl From<StreamError> for SymbolFailure {
    fn from(value: StreamError) -> Self {
        match value.into_kind() {
            StreamErrorKind::Allocation(value) => Self::Allocation(value),
            StreamErrorKind::String(value) => value.into(),
            StreamErrorKind::Internal(value) => Self::Internal(value),
            value @ StreamErrorKind::Backend(_) => Self::Stream(StreamError::throw(value)),
        }
    }
}
