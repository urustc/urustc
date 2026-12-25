//! Procedural macros in an expansion session: the macro crates the
//! `--proc-macro-extern` interfaces describe, their hosts, the span table
//! the host names spans by, the callbacks it makes (rustc's
//! `proc_macro_server.rs` does this work in process) and the spelling of
//! an entry's output into the invocation's unit.
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::fragments::{self, Hygiene, Inner, SpanAt, View};
use super::host::{Failure, MacroHost, Outcome, Server};
use super::interface::{Entry, EntryKind, Interface, library_identity};
use super::tokens::{self, Spacing, TT, Tok};
use super::wire::{
    Delimiter, LitKind, Literal, MAX_DEPTH, Message, Question, Reader, Remark, Spaced, Tree,
    Writer, handles_within, invalid,
};
use crate::expand::image::nested_refs;
use crate::expand::text::Role;
use crate::expand::{
    ExpandError, INHERIT, MacroKind, MacroRec, MetaVar, OriginRec, Pending, Session, State,
    physical, syntax_context,
};
use crate::lexer::{Lexer, Span, TokenKind};
use crate::metadata::Artifact;
use crate::metadata::extent::OBJECT;
use crate::names::{Crate, DefKind, NONE, Ns, PUBLIC, ScopeKind};
use crate::syntax::generated::OpaqueRef;
use crate::syntax::{Kind, classify};
use crate::tree::{Forest, NodeKind};

/// One macro crate of the session.
pub struct ProcCrate {
    pub name: String,
    pub interface: Interface,
    pub host_path: Option<PathBuf>,
    host: Option<Box<dyn MacroHost>>,
    /// The failure that ended the crate's host, reported again at later
    /// invocations.
    failed: Option<String>,
}

/// A span the host names by its index: a range of a unit (possibly of an
/// expansion image) and its hygiene context ([`INHERIT`]: the range's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpanRec {
    pub file: u32,
    pub lo: u32,
    pub hi: u32,
    pub context: u32,
    /// For a context of its own, where the rules of the context's macro
    /// wrote the syntax the span resolves as, if not at `lo` of `file`:
    /// the marks below the context's are those of that place.
    pub written: Option<(u32, u32)>,
}

impl SpanRec {
    /// The range with the hygiene of `other` ([`Callbacks::hygiene`]).
    fn resolved_as(self, other: SpanRec) -> SpanRec {
        SpanRec {
            context: other.context,
            written: other.written,
            ..self
        }
    }
}

/// The session's procedural macro crates and the current expansion's
/// spans and captured fragments.
#[derive(Default)]
pub struct Runtime {
    pub crates: Vec<ProcCrate>,
    timeout: Duration,
    pub(super) spans: Vec<SpanRec>,
    /// The image ranges of the substituted fragments the input holds,
    /// and of its substituted lifetimes (`true`, rustc's `NtLifetime`).
    pub(super) captures: Vec<(u32, u32, bool)>,
}

impl Drop for Runtime {
    fn drop(&mut self) {
        for krate in &mut self.crates {
            if let Some(host) = krate.host.take() {
                host.quit();
            }
        }
    }
}

/// The well-known spans of every expansion.
pub(super) const CALL_SITE: u32 = 0;
pub(super) const MIXED_SITE: u32 = 1;
pub(super) const DEF_SITE: u32 = 2;
/// The context of call-site spans (rustc's transparent mark of the
/// expansion): the hygiene of the call site's own location, but a
/// context of its own to `join`, `parent` and `source`.
const CALL: u32 = 1 << 30;
/// The bit of a span's context that marks def-site hygiene: the
/// expansion's context, opaque to items as well as locals.
const OPAQUE: u32 = 1 << 31;

fn plain(message: String) -> ExpandError {
    ExpandError {
        file: 0,
        offset: 0,
        message: message.into(),
        notes: Vec::new(),
    }
}

/// The interface that the library `artifact` of a macro crate holds.
fn compiled(artifact: &Artifact) -> Interface {
    let entries = artifact.macros.iter().filter_map(|m| {
        let entry = m.entry.as_ref()?;
        Some(Entry {
            kind: entry.kind,
            name: m.name.clone(),
            function: String::new(),
            helpers: entry.helpers.clone(),
            location: entry.location.clone(),
        })
    });
    Interface {
        crate_name: artifact.name.clone(),
        edition: artifact.edition,
        identity: library_identity(&artifact.name, &artifact.disambiguator),
        entries: entries.collect(),
    }
}

/// The host that a macro crate's library at `path` is. A bare file name
/// would be a command to look for.
fn host(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_owned())
}

/// The interface at `path`, and the host there if the file is the whole
/// library of the macro crate.
fn interface(path: &Path) -> Result<(Interface, Option<PathBuf>), String> {
    let library = |mut file: File| {
        let mut start = [0; OBJECT.len()];
        file.read_exact(&mut start).is_ok() && start == *OBJECT
    };
    if File::open(path).is_ok_and(library) {
        let artifact = Artifact::open(path)?;
        return Ok((compiled(&artifact), Some(host(path))));
    }
    let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
    Ok((Interface::parse(&text)?, None))
}

impl Runtime {
    /// Adds a macro crate whose host is at `host_path`; returns its
    /// index.
    fn add(&mut self, name: String, interface: Interface, host_path: Option<PathBuf>) -> u32 {
        self.crates.push(ProcCrate {
            name,
            interface,
            host_path,
            host: None,
            failed: None,
        });
        self.crates.len() as u32 - 1
    }
}

impl State {
    /// Adds the macro crate of `artifact`, whose file is its host.
    pub(in crate::expand) fn import_host(
        &mut self,
        runtime: &mut Runtime,
        artifact: &Artifact,
    ) -> u32 {
        self.procedural = true;
        let interface = compiled(artifact);
        for entry in &interface.entries {
            if entry.kind == EntryKind::Derive {
                self.derive_entries.push(entry.name.as_str().into());
            }
        }
        runtime.timeout = Duration::from_secs(u64::from(super::DEFAULT_TIMEOUT));
        runtime.add(artifact.name.clone(), interface, Some(host(&artifact.path)))
    }
}

