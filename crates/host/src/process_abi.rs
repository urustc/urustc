// SPDX-License-Identifier: Apache-2.0
//! Linux, macOS and WASI Preview 1 host process ABIs. These are host services only; no C++
//! compiler implementation is linked. Foreign storage is never a Rust reference.
use super::tool_boundary::Arguments;
use std::ffi::{c_char, c_int, c_long, c_void};

#[repr(C)]
pub struct Dirent {
    pub ino: u64,
    pub off: i64,
    pub reclen: u16,
    #[cfg(target_os = "macos")]
    pub namlen: u16,
    pub kind: u8,
    #[cfg(target_os = "macos")]
    pub name: [c_char; 1024],
    #[cfg(not(target_os = "macos"))]
    pub name: [c_char; 256],
}
#[repr(C)]
#[derive(Default)]
pub struct Sigaction {
    pub handler: usize,
    #[cfg(not(target_os = "macos"))]
    pub mask: [u64; 16],
    #[cfg(target_os = "macos")]
    pub mask: u32,
    pub flags: c_int,
    #[cfg(not(target_os = "macos"))]
    pub restorer: usize,
}
pub const SIGCHLD: c_int = if cfg!(target_os = "macos") { 20 } else { 17 };
pub const SIGSTOP: c_int = if cfg!(target_os = "macos") { 17 } else { 19 };
pub const SA_SIGINFO: c_int = if cfg!(target_os = "macos") { 0x40 } else { 4 };
pub const SA_NOCLDSTOP: c_int = if cfg!(target_os = "macos") { 8 } else { 1 };
#[repr(C)]
pub struct Timespec {
    pub sec: i64,
    pub nsec: c_long,
}
#[repr(C)]
pub struct Pollfd {
    pub fd: c_int,
    pub events: i16,
    pub revents: i16,
}
#[repr(C)]
pub struct Rlimit {
    pub current: u64,
    pub maximum: u64,
}
#[repr(C)]
#[derive(Default)]
pub struct Rusage {
    pub user: [i64; 2],
    pub system: [i64; 2],
    pub maxrss: i64,
    pub remaining: [i64; 13],
}
const _: () = assert!(std::mem::size_of::<Rlimit>() == 16);
const _: () = assert!(std::mem::size_of::<Rusage>() == 144);
const _: () = assert!(std::mem::offset_of!(Rusage, maxrss) == 32);
#[cfg(not(target_os = "macos"))]
const _: () = assert!(std::mem::size_of::<Dirent>() == 280);
#[cfg(target_os = "macos")]
const _: () = assert!(std::mem::size_of::<Sigaction>() == 16);
#[cfg(target_os = "linux")]
const _: () = assert!(std::mem::size_of::<Sigaction>() == 152);
#[cfg(not(target_os = "macos"))]
const _: () = assert!(std::mem::offset_of!(Sigaction, flags) == 136);

// SAFETY: libc signatures match glibc x86-64, with WASI-specific names and
// clock argument where the command entry path uses WASI libc.
// FILE and DIR stay opaque. Call sites establish pointer/descriptor validity.
unsafe extern "C" {
    pub fn strtol(value: *const c_char, end: *mut *mut c_char, base: c_int) -> c_long;
    pub fn getenv(name: *const c_char) -> *mut c_char;
    pub fn setenv(name: *const c_char, value: *const c_char, replace: c_int) -> c_int;
    pub fn opendir(path: *const c_char) -> *mut c_void;
    pub fn dirfd(dir: *mut c_void) -> c_int;
    #[cfg_attr(
        all(target_os = "macos", target_arch = "x86_64"),
        link_name = "readdir$INODE64"
    )]
    pub fn readdir(dir: *mut c_void) -> *mut Dirent;
    pub fn closedir(dir: *mut c_void) -> c_int;
    pub fn fcntl(fd: c_int, command: c_int, ...) -> c_int;
    pub fn close(fd: c_int) -> c_int;
    fn malloc(size: usize) -> *mut c_void;
    pub fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    pub fn dup2(fd: c_int, target: c_int) -> c_int;
    pub fn perror(message: *const c_char);
    pub fn sigaction(sig: c_int, action: *const Sigaction, old: *mut Sigaction) -> c_int;
    pub fn sigemptyset(mask: *mut [u64; 16]) -> c_int;
    pub fn sigaddset(mask: *mut [u64; 16], sig: c_int) -> c_int;
    pub fn sigprocmask(how: c_int, mask: *const [u64; 16], old: *mut [u64; 16]) -> c_int;
    pub fn pselect(
        n: c_int,
        read: *mut c_void,
        write: *mut c_void,
        error: *mut c_void,
        delay: *const Timespec,
        mask: *const [u64; 16],
    ) -> c_int;
    pub fn pipe(fds: *mut c_int) -> c_int;
    pub fn read(fd: c_int, data: *mut c_void, size: usize) -> isize;
    pub fn write(fd: c_int, data: *const c_void, size: usize) -> isize;
    pub fn getrlimit(resource: c_int, limit: *mut Rlimit) -> c_int;
    pub fn setrlimit(resource: c_int, limit: *const Rlimit) -> c_int;
    pub fn wait4(pid: c_int, status: *mut c_int, options: c_int, usage: *mut Rusage) -> c_int;
    // usage names exclusive, live Rusage storage for this call.
    #[cfg(not(target_os = "wasi"))]
    pub(crate) fn getrusage(who: c_int, usage: *mut Rusage) -> c_int;
    pub fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    pub fn fclose(file: *mut c_void) -> c_int;
    #[cfg_attr(target_os = "linux", link_name = "__isoc23_fscanf")]
    pub fn fscanf(file: *mut c_void, format: *const c_char, ...) -> c_int;
    pub fn fork() -> c_int;
    pub fn waitpid(pid: c_int, status: *mut c_int, options: c_int) -> c_int;
    #[cfg(not(target_os = "wasi"))]
    pub fn clock_gettime(clock: c_int, ts: *mut Timespec) -> c_int;
    #[cfg(target_os = "wasi")]
    static _CLOCK_MONOTONIC: u8;
    #[cfg(target_os = "wasi")]
    fn clock_gettime(clock: *const u8, ts: *mut Timespec) -> c_int;
    #[cfg(target_os = "linux")]
    pub fn syscall(number: c_long, ...) -> c_long;
    pub fn poll(fds: *mut Pollfd, count: usize, timeout: c_int) -> c_int;
    pub fn execvp(file: *const c_char, argv: *const *const c_char) -> c_int;
    pub fn fflush(file: *mut c_void) -> c_int;
    pub fn fputs(text: *const c_char, file: *mut c_void) -> c_int;
    #[cfg_attr(target_os = "macos", link_name = "__stderrp")]
    pub static mut stderr: *mut c_void;
}

