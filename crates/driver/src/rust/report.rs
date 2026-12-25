//! Diagnostics of a rustc command line: rustc's human, short and JSON
//! forms of what the compiler reports, each at its file, line and column,
//! and the summary that closes a failed compile.
//!
//! The report is the compiler thread's: the frontend's diagnostics come
//! here while one is open. A diagnostic is written when the next one
//! starts, for its notes follow it.

use std::cell::RefCell;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use super::files::{ANONYMOUS, Sources};
use super::hosted;
use super::options::Emit;
use super::render::{self, Diagnostic, Level, Span};
use super::reuse::record::{Event, Output};
use urc_frontend_rust::diagnostics::{self, EXIT_ERROR, Place, Sink};
use urc_frontend_rust::metadata::pack::hash;
use urc_frontend_rust::names::FxMap;

/// `--error-format`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Format {
    #[default]
    Human,
    Short,
    Json,
}

impl Format {
    pub fn parse(name: &str) -> Option<Format> {
        Some(match name {
            "human" => Format::Human,
            "short" => Format::Short,
            "json" => Format::Json,
            _ => return None,
        })
    }
}

/// How diagnostics are written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rendering {
    pub format: Format,
    /// `--color`: by default, on a terminal.
    pub color: Option<bool>,
    /// `--diagnostic-width`.
    pub width: Option<usize>,
    /// `--json=artifacts`.
    pub artifacts: bool,
    /// `--json=diagnostic-short`: the `rendered` field is the short form.
    pub json_short: bool,
    /// `--json=diagnostic-rendered-ansi`: it has terminal colors.
    pub json_color: bool,
}

#[derive(Default)]
struct Report {
    rendering: Rendering,
    sources: Option<Rc<Sources>>,
    /// Where the installed libraries' sources are, if anywhere.
    library: PathBuf,
    /// The requested path of each source unit seen so far.
    units: Vec<Box<str>>,
    /// Where the unit's crate caused the location reported last, when
    /// that is another crate's: `None` when it had no part in it.
    moved: Option<(Place, Option<Place>)>,
    texts: FxMap<Box<str>, Option<Rc<str>>>,
    pending: Option<Diagnostic>,
    errors: u32,
    warnings: u32,
    /// The error codes reported, once each.
    codes: Vec<&'static str>,
    /// What was written and which outputs, kept for a unit that may be used
    /// again ([`super::reuse`]).
    kept: Option<Vec<Event>>,
    /// How many warnings came before those.
    earlier: u32,
}

thread_local! {
    static REPORT: RefCell<Option<Report>> = const { RefCell::new(None) };
}

/// Runs `on` with the open report, if one is.
fn with<T>(on: impl FnOnce(&mut Report) -> T) -> Option<T> {
    REPORT.with_borrow_mut(|report| report.as_mut().map(on))
}

/// Opens the report of one command line.
pub fn open(rendering: Rendering) {
    REPORT.set(Some(Report {
        rendering,
        ..Report::default()
    }));
    diagnostics::install(Some(Box::new(Reporter)));
}

/// The unit whose sources the diagnostics are in.
pub fn compile(sources: &Rc<Sources>) {
    with(|report| {
        report.sources = Some(sources.clone());
        report.units.clear();
    });
}

/// The folder of the Rust sources that the installed libraries' paths are
/// in.
pub fn library(folder: PathBuf) {
    with(|report| report.library = folder);
}

/// Hands the frontend's diagnostics to the thread's report.
struct Reporter;

impl Sink for Reporter {
    fn error(&mut self, at: Option<Place>, message: &str) {
        with(|report| report.error(at, message.to_owned()));
    }

    fn warning(&mut self, lint: &'static str, at: Place, message: &str) {
        with(|report| {
            let span = report.span(at);
            report.start(Diagnostic {
                level: Level::Warning,
                code: Some(lint),
                message: message.to_owned(),
                span,
                notes: Vec::new(),
            });
        });
    }

    fn note(&mut self, line: &str) {
        with(|report| {
            let line = report.named(line.trim());
            if let Some(pending) = &mut report.pending {
                pending.notes.push(line);
            }
        });
    }

    fn learn(&mut self, paths: &mut dyn ExactSizeIterator<Item = &str>) {
        with(|report| {
            let known = report.units.len();
            report.units.extend(paths.skip(known).map(Box::from));
        });
    }

    fn locate(&mut self, at: Place, site: Option<Place>) {
        with(|report| report.moved = (Some(at) != site).then_some((at, site)));
    }

    fn close(&mut self) -> u8 {
        finish();
        EXIT_ERROR
    }
}

