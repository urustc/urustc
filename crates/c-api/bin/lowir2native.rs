// Use the host C entry, preserving argv and inherited signal dispositions.
#![cfg_attr(not(test), no_main)]

#[cfg(not(test))]
mod tool_entry;

#[cfg(not(any(test, miri)))]
const TOOL_STARTUP: Option<extern "C" fn()> = None;

#[cfg(not(test))]
use urc_driver::lowir2native_cpp::main as tool_main;