/// The C library's `malloc`: null, or a block of at least `size` bytes that
/// the caller frees with `free` or keeps. Shared by every compat item that
/// reproduces a C-library request.
#[inline(always)]
pub fn host_malloc(size: usize) -> *mut c_void {
    // SAFETY: malloc has no precondition; every size is a valid argument.
    unsafe { malloc(size) }
}

/// libc functions that take and return only plain values: process ids and
/// groups, signals, sleep, sysconf queries, process exit and the errno
/// address. None reads or writes Rust memory or closes a descriptor, so each
/// has a safe wrapper below.
mod plain {
    use std::ffi::{c_int, c_long};
    // SAFETY: signatures match the pinned glibc x86-64 ABI; every parameter
    // and result is a plain integer, a never-returning exit or the errno
    // address.
    unsafe extern "C" {
        #[cfg_attr(target_os = "macos", link_name = "__error")]
        pub fn __errno_location() -> *mut c_int;
        pub fn getpgid(pid: c_int) -> c_int;
        pub fn sysconf(name: c_int) -> c_long;
        pub fn setpgid(pid: c_int, group: c_int) -> c_int;
        pub fn kill(pid: c_int, sig: c_int) -> c_int;
        pub fn usleep(us: u32) -> c_int;
        pub fn exit(status: c_int) -> !;
        pub fn _exit(status: c_int) -> !;
        pub fn abort() -> !;
    }
}

#[inline(always)]
pub fn __errno_location() -> *mut c_int {
    // SAFETY: plain-value libc call; see the plain module.
    unsafe { plain::__errno_location() }
}

#[inline(always)]
pub fn getpgid(pid: c_int) -> c_int {
    // SAFETY: plain-value libc call; see the plain module.
    unsafe { plain::getpgid(pid) }
}

#[inline(always)]
pub fn sysconf(name: c_int) -> c_long {
    #[cfg(target_os = "macos")]
    let name = if name == 30 { 29 } else { name };
    // SAFETY: plain-value libc call; see the plain module.
    unsafe { plain::sysconf(name) }
}

#[inline(always)]
pub fn setpgid(pid: c_int, group: c_int) -> c_int {
    // SAFETY: plain-value libc call; see the plain module.
    unsafe { plain::setpgid(pid, group) }
}

#[inline(always)]
pub fn kill(pid: c_int, sig: c_int) -> c_int {
    // SAFETY: plain-value libc call; see the plain module.
    unsafe { plain::kill(pid, sig) }
}

#[inline(always)]
pub fn usleep(us: u32) -> c_int {
    // SAFETY: plain-value libc call; see the plain module.
    unsafe { plain::usleep(us) }
}

#[inline(always)]
pub fn exit(status: c_int) -> ! {
    // SAFETY: plain-value libc call; see the plain module.
    unsafe { plain::exit(status) }
}

#[inline(always)]
pub fn _exit(status: c_int) -> ! {
    // SAFETY: plain-value libc call; see the plain module.
    unsafe { plain::_exit(status) }
}

#[inline(always)]
pub fn abort() -> ! {
    // SAFETY: plain-value libc call; see the plain module.
    unsafe { plain::abort() }
}

/// Arguments plus the extra initialized null slot required by execvp. Strings
/// and pointer slots are immutable during the borrow; no argv writes are needed
/// by the source compiler or execvp.
pub struct ProcessArguments<'a> {
    pub arguments: Arguments<'a>,
    argv: *const *const c_char,
}
impl<'a> ProcessArguments<'a> {
    /// # Safety
    /// argv names an initialized aligned null-terminated pointer array in one
    /// live allocation within isize::MAX bytes. It has at least max(argc,0) nonnull string slots before
    /// its final null. All nonnull slots name immutable NUL terminated strings
    /// live for 'a; no slots or strings change during 'a. A narrowed negative
    /// argc retains the full exec array but its C++ argc-controlled loops skip.
    pub unsafe fn from_raw(argc: c_int, argv: *const *const c_char) -> Self {
        Self {
            // SAFETY: the stronger caller contract includes Arguments' live,
            // aligned initialized max(argc,0) slots and immutable terminated strings.
            arguments: unsafe { Arguments::from_raw(argc, argv) },
            argv,
        }
    }
    pub fn exec_argv(&self) -> *const *const c_char {
        self.argv
    }
}

// The pinned GNU C++ headers redirect std::strtol to glibc's C23 entry,
// including binary prefixes in base zero. Keep the legacy entry separately
// for existing explicitly decimal consumers.
// SAFETY: exact glibc x86-64 ABI; callers supply a live terminated input and
// a distinct writable end-pointer slot, or null for an unused end pointer.
unsafe extern "C" {
    #[cfg_attr(target_os = "linux", link_name = "__isoc23_strtol")]
    #[cfg_attr(not(target_os = "linux"), link_name = "strtol")]
    pub fn strtol_c23(value: *const c_char, end: *mut *mut c_char, base: c_int) -> c_long;
}

/// This thread's errno.
#[inline(always)]
pub fn errno() -> c_int {
    // SAFETY: __errno_location returns this thread's live, aligned errno slot.
    unsafe { *__errno_location() }
}