/// Reports an error at bytes `lo..hi` of the unit's root file.
pub fn error_in_root(code: &'static str, (lo, hi): (u32, u32), message: &str) {
    with(|report| {
        let path = report.root();
        let span = (report.text(&path)).map(|text| Span::new(&path, &text, lo, Some(hi)));
        report.start(Diagnostic {
            level: Level::Error,
            code: Some(code),
            message: message.to_owned(),
            span,
            notes: Vec::new(),
        });
    });
}

/// Reports a warning about the command line.
pub fn warn(message: &str) {
    with(|report| {
        report.start(Diagnostic {
            level: Level::Warning,
            code: None,
            message: message.to_owned(),
            span: None,
            notes: Vec::new(),
        });
    });
}

/// Reports an output written, when `--json=artifacts` asks.
pub fn artifact(path: &Path, emit: &str) {
    with(|report| {
        if report.rendering.artifacts {
            report.flush();
            write(&render::artifact(&path.display().to_string(), emit));
        }
    });
}

/// Starts to keep what is written, for the unit that is compiled next.
pub fn keep() {
    with(|report| {
        report.flush();
        report.kept = Some(Vec::new());
        report.earlier = report.warnings;
    });
}

/// Keeps output `path` of bytes `bytes`, in order with the messages.
pub fn output(path: &Path, emit: Emit, bytes: &[u8]) {
    with(|report| {
        if report.kept.is_some() {
            report.flush();
        }
        if let Some(kept) = &mut report.kept {
            kept.push(Event::Output(Output {
                path: path.to_owned(),
                emit,
                length: bytes.len() as u64,
                hash: hash(&[bytes]),
            }));
        }
    });
}

/// Ends [`keep`]: what was written, and how many warnings that is.
pub fn kept() -> Option<(Vec<Event>, u32)> {
    with(|report| {
        report.flush();
        Some((report.kept.take()?, report.warnings - report.earlier))
    })?
}

/// Writes messages that an earlier compilation of the unit wrote.
pub fn again(text: &str) {
    with(|report| {
        report.flush();
        write(text);
    });
}

/// Counts the warnings among messages written [`again`].
pub fn count(warnings: u32) {
    with(|report| report.warnings += warnings);
}

/// The options that decide how messages are drawn.
pub fn drawing() -> String {
    with(|report| {
        let rendering = &report.rendering;
        let color = (rendering.color).unwrap_or_else(|| std::io::stderr().is_terminal());
        format!("{rendering:?} {color}")
    })
    .unwrap_or_default()
}

/// Writes what is pending and the summary of a compile's errors and
/// warnings.
pub fn finish() {
    with(Report::finish);
}

/// Reports an error of the command line itself, which rustc closes with
/// no summary.
pub fn refuse(message: &str) {
    with(|report| {
        report.start(Diagnostic {
            level: Level::Error,
            code: None,
            message: message.to_owned(),
            span: None,
            notes: Vec::new(),
        });
        report.flush();
    });
}

fn write(text: &str) {
    // A failure to write a diagnostic cannot itself be reported.
    let _ = std::io::stderr().lock().write_all(text.as_bytes());
}

impl Report {
    fn error(&mut self, at: Option<(u32, u32)>, message: String) {
        // An error the unit's crate has no part in says where it is.
        let elsewhere = match self.moved {
            Some((from, None)) if Some(from) == at => {
                self.moved = None;
                let place = self.span(from).map(|span| format!("in {}", span.place()));
                self.moved = Some((from, None));
                place.filter(|_| from != (0, 0))
            }
            _ => None,
        };
        let span = at.and_then(|at| self.span(at));
        let code = render::code(&message, span.as_ref());
        if let Some(code) = code
            && !self.codes.contains(&code)
        {
            self.codes.push(code);
        }
        self.start(Diagnostic {
            level: Level::Error,
            code,
            message,
            span,
            notes: elsewhere.into_iter().collect(),
        });
    }

    fn start(&mut self, diagnostic: Diagnostic) {
        self.flush();
        match diagnostic.level {
            Level::Error => self.errors += 1,
            Level::Warning => self.warnings += 1,
            Level::Note => {}
        }
        self.pending = Some(diagnostic);
    }

    fn flush(&mut self) {
        if let Some(diagnostic) = self.pending.take() {
            self.write(&diagnostic);
        }
    }

    fn write(&mut self, diagnostic: &Diagnostic) {
        let rendering = &self.rendering;
        let text = match rendering.format {
            Format::Json => {
                let rendered = match rendering.json_short {
                    true => render::short(diagnostic),
                    false => render::human(diagnostic, rendering.json_color, rendering.width),
                };
                render::json(diagnostic, &rendered)
            }
            Format::Short => render::short(diagnostic),
            Format::Human => {
                let color = (rendering.color).unwrap_or_else(|| std::io::stderr().is_terminal());
                render::human(diagnostic, color, rendering.width)
            }
        };
        write(&text);
        if let Some(kept) = &mut self.kept {
            match kept.last_mut() {
                Some(Event::Text(before)) => before.push_str(&text),
                _ => kept.push(Event::Text(text)),
            }
        }
    }

