//! What a program sees of its target: the configuration, the types whose shape follows the
//! platform's C compiler, and the processor's features.

use std::arch::is_aarch64_feature_detected;
use std::ffi::{c_char, c_int, c_long, c_longlong, c_ulong, c_void};
use std::mem::{align_of, size_of};

const ARCH: &str = if cfg!(target_arch = "aarch64") {
    "aarch64"
} else {
    "another"
};

#[cfg(all(
    target_os = "linux",
    target_env = "gnu",
    target_family = "unix",
    not(target_abi = "llvm")
))]
const SYSTEM: &str = "linux gnu";

#[cfg(not(any(target_feature = "sse2", target_arch = "x86_64")))]
const X86: bool = false;

/// Code for another target needs no meaning here.
#[cfg(target_arch = "x86_64")]
fn only_x86() -> u64 {
    unsafe { core::arch::x86_64::_rdtsc() }
}

macro_rules! sizes {
    ($($of:ty),* $(,)?) => { [$((stringify!($of), size_of::<$of>(), align_of::<$of>())),*] };
}

#[cfg_attr(target_arch = "aarch64", derive(Debug))]
struct Seen(u8);

fn main() {
    println!("{ARCH} {SYSTEM} {X86} {:?}", Seen(1));
    println!(
        "{} {} {}",
        std::env::consts::ARCH,
        std::env::consts::OS,
        std::env::consts::DLL_SUFFIX
    );
    println!(
        "{:?}",
        sizes![
            c_char,
            c_int,
            c_long,
            c_ulong,
            c_longlong,
            *const c_void,
            usize,
            i128,
            f64
        ]
    );
    println!(
        "{}",
        cfg!(target_pointer_width = "64") && cfg!(target_endian = "little")
    );
    println!(
        "{} {}",
        cfg!(target_feature = "neon"),
        cfg!(target_feature = "sve")
    );
    println!(
        "{:?}",
        [8, 16, 32, 64, 128].map(|width| match width {
            8 => cfg!(target_has_atomic = "8"),
            16 => cfg!(target_has_atomic = "16"),
            32 => cfg!(target_has_atomic = "32"),
            64 => cfg!(target_has_atomic = "64"),
            _ => cfg!(target_has_atomic = "128"),
        })
    );
    // `char` has no sign in C on Arm64 Linux.
    println!("{} {}", c_char::MIN, c_char::MAX);
    println!(
        "{}",
        is_aarch64_feature_detected!("neon") && is_aarch64_feature_detected!("asimd")
    );
    println!(
        "{}",
        (3.7f64 as u8, -1.0f32 as u32, f64::NAN as i64, 1e20 as i32) == (3, 0, 0, i32::MAX)
    );
}