/// Stores into the calling WASI thread's libc error slot.
#[cfg(all(target_arch = "wasm32", target_os = "wasi"))]
#[inline(always)]
pub fn set_errno(error: c_int) {
    // SAFETY: WASI libc returns the calling thread's live, aligned errno slot.
    // The write is synchronous and creates no reference or retained pointer.
    unsafe { __errno_location().write(error) };
}

#[cfg(any(all(target_arch = "wasm32", target_os = "wasi"), test))]
const WASI_HEAP_PAGE: usize = 65536;
#[cfg(any(all(target_arch = "wasm32", target_os = "wasi"), test))]
const WASI_ENOMEM: c_int = 48;

#[cfg(any(all(target_arch = "wasm32", target_os = "wasi"), test))]
#[inline(always)]
fn wasi_sbrk_step(
    position_slot: &std::sync::atomic::AtomicUsize,
    increment: isize,
    mut current_pages: impl FnMut() -> usize,
    mut grow_pages: impl FnMut(usize) -> usize,
    mut report_errno: impl FnMut(c_int),
) -> Option<usize> {
    use std::sync::atomic::Ordering::Relaxed;
    let mut position = position_slot.load(Relaxed);
    if position == 0 {
        position = current_pages().wrapping_mul(WASI_HEAP_PAGE);
        position_slot.store(position, Relaxed);
    }
    if increment == 0 {
        return Some(position);
    }
    if increment < 0 || !(increment as usize).is_multiple_of(WASI_HEAP_PAGE) {
        return None;
    }
    let amount = increment as usize;
    if amount > usize::MAX - position {
        report_errno(WASI_ENOMEM);
        return Some(usize::MAX);
    }
    let needed = position + amount;
    let pages = current_pages();
    let available = pages as u64 * WASI_HEAP_PAGE as u64;
    if needed as u64 > available {
        let required = (needed as u64 - available).div_ceil(WASI_HEAP_PAGE as u64) as usize;
        let mut extra = (pages / 4).clamp(1, 256);
        if extra < required {
            extra = required;
        }
        let mut result = grow_pages(extra);
        if result == usize::MAX && extra != required {
            result = grow_pages(required);
        }
        if result == usize::MAX {
            report_errno(WASI_ENOMEM);
            return Some(usize::MAX);
        }
    }
    position_slot.store(needed, Relaxed);
    Some(position)
}

/// Grow the WASI bump heap in response to an `sbrk` request.
#[cfg(all(target_arch = "wasm32", target_os = "wasi"))]
#[inline(always)]
pub fn wasi_sbrk(increment: isize) -> *mut c_void {
    // The frozen command host is single-threaded. Relaxed access allows
    // shared static storage without constructing any Rust references to it.
    static POSITION: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let Some(addr) = wasi_sbrk_step(
        &POSITION,
        increment,
        core::arch::wasm32::memory_size::<0>,
        core::arch::wasm32::memory_grow::<0>,
        set_errno,
    ) else {
        std::process::abort();
    };
    std::ptr::with_exposed_provenance_mut(addr)
}

/// Current WASI bump-heap break address without growing reserved memory.
#[cfg(all(target_arch = "wasm32", target_os = "wasi"))]
#[inline(always)]
pub fn wasi_heap_break() -> usize {
    wasi_sbrk(0).addr()
}

#[cfg(all(target_arch = "wasm32", target_os = "wasi"))]
// SAFETY: this is the sole linked definition of WASI libc's sbrk ABI.
// It preserves the original signed increment and raw break address.
#[unsafe(no_mangle)]
pub extern "C" fn sbrk(increment: isize) -> *mut c_void {
    wasi_sbrk(increment)
}

#[cfg(all(target_arch = "wasm32", target_os = "wasi"))]
// SAFETY: this preserves the snapshot hook's exact C ABI and export name.
// A zero-increment query cannot grow reserved memory.
#[unsafe(no_mangle)]
pub extern "C" fn __cppgm_wasi_heap_break() -> usize {
    wasi_heap_break()
}

/// getenv(name), viewed for the duration of f. The environment is only
/// read here; setenv stays an unsafe fn whose callers exclude concurrent
/// readers, as std::env does.
#[inline]
pub fn with_env<R>(name: &std::ffi::CStr, f: impl FnOnce(Option<&std::ffi::CStr>) -> R) -> R {
    // SAFETY: name is a live terminated string; getenv retains no pointer.
    let value = unsafe { getenv(name.as_ptr()) };
    f(if value.is_null() {
        None
    } else {
        // SAFETY: a nonnull getenv result is a live terminated environment
        // string, unchanged while no setenv runs (setenv's caller contract).
        Some(unsafe { std::ffi::CStr::from_ptr(value) })
    })
}

/// perror(message).
#[inline]
pub fn perror_cstr(message: &std::ffi::CStr) {
    // SAFETY: message is a live terminated string; perror retains no pointer.
    unsafe { perror(message.as_ptr()) }
}

/// perror for a message held with its terminator in a byte slice.
#[inline]
pub fn perror_terminated(message_with_nul: &[u8]) {
    assert!(message_with_nul.last() == Some(&0));
    // SAFETY: the slice is live and ends in NUL, so perror's read stays inside it.
    unsafe { perror(message_with_nul.as_ptr().cast()) }
}

/// waitpid(pid, status, options), with status written when given.
#[inline]
pub fn wait_pid(pid: c_int, status: Option<&mut c_int>, options: c_int) -> c_int {
    let status = status.map_or(std::ptr::null_mut(), std::ptr::from_mut);
    // SAFETY: status is null or an exclusive live c_int for the call.
    unsafe { waitpid(pid, status, options) }
}

/// sigemptyset(mask).
#[inline]
pub fn empty_signal_set(mask: &mut [u64; 16]) -> c_int {
    // SAFETY: mask is an exclusive live sigset_t-sized buffer.
    unsafe { sigemptyset(mask) }
}

/// sigaddset(mask, sig).
#[inline]
pub fn add_signal(mask: &mut [u64; 16], sig: c_int) -> c_int {
    // SAFETY: mask is an exclusive live sigset_t-sized buffer.
    unsafe { sigaddset(mask, sig) }
}

