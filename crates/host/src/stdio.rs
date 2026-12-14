//! Owned stdio uses the same opaque FILE identity as the borrowed standard
//! streams. Only libc accesses its storage; Rust never forms a FILE reference.
use std::convert::Infallible;
use std::ffi::{c_char, c_int, c_void};
use std::ptr;

// SAFETY: pinned libc ABI. Callers supply a writable buffer of the stated size,
// a terminated format, and variadic arguments of the format's promoted types.
unsafe extern "C" {
    pub fn snprintf(out: *mut c_char, size: usize, format: *const c_char, ...) -> c_int;
}

// SAFETY: fclose has the pinned glibc C ABI. Callers supply a live stream,
// exclude concurrent use, and relinquish it even when buffered output fails.
unsafe extern "C" {
    pub fn fclose(file: *mut c_void) -> c_int;
}

// SAFETY: pinned glibc stdio ABI. Paths and modes are terminated; buffers are
// readable/writable for size*count bytes and do not alias the opaque live FILE.
// Only libc accesses FILE storage; ownership and synchronization stay at callers.
unsafe extern "C" {
    pub fn fopen(path: *const std::ffi::c_char, mode: *const std::ffi::c_char) -> *mut c_void;
    pub fn fread(out: *mut c_void, size: usize, count: usize, file: *mut c_void) -> usize;
    pub fn fwrite(data: *const c_void, size: usize, count: usize, file: *mut c_void) -> usize;
    pub fn ferror(file: *mut c_void) -> c_int;
    pub fn memchr(data: *const c_void, byte: c_int, count: usize) -> *mut c_void;
}

/// The first occurrence in this borrowed byte range, using the same
/// libc search as std::memchr.
#[inline]
pub fn find_byte(bytes: &[u8], byte: u8) -> Option<usize> {
    // SAFETY: the slice is initialized and readable for the whole request.
    // A nonnull result points inside this same range.
    unsafe {
        let found = memchr(bytes.as_ptr().cast(), i32::from(byte), bytes.len()).cast::<u8>();
        (!found.is_null()).then(|| found.offset_from(bytes.as_ptr()) as usize)
    }
}

/// fopen with borrowed terminated strings. libc reads both only up to their
/// terminators during the call and returns a new FILE or null.
#[inline(always)]
pub fn open(path: &std::ffi::CStr, mode: &std::ffi::CStr) -> *mut c_void {
    // SAFETY: both pointers name live NUL-terminated strings borrowed for the
    // call; fopen retains neither.
    unsafe { fopen(path.as_ptr(), mode.as_ptr()) }
}

/// open for a path held with its terminator in a byte slice, as a
/// ByteString's as_bytes_with_nul gives it. fopen stops at the first NUL,
/// which the asserted final byte guarantees lies inside the slice.
#[inline(always)]
pub fn open_terminated(path_with_nul: &[u8], mode: &std::ffi::CStr) -> *mut c_void {
    assert!(path_with_nul.last() == Some(&0));
    // SAFETY: the slice is live for the call and ends in NUL, so libc's read
    // of the path stays inside it; mode is a terminated CStr.
    unsafe { fopen(path_with_nul.as_ptr().cast(), mode.as_ptr()) }
}

/// An optionally open FILE with the original FileHandle's closing ownership.
/// Unlike Stream below, it also closes on destruction.
pub struct FileHandle {
    file_: *mut c_void,
}

impl FileHandle {
    /// # Safety
    /// file is null or a live libc FILE whose sole closing ownership is
    /// transferred here. Borrowers may use get() only while the stream remains
    /// open, may not close it, and must finish before close or destruction.
    pub unsafe fn new(file: *mut c_void) -> Self {
        Self { file_: file }
    }

    /// A handle that owns no FILE.
    pub fn null() -> Self {
        Self {
            file_: ptr::null_mut(),
        }
    }

    /// Open path with mode and take sole closing ownership of the new FILE;
    /// the handle holds null when fopen fails.
    pub fn open(path: &std::ffi::CStr, mode: &std::ffi::CStr) -> Self {
        Self {
            file_: open(path, mode),
        }
    }

    /// As open, for a path held with its terminator (see stdio::open_terminated).
    pub fn open_terminated(path_with_nul: &[u8], mode: &std::ffi::CStr) -> Self {
        Self {
            file_: open_terminated(path_with_nul, mode),
        }
    }
}

impl Drop for FileHandle {
    fn drop(&mut self) {
        if !self.file_.is_null() {
            // SAFETY: construction transferred sole closing ownership of this
            // live FILE. All borrowers have ended; fclose consumes it even on
            // failure. Rust never references its foreign storage.
            unsafe { fclose(self.file_) };
        }
    }
}