impl Session<'_> {
    /// Publishes each macro crate the options select: a root module whose
    /// macro namespace holds the entries, in the extern prelude of the
    /// crates that name it. Selections of one crate share its root and
    /// host.
    pub(in crate::expand) fn publish_procedural(
        &mut self,
        guests: &[crate::expand::Guest],
    ) -> Result<(), ExpandError> {
        let Some(options) = self.state().config.procedural.clone() else {
            return Ok(());
        };
        self.state().procedural = true;
        let seconds = options.timeout.unwrap_or(super::DEFAULT_TIMEOUT);
        self.procedural.timeout = Duration::from_secs(u64::from(seconds));
        for (selected, path) in &options.externs {
            let name = &selected.name;
            let (interface, own) = interface(path).map_err(|why| {
                plain(format!(
                    "cannot read the interface {} of procedural macro crate `{name}`: {why}",
                    path.display()
                ))
            })?;
            let host_path = (options.hosts.iter())
                .find(|(host, _)| host == selected)
                .map(|(_, path)| path.clone())
                .or(own);
            // Its crate's number is its place among the guests.
            let krate = match &selected.guest {
                Some(guest) => {
                    let at = guests.iter().position(|g| g.key == *guest);
                    at.map_or(NONE, |at| at as u32 + 1)
                }
                None => NONE,
            };
            let crates = &self.procedural.crates;
            let same = |c: &ProcCrate| c.host_path == host_path && c.interface == interface;
            let known = crates.iter().position(same);
            let index = crates.len() as u32;
            let k = &mut self.c.krate;
            let crate_name = k.names.intern(name);
            if let Some(at) = known {
                let root = k.procedural_crates[at];
                k.procedural_externs.insert((krate, crate_name), root);
                continue;
            }
            let scope = k.new_scope(0, NONE, ScopeKind::Library, true);
            let root = k.new_def(
                Ns::Type,
                DefKind::Module,
                crate_name,
                0,
                PUBLIC,
                None,
                scope,
            );
            k.procedural_crates.push(root);
            k.procedural_externs.insert((krate, crate_name), root);
            for (entry, e) in interface.entries.iter().enumerate() {
                let k = &mut self.c.krate;
                let n = k.names.intern(&e.name);
                let def = k.new_def(Ns::Macro, DefKind::Macro, n, scope, PUBLIC, None, NONE);
                k.bind_direct(scope, def, false);
                let state = self.state();
                if e.kind == EntryKind::Derive {
                    state.derive_entries.push(e.name.as_str().into());
                }
                let mac = state.macros.len() as u32;
                state.macros.push(MacroRec {
                    name: n,
                    module: 0,
                    context: 0,
                    introduction: 0,
                    kind: MacroKind::Procedural {
                        krate: index,
                        entry: entry as u32,
                        kind: e.kind,
                    },
                });
                state.rec_of_def.insert(def, mac);
            }
            self.procedural.add(name.clone(), interface, host_path);
        }
        Ok(())
    }

    /// Runs invocation `p` of function-like entry `entry` of macro crate
    /// `krate` and expands to its output.
    pub(in crate::expand) fn expand_procedural(
        &mut self,
        p: Pending,
        mac: u32,
        krate: u32,
        entry: u32,
    ) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let call = self.c.krate.files[file as usize].ast.node(p.node).span;
        let id = self.commit(&p, mac, NONE, 0);
        self.begin_expansion(file, call, id);
        let input = self.procedural_input(&p);
        let runtime = &mut self.procedural;
        let wire = tokens::to_wire(&input, &mut |span, i, len| {
            split_span(&mut runtime.spans, span, i, len)
        });
        let mut request = Writer::new(Message::Run);
        request.word(entry);
        request.byte(EntryKind::Bang as u8);
        request.word(DEF_SITE);
        request.word(CALL_SITE);
        request.word(MIXED_SITE);
        request.stream(&wire);
        drop(wire);
        let outcome = self.run_entry(krate, request);
        let output = match outcome {
            Ok(output) => output,
            Err(message) => return Err(self.expansion_error(id, file, call.lo, message.into())),
        };
        self.spell_output(&p, id, &output, false)?;
        self.install(&p, id, p.pos.grammar())
            .map_err(|error| ExpandError {
                message: format!("procedural macro output does not parse: {}", error.message)
                    .into(),
                ..error
            })
    }

    /// Starts the span table of expansion `id`, called at `call` of unit
    /// `file`: its call, mixed and def site spans.
    pub(super) fn begin_expansion(&mut self, file: u32, call: Span, id: u32) {
        let context = id + 1;
        let runtime = &mut self.procedural;
        runtime.spans.clear();
        runtime.captures.clear();
        let site = SpanRec {
            file,
            lo: call.lo,
            hi: call.hi,
            context: CALL,
            written: None,
        };
        runtime.spans.push(site);
        runtime.spans.push(SpanRec { context, ..site });
        runtime.spans.push(SpanRec {
            context: context | OPAQUE,
            ..site
        });
    }

    /// The wire form of `trees` for the expansion's span table.
    pub(super) fn wire(&mut self, trees: &[TT]) -> Vec<Spaced> {
        let runtime = &mut self.procedural;
        tokens::to_wire(trees, &mut |span, i, len| {
            split_span(&mut runtime.spans, span, i, len)
        })
    }

    /// Runs one entry on its crate's host, started at the crate's first
    /// invocation: the output, or the diagnostic.
    pub(super) fn run_entry(&mut self, krate: u32, request: Writer) -> Result<Vec<TT>, String> {
        let Session {
            c,
            procedural,
            metavar_spans,
            provider,
            ..
        } = self;
        let runtime = procedural;
        let timeout = runtime.timeout;
        let proc_crate = &mut runtime.crates[krate as usize];
        if let Some(failed) = &proc_crate.failed {
            return Err(failed.clone());
        }
        let Some(path) = proc_crate.host_path.clone() else {
            return Err(format!(
                "cannot start host of procedural macro crate `{}`: no --proc-macro-host names one",
                proc_crate.name
            ));
        };
        if proc_crate.host.is_none() {
            match provider.start(&path, &proc_crate.interface.identity, timeout) {
                Ok(host) => proc_crate.host = Some(host),
                Err(failure) => {
                    let message = failure.message(&proc_crate.name, &path);
                    proc_crate.failed = Some(message.clone());
                    return Err(message);
                }
            }
        }
        let state = c.pa8.as_deref().expect("expansion state");
        let mut errors = Vec::new();
        let mut server = Callbacks {
            k: &c.krate,
            state,
            macro_edition: proc_crate.interface.edition,
            spans: &mut runtime.spans,
            metavar_spans,
            errors: &mut errors,
        };
        let host = proc_crate.host.as_mut().expect("a started host");
        let outcome = host.run(request, timeout, &mut server);
        let outcome = match outcome {
            Ok(outcome) => outcome,
            Err(failure) => {
                let message = failure.message(&proc_crate.name, &path);
                proc_crate.host = None;
                proc_crate.failed = Some(message.clone());
                return Err(message);
            }
        };
        if let Some(error) = errors.into_iter().next() {
            return Err(error);
        }
        match outcome {
            Outcome::Output(stream)
                if !handles_within(&stream, runtime.spans.len(), runtime.captures.len()) =>
            {
                let why = "its output names a span or fragment it was not given".to_owned();
                let message = Failure::Protocol(why).message(&proc_crate.name, &path);
                proc_crate.host = None;
                proc_crate.failed = Some(message.clone());
                Err(message)
            }
            Outcome::Output(stream) => Ok(tokens::from_wire(&stream)),
            Outcome::Panic(Some(message)) => Err(format!("proc macro panicked: {message}")),
            Outcome::Panic(None) => Err("proc macro panicked".into()),
        }
    }

    /// The invocation's input stream.
    fn procedural_input(&mut self, p: &Pending) -> Vec<TT> {
        let file = p.ctx.file;
        let source = &self.c.krate.files[file as usize];
        let Kind::Macro { capture, .. } = source.ast.node(p.node).kind else {
            unreachable!("an invocation is a macro node");
        };
        let capture = source.ast.capture(capture);
        let forest = &capture.forest;
        let range = forest.children(0);
        let close = forest.node(0).span.hi - 1;
        let state = self.c.pa8.as_deref().expect("expansion state");
        let mut input = Input {
            forest,
            text: &source.text,
            file,
            units: &self.c.krate.files,
            state,
            runtime: &mut self.procedural,
            inners: Vec::new(),
        };
        input.siblings(range.start, range.end, close)
    }

    /// Spells `output` into an image appended to the invocation's unit, as
    /// the tokens of expansion `id`; with `append`, after the tokens and
    /// fragment references already prepared for installation (the outputs
    /// of a derive list follow its item).
    pub(super) fn spell_output(
        &mut self,
        p: &Pending,
        id: u32,
        output: &[TT],
        append: bool,
    ) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let mut toks = std::mem::take(&mut self.toks);
        let mut image = std::mem::take(&mut self.image);
        let mut origins = std::mem::take(&mut self.origins);
        let mut refs = std::mem::take(&mut self.opaque_refs);
        if !append {
            toks.clear();
            refs.clear();
        }
        let refs_before = refs.len();
        image.clear();
        origins.clear();
        let Session { c, procedural, .. } = self;
        let state = c.pa8.as_deref_mut().expect("expansion state");
        let text = &c.krate.files[file as usize].text;
        let call = procedural.spans[CALL_SITE as usize];
        let called_as = state.mark_at(call.file, call.lo).unwrap_or_default();
        let called = state.edition_at(&c.krate, call.file, call.lo);
        let mac = state.invocations[id as usize].mac;
        let edition = match state.macros[mac as usize].kind {
            MacroKind::Procedural { krate, .. } => {
                procedural.crates[krate as usize].interface.edition
            }
            _ => called,
        };
        let mut speller = Speller {
            text,
            base: text.len() as u32 + 1,
            image: &mut image,
            kinds: Vec::new(),
            origins: &mut origins,
            refs: &mut refs,
            opaques: &state.files[file as usize].opaques,
            runtime: procedural,
            def_site: Vec::new(),
            apart: Vec::new(),
            own: Vec::new(),
            spelled: Vec::new(),
            kept: false,
            called_as,
            expansion: id + 1,
            bad: None,
        };
        speller.trees(output);
        let kinds = std::mem::take(&mut speller.kinds);
        let def_site = std::mem::take(&mut speller.def_site);
        let apart = std::mem::take(&mut speller.apart);
        let own = std::mem::take(&mut speller.own);
        let spelled = std::mem::take(&mut speller.spelled);
        let bad = speller.bad.take();
        if let Some(bad) = bad {
            self.toks = toks;
            self.image = image;
            self.origins = origins;
            self.opaque_refs = refs;
            let call = self.c.krate.files[file as usize].ast.node(p.node).span;
            let message = format!("procedural macro output does not parse: {bad}");
            return Err(self.expansion_error(id, file, call.lo, message.into()));
        }
        let text = &mut c.krate.files[file as usize].text;
        text.push('\n');
        text.push_str(&image);
        let mut own_idx = 0;
        for (span, kind) in kinds {
            let mut tok = classify(text, span, kind);
            while own_idx < own.len() && own[own_idx].0 < span.lo {
                own_idx += 1;
            }
            // Tokens created by an older-edition procedural macro (such as
            // edition 2015 `serde_derive` emitting `macro_rules! try`) keep
            // their macro crate's keyword rules even in a newer-edition caller.
            if own.get(own_idx).is_some_and(|&(lo, _)| lo == span.lo)
                && tok.kw.is_some_and(|kw| !kw.reserved_in(edition))
            {
                tok.kw = None;
            }
            toks.push(tok);
        }
        let info = &mut state.files[file as usize];
        info.origins.extend_from_slice(&origins);
        info.opaques.extend_from_slice(&refs[refs_before..]);
        info.def_site.extend_from_slice(&def_site);
        info.apart.extend_from_slice(&apart);
        info.note_made(own, edition);
        info.spelled.extend_from_slice(&spelled);
        self.toks = toks;
        self.image = image;
        self.origins = origins;
        self.opaque_refs = refs;
        Ok(())
    }
}