/// sigprocmask(how, mask, old). Changing the signal mask touches no Rust
/// memory beyond the two buffers.
#[inline]
pub fn signal_mask(how: c_int, mask: Option<&[u64; 16]>, old: Option<&mut [u64; 16]>) -> c_int {
    #[cfg(target_os = "macos")]
    let how = how + 1;
    let mask = mask.map_or(std::ptr::null(), std::ptr::from_ref);
    let old = old.map_or(std::ptr::null_mut(), std::ptr::from_mut);
    // SAFETY: mask and old are null or live sigset_t-sized buffers, old
    // exclusive, for the call.
    unsafe { sigprocmask(how, mask, old) }
}

/// An open DIR stream that only close() releases; dropping it leaks the
/// stream, as a C++ DIR* does when an exception skips closedir.
pub struct Directory {
    dir: std::ptr::NonNull<c_void>,
}

impl Directory {
    /// opendir(path); None where opendir returns null.
    #[inline]
    pub fn open(path: &std::ffi::CStr) -> Option<Self> {
        // SAFETY: path is a live terminated string; opendir retains no pointer.
        std::ptr::NonNull::new(unsafe { opendir(path.as_ptr()) }).map(|dir| Self { dir })
    }

    /// readdir(dir): the next entry, valid until the next call or close.
    #[inline]
    pub fn next_entry(&mut self) -> Option<&Dirent> {
        // SAFETY: the stream is open until close consumes self; the
        // exclusive borrow excludes concurrent use. A nonnull entry stays
        // valid until the next readdir or closedir, which the returned
        // borrow of self excludes.
        unsafe { readdir(self.dir.as_ptr()).as_ref() }
    }

    /// dirfd(dir).
    #[inline]
    pub fn descriptor(&self) -> c_int {
        // SAFETY: the stream is open until close consumes self.
        unsafe { dirfd(self.dir.as_ptr()) }
    }

    /// closedir(dir).
    #[inline]
    pub fn close(self) -> c_int {
        // SAFETY: the stream is open, and consuming self ends every use.
        unsafe { closedir(self.dir.as_ptr()) }
    }
}

impl Dirent {
    /// The entry's name, up to its terminator.
    #[inline]
    pub fn name_cstr(&self) -> &std::ffi::CStr {
        // SAFETY: c_char and u8 have the same size and alignment, and the
        // name array is initialized readdir storage borrowed with self.
        let bytes =
            unsafe { std::slice::from_raw_parts(self.name.as_ptr().cast::<u8>(), self.name.len()) };
        std::ffi::CStr::from_bytes_until_nul(bytes).unwrap()
    }
}

/// strtol(value, &end, base), with end given as a byte offset into value.
#[inline]
pub fn strtol_cstr(value: &std::ffi::CStr, base: c_int) -> (c_long, usize) {
    let mut end = std::ptr::null_mut();
    // SAFETY: value is a live terminated string and end an exclusive local;
    // strtol stores in end a pointer into value, at most its terminator.
    let parsed = unsafe { strtol(value.as_ptr(), &mut end, base) };
    (parsed, end.cast_const().addr() - value.as_ptr().addr())
}

/// The pinned C23 strtol call on a byte range with a final NUL. In contrast
/// to converting to CStr, an interior NUL needs no scan or copy before libc.
#[inline]
pub fn strtol_c23_terminated(value: &[u8], base: c_int) -> (c_long, usize) {
    assert!(value.last() == Some(&0), "unterminated strtol input");
    let first = value.as_ptr().cast();
    let mut last = std::ptr::null_mut();
    // SAFETY: the final NUL bounds libc's input read. Its distinct local
    // end pointer remains inside the same live range upon return.
    unsafe {
        let parsed = strtol_c23(first, &mut last, base);
        (parsed, last.offset_from(first) as usize)
    }
}

/// clock_gettime(clock, ts).
#[inline]
pub fn clock_time(clock: c_int, ts: &mut Timespec) -> c_int {
    #[cfg(target_os = "macos")]
    let clock = if clock == 1 { 6 } else { clock };
    // WASI libc uses an opaque clock object, not the Linux integer ID.
    #[cfg(target_os = "wasi")]
    let clock = {
        assert_eq!(clock, 1);
        std::ptr::addr_of!(_CLOCK_MONOTONIC)
    };
    // SAFETY: ts is an exclusive live timespec for the call.
    unsafe { clock_gettime(clock, ts) }
}

/// poll(fds, fds.len(), timeout).
#[inline]
pub fn poll_fds(fds: &mut [Pollfd], timeout: c_int) -> c_int {
    // SAFETY: fds is an exclusive live array of fds.len() pollfd records.
    unsafe { poll(fds.as_mut_ptr(), fds.len(), timeout) }
}

/// wait4(pid, status, options, usage).
#[inline]
pub fn wait_pid_usage(pid: c_int, status: &mut c_int, options: c_int, usage: &mut Rusage) -> c_int {
    // SAFETY: status and usage are exclusive live records for the call.
    unsafe { wait4(pid, status, options, usage) }
}

/// pselect(0, NULL, NULL, NULL, delay, mask): sleep for delay with mask.
#[inline]
pub fn pselect_sleep(delay: &Timespec, mask: &[u64; 16]) -> c_int {
    let null = std::ptr::null_mut();
    // SAFETY: no descriptor sets; delay and mask are live records for the call.
    unsafe { pselect(0, null, null, null, delay, mask) }
}

/// pipe(fds): two new descriptors.
#[inline]
pub fn new_pipe(fds: &mut [c_int; 2]) -> c_int {
    // SAFETY: fds is an exclusive live array of two ints for pipe to fill.
    unsafe { pipe(fds.as_mut_ptr()) }
}

/// The pidfd_open system call (434 on x86-64 Linux): a new descriptor.
#[inline]
pub fn pidfd_open(pid: c_int) -> c_long {
    #[cfg(target_os = "linux")]
    // SAFETY: integer arguments only; the call creates a new descriptor.
    unsafe {
        syscall(434, pid, 0i32)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = pid;
        -1
    }
}

