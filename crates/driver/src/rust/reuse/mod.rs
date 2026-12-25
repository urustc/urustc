//! Units that are not compiled again. With `-C incremental=DIR` a unit
//! leaves a state in `DIR`: a [`record`] of what it read and its outputs. If
//! every line of the record still holds, the next compilation would give the
//! same bytes, so its files are put back and its messages written again. A
//! file that it read is not read again while its [mark](sources) is the same.
//!
//! Whatever a compilation reads passes through [`super::files`] and the
//! metadata reader, which note it. A unit counts a crate it uses by its
//! interface ([`urc_frontend_rust::metadata::Identity`]) and by the answers
//! to what it asked by key ([`urc_frontend_rust::metadata::asked`]), so a
//! body that no other crate sees compiles its own crate alone. A macro crate
//! that it ran counts by its file.
//!
//! A program, a shared library and a macro crate are linked from the stored
//! object, unless their file is what a link would write ([`linked`]). A unit
//! with an error leaves no state, and one that cannot be used is no error: the
//! unit is compiled.

mod linked;
pub mod record;
mod report;
mod sources;
pub mod store;

use std::path::{Path, PathBuf};
use std::time::Instant;

use urc_frontend_rust::metadata::asked::Change;
use urc_frontend_rust::metadata::extent::{Extent, Stat};
use urc_frontend_rust::metadata::pack::{hash, hash_file};
use urc_frontend_rust::metadata::{self, Artifact, Build, Graph, section_name};

use super::files::{Trace, Value};
use super::libraries::{self, Set};
use super::link;
use super::options::{CrateType, Emit, Options};
use super::outputs::Outputs;
use super::unit::{Outcome, Unit};
use linked::{Note, Plan};
use record::{Event, Linkable, Record, Used};
use report::{Action, Report};
use store::{Content, State, Store};

/// The object and the interface of a unit that is linked.
const OBJECT: &str = "object";
const INTERFACE: &str = "interface";

/// Variables that ask a compilation for more than its outputs.
const INSPECTED: [&str; 4] = [
    "URUSTC_VERIFY_METADATA",
    "URUSTC_SYMBOL_MAP",
    "URUSTC_LOWIR_OBJECT",
    "URUSTC_LOWIR_PROGRAM",
];

/// How a unit is reused.
pub struct Reuse {
    store: Store,
    compiler: u128,
    command: String,
    links: bool,
    /// The outputs that a linker writes.
    linked: Vec<(PathBuf, CrateType)>,
    /// How the unit is linked ([`Record::key`]), once that is known.
    key: Option<u128>,
    pub report: Report,
    /// `URUSTC_REUSE_CHECK`: compile what would be reused, and compare.
    checks: bool,
}

/// What the store has for the unit.
pub enum Found {
    /// The unit is done.
    Reused(Outcome),
    /// It is to be compiled, and compared with the state if there is one.
    Compile(Option<(State, Record)>),
}

impl Reuse {
    /// How `unit` is reused, if `options` ask for it and all that decides its
    /// result can be recorded.
    pub fn open(
        options: &Options,
        (unit, types): (&Unit, &[CrateType]),
        outputs: &Outputs<'_>,
        set: &Set,
    ) -> Option<Reuse> {
        let folder = options.codegen.incremental.as_deref()?;
        // A crate without a path is searched for among all that is there.
        let found = |used: &super::options::Extern| {
            used.path.is_some() || set.metadata(&used.name).is_file()
        };
        if unit.root.text.is_some()
            || unit.names_only
            || outputs.wants(Emit::Ir)
            || INSPECTED
                .iter()
                .any(|name| std::env::var_os(name).is_some())
            || !options.externs.iter().all(found)
        {
            return None;
        }
        let command = command(options, set)?;
        let store = Store::new(folder, &folder_name(options, unit, types));
        let links = unit.wants.links;
        let compiler = store.hash_of(&std::env::current_exe().ok()?).ok()?;
        let linked = types.iter().filter(|&&kind| kind != CrateType::Rlib);
        let linked = linked.map(|&kind| (outputs.linked(kind), kind));
        Some(Reuse {
            store,
            compiler,
            command,
            links,
            linked: linked.filter(|_| links).collect(),
            key: None,
            report: Report::new(&unit.name, types, options.test),
            checks: std::env::var("URUSTC_REUSE_CHECK").as_deref() == Ok("1"),
        })
    }