/// The physical source of `lo..hi` of unit `file`: through each origin
/// record a token covers whole, to the record's whole source (a
/// desugared documentation comment's tokens are its comment).
pub(super) fn resolve(
    infos: &[crate::expand::FileInfo],
    mut file: u32,
    mut lo: u32,
    mut hi: u32,
) -> Located {
    loop {
        let info = &infos[file as usize];
        if lo < info.src_len || (lo == hi && lo == info.src_len) {
            return Located {
                file,
                lo,
                hi: hi.clamp(lo, info.src_len.max(lo)),
            };
        }
        let at = info.origins.partition_point(|o| o.lo <= lo);
        let Some(origin) = at.checked_sub(1).map(|at| &info.origins[at]) else {
            let end = info.src_len;
            return Located {
                file,
                lo: end,
                hi: end,
            };
        };
        if hi > origin.hi + 1 || lo > origin.hi {
            // A range across records into one unit: from where its first
            // record maps to where its last record maps (a desugared
            // documentation comment's group is its comment).
            let last = info.origins.partition_point(|o| o.lo < hi);
            let last = &info.origins[last - 1];
            if lo <= origin.hi && hi - 1 <= last.hi && last.file == origin.file {
                let (a, _) = through(origin, lo, origin.hi.max(lo));
                let (_, b) = through(last, lo.max(last.lo), hi.min(last.hi).max(last.lo));
                if a <= b {
                    (file, lo, hi) = (origin.file, a, b);
                    continue;
                }
            }
            // Otherwise its ends, each on its own.
            let (first, a) = physical(infos, file, lo);
            let (last, b) = physical(infos, file, hi.max(lo + 1) - 1);
            let hi = if first == last && b >= a { b + 1 } else { a };
            return Located {
                file: first,
                lo: a,
                hi,
            };
        }
        let (new_lo, new_hi) = through(origin, lo, hi);
        file = origin.file;
        lo = new_lo;
        hi = new_hi;
    }
}

/// The span handle record of rustc span `at`.
fn rec_of(state: &State, at: SpanAt) -> SpanRec {
    let written = match at.hygiene {
        _ if at.context == 0 => None,
        Hygiene::Of(file, lo) => state.mark_at(file, lo).and_then(|mark| mark.1),
        Hygiene::Written(file, lo) => Some((file, lo)),
    };
    SpanRec {
        file: at.file,
        lo: at.lo,
        hi: at.hi,
        context: at.context,
        written,
    }
}

/// Splits operator span `span` into character `i` of `len` when it spans
/// exactly the operator (rustc's `from_internal`).
fn split_span(spans: &mut Vec<SpanRec>, span: u32, i: usize, len: usize) -> u32 {
    let rec = spans[span as usize];
    if (rec.hi - rec.lo) as usize != len {
        return span;
    }
    let lo = rec.lo + i as u32;
    spans.push(SpanRec {
        lo,
        hi: lo + 1,
        ..rec
    });
    spans.len() as u32 - 1
}

/// The conversion of an invocation's argument trees.
pub(super) struct Input<'a> {
    pub(super) forest: &'a Forest,
    pub(super) text: &'a str,
    pub(super) file: u32,
    pub(super) units: &'a [crate::names::SourceFile],
    pub(super) state: &'a State,
    pub(super) runtime: &'a mut Runtime,
    /// Scratch for the fragments inside a substituted fragment.
    pub(super) inners: Vec<Inner>,
}