/// open(path, flags, mode): a new descriptor.
#[inline]
pub fn open_path(path_with_nul: &[u8], flags: c_int, mode: u32) -> c_int {
    #[cfg(target_os = "macos")]
    let flags = (flags & !(64 | 512)) | ((flags & 64) << 4) | (flags & 512);
    assert!(path_with_nul.last() == Some(&0));
    // SAFETY: the slice is live and ends in NUL, so open's read of the path
    // stays inside it; mode is passed as the promoted variadic argument.
    unsafe { open(path_with_nul.as_ptr().cast(), flags, mode) }
}

/// getrlimit(resource, limit).
#[inline]
pub fn get_limit(resource: c_int, limit: &mut Rlimit) -> c_int {
    // SAFETY: limit is an exclusive live rlimit record for the call.
    unsafe { getrlimit(resource, limit) }
}

/// setrlimit(resource, limit).
#[inline]
pub fn set_limit(resource: c_int, limit: &Rlimit) -> c_int {
    // SAFETY: limit is a live rlimit record for the call.
    unsafe { setrlimit(resource, limit) }
}

/// sigaction(sig, NULL, current): read the disposition without changing it.
#[inline]
pub fn query_signal_action(sig: c_int, current: &mut Sigaction) -> c_int {
    // SAFETY: a null new action installs nothing; current is an exclusive
    // live record for libc to fill.
    unsafe { sigaction(sig, std::ptr::null(), current) }
}

fn initialize_mask(action: &mut Sigaction) {
    #[cfg(target_os = "macos")]
    {
        action.mask = 0;
    }
    #[cfg(not(target_os = "macos"))]
    empty_signal_set(&mut action.mask);
}

/// Reset sig to SIG_DFL with an empty mask and no flags, as the C++ does
/// with a zeroed sigaction record, sigemptyset and sigaction.
#[inline]
pub fn default_signal_action(sig: c_int) -> c_int {
    let mut reset = Sigaction::default();
    initialize_mask(&mut reset);
    // SAFETY: SIG_DFL (handler 0) installs no code address; reset is a live
    // initialized record.
    unsafe { sigaction(sig, &reset, std::ptr::null_mut()) }
}

mod directories {
    use std::ffi::{c_char, c_int};
    // SAFETY: pinned glibc signatures. Callers pass live terminated paths;
    // mkdtemp rewrites its template's trailing XXXXXX in place.
    unsafe extern "C" {
        pub fn mkdtemp(template: *mut c_char) -> *mut c_char;
        pub fn rmdir(path: *const c_char) -> c_int;
    }
}

/// rmdir(path).
#[inline]
pub fn remove_directory(path: &std::ffi::CStr) -> c_int {
    // SAFETY: path is a live terminated string; rmdir retains no pointer.
    unsafe { directories::rmdir(path.as_ptr()) }
}

/// mkdtemp(template), with the template held with its terminator in an
/// exclusive byte slice; true where mkdtemp succeeds.
#[inline]
pub fn make_temporary_directory(template_with_nul: &mut [u8]) -> bool {
    assert!(template_with_nul.last() == Some(&0));
    // SAFETY: the slice is exclusive, live and ends in NUL, so mkdtemp's
    // read and in-place rewrite of the template stay inside it.
    !unsafe { directories::mkdtemp(template_with_nul.as_mut_ptr().cast()) }.is_null()
}

/// The C-stream part of the source's fflush(NULL), before Rust stdout flush.
#[inline(always)]
pub fn flush_all_c_streams() -> c_int {
    // SAFETY: the null argument makes libc operate only on its live FILE list.
    unsafe { fflush(std::ptr::null_mut()) }
}

/// The host link driver's own terminated argv. All three child operations
/// borrow this storage. The parent retains it through its wait and error path.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub struct ForkExecPlan<'a> {
    argv: Vec<*const c_char>,
    program: &'a std::ffi::CStr,
    slash: Option<usize>,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
impl<'a> ForkExecPlan<'a> {
    pub fn new<T>(
        command: &'a [T],
        path_prefix: impl Fn(&'a T) -> &'a std::ffi::CStr,
    ) -> Result<Self, std::collections::TryReserveError> {
        let mut argv = Vec::new();
        argv.try_reserve_exact(command.len() + 1)?;
        for arg in command {
            argv.push(path_prefix(arg).as_ptr());
        }
        argv.push(std::ptr::null());
        let program = path_prefix(&command[0]);
        let slash = program.to_bytes().iter().rposition(|&byte| byte == b'/');
        Ok(Self {
            argv,
            program,
            slash,
        })
    }

    /// Return the host PID or the original negative fork failure. The child
    /// never returns into Rust compiler policy.
    pub fn start(&mut self) -> c_int {
        // SAFETY: the compiler starts the child from this synchronous command
        // boundary. The child gets the already initialized private argv and
        // uses only the fixed libc exec and error sequence below. No Rust
        // destructor or callback can run in the child.
        let pid = unsafe { fork() };
        if pid != 0 {
            return pid;
        }
        // SAFETY: the owner has one pointer per live terminated argument and a
        // final null. The first pointer can advance only inside the same
        // terminated first argument. No pointer leaves the child; execvp or
        // _exit ends it before a Rust borrow or an allocation can be retained.
        unsafe {
            execvp(self.argv[0], self.argv.as_ptr());
            if std::io::Error::last_os_error().raw_os_error() == Some(2)
                && let Some(slash) = self.slash
                && slash + 1 < self.program.to_bytes().len()
            {
                self.argv[0] = self.argv[0].add(slash + 1);
                execvp(self.argv[0], self.argv.as_ptr());
            }
            perror(self.argv[0]);
            _exit(127);
        }
    }
}

/// The already initialized C runner inputs. They have no ownership of the
/// FILEs and only the original stdout capability can select its later view.
pub struct ProcessEntry<'a> {
    args: ProcessArguments<'a>,
    streams: (
        super::borrowed_stdio::BorrowedFile,
        super::borrowed_stdio::BorrowedStdout,
        super::borrowed_stdio::BorrowedFile,
    ),
}

