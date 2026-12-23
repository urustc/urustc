//! Diagnostics, as the phases report them.
//!
//! Every phase reports through the functions here, which hand each message
//! to the thread's [`Sink`]. Without one they are single lines on standard
//! error: `ERROR: OFFSET: MESSAGE` for source errors and `ERROR: MESSAGE`
//! for input and output errors.

use std::cell::RefCell;
use std::fmt::{Arguments, Display};
use std::io::{self, Write};

/// A diagnosed error (lexical, input or output).
pub const EXIT_ERROR: u8 = 1;
/// A feature the compiler has yet to implement.
pub const EXIT_UNIMPLEMENTED: u8 = 86;

/// An offset of a source unit.
pub type Place = (u32, u32);

/// Where a driver takes the diagnostics of a compilation.
pub trait Sink {
    fn error(&mut self, at: Option<Place>, message: &str);
    fn warning(&mut self, lint: &'static str, at: Place, message: &str);
    /// A continuation line of the diagnostic reported last.
    fn note(&mut self, line: &str);
    /// The paths of the source units, those already learned among them.
    fn learn(&mut self, paths: &mut dyn ExactSizeIterator<Item = &str>);
    /// The diagnostic about to be reported at `at` is caused at `site`,
    /// if anywhere, in the root crate.
    fn locate(&mut self, at: Place, site: Option<Place>);
    /// The process ends with the diagnostics so far: closes them and says
    /// its exit status.
    fn close(&mut self) -> u8;
}

thread_local! {
    static SINK: RefCell<Option<Box<dyn Sink>>> = const { RefCell::new(None) };
}

/// Reports this thread's diagnostics to `sink`, or as lines without one.
/// Returns the sink they went to before.
pub fn install(sink: Option<Box<dyn Sink>>) -> Option<Box<dyn Sink>> {
    SINK.replace(sink)
}

/// Whether a sink wants to know where diagnostics are caused.
pub fn active() -> bool {
    SINK.with_borrow(Option::is_some)
}

/// Runs `told` with the thread's sink; without one, writes `line`.
fn report(told: impl FnOnce(&mut dyn Sink), line: Arguments<'_>) {
    SINK.with_borrow_mut(|sink| match sink {
        Some(sink) => told(&mut **sink),
        None => emit(line),
    });
}

/// Writes `line` to standard error at once: the stream is unbuffered, and
/// a formatted line would be several writes. A failure to write a
/// diagnostic cannot itself be reported.
fn emit(line: Arguments<'_>) {
    let mut text = line.to_string();
    text.push('\n');
    let _ = io::stderr().lock().write_all(text.as_bytes());
}

/// `ERROR: MESSAGE`.
pub fn error(message: impl Display) {
    report(
        |sink| sink.error(None, &message.to_string()),
        format_args!("ERROR: {message}"),
    );
}

/// `ERROR: file FILE: OFFSET: MESSAGE`: an error at a normalized offset
/// of a source unit.
pub fn error_in(file: u32, offset: u32, message: impl Display) {
    report(
        |sink| sink.error(Some((file, offset)), &message.to_string()),
        format_args!("ERROR: file {file}: {offset}: {message}"),
    );
}

/// `ERROR: OFFSET: MESSAGE`: an error of the root source's own views.
pub fn error_at(offset: u32, message: impl Display) {
    report(
        |sink| sink.error(Some((0, offset)), &message.to_string()),
        format_args!("ERROR: {offset}: {message}"),
    );
}

/// `warning[LINT]: file FILE: OFFSET: MESSAGE`: a lint at its warning
/// level.
pub fn warning_in(lint: &'static str, file: u32, offset: u32, message: impl Display) {
    report(
        |sink| sink.warning(lint, (file, offset), &message.to_string()),
        format_args!("warning[{lint}]: file {file}: {offset}: {message}"),
    );
}

/// A continuation line of the previous diagnostic, written as is.
pub fn note(line: impl Display) {
    report(|sink| sink.note(&line.to_string()), format_args!("{line}"));
}

/// Says which part of the language is not implemented yet.
pub fn unimplemented(what: impl Display) {
    let message = format_args!("{what} has yet to be implemented");
    report(
        |sink| sink.error(None, &message.to_string()),
        format_args!("urustc: {message}"),
    );
}

/// Ends the process where a client's demand met a provider's template
/// that says `what` is not implemented. The demand is too deep in typing
/// to return from.
pub fn give_up(what: impl Display) -> ! {
    unimplemented(what);
    exit(EXIT_UNIMPLEMENTED)
}

/// Ends the process with the diagnostics so far: `status`, or what the
/// sink says.
pub fn exit(status: u8) -> ! {
    let closed = SINK.with_borrow_mut(|sink| sink.as_mut().map(|sink| sink.close()));
    std::process::exit(i32::from(closed.unwrap_or(status)))
}

/// Tells the sink the paths of the source units.
pub fn learn(files: &[crate::expand::FileInfo]) {
    SINK.with_borrow_mut(|sink| {
        if let Some(sink) = sink {
            sink.learn(&mut files.iter().map(|file| file.path.as_str()));
        }
    });
}

/// Tells the sink the units and that the diagnostic about to be reported
/// at `at` is caused at `site`.
pub fn locate(files: &[crate::expand::FileInfo], at: Place, site: Option<Place>) {
    learn(files);
    SINK.with_borrow_mut(|sink| {
        if let Some(sink) = sink {
            sink.locate(at, site);
        }
    });
}

/// A source error at a normalized offset, ready to render. Phases keep
/// their own typed error kinds and convert to this at the view boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceError {
    pub offset: u32,
    pub message: &'static str,
}

impl SourceError {
    pub fn new(offset: u32, message: &'static str) -> SourceError {
        SourceError { offset, message }
    }
}

impl From<crate::lexer::LexError> for SourceError {
    fn from(error: crate::lexer::LexError) -> SourceError {
        SourceError::new(error.offset, error.kind.message())
    }
}

impl From<crate::literal::LiteralError> for SourceError {
    fn from(error: crate::literal::LiteralError) -> SourceError {
        SourceError::new(error.offset, error.kind.message())
    }
}
