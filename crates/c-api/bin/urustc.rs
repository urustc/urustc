//! The Rust compiler.

use std::process::ExitCode;

/// The compiler recurses over types, expressions and bodies: its thread
/// has a stack for the nesting the language allows.
#[cfg(not(target_os = "wasi"))]
const STACK: usize = 256 << 20;

#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
#[global_allocator]
static ARENA: urc_host::thread_arena::Arena = urc_host::thread_arena::Arena;

/// A WASI command has no threads: its stack is the one that tools/wasm.sh
/// links it with.
#[cfg(target_os = "wasi")]
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    urc_driver::rust::main(&args)
}

#[cfg(not(target_os = "wasi"))]
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let compiler = std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(move || compile(&args));
    match compiler.map(std::thread::JoinHandle::join) {
        Ok(Ok(status)) => status,
        // A panic has said what happened.
        Ok(Err(_)) => ExitCode::from(101),
        Err(error) => {
            eprintln!("error: cannot start the compiler's thread: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
fn compile(args: &[std::ffi::OsString]) -> ExitCode {
    urc_host::thread_arena::on(|| urc_driver::rust::main(args))
}

#[cfg(not(any(
    target_os = "wasi",
    all(target_os = "linux", target_pointer_width = "64")
)))]
fn compile(args: &[std::ffi::OsString]) -> ExitCode {
    urc_driver::rust::main(args)
}
