//! The CPU clock, the counter of instructions, and the checksums of results.

use std::any::Any;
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

impl Default for Counter {
    fn default() -> Self {
        Self::new()
    }
}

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

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x100_0000_01b3;

fn fnv_update(hash: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(hash, |acc, &byte| (acc ^ u64::from(byte)).wrapping_mul(FNV_PRIME))
}

/// FNV-1a checksum over a borrowed byte slice, independent of standard library Hasher internals.
pub fn checksum_bytes(bytes: &[u8]) -> u64 {
    fnv_update(FNV_OFFSET, bytes)
}

fn tagged_bytes(tag: u8, bytes: &[u8]) -> u64 {
    let seeded = fnv_update(FNV_OFFSET, &[tag]);
    fnv_update(seeded, bytes)
}

/// Safe, type-directed checksum for owned `'static` benchmark results via `Any::downcast_ref`.
///
/// Returns `None` for opaque or unrecognized types; callers with borrowed or custom results
/// should register an explicit comparator via `BenchmarkGroup::register_benchmark_checked`.
pub fn checksum_any(result: &dyn Any) -> Option<u64> {
    if let Some(bytes) = result.downcast_ref::<Vec<u8>>() {
        return Some(checksum_bytes(bytes));
    }
    if let Some(text) = result.downcast_ref::<String>() {
        return Some(checksum_bytes(text.as_bytes()));
    }
    if let Some(bytes) = result.downcast_ref::<&'static [u8]>() {
        return Some(checksum_bytes(bytes));
    }
    if let Some(text) = result.downcast_ref::<&'static str>() {
        return Some(checksum_bytes(text.as_bytes()));
    }
    if let Some(bytes) = result.downcast_ref::<Box<[u8]>>() {
        return Some(checksum_bytes(bytes));
    }
    if let Some(text) = result.downcast_ref::<Box<str>>() {
        return Some(checksum_bytes(text.as_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<u64>() {
        return Some(n);
    }
    if let Some(&n) = result.downcast_ref::<usize>() {
        return Some(n as u64);
    }
    if let Some(&n) = result.downcast_ref::<u8>() {
        return Some(tagged_bytes(1, &n.to_le_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<u16>() {
        return Some(tagged_bytes(2, &n.to_le_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<u32>() {
        return Some(tagged_bytes(3, &n.to_le_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<u128>() {
        return Some(tagged_bytes(4, &n.to_le_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<i8>() {
        return Some(tagged_bytes(5, &n.to_le_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<i16>() {
        return Some(tagged_bytes(6, &n.to_le_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<i32>() {
        return Some(tagged_bytes(7, &n.to_le_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<i64>() {
        return Some(tagged_bytes(8, &n.to_le_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<i128>() {
        return Some(tagged_bytes(9, &n.to_le_bytes()));
    }
    if let Some(&n) = result.downcast_ref::<isize>() {
        return Some(tagged_bytes(10, &(n as i64).to_le_bytes()));
    }
    if let Some(&b) = result.downcast_ref::<bool>() {
        return Some(tagged_bytes(11, &[u8::from(b)]));
    }
    if let Some(&f) = result.downcast_ref::<f32>() {
        return Some(tagged_bytes(12, &f.to_bits().to_le_bytes()));
    }
    if let Some(&f) = result.downcast_ref::<f64>() {
        return Some(tagged_bytes(13, &f.to_bits().to_le_bytes()));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{checksum_any, checksum_bytes};

    #[test]
    fn custom_types_with_std_short_names_are_not_confused() {
        #[allow(dead_code)]
        struct String(std::vec::Vec<u8>);
        #[allow(dead_code)]
        struct Vec<T>(T);
        #[allow(non_camel_case_types, dead_code)]
        struct u64(usize);

        assert_eq!(checksum_any(&String(b"abc".to_vec())), None);
        assert_eq!(checksum_any(&Vec(123u8)), None);
        assert_eq!(checksum_any(&u64(42)), None);
    }

    #[test]
    fn borrowed_bytes_and_owned_bytes_match() {
        let local = std::string::String::from("hello world");
        let borrowed: &[u8] = local.as_bytes();
        assert_eq!(checksum_bytes(borrowed), checksum_any(&local).unwrap());
        assert_eq!(checksum_bytes(borrowed), checksum_any(&local.clone().into_bytes()).unwrap());
        assert_eq!(checksum_bytes(b"hello world"), checksum_any(&"hello world").unwrap());
        assert_eq!(checksum_bytes(b"hello world"), checksum_any(&(&b"hello world"[..])).unwrap());
    }

    #[test]
    fn numeric_widths_and_floats_are_checksummed_safely() {
        assert_eq!(checksum_any(&42u64), Some(42));
        assert_eq!(checksum_any(&42usize), Some(42));
        assert!(checksum_any(&7u8).is_some());
        assert!(checksum_any(&7u16).is_some());
        assert!(checksum_any(&7u32).is_some());
        assert!(checksum_any(&7u128).is_some());
        assert!(checksum_any(&-7i8).is_some());
        assert!(checksum_any(&-7i16).is_some());
        assert!(checksum_any(&-7i32).is_some());
        assert!(checksum_any(&-7i64).is_some());
        assert!(checksum_any(&-7i128).is_some());
        assert!(checksum_any(&-7isize).is_some());
        assert!(checksum_any(&true).is_some());
        assert_ne!(checksum_any(&true), checksum_any(&false));
        assert_ne!(checksum_any(&7u8), checksum_any(&7u16));
        assert_ne!(checksum_any(&7u32), checksum_any(&7i32));
        assert_ne!(checksum_any(&1.5f32), checksum_any(&2.5f32));
        assert_ne!(checksum_any(&1.5f64), checksum_any(&2.5f64));
        assert_eq!(checksum_any(&()), None);
    }
}
