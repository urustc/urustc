//! `urustc --emit-VIEW`: one stage of the compiler, shown.
//!
//! ```text
//! urustc --emit-tokens [--edition=YEAR] [-o OUTPUT] [SOURCE|-]
//! urustc --emit-names [--cfg OPTION]... [--edition=YEAR] [-o OUTPUT] [SOURCE|-]
//! urustc --emit-lowir [OPTION]... [-o OUTPUT] [SOURCE|-]
//! urustc --emit-object [--object-opt-level=N] [OPTION]... [-o OUTPUT] [SOURCE|-]
//! ```
//!
//! [`arguments`] has each view's options. These invocations report errors
//! as single lines, at offsets of their source units.

mod arguments;
mod guests;
mod procedural;

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use urc_codegen_native::native_program::Placement;
use urc_frontend_rust::compile::{self, Products, Source, Stopped, View};
use urc_frontend_rust::diagnostics;
use urc_frontend_rust::metadata::Graph;
use urc_frontend_rust::names::RootSource;
use urc_frontend_rust::source::{self, Input};

use super::files::{ANONYMOUS, Files};
use super::inspect;
use super::object::{self, Code};
use arguments::{Invocation, Rejection};

/// An invalid invocation's status.
const EXIT_USAGE: u8 = 2;

/// Whether `args` ask for a view.
pub fn is_view(args: &[OsString]) -> bool {
    args.iter()
        .any(|arg| OsStr::as_encoded_bytes(arg).starts_with(b"--emit-"))
}

/// Runs the view `args` ask for.
pub fn main(args: &[OsString]) -> ExitCode {
    let invocation = match arguments::parse(args) {
        Ok(invocation) => invocation,
        Err(Rejection::Usage(message)) => {
            eprintln!("USAGE: {message}");
            return ExitCode::from(EXIT_USAGE);
        }
        Err(Rejection::Unimplemented(what)) => {
            diagnostics::unimplemented(what);
            return ExitCode::from(diagnostics::EXIT_UNIMPLEMENTED);
        }
    };
    let output = Output::new(invocation.output.clone());
    match run(invocation, output) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Reported) => ExitCode::from(diagnostics::EXIT_ERROR),
        Err(Failure::Unimplemented) => ExitCode::from(diagnostics::EXIT_UNIMPLEMENTED),
        Err(Failure::Message(message)) => {
            diagnostics::error(message);
            ExitCode::from(diagnostics::EXIT_ERROR)
        }
    }
}

enum Failure {
    /// The frontend said why.
    Reported,
    Unimplemented,
    Message(String),
}

impl From<String> for Failure {
    fn from(message: String) -> Failure {
        Failure::Message(message)
    }
}

