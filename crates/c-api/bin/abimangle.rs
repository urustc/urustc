// Use the host C entry, preserving argv and inherited signal dispositions.
#![cfg_attr(not(test), no_main)]

#[cfg(not(test))]
mod tool_entry;

#[cfg(not(test))]
use self::abimangle_real_main as tool_main;

// abi_fact_reader.cpp's vocabulary is constructed before main in exactly
// this tool: no other pinned executable links that translation unit.
#[cfg(not(any(test, miri)))]
const TOOL_STARTUP: Option<extern "C" fn()> =
    Some(urc_driver::abi_fact_reader_cpp::initialize_fact_vocabulary);

// Rust supplies the source's renamed main as a callback; this tool does not
// demand cin, but it shares the same persistent process stream owners.
#[cfg(not(test))]
fn abimangle_real_main(
    args: &urc_driver::compat::tool_boundary::Arguments<'_>,
    _: &mut urc_driver::compat::standard_streams::StandardInput,
    cout: &mut dyn urc_driver::compat::output_stream::OutputStream,
    cerr: &mut urc_driver::compat::standard_streams::StandardError<'_>,
) -> i32 {
    urc_driver::abimangle_cpp::main(args, cout, cerr)
}
