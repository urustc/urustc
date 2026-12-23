//! The process as a compilation sees it: files, environment variables,
//! macro hosts, and the reads that a unit's dep-info lists.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use urc_frontend_rust::compile;
use urc_frontend_rust::expand::ExpandProvider;
use urc_frontend_rust::expand::procedural::host::{Failure, MacroHost};
use urc_frontend_rust::expand::reads::Reads;
use urc_frontend_rust::names::{Provided, SourceProvider};

use super::macrohost;

/// The name of a crate read from standard input, as rustc spells it.
pub const ANONYMOUS: &str = "<anon>";

/// A unit's root source.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Root {
    pub path: PathBuf,
    /// Standard input's bytes, which `path` ([`ANONYMOUS`]) names.
    pub text: Option<Vec<u8>>,
}

impl Root {
    pub fn read(&self) -> std::io::Result<Vec<u8>> {
        match &self.text {
            Some(text) => Ok(text.clone()),
            None => std::fs::read(&self.path),
        }
    }
}

/// The sources of the unit a command line compiles: its root, and what it
/// read of the others so far.
#[derive(Debug, Default)]
pub struct Sources {
    pub root: Root,
    /// Whether reads are the unit's: its root is loaded.
    reading: Cell<bool>,
    reads: RefCell<Reads>,
}

impl Sources {
    pub fn new(root: Root) -> Rc<Sources> {
        Rc::new(Sources {
            root,
            ..Sources::default()
        })
    }

    /// Reads the root: the unit's reads start.
    pub fn read_root(&self) -> std::io::Result<Vec<u8>> {
        self.reading.set(true);
        self.note(&self.root.path);
        self.root.read()
    }

    pub fn reads(&self) -> Reads {
        self.reads.borrow().clone()
    }

    /// The path of the file read last.
    pub fn last_read(&self) -> Option<PathBuf> {
        self.reads.borrow().last().map(Path::to_owned)
    }

    fn note(&self, path: &Path) {
        if self.reading.get() {
            self.reads.borrow_mut().file(path);
        }
    }
}

/// Takes a crate's metadata as soon as it is known.
pub type Publish<'a> = Box<dyn FnMut(&[u8]) -> Result<(), String> + 'a>;

/// What one compilation asks of its process.
#[derive(Default)]
pub struct Files<'a> {
    /// Records what is read, for a unit or a graph with dep-info.
    sources: Option<Rc<Sources>>,
    publish: Option<Publish<'a>>,
    /// The metadata published.
    pub metadata: Option<Vec<u8>>,
    /// Whether the crate's names resolved, after which its reads are
    /// known.
    pub resolved: bool,
}

impl<'a> Files<'a> {
    /// The files of a graph of crates, whose reads are recorded crate by
    /// crate when `records`.
    pub fn graph(records: bool) -> Files<'a> {
        let sources = Sources::default();
        sources.reading.set(true);
        Files {
            sources: records.then(|| Rc::new(sources)),
            ..Files::default()
        }
    }

    /// The files of the unit `sources`, whose metadata `publish` takes.
    pub fn unit(sources: Rc<Sources>, publish: Publish<'a>) -> Files<'a> {
        Files {
            sources: Some(sources),
            publish: Some(publish),
            ..Files::default()
        }
    }

    fn note(&self, path: &Path) {
        if let Some(sources) = &self.sources {
            sources.note(path);
        }
    }
}

impl SourceProvider for Files<'_> {
    fn exists(&mut self, requested: &Path) -> bool {
        requested.is_file()
    }

    fn load(&mut self, requested: &Path) -> Result<Provided, String> {
        self.note(requested);
        if let Some(sources) = &self.sources
            && let Some(text) = &sources.root.text
            && requested == sources.root.path
        {
            return Ok(Provided {
                identity: requested.to_owned(),
                bytes: text.clone(),
            });
        }
        let bytes = std::fs::read(requested).map_err(|error| error.to_string())?;
        let identity = std::fs::canonicalize(requested).map_err(|error| error.to_string())?;
        Ok(Provided { identity, bytes })
    }
}

impl ExpandProvider for Files<'_> {
    fn env(&mut self, name: &str) -> Option<Result<String, ()>> {
        let value = match std::env::var(name) {
            Ok(value) => Some(Ok(value)),
            Err(std::env::VarError::NotPresent) => None,
            Err(std::env::VarError::NotUnicode(_)) => Some(Err(())),
        };
        if let Some(sources) = &self.sources
            && sources.reading.get()
        {
            let text = value.clone().and_then(Result::ok);
            sources.reads.borrow_mut().variable(name, text);
        }
        value
    }

    fn read_raw(&mut self, path: &Path) -> Result<Vec<u8>, String> {
        let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
        self.note(path);
        Ok(bytes)
    }

    fn own_variable(&mut self, name: &str, value: &str) {
        if let Some(sources) = &self.sources {
            let value = Some(value.to_owned());
            sources.reads.borrow_mut().variable(name, value);
        }
    }

    fn take_reads(&mut self) -> Reads {
        (self.sources.as_ref()).map_or_else(Reads::default, |sources| sources.reads.take())
    }

    fn start(
        &mut self,
        host: &Path,
        identity: &str,
        timeout: Duration,
    ) -> Result<Box<dyn MacroHost>, Failure> {
        macrohost::start(host, identity, timeout)
    }
}

impl compile::Host for Files<'_> {
    fn write(&mut self, path: &Path, bytes: &[u8]) -> Result<(), String> {
        std::fs::write(path, bytes)
            .map_err(|error| format!("cannot write {}: {error}", path.display()))
    }

    fn publish(&mut self, metadata: Vec<u8>) -> Result<(), String> {
        if let Some(publish) = &mut self.publish {
            publish(&metadata)?;
        }
        self.metadata = Some(metadata);
        Ok(())
    }

    fn resolved(&mut self) {
        self.resolved = true;
    }
}
