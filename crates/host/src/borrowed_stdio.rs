// SPDX-License-Identifier: Apache-2.0
//! Borrow the process FILEs without reading their storage in Rust.
//! Only libc performs stream operations. Compiler-side sentries, buffer
//! selection, format state and exit order remain with their owners.

use super::process_abi::{fflush, stderr};
use super::stdio::{Stat, fread, fstat, fwrite};
use std::ffi::{c_int, c_void};
use std::io;
use std::marker::PhantomData;
use std::mem::MaybeUninit;

// SAFETY: pinned Linux x86-64 glibc ABI. Only the C functions access opaque
// live FILEs. Borrowers exclude closing, replacement and reconfiguration.
unsafe extern "C" {
    #[cfg_attr(target_os = "macos", link_name = "__stdinp")]
    static mut stdin: *mut c_void;
    #[cfg_attr(target_os = "macos", link_name = "__stdoutp")]
    static mut stdout: *mut c_void;
    #[cfg_attr(target_os = "macos", link_name = "fseeko")]
    fn fseeko64(file: *mut c_void, offset: i64, whence: c_int) -> c_int;
    #[cfg_attr(target_os = "macos", link_name = "ftello")]
    fn ftello64(file: *mut c_void) -> i64;
    fn getc(file: *mut c_void) -> c_int;
    fn ungetc(byte: c_int, file: *mut c_void) -> c_int;
    fn putc(byte: c_int, file: *mut c_void) -> c_int;
    fn clearerr(file: *mut c_void);
    fn isatty(fd: c_int) -> c_int;
}

/// A process FILE identity. This never closes the FILE.
pub struct BorrowedFile(*mut c_void);

/// A zero-sized capability to access the C stdout when fallback selects it.
/// The C global is read when each operation needs it, as before.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct BorrowedStdout(PhantomData<*mut ()>);

/// # Safety
/// All three C FILEs are initialized and must remain live and unreconfigured
/// while these borrowers or any copied stdout capability are used. The
/// process tool boundary supplies this invariant.
#[inline]
pub unsafe fn borrow_standard_streams() -> (BorrowedFile, BorrowedStdout, BorrowedFile) {
    // SAFETY: the caller keeps both FILEs and their pointer slots live. This
    // copies only the two original identities; stdout is not read yet.
    unsafe {
        (
            BorrowedFile(stdin),
            BorrowedStdout(PhantomData),
            BorrowedFile(stderr),
        )
    }
}

/// The process's standard C FILEs (stdin, a stdout capability, stderr),
/// as [`borrow_standard_streams`] gives them, for any safe caller.
///
/// Invariant: glibc initializes the three FILEs statically and keeps them
/// valid for the whole process; every stdio call these handles make takes
/// the FILE's own lock, so copies may be used on any thread. No safe API
/// of the leaf crates closes, replaces or reconfigures these FILEs (the
/// same invariant `write_stderr` and `clear_standard_errors` rely on):
/// fclose, freopen and the C globals are reachable only through unsafe
/// code, and `FileHandle`/`Stream` close only FILEs they opened.
#[inline]
pub fn standard_files() -> (BorrowedFile, BorrowedStdout, BorrowedFile) {
    // SAFETY: the FILEs are initialized and stay live, unreplaced and
    // unreconfigured, because only unsafe code could change them (see above).
    unsafe { borrow_standard_streams() }
}

impl BorrowedFile {
    #[inline]
    pub fn seek(&mut self, position: i64, whence: c_int) -> i64 {
        // SAFETY: the borrowed FILE remains live. Both arguments have the
        // pinned ABI and tell is demanded only after a successful seek.
        unsafe {
            if fseeko64(self.0, position, whence) == 0 {
                ftello64(self.0)
            } else {
                -1
            }
        }
    }

    #[inline]
    pub fn get(&mut self) -> c_int {
        // SAFETY: this is a borrowed live FILE; libc retains no Rust storage.
        unsafe { getc(self.0) }
    }

