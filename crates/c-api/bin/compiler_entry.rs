// All compiler names use the same C process entry and preserve argv[0].
mod tool_entry;

#[cfg(not(miri))]
const TOOL_STARTUP: Option<extern "C" fn()> = None;

use urc_driver::cppgm_cpp::main as tool_main;