impl Input<'_> {
    pub(super) fn span(&mut self, lo: u32, hi: u32) -> u32 {
        self.runtime.spans.push(SpanRec {
            file: self.file,
            lo,
            hi,
            context: INHERIT,
            written: None,
        });
        self.runtime.spans.len() as u32 - 1
    }

    /// rustc's spacing of a token ending at `hi` before the token at
    /// `next` (`None` for a closing delimiter at `next_lo`).
    fn spacing(&self, hi: u32, next_lo: u32, next_op: bool) -> Spacing {
        if hi < next_lo {
            Spacing::Alone
        } else if next_op {
            Spacing::Joint
        } else {
            Spacing::JointHidden
        }
    }

    /// The trees of siblings `start..end`, closed at `close`.
    pub(super) fn siblings(&mut self, start: u32, end: u32, close: u32) -> Vec<TT> {
        let mut out = Vec::new();
        let mut at = start;
        while at < end {
            let node = *self.forest.node(at);
            let next = node.after;
            let (next_lo, next_op) = if next < end {
                let n = self.forest.node(next);
                let op = matches!(n.kind, NodeKind::Token(kind) if tokens::is_op(kind));
                (n.span.lo, op)
            } else {
                (close, false)
            };
            let mut spacing = self.spacing(node.span.hi, next_lo, next_op);
            // A token of an expansion image: its spacing is the one the
            // expansion that made it gave it (`stringify!`'s rule).
            let image = node.span.lo >= self.state.files[self.file as usize].src_len;
            let spacings = crate::expand::text::Spacings {
                units: self.units,
                infos: &self.state.files,
                file: self.file,
                inners: &[],
            };
            // A substituted identifier (rustc's `NtIdent`).
            let mut nt = false;
            match node.kind {
                NodeKind::Token(TokenKind::Opaque) => {}
                NodeKind::Group(delim) if image => {
                    let role = Role::Close(delim);
                    spacing = spacings.walk(node.span.hi - 1, node.span.hi, role).0;
                }
                _ if image => {
                    (spacing, nt) = spacings.walk(node.span.lo, node.span.hi, Role::Token);
                }
                _ => {}
            }
            match node.kind {
                NodeKind::Group(delim) => {
                    let children = self.forest.children(at);
                    let inner_close = node.span.hi - 1;
                    let (first_lo, first_op) = if children.start < children.end {
                        let n = self.forest.node(children.start);
                        let op = matches!(n.kind, NodeKind::Token(kind) if tokens::is_op(kind));
                        (n.span.lo, op)
                    } else {
                        (inner_close, false)
                    };
                    let open_spacing = if image {
                        spacings.walk(node.span.lo, node.span.lo + 1, Role::Open).0
                    } else {
                        self.spacing(node.span.lo + 1, first_lo, first_op)
                    };
                    let stream = self.siblings(children.start, children.end, inner_close);
                    let open = self.span(node.span.lo, node.span.lo + 1);
                    let close_span = self.span(inner_close, node.span.hi);
                    let entire = self.span(node.span.lo, node.span.hi);
                    self.move_group((open, close_span, entire), node.span.lo, inner_close);
                    out.push(TT::Group {
                        delim: match delim {
                            crate::tree::Delim::Paren => Delimiter::Parenthesis,
                            crate::tree::Delim::Bracket => Delimiter::Bracket,
                            crate::tree::Delim::Brace => Delimiter::Brace,
                        },
                        open,
                        close: close_span,
                        entire,
                        open_spacing,
                        close_spacing: spacing,
                        stream,
                        capture: None,
                    });
                }
                NodeKind::Token(TokenKind::Opaque) => {
                    let fragment = self.fragment(node.span.lo, node.span.hi, spacing);
                    out.push(fragment);
                }
                NodeKind::Token(kind) => {
                    let text = &self.text[node.span.range()];
                    if let Some(mut tok) = tokens::token_of(kind, text) {
                        if let Tok::Ident { nt: ident_nt, .. } = &mut tok {
                            *ident_nt = nt;
                        }
                        let span = self.span(node.span.lo, node.span.hi);
                        let (lo, hi) = (node.span.lo, node.span.hi);
                        self.move_token(span, kind);
                        let var = (kind == TokenKind::Lifetime)
                            .then(|| {
                                fragments::metavar_of(
                                    self.units,
                                    &self.state.files,
                                    self.file,
                                    lo,
                                    hi,
                                )
                            })
                            .flatten();
                        match var {
                            // A substituted lifetime: rustc's `NtLifetime`.
                            Some(var) if !var.fragment => {
                                let whole = self.site(var);
                                self.move_to(whole, (lo, hi), false, View::IdentToken);
                                let inner = TT::Token {
                                    tok,
                                    span,
                                    spacing: Spacing::Alone,
                                };
                                self.runtime.captures.push((lo, hi, true));
                                let capture = Some(self.runtime.captures.len() as u32 - 1);
                                out.push(TT::Group {
                                    delim: Delimiter::None,
                                    open: whole,
                                    close: whole,
                                    entire: whole,
                                    open_spacing: Spacing::Alone,
                                    close_spacing: spacing,
                                    stream: vec![inner],
                                    capture,
                                });
                            }
                            _ => out.push(TT::Token { tok, span, spacing }),
                        }
                    }
                }
            }
            at = next;
        }
        out
    }
}

