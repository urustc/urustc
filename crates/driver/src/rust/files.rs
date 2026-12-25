//! The process as a compilation sees it: files, environment variables,
//! macro hosts, and the reads that a unit's dep-info lists.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use urc_frontend_rust::compile;
use urc_frontend_rust::expand::ExpandProvider;
use urc_frontend_rust::expand::procedural::host::{Failure, MacroHost};
use urc_frontend_rust::expand::reads::Reads;
use urc_frontend_rust::metadata::pack::hash;
use urc_frontend_rust::names::{Provided, SourceProvider};

use super::hosted::{self, Library};
use super::platform;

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

/// A variable of the environment as the unit saw it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Absent,
    NotUnicode,
    Text(String),
}

impl Value {
    pub fn now(name: &str) -> Value {
        match std::env::var(name) {
            Ok(value) => Value::Text(value),
            Err(std::env::VarError::NotPresent) => Value::Absent,
            Err(std::env::VarError::NotUnicode(_)) => Value::NotUnicode,
        }
    }
}

/// What decides the unit's result beside its command line and its crates.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trace {
    /// The files read and the hashes of the bytes that were used.
    pub files: Vec<(PathBuf, u128)>,
    /// The files looked for that were not there.
    pub absent: BTreeSet<PathBuf>,
    /// The variables that `env!` and `option_env!` read.
    pub variables: BTreeMap<String, Value>,
    /// The files of the macro crates that ran, and the variables that Cargo
    /// sets for a package, which a macro reads without telling anyone.
    pub hosts: BTreeSet<PathBuf>,
    pub package: BTreeMap<String, Value>,
}

impl Trace {
    /// The variables that Cargo sets for the package now.
    pub fn package() -> BTreeMap<String, Value> {
        let cargo = |name: &str| {
            let named = ["CARGO_PKG_", "CARGO_MANIFEST_"];
            named.iter().any(|start| name.starts_with(start))
                || matches!(
                    name,
                    "CARGO_CRATE_NAME" | "CARGO_BIN_NAME" | "CARGO_PRIMARY_PACKAGE" | "OUT_DIR"
                )
        };
        let names = std::env::vars_os().filter_map(|(name, _)| name.into_string().ok());
        let names = names.filter(|name| cargo(name));
        names
            .map(|name| (name.clone(), Value::now(&name)))
            .collect()
    }
}

/// The sources of the unit a command line compiles: its root, and what it
/// read of the others so far.
#[derive(Debug, Default)]
pub struct Sources {
    pub root: Root,
    /// A unit that is one of the installed libraries, and where the Rust
    /// sources are: their paths are [`hosted::RELEASED`]'s.
    library: Option<(&'static Library, PathBuf)>,
    /// Whether reads are the unit's: its root is loaded.
    reading: Cell<bool>,
    reads: RefCell<Reads>,
    /// Kept for a unit that may be used again.
    trace: Option<RefCell<Trace>>,
}

impl Sources {
    pub fn new(root: Root) -> Rc<Sources> {
        Rc::new(Sources {
            root,
            ..Sources::default()
        })
    }

    /// Those of a unit that may be used again, whose reads are traced.
    pub fn traced(root: Root) -> Rc<Sources> {
        Rc::new(Sources {
            root,
            trace: Some(RefCell::default()),
            ..Sources::default()
        })
    }

    /// What was traced.
    pub fn trace(&self) -> Option<Trace> {
        let mut trace = self.trace.as_ref()?.borrow().clone();
        if !trace.hosts.is_empty() {
            trace.package = Trace::package();
        }
        Some(trace)
    }

    fn traces(&self, on: impl FnOnce(&mut Trace)) {
        if let Some(trace) = &self.trace {
            on(&mut trace.borrow_mut());
        }
    }

    /// Notes what was read at `path`, or that nothing could be.
    fn found(&self, path: &Path, bytes: Option<&[u8]>) {
        self.traces(|trace| match bytes {
            Some(bytes) => trace.files.push((path.to_owned(), hash(&[bytes]))),
            None => {
                trace.absent.insert(path.to_owned());
            }
        });
    }

    /// The sources of an installed `library`, from the Rust sources in
    /// `folder`.
    pub fn library(library: &'static Library, folder: PathBuf) -> Result<Rc<Sources>, String> {
        Ok(Rc::new(Sources {
            root: library.root(&folder)?,
            library: Some((library, folder)),
            ..Sources::default()
        }))
    }

    /// Reads the root: the unit's reads start.
    pub fn read_root(&self) -> std::io::Result<Vec<u8>> {
        self.reading.set(true);
        self.note(&self.root.path);
        let bytes = self.root.read();
        self.found(&self.root.path, bytes.as_deref().ok());
        bytes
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

    fn found(&self, path: &Path, bytes: Option<&[u8]>) {
        if let Some(sources) = &self.sources {
            sources.found(path, bytes);
        }
    }

    /// Where the file at `path` is.
    fn locate<'p>(&self, path: &'p Path) -> Cow<'p, Path> {
        let library = self.sources.as_ref().and_then(|s| s.library.as_ref());
        let found = library.and_then(|(_, folder)| hosted::released(folder, path));
        found.map_or(Cow::Borrowed(path), Cow::Owned)
    }
}

impl SourceProvider for Files<'_> {
    fn exists(&mut self, requested: &Path) -> bool {
        let exists = self.locate(requested).is_file();
        if !exists {
            self.found(requested, None);
        }
        exists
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
        let path = self.locate(requested);
        let bytes = std::fs::read(&path);
        self.found(requested, bytes.as_deref().ok());
        let bytes = bytes.map_err(|error| error.to_string())?;
        let identity = std::fs::canonicalize(&path).map_err(|error| error.to_string())?;
        Ok(Provided { identity, bytes })
    }
}

impl ExpandProvider for Files<'_> {
    fn env(&mut self, name: &str) -> Option<Result<String, ()>> {
        let library = self.sources.as_ref().and_then(|s| s.library.as_ref());
        let value = match library.and_then(|(library, _)| library.variable(name)) {
            Some(value) => Some(Ok(value.to_owned())),
            None => {
                let value = Value::now(name);
                if let Some(sources) = &self.sources {
                    sources.traces(|trace| {
                        trace.variables.insert(name.to_owned(), value.clone());
                    });
                }
                match value {
                    Value::Text(value) => Some(Ok(value)),
                    Value::Absent => None,
                    Value::NotUnicode => Some(Err(())),
                }
            }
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
        let bytes = std::fs::read(self.locate(path));
        self.found(path, bytes.as_deref().ok());
        let bytes = bytes.map_err(|error| error.to_string())?;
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
        if let Some(sources) = &self.sources {
            sources.traces(|trace| {
                trace.hosts.insert(host.to_owned());
            });
        }
        platform::start_macro_host(host, identity, timeout)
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