    /// Uses the newest state that fits: puts its files in place and writes
    /// its messages again.
    pub fn find(&mut self, unit: (&Options, &[CrateType]), set: &Set) -> Found {
        let started = Instant::now();
        let mut why = None;
        for state in self.store.states() {
            let fits = state.record().and_then(|record| {
                let (changed, key) = self.holds(&state, &record)?;
                self.key = key;
                Ok((record, changed))
            });
            match fits {
                Err(reason) => drop(why.get_or_insert(reason)),
                Ok((record, _)) if self.checks => {
                    return Found::Compile(Some((state, record)));
                }
                Ok((record, changed)) => match self.put_back(&state, &record, (unit, set)) {
                    Ok(outcome) => {
                        self.store.renew(&state);
                        self.report.done(Action::Reused, &changed, started);
                        return Found::Reused(outcome);
                    }
                    Err(reason) => drop(why.get_or_insert(reason)),
                },
            }
        }
        self.report.reason = why.unwrap_or_else(|| "it was not compiled before".into());
        Found::Compile(None)
    }

    /// Why `record` does not say what a compilation would give now, or which
    /// crates are new without a difference to the unit, and how it is linked
    /// with them.
    fn holds(&self, state: &State, record: &Record) -> Result<(String, Option<u128>), String> {
        if record.compiler != self.compiler {
            return Err("another compiler".into());
        }
        if record.command != self.command {
            return Err("another command line".into());
        }
        if record.has_messages() && record.rendering != super::report::drawing() {
            return Err("its messages are asked for in another form".into());
        }
        if record.link.is_some() != self.links {
            return Err("other outputs".into());
        }
        let trace = &record.trace;
        for (name, value) in &trace.variables {
            if Value::now(name) != *value {
                return Err(format!("the variable {name}"));
            }
        }
        if !trace.hosts.is_empty() {
            let now = Trace::package();
            let known = trace.package.iter();
            let changed = known.chain(&now).find(|(name, _)| {
                let name = name.as_str();
                trace.package.get(name) != now.get(name)
            });
            if let Some((name, _)) = changed {
                return Err(format!("the variable {name}"));
            }
        }
        let known = state.marks();
        let marks = known.renewed(trace)?;
        if marks != known {
            state.keep_marks(&marks);
        }
        let mut again = Vec::new();
        let mut builds = Vec::with_capacity(record.crates.len());
        for (at, used) in (0..).zip(&record.crates) {
            let new = self.answers(record, at, used)?;
            if new.is_some() {
                again.push(used.identity.name.as_str());
            }
            builds.push(new.unwrap_or(used.build));
        }
        let same = "written again, with the same interface";
        let changed = match again.as_slice() {
            [] => "no crate it uses was written again".into(),
            [one] => format!("{one} was {same}"),
            [one, two] => format!("{one} and {two} were {same}"),
            [one, two, more @ ..] => format!("{one}, {two} and {} more were {same}", more.len()),
        };
        Ok((changed, record.key(&builds)))
    }

    /// Why crate `at` of `record`'s graph is not the one it was compiled
    /// against, as far as the unit can tell. Gives the build of a new file.
    fn answers(&self, record: &Record, at: u32, used: &Used) -> Result<Option<Build>, String> {
        let path = &used.path;
        let about = std::fs::metadata(path);
        if about.is_ok_and(|about| Stat::of(&about) == used.stat) {
            return Ok(None);
        }
        let changed = |what: &str| format!("the crate {}: {what}", used.identity.name);
        let (identity, build) = Artifact::stamp(path).map_err(|why| changed(&why))?;
        if identity != used.identity {
            return Err(changed("its interface"));
        }
        if let Some(program) = used.program {
            return match self.store.hash_of(path) {
                Ok(found) if found == program => Ok(Some(build)),
                _ => Err(changed("its macros")),
            };
        }
        if build != used.build {
            let tables = Artifact::tables(path).map_err(|why| changed(&why))?;
            if let Some(change) = record.asked.changed(at, &tables) {
                return Err(changed(&match change {
                    Change::Instance => "an instance that this crate uses".into(),
                    Change::Line => "a line that this crate states".into(),
                    Change::Body(ordinal) => match Artifact::name_in(path, ordinal) {
                        Some(name) => format!("the body of {name}"),
                        None => "a body that this crate compiles".into(),
                    },
                }));
            }
        }
        Ok(Some(build))
    }