impl<'a> ProcessEntry<'a> {
    /// # Safety
    /// The C entry's argc and argv meet ProcessArguments::from_raw. The
    /// initialized FILEs stay live and unreplaced throughout their use.
    #[inline(always)]
    pub unsafe fn borrow(argc: c_int, argv: *const *const c_char) -> Self {
        // SAFETY: the entry contract supplies libc's immutable argv and
        // ensures the borrowed standard FILE identities stay live.
        unsafe {
            Self {
                args: ProcessArguments::from_raw(argc, argv),
                streams: super::borrowed_stdio::borrow_standard_streams(),
            }
        }
    }

    #[inline(always)]
    pub fn into_parts(
        self,
    ) -> (
        ProcessArguments<'a>,
        (
            super::borrowed_stdio::BorrowedFile,
            super::borrowed_stdio::BorrowedStdout,
            super::borrowed_stdio::BorrowedFile,
        ),
    ) {
        (self.args, self.streams)
    }
}

/// Write the original header and optional length-error message, then abort.
#[inline(always)]
pub fn abort_after_stderr<'a>(
    header: &std::ffi::CStr,
    payload: impl FnOnce() -> Option<&'a std::ffi::CStr>,
) -> ! {
    // SAFETY: process stderr is live, and each C string is terminated
    // and borrowed only until its write returns. Abort does not return.
    unsafe {
        fputs(header.as_ptr(), stderr);
        if let Some(message) = payload() {
            fputs(message.as_ptr(), stderr);
            fputs(c"\n".as_ptr(), stderr);
        }
        abort()
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
// SAFETY: host libc provides the synchronous strerror ABI.
unsafe extern "C" {
    fn strerror(error: c_int) -> *mut c_char;
}

/// Copy the host's error string for `errno` while serializing access to
/// libc's `strerror` static buffer across threads.
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[inline]
pub fn with_host_error_text<R>(errno: c_int, copy: impl FnOnce(&[u8]) -> R) -> R {
    static STRERROR_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = STRERROR_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    // SAFETY: STRERROR_LOCK serializes every caller of libc's `strerror`
    // within this process, and the callback synchronously visits the returned
    // NUL-terminated bytes before the lock is released.
    let bytes = unsafe { std::ffi::CStr::from_ptr(strerror(errno)) }.to_bytes();
    copy(bytes)
}

/// Allocate the runner's fixed emergency block and install its first free
/// entry. The owner keeps the result for process lifetime.
#[inline(always)]
pub fn reserve_emergency_block<const BYTES: usize>() -> *mut c_void {
    const { assert!(BYTES >= 2 * size_of::<usize>()) }
    let block = host_malloc(BYTES).cast::<usize>();
    if !block.is_null() {
        // SAFETY: the fresh allocation fits the two aligned header words.
        // The volatile writes make this request observable before main.
        unsafe {
            block.write_volatile(BYTES);
            block.add(1).write_volatile(0);
        }
    }
    block.cast()
}

#[cfg(not(miri))]
const EMERGENCY_POOL_BYTES: usize = 73_728;

#[used]
static EMERGENCY_POOL: std::sync::atomic::AtomicPtr<c_void> =
    std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());

#[cfg(not(miri))]
extern "C" fn reserve_emergency_pool() {
    let block = reserve_emergency_block::<EMERGENCY_POOL_BYTES>();
    if block.is_null() {
        return;
    }
    EMERGENCY_POOL.store(block, std::sync::atomic::Ordering::Relaxed);
}

#[cfg(not(miri))]
#[used]
// SAFETY: the ELF or Mach-O initialization section holds pointers to functions the C runtime calls once at
// start-up with (argc, argv, envp); the entry is a C-ABI function that takes
// no arguments, which the x86-64 calling convention permits, and it neither
// unwinds nor relies on Rust runtime initialization.
#[cfg_attr(target_os = "macos", unsafe(link_section = "__DATA,__mod_init_func"))]
#[cfg_attr(not(target_os = "macos"), unsafe(link_section = ".init_array"))]
static EMERGENCY_POOL_INITIALIZER: extern "C" fn() = reserve_emergency_pool;

/// Anchor the emergency-pool codegen unit in tool binaries so `.init_array`
/// runs the pre-main reservation before any compiler allocation.
#[inline(never)]
pub fn retain_emergency_pool() {
    let _ = std::hint::black_box(&EMERGENCY_POOL);
    #[cfg(all(target_arch = "wasm32", target_os = "wasi"))]
    {
        let _ = std::hint::black_box(sbrk as extern "C" fn(isize) -> *mut c_void);
        let _ = std::hint::black_box(__cppgm_wasi_heap_break as extern "C" fn() -> usize);
    }
}

/// Safe descriptor query `fcntl(fd, F_GETFD)` (command 1 on Linux x86-64).
#[inline]
pub fn fcntl_getfd(fd: c_int) -> c_int {
    // SAFETY: F_GETFD (1) takes no third argument and validates integer `fd`.
    unsafe { fcntl(fd, 1) }
}

/// Safe descriptor flags update `fcntl(fd, F_SETFD, flags)` (command 2).
#[inline]
pub fn fcntl_setfd(fd: c_int, flags: c_int) -> c_int {
    // SAFETY: F_SETFD (2) takes one promoted `c_int` flags argument.
    unsafe { fcntl(fd, 2, flags) }
}

/// Safe file status flags update `fcntl(fd, F_SETFL, flags)` (command 4).
#[inline]
pub fn fcntl_setfl(fd: c_int, flags: c_int) -> c_int {
    #[cfg(target_os = "macos")]
    let flags = if flags == 2048 { 4 } else { flags };
    // SAFETY: F_SETFL (4) takes one promoted `c_int` flags argument.
    unsafe { fcntl(fd, 4, flags) }
}

/// Safe `close(fd)` wrapper for integer descriptors owned by the test runner.
#[inline]
pub fn close_fd(fd: c_int) -> c_int {
    // SAFETY: integer descriptor call; kernel validates `fd` and closes once.
    unsafe { close(fd) }
}

/// Safe `dup2(old, new)` wrapper for integer descriptors.
#[inline]
pub fn dup2_fd(old: c_int, new: c_int) -> c_int {
    // SAFETY: integer descriptor call; kernel validates both descriptors.
    unsafe { dup2(old, new) }
}

/// Safe `read(fd, buf)` into an exclusive initialized byte slice.
#[inline]
pub fn read_fd(fd: c_int, buf: &mut [u8]) -> isize {
    // SAFETY: `buf` is an exclusive live writable slice of `buf.len()` bytes.
    unsafe { read(fd, buf.as_mut_ptr().cast(), buf.len()) }
}

/// Safe `write(fd, buf)` from a readable byte slice.
#[inline]
pub fn write_fd(fd: c_int, buf: &[u8]) -> isize {
    // SAFETY: `buf` is a live readable slice of `buf.len()` bytes.
    unsafe { write(fd, buf.as_ptr().cast(), buf.len()) }
}

/// Install a non-capturing `extern "C" fn(c_int)` signal handler with an empty
/// signal mask and optional saved previous `Sigaction`.
#[inline]
pub fn install_signal_handler(
    sig: c_int,
    handler: extern "C" fn(c_int),
    flags: c_int,
    old: Option<&mut Sigaction>,
) -> c_int {
    let mut action = Sigaction {
        handler: handler as usize,
        flags,
        ..Default::default()
    };
    initialize_mask(&mut action);
    let old_ptr = match old {
        Some(slot) => slot as *mut Sigaction,
        None => std::ptr::null_mut(),
    };
    // SAFETY: `action` is a live initialized `Sigaction` referencing a static
    // `extern "C"` function with no captures; `old_ptr` is null or exclusive.
    unsafe { sigaction(sig, &action, old_ptr) }
}

/// Restore a previously saved `Sigaction` for `sig`.
#[inline]
pub fn restore_signal_action(sig: c_int, prev: &Sigaction) -> c_int {
    // SAFETY: `prev` is a live initialized `Sigaction` previously returned by
    // `sigaction`; libc reads it synchronously during this call.
    unsafe { sigaction(sig, prev, std::ptr::null_mut()) }
}

/// `pselect(0, NULL, NULL, NULL, delay, mask)` with optional signal mask.
#[inline]
pub fn pselect_sleep_opt(delay: &Timespec, mask: Option<&[u64; 16]>) -> c_int {
    let null = std::ptr::null_mut();
    let mask_ptr = match mask {
        Some(m) => m as *const [u64; 16],
        None => std::ptr::null(),
    };
    // SAFETY: no descriptor sets; `delay` is live and `mask_ptr` is null or live.
    unsafe { pselect(0, null, null, null, delay, mask_ptr) }
}

/// Process fork wrapper for the single-threaded test runner boundary.
#[inline]
pub fn fork_process() -> c_int {
    // SAFETY: tool runner is single-threaded at fork boundaries; matches `ForkExecPlan`.
    unsafe { fork() }
}

/// Safe `setenv(key, value, replace)` with NUL-terminated slices.
#[inline]
pub fn set_env_terminated(key_with_nul: &[u8], val_with_nul: &[u8], replace: c_int) -> c_int {
    assert!(key_with_nul.last() == Some(&0));
    assert!(val_with_nul.last() == Some(&0));
    // SAFETY: both slices are live and NUL-terminated; `setenv` copies synchronously.
    unsafe {
        setenv(
            key_with_nul.as_ptr().cast(),
            val_with_nul.as_ptr().cast(),
            replace,
        )
    }
}

/// Run `execvp(argv[0], argv)` followed by `perror(argv[0])` on failure.
#[inline]
pub fn exec_and_perror(argv: &ProcessArguments<'_>) {
    let ptr = argv.exec_argv();
    assert!(!ptr.is_null());
    // SAFETY: `ProcessArguments` guarantees a non-empty live null-terminated
    // pointer array whose first element is a live NUL-terminated string.
    unsafe {
        let first = *ptr;
        assert!(!first.is_null());
        execvp(first, ptr);
        perror(first);
    }
}

/// Builder for a null-terminated `argv` array borrowing NUL-terminated strings
/// for lifetime `'a`, matching `vector::push` power-of-two capacity growth so
/// allocation-failure probes observe identical allocation counts.
pub struct TerminatedArgv<'a> {
    ptrs: Vec<*const c_char>,
    _borrow: std::marker::PhantomData<&'a [u8]>,
}

