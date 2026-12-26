//! The sysroot: `lib/rustlib` beside the `bin` folder of the running
//! compiler, or `--sysroot`'s.

use std::path::{Path, PathBuf};

use super::libraries::Set;
use super::platform;
use urc_frontend_rust::configuration::Platform;

pub struct Sysroot(PathBuf);

impl Sysroot {
    /// `given`, or the sysroot the compiler's executable is in.
    pub fn find(given: Option<&Path>) -> Result<Sysroot, String> {
        match given {
            Some(given) => Ok(Sysroot(given.to_owned())),
            None => platform::installation().map(Sysroot),
        }
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// The compiled libraries' folder.
    pub fn libraries(&self, platform: Platform) -> PathBuf {
        self.0.join("lib/rustlib").join(platform.name()).join("lib")
    }

    /// The compiled libraries of programs that unwind, or that abort.
    pub fn set(&self, platform: Platform, unwind: bool) -> Set {
        let mut set = Set {
            folder: self.libraries(platform),
            platform,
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
