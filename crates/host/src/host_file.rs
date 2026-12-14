// SPDX-License-Identifier: Apache-2.0
//! Host Linux file descriptors and pathname ABIs.
//! The compiler retains refill, retry and diagnostic policy.

use super::process_abi::{close, dup2, fcntl, host_malloc, read, write};
pub use super::stdio::Stat as HostStat;
use std::cell::UnsafeCell;
use std::ffi::{CStr, c_char, c_int, c_uint, c_void};
use std::fs::File;
use std::mem::MaybeUninit;
use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(target_os = "wasi")]
const O_RDONLY: c_int = 0x04000000;
#[cfg(target_os = "wasi")]
const O_NONBLOCK: c_int = 4;
#[cfg(target_os = "wasi")]
const EINTR: c_int = 27;
#[cfg(target_os = "wasi")]
pub const EIO: c_int = 29;
#[cfg(not(target_os = "wasi"))]
const O_RDONLY: c_int = 0;
#[cfg(target_os = "macos")]
const O_NONBLOCK: c_int = 4;
#[cfg(target_os = "linux")]
const O_NONBLOCK: c_int = 0o4000;
// Pinned Linux x86-64 errno, used by the filebuf's interruption rule.
#[cfg(not(target_os = "wasi"))]
const EINTR: c_int = 4;
#[cfg(not(target_os = "wasi"))]
pub const EIO: c_int = 5;
#[cfg(all(
    not(miri),
    any(target_os = "wasi", all(target_arch = "x86_64", target_os = "linux"))
))]
/// The C library `stat`: `None` on failure, otherwise the record.
pub fn stat_path(path: &CStr) -> Option<HostStat> {
    let mut record = if cfg!(target_os = "wasi") {
        MaybeUninit::<HostStat>::zeroed()
    } else {
        MaybeUninit::uninit()
    };
    // SAFETY: path is a live terminated string and record has room for the
    // 144-byte struct stat; stat retains neither pointer.
    if unsafe { stat(path.as_ptr(), record.as_mut_ptr()) } != 0 {
        return None;
    }
    // SAFETY: on the pinned Linux x86-64 glibc host a successful stat is the
    // newfstatat system call, whose kernel record has this exact layout and
    // which copies the complete 144-byte record, padding and reserved words
    // included, into the output. WASI uses the same offsets but can leave
    // reserved words and padding unwritten, so its buffer starts zeroed.
    Some(unsafe { record.assume_init() })
}

/// open64(path, flags): `None` on failure, otherwise the descriptor, owned by
/// the returned file. No request.
fn open_descriptor(path: &CStr, flags: c_int) -> Option<File> {
    // SAFETY: path is a live terminated string that open64 does not retain;
    // no mode argument is passed because flags never ask to create a file.
    let descriptor = unsafe { open64(path.as_ptr(), flags) };
    if descriptor < 0 {
        return None;
    }
    // SAFETY: open64 just returned this descriptor, and nothing else owns it.
    Some(unsafe { File::from_raw_fd(descriptor) })
}

#[inline]
pub fn open_read_only(path: &CStr) -> Option<File> {
    open_descriptor(path, O_RDONLY)
}

#[inline]
pub fn open_nonblocking_read(path: &CStr) -> Option<File> {
    open_descriptor(path, O_RDONLY | O_NONBLOCK)
}

/// One POSIX read into an uninitialized window, with errno on failure.
#[inline]
fn read_once(file: &File, output: &mut [MaybeUninit<u8>]) -> Result<usize, c_int> {
    // SAFETY: output is exclusive and writable for output.len() bytes, and
    // read retains no pointers. The descriptor stays open while file is borrowed.
    let count = unsafe { read(file.as_raw_fd(), output.as_mut_ptr().cast(), output.len()) };
    if count >= 0 {
        Ok(count as usize)
    } else {
        Err(std::io::Error::last_os_error()
            .raw_os_error()
            .unwrap_or(EIO))
    }
}

