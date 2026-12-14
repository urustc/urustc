//! Translation of dev/src/support/version.h.
#[macro_export]
macro_rules! CPPGM_VERSION {
    () => {
        "0.13.10"
    };
}

/// CPPGM_VERSION as NUL-terminated text, for the C library's version export.
pub const CPPGM_VERSION_TERMINATED: &str = concat!(CPPGM_VERSION!(), "\0");
