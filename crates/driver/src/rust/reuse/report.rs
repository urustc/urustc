//! `URUSTC_REUSE_REPORT`: a file that gets a line of JSON for each unit, what
//! was done with it and why it could not be reused.

use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

use super::super::options::CrateType;
use super::super::render::quote;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Reused,
    Compiled,
    /// It would have been reused, and a compilation gave the same.
    Checked,
    Differs,
}

pub struct Report {
    path: Option<PathBuf>,
    pub name: String,
    /// Cargo's name of its package: every build script is one crate by name.
    package: String,
    types: String,
    /// Whether `--test` is given.
    test: bool,
    /// Whether it is linked, which is done each time.
    links: bool,
    /// Why the newest state does not fit.
    pub reason: String,
}

impl Report {
    pub fn new(name: &str, types: &[CrateType], (test, links): (bool, bool)) -> Report {
        let types: Vec<&str> = types.iter().map(|kind| kind.name()).collect();
        Report {
            path: std::env::var_os("URUSTC_REUSE_REPORT").map(PathBuf::from),
            name: name.to_owned(),
            package: std::env::var("CARGO_PKG_NAME").unwrap_or_default(),
            types: types.join(","),
            test,
            links,
            reason: String::new(),
        }
    }

    pub fn write(&self, action: Action, reason: &str, took: Duration) {
        let Some(path) = &self.path else {
            return;
        };
        let action = match action {
            Action::Reused => "reused",
            Action::Compiled => "compiled",
            Action::Checked => "checked",
            Action::Differs => "differs",
        };
        let mut line = String::from("{");
        for (name, value) in [
            ("crate", self.name.as_str()),
            ("package", self.package.as_str()),
            ("types", self.types.as_str()),
            ("action", action),
            ("reason", reason),
        ] {
            quote(&mut line, name);
            line.push(':');
            quote(&mut line, value);
            line.push(',');
        }
        let (test, links, took) = (self.test, self.links, took.as_micros());
        line.push_str(&format!(
            "\"test\":{test},\"linked\":{links},\"microseconds\":{took}}}\n"
        ));
        // One write of a whole line, for the units of a build end at once. A
        // report that cannot be written changes no result.
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path);
        let _ = file.and_then(|mut file| file.write_all(line.as_bytes()));
    }
}