impl FileHandle {
    // Rust has no deleted special members. These distinct frozen identities
    // remain uncallable, as for the other translated noncopyable owners.
    pub fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }
    pub fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }

    pub fn get(&self) -> *mut c_void {
        self.file_
    }

    /// Write bytes without flushing or changing closing ownership.
    pub fn write(&mut self, data: &[u8]) -> usize {
        assert!(!self.file_.is_null());
        // SAFETY: this exclusive borrow retains the open FILE and the slice
        // supplies the disjoint readable bytes for this single libc call.
        unsafe { fwrite(data.as_ptr().cast(), 1, data.len(), self.file_) }
    }

    /// Read directly into initialized caller storage, keeping the FILE open.
    pub fn read_into(&mut self, data: &mut [u8]) -> usize {
        assert!(!self.file_.is_null());
        // SAFETY: the owner remains open and exclusively borrowed for the
        // call, and the disjoint slice is writable for its full length.
        unsafe { fread(data.as_mut_ptr().cast(), 1, data.len(), self.file_) }
    }

    /// Observe the error indicator without consuming the open stream.
    pub fn error(&self) -> c_int {
        assert!(!self.file_.is_null());
        // SAFETY: the owner keeps this opaque FILE live for ferror.
        unsafe { ferror(self.file_) }
    }

    pub fn close(&mut self) -> bool {
        let file = self.file_;
        self.file_ = ptr::null_mut();
        // SAFETY: nonnull file has sole closing ownership transferred by new;
        // borrowers have ended. Clear ownership before libc, including on
        // failure; the short circuit excludes null from fclose.
        file.is_null() || unsafe { fclose(file) == 0 }
    }
}

/// An open FILE that only close() releases. Dropping a Stream leaks the
/// FILE, as a C++ FILE* leaks when an exception bypasses fclose. Each method
/// is the one libc call it names, with the arguments the C++ passes.
pub struct Stream {
    file: std::ptr::NonNull<c_void>,
}

impl Stream {
    /// fopen(path, mode); None where fopen returns null.
    #[inline]
    pub fn open(path: &std::ffi::CStr, mode: &std::ffi::CStr) -> Option<Self> {
        std::ptr::NonNull::new(open(path, mode)).map(|file| Self { file })
    }

    /// open_terminated(path_with_nul, mode); None where fopen returns null.
    #[inline]
    pub fn open_terminated(path_with_nul: &[u8], mode: &std::ffi::CStr) -> Option<Self> {
        std::ptr::NonNull::new(open_terminated(path_with_nul, mode)).map(|file| Self { file })
    }

    /// tmpfile(); None where tmpfile returns null.
    #[inline]
    pub fn temporary() -> Option<Self> {
        std::ptr::NonNull::new(tmpfile()).map(|file| Self { file })
    }

    /// The FILE identity, for calls that take a FILE*.
    #[inline]
    pub fn as_ptr(&self) -> *mut c_void {
        self.file.as_ptr()
    }

    /// fseek(file, offset, origin).
    #[inline]
    pub fn seek(&mut self, offset: std::ffi::c_long, origin: c_int) -> c_int {
        // SAFETY: the FILE is open until close consumes this Stream, and the
        // exclusive borrow excludes concurrent use of it.
        unsafe { fseek(self.as_ptr(), offset, origin) }
    }

    /// ftell(file).
    #[inline]
    pub fn tell(&mut self) -> std::ffi::c_long {
        // SAFETY: the FILE is open until close consumes this Stream, and the
        // exclusive borrow excludes concurrent use of it.
        unsafe { ftell(self.as_ptr()) }
    }

    /// rewind(file).
    #[inline]
    pub fn rewind(&mut self) {
        // SAFETY: the FILE is open until close consumes this Stream, and the
        // exclusive borrow excludes concurrent use of it.
        unsafe { rewind(self.as_ptr()) }
    }

