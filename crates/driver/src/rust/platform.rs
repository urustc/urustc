//! What a host may lack of the services the driver uses: a WASI command
//! cannot start other programs, has no process number, and is not told
//! where its own file is.

use std::hash::{BuildHasher, RandomState};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use urc_frontend_rust::configuration::Platform;

/// What the compiler builds for unless told, and builds macro crates for.
/// Where it cannot compile for the system it runs on, that is Linux x86-64.
pub const HOST: Platform = match cfg!(all(target_os = "linux", target_arch = "aarch64")) {
    true => Platform::AArch64Linux,
    false => Platform::X86_64Linux,
};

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

/// A number that the names of this process's temporary files have, so that no
/// other running compiler writes to them.
pub fn process() -> u32 {
    if cfg!(unix) {
        return std::process::id();
    }
    // Without process numbers std's own function panics. The keys of a hash
    // are random.
    static NUMBER: OnceLock<u32> = OnceLock::new();
    *NUMBER.get_or_init(|| RandomState::new().hash_one(0) as u32)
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