/// Retry only an interrupted filebuf read, preserving every other errno.
#[inline]
fn read_some(file: &File, output: &mut [MaybeUninit<u8>]) -> Result<usize, c_int> {
    loop {
        match read_once(file, output) {
            Err(EINTR) => continue,
            result => return result,
        }
    }
}

/// Replace the valid prefix of an already allocated filebuf with one read.
/// On error its length remains zero. Storage past the read is not touched.
#[inline]
pub fn refill_prefix(file: &File, buffer: &mut Vec<u8>, window: usize) -> Result<(), c_int> {
    buffer.clear();
    let count = read_some(file, &mut buffer.spare_capacity_mut()[..window])?;
    // SAFETY: read_some initialized exactly the first count bytes of the
    // window, and after clear the window starts at the buffer's first byte.
    unsafe { buffer.set_len(count) };
    Ok(())
}

/// Extract until the requested window is full, EOF, or a non-interrupted
/// error. The result lends only the prefix initialized by these reads.
#[inline]
pub fn fill_prefix<'a>(file: &File, output: &'a mut [MaybeUninit<u8>]) -> Result<&'a [u8], c_int> {
    let mut filled = 0;
    while filled < output.len() {
        match read_some(file, &mut output[filled..]) {
            Ok(0) => break,
            Ok(count) => filled += count,
            Err(code) => return Err(code),
        }
    }
    // SAFETY: each read initialized exactly its count at the next unfilled
    // position. No byte after that combined initialized prefix is lent.
    Ok(unsafe { output[..filled].assume_init_ref() })
}

/// Initialize a window for the default streambuf that writes initialized
/// bytes. Host readers that can fill an uninitialized window never call it.
#[inline]
pub fn zeroed_window(output: &mut [MaybeUninit<u8>]) -> &mut [u8] {
    for slot in output.iter_mut() {
        slot.write(0);
    }
    // SAFETY: every element just became an initialized u8, and no other
    // references to this exclusive window live for the duration of the loan.
    unsafe { output.assume_init_mut() }
}

/// Size of the automatic C++ `char chunk[1 << 16]` of a whole-file read loop.
pub const READ_CHUNK_BYTES: usize = 1 << 16;

// A C++ automatic chunk costs only the stack pages the host actually fills.
// Rust probes every page of a frame this large on entry, so the same array
// as a local would touch sixteen pages for a two-kilobyte file. The chunk is
// therefore one process-lifetime block of untouched zero-fill storage, lent to
// one read loop at a time; its bytes are as indeterminate between loans as the
// C++ array is on entry. No allocation is made for it.
struct ReadChunk {
    busy: AtomicBool,
    bytes: UnsafeCell<[MaybeUninit<u8>; READ_CHUNK_BYTES]>,
}
// SAFETY: bytes is reached only by the single caller that currently holds
// busy, which with_read_chunk acquires and releases around each loan.
unsafe impl Sync for ReadChunk {}
static READ_CHUNK: ReadChunk = ReadChunk {
    busy: AtomicBool::new(false),
    bytes: UnsafeCell::new([MaybeUninit::uninit(); READ_CHUNK_BYTES]),
};

/// Lend the read chunk to one synchronous read loop. A loop that starts while
/// another holds the chunk (only concurrent threads can) uses an ordinary
/// automatic array instead, with identical results.
#[inline(always)]
pub fn with_read_chunk<R>(read: impl FnOnce(&mut [MaybeUninit<u8>]) -> R) -> R {
    if READ_CHUNK
        .busy
        .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
        .is_err()
    {
        return with_automatic_read_chunk(read);
    }
    struct Release;
    impl Drop for Release {
        fn drop(&mut self) {
            READ_CHUNK.busy.store(false, Ordering::Release);
        }
    }
    let _release = Release;
    // SAFETY: the successful exchange above makes this call the only holder
    // of busy until _release drops after read returns, so this is the only
    // reference to bytes; MaybeUninit slots need no initialized contents.
    read(unsafe { &mut *READ_CHUNK.bytes.get() })
}

#[cold]
#[inline(never)]
fn with_automatic_read_chunk<R>(read: impl FnOnce(&mut [MaybeUninit<u8>]) -> R) -> R {
    let mut chunk = [const { MaybeUninit::<u8>::uninit() }; READ_CHUNK_BYTES];
    read(&mut chunk)
}