    /// Puts the files that a linker wrote in place, if they are what a link
    /// of the unit of `record` would write now. The crates are asked for no
    /// more than their code.
    fn stands(&self, options: &Options, record: &Record) -> Option<()> {
        let (link, key) = (record.link.as_ref()?, self.key?);
        let mut notes = Vec::new();
        for (output, kind) in &self.linked {
            let note = self.store.link(output)?;
            let plan = note.plan.as_ref().filter(|plan| plan.key == key)?;
            let inputs = link::Inputs {
                output,
                shared: *kind == CrateType::Cdylib,
                exports: (*kind == CrateType::Cdylib).then_some(&link.contract.exports),
                object: &[],
                interface: None,
                archives: &plan.archives,
                kept: &plan.kept,
                native: &plan.native,
            };
            let interface = match kind {
                CrateType::ProcMacro => link.interface.1,
                _ => hash(&[&[]]),
            };
            let own = [link.object.1, interface];
            let parts = linked::parts(&self.store, options, &inputs, own)?;
            let file = self.store.linked(output);
            note.holds(&self.store, &parts, &file).ok()?;
            notes.push((output, note));
        }
        (notes.iter_mut()).try_for_each(|(output, note)| self.store.put_link(output, note).ok())
    }

    /// Puts the files of `state` in place, and gives what a link needs. It
    /// writes nothing before it has everything.
    fn put_back(
        &self,
        state: &State,
        record: &Record,
        ((options, types), set): ((&Options, &[CrateType]), &Set),
    ) -> Result<Outcome, String> {
        let damaged = |name: &str| format!("the stored file {name} is damaged");
        let mut outcome = Outcome {
            checked: true,
            ..Outcome::default()
        };
        outcome.linked = self.stands(options, record).is_some();
        if let Some(link) = record.link.as_ref().filter(|_| !outcome.linked) {
            let read = |name: &str, extent| state.read(name, extent).ok_or_else(|| damaged(name));
            outcome.code = read(OBJECT, link.object)?;
            outcome.metadata = read(INTERFACE, link.interface)?;
            outcome.link = link.contract.clone();
            let hosts = types.contains(&CrateType::ProcMacro);
            let resolved = libraries::graph(set, &options.externs, &options.crate_search, hosts)?;
            if resolved.graph.crates.len() != record.crates.len() {
                return Err("other crates".into());
            }
            resolved.graph.stale()?;
            outcome.graph_len = resolved.graph.crates.len();
            outcome.crates = libraries::linked(&resolved);
        }
        let mut staged = Vec::new();
        for (name, output) in names(record) {
            let file = state.stage(&name, (output.length, output.hash), &output.path);
            staged.push(file.ok_or_else(|| damaged(&name))?);
        }
        for (file, output) in staged.iter().zip(record.outputs()) {
            let place = |error| format!("{} cannot be written: {error}", output.path.display());
            file.place().map_err(place)?;
            self.store
                .carry(&output.path, (&file.stats.0, &file.stats.1));
        }
        for event in &record.events {
            match event {
                Event::Text(text) => super::report::again(text),
                Event::Output(output) => {
                    super::report::artifact(&output.path, output.emit.name());
                }
            }
        }
        super::report::count(record.warnings);
        Ok(outcome)
    }

