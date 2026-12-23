//! Procedural macros: host executables that run a macro crate's
//! entries, and the expansion of a target crate's invocations of them.
//!
//! urustc cannot load a macro crate into itself, so a macro crate becomes a
//! host: the original `proc_macro` library, the macro crate, the compiler's
//! bridge server and a generated harness, compiled in one whole-graph
//! session. An interface session first expands the macro crate and writes
//! its entries ([`interface`]) and the harness that registers them in
//! source order, as rustc's proc-macro harness does.
//!
//! A target compilation names each macro crate's interface and host
//! (`--proc-macro-extern`, `--proc-macro-host`; a whole graph's library its
//! own, by the `--source-guest-` forms). An invocation of an entry
//! starts the crate's host once per compilation, sends the input as typed
//! trees over a Unix socket ([`wire`]) and answers the host's callbacks
//! from the compilation's span table, lexer and printer ([`server`]). The
//! returned trees are spelled into the invocation's unit and parsed by the
//! ordinary expansion pipeline.

mod apply;
pub(in crate::expand) mod fragments;
pub mod host;
pub mod interface;
pub mod print;
pub mod root;
pub mod server;
pub mod tokens;
pub mod wire;
#[cfg(test)]
mod wire_tests;

use std::path::PathBuf;

/// The source of [`wire`], which the bridge's server has as its module.
pub const WIRE: &str = include_str!("wire.rs");

/// The procedural-macro options of one compilation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// `--proc-macro-crate NAME`: the session's macro crate (a guest).
    pub crate_name: Option<String>,
    /// `--proc-macro-identity KEY`: the host's identity, recorded in the
    /// interface and the harness.
    pub identity: Option<String>,
    /// `--proc-macro-interface-output PATH`.
    pub interface_output: Option<PathBuf>,
    /// `--proc-macro-harness-output PATH`.
    pub harness_output: Option<PathBuf>,
    /// `--proc-macro-extern NAME=PATH`: a macro crate's interface, or its
    /// compiled library, which is its host as well.
    pub externs: Vec<(Selected, PathBuf)>,
    /// `--proc-macro-host NAME=PATH`: a macro crate's host executable.
    pub hosts: Vec<(Selected, PathBuf)>,
    /// `--proc-macro-timeout SECONDS`: one expansion's limit.
    pub timeout: Option<u32>,
}

/// A macro crate as an option selects it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selected {
    /// The whole graph's crate whose extern crate it is, or that of every
    /// crate of the session.
    pub guest: Option<String>,
    pub name: String,
}

impl std::fmt::Display for Selected {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.guest {
            Some(guest) => write!(f, "{guest}={}", self.name),
            None => f.write_str(&self.name),
        }
    }
}

/// The default limit of one expansion, in seconds.
pub const DEFAULT_TIMEOUT: u32 = 60;

impl Options {
    /// Whether this is an interface session.
    pub fn writes_interface(&self) -> bool {
        self.interface_output.is_some()
    }
}

/// The files of the session's macro crate: its interface and its harness,
/// each with where it goes.
pub fn interface_files(
    expanded: &super::Expanded,
    options: &Options,
) -> Result<[(PathBuf, String); 2], super::ExpandError> {
    let error = |message: String| super::ExpandError {
        file: 0,
        offset: 0,
        message: message.into(),
        notes: Vec::new(),
    };
    let (Some(name), Some(identity), Some(path), Some(harness)) = (
        options.crate_name.as_deref(),
        options.identity.as_deref(),
        options.interface_output.as_deref(),
        options.harness_output.as_deref(),
    ) else {
        return Err(error("an interface session lacks an option".to_owned()));
    };
    if identity.contains(['\t', '\n']) {
        return Err(error("a host identity is one line without tabs".to_owned()));
    }
    let k = &expanded.krate;
    let edition =
        (k.guests.iter().find(|g| k.name(g.key) == name)).map_or(k.edition, |g| g.edition);
    let interface = interface::Interface {
        crate_name: name.to_owned(),
        edition,
        identity: identity.to_owned(),
        entries: interface::collect(expanded, name)?,
    };
    Ok([
        (path.to_owned(), interface.text()),
        (harness.to_owned(), interface.harness()),
    ])
}