/// One malloc request that remains opaque and is freed once on drop.
pub struct HostMallocBlock(NonNull<c_void>);

impl HostMallocBlock {
    pub fn new(size: usize) -> Option<Self> {
        NonNull::new(host_malloc(size)).map(Self)
    }
}

impl Drop for HostMallocBlock {
    fn drop(&mut self) {
        // SAFETY: the block came from malloc in new, and this sole owner frees
        // it once.
        unsafe { free(self.0.as_ptr()) }
    }
}

/// WASI implements POSIX strerror_r. Storage includes an extra terminator byte.
/// The result is the committed text length and the next window size.
/// When a static message does not fit, its contents are not published.
#[cfg(not(target_os = "linux"))]
pub fn errno_window(code: c_int, storage: &mut [u8]) -> (usize, usize) {
    let window = storage.len().checked_sub(1).expect("missing terminator");
    // SAFETY: WASI libc writes at most window bytes into the live buffer.
    let status = unsafe { strerror_r(code, storage.as_mut_ptr().cast(), window) };
    if status != 0 {
        return (0, window.saturating_mul(2).max(1));
    }
    (
        storage.iter().position(|&b| b == 0).unwrap_or(window),
        window,
    )
}

/// One GNU strerror_r demand. Storage includes an extra terminator byte.
#[cfg(target_os = "linux")]
pub fn errno_window(code: c_int, storage: &mut [u8]) -> (usize, usize) {
    storage[0] = 0;
    let window = storage.len() - 1;
    let start = storage.as_mut_ptr().cast::<c_char>();
    // SAFETY: storage has window + 1 writable bytes. The host writes at most
    // window and retains no pointer.
    let result = unsafe { strerror_r(code, start, window) };
    if result == start {
        (
            storage.iter().position(|&byte| byte == 0).unwrap_or(window),
            window,
        )
    } else {
        // SAFETY: this is glibc's terminated message, consumed synchronously
        // and never returned as a Rust reference.
        let message = unsafe { CStr::from_ptr(result) }.to_bytes_with_nul();
        let length = message.len() - 1;
        if length <= window {
            storage[..=length].copy_from_slice(message);
            (length, window)
        } else {
            (0, length)
        }
    }
}

/// The pathname and writable window are borrowed through the syscall only.
#[inline]
pub fn read_link(path: &CStr, target: &mut [u8]) -> isize {
    // SAFETY: the path is a live terminated string and target is writable
    // for its full length. The host retains neither pointer.
    unsafe { readlink(path.as_ptr(), target.as_mut_ptr(), target.len()) }
}

/// `O_WRONLY | O_CREAT | O_TRUNC`, the flags of the C library's "w" mode.
#[cfg(target_os = "macos")]
const CREATE_FLAGS: c_int = 0x601;
#[cfg(target_os = "linux")]
const CREATE_FLAGS: c_int = 0x241;
#[cfg(target_os = "wasi")]
const CREATE_FLAGS: c_int = 0x10000000 | 0x1000 | 0x8000;
const CREATE_MODE: c_uint = 0o666;

/// One `struct iovec`.
#[repr(C)]
struct Segment {
    base: *const c_void,
    length: usize,
}

impl Segment {
    fn of(bytes: &[u8]) -> Self {
        Self {
            base: bytes.as_ptr().cast(),
            length: bytes.len(),
        }
    }
}

/// Owns a writable descriptor. A failed open leaves the sentinel -1.
/// Only this owner closes its descriptor. The compiler releases its pending
/// buffer before explicitly closing this handle.
#[repr(transparent)]
pub struct OutputDescriptor(c_int);

impl OutputDescriptor {
    #[inline]
    pub fn create(path: &CStr) -> Self {
        // SAFETY: path is live and terminated. CREATE_FLAGS asks for the
        // mode and CREATE_MODE has the exact promoted unsigned type.
        Self(unsafe { open64(path.as_ptr(), CREATE_FLAGS, CREATE_MODE) })
    }

