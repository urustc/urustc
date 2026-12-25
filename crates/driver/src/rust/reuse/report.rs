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
    /// Whether a linker ran for it.
    linked: bool,
    /// Why the newest state does not fit.
    pub reason: String,
    done: Option<(Action, String, Duration)>,
}

impl Report {
    pub fn new(name: &str, types: &[CrateType], test: bool) -> Report {
        let types: Vec<&str> = types.iter().map(|kind| kind.name()).collect();
        Report {
            path: std::env::var_os("URUSTC_REUSE_REPORT").map(PathBuf::from),
            name: name.to_owned(),
            package: std::env::var("CARGO_PKG_NAME").unwrap_or_default(),
            types: types.join(","),
            test,
            linked: false,
            reason: String::new(),
            done: None,
        }
    }

    /// What was done with the unit, before it is linked.
    pub fn done(&mut self, action: Action, reason: &str, took: Duration) {
        self.done = Some((action, reason.to_owned(), took));
    }

    /// A linker runs, and `why`. A unit that is compiled has a reason already.
    pub fn links(&mut self, why: String) {
        self.linked = true;
        if let Some((Action::Reused, reason, _)) = &mut self.done {
            *reason = why;
        }
    }

    /// Writes the unit's line, unless it has an error.
    pub fn write(&self) {
        let (Some(path), Some((action, reason, took))) = (&self.path, &self.done) else {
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
            ("reason", reason.as_str()),
        ] {
            quote(&mut line, name);
            line.push(':');
            quote(&mut line, value);
            line.push(',');
        }
        let (test, links, took) = (self.test, self.linked, took.as_micros());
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
