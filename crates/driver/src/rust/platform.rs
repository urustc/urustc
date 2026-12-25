//! What a host may lack of the services the driver uses: a WASI command
//! cannot start other programs, and is not told where its own file is.

use std::path::{Path, PathBuf};

/// Whether the driver can start other programs: a linker, a macro crate's
/// host, itself.
pub const STARTS_PROGRAMS: bool = cfg!(unix);

#[cfg(unix)]
pub use super::macrohost::{Reads, start as start_macro_host};
#[cfg(not(unix))]
pub use refused::{Reads, start_macro_host};

#[cfg(not(unix))]
mod refused {
    use std::path::Path;
    use std::time::Duration;

    use urc_frontend_rust::expand::procedural::host::{Failure, MacroHost};
    use urc_frontend_rust::expand::procedural::wire::Access;

    pub type Reads = Box<dyn FnMut(Access, String)>;

    /// In place of the start of a macro crate's host.
    pub fn start_macro_host(
        _: &Path,
        _: &str,
        _: Duration,
        _: Option<Reads>,
    ) -> Result<Box<dyn MacroHost>, Failure> {
        Err(Failure::Start(
            "a WASI command cannot start programs".into(),
        ))
    }
}

/// The folder that has the compiler's `bin` folder. Where the compiler is not
/// told its place, that is the working folder.
pub fn installation() -> Result<PathBuf, String> {
    if cfg!(target_os = "wasi") {
        return Ok(PathBuf::from("."));
    }
    let executable = std::env::current_exe()
        .map_err(|error| format!("cannot find the compiler's sysroot: {error}"))?;
    (executable.parent().and_then(Path::parent))
        .map(Path::to_owned)
        .ok_or_else(|| String::from("the compiler's executable is in no sysroot"))
}
