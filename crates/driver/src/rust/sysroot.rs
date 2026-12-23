//! The sysroot (PA46): `lib/rustlib` beside the `bin` folder of the
//! running compiler, or `--sysroot`'s.

use std::path::{Path, PathBuf};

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

    /// The recorded configuration `name` of the hosted libraries: one
    /// option of the checker per line.
    pub fn configuration(&self, name: &str) -> Result<Vec<String>, String> {
        let path = (self.0.join("lib/rustlib/urustc")).join(format!("{name}.args"));
        let text = std::fs::read_to_string(&path).map_err(|error| {
            format!(
                "the sysroot `{}` is incomplete: cannot read {}: {error}",
                self.0.display(),
                path.display()
            )
        })?;
        Ok(text.lines().map(str::to_owned).collect())
    }
}