impl Input<'_> {
    /// Gives span `span` of image token (or group, `group`) `lo..hi` the
    /// `$x` or `$t` its history gives it in rustc.
    fn move_to(&mut self, span: u32, (lo, hi): (u32, u32), group: bool, view: View) {
        let at = fragments::span_of(
            self.units,
            &self.state.files,
            (self.file, lo, hi),
            group,
            view,
        );
        if at.site {
            self.runtime.spans[span as usize] = rec_of(self.state, at);
        }
    }

    /// Gives image token `span` (of kind `kind`) the `$t` a `tt`
    /// substitution moved it to; an identifier or lifetime the span of the
    /// token its `$x` captured.
    fn move_token(&mut self, span: u32, kind: TokenKind) {
        let SpanRec { lo, hi, .. } = self.runtime.spans[span as usize];
        let ident = matches!(
            kind,
            TokenKind::Ident | TokenKind::RawIdent | TokenKind::Lifetime
        );
        self.move_to(
            span,
            (lo, hi),
            false,
            if ident { View::Ident } else { View::Token },
        );
    }

    /// Moves the spans of the image group opened at `lo` and closed at
    /// `close_lo` to its `$t`; its whole span keeps its open delimiter's
    /// context (rustc's `DelimSpan::from_pair`).
    pub(super) fn move_group(
        &mut self,
        (open, close, entire): (u32, u32, u32),
        lo: u32,
        close_lo: u32,
    ) {
        let (units, infos, file) = (self.units, &self.state.files, self.file);
        let first = fragments::span_of(units, infos, (file, lo, lo + 1), true, View::Token);
        if !first.site {
            return;
        }
        let last = fragments::span_of(
            units,
            infos,
            (file, close_lo, close_lo + 1),
            true,
            View::Token,
        );
        let first = rec_of(self.state, first);
        let spans = &mut self.runtime.spans;
        spans[open as usize] = first;
        spans[entire as usize] = first;
        spans[close as usize] = first.resolved_as(rec_of(self.state, last));
    }

    /// Moves the image spans of fragment trees `trees` to their `$t`s;
    /// a substituted fragment's or lifetime's group already has its own.
    pub(super) fn move_trees(&mut self, trees: &[TT]) {
        for tree in trees {
            match *tree {
                TT::Token { span, ref tok, .. } => {
                    let kind = match tok {
                        Tok::Ident { .. } => TokenKind::Ident,
                        Tok::Lifetime { .. } => TokenKind::Lifetime,
                        _ => TokenKind::Opaque,
                    };
                    self.move_token(span, kind);
                }
                TT::Group {
                    delim,
                    open,
                    close,
                    entire,
                    ref stream,
                    ..
                } => {
                    if delim != Delimiter::None {
                        let spans = &self.runtime.spans;
                        let (lo, close_lo) = (spans[open as usize].lo, spans[close as usize].lo);
                        self.move_group((open, close, entire), lo, close_lo);
                    }
                    self.move_trees(stream);
                }
            }
        }
    }

    /// The span of metavariable `var`'s `$x` in its transcriber.
    fn site(&mut self, var: MetaVar) -> u32 {
        self.runtime.spans.push(SpanRec {
            file: var.unit,
            lo: var.site.lo,
            hi: var.site.hi,
            context: var.context,
            written: None,
        });
        self.runtime.spans.len() as u32 - 1
    }

    /// The trees of unit text `lo..hi`, already lexed by its own edition's
    /// rules: each token keeps the spacing its origins give it, and each
    /// fragment substituted inside is an invisible group of its own. The
    /// spans are still the text's ([`Input::move_trees`] moves them).
    pub(super) fn range(&mut self, lo: u32, hi: u32) -> Vec<TT> {
        let text = &self.text[lo as usize..hi as usize];
        let file = self.file;
        let spans = &mut self.runtime.spans;
        let mut stream = tokens::lex(
            text,
            &mut |a, b| {
                spans.push(SpanRec {
                    file,
                    lo: lo + a as u32,
                    hi: lo + b as u32,
                    context: INHERIT,
                    written: None,
                });
                spans.len() as u32 - 1
            },
            tokens::Reading {
                split_prefixes: true,
                transcribed: lo >= self.state.files[file as usize].src_len,
            },
        )
        .unwrap_or_default();
        self.respace(&mut stream);
        let mut inners = std::mem::take(&mut self.inners);
        fragments::inner_fragments(self.units, &self.state.files, file, (lo, hi), &mut inners);
        if !inners.is_empty() {
            stream = self.nest(stream, &inners);
        }
        self.inners = inners;
        stream
    }

    /// The substituted fragment at image `lo..hi`: an invisible group
    /// delimited by its metavariable. Its tokens keep the spacing their
    /// own origins give them, and the fragments substituted inside it
    /// stay groups of their own.
    fn fragment(&mut self, lo: u32, hi: u32, close_spacing: Spacing) -> TT {
        let file = self.file;
        let stream = self.range(lo, hi);
        self.move_trees(&stream);
        let whole = match fragments::metavar_of(self.units, &self.state.files, file, lo, hi) {
            Some(var) => {
                let whole = self.site(var);
                self.move_to(whole, (lo, hi), true, View::Token);
                whole
            }
            None => self.span(lo, hi),
        };
        self.runtime.captures.push((lo, hi, false));
        TT::Group {
            delim: Delimiter::None,
            open: whole,
            close: whole,
            entire: whole,
            open_spacing: Spacing::Alone,
            close_spacing,
            stream,
            capture: Some(self.runtime.captures.len() as u32 - 1),
        }
    }

    /// The spacing of each token of a fragment's copy, read through its
    /// origins as an image token's is.
    fn respace(&self, trees: &mut [TT]) {
        let spacings = crate::expand::text::Spacings {
            units: self.units,
            infos: &self.state.files,
            file: self.file,
            inners: &[],
        };
        let spans = &self.runtime.spans;
        for tree in trees {
            match tree {
                TT::Token { tok, span, spacing } => {
                    let rec = spans[*span as usize];
                    let nt;
                    (*spacing, nt) = spacings.walk(rec.lo, rec.hi, Role::Token);
                    if let Tok::Ident { nt: ident_nt, .. } = tok {
                        *ident_nt = nt;
                    }
                }
                TT::Group {
                    delim,
                    open,
                    close,
                    open_spacing,
                    close_spacing,
                    stream,
                    ..
                } => {
                    let (open, close) = (spans[*open as usize], spans[*close as usize]);
                    let role = Role::Close(match delim {
                        Delimiter::Parenthesis => crate::tree::Delim::Paren,
                        Delimiter::Bracket => crate::tree::Delim::Bracket,
                        _ => crate::tree::Delim::Brace,
                    });
                    *open_spacing = spacings.walk(open.lo, open.lo + 1, Role::Open).0;
                    *close_spacing = spacings.walk(close.lo, close.hi, role).0;
                    self.respace(stream);
                }
            }
        }
    }

    /// The image range of tree `tree`.
    pub(super) fn extent(&self, tree: &TT) -> (u32, u32) {
        let span = match tree {
            TT::Token { span, .. } => *span,
            TT::Group { entire, .. } => *entire,
        };
        let rec = self.runtime.spans[span as usize];
        (rec.lo, rec.hi)
    }

    /// `trees` with the trees of each fragment of `inners` (sorted by
    /// start, outermost first) in its own invisible group.
    fn nest(&mut self, trees: Vec<TT>, inners: &[Inner]) -> Vec<TT> {
        let mut out = Vec::with_capacity(trees.len());
        let mut rest = trees.into_iter().peekable();
        let mut i = 0;
        loop {
            let next = rest.peek().map(|tree| self.extent(tree));
            if let Some(inner) = inners.get(i)
                && next.is_none_or(|(lo, _)| inner.lo <= lo)
            {
                let within = |(lo, hi): (u32, u32)| lo >= inner.lo && hi <= inner.hi;
                let nested = inners[i + 1..]
                    .iter()
                    .take_while(|other| within((other.lo, other.hi)))
                    .count();
                let mut held = Vec::new();
                while let Some(tree) = rest.next_if(|tree| within(self.extent(tree))) {
                    held.push(tree);
                }
                if !held.is_empty() || inner.lo == inner.hi {
                    let stream = self.nest(held, &inners[i + 1..i + 1 + nested]);
                    out.push(self.inner_group(inner, stream));
                } else {
                    out.extend(held);
                }
                i += 1 + nested;
                continue;
            }
            let Some(mut tree) = rest.next() else {
                break;
            };
            let (lo, hi) = self.extent(&tree);
            let inside = inners[i..]
                .iter()
                .take_while(|other| other.lo >= lo && other.hi <= hi)
                .count();
            if inside > 0
                && let TT::Group { stream, .. } = &mut tree
            {
                *stream = self.nest(std::mem::take(stream), &inners[i..i + inside]);
            }
            i += inside;
            out.push(tree);
        }
        out
    }

    /// The invisible group of inner fragment `inner` holding `stream`: a
    /// parsed fragment's keeps its copy, a lifetime's is `NtLifetime`'s.
    fn inner_group(&mut self, inner: &Inner, stream: Vec<TT>) -> TT {
        let whole = self.site(inner.var);
        let view = if inner.var.fragment {
            View::Token
        } else {
            View::IdentToken
        };
        self.move_to(whole, (inner.lo, inner.hi), inner.var.fragment, view);
        let copy = match inner.copy {
            Some((lo, hi)) => Some((lo, hi, false)),
            None => (!inner.var.fragment).then_some((inner.lo, inner.hi, true)),
        };
        let capture = copy.map(|copy| {
            self.runtime.captures.push(copy);
            self.runtime.captures.len() as u32 - 1
        });
        TT::Group {
            delim: Delimiter::None,
            open: whole,
            close: whole,
            entire: whole,
            open_spacing: Spacing::Alone,
            close_spacing: Spacing::Alone,
            stream,
            capture,
        }
    }
}

/// The spelling of an entry's output.
struct Speller<'a> {
    text: &'a str,
    base: u32,
    image: &'a mut String,
    kinds: Vec<(Span, TokenKind)>,
    origins: &'a mut Vec<OriginRec>,
    refs: &'a mut Vec<OpaqueRef>,
    opaques: &'a [OpaqueRef],
    runtime: &'a Runtime,
    /// The offsets of the tokens spelled with def-site hygiene.
    def_site: Vec<u32>,
    /// The tokens for [`crate::expand::FileInfo::apart`].
    apart: Vec<(u32, u32, (u32, u32))>,
    /// The tokens spelled with the spans of the entry's own sites.
    own: Vec<(u32, u32)>,
    /// Each spelled token's offset, spacing and `NtIdent` (or
    /// `NtLifetime`) mark.
    spelled: Vec<(u32, Spacing, bool)>,
    /// Spelling a substituted lifetime's group returned unrebuilt.
    kept: bool,
    /// The hygiene of call-site spans away from the call site: the call's
    /// ([`State::mark_at`]).
    called_as: (u32, Option<(u32, u32)>),
    /// The hygiene of the expansion's own sites.
    expansion: u32,
    /// The first token that spells nothing the lexer reads back.
    bad: Option<String>,
}