impl<'a> Default for TerminatedArgv<'a> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> TerminatedArgv<'a> {
    pub fn new() -> Self {
        Self {
            ptrs: Vec::new(),
            _borrow: std::marker::PhantomData,
        }
    }

    fn push_raw(&mut self, ptr: *const c_char) -> Result<(), std::collections::TryReserveError> {
        if self.ptrs.len() == self.ptrs.capacity() {
            let next = if self.ptrs.capacity() == 0 {
                1
            } else {
                self.ptrs.capacity().saturating_mul(2)
            };
            self.ptrs.try_reserve_exact(next - self.ptrs.len())?;
        }
        self.ptrs.push(ptr);
        Ok(())
    }

    /// Push one NUL-terminated byte slice (e.g. `ByteString::as_bytes_with_nul()`).
    pub fn push_terminated(
        &mut self,
        bytes_with_nul: &'a [u8],
    ) -> Result<(), std::collections::TryReserveError> {
        assert!(bytes_with_nul.last() == Some(&0));
        self.push_raw(bytes_with_nul.as_ptr().cast())
    }

    /// Push one `&CStr`.
    pub fn push_cstr(
        &mut self,
        s: &'a std::ffi::CStr,
    ) -> Result<(), std::collections::TryReserveError> {
        self.push_raw(s.as_ptr())
    }

    /// Append the final `NULL` sentinel and seal the `argv` array.
    pub fn finish(mut self) -> Result<FinishedArgv<'a>, std::collections::TryReserveError> {
        self.push_raw(std::ptr::null())?;
        Ok(FinishedArgv {
            ptrs: self.ptrs,
            _borrow: std::marker::PhantomData,
        })
    }
}

