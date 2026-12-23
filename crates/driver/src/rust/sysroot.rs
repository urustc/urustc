//! The sysroot: `lib/rustlib` beside the `bin` folder of the running
//! compiler, or `--sysroot`'s.

use std::path::{Path, PathBuf};

use super::libraries::Set;
use super::options::TARGET;

pub struct Sysroot(PathBuf);

impl Sysroot {
    /// `given`, or the sysroot the compiler's executable is in.
    pub fn find(given: Option<&Path>) -> Result<Sysroot, String> {
        if let Some(given) = given {
            return Ok(Sysroot(given.to_owned()));
        }
        let executable = std::env::current_exe()
            .map_err(|error| format!("cannot find the compiler's sysroot: {error}"))?;
        (executable.parent().and_then(Path::parent))
            .map(|root| Sysroot(root.to_owned()))
            .ok_or_else(|| String::from("the compiler's executable is in no sysroot"))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// The compiled libraries' folder.
    pub fn libraries(&self) -> PathBuf {
        self.0.join("lib/rustlib").join(TARGET).join("lib")
    }

    /// The compiled libraries of programs that unwind, or that abort.
    pub fn set(&self, unwind: bool) -> Set {
        let mut set = Set {
            folder: self.libraries(),
            unwind,
        };
        set.folder.push(set.name());
        set
    }

    /// The Rust sources, where rustup's `rust-src` component has them.
    pub fn sources(&self) -> PathBuf {
        self.0.join("lib/rustlib/src/rust")
    }
}
