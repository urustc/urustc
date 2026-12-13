//! Translation of dev/src/native/target.h.
use std::ffi::CStr;

pub use super::target_parse_h::Target;
pub const kCodeLayoutBytes: u32 = 64;

pub fn host_target() -> Target {
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    return Target::AArch64Linux;
    #[cfg(all(target_vendor = "apple", target_arch = "aarch64"))]
    return Target::AArch64MacOS;
    #[cfg(all(target_vendor = "apple", not(target_arch = "aarch64")))]
    {
        Target::MacOS
    }
    #[cfg(not(any(
        target_vendor = "apple",
        all(target_os = "linux", target_arch = "aarch64")
    )))]
    {
        Target::Linux
    }
}

pub fn target_name(target: Target) -> &'static CStr {
    super::target_model_h::spelling(target)
}

pub use super::target_cpp::parse_target;