    fn finish(&mut self) {
        self.flush();
        let plural = |n: u32| if n == 1 { "" } else { "s" };
        let emitted = format!("{} warning{} emitted", self.warnings, plural(self.warnings));
        let (level, message) = match (self.errors, self.warnings) {
            (0, 0) => return,
            (0, _) => (Level::Warning, emitted),
            (errors, warnings) => {
                let after = match warnings {
                    0 => String::new(),
                    _ => format!("; {emitted}"),
                };
                let plural = plural(errors);
                let message = format!("aborting due to {errors} previous error{plural}{after}");
                (Level::Error, message)
            }
        };
        let plain = |level, message| Diagnostic {
            level,
            code: None,
            message,
            span: None,
            notes: Vec::new(),
        };
        self.write(&plain(level, message));
        if self.rendering.format == Format::Short {
            return;
        }
        self.codes.sort_unstable();
        let explained = match self.codes.as_slice() {
            [] => return,
            [code] => {
                format!("For more information about this error, try `rustc --explain {code}`.")
            }
            [first, ..] => format!(
                "Some errors have detailed explanations: {}.\nFor more information about an error, try `rustc --explain {first}`.",
                self.codes.join(", ")
            ),
        };
        self.write(&plain(Level::Note, explained));
    }

    /// The span at `at`, an offset of a source unit, moved to where the
    /// unit's crate caused it.
    fn span(&mut self, at: (u32, u32)) -> Option<Span> {
        let (unit, offset) = match self.moved.take() {
            Some((from, Some(to))) if from == at => to,
            // What the whole crate causes is reported at its end.
            Some((from, None)) if from == at => {
                let path = self.root();
                let text = self.text(&path)?;
                return Some(Span::new(&path, &text, u32::MAX, None));
            }
            _ => at,
        };
        // A file that failed to parse is no unit yet: the one read last.
        let path = match self.units.get(unit as usize) {
            // A library's file is shown where it is, if it is here.
            Some(path) => match hosted::released(&self.library, Path::new(&**path)) {
                Some(found) if found.is_file() => normalized(&found),
                _ => path.clone(),
            },
            None => {
                let read = self.sources.as_ref().and_then(|s| s.last_read());
                read.map_or_else(|| self.root(), |path| normalized(&path))
            }
        };
        let text = self.text(&path)?;
        Some(Span::new(&path, &text, offset, None))
    }

    fn root(&self) -> Box<str> {
        match &self.sources {
            Some(sources) => normalized(&sources.root.path),
            None => ANONYMOUS.into(),
        }
    }

    /// The normalized text of the file at `path`.
    fn text(&mut self, path: &str) -> Option<Rc<str>> {
        if let Some(text) = self.texts.get(path) {
            return text.clone();
        }
        let root = self.sources.as_ref().map(|sources| &sources.root);
        let bytes = match root.filter(|root| normalized(&root.path).as_ref() == path) {
            Some(root) => root.read(),
            None => std::fs::read(path),
        };
        let text = (bytes.ok())
            .and_then(|bytes| urc_frontend_rust::source::normalize(bytes).ok())
            .map(Rc::from);
        self.texts.insert(path.into(), text.clone());
        text
    }

    /// `line` with each `file N: OFFSET` of a source unit as its path,
    /// line and column.
    fn named(&mut self, line: &str) -> String {
        let mut out = String::with_capacity(line.len());
        let mut rest = line;
        while let Some(at) = rest.find("file ") {
            let (before, tail) = rest.split_at(at);
            out.push_str(before);
            let digits = |text: &str| text.bytes().take_while(u8::is_ascii_digit).count();
            let tail = &tail["file ".len()..];
            let unit = digits(tail);
            let offset = (tail[unit..].strip_prefix(": ")).map_or(0, digits);
            let end = unit + 2 + offset;
            let place = match unit > 0 && offset > 0 {
                true => {
                    let numbers = (tail[..unit].parse(), tail[unit + 2..end].parse());
                    match numbers {
                        (Ok(unit), Ok(offset)) => self.span((unit, offset)),
                        _ => None,
                    }
                }
                false => None,
            };
            match place {
                Some(span) => {
                    out.push_str(&span.place());
                    rest = &tail[end..];
                }
                None => {
                    out.push_str("file ");
                    rest = tail;
                }
            }
        }
        out.push_str(rest);
        out
    }
}

fn normalized(path: &Path) -> Box<str> {
    urc_frontend_rust::expand::normalize_requested(path).into()
}
