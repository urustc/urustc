//! Development aids that a variable of the environment asks for. No output
//! of the compiler depends on them.

use std::path::PathBuf;

use urc_common::compat::byte_string::ByteString;
use urc_common::compat::threads::Threads;
use urc_frontend_rust::metadata::Graph;
use urc_lowir::lowir_program_h::Program;
use urc_lowir::lowir_text_writer_h::write_program_file;

/// With `URUSTC_VERIFY_METADATA`, checks every record of the crates a unit
/// is compiled against, which it otherwise reads as it needs them.
pub fn verify(graph: &Graph) -> Result<(), String> {
    match std::env::var_os("URUSTC_VERIFY_METADATA") {
        Some(_) => graph.verify(),
        None => Ok(()),
    }
}

/// Where `URUSTC_SYMBOL_MAP` asks for the source function of each symbol,
/// to read a profile of generated code with.
pub fn symbol_map() -> Option<PathBuf> {
    std::env::var_os("URUSTC_SYMBOL_MAP").map(PathBuf::from)
}

/// The threads that may work on a program: as many as `URUSTC_THREADS` says,
/// to compare runs that differ in nothing else, or what the build can spare.
pub fn threads() -> Threads {
    let asked = std::env::var("URUSTC_THREADS").ok();
    asked
        .and_then(|count| count.parse().ok())
        .map_or_else(Threads::spare, Threads::exactly)
}

/// Observe an installed unit before personality binding and packaging.
pub fn write_object(object: &[u8]) -> Result<(), String> {
    let Some(path) = std::env::var_os("URUSTC_LOWIR_OBJECT") else {
        return Ok(());
    };
    let path = PathBuf::from(path);
    std::fs::write(&path, object)
        .map_err(|error| format!("cannot write object to {}: {error}", path.display()))
}

/// With `URUSTC_LOWIR_PROGRAM`, writes there the program handed to the code
/// generator, before any optimization. `urc -c` makes the same object of it.
pub fn write_program(program: &Program) -> Result<(), String> {
    let Some(path) = std::env::var_os("URUSTC_LOWIR_PROGRAM") else {
        return Ok(());
    };
    let shown = PathBuf::from(path);
    let failed = || format!("cannot write the program's LowIR to {}", shown.display());
    let path =
        ByteString::from_bytes(shown.as_os_str().as_encoded_bytes()).map_err(|_| failed())?;
    match write_program_file(program, &path) {
        Ok(true) => Ok(()),
        _ => Err(failed()),
    }
}
