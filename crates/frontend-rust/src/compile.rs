//! One crate through the frontend.
//!
//! [`compile`] expands and resolves the crate a [`Request`] names, then
//! writes the view it asks for or states the lowered program for a code
//! generator. Everything the crate needs of the outside goes through its
//! [`Host`]. Errors are reported through [`crate::diagnostics`] as they are met.

mod checking;
mod expansion;
mod lowering;
mod report;
#[cfg(test)]
mod tests;
mod typed;
mod view;
mod views;

pub use view::View;

use crate::configuration::{CfgOption, Platform};
use crate::edition::Edition;
use crate::expand::{ExpandProvider, Guest, procedural};
use crate::metadata::Graph;
use crate::metadata::link::Link;
use crate::metadata::profiles::SourceRole;
use crate::names::RootSource;
use crate::session::Session;
use std::io::{self, Write};
use std::path::Path;
use std::rc::Rc;

/// The process a compilation runs in: its sources, its environment and the
/// files and processes the compilation asks for before it is done.
pub trait Host: ExpandProvider {
    /// Writes a file the request names. `Err` says why it cannot.
    fn write(&mut self, path: &Path, bytes: &[u8]) -> Result<(), String>;
    /// Takes the crate's metadata as soon as it is known: other units may
    /// read it before this one's program is compiled.
    fn publish(&mut self, metadata: Vec<u8>) -> Result<(), String>;
    /// The crate's names are resolved: what it reads is known.
    fn resolved(&mut self) {}
}

/// The sources of a crate and the crates it is compiled against.
pub struct Source {
    pub root: RootSource,
    /// The root's name as `file!` reports it.
    pub file_name: String,
    pub graph: Graph,
}

/// What to compile a crate as, and what for.
pub struct Request {
    pub view: View,
    pub platform: Platform,
    /// The options beyond the target's.
    pub cfg: Vec<CfgOption>,
    pub edition: Edition,
    pub crate_name: Option<String>,
    /// A library's disambiguator.
    pub library: Option<String>,
    /// A named object unit: a program whose internal symbols carry its
    /// crate's identity.
    pub object: Option<(String, String)>,
    /// The crate's role in the selected source sysroot.
    pub source: SourceRole,
    /// The other crates of a whole-graph build.
    pub guests: Vec<Guest>,
    pub procedural: procedural::Options,
    /// Every lint is allowed.
    pub cap_lints: bool,
    /// The unwinding panic strategy.
    pub unwind: bool,
    /// Integer `+ - *`, negation and shift amounts wrap.
    pub wrapping: bool,
    /// The level the program is lowered for: an optimized one has copies
    /// of the small functions its libraries provide.
    pub level: u32,
    pub until: Until,
    pub wants: Wants,
    /// The unit a rustc command line compiles.
    pub session: Option<Rc<Session>>,
}

impl Request {
    /// A library's name and disambiguator.
    pub fn library(&self) -> Option<(&str, &str)> {
        self.crate_name.as_deref().zip(self.library.as_deref())
    }
}

/// How far a typed view's crate is compiled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Until {
    /// Its names: it is refused already, and only what it reads matters.
    Names,
    /// Its checks.
    Checked,
    #[default]
    Lowered,
}

/// What a request's caller takes of a compiled crate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wants {
    /// The view's records or the lowered program, as text.
    pub text: bool,
    /// The lowered program for a code generator.
    pub program: bool,
    /// The text has the bindings of the program's object.
    pub object_view: bool,
    /// The library's metadata.
    pub metadata: bool,
    /// The manifest of the native libraries the crate links.
    pub native_links: bool,
    /// The active x86 LLVM declarations of the graph, and nothing else.
    pub census: bool,
    /// Which source function each symbol of the program is.
    pub symbols: bool,
    /// What the crate asked by key of those it uses.
    pub asked: bool,
}

/// What a compiled crate left beside its text.
#[derive(Default)]
pub struct Products {
    pub program: Option<urc_lowir::lowir_program_h::Program>,
    pub native_links: Option<String>,
    pub census: Option<String>,
    pub symbols: Option<String>,
    /// What a link with its object needs.
    pub link: Link,
    pub asked: crate::metadata::asked::Asked,
    /// A macro crate's entries.
    pub entries: Vec<procedural::interface::Entry>,
}

/// Why a crate has no products.
#[derive(Debug)]
pub enum Stopped {
    /// It has an error, which is reported.
    Error,
    /// It uses what the compiler has yet to implement, which is reported.
    Unimplemented,
    /// Its text could not be written.
    Write(io::Error),
}

impl From<io::Error> for Stopped {
    fn from(error: io::Error) -> Stopped {
        Stopped::Write(error)
    }
}

type Compiled<T> = Result<T, Stopped>;

/// Compiles the crate of `source` as `request` says, writing the text it
/// wants to `out`.
pub fn compile(
    source: Source,
    request: &Request,
    host: &mut dyn Host,
    out: &mut dyn Write,
) -> Compiled<Products> {
    if request.view.is_typed() {
        return typed::compile(source, request, host, out);
    }
    match request.view {
        View::ExpandedCrate => views::expanded_crate(source, request, host, out)?,
        _ => views::source(source, request, host, out)?,
    }
    Ok(Products::default())
}

/// Reports why a file the request names was not written.
fn written(done: Result<(), String>) -> Compiled<()> {
    done.map_err(|error| {
        crate::diagnostics::error(error);
        Stopped::Error
    })
}