    #[inline]
    pub fn is_open(&self) -> bool {
        self.0 >= 0
    }

    /// One write with no retry and the unmodified host result.
    #[inline]
    pub fn write_once(&self, bytes: &[u8]) -> isize {
        // SAFETY: bytes is live for this synchronous call; write reads at
        // most bytes.len() bytes and retains no pointer. Only close can
        // release the held descriptor, and this borrow excludes it.
        unsafe { write(self.0, bytes.as_ptr().cast(), bytes.len()) }
    }

    /// One two-segment write with no retry and the unmodified host result.
    #[inline]
    pub fn write_pair(&self, first: &[u8], second: &[u8]) -> isize {
        let segments = [Segment::of(first), Segment::of(second)];
        // SAFETY: both slices and the two-entry array stay live through
        // the synchronous call. writev only reads them and retains nothing.
        unsafe { writev(self.0, segments.as_ptr(), 2) }
    }

    /// Relinquish the descriptor even if libc reports a close failure.
    #[inline]
    pub fn close(&mut self) -> bool {
        let descriptor = std::mem::replace(&mut self.0, -1);
        if descriptor < 0 {
            return false;
        }
        // SAFETY: a nonnegative descriptor came from create. The sole
        // owner cleared its handle above, so it will not use it again.
        unsafe { close(descriptor) == 0 }
    }

    /// The held descriptor, borrowed; None when the open failed or after
    /// `close`. The borrow of self keeps `close` (which needs `&mut self`)
    /// and drop from releasing the descriptor while it is in use.
    #[inline]
    pub fn as_fd(&self) -> Option<BorrowedFd<'_>> {
        if self.0 < 0 {
            return None;
        }
        // SAFETY: a nonnegative value came from open64 in create, and only
        // close (taking &mut self) or drop releases it, both excluded while
        // the returned borrow of self lives.
        Some(unsafe { BorrowedFd::borrow_raw(self.0) })
    }
}

impl Drop for OutputDescriptor {
    fn drop(&mut self) {
        self.close();
    }
}

// Pinned Linux x86-64 fcntl commands and flags.
const F_DUPFD_CLOEXEC: c_int = 1030;
const F_GETFL: c_int = 3;
const F_SETFL: c_int = 4;
const F_SETPIPE_SZ: c_int = 1031;
const F_GETPIPE_SZ: c_int = 1032;
const EBUSY: c_int = 16;
const EINVAL: c_int = 22;

/// The capacity in bytes of the pipe or FIFO that `fd` refers to
/// (`fcntl(fd, F_GETPIPE_SZ)`).
///
/// Invariant: `BorrowedFd` keeps the descriptor open for the call; the
/// command only reads kernel state of the pipe and touches no user memory.
#[inline]
pub fn pipe_capacity(fd: BorrowedFd<'_>) -> std::io::Result<usize> {
    // SAFETY: F_GETPIPE_SZ takes no third argument and only reports the
    // pipe's capacity; the borrow keeps fd open for the call.
    let capacity = unsafe { fcntl(fd.as_raw_fd(), F_GETPIPE_SZ) };
    if capacity < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(capacity as usize)
}

/// Sets the capacity of the pipe or FIFO that `fd` refers to to at least
/// `bytes` (`fcntl(fd, F_SETPIPE_SZ, bytes)`) and returns the capacity the
/// kernel chose. More than `c_int::MAX` bytes is EINVAL.
///
/// Invariant: `BorrowedFd` keeps the descriptor open for the call; the
/// command changes only the kernel's buffer for the pipe, shared by every
/// descriptor of that pipe (a semantic effect, not a memory one), and
/// touches no user memory. fcntl is thread-safe and calls back nothing.
#[inline]
pub fn set_pipe_capacity(fd: BorrowedFd<'_>, bytes: usize) -> std::io::Result<usize> {
    let Ok(bytes) = c_int::try_from(bytes) else {
        return Err(std::io::Error::from_raw_os_error(EINVAL));
    };
    // SAFETY: F_SETPIPE_SZ takes one promoted c_int and changes only the
    // pipe's kernel buffer; the borrow keeps fd open for the call.
    let capacity = unsafe { fcntl(fd.as_raw_fd(), F_SETPIPE_SZ, bytes) };
    if capacity < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(capacity as usize)
}