impl Speller<'_> {
    fn trees(&mut self, trees: &[TT]) {
        for tt in trees {
            match tt {
                TT::Token { tok, span, spacing } => {
                    let text = tokens::spelling(tok);
                    let Some(kind) = token_kind(tok, &text) else {
                        self.bad
                            .get_or_insert_with(|| format!("`{text}` is not a token"));
                        continue;
                    };
                    let line = matches!(tok, Tok::Doc { block: false, .. });
                    let nt = self.kept || matches!(tok, Tok::Ident { nt: true, .. });
                    self.token(&text, kind, *span, (*spacing, nt), line);
                }
                TT::Group {
                    delim: Delimiter::None,
                    stream,
                    capture,
                    close_spacing,
                    ..
                } => match capture.map(|at| (at, self.runtime.captures[at as usize].2)) {
                    // A substituted lifetime returned unrebuilt stays one.
                    Some((_, true)) => {
                        let kept = std::mem::replace(&mut self.kept, true);
                        self.trees(stream);
                        self.kept = kept;
                    }
                    Some((capture, false)) => self.fragment(capture, *close_spacing),
                    None => self.trees(stream),
                },
                TT::Group {
                    delim,
                    open,
                    close,
                    open_spacing,
                    close_spacing,
                    stream,
                    ..
                } => {
                    use crate::lexer::Punct;
                    let (o, c, po, pc) = match delim {
                        Delimiter::Parenthesis => ("(", ")", Punct::OpenParen, Punct::CloseParen),
                        Delimiter::Bracket => ("[", "]", Punct::OpenBracket, Punct::CloseBracket),
                        _ => ("{", "}", Punct::OpenBrace, Punct::CloseBrace),
                    };
                    self.token(
                        o,
                        TokenKind::Punct(po),
                        *open,
                        (*open_spacing, false),
                        false,
                    );
                    self.trees(stream);
                    self.token(
                        c,
                        TokenKind::Punct(pc),
                        *close,
                        (*close_spacing, false),
                        false,
                    );
                }
            }
        }
    }

    fn token(
        &mut self,
        text: &str,
        kind: TokenKind,
        span: u32,
        (spacing, nt): (Spacing, bool),
        line: bool,
    ) {
        let lo = self.base + self.image.len() as u32;
        self.image.push_str(text);
        let hi = self.base + self.image.len() as u32;
        // Tokens stay apart in the text, which is lexed again when a
        // capture of it is; their spacing is recorded instead.
        self.image.push(if line { '\n' } else { ' ' });
        self.spelled.push((lo, spacing, nt));
        self.kinds.push((Span { lo, hi }, kind));
        let rec = self.runtime.spans[span as usize];
        if rec.context != INHERIT && rec.context & OPAQUE != 0 {
            self.def_site.push(lo);
        }
        if rec.context == CALL || rec.context & !OPAQUE == self.expansion {
            self.own.push((lo, hi));
        }
        let (context, written) = match rec.context {
            INHERIT => (INHERIT, None),
            CALL if rec == self.runtime.spans[CALL_SITE as usize] => (INHERIT, None),
            CALL => self.called_as,
            context => (context & !OPAQUE, rec.written),
        };
        if let Some(place) = written
            && place != (rec.file, rec.lo)
        {
            self.apart.push((lo, hi, place));
        }
        self.origins.push(OriginRec {
            lo,
            hi,
            file: rec.file,
            src_lo: rec.lo,
            src_hi: rec.hi.max(rec.lo + 1),
            context,
        });
    }

    /// A substituted fragment the host returned whole.
    fn fragment(&mut self, capture: u32, spacing: Spacing) {
        let (src_lo, src_hi, _) = self.runtime.captures[capture as usize];
        let lo = self.base + self.image.len() as u32;
        self.image
            .push_str(&self.text[src_lo as usize..src_hi as usize]);
        let hi = self.base + self.image.len() as u32;
        self.image.push(' ');
        let _ = spacing;
        self.kinds.push((Span { lo, hi }, TokenKind::Opaque));
        let at = self.opaques.partition_point(|r| r.lo < src_lo);
        if let Some(found) = self.opaques.get(at).filter(|r| r.lo == src_lo) {
            self.refs.push(OpaqueRef { lo, ..*found });
            nested_refs(self.opaques, (src_lo, src_hi), lo, self.refs);
        }
        let file = self.runtime.spans[CALL_SITE as usize].file;
        self.origins.push(OriginRec {
            lo,
            hi,
            file,
            src_lo,
            src_hi,
            context: INHERIT,
        });
    }
}

/// The lexer's kind of a token spelled `text`.
fn token_kind(tok: &Tok, text: &str) -> Option<TokenKind> {
    match tok {
        // The `$crate` a `macro_rules!` body wrote into the input. Its span
        // says whose crate it is.
        Tok::Ident {
            sym, raw: false, ..
        } if &**sym == "$crate" => Some(TokenKind::Ident),
        // A host builds identifiers through the `IDENT` callback, but its
        // output is checked again: a misbehaving host's word is not a token.
        Tok::Ident { sym, raw, .. } | Tok::Lifetime { sym, raw } => {
            let raw_ok =
                !raw || crate::lexer::keyword(sym.as_bytes()).is_none_or(|kw| kw.can_be_raw());
            if !crate::lexer::is_identifier(sym) || !raw_ok {
                return None;
            }
            Some(match (tok, raw) {
                (Tok::Ident { .. }, true) => TokenKind::RawIdent,
                (Tok::Ident { .. }, false) => TokenKind::Ident,
                (_, true) => TokenKind::RawLifetime,
                (_, false) => TokenKind::Lifetime,
            })
        }
        Tok::Doc { inner, block, .. } => Some(match (inner, block) {
            (false, false) => TokenKind::OuterLineDoc,
            (true, false) => TokenKind::InnerLineDoc,
            (false, true) => TokenKind::OuterBlockDoc,
            (true, true) => TokenKind::InnerBlockDoc,
        }),
        Tok::Op(_) | Tok::Lit { .. } => {
            let mut lexer = Lexer::at(text, 0);
            let token = lexer.next()?.ok()?;
            (token.span.hi as usize == text.len() && lexer.next().is_none()).then_some(token.kind)
        }
    }
}

/// The compilation's answers to one expansion's callbacks.
struct Callbacks<'a> {
    k: &'a Crate,
    state: &'a State,
    /// The macro crate's edition: that of the spans the expansion makes.
    macro_edition: crate::edition::Edition,
    spans: &'a mut Vec<SpanRec>,
    /// rustc's metavariable span table (`fragments::Recorder`).
    metavar_spans: &'a crate::names::FxMap<[u32; 4], [u32; 4]>,
    /// Errors the expansion reported (a `from_str` that does not lex, an
    /// error diagnostic).
    errors: &'a mut Vec<String>,
}

/// The spacing rustc's lexer gives the token at `lo..hi` of unit `file`:
/// what follows its physical source (whitespace, a comment or the end:
/// `Alone`; an operator: `Joint`; anything else: `JointHidden`).
pub(in crate::expand) fn source_spacing(
    units: &[crate::names::SourceFile],
    infos: &[crate::expand::FileInfo],
    file: u32,
    lo: u32,
    hi: u32,
) -> Spacing {
    let source = resolve(infos, file, lo, hi);
    physical_spacing(units, infos, source.file, source.hi)
}

/// The spacing of a token of unit `unit`'s own source that ends at `hi`.
pub(in crate::expand) fn physical_spacing(
    units: &[crate::names::SourceFile],
    infos: &[crate::expand::FileInfo],
    unit: u32,
    hi: u32,
) -> Spacing {
    let text = &units[unit as usize].text;
    let len = infos[unit as usize].src_len as usize;
    let at = hi as usize;
    let rest = text.get(at..len.min(text.len())).unwrap_or("");
    let next = rest.chars().next();
    if next.is_none_or(char::is_whitespace) || rest.starts_with("//") || rest.starts_with("/*") {
        return Spacing::Alone;
    }
    match Lexer::at(text, at).next() {
        Some(Ok(token)) if tokens::is_op(token.kind) => Spacing::Joint,
        _ => Spacing::JointHidden,
    }
}

/// The source range of `lo..hi`, a range within `origin`'s copy: a copy
/// of the same length maps byte for byte, and a token the record covers
/// whole maps to the record's whole source.
pub(in crate::expand) fn through(origin: &OriginRec, lo: u32, hi: u32) -> (u32, u32) {
    let len = origin.src_hi - origin.src_lo;
    let own = origin.hi - origin.lo;
    let (from, to) = (lo - origin.lo, hi.min(origin.hi) - origin.lo);
    if own == len {
        (origin.src_lo + from, origin.src_lo + to)
    } else if from == 0 && to >= own {
        (origin.src_lo, origin.src_hi)
    } else {
        let at = origin.src_lo + from.min(len.saturating_sub(1));
        (at, (at + (to - from)).min(origin.src_hi))
    }
}

