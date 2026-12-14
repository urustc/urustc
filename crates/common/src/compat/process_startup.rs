// The runner policy of the compiler's tool binaries. The C entry symbol and
// the startup section entry stay with each binary (`crates/c-api/bin/tool_entry.rs`);
// the WASI heap exports (`sbrk`, `__cppgm_wasi_heap_break`) are the host
// leaf's (`urc_host::process_abi`).
use super::process_abi::{ProcessArguments, ProcessEntry, abort_after_stderr};
use std::ffi::c_int;

/// The C process entry shared by every tool binary: wrap argv and the three
/// standard FILEs, run the tool, then flush as the C++ ios_base::Init
/// finalizer does before libc exit.
///
#[inline(always)]
pub fn run_tool<'a>(
    entry: ProcessEntry<'a>,
    body: impl FnOnce(
        &ProcessArguments<'a>,
        &mut super::standard_streams::StandardInput,
        &mut dyn super::output_stream::OutputStream,
        &mut super::standard_streams::StandardError<'_>,
        &mut u8,
    ) -> Result<c_int, super::byte_string::StringError>,
) -> c_int {
    use super::output_stream::{ClassicOutputStream, OutputStream, OutputStreamBuffer};
    use super::standard_streams::{StandardError, standard_buffers};
    super::process_abi::retain_emergency_pool();
    let (args, streams) = entry.into_parts();
    let (mut cin, mut out_buffer, mut err_buffer) = standard_buffers(streams);
    let mut cout = ClassicOutputStream::new(&mut out_buffer);
    let mut cerr = StandardError::new(&mut err_buffer);
    let mut clog_state = 0;
    let status = match body(&args, &mut cin, &mut cout, &mut cerr, &mut clog_state) {
        Ok(status) => status,
        Err(error) => terminate(error),
    };
    // The reference's ios_base::Init finalizer flushes cout before libc exit.
    cout.flush();
    cerr.flush(&mut cout);
    // clog shares stderr's streambuf, with independent default-good state.
    let _ = err_buffer.pubsync();
    status
}

/// Uncaught std::exception at the C++ runner boundary invokes the host's
/// terminate handler. Report the same catch type/message and raise SIGABRT.
pub fn terminate(error: super::byte_string::StringError) -> ! {
    use super::byte_string::StringError;
    match &error {
            StringError::Allocation(_) => abort_after_stderr(
                c"terminate called after throwing an instance of 'std::bad_alloc'\n  what():  std::bad_alloc\n",
                || None,
            ),
            StringError::Length(message) => abort_after_stderr(
                c"terminate called after throwing an instance of 'std::length_error'\n  what():  ",
                || Some(message.what()),
            ),
        }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn copy_host_error<R>(errno: std::ffi::c_int, copy: impl FnOnce(&[u8]) -> R) -> R {
    super::process_abi::with_host_error_text(errno, copy)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn host_error_string(
    errno: c_int,
) -> Result<super::byte_string::ByteString, super::byte_string::StringError> {
    copy_host_error(errno, super::byte_string::ByteString::from_bytes)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn append_host_error(
    message: &mut super::byte_string::ByteString,
    errno: c_int,
) -> Result<(), super::byte_string::StringError> {
    copy_host_error(errno, |text| message.append(text))
}
