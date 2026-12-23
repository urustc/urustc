//! Development aids that a variable of the environment asks for. No output
//! of the compiler depends on them.

use std::path::PathBuf;

use urc_frontend_rust::metadata::Graph;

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