fn run(invocation: Invocation, mut output: Output) -> Result<(), Failure> {
    let request = &invocation.request;
    if request.view.is_typed() {
        output.open().map_err(|error| output.failure(error))?;
    }
    let graph = Graph::load(
        request.platform,
        &invocation.externs()?,
        &invocation.dependencies,
    )?;
    inspect::verify(&graph)?;
    let input = &invocation.input;
    let text = source::load(input).map_err(|error| error.to_string())?;
    let (path, identity, file_name) = match input {
        Input::File(path) => (
            path.clone(),
            std::fs::canonicalize(path).ok(),
            shown_name(path),
        ),
        Input::Stdin => (PathBuf::from("<stdin>"), None, ANONYMOUS.to_owned()),
    };
    let source = Source {
        root: RootSource {
            text,
            path,
            identity,
        },
        file_name,
        graph,
    };
    let records = request.guests.iter().any(|guest| guest.dep_info.is_some());
    let mut files = Files::graph(records);
    let products = match compile::compile(source, request, &mut files, &mut output) {
        Ok(products) => products,
        Err(Stopped::Error) => return Err(Failure::Reported),
        Err(Stopped::Unimplemented) => return Err(Failure::Unimplemented),
        Err(Stopped::Write(error)) => return Err(output.failure(error).into()),
    };
    let Products {
        program,
        native_links,
        census,
        symbols,
        ..
    } = products;
    if let Some(program) = program {
        let code = Code {
            level: request.level,
            sections: false,
            placement: Placement {
                movable: true,
                ..Placement::default()
            },
            threads: super::inspect::threads(),
        };
        let object = object::compile(program, code)?;
        let written = output.write_all(&object).and_then(|()| output.flush());
        written.map_err(|error| output.failure(error))?;
    }
    let reports = [
        (&invocation.metadata, files.metadata),
        (
            &invocation.native_links,
            native_links.map(String::into_bytes),
        ),
        (&invocation.census, census.map(String::into_bytes)),
    ];
    for (path, bytes) in reports {
        if let (Some(path), Some(bytes)) = (path, bytes) {
            std::fs::write(path, bytes)
                .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
        }
    }
    if let (Some(path), Some(symbols)) = (inspect::symbol_map(), symbols) {
        // A map that cannot be written is not the compilation's failure.
        let _ = std::fs::write(path, symbols);
    }
    // A census is a report of the graph, which leaves the crate unbuilt.
    match invocation.census {
        Some(_) => Err(Failure::Reported),
        None => Ok(()),
    }
}

/// The root's name as `file!` reports it: its path without its inner `.`
/// components.
pub fn shown_name(path: &Path) -> String {
    let text = path.to_string_lossy();
    let parts = text.split('/').enumerate();
    let parts = parts.filter(|&(at, part)| at == 0 || part != ".");
    parts.map(|(_, part)| part).collect::<Vec<_>>().join("/")
}

/// Where a view goes: standard output, or a file, opened when something is
/// first written to it.
struct Output {
    path: Option<PathBuf>,
    file: Option<File>,
}

impl Output {
    fn new(path: Option<PathBuf>) -> Output {
        Output { path, file: None }
    }

    /// Opens the file, if there is one.
    fn open(&mut self) -> io::Result<()> {
        if self.file.is_none()
            && let Some(path) = &self.path
        {
            self.file = Some(File::create(path)?);
        }
        Ok(())
    }

    fn failure(&self, error: io::Error) -> String {
        match &self.path {
            Some(path) => format!("cannot write {}: {error}", path.display()),
            None => format!("cannot write standard output: {error}"),
        }
    }

    fn writer(&mut self) -> io::Result<Box<dyn Write + '_>> {
        self.open()?;
        Ok(match &mut self.file {
            Some(file) => Box::new(file),
            None => Box::new(io::stdout().lock()),
        })
    }
}

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.writer()?.write(bytes)
    }

    fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.writer()?.write_all(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.writer()?.flush()
    }
}

/// The view named by option `--emit-NAME`, in the order the course teaches
/// them.
const VIEWS: &[(&str, View)] = &[
    ("--emit-tokens", View::Tokens),
    ("--emit-literals", View::Literals),
    ("--emit-token-trees", View::TokenTrees),
    ("--emit-ast", View::Ast),
    ("--emit-crate-ast", View::CrateAst),
    ("--emit-names", View::Names),
    ("--emit-expanded", View::Expanded),
    ("--emit-expanded-crate", View::ExpandedCrate),
    ("--emit-types", View::Types),
    ("--emit-body-ir", View::BodyIr),
    ("--emit-lowir", View::LowIr),
    ("--emit-layouts", View::Layouts),
    ("--emit-patterns", View::Patterns),
    ("--emit-ownership", View::Ownership),
    ("--emit-regions", View::Regions),
    ("--emit-loans", View::Loans),
    ("--emit-semantics", View::Semantics),
    ("--emit-trait-semantics", View::TraitSemantics),
    ("--emit-generic-semantics", View::GenericSemantics),
    ("--emit-constants", View::Constants),
    (OBJECT, View::LowIr),
];

/// The lowered program's object in place of its text.
const OBJECT: &str = "--emit-object";