/// Sealed null-terminated `argv` array borrowing its argument strings for `'a`.
pub struct FinishedArgv<'a> {
    ptrs: Vec<*const c_char>,
    _borrow: std::marker::PhantomData<&'a [u8]>,
}

impl<'a> FinishedArgv<'a> {
    /// Number of argument entries (excluding the trailing `NULL` slot).
    pub fn arg_count(&self) -> usize {
        self.ptrs.len().saturating_sub(1)
    }

    /// Total pointer slots including the trailing `NULL` sentinel.
    pub fn raw_len(&self) -> usize {
        self.ptrs.len()
    }

    /// Borrow as a safe [`ProcessArguments`] with the C++ `i32` narrowing cast on argc.
    pub fn as_process_arguments(&self) -> ProcessArguments<'_> {
        let argc = self.arg_count() as c_int;
        // SAFETY: `FinishedArgv` holds `arg_count()` nonnull pointers to live
        // immutable NUL-terminated `'a` strings followed by an explicit null slot.
        unsafe { ProcessArguments::from_raw(argc, self.ptrs.as_ptr()) }
    }
}

#[cfg(test)]
mod wasi_heap_tests {
    use super::{WASI_ENOMEM, WASI_HEAP_PAGE, wasi_sbrk_step};
    use std::cell::Cell;
    use std::ffi::c_int;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn wasi_sbrk_query_growth_fallback_and_oom() {
        let pos = AtomicUsize::new(0);
        let pages = Cell::new(16usize);
        let limit = Cell::new(22usize);
        let last_errno = Cell::new(0 as c_int);
        let grow_calls = std::cell::RefCell::new(Vec::<usize>::new());

        let call = |inc: isize| {
            wasi_sbrk_step(
                &pos,
                inc,
                || pages.get(),
                |delta| {
                    grow_calls.borrow_mut().push(delta);
                    let cur = pages.get();
                    if cur + delta <= limit.get() {
                        pages.set(cur + delta);
                        cur
                    } else {
                        usize::MAX
                    }
                },
                |e| last_errno.set(e),
            )
            .expect("valid increment")
        };

        // Zero increment initializes position from initial memory_size without growing.
        assert_eq!(call(0), 16 * WASI_HEAP_PAGE);
        assert!(grow_calls.borrow().is_empty());

        // Growing by 1 page requests extra = pages / 4 = 4 pages (16 -> 20).
        assert_eq!(call(WASI_HEAP_PAGE as isize), 16 * WASI_HEAP_PAGE);
        assert_eq!(*grow_calls.borrow(), vec![4]);
        assert_eq!(pages.get(), 20);
        assert_eq!(call(0), 17 * WASI_HEAP_PAGE);

        // Next 3 pages fit within already-grown memory without calling memory_grow.
        assert_eq!(call((3 * WASI_HEAP_PAGE) as isize), 17 * WASI_HEAP_PAGE);
        assert_eq!(grow_calls.borrow().len(), 1);
        assert_eq!(call(0), 20 * WASI_HEAP_PAGE);

        // At 20 pages, extra = 5 exceeds limit (22), so fallback grows exact required = 2.
        assert_eq!(call((2 * WASI_HEAP_PAGE) as isize), 20 * WASI_HEAP_PAGE);
        assert_eq!(*grow_calls.borrow(), vec![4, 5, 2]);
        assert_eq!(pages.get(), 22);
        assert_eq!(call(0), 22 * WASI_HEAP_PAGE);

        // Exceeding limit completely sets ENOMEM and leaves break unchanged.
        assert_eq!(call(WASI_HEAP_PAGE as isize), usize::MAX);
        assert_eq!(last_errno.get(), WASI_ENOMEM);
        assert_eq!(call(0), 22 * WASI_HEAP_PAGE);
    }

    #[test]
    fn wasi_sbrk_caps_extra_and_checks_overflow() {
        let pos = AtomicUsize::new(0);
        let pages = Cell::new(2000usize);
        let grow_calls = std::cell::RefCell::new(Vec::<usize>::new());
        let last_errno = Cell::new(0 as c_int);

        // pages = 2000 -> pages / 4 = 500, capped at 256.
        let prev = wasi_sbrk_step(
            &pos,
            WASI_HEAP_PAGE as isize,
            || pages.get(),
            |delta| {
                grow_calls.borrow_mut().push(delta);
                let cur = pages.get();
                pages.set(cur + delta);
                cur
            },
            |e| last_errno.set(e),
        );
        assert_eq!(prev, Some(2000 * WASI_HEAP_PAGE));
        assert_eq!(*grow_calls.borrow(), vec![256]);

        // Overflow check sets ENOMEM without calling grow.
        let high = AtomicUsize::new(usize::MAX - WASI_HEAP_PAGE + 1);
        let res = wasi_sbrk_step(
            &high,
            WASI_HEAP_PAGE as isize,
            || 0,
            |_| panic!("must not grow on overflow"),
            |e| last_errno.set(e),
        );
        assert_eq!(res, Some(usize::MAX));
        assert_eq!(last_errno.get(), WASI_ENOMEM);
    }

    #[test]
    fn wasi_sbrk_rejects_negative_and_unaligned_increments() {
        let pos = AtomicUsize::new(WASI_HEAP_PAGE);
        assert_eq!(
            wasi_sbrk_step(
                &pos,
                -(WASI_HEAP_PAGE as isize),
                || 1,
                |_| unreachable!(),
                |_| unreachable!(),
            ),
            None
        );
        assert_eq!(
            wasi_sbrk_step(&pos, 128, || 1, |_| unreachable!(), |_| unreachable!()),
            None
        );
    }
}