    #[inline]
    pub fn peek(&mut self) -> c_int {
        // SAFETY: the FILE remains live through both calls. The same getc
        // result goes to ungetc, even on EOF, exactly as before.
        unsafe {
            let byte = getc(self.0);
            ungetc(byte, self.0);
            byte
        }
    }

    #[inline]
    pub fn read_into(&mut self, output: &mut [u8]) -> usize {
        // SAFETY: the live FILE is borrowed, and output is writable for its
        // full length. fread retains neither pointer.
        unsafe { fread(output.as_mut_ptr().cast(), 1, output.len(), self.0) }
    }

    #[inline]
    pub fn read_uninit<'a>(&mut self, output: &'a mut [MaybeUninit<u8>]) -> &'a [u8] {
        // SAFETY: the borrowed live FILE and exclusive writable window
        // remain live for this synchronous operation.
        let count = unsafe { fread(output.as_mut_ptr().cast(), 1, output.len(), self.0) };
        // SAFETY: fread stored exactly the count <= output.len() leading bytes.
        unsafe { std::slice::from_raw_parts(output.as_ptr().cast::<u8>(), count) }
    }

    #[inline]
    pub fn write(&mut self, bytes: &[u8]) -> usize {
        // SAFETY: the borrowed FILE is live and bytes is readable for the
        // request. fwrite retains neither pointer and returns the actual count.
        unsafe { fwrite(bytes.as_ptr().cast(), 1, bytes.len(), self.0) }
    }

    #[inline]
    pub fn put(&mut self, byte: u8) -> io::Result<()> {
        // SAFETY: the FILE is live and the byte is widened as unsigned.
        if unsafe { putc(byte as c_int, self.0) } == -1 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    #[inline]
    pub fn flush(&mut self) -> io::Result<()> {
        // SAFETY: the FILE is borrowed and live. fflush does not close it.
        if unsafe { fflush(self.0) } != 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
}

impl BorrowedStdout {
    #[inline(always)]
    fn file(self) -> BorrowedFile {
        // SAFETY: the process keeps stdout live while this capability is
        // usable. Copy its identity only when the operation needs it.
        BorrowedFile(unsafe { stdout })
    }

    #[inline]
    pub fn write(self, bytes: &[u8]) -> usize {
        self.file().write(bytes)
    }

    #[inline]
    pub fn put(self, byte: u8) -> io::Result<()> {
        self.file().put(byte)
    }

    #[inline]
    pub fn flush(self) -> io::Result<()> {
        self.file().flush()
    }
}

/// fstat into the caller's exact-width host record.
#[inline(always)]
pub fn descriptor_status(fd: c_int, status: &mut Stat) -> bool {
    // SAFETY: status is exclusive, aligned and sized for the pinned stat.
    unsafe { fstat(fd, status) == 0 }
}

/// isatty on a plain descriptor.
#[inline(always)]
pub fn is_terminal(fd: c_int) -> bool {
    // SAFETY: the host call takes a plain integer and accesses no Rust storage.
    unsafe { isatty(fd) != 0 }
}

/// Write `bytes` directly to the process's initialized C `stderr` stream.
pub fn write_stderr(bytes: &[u8]) -> usize {
    if bytes.is_empty() {
        return 0;
    }
    // SAFETY: libc initializes stderr before tool startup and no safe port API
    // closes or replaces it; `bytes` is a valid readable slice for this call.
    unsafe { fwrite(bytes.as_ptr().cast::<c_void>(), 1, bytes.len(), stderr) }
}

/// Clear the indicators of the process's initialized standard FILEs.
pub fn clear_standard_errors() {
    // SAFETY: libc initializes the three standard streams before the tool
    // starts. No safe port API closes, replaces or reconfigures these FILEs.
    // clearerr changes only the C indicators, in stdin/stdout/stderr order.
    unsafe {
        clearerr(stdin);
        clearerr(stdout);
        clearerr(stderr);
    }
}