/// Turns O_NONBLOCK on or off for the open file description of `fd`
/// (F_GETFL, then F_SETFL with only that bit changed).
///
/// Invariant: `BorrowedFd` keeps the descriptor open for both calls; the
/// commands change only the description's status flags, which every
/// descriptor sharing the description observes (semantic), and touch no
/// user memory.
#[inline]
pub fn set_nonblocking(fd: BorrowedFd<'_>, on: bool) -> std::io::Result<()> {
    // SAFETY: F_GETFL takes no third argument and only reports flags; the
    // borrow keeps fd open for the call.
    let flags = unsafe { fcntl(fd.as_raw_fd(), F_GETFL) };
    if flags < 0 {
        return Err(std::io::Error::last_os_error());
    }
    let flags = if on {
        flags | O_NONBLOCK
    } else {
        flags & !O_NONBLOCK
    };
    // SAFETY: F_SETFL takes one promoted c_int and changes only the status
    // flags; the borrow keeps fd open for the call.
    if unsafe { fcntl(fd.as_raw_fd(), F_SETFL, flags) } < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

// SAFETY: pinned Linux x86-64 glibc signature; mode_t is an unsigned int.
// mkfifo reads the terminated path only during the call.
unsafe extern "C" {
    fn mkfifo(path: *const c_char, mode: c_uint) -> c_int;
}

/// Creates a FIFO named `path` with permission bits `mode` (less the
/// umask), as `mkfifo(path, mode)`.
///
/// Invariant: the path is a borrowed NUL-terminated string that the kernel
/// copies during the call; no descriptor is created or touched.
#[inline]
pub fn make_fifo(path: &CStr, mode: c_uint) -> std::io::Result<()> {
    // SAFETY: a CStr guarantees readable, terminated path bytes during the
    // call; mkfifo retains no pointer.
    if unsafe { mkfifo(path.as_ptr(), mode) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// Whether a `StdinRedirect` is live anywhere in the process.
static STDIN_REDIRECTED: AtomicBool = AtomicBool::new(false);

/// While alive, descriptor 0 refers to the open file description of the
/// source given to [`StdinRedirect::new`]; dropping it makes descriptor 0
/// refer again to the description it had before.
///
/// Invariants:
/// - Descriptor 0 is never closed, only replaced atomically by dup2, so it
///   is never free for another open to take. Descriptor 0 belongs to the
///   process, not to a Rust owner: std treats 0-2 as always open and lends
///   them only as `BorrowedFd<'static>`, and owning one needs the unsafe
///   `OwnedFd::from_raw_fd`. Every descriptor this guard closes is its own.
/// - At most one guard is live in the process (a second `new` fails with
///   EBUSY while one lives), and a guard is neither `Send` nor `Sync`, so
///   restorations cannot nest or interleave out of order.
/// - The guard keeps no borrow of the source: dup2 gives descriptor 0 its
///   own reference to the description, so the source may be closed at once.
///
/// C stdio may still hold bytes it buffered from the previous file; that,
/// and other threads reading descriptor 0 meanwhile, are semantic effects.
///
/// ```compile_fail,E0277
/// fn send<T: Send>() {}
/// send::<urc_host::host_file::StdinRedirect>();
/// ```
pub struct StdinRedirect {
    saved: std::os::fd::OwnedFd,
    _not_send: std::marker::PhantomData<*mut ()>,
}

impl StdinRedirect {
    /// Saves descriptor 0 (F_DUPFD_CLOEXEC) and makes it refer to `source`
    /// (dup2). On failure descriptor 0 is unchanged and nothing stays open.
    #[inline]
    pub fn new(source: BorrowedFd<'_>) -> std::io::Result<Self> {
        if STDIN_REDIRECTED
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            return Err(std::io::Error::from_raw_os_error(EBUSY));
        }
        // SAFETY: F_DUPFD_CLOEXEC takes one promoted c_int (the lowest
        // acceptable number) and creates a new descriptor; descriptor 0 is
        // process-owned (see the type) and only read here.
        let saved = unsafe { fcntl(0, F_DUPFD_CLOEXEC, 0) };
        if saved < 0 {
            let error = std::io::Error::last_os_error();
            STDIN_REDIRECTED.store(false, Ordering::Release);
            return Err(error);
        }
        // SAFETY: fcntl just created this descriptor and nothing else owns it.
        let saved = unsafe { std::os::fd::OwnedFd::from_raw_fd(saved) };
        // SAFETY: the borrow keeps source open for the call; dup2 atomically
        // replaces descriptor 0, which no Rust owner holds (see the type).
        if unsafe { dup2(source.as_raw_fd(), 0) } < 0 {
            let error = std::io::Error::last_os_error();
            drop(saved);
            STDIN_REDIRECTED.store(false, Ordering::Release);
            return Err(error);
        }
        Ok(Self {
            saved,
            _not_send: std::marker::PhantomData,
        })
    }
}

impl Drop for StdinRedirect {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: the guard owns `saved`, open until the guard is dropped;
        // dup2 atomically replaces descriptor 0, which no Rust owner holds.
        unsafe { dup2(self.saved.as_raw_fd(), 0) };
        STDIN_REDIRECTED.store(false, Ordering::Release);
    }
}
// SAFETY: pinned Linux x86-64 glibc ABI. stat writes the full host record;
// open64 uses a mode only when requested by its flags; free consumes a libc
// allocation; strerror_r and readlink observe their caller's bounded windows. writev reads its
// prescribed iovec entries and their live slices while the call runs.
unsafe extern "C" {
    #[cfg(all(
        not(miri),
        any(target_os = "wasi", all(target_arch = "x86_64", target_os = "linux"))
    ))]
    fn stat(path: *const c_char, output: *mut HostStat) -> c_int;
    #[cfg_attr(not(target_os = "linux"), link_name = "open")]
    fn open64(path: *const c_char, flags: c_int, ...) -> c_int;
    fn writev(descriptor: c_int, segments: *const Segment, count: c_int) -> isize;
    fn free(block: *mut c_void);
    #[cfg(not(target_os = "linux"))]
    fn strerror_r(code: c_int, buffer: *mut c_char, length: usize) -> c_int;
    #[cfg(target_os = "linux")]
    fn strerror_r(code: c_int, buffer: *mut c_char, length: usize) -> *mut c_char;
    fn readlink(path: *const c_char, target: *mut u8, length: usize) -> isize;
}

