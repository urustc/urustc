//! One unit in, its checked outputs out: the seam between rustc's
//! command line and the frontend.
//!
//! A unit's crate is compiled alone, against the metadata of the
//! sysroot's compiled libraries and of the crates it names
//! ([`super::libraries`]): it reads their declarations and generic
//! bodies when it asks for them, makes its own instances and calls their
//! compiled functions.

use std::path::PathBuf;
use std::rc::Rc;

use urc_codegen_native::native_program::Placement;
use urc_frontend_rust::compile::{self, Products, Request, Source, Stopped, Until, View};
use urc_frontend_rust::configuration::{CfgOption, Platform};
use urc_frontend_rust::diagnostics;
use urc_frontend_rust::edition::Edition;
use urc_frontend_rust::expand::procedural::interface::library_identity;
use urc_frontend_rust::expand::reads::Reads;
use urc_frontend_rust::lints::commandline::CommandLine;
use urc_frontend_rust::metadata::asked::Asked;
use urc_frontend_rust::metadata::link::Link;
use urc_frontend_rust::metadata::profiles::SourceRole;
use urc_frontend_rust::metadata::{Graph, host};
use urc_frontend_rust::names::RootSource;
use urc_frontend_rust::session::{Entrance, Session};
use urc_frontend_rust::source::{self, Input};

use super::files::{Files, Root, Sources, Trace};
use super::libraries::{self, Linked, Set};
use super::object::{self, Code};
use super::options::{Emit, Extern, NativeLibrary};
use super::reuse::record::Used;
use super::{inspect, outputs, report};

/// What a unit's outputs need.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wants {
    /// Its native code, for a link or an archive.
    pub object: bool,
    /// Where that may be linked.
    pub placement: Placement,
    /// Its lowered program's text.
    pub text: bool,
    /// Its checked metadata: it is a library.
    pub library: bool,
    /// Whether its object is linked, not only kept in an archive.
    pub links: bool,
    /// What it reads and asks, to use it again.
    pub trace: bool,
}

/// One crate to compile, its command line already read.
pub struct Unit {
    pub root: Root,
    pub name: String,
    pub edition: Edition,
    /// Its configuration beyond the target's: `--cfg`,
    /// `debug_assertions`, `test`.
    pub cfg: Vec<CfgOption>,
    /// Whether it has an entry, and which.
    pub program: bool,
    pub entrance: Entrance,
    /// Whether the crate is refused already, and only its reads matter.
    pub names_only: bool,
    pub platform: Platform,
    pub unwind: bool,
    pub overflow_checks: bool,
    pub opt_level: u32,
    pub lints: CommandLine,
    /// `--extern`, and the folders `-L` adds to find crates in.
    pub externs: Vec<Extern>,
    pub search: Vec<PathBuf>,
    /// `-l`'s libraries.
    pub native: Vec<NativeLibrary>,
    /// `-C metadata`'s words, which tell it from another crate of its
    /// name.
    pub words: Vec<String>,
    pub wants: Wants,
    /// Where its metadata goes, when it is asked for.
    pub metadata: Option<PathBuf>,
}

/// What compiling a unit left.
#[derive(Default)]
pub struct Outcome {
    /// Whether the crate has no error; the others are reported.
    pub checked: bool,
    /// Whether its names resolved, after which dep-info is written.
    pub resolved: bool,
    pub reads: Reads,
    pub code: Vec<u8>,
    pub text: Vec<u8>,
    pub metadata: Vec<u8>,
    /// What a link with its object needs.
    pub link: Link,
    /// The crates it was compiled against, dependents first.
    pub crates: Vec<Linked>,
    /// What it read, the crates of its graph and what it asked of them, when
    /// they are traced.
    pub trace: Option<Trace>,
    pub used: Vec<Used>,
    pub asked: Asked,
    /// Whether what a linker writes for it is in place already.
    pub linked: bool,
    /// Total number of crates in the admitted metadata graph (matches `section::DEPS`).
    pub graph_len: usize,
}