    /// fread(chunk, 1, chunk.len(), file), returning the bytes it stored.
    #[inline]
    pub fn read<'c>(&mut self, chunk: &'c mut [std::mem::MaybeUninit<u8>]) -> &'c [u8] {
        // SAFETY: as in seek; chunk is writable for its whole length and
        // fread needs none of it initialized.
        let count = unsafe { fread(chunk.as_mut_ptr().cast(), 1, chunk.len(), self.as_ptr()) };
        // SAFETY: fread stored exactly the count <= chunk.len() leading bytes.
        unsafe { std::slice::from_raw_parts(chunk.as_ptr().cast::<u8>(), count) }
    }

    /// fread(buffer, 1, buffer.len(), file) into initialized bytes,
    /// returning fread's count.
    #[inline]
    pub fn read_into(&mut self, buffer: &mut [u8]) -> usize {
        // SAFETY: as in seek; buffer is writable for its whole length.
        unsafe { fread(buffer.as_mut_ptr().cast(), 1, buffer.len(), self.as_ptr()) }
    }

    /// fwrite(data, 1, data.len(), file), returning fwrite's count.
    #[inline]
    pub fn write(&mut self, data: &[u8]) -> usize {
        // SAFETY: as in seek; data is readable for its whole length.
        unsafe { fwrite(data.as_ptr().cast(), 1, data.len(), self.as_ptr()) }
    }

    /// The size reported by fstat(fileno(file)) for a regular file.
    /// Failed status queries and nonregular files have no reserve hint.
    #[inline]
    pub fn regular_file_size(&mut self) -> Option<i64> {
        let mut status = std::mem::MaybeUninit::<Stat>::uninit();
        // SAFETY: this exclusive borrow supplies a live FILE. The writable
        // status slot is disjoint and has the pinned host's size and alignment.
        if unsafe { fstat(fileno(self.as_ptr()), status.as_mut_ptr()) } != 0 {
            return None;
        }
        // SAFETY: successful fstat initialized mode and size. Read only
        // these scalars, without requiring padding or reserved bytes.
        unsafe {
            let status = status.as_ptr();
            if ((*status).mode & 0o170000) == 0o100000 {
                Some((*status).size)
            } else {
                None
            }
        }
    }

    /// ferror(file).
    #[inline]
    pub fn error(&self) -> c_int {
        // SAFETY: as in seek; ferror only reads the stream's error flag.
        unsafe { ferror(self.as_ptr()) }
    }

    /// `fscanf(file, "%llu %llu", &mut a, &mut b)` returning `(matched, a, b)`.
    #[inline]
    pub fn scan_two_u64(&mut self) -> (c_int, u64, u64) {
        let (mut a, mut b) = (0u64, 0u64);
        // SAFETY: `self.as_ptr()` is a live exclusively borrowed FILE, and `a`
        // and `b` are disjoint initialized aligned `u64` slots matching `%llu`.
        let matched = unsafe { fscanf(self.as_ptr(), c"%llu %llu".as_ptr(), &mut a, &mut b) };
        (matched, a, b)
    }

    /// fclose(file), releasing the FILE even when it fails.
    #[inline]
    pub fn close(self) -> c_int {
        // SAFETY: the FILE is open, and consuming self ends every use of it.
        unsafe { fclose(self.as_ptr()) }
    }
}

/// tmpfile takes no argument and returns a new FILE or null.
#[inline(always)]
pub fn tmpfile() -> *mut c_void {
    // SAFETY: tmpfile reads and writes no Rust memory.
    unsafe { tmpfile_raw() }
}

/// remove with a borrowed terminated path; libc reads it only during the call.
#[inline(always)]
pub fn remove_path(path: &std::ffi::CStr) -> c_int {
    // SAFETY: path names a live NUL-terminated string borrowed for the call.
    unsafe { remove(path.as_ptr()) }
}

/// remove_path for a path held with its terminator in a byte slice.
#[inline(always)]
pub fn remove_terminated(path_with_nul: &[u8]) -> c_int {
    assert!(path_with_nul.last() == Some(&0));
    // SAFETY: the slice is live for the call and ends in NUL, so libc's read
    // of the path stays inside it.
    unsafe { remove(path_with_nul.as_ptr().cast()) }
}

// SAFETY: pinned glibc ABI, using only opaque live FILE identities. The caller
// owns or borrows each stream exclusively and supplies representable offsets.
unsafe extern "C" {
    #[link_name = "tmpfile"]
    fn tmpfile_raw() -> *mut c_void;
    pub fn fseek(file: *mut c_void, offset: std::ffi::c_long, origin: c_int) -> c_int;
    pub fn rewind(file: *mut c_void);
}

// SAFETY: pinned glibc ABI; callers retain exclusive access to a live opaque
// FILE. long is i64 on this host; no foreign storage is referenced by Rust.
unsafe extern "C" {
    pub fn ftell(file: *mut c_void) -> std::ffi::c_long;
}

/// Pinned Linux x86-64 glibc struct stat. Only fstat writes this POD record;
/// mode/size are observed only after success. Times retain their ABI slots.
#[repr(C)]
#[derive(Default)]
pub struct Stat {
    pub device: u64,
    pub inode: u64,
    pub links: u64,
    pub mode: u32,
    pub uid: u32,
    pub gid: u32,
    pub padding: i32,
    pub rdev: u64,
    pub size: i64,
    pub block_size: std::ffi::c_long,
    pub blocks: i64,
    pub times: [i64; 6],
    pub reserved: [i64; 3],
}
const _: () = assert!(std::mem::size_of::<Stat>() == 144);

