// SPDX-License-Identifier: Apache-2.0
//! Pinned x86-64 glibc services for steady_clock, getrusage and classic num_put.
#[cfg(not(target_os = "wasi"))]
use super::process_abi::{Rusage, getrusage};
use super::process_abi::{Timespec, clock_time};
use super::stdio::snprintf;

const _: () = assert!(std::mem::size_of::<Timespec>() == 16);

pub fn steady_now() -> i64 {
    let mut time = Timespec { sec: 0, nsec: 0 };
    clock_time(1, &mut time);
    #[cfg(target_os = "wasi")]
    let nanos = i64::from(time.nsec);
    #[cfg(not(target_os = "wasi"))]
    let nanos = time.nsec;
    time.sec.wrapping_mul(1_000_000_000).wrapping_add(nanos)
}
#[cfg(target_os = "wasi")]
pub fn peak_rss() -> i64 {
    0
}

#[cfg(not(target_os = "wasi"))]
pub fn peak_rss() -> i64 {
    let mut usage = Rusage {
        user: [0; 2],
        system: [0; 2],
        maxrss: 0,
        remaining: [0; 13],
    };
    // SAFETY: RUSAGE_SELF (0) succeeds on this host. The whole aligned record is
    // writable, exactly matches glibc, and is not retained by the host service.
    unsafe { getrusage(0, &mut usage) };
    if cfg!(target_os = "macos") {
        usage.maxrss / 1024
    } else {
        usage.maxrss
    }
}

/// `os << value` for a double with default flags in the classic locale:
/// the bytes of the C library's `%.6g` conversion, without the terminator.
/// For example 3.25 gives `3.25`, 1234567 gives `1.23457e+06`, and 1e-7
/// gives `1e-07`. No request is made.
pub fn default_float(value: f64, buffer: &mut [u8; 64]) -> &[u8] {
    // SAFETY: buffer has buffer.len() writable bytes and snprintf writes at
    // most that many, terminator included. The format is a static terminated
    // string with one double conversion, matched by the one f64 argument.
    let written = unsafe {
        snprintf(
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            c"%.6g".as_ptr(),
            value,
        )
    };
    // %.6g needs at most 13 characters; a negative result writes nothing.
    let length = usize::try_from(written).map_or(0, |length| length.min(buffer.len() - 1));
    &buffer[..length]
}