/// A span's physical source: unit and byte range.
#[derive(Clone, Copy)]
pub(super) struct Located {
    pub file: u32,
    pub lo: u32,
    pub hi: u32,
}

impl Callbacks<'_> {
    fn rec(&self, span: u32) -> io::Result<SpanRec> {
        self.spans
            .get(span as usize)
            .copied()
            .ok_or_else(|| invalid("unknown span"))
    }

    fn read_span(&self, request: &mut Reader) -> io::Result<SpanRec> {
        let span = request.word()?;
        self.rec(span)
    }

    fn push(&mut self, rec: SpanRec) -> u32 {
        self.spans.push(rec);
        self.spans.len() as u32 - 1
    }

    fn located(&self, rec: SpanRec) -> Located {
        resolve(&self.state.files, rec.file, rec.lo, rec.hi)
    }

    /// rustc's `Span::edition` of span handle `span`: the macro crate's
    /// for the sites the expansion made, else that of the unit holding the
    /// span's syntax.
    fn edition(&self, span: u32) -> crate::edition::Edition {
        match self.spans.get(span as usize) {
            Some(&rec) if span > DEF_SITE => self.state.edition_at(self.k, rec.file, rec.lo),
            _ => self.macro_edition,
        }
    }

    fn context(&self, rec: SpanRec) -> u32 {
        match rec.context {
            INHERIT => syntax_context(&self.state.files, rec.file, rec.lo),
            CALL => {
                let call = self.spans[CALL_SITE as usize];
                syntax_context(&self.state.files, call.file, call.lo)
            }
            context => context,
        }
    }

    /// rustc's syntax context of `rec`: a call-site span's is the
    /// expansion's transparent mark ([`CALL`]).
    fn ctxt(&self, rec: SpanRec) -> u32 {
        match rec.context {
            CALL => CALL,
            _ => self.context(rec),
        }
    }

    /// `rec` with [`Callbacks::ctxt`] for its context, for another range
    /// to resolve as.
    fn hygiene(&self, rec: SpanRec) -> SpanRec {
        let (context, written) = match rec.context {
            INHERIT => self.state.mark_at(rec.file, rec.lo).unwrap_or_default(),
            context @ (0 | CALL) => (context, None),
            context => (context, rec.written.or(Some((rec.file, rec.lo)))),
        };
        SpanRec {
            context,
            written,
            ..rec
        }
    }

    /// The call site of the expansion whose mark ends context `ctxt`
    /// (rustc's `outer_expn_data().call_site`), or `None` at the root.
    fn call_site_of(&self, ctxt: u32) -> Option<SpanRec> {
        let inv = match ctxt {
            0 => return None,
            CALL => {
                let call = self.spans[CALL_SITE as usize];
                return Some(SpanRec {
                    context: INHERIT,
                    ..call
                });
            }
            ctxt => self
                .state
                .invocations
                .get(((ctxt & !OPAQUE) - 1) as usize)?,
        };
        Some(SpanRec {
            file: inv.file,
            lo: inv.original.lo,
            hi: inv.original.hi,
            context: INHERIT,
            written: None,
        })
    }

    /// rustc's `Span::source_callsite`: the call site of the outermost
    /// expansion that made `rec`, or `rec` itself.
    fn source_callsite(&self, mut rec: SpanRec) -> SpanRec {
        for _ in 0..self.state.invocations.len() + 1 {
            match self.call_site_of(self.ctxt(rec)) {
                Some(call) => rec = call,
                None => break,
            }
        }
        rec
    }

    /// The metavariable span rustc's table records for `rec` (its
    /// `$x`), with that span's context.
    fn metavar_span(&self, rec: SpanRec) -> Option<(SpanRec, u32)> {
        let at = self.located(rec);
        let found = self
            .metavar_spans
            .get(&[at.file, at.lo, at.hi, self.ctxt(rec)])?;
        let [file, lo, hi, context] = *found;
        Some((
            SpanRec {
                file,
                lo,
                hi,
                context,
                written: None,
            },
            context,
        ))
    }

    /// rustc's `Span::to` of spans `a` and `b` of one file: the range
    /// enclosing both when their contexts agree, directly or through a
    /// metavariable span of either; otherwise the span the macro
    /// produced (`b` when `a` comes from the call site), or `a`.
    fn to(&mut self, a: u32, b: u32) -> u32 {
        let (ra, rb) = (self.spans[a as usize], self.spans[b as usize]);
        let (ca, cb) = (self.ctxt(ra), self.ctxt(rb));
        let pair = if ca == cb {
            Some((ra, rb))
        } else {
            match (self.metavar_span(ra), self.metavar_span(rb)) {
                (None, None) => None,
                (Some((ma, c)), None) => (c == cb).then_some((ma, rb)),
                (None, Some((mb, c))) => (ca == c).then_some((ra, mb)),
                (Some((ma, c)), Some((mb, d))) => {
                    if ca == d {
                        Some((ra, mb))
                    } else if c == cb {
                        Some((ma, rb))
                    } else {
                        (c == d).then_some((ma, mb))
                    }
                }
            }
        };
        let Some((from, to)) = pair else {
            let callsite = ca == 0 || ca == self.ctxt(self.source_callsite(rb));
            return if callsite { b } else { a };
        };
        let (x, y) = (self.located(from), self.located(to));
        let (lo, hi) = if x.file == y.file {
            (x.lo.min(y.lo), x.hi.max(y.hi))
        } else {
            (x.lo, x.hi)
        };
        self.at(from, x.file, lo, hi)
    }

    /// A physical range with `rec`'s hygiene.
    fn at(&mut self, rec: SpanRec, file: u32, lo: u32, hi: u32) -> u32 {
        let hygiene = self.hygiene(rec);
        let range = SpanRec {
            file,
            lo,
            hi,
            ..rec
        };
        self.push(range.resolved_as(hygiene))
    }

    fn source(&self, file: u32) -> &str {
        let len = self.state.files[file as usize].src_len as usize;
        let text = &self.k.files[file as usize].text;
        &text[..len.min(text.len())]
    }

    /// The 1-based line and column of `offset` of unit `file`.
    fn line_column(&self, file: u32, offset: u32) -> (usize, usize) {
        let text = self.source(file);
        let mut offset = (offset as usize).min(text.len());
        while !text.is_char_boundary(offset) {
            offset -= 1;
        }
        let before = &text[..offset];
        let line_start = before.rfind('\n').map_or(0, |at| at + 1);
        let line = before.bytes().filter(|&b| b == b'\n').count() + 1;
        (line, before[line_start..].chars().count() + 1)
    }

    fn lex_text(&mut self, text: &str, reply: &mut Writer) {
        // rustc lexes the text as a new source file: CRLF becomes LF, and a
        // BOM and a shebang line are skipped.
        let text = crate::source::normalize_crlf(text.to_owned());
        let text = &text[crate::lexer::content_start(&text)..];
        // Its tokens have call-site spans, of the macro crate's edition.
        let split = !self.macro_edition.at_least_2021();
        let reading = tokens::Reading {
            split_prefixes: split,
            transcribed: false,
        };
        let lexed = tokens::lex(text, &mut |_, _| CALL_SITE, reading);
        // The lexer reports a malformed literal and goes on.
        if !matches!(&lexed, Err(failure) if failure.reported)
            && let Some(message) = tokens::lexer_error(text)
        {
            self.errors
                .push(format!("{message} in text lexed by `from_str`"));
        }
        match lexed {
            Ok(trees) => {
                let spans = &mut *self.spans;
                let wire =
                    tokens::to_wire(&trees, &mut |span, i, len| split_span(spans, span, i, len));
                reply.flag(false);
                reply.stream(&wire);
            }
            Err(failure) => {
                let message = format!("{} in text lexed by `from_str`", failure.message);
                reply.flag(true);
                reply.text(&message);
                if failure.reported {
                    self.errors.push(message);
                }
            }
        }
    }

    fn lex_literal(&mut self, text: &str, reply: &mut Writer) {
        // rustc lexes the whole text as a new source file (CRLF becomes LF,
        // a BOM is dropped, a shebang is kept) and reports its lexer errors;
        // text that normalization shortened no longer spans one literal.
        let normal = crate::source::normalize_crlf(text.to_owned());
        let normal = normal.strip_prefix('\u{feff}').unwrap_or(&normal);
        if let Some(message) = tokens::lexer_error(normal) {
            self.errors
                .push(format!("{message} in text lexed by `Literal::from_str`"));
        }
        if normal.len() != text.len() {
            reply.flag(true);
            reply.text("not a literal");
            return;
        }
        let (minus, rest) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let mut lexer = Lexer::at(rest, 0);
        let token = lexer.next().and_then(Result::ok);
        let parts = token.filter(|t| t.span.hi as usize == rest.len() && lexer.next().is_none());
        let parts = parts.and_then(|t| tokens::literal_parts(t.kind, rest));
        match parts {
            Some((kind, symbol, suffix))
                if !minus || matches!(kind, LitKind::Integer | LitKind::Float) =>
            {
                let symbol = if minus {
                    format!("-{symbol}").into()
                } else {
                    symbol.into()
                };
                reply.flag(false);
                let tree = Tree::Literal(Literal {
                    kind,
                    symbol,
                    suffix: suffix.map(Into::into),
                    span: CALL_SITE,
                });
                reply.stream(&[Spaced {
                    tree,
                    marks: 0,
                    capture: None,
                }]);
            }
            _ => {
                reply.flag(true);
                reply.text("not a literal");
            }
        }
    }

    fn subspan(&mut self, request: &mut Reader) -> io::Result<Option<u32>> {
        let rec = self.read_span(request)?;
        // rustc's `span_subspan`: an included end and an excluded start
        // move by one, unless that overflows.
        let bound = |request: &mut Reader, end: bool| -> io::Result<Option<Option<u64>>> {
            Ok(match request.byte()? {
                0 => Some(
                    request
                        .size()?
                        .checked_add(usize::from(end))
                        .map(|n| n as u64),
                ),
                1 => Some(
                    request
                        .size()?
                        .checked_add(usize::from(!end))
                        .map(|n| n as u64),
                ),
                _ => None,
            })
        };
        let start = bound(request, false)?;
        let end = bound(request, true)?;
        let at = self.located(rec);
        let length = u64::from(at.hi - at.lo);
        let (Some(start), Some(end)) = (start.unwrap_or(Some(0)), end.unwrap_or(Some(length)))
        else {
            return Ok(None);
        };
        if start >= end || end > length {
            return Ok(None);
        }
        let (lo, hi) = (at.lo + start as u32, at.lo + end as u32);
        Ok(Some(self.at(rec, at.file, lo, hi)))
    }
}