// SAFETY: pinned Linux mode_t is an unsigned int. libc reads a terminated
// path only for the duration of the call.
unsafe extern "C" {
    fn chmod(path: *const c_char, mode: c_uint) -> c_int;
}

/// chmod(path, 0755), at the image writer's existing post-close boundary.
#[inline(always)]
pub fn make_executable(path: &CStr) -> c_int {
    // SAFETY: a CStr guarantees readable, terminated path bytes during chmod.
    unsafe { chmod(path.as_ptr(), 0o755) }
}

/// Normalize native metadata on systems with a different stat layout.
/// Miri uses the same path because it does not model libc stat.
#[cfg(any(
    miri,
    target_os = "macos",
    all(target_os = "linux", target_arch = "aarch64")
))]
pub fn stat_path(path: &CStr) -> Option<HostStat> {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::MetadataExt;
    let metadata = std::fs::metadata(std::ffi::OsStr::from_bytes(path.to_bytes())).ok()?;
    Some(HostStat {
        device: metadata.dev(),
        inode: metadata.ino(),
        links: metadata.nlink(),
        mode: metadata.mode(),
        uid: metadata.uid(),
        gid: metadata.gid(),
        padding: 0,
        rdev: metadata.rdev(),
        size: metadata.size() as i64,
        block_size: metadata.blksize() as i64,
        blocks: metadata.blocks() as i64,
        times: [
            metadata.atime(),
            metadata.atime_nsec(),
            metadata.mtime(),
            metadata.mtime_nsec(),
            metadata.ctime(),
            metadata.ctime_nsec(),
        ],
        reserved: [0; 3],
    })
}

