//! Shared native entry boundary for the nine compiler tools.
use std::ffi::{c_char, c_int};

// Only an executable with its own source startup action emits an entry.
// Empty arrays contribute no function pointer to the runtime table.
#[cfg(not(any(miri, target_os = "wasi")))]
const STARTUP_COUNT: usize = crate::TOOL_STARTUP.is_some() as usize;

#[cfg(not(any(miri, target_os = "wasi")))]
#[used]
// SAFETY: the native runtime invokes each pointer in this section once,
// before main, using the native C ABI. The only nonempty payload is
// abimangle's no-argument vocabulary initializer. It initializes only its own
// static storage. The empty array cannot contain or invoke the filler.
#[cfg_attr(target_os = "macos", unsafe(link_section = "__DATA,__mod_init_func"))]
#[cfg_attr(not(target_os = "macos"), unsafe(link_section = ".init_array"))]
static TOOL_STARTUP_INITIALIZER: [unsafe extern "C" fn(); STARTUP_COUNT] = [match crate::TOOL_STARTUP
{
    Some(initializer) => initializer,
    None => empty_startup_entry,
}; STARTUP_COUNT];

#[cfg(not(any(miri, target_os = "wasi")))]
extern "C" fn empty_startup_entry() {}

// glibc flushes stdout at exit after every exit handler and every
// `.fini_array` entry. The compiler crate's flush writes the Rust-owned
// stdout bytes still pending at that point, after the C library's own
// streams, which keeps that order.
#[used]
// SAFETY: .fini_array holds pointers to functions the C runtime calls once
// during exit, after the atexit handlers; the entry is a C-ABI function that
// takes no arguments, never unwinds, and uses only thread-local Cells, the C
// library and write(2).
#[cfg(not(target_os = "wasi"))]
#[cfg(not(target_os = "macos"))]
#[unsafe(link_section = ".fini_array")]
static STANDARD_OUTPUT_EXIT_FLUSH: extern "C" fn() =
    urc_driver::compat::standard_streams::flush_standard_output_at_exit;

// SAFETY: this binary defines exactly one C entry symbol with the host ABI.
#[cfg_attr(not(target_os = "wasi"), unsafe(no_mangle))]
#[cfg_attr(target_os = "wasi", unsafe(export_name = "__main_argc_argv"))]
/// # Safety
/// Invoked by libc with initialized standard FILEs and nonnegative argc;
/// argv's argc+1 pointer slots (last null) and terminated strings stay immutable and live in main.
pub unsafe extern "C" fn main(argc: c_int, argv: *const *const c_char) -> c_int {
    // SAFETY: this is the process's C entry, called once by libc with its
    // argc, argv and initialized standard FILEs, which nothing replaces.
    let entry = unsafe { urc_host::process_abi::ProcessEntry::borrow(argc, argv) };
    #[cfg(target_os = "wasi")]
    if let Some(startup) = crate::TOOL_STARTUP {
        startup();
    }
    let status =
        urc_driver::compat::process::run_tool(entry, |args, cin, cout, cerr, clog_state| {
            urc_driver::test_runner::main(args, cin, cout, cerr, clog_state, crate::tool_main)
        });
    #[cfg(any(target_os = "wasi", target_os = "macos"))]
    urc_driver::compat::standard_streams::flush_standard_output_at_exit();
    status
}
