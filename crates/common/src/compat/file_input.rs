// SPDX-License-Identifier: Apache-2.0

//! The binary ifstream/filebuf operations used by SourceFiles. File owns only
//! the host descriptor. Paths use the c_str prefix; cache keys retain all bytes.

use super::byte_string::{ByteString, StringError};
use super::host_file::{
    EIO, HostMallocBlock, errno_window, fill_prefix, open_read_only, refill_prefix,
};
pub use super::host_file::{open_nonblocking_read, stat_path};
use super::stream::InputStreamBuffer;
use super::{BadAlloc, RuntimeError};
use std::ffi::{CStr, c_int};
use std::fs::File;
use std::io::{ErrorKind, Read, Seek, SeekFrom};
use std::mem::MaybeUninit;

/// The bytes of the path up to its first NUL: the C++ `c_str()` the system
/// sees.
pub fn path_prefix(path: &ByteString) -> &CStr {
    // The terminated content always holds a NUL, so the empty fallback is
    // never taken.
    CStr::from_bytes_until_nul(path.as_bytes_with_nul()).unwrap_or_default()
}

#[derive(Debug)]
pub enum FileReadFailure {
    Allocation(BadAlloc),
    String(StringError),
    Io(IoFailure),
}

#[derive(Debug)]
pub enum IoErrorCategory {
    Generic,
    Iostream,
}

#[derive(Debug)]
pub struct IoFailure {
    _legacy_message: RuntimeError,
    pub runtime_error: RuntimeError,
    pub code: c_int,
    pub category: IoErrorCategory,
}

impl IoFailure {
    pub fn what(&self) -> &CStr {
        self.runtime_error.what()
    }
}

/// The failure for a host read error: `operation` names the failing read and
/// `code` is the errno value. The message is the operation, ": " and the
/// code's description (or "iostream error" for code zero), assembled by two
/// insertions at the front of the description. It is then copied into two
/// separately allocated messages, the main one first; the working string is
/// released between them. Each failure releases what exists so far.
fn read_failure(operation: &'static [u8], code: c_int) -> FileReadFailure {
    let (description, reported_code, category) = if code != 0 {
        (describe_error(code), code, IoErrorCategory::Generic)
    } else {
        (
            ByteString::from_bytes(b"iostream error"),
            1,
            IoErrorCategory::Iostream,
        )
    };
    let mut message = match description {
        Ok(message) => message,
        Err(error) => return FileReadFailure::String(error),
    };
    if let Err(error) = message.insert_prefix(b": ") {
        return FileReadFailure::String(error);
    }
    if let Err(error) = message.insert_prefix(operation) {
        return FileReadFailure::String(error);
    }
    let runtime_error = match RuntimeError::new(message.as_bytes()) {
        Ok(runtime_error) => runtime_error,
        Err(error) => return FileReadFailure::Allocation(error),
    };
    drop(message);
    // The message holds no zero byte, so its C string is all of it.
    let legacy_message = match RuntimeError::new(runtime_error.what().to_bytes()) {
        Ok(legacy_message) => legacy_message,
        Err(error) => return FileReadFailure::Allocation(error),
    };
    FileReadFailure::Io(IoFailure {
        _legacy_message: legacy_message,
        runtime_error,
        code: reported_code,
        category,
    })
}

/// The host's description of a nonzero errno value, from the GNU strerror_r
/// in a string sized by resize_and_overwrite: a 60-byte window first, and a
/// window as long as a static message that did not fit, until the text is
/// nonempty.
fn describe_error(code: c_int) -> Result<ByteString, StringError> {
    let mut text = ByteString::new();
    let mut window = 60;
    loop {
        let mut needed = window;
        text.resize_and_overwrite(window, |storage| {
            let (written, next) = errno_window(code, storage);
            needed = next;
            written
        })?;
        if !text.is_empty() {
            return Ok(text);
        }
        window = needed;
    }
}

