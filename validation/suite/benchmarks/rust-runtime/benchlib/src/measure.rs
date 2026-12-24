//! The CPU clock, the counter of instructions, and the checksums of results.

use std::any::type_name;
use std::ffi::{c_int, c_long, c_ulong};
use std::fs::File;
use std::io::Read;
use std::os::fd::{AsRawFd, FromRawFd};

// No benchmark starts a thread. The clock of the process would advance in whole ticks under a limit of CPU seconds.
const THREAD_CPU_CLOCK: c_int = 3;
#[cfg(target_arch = "x86_64")]
const PERF_EVENT_OPEN: c_long = 298;
#[cfg(target_arch = "aarch64")]
const PERF_EVENT_OPEN: c_long = 241;
const ENABLE: c_ulong = 0x2400;
const DISABLE: c_ulong = 0x2401;
const RESET: c_ulong = 0x2403;

#[repr(C)]
struct Time {
    seconds: i64,
    nanoseconds: i64,
}

unsafe extern "C" {
    fn clock_gettime(clock: c_int, time: *mut Time) -> c_int;
    fn syscall(number: c_long, ...) -> c_long;
    fn ioctl(file: c_int, request: c_ulong, ...) -> c_int;
}

/// The nanoseconds that this thread has spent on a CPU.
pub fn cpu_time() -> u64 {
    let mut time = Time { seconds: 0, nanoseconds: 0 };
    // SAFETY: the C library fills the structure, which has the layout of `struct timespec`.
    let status = unsafe { clock_gettime(THREAD_CPU_CLOCK, &mut time) };
    assert_eq!(status, 0, "the CPU clock is not available");
    time.seconds as u64 * 1_000_000_000 + time.nanoseconds as u64
}

/// The hardware counter of the user instructions of this thread, where the system gives one.
pub struct Counter(Option<File>);

impl Counter {
    pub fn new() -> Self {
        const HARDWARE: u64 = 0;
        const INSTRUCTIONS: u64 = 1;
        const SIZE: u64 = 64;
        // The counter starts disabled and leaves out the kernel and the hypervisor.
        const FLAGS: u64 = 1 | 1 << 5 | 1 << 6;
        let attributes: [u64; 8] = [HARDWARE | SIZE << 32, INSTRUCTIONS, 0, 0, 0, FLAGS, 0, 0];
        let (this_thread, any_cpu, no_group, flags): (c_int, c_int, c_int, c_ulong) = (0, -1, -1, 0);
        // SAFETY: `attributes` is the first version of `struct perf_event_attr`, whose size it names.
        let file = unsafe { syscall(PERF_EVENT_OPEN, attributes.as_ptr(), this_thread, any_cpu, no_group, flags) };
        // SAFETY: a result that is not negative is a new file descriptor, which nothing else owns.
        Counter((file >= 0).then(|| unsafe { File::from_raw_fd(file as c_int) }))
    }

    fn request(&self, request: c_ulong) {
        if let Some(file) = &self.0 {
            // SAFETY: the file is a counter, and these requests take no other argument.
            let status = unsafe { ioctl(file.as_raw_fd(), request, 0) };
            assert_eq!(status, 0, "the counter refuses a request");
        }
    }

    pub fn start(&self) {
        self.request(RESET);
        self.request(ENABLE);
    }

    /// Stops the counter and returns the instructions since its start.
    pub fn stop(&self) -> Option<u64> {
        self.request(DISABLE);
        let mut count = [0; 8];
        self.0.as_ref()?.read_exact(&mut count).expect("the counter's value");
        Some(u64::from_ne_bytes(count))
    }
}

/// A checksum of a result that is text, bytes or a number. Two compilers must agree on it.
pub fn checksum<R>(result: &R) -> Option<u64> {
    fn view<R, T>(result: &R) -> Option<&T> {
        // SAFETY: a type of this name is `T` itself, because a benchmark defines no type of the standard library.
        (type_name::<R>() == type_name::<T>()).then(|| unsafe { &*std::ptr::from_ref(result).cast::<T>() })
    }
    let bytes = view::<R, Vec<u8>>(result).map(Vec::as_slice);
    if let Some(bytes) = bytes.or_else(|| view::<R, String>(result).map(String::as_bytes)) {
        // FNV-1a, whose result does not depend on the standard library.
        let step = |hash: u64, byte: &u8| (hash ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3);
        return Some(bytes.iter().fold(0xcbf2_9ce4_8422_2325, step));
    }
    view::<R, u64>(result).copied().or_else(|| view::<R, usize>(result).map(|&number| number as u64))
}
