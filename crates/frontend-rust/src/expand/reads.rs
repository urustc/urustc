//! What a crate read while it was expanded, as its dep-info lists it
//! (PA46): Cargo builds the crate again when any of it changes.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::{Path, PathBuf};

use crate::names::FxSet;

/// The files a crate read, in order, and the variables `env!` and
/// `option_env!` asked for, each once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reads {
    files: Vec<PathBuf>,
    listed: FxSet<PathBuf>,
    env: BTreeMap<String, Option<String>>,
}

impl Reads {
    pub fn file(&mut self, path: &Path) {
        if !self.listed.contains(path) {
            self.listed.insert(path.to_owned());
            self.files.push(path.to_owned());
        }
    }

    /// Variable `name`, `None` when it is absent.
    pub fn variable(&mut self, name: &str, value: Option<String>) {
        self.env.insert(name.to_owned(), value);
    }

    /// The path of the file read last.
    pub fn last(&self) -> Option<&Path> {
        self.files.last().map(PathBuf::as_path)
    }

    /// rustc's Makefile dep-info for `outputs`: a rule for each of them,
    /// one for each file read, and a comment for each variable.
    pub fn rules(&self, outputs: impl IntoIterator<Item = PathBuf>) -> String {
        let name = |path: &PathBuf| path.display().to_string().replace(' ', "\\ ");
        let files: Vec<String> = self.files.iter().map(name).collect();
        let mut out = String::new();
        for path in outputs {
            let _ = writeln!(out, "{}: {}\n", path.display(), files.join(" "));
        }
        for file in &files {
            let _ = writeln!(out, "{file}:");
        }
        if !self.env.is_empty() {
            out.push('\n');
        }
        let escaped = |text: &str| {
            (text.replace('\\', "\\\\"))
                .replace('\n', "\\n")
                .replace('\r', "\\r")
        };
        for (name, value) in &self.env {
            let _ = match value {
                Some(value) => {
                    writeln!(out, "# env-dep:{}={}", escaped(name), escaped(value))
                }
                None => writeln!(out, "# env-dep:{}", escaped(name)),
            };
        }
        out
    }
}
