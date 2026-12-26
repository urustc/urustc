//! The process as a compilation sees it: files, environment variables,
//! macro hosts, and the reads that a unit's dep-info lists.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::Metadata;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, SystemTime};

use urc_frontend_rust::compile;
use urc_frontend_rust::configuration::Platform;
use urc_frontend_rust::expand::ExpandProvider;
use urc_frontend_rust::expand::procedural::host::{Failure, MacroHost};
use urc_frontend_rust::expand::procedural::wire::Access;
use urc_frontend_rust::expand::reads::Reads;
use urc_frontend_rust::metadata::pack::hash;
use urc_frontend_rust::names::{Provided, SourceProvider};

use super::hosted::{self, Library};
use super::platform;
use super::reuse::macros::{self, Look};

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

/// What a file or a folder was. Nobody can set the time of its last change,
/// so one with the same mark has the same bytes or entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    pub device: u64,
    pub inode: u64,
    pub length: u64,
    /// The time of its last change, in nanoseconds.
    pub changed: u64,
}

impl Mark {
    /// The mark of what `about` tells of, where the host has such a time. A
    /// second change within a tick of its clock has the time of the first,
    /// so what changed just now has no mark yet.
    #[cfg(unix)]
    pub fn new(about: &Metadata) -> Option<Mark> {
        use std::os::unix::fs::MetadataExt;
        let (changed, tick) = Mark::changed(about)?;
        let now = std::time::UNIX_EPOCH.elapsed().ok()?;
        (now.checked_sub(changed)? > 5 * tick).then_some(Mark {
            device: about.dev(),
            inode: about.ino(),
            length: about.len(),
            changed: u64::try_from(changed.as_nanos()).ok()?,
        })
    }

    #[cfg(not(unix))]
    pub fn new(_: &Metadata) -> Option<Mark> {
        None
    }

    /// The time of the last change, and how far its clock may be behind.
    #[cfg(unix)]
    pub fn changed(about: &Metadata) -> Option<(Duration, Duration)> {
        use std::os::unix::fs::MetadataExt;
        let nanoseconds = u32::try_from(about.ctime_nsec()).ok()?;
        let changed = Duration::new(u64::try_from(about.ctime()).ok()?, nanoseconds);
        // Some file systems count in whole seconds, or in two. Others have
        // the time of the kernel's last tick, at most 10 ms ago.
        let coarse = nanoseconds.is_multiple_of(1_000_000);
        Some((
            changed,
            Duration::from_millis(if coarse { 2_000 } else { 20 }),
        ))
    }

    #[cfg(not(unix))]
    pub fn changed(_: &Metadata) -> Option<(Duration, Duration)> {
        None
    }

    pub fn of(path: &Path) -> Option<Mark> {
        Mark::new(&std::fs::metadata(path).ok()?)
    }
}

/// What decides the unit's result beside its command line and its crates.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trace {
    /// The files read and the hashes of the bytes that were used.
    pub files: Vec<(PathBuf, u128)>,
    /// What each file was before it was read. A record leaves it out, and a
    /// state keeps it apart ([`super::reuse::sources`]).
    pub marks: Vec<Option<Mark>>,
    /// The files looked for that were not there.
    pub absent: BTreeSet<PathBuf>,
    /// The variables that `env!`, `option_env!` and macros read.
    pub variables: BTreeMap<String, Value>,
    /// The files of the macro crates that ran.
    pub hosts: BTreeSet<PathBuf>,
    /// What macros learned of the file system beside what files have, and
    /// the hash of each answer.
    pub looks: BTreeMap<(Look, PathBuf), u128>,
    /// What a macro did that cannot be compared: the unit is compiled
    /// whenever Cargo runs it.
    pub beyond: Option<String>,
}