    /// Keeps what the unit gave, or compares it with the state that would
    /// have been used. Gives whether they agree.
    pub fn keep(
        &mut self,
        outcome: &Outcome,
        used: Option<(State, Record)>,
        started: Instant,
    ) -> Result<(), String> {
        let record = self.record(outcome);
        self.key = record.as_ref().and_then(|record| {
            let builds: Vec<_> = record.crates.iter().map(|used| used.build).collect();
            record.key(&builds)
        });
        let Some(record) = record else {
            self.report
                .done(Action::Compiled, "it cannot be recorded", started);
            return Ok(());
        };
        let files = self.files(&record, outcome);
        if let Some((state, stored)) = used {
            let Some(what) = difference(&state, &stored, &record, outcome) else {
                self.store.renew(&state);
                self.report.done(Action::Checked, "", started);
                return Ok(());
            };
            self.report.done(Action::Differs, &what, started);
            let kept = self.store.quarantine(&state, &files);
            let kept = kept.map_or_else(|error| error.to_string(), |at| at.display().to_string());
            let name = &self.report.name;
            return Err(format!(
                "reusing the crate `{name}` would give another result: {what} (see {kept})"
            ));
        }
        let kept = self.store.keep(&record, &files);
        let mut reason = self.report.reason.clone();
        if let Err(error) = kept {
            reason.push_str(&format!("; it cannot be kept: {error}"));
        }
        self.report.done(Action::Compiled, &reason, started);
        Ok(())
    }

    /// Links `inputs`, unless the output has what a link would write. If they
    /// are `settled`, they follow from the unit and its crates.
    pub fn link(
        &mut self,
        options: &Options,
        inputs: &link::Inputs<'_>,
        settled: bool,
    ) -> Result<(), String> {
        let output = inputs.output;
        let own = [inputs.object, inputs.interface.unwrap_or_default()].map(|own| hash(&[own]));
        let parts = linked::parts(&self.store, options, inputs, own);
        let plan = self.key.filter(|_| settled).map(|key| Plan {
            key,
            archives: inputs.archives.to_vec(),
            kept: inputs.kept.to_vec(),
            native: inputs.native.to_vec(),
        });
        let note = self.store.link(output);
        let holds = match (&parts, &note) {
            (None, _) => Err("its link cannot be recorded".into()),
            (_, None) => Err("it was not linked before".into()),
            (Some(parts), Some(note)) => note.holds(&self.store, parts, &self.store.linked(output)),
        };
        let mut before = None;
        match (holds, note) {
            (Ok(()), Some(mut note)) => {
                note.plan.clone_from(&plan);
                if self.checks {
                    before = content(&self.store.linked(output));
                } else if self.store.put_link(output, &mut note).is_ok() {
                    return Ok(());
                }
                self.report.links("its link is done again".into());
            }
            (holds, _) => self.report.links(holds.err().unwrap_or_default()),
        }
        // A linker that is stopped leaves a part of a file.
        self.store.forget_link(output);
        let files = link::run(options, inputs, parts.is_some())?;
        if before.is_some() && before != content(output) {
            let (name, path) = (&self.report.name, output.display());
            return Err(format!(
                "leaving out the link of the crate `{name}` would give another file {path}"
            ));
        }
        let note = files.zip(parts);
        let note =
            note.and_then(|(files, parts)| Note::new(&self.store, inputs, (parts, plan), &files));
        // Without a note the next link is done.
        if note.is_none_or(|note| self.store.keep_link(output, &note).is_err()) {
            self.store.forget_link(output);
        }
        Ok(())
    }

    fn record(&self, outcome: &Outcome) -> Option<Record> {
        let (events, warnings) = super::report::kept()?;
        let trace = outcome.trace.clone()?;
        let crates = outcome.used.iter().map(|used| {
            let mut used = used.clone();
            if trace.hosts.contains(&used.path) {
                // The file must be the one that ran.
                let about = std::fs::metadata(&used.path).ok()?;
                if Stat::of(&about) != used.stat {
                    return None;
                }
                used.program = Some(self.store.hash_of(&used.path).ok()?);
            }
            Some(used)
        });
        let extent = |bytes: &[u8]| (bytes.len() as u64, hash(&[bytes]));
        let crates = crates.collect::<Option<_>>()?;
        Some(Record {
            compiler: self.compiler,
            command: self.command.clone(),
            trace,
            crates,
            asked: outcome.asked.clone(),
            events,
            warnings,
            rendering: super::report::drawing(),
            link: self.links.then(|| Linkable {
                contract: outcome.link.clone(),
                object: extent(&outcome.code),
                interface: extent(&outcome.metadata),
            }),
        })
    }

