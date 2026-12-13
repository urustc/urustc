//! Install public or private headers for a frozen target runtime package.
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::Path;
use std::process::ExitCode;
use urc_runtime::{AARCH64, WASI_C23, WASI_C23_MATH, WASI_C23_STDIO, WASM_FREESTANDING};

fn main() -> io::Result<ExitCode> {
    let mut args = std::env::args_os().skip(1);
    let package = match args.next().as_deref() {
        Some(name) if name == OsStr::new("aarch64") => Some(("include", AARCH64)),
        Some(name) if name == OsStr::new("wasm-freestanding") => {
            Some(("include", WASM_FREESTANDING))
        }
        Some(name) if name == OsStr::new("wasi-c23") => Some(("include", WASI_C23)),
        Some(name) if name == OsStr::new("wasi-c23-stdio") => Some(("stdio", WASI_C23_STDIO)),
        Some(name) if name == OsStr::new("wasi-c23-math") => Some(("", WASI_C23_MATH)),
        _ => None,
    };
    let (Some((subdirectory, headers)), Some(destination), None) =
        (package, args.next(), args.next())
    else {
        eprintln!(
            "usage: install-wasm-headers <aarch64|wasm-freestanding|wasi-c23|wasi-c23-stdio|wasi-c23-math> <build-directory>"
        );
        return Ok(ExitCode::from(2));
    };

    let directory = Path::new(&destination).join(subdirectory);
    fs::create_dir_all(&directory)?;
    for &(name, contents) in headers {
        fs::write(directory.join(name), contents)?;
    }
    Ok(ExitCode::SUCCESS)
}
