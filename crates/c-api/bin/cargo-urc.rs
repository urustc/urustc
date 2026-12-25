//! `cargo urc`: Cargo with urustc.

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    urc_driver::rust::cargo::main(&args)
}