/// The crate's disambiguator: a hash of what tells it from the others of
/// its name.
fn disambiguator(unit: &Unit) -> String {
    let words = unit.words.iter().map(String::as_str);
    let kind = [match unit.entrance {
        Entrance::Macros => "proc-macro",
        _ if unit.wants.library => "lib",
        _ => "bin",
    }];
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in words.chain(kind).flat_map(|word| word.bytes().chain([0])) {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Compiles `unit` against `set`'s libraries. Errors are reported.
pub fn compile(unit: &Unit, set: &Set) -> Outcome {
    let hosts = unit.entrance == Entrance::Macros;
    let resolved = match libraries::graph(set, &unit.externs, &unit.search, hosts) {
        Ok(resolved) => resolved,
        Err(message) => {
            diagnostics::error(message);
            return Outcome::default();
        }
    };
    if let Err(message) = inspect::verify(&resolved.graph) {
        diagnostics::error(message);
        return Outcome::default();
    }
    if unit.wants.links
        && let Err(message) = resolved.graph.stale()
    {
        diagnostics::error(message);
        return Outcome::default();
    }
    let crates = libraries::linked(&resolved);
    let used = match unit.wants.trace {
        true => super::reuse::used(&resolved.graph),
        false => Vec::new(),
    };
    let graph = resolved.graph;
    let graph_len = graph.crates.len();
    let core = graph.crates.iter().find(|krate| krate.name == "core");
    let core = core.map_or(String::new(), |core| core.disambiguator.clone());
    let disambiguator = disambiguator(unit);
    let session = Session {
        lints: unit.lints.clone(),
        entrance: unit.entrance,
        identity: library_identity(&unit.name, &disambiguator),
        program: unit.program,
        libraries: unit.native.clone(),
        ..Session::default()
    };
    let library = unit.wants.library;
    let request = Request {
        view: View::LowIr,
        platform: unit.platform,
        cfg: unit.cfg.clone(),
        edition: unit.edition,
        crate_name: Some(unit.name.clone()),
        library: library.then(|| disambiguator.clone()),
        object: None,
        source: SourceRole::Client {
            name: "core".to_owned(),
            disambiguator: core,
            library,
        },
        guests: Vec::new(),
        procedural: Default::default(),
        cap_lints: false,
        unwind: unit.unwind,
        wrapping: !unit.overflow_checks,
        level: unit.opt_level,
        until: match unit.wants {
            _ if unit.names_only => Until::Names,
            Wants {
                object: false,
                text: false,
                library: false,
                ..
            } => Until::Checked,
            _ => Until::Lowered,
        },
        wants: compile::Wants {
            text: unit.wants.text,
            program: unit.wants.object,
            metadata: library,
            symbols: inspect::symbol_map().is_some(),
            asked: unit.wants.trace,
            ..compile::Wants::default()
        },
        session: Some(Rc::new(session)),
    };
    let sources = match unit.wants.trace {
        true => Sources::traced(unit.root.clone()),
        false => Sources::new(unit.root.clone()),
    };
    report::compile(&sources);
    let publish = |metadata: &[u8]| match &unit.metadata {
        Some(path) => outputs::write(path, metadata, Emit::Metadata),
        None => Ok(()),
    };
    let mut files = Files::unit(sources.clone(), Box::new(publish));
    let mut text = Vec::new();
    let code = Code {
        level: unit.opt_level,
        sections: true,
        placement: unit.wants.placement,
        threads: super::inspect::threads(),
    };
    let compiled = build(
        (&request, graph),
        &sources,
        &mut files,
        (code, &mut text),
        None,
    );
    let mut outcome = Outcome {
        checked: compiled.is_some(),
        resolved: files.resolved,
        reads: sources.reads(),
        trace: sources.trace(),
        used,
        text,
        metadata: files.metadata.unwrap_or_default(),
        crates,
        graph_len,
        ..Outcome::default()
    };
    if let Some((products, code)) = compiled {
        if hosts {
            let identity = (unit.name.as_str(), disambiguator.as_str());
            outcome.metadata =
                host::interface(unit.platform, identity, unit.edition, &products.entries);
        }
        if let (Some(path), Some(symbols)) = (inspect::symbol_map(), products.symbols) {
            // A map that cannot be written is not the compilation's failure.
            let _ = std::fs::write(path, symbols);
        }
        outcome.link = products.link;
        outcome.asked = products.asked;
        outcome.code = code;
    }
    outcome
}

/// Compiles the crate at `sources`' root as `request` says, its text to
/// `text` and its program to an object. `None` after reporting an error.
pub fn build(
    (request, graph): (&Request, Graph),
    sources: &Rc<Sources>,
    files: &mut Files<'_>,
    (code, text): (Code, &mut Vec<u8>),
    members: Option<&mut Vec<Vec<u8>>>,
) -> Option<(Products, Vec<u8>)> {
    let path = &sources.root.path;
    let read = source::text(&Input::File(path.clone()), sources.read_root());
    let source = Source {
        root: RootSource {
            text: read.map_err(diagnostics::error).ok()?,
            path: path.clone(),
            identity: std::fs::canonicalize(path).ok(),
        },
        file_name: super::emit::shown_name(path),
        graph,
    };
    let mut products = match compile::compile(source, request, files, text) {
        Ok(products) => products,
        Err(Stopped::Error | Stopped::Unimplemented) => return None,
        Err(Stopped::Write(error)) => {
            diagnostics::error(error);
            return None;
        }
    };
    let Some(program) = products.program.take() else {
        return Some((products, Vec::new()));
    };
    let mut object = object::compile_members(program, code, members)
        .map_err(diagnostics::error)
        .ok()?;
    inspect::write_object(&object)
        .map_err(diagnostics::error)
        .ok()?;
    object::bind_personality(&mut object);
    Some((products, object))
}