/// The sources of the unit a command line compiles: its root, and what it
/// read of the others so far.
#[derive(Debug, Default)]
pub struct Sources {
    pub root: Root,
    /// A unit that is one of the installed libraries, and where the Rust
    /// sources are: their paths are [`hosted::RELEASED`]'s. What it is
    /// compiled for.
    library: Option<(&'static Library, PathBuf, Platform)>,
    /// Whether reads are the unit's: its root is loaded.
    counts: Cell<bool>,
    reads: RefCell<Reads>,
    /// Kept for a unit that may be used again.
    trace: Option<RefCell<Trace>>,
    /// What its macros read, and when the first of them started.
    macros: RefCell<BTreeSet<(Access, String)>>,
    started: Cell<Option<SystemTime>>,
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

    /// What was traced, after the last macro ran.
    pub fn trace(&self) -> Option<Trace> {
        let mut trace = self.trace.as_ref()?.borrow().clone();
        if let Some(started) = self.started.get() {
            macros::settle(&mut trace, &self.macros.borrow(), started);
        }
        Some(trace)
    }

    fn traces(&self, on: impl FnOnce(&mut Trace)) {
        if let Some(trace) = &self.trace {
            on(&mut trace.borrow_mut());
        }
    }

    /// Reads the file `path`, which is at `place`, with `read`, and notes its
    /// bytes or that it has none.
    fn reading(
        &self,
        path: &Path,
        place: &Path,
        read: impl FnOnce() -> std::io::Result<Vec<u8>>,
    ) -> std::io::Result<Vec<u8>> {
        // A change after this shows as another mark.
        let mark = self.trace.as_ref().and_then(|_| Mark::of(place));
        let bytes = read();
        self.found(path, bytes.as_deref().ok().map(|bytes| (bytes, mark)));
        bytes
    }

    fn found(&self, path: &Path, read: Option<(&[u8], Option<Mark>)>) {
        self.traces(|trace| match read {
            Some((bytes, mark)) => {
                trace.files.push((path.to_owned(), hash(&[bytes])));
                trace.marks.push(mark);
            }
            None => {
                trace.absent.insert(path.to_owned());
            }
        });
    }

    /// The sources of an installed `library`, from the Rust sources in
    /// `folder`.
    pub fn library(
        library: &'static Library,
        folder: PathBuf,
        platform: Platform,
    ) -> Result<Rc<Sources>, String> {
        Ok(Rc::new(Sources {
            root: library.root(&folder)?,
            library: Some((library, folder, platform)),
            ..Sources::default()
        }))
    }

    /// Reads the root: the unit's reads start.
    pub fn read_root(&self) -> std::io::Result<Vec<u8>> {
        self.counts.set(true);
        let path = &self.root.path;
        self.note(path);
        self.reading(path, path, || self.root.read())
    }

    pub fn reads(&self) -> Reads {
        self.reads.borrow().clone()
    }

    /// The path of the file read last.
    pub fn last_read(&self) -> Option<PathBuf> {
        self.reads.borrow().last().map(Path::to_owned)
    }

    fn note(&self, path: &Path) {
        if self.counts.get() {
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
        sources.counts.set(true);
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

    /// Reads the file `path`, which is at `place`.
    fn read(&self, path: &Path, place: &Path) -> std::io::Result<Vec<u8>> {
        let read = || std::fs::read(place);
        match &self.sources {
            Some(sources) => sources.reading(path, place, read),
            None => read(),
        }
    }

    /// Where the file at `path` is.
    fn locate<'p>(&self, path: &'p Path) -> Cow<'p, Path> {
        let library = self.sources.as_ref().and_then(|s| s.library.as_ref());
        let found = library.and_then(|(_, folder, _)| hosted::released(folder, path));
        found.map_or(Cow::Borrowed(path), Cow::Owned)
    }
}

impl SourceProvider for Files<'_> {
    fn exists(&mut self, requested: &Path) -> bool {
        let exists = self.locate(requested).is_file();
        if !exists && let Some(sources) = &self.sources {
            sources.found(requested, None);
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
        let bytes = self.read(requested, &path);
        let bytes = bytes.map_err(|error| error.to_string())?;
        let identity = std::fs::canonicalize(&path).map_err(|error| error.to_string())?;
        Ok(Provided { identity, bytes })
    }
}

impl ExpandProvider for Files<'_> {
    fn env(&mut self, name: &str) -> Option<Result<String, ()>> {
        let library = self.sources.as_ref().and_then(|s| s.library.as_ref());
        let value =
            match library.and_then(|(library, _, platform)| library.variable(*platform, name)) {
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
            && sources.counts.get()
        {
            let text = value.clone().and_then(Result::ok);
            sources.reads.borrow_mut().variable(name, text);
        }
        value
    }

    fn read_raw(&mut self, path: &Path) -> Result<Vec<u8>, String> {
        let bytes = self.read(path, &self.locate(path));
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
        let traced = self.sources.as_ref().filter(|s| s.trace.is_some());
        let reads = traced.map(|sources| -> platform::Reads {
            sources.traces(|trace| {
                trace.hosts.insert(host.to_owned());
            });
            let started = sources.started.get().unwrap_or_else(SystemTime::now);
            sources.started.set(Some(started));
            let sources = Rc::clone(sources);
            Box::new(move |access, name| {
                sources.macros.borrow_mut().insert((access, name));
            })
        });
        platform::start_macro_host(host, identity, timeout, reads)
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