impl Server for Callbacks<'_> {
    fn answer(
        &mut self,
        question: Question,
        request: &mut Reader,
        reply: &mut Writer,
    ) -> io::Result<()> {
        match question {
            Question::Lex => {
                let text = request.text()?;
                self.lex_text(&text, reply);
            }
            Question::Print => {
                let stream = request.stream()?;
                let trees = tokens::from_wire(&stream);
                reply.text(&super::print::tts_to_string(&trees, &|span| {
                    self.edition(span)
                }));
            }
            Question::LexLiteral => {
                let text = request.text()?;
                self.lex_literal(&text, reply);
            }
            Question::Identifier => {
                // rustc's `symbol_normalize_and_validate_ident`.
                let text = crate::names::nfc_normalized(&request.text()?).into_owned();
                let valid = crate::lexer::is_identifier(&text);
                reply.flag(!valid);
                if valid {
                    reply.text(&text);
                }
            }
            Question::Describe => {
                let rec = self.read_span(request)?;
                let at = self.located(rec);
                reply.text(&format!(
                    "#{} bytes({}..{})",
                    self.context(rec) & !OPAQUE,
                    at.lo,
                    at.hi
                ));
            }
            Question::Parent => {
                let rec = self.read_span(request)?;
                let parent = self.call_site_of(self.ctxt(rec));
                reply.optional_word(parent.map(|call| self.push(call)));
            }
            Question::Origin => {
                let span = request.word()?;
                let rec = self.rec(span)?;
                let source = self.source_callsite(rec);
                reply.word(if source == rec {
                    span
                } else {
                    self.push(source)
                });
            }
            Question::Bytes => {
                let at = self.located(self.read_span(request)?);
                reply.size(at.lo as usize);
                reply.size(at.hi as usize);
            }
            Question::Before | Question::After => {
                let rec = self.read_span(request)?;
                let at = self.located(rec);
                let offset = if question == Question::Before {
                    at.lo
                } else {
                    at.hi
                };
                let span = self.at(rec, at.file, offset, offset);
                reply.word(span);
            }
            Question::Line | Question::Column => {
                let at = self.located(self.read_span(request)?);
                // rustc's source map asserts here, and the macro fails.
                if !self.source(at.file).is_char_boundary(at.lo as usize) {
                    let why =
                        "proc macro panicked: a span's line and column fall inside a character";
                    self.errors.push(why.into());
                }
                let (line, column) = self.line_column(at.file, at.lo);
                reply.size(if question == Question::Line {
                    line
                } else {
                    column
                });
            }
            Question::File | Question::LocalFile => {
                let rec = self.read_span(request)?;
                let at = self.located(rec);
                let path = self.state.files[at.file as usize].path.clone();
                if question == Question::File {
                    reply.text(&path);
                } else {
                    reply.optional_text(Some(&path));
                }
            }
            Question::Join => {
                let (a, b) = (request.word()?, request.word()?);
                let (x, y) = (self.located(self.rec(a)?), self.located(self.rec(b)?));
                let joined = (x.file == y.file).then(|| self.to(a, b));
                reply.optional_word(joined);
            }
            Question::Part => {
                let span = self.subspan(request)?;
                reply.optional_word(span);
            }
            Question::Resolve => {
                let rec = self.read_span(request)?;
                let at = self.read_span(request)?;
                let span = self.push(rec.resolved_as(self.hygiene(at)));
                reply.word(span);
            }
            Question::Text => {
                let at = self.located(self.read_span(request)?);
                let text = self.source(at.file).get(at.lo as usize..at.hi as usize);
                reply.optional_text(text);
            }
        }
        Ok(())
    }

    fn remark(&mut self, remark: Remark, request: &mut Reader) -> io::Result<()> {
        match remark {
            Remark::Diagnostic => {
                let error = self.diagnostic(request, 0)?;
                self.errors.extend(error);
            }
            Remark::Variable => {
                request.text()?;
                request.optional_text()?;
            }
            Remark::File => {
                request.text()?;
            }
        }
        Ok(())
    }
}

impl Callbacks<'_> {
    /// Reads one diagnostic nested `depth` deep; an error's message.
    fn diagnostic(&mut self, request: &mut Reader, depth: u32) -> io::Result<Option<String>> {
        if depth > MAX_DEPTH {
            return Err(invalid("diagnostics nest too deeply"));
        }
        let level = request.byte()?;
        let message = request.text()?;
        for _ in 0..request.word()? {
            request.word()?;
        }
        for _ in 0..request.word()? {
            self.diagnostic(request, depth + 1)?;
        }
        Ok((level == 0).then_some(message))
    }
}