#[cfg(test)]
mod descriptor_tests {
    use super::*;
    use std::io::{Read, Write};
    use std::os::fd::AsFd;

    #[test]
    fn pipe_capacity_and_blocking_mode_follow_the_requests() {
        let (mut reader, mut writer) = std::io::pipe().unwrap();
        let capacity = set_pipe_capacity(writer.as_fd(), 4096).unwrap();
        assert!(capacity >= 4096);
        assert_eq!(pipe_capacity(reader.as_fd()).unwrap(), capacity);
        assert_eq!(
            set_pipe_capacity(writer.as_fd(), usize::MAX)
                .unwrap_err()
                .raw_os_error(),
            Some(EINVAL)
        );
        set_nonblocking(writer.as_fd(), true).unwrap();
        let bulk = vec![7u8; capacity * 2];
        assert_eq!(writer.write(&bulk).unwrap(), capacity);
        assert_eq!(
            writer.write(&bulk).unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        set_nonblocking(reader.as_fd(), true).unwrap();
        let mut drained = vec![0u8; capacity * 2];
        assert_eq!(reader.read(&mut drained).unwrap(), capacity);
        assert_eq!(
            reader.read(&mut drained).unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        set_nonblocking(reader.as_fd(), false).unwrap();
        writer.write_all(b"x").unwrap();
        assert_eq!(reader.read(&mut drained).unwrap(), 1);
    }

    #[test]
    fn make_fifo_creates_a_fifo_once() {
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::FileTypeExt;
        let path = std::env::temp_dir().join(format!("cppgm-host-fifo-{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
        make_fifo(&name, 0o600).unwrap();
        assert!(
            std::fs::symlink_metadata(&path)
                .unwrap()
                .file_type()
                .is_fifo()
        );
        assert_eq!(
            make_fifo(&name, 0o600).unwrap_err().kind(),
            std::io::ErrorKind::AlreadyExists
        );
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn output_descriptor_lends_its_descriptor_while_open() {
        let path = std::env::temp_dir().join(format!("cppgm-host-out-{}", std::process::id()));
        let name = std::ffi::CString::new(path.to_str().unwrap()).unwrap();
        let mut output = OutputDescriptor::create(&name);
        let held = output.as_fd().unwrap().as_raw_fd();
        assert!(held >= 0);
        assert!(output.close());
        assert!(output.as_fd().is_none());
        std::fs::remove_file(&path).unwrap();
        let missing = OutputDescriptor::create(c"/nonexistent-directory/x");
        assert!(missing.as_fd().is_none());
    }

    /// Descriptor 0 follows the guard: redirected while it lives, restored
    /// on drop; a second live guard is refused.
    #[test]
    fn stdin_redirect_is_single_and_restores_descriptor_zero() {
        let identity = |path: &str| {
            use std::os::unix::fs::MetadataExt;
            let metadata = std::fs::metadata(path).unwrap();
            (metadata.dev(), metadata.ino())
        };
        let original = identity("/proc/self/fd/0");
        let path = std::env::temp_dir().join(format!("cppgm-host-stdin-{}", std::process::id()));
        std::fs::write(&path, b"redirected").unwrap();
        let source = std::fs::File::open(&path).unwrap();
        let guard = StdinRedirect::new(source.as_fd()).unwrap();
        drop(source);
        assert_eq!(
            identity("/proc/self/fd/0"),
            identity(path.to_str().unwrap())
        );
        let (_reader, writer) = std::io::pipe().unwrap();
        assert_eq!(
            StdinRedirect::new(writer.as_fd())
                .err()
                .unwrap()
                .raw_os_error(),
            Some(EBUSY)
        );
        drop(guard);
        assert_eq!(identity("/proc/self/fd/0"), original);
        // A new guard may follow once the first is gone.
        drop(StdinRedirect::new(writer.as_fd()).unwrap());
        assert_eq!(identity("/proc/self/fd/0"), original);
        std::fs::remove_file(&path).unwrap();
    }
}