/// The size of the C library's `FILE` object behind the C++ `basic_filebuf`.
const FILE_BLOCK_BYTES: usize = 472;
/// The C++ `basic_filebuf` buffer.
const BUFFER_BYTES: usize = 8192;
/// A refill reads one byte less than the buffer: the C++ keeps the last byte
/// for put-back.
const REFILL_BYTES: usize = BUFFER_BYTES - 1;

const REFILL: &[u8] = b"basic_filebuf::underflow error reading the file";
const BULK: &[u8] = b"basic_filebuf::xsgetn error reading the file";

/// `std::ifstream` in binary mode. The fields drop in the C++ order: the
/// buffer is released, then the descriptor closed, then the `FILE` block
/// freed.
pub struct FileInput {
    /// The 8192-byte buffer; its length is the valid prefix of the last
    /// refill, and the storage after it is never initialized.
    buffer: Vec<u8>,
    file: File,
    _block: HostMallocBlock,
}

impl FileInput {
    /// Measured C++ order: `malloc(472)`, the open, then the 8192-byte buffer.
    /// A failed open frees the block; a failed buffer request closes the
    /// descriptor, then frees the block, then reports `BadAlloc`.
    pub fn open(path: &ByteString) -> Result<Option<Self>, BadAlloc> {
        let Some(block) = HostMallocBlock::new(FILE_BLOCK_BYTES) else {
            return Ok(None);
        };
        let Some(file) = open_read_only(path_prefix(path)) else {
            return Ok(None);
        };
        let mut buffer = Vec::new();
        if buffer.try_reserve_exact(BUFFER_BYTES).is_err() {
            // Locals drop in reverse order: the descriptor, then the block.
            return Err(BadAlloc);
        }
        Ok(Some(Self {
            buffer,
            file,
            _block: block,
        }))
    }

    /// The byte at `cursor` in the buffer, advancing the cursor, after a
    /// refill when the cursor has reached the valid prefix's end. `None` at
    /// the end of the file; a later call reads again.
    pub fn next_byte(&mut self, cursor: &mut usize) -> Result<Option<u8>, FileReadFailure> {
        if let Some(&byte) = self.buffer.get(*cursor) {
            *cursor += 1;
            return Ok(Some(byte));
        }
        self.refill(cursor)
    }

    /// One read of 8191 bytes into the buffer's uninitialized storage, which
    /// becomes the valid prefix, then the first byte as for next_byte.
    #[cold]
    fn refill(&mut self, cursor: &mut usize) -> Result<Option<u8>, FileReadFailure> {
        if let Err(code) = refill_prefix(&self.file, &mut self.buffer, REFILL_BYTES) {
            return Err(read_failure(REFILL, code));
        }
        *cursor = 0;
        let Some(&byte) = self.buffer.first() else {
            return Ok(None);
        };
        *cursor = 1;
        Ok(Some(byte))
    }
}

/// An lseek result as the C++ position: the new offset, or −1.
fn seek_result(result: std::io::Result<u64>) -> i64 {
    result.map_or(-1, |offset| offset as i64)
}

/// Each seek is one lseek on the descriptor. The bulk reads go directly to the
/// caller's storage, as the C++ direct-read path does; byte iteration and bulk
/// reads are never mixed on one stream.
impl InputStreamBuffer for FileInput {
    type Error = FileReadFailure;

    fn seek_current(&mut self) -> Result<i64, Self::Error> {
        Ok(seek_result((&self.file).stream_position()))
    }
    fn seek_end(&mut self) -> Result<i64, Self::Error> {
        Ok(seek_result((&self.file).seek(SeekFrom::End(0))))
    }
    /// A negative position reaches lseek unchanged and fails there.
    fn seek_position(&mut self, position: i64) -> Result<i64, Self::Error> {
        Ok(seek_result(
            (&self.file).seek(SeekFrom::Start(position as u64)),
        ))
    }
    fn getn(&mut self, output: &mut [u8]) -> Result<isize, Self::Error> {
        let mut filled = 0;
        while filled < output.len() {
            match (&self.file).read(&mut output[filled..]) {
                Ok(0) => break,
                Ok(count) => filled += count,
                Err(error) if error.kind() == ErrorKind::Interrupted => {}
                Err(error) => {
                    return Err(read_failure(BULK, error.raw_os_error().unwrap_or(EIO)));
                }
            }
        }
        Ok(filled as isize)
    }
    fn getn_into<'a>(
        &mut self,
        output: &'a mut [MaybeUninit<u8>],
    ) -> Result<&'a [u8], Self::Error> {
        fill_prefix(&self.file, output).map_err(|code| read_failure(BULK, code))
    }
}