    /// The files of a state of `record`, by name.
    fn files<'f>(&self, record: &'f Record, outcome: &'f Outcome) -> Vec<(String, Content<'f>)> {
        let outputs = names(record).map(|(name, output)| (name, Content::File(&output.path)));
        let mut files: Vec<_> = outputs.collect();
        if self.links {
            files.push((OBJECT.to_owned(), Content::Bytes(&outcome.code)));
            files.push((INTERFACE.to_owned(), Content::Bytes(&outcome.metadata)));
        }
        files
    }
}

/// The hash of the file at `path`.
fn content(path: &Path) -> Option<u128> {
    Some(hash_file(std::fs::File::open(path).ok()?).ok()?.1)
}

/// The outputs of `record` and the names of their files in a state.
fn names(record: &Record) -> impl Iterator<Item = (String, &record::Output)> {
    let outputs = record.outputs().enumerate();
    outputs.map(|(at, output)| (format!("{at}.{}", output.emit.name()), output))
}

/// What `stored` says that the compilation of `now` does not.
fn difference(state: &State, stored: &Record, now: &Record, outcome: &Outcome) -> Option<String> {
    let texts = |record: &Record| -> Vec<String> {
        let texts = record.events.iter().filter_map(|event| match event {
            Event::Text(text) => Some(text.clone()),
            Event::Output(_) => None,
        });
        texts.collect()
    };
    if texts(stored) != texts(now) || stored.warnings != now.warnings {
        return Some("its messages".into());
    }
    if stored.outputs().count() != now.outputs().count() {
        return Some("its outputs".into());
    }
    for ((name, old), new) in names(stored).zip(now.outputs()) {
        if old == new {
            continue;
        }
        let path = new.path.display();
        let sections = (new.emit != Emit::DepInfo).then(|| {
            let artifact = |path: &Path| Extent::open(path).ok()?.whole().ok();
            sections(&artifact(&state.path(&name))?, &artifact(&new.path)?)
        });
        return Some(match sections.flatten() {
            Some(sections) if !sections.is_empty() => format!("{path}: {sections}"),
            _ => path.to_string(),
        });
    }
    let (old, new) = (stored.link.as_ref()?, now.link.as_ref()?);
    if old.object != new.object {
        return Some("its object".into());
    }
    if old.interface != new.interface {
        let old = state.read(INTERFACE, old.interface);
        let sections = old.and_then(|old| sections(&old, &outcome.metadata));
        return Some(format!("its interface: {}", sections.unwrap_or_default()));
    }
    (old.contract != new.contract).then(|| "what its link needs".into())
}

/// The metadata sections in which files `old` and `new` differ, and `code`
/// for an archive's object.
fn sections(old: &[u8], new: &[u8]) -> Option<String> {
    let changed = metadata::changed_sections(old, new)?;
    let names: Vec<&str> = changed.iter().map(|&s| section_name(s)).collect();
    Some(match names.is_empty() {
        true => "code".to_owned(),
        false => names.join(" "),
    })
}

/// The name of the unit's folder: what tells it from the other units of a
/// build.
fn folder_name(options: &Options, unit: &Unit, types: &[CrateType]) -> String {
    let codegen = &options.codegen;
    let mut kinds: Vec<&str> = types.iter().map(|kind| kind.name()).collect();
    kinds.extend(options.emit.iter().map(|(emit, _)| emit.name()));
    let named = format!(
        "{} {kinds:?} {} {:?} {:?} {:?} {:?}",
        unit.name,
        options.test,
        codegen.metadata,
        codegen.extra_filename,
        options.output,
        options.out_dir
    );
    format!("{}-{:016x}", unit.name, hash(&[named.as_bytes()]) as u64)
}

/// The command line as far as it decides the unit's result: not where its
/// states are, nor how its messages are drawn.
fn command(options: &Options, set: &Set) -> Option<String> {
    let mut options = options.clone();
    options.codegen.incremental = None;
    options.rendering = Default::default();
    let folder = std::env::current_dir().ok()?;
    let (set, unwind) = (&set.folder, set.unwind);
    Some(format!("{options:?} {folder:?} {set:?} {unwind}"))
}

/// The crates of `graph` as a record lists them.
pub fn used(graph: &Graph) -> Vec<Used> {
    let used = graph.crates.iter().map(|krate| Used {
        path: krate.path.clone(),
        stat: krate.stat,
        identity: krate.identity(),
        build: krate.build,
        program: None,
    });
    used.collect()
}
