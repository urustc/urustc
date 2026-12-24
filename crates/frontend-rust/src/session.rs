//! What a rustc command line asks of the checker for the unit it compiles,
//! beyond the crate's configuration.

use crate::lints::commandline::CommandLine;
use crate::metadata::link::NativeLibrary;

/// What a program starts in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Entrance {
    /// Its `main`.
    #[default]
    Main,
    /// `--test`: the harness of its tests.
    Tests,
    /// The host of a macro crate's procedural macros, which its
    /// dependents start.
    Macros,
}

#[derive(Debug, Default)]
pub struct Session {
    /// The unit's crate in the checker's graph
    /// ([`crate::names::Crate::crate_of_file`]). The command line's lints
    /// and its test harness are that crate's alone.
    pub krate: u32,
    pub lints: CommandLine,
    pub entrance: Entrance,
    /// What a host greets its dependents by: a macro crate's identity.
    pub identity: String,
    /// Whether the crate has an entry.
    pub program: bool,
    /// `-l`'s libraries, which the crate's metadata states with its own.
    pub libraries: Vec<NativeLibrary>,
    /// Whether the crate is one of the installed libraries, which are
    /// compiled once, for clients of every optimization level.
    pub installed: bool,
}

impl Session {
    /// The function the program starts in.
    pub fn entry(&self) -> &'static str {
        match self.entrance {
            Entrance::Main => "main",
            Entrance::Tests | Entrance::Macros => crate::expand::harness::ENTRY,
        }
    }
}