// SAFETY: pinned Linux x86-64 glibc ABI. fileno borrows a live exclusive
// opaque FILE; fstat writes a disjoint, aligned, full-size Stat record.
unsafe extern "C" {
    pub fn fileno(file: *mut c_void) -> c_int;
    #[cfg(any(target_os = "wasi", all(target_arch = "x86_64", target_os = "linux")))]
    pub fn fstat(fd: c_int, status: *mut Stat) -> c_int;
    #[cfg(any(target_os = "macos", all(target_arch = "aarch64", target_os = "linux")))]
    #[cfg_attr(
        all(target_os = "macos", target_arch = "x86_64"),
        link_name = "fstat$INODE64"
    )]
    #[cfg_attr(target_arch = "aarch64", link_name = "fstat")]
    fn native_fstat(fd: c_int, status: *mut [u64; 18]) -> c_int;
}

/// # Safety
/// The caller provides an exclusive, aligned output Stat and a live descriptor.
/// Only mode, size, device number and preferred block size are used by stdio.
#[cfg(any(target_os = "macos", all(target_arch = "aarch64", target_os = "linux")))]
pub(crate) unsafe fn fstat(fd: c_int, status: *mut Stat) -> c_int {
    let mut raw = [0u64; 18];
    // SAFETY: Darwin stat64 (144 bytes) and Linux arm64 stat (128 bytes)
    // both fit the aligned zeroed storage. fstat retains no pointers.
    let result = unsafe { native_fstat(fd, &mut raw) };
    if result != 0 {
        return result;
    }
    // Both supported ABIs are little endian. Normalize only the fields read
    // by descriptor_status and the regular file size hint.
    #[cfg(target_os = "macos")]
    let record = Stat {
        mode: (raw[0] >> 32) as u16 as u32,
        rdev: raw[3] as u32 as u64,
        size: raw[12] as i64,
        block_size: raw[14] as i32 as i64,
        ..Stat::default()
    };
    #[cfg(target_os = "linux")]
    let record = Stat {
        mode: raw[2] as u32,
        rdev: raw[4],
        size: raw[6] as i64,
        block_size: raw[7] as i32 as i64,
        ..Stat::default()
    };
    // SAFETY: the caller lends a writable Stat. No previous bytes are read.
    unsafe { status.write(record) };
    0
}

// SAFETY: pinned glibc ABI; remove reads a terminated live path during the
// call and retains no pointer. It removes files or empty directories as in C++.
unsafe extern "C" {
    pub fn remove(path: *const std::ffi::c_char) -> c_int;
    #[cfg_attr(target_os = "linux", link_name = "__isoc23_fscanf")]
    fn fscanf(file: *mut c_void, format: *const c_char, ...) -> c_int;
}

/// Format a promoted double using the existing classic-locale %a conversion.
/// Return the underlying snprintf count, with the same truncation semantics.
#[inline(always)]
pub fn hexfloat(buffer: &mut [u8], value: f64) -> c_int {
    // SAFETY: %a consumes exactly one promoted double. The slice owns
    // buffer.len() writable bytes and snprintf retains no pointer to it.
    unsafe {
        snprintf(
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            c"%a".as_ptr(),
            value,
        )
    }
}

/// Host signed decimal formatting with the same bounded output as snprintf.
#[inline(always)]
pub fn signed_decimal(buffer: &mut [u8], value: i64) {
    // SAFETY: the slice has buffer.len() writable bytes. The fixed %lld
    // consumes exactly the promoted pinned-host i64 and retains no pointer.
    unsafe {
        snprintf(
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            c"%lld".as_ptr(),
            value,
        );
    }
}

/// Format the two halves of a wide integer with their original fixed widths.
#[inline(always)]
pub fn wide_hexadecimal(buffer: &mut [u8], high: u64, low: u64) {
    // SAFETY: both %llx arguments are pinned-host u64. The slice provides
    // the complete writable output extent, borrowed only during snprintf.
    unsafe {
        snprintf(
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            c"0x%016llx%016llx".as_ptr(),
            high,
            low,
        );
    }
}

/// Format an object representation using its byte count and alignment.
#[inline(always)]
pub fn object_type_text(buffer: &mut [u8], bytes: u64, alignment: u32) {
    // SAFETY: the pinned-host %llu and %u arguments match u64 and u32.
    // The slice provides the full writable extent; snprintf retains no pointer.
    unsafe {
        snprintf(
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            c"obj<%llux%u>".as_ptr(),
            bytes,
            alignment,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::Stream;

    #[test]
    fn reserve_hint_is_for_regular_files_only() {
        let mut file = Stream::temporary().unwrap();
        assert_eq!(file.regular_file_size(), Some(0));
        assert_eq!(file.write(b"object"), 6);
        assert_eq!(file.seek(0, 0), 0);
        assert_eq!(file.regular_file_size(), Some(6));
        assert_eq!(file.close(), 0);

        let mut device = Stream::open(c"/dev/null", c"rb").unwrap();
        assert_eq!(device.regular_file_size(), None);
        assert_eq!(device.close(), 0);
    }
}