#[cfg(test)]
mod tests {
    //! read_failure for the codes no host read in a test can produce, with the
    //! requests and releases observed by a recording, fault-injecting
    //! allocator installed for this library's unit-test binary only.
    use super::*;
    use crate::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};
    use std::alloc::Layout;
    use std::cell::Cell;

    const CAPACITY: usize = 64;
    thread_local! {
        static WATCH: Cell<bool> = const { Cell::new(false) };
        static REQUESTS: Cell<usize> = const { Cell::new(0) };
        static REFUSE: Cell<usize> = const { Cell::new(usize::MAX) };
        static LENGTH: Cell<usize> = const { Cell::new(0) };
        static LOG: [Cell<(u8, usize, usize)>; CAPACITY] =
            const { [const { Cell::new((0, 0, 0)) }; CAPACITY] };
    }

    fn note(kind: u8, layout: Layout) {
        let at = LENGTH.get();
        LENGTH.set(at + 1);
        if at < CAPACITY {
            LOG.with(|log| log[at].set((kind, layout.size(), layout.align())));
        }
    }

    struct Recorder;
    impl AllocationPolicy for Recorder {
        fn allocate(layout: Layout) -> bool {
            if !WATCH.get() {
                return true;
            }
            let index = REQUESTS.get();
            REQUESTS.set(index + 1);
            if index == REFUSE.get() {
                note(b'!', layout);
                return false;
            }
            true
        }
        fn allocated(layout: Layout, pointer: *mut u8) {
            if WATCH.get() && !pointer.is_null() {
                note(b'+', layout);
            }
        }
        fn deallocate(_pointer: *mut u8, layout: Layout) {
            if WATCH.get() {
                note(b'-', layout);
            }
        }
    }

    #[global_allocator]
    static ALLOCATOR: ProbeAllocator<Recorder> = ProbeAllocator::new();

    fn record<R>(refuse: Option<usize>, run: impl FnOnce() -> R) -> (R, Vec<String>) {
        LENGTH.set(0);
        REQUESTS.set(0);
        REFUSE.set(refuse.unwrap_or(usize::MAX));
        WATCH.set(true);
        let result = run();
        WATCH.set(false);
        let length = LENGTH.get();
        assert!(length <= CAPACITY);
        let events = (0..length)
            .map(|index| {
                let (kind, size, align) = LOG.with(|log| log[index].get());
                format!("{}{size}/{align}", kind as char)
            })
            .collect();
        (result, events)
    }

    const BULK: &[u8] = b"basic_filebuf::xsgetn error reading the file";
    const REFILL: &[u8] = b"basic_filebuf::underflow error reading the file";

    #[test]
    fn messages_codes_and_requests() {
        type MessageCase<'a> = (&'a [u8], c_int, &'a [u8], c_int, bool, &'a [&'a str]);
        let cases: [MessageCase<'_>; 5] = [
            (
                BULK,
                21,
                b"basic_filebuf::xsgetn error reading the file: Is a directory",
                21,
                true,
                &["+61/1", "+85/8", "-61/1", "+85/8"],
            ),
            (
                BULK,
                5,
                b"basic_filebuf::xsgetn error reading the file: Input/output error",
                5,
                true,
                &["+61/1", "+121/1", "-61/1", "+89/8", "-121/1", "+89/8"],
            ),
            (
                REFILL,
                5,
                b"basic_filebuf::underflow error reading the file: Input/output error",
                5,
                true,
                &["+61/1", "+121/1", "-61/1", "+92/8", "-121/1", "+92/8"],
            ),
            (
                BULK,
                0,
                b"basic_filebuf::xsgetn error reading the file: iostream error",
                1,
                false,
                &["+31/1", "+61/1", "-31/1", "+85/8", "-61/1", "+85/8"],
            ),
            (
                BULK,
                200,
                b"basic_filebuf::xsgetn error reading the file: Unknown error 200",
                200,
                true,
                &["+61/1", "+121/1", "-61/1", "+88/8", "-121/1", "+88/8"],
            ),
        ];
        for (operation, code, message, reported, generic, expected) in cases {
            let (failure, events) = record(None, || read_failure(operation, code));
            let FileReadFailure::Io(failure) = failure else {
                panic!("code {code}: {failure:?}");
            };
            assert_eq!(failure.what().to_bytes(), message);
            assert_eq!(failure._legacy_message.what().to_bytes(), message);
            assert_eq!(failure.code, reported);
            assert_eq!(
                matches!(failure.category, IoErrorCategory::Generic),
                generic
            );
            assert_eq!(events, expected, "code {code}");
            let size = 24 + message.len() + 1;
            let ((), releases) = record(None, move || drop(failure));
            assert_eq!(releases, [format!("-{size}/8"), format!("-{size}/8")]);
        }
    }

    #[test]
    fn known_descriptions() {
        for (code, description) in [
            (1, &b"Operation not permitted"[..]),
            (2, b"No such file or directory"),
            (12, b"Cannot allocate memory"),
            (13, b"Permission denied"),
            (22, b"Invalid argument"),
            (-1, b"Unknown error -1"),
            (4096, b"Unknown error 4096"),
        ] {
            let text = describe_error(code).unwrap();
            assert_eq!(text.as_bytes(), description);
            assert_eq!(text.capacity(), 60);
        }
    }

    /// Refuse each request in turn: steps 1 to 3 fail as String, steps 4 and
    /// 6 as Allocation, each after releasing what existed.
    #[test]
    fn refusal_at_each_step() {
        #[derive(Debug, PartialEq)]
        enum Variant {
            String,
            Allocation,
        }
        type RefusalCase<'a> = (&'a [u8], c_int, &'a [(Variant, &'a [&'a str])]);
        let cases: [RefusalCase<'_>; 3] = [
            (
                BULK,
                21,
                &[
                    (Variant::String, &["!61/1"]),
                    (Variant::Allocation, &["+61/1", "!85/8", "-61/1"]),
                    (
                        Variant::Allocation,
                        &["+61/1", "+85/8", "-61/1", "!85/8", "-85/8"],
                    ),
                ],
            ),
            (
                BULK,
                5,
                &[
                    (Variant::String, &["!61/1"]),
                    (Variant::String, &["+61/1", "!121/1", "-61/1"]),
                    (
                        Variant::Allocation,
                        &["+61/1", "+121/1", "-61/1", "!89/8", "-121/1"],
                    ),
                    (
                        Variant::Allocation,
                        &[
                            "+61/1", "+121/1", "-61/1", "+89/8", "-121/1", "!89/8", "-89/8",
                        ],
                    ),
                ],
            ),
            (
                BULK,
                0,
                &[
                    (Variant::String, &["!31/1"]),
                    (Variant::String, &["+31/1", "!61/1", "-31/1"]),
                    (
                        Variant::Allocation,
                        &["+31/1", "+61/1", "-31/1", "!85/8", "-61/1"],
                    ),
                    (
                        Variant::Allocation,
                        &[
                            "+31/1", "+61/1", "-31/1", "+85/8", "-61/1", "!85/8", "-85/8",
                        ],
                    ),
                ],
            ),
        ];
        for (operation, code, refusals) in cases {
            for (refuse, (variant, expected)) in refusals.iter().enumerate() {
                let (failure, events) = record(Some(refuse), || read_failure(operation, code));
                let found = match failure {
                    FileReadFailure::String(StringError::Allocation(_)) => Variant::String,
                    FileReadFailure::Allocation(_) => Variant::Allocation,
                    other => panic!("code {code}, refusal {refuse}: {other:?}"),
                };
                assert_eq!(&found, variant, "code {code}, refusal {refuse}");
                assert_eq!(events, *expected, "code {code}, refusal {refuse}");
            }
        }
    }
}
