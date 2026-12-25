//! The server half of the `proc_macro` bridge.
//!
//! A macro crate becomes a host by linking this crate, which serves its
//! entries to the compilations that start it. The streams a macro works on
//! live here. Only what a compilation alone knows (its spans, lexer and
//! printer) crosses the connection, as the module `wire` describes. The
//! module `reads` notes what macros read. The driver appends both to this
//! file.

#![feature(proc_macro_internals, proc_macro_diagnostic, panic_can_unwind)]
#![allow(internal_features, dead_code)]

extern crate proc_macro;

use std::io::{self, BufReader};
use std::ops::{Bound, Range};
use std::os::unix::net::UnixStream;
use std::panic;
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::{Mutex, PoisonError};

use proc_macro::bridge::client::Client;
use proc_macro::bridge::server::{SAME_THREAD, Server};
use proc_macro::bridge::{self, DelimSpan, Diagnostic, ExpnGlobals, TokenTree};
use proc_macro::{Delimiter, Level};

use wire::{LitKind, Message, Question, Reader, Remark, Spaced, Tree, Writer, marks};

/// The connection's writing end. A panic hook reports on it from any thread.
static OUTPUT: Mutex<Option<UnixStream>> = Mutex::new(None);

/// Whether a panic ends the process.
const ABORTS: bool = cfg!(panic = "abort");

/// Serves the macros in `entries` to the compilation whose socket the first
/// argument names, which hears what they read if there is a second one.
/// `identity` is that of the build, which the compilation compares with the
/// interface it read.
pub fn serve(entries: &[Client], identity: &str) -> ExitCode {
    let Some(path) = std::env::args_os().nth(1) else {
        eprintln!("a procedural macro host is started by the compiler");
        return ExitCode::FAILURE;
    };
    let served = UnixStream::connect(path).and_then(|connection| {
        *output() = Some(connection.try_clone()?);
        panic::set_hook(hook());
        let mut hello = Writer::new(Message::Hello);
        hello.word(wire::VERSION);
        hello.text(identity);
        send(hello)?;
        if std::env::args_os().len() > 2 {
            reads::watch();
        }
        requests(entries, &mut BufReader::new(connection))
    });
    match served {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => lost(error),
    }
}

/// Runs one entry after another until there are no more to run.
fn requests(entries: &[Client], input: &mut BufReader<UnixStream>) -> io::Result<()> {
    loop {
        let (message, mut request) = Reader::receive(input)?;
        match message {
            Message::Quit => return Ok(()),
            Message::Run => {}
            _ => return Err(wire::invalid("a compilation can only run an entry")),
        }
        let entry = entries.get(request.word()? as usize);
        let entry = entry.ok_or_else(|| wire::invalid("unknown entry"))?;
        // The byte of an attribute, the one kind of two inputs.
        let attribute = request.byte()? == 1;
        let server = Compilation {
            sites: ExpnGlobals {
                def_site: request.word()?,
                call_site: request.word()?,
                mixed_site: request.word()?,
            },
            input,
        };
        let item = Tokens(request.stream()?);
        // The client's own hook hides a panic it can catch. The one that
        // ends the process has to reach the hook of this file.
        let output = if attribute {
            let arguments = Tokens(request.stream()?);
            request.end()?;
            entry.run2(&SAME_THREAD, server, arguments, item, ABORTS)
        } else {
            request.end()?;
            entry.run1(&SAME_THREAD, server, item, ABORTS)
        };
        if let Some(message) = reads::message() {
            send(message)?;
        }
        send(match output {
            Ok(tokens) => {
                let mut reply = Writer::new(Message::Output);
                reply.stream(&tokens.0);
                reply
            }
            Err(panic) => panicked(panic.as_str(), true),
        })?;
    }
}

fn panicked(message: Option<&str>, goes_on: bool) -> Writer {
    let mut report = Writer::new(Message::Panicked);
    report.optional_text(message);
    report.flag(goes_on);
    report
}

/// The hook of the host. A panic that ends the process never returns to
/// [`requests`], so it is reported before the process aborts.
fn hook() -> Box<dyn Fn(&panic::PanicHookInfo<'_>) + Send + Sync> {
    let print = panic::take_hook();
    Box::new(move |info| {
        if ABORTS || !info.can_unwind() {
            // The compilation sees the exit if this does not reach it.
            _ = send(panicked(info.payload_as_str(), false));
        } else {
            print(info);
        }
    })
}

fn output() -> std::sync::MutexGuard<'static, Option<UnixStream>> {
    OUTPUT.lock().unwrap_or_else(PoisonError::into_inner)
}

fn send(message: Writer) -> io::Result<()> {
    match &mut *output() {
        Some(connection) => message.send(connection),
        None => Err(io::ErrorKind::NotConnected.into()),
    }
}

/// Ends the host. Nothing is left to serve without the compilation.
fn lost(error: io::Error) -> ! {
    if error.kind() != io::ErrorKind::UnexpectedEof {
        eprintln!("the procedural macro host lost its compilation: {error}");
    }
    std::process::exit(1)
}

/// A macro's stream: its clones and the groups taken out of it share their
/// trees until one of them changes.
#[derive(Clone, Default)]
struct Tokens(wire::Stream);

impl Tokens {
    /// Appends `tree` as a macro states it. It has none of the marks that a
    /// tree of the compilation has.
    fn push(&mut self, tree: TokenTree<Tokens, u32, Rc<str>>) {
        let trees = Rc::make_mut(&mut self.0);
        let mut push = |tree, marks| {
            trees.push(Spaced {
                tree,
                marks,
                capture: None,
            });
        };
        let tree = match tree {
            TokenTree::Group(group) => Tree::Group {
                delimiter: match group.delimiter {
                    Delimiter::Parenthesis => wire::Delimiter::Parenthesis,
                    Delimiter::Brace => wire::Delimiter::Brace,
                    Delimiter::Bracket => wire::Delimiter::Bracket,
                    Delimiter::None => wire::Delimiter::None,
                },
                open: group.span.open,
                close: group.span.close,
                entire: group.span.entire,
                stream: group.stream.unwrap_or_default().0,
            },
            TokenTree::Punct(punct) => Tree::Punct {
                ch: punct.ch,
                joint: punct.joint,
                span: punct.span,
            },
            TokenTree::Ident(ident) => Tree::Ident {
                sym: ident.sym,
                raw: ident.is_raw,
                span: ident.span,
            },
            TokenTree::Literal(literal) => {
                let mut literal = to_wire(literal);
                // A negative number is two tokens.
                let number = matches!(literal.kind, LitKind::Integer | LitKind::Float);
                let digits = literal.symbol.strip_prefix('-').filter(|_| number);
                if let Some(digits) = digits.map(Rc::from) {
                    let minus = Tree::Punct {
                        ch: b'-',
                        joint: false,
                        span: literal.span,
                    };
                    push(minus, marks::JOINT);
                    literal.symbol = digits;
                }
                Tree::Literal(literal)
            }
        };
        push(tree, 0);
    }
}

/// The tree a macro sees.
fn from_wire(tree: Tree) -> TokenTree<Tokens, u32, Rc<str>> {
    match tree {
        Tree::Group {
            delimiter,
            open,
            close,
            entire,
            stream,
        } => TokenTree::Group(bridge::Group {
            delimiter: match delimiter {
                wire::Delimiter::Parenthesis => Delimiter::Parenthesis,
                wire::Delimiter::Brace => Delimiter::Brace,
                wire::Delimiter::Bracket => Delimiter::Bracket,
                wire::Delimiter::None => Delimiter::None,
            },
            stream: Some(Tokens(stream)),
            span: DelimSpan {
                open,
                close,
                entire,
            },
        }),
        Tree::Punct { ch, joint, span } => TokenTree::Punct(bridge::Punct { ch, joint, span }),
        Tree::Ident { sym, raw, span } => TokenTree::Ident(bridge::Ident {
            sym,
            is_raw: raw,
            span,
        }),
        Tree::Literal(literal) => TokenTree::Literal(literal_from_wire(literal)),
    }
}

fn literal_from_wire(literal: wire::Literal) -> bridge::Literal<u32, Rc<str>> {
    bridge::Literal {
        kind: match literal.kind {
            LitKind::Byte => bridge::LitKind::Byte,
            LitKind::Char => bridge::LitKind::Char,
            LitKind::Integer => bridge::LitKind::Integer,
            LitKind::Float => bridge::LitKind::Float,
            LitKind::Str => bridge::LitKind::Str,
            LitKind::ByteStr => bridge::LitKind::ByteStr,
            LitKind::CStr => bridge::LitKind::CStr,
            LitKind::StrRaw(hashes) => bridge::LitKind::StrRaw(hashes),
            LitKind::ByteStrRaw(hashes) => bridge::LitKind::ByteStrRaw(hashes),
            LitKind::CStrRaw(hashes) => bridge::LitKind::CStrRaw(hashes),
            LitKind::Err => bridge::LitKind::ErrWithGuar,
        },
        symbol: literal.symbol,
        suffix: literal.suffix,
        span: literal.span,
    }
}

fn to_wire(literal: bridge::Literal<u32, Rc<str>>) -> wire::Literal {
    wire::Literal {
        kind: match literal.kind {
            bridge::LitKind::Byte => LitKind::Byte,
            bridge::LitKind::Char => LitKind::Char,
            bridge::LitKind::Integer => LitKind::Integer,
            bridge::LitKind::Float => LitKind::Float,
            bridge::LitKind::Str => LitKind::Str,
            bridge::LitKind::ByteStr => LitKind::ByteStr,
            bridge::LitKind::CStr => LitKind::CStr,
            bridge::LitKind::StrRaw(hashes) => LitKind::StrRaw(hashes),
            bridge::LitKind::ByteStrRaw(hashes) => LitKind::ByteStrRaw(hashes),
            bridge::LitKind::CStrRaw(hashes) => LitKind::CStrRaw(hashes),
            bridge::LitKind::ErrWithGuar => LitKind::Err,
        },
        symbol: literal.symbol,
        suffix: literal.suffix,
        span: literal.span,
    }
}

/// The compilation as one run of an entry sees it.
struct Compilation<'a> {
    input: &'a mut BufReader<UnixStream>,
    sites: ExpnGlobals<u32>,
}

impl Compilation<'_> {
    /// Asks `question`: `state` writes its operands and `read` takes the
    /// answer.
    fn ask<T>(
        &mut self,
        question: Question,
        state: impl FnOnce(&mut Writer),
        read: impl FnOnce(&mut Reader) -> io::Result<T>,
    ) -> T {
        let mut request = Writer::new(Message::Ask);
        request.byte(question as u8);
        state(&mut request);
        let answer = send(request).and_then(|()| {
            let (message, mut answer) = Reader::receive(self.input)?;
            if !matches!(message, Message::Answer) {
                return Err(wire::invalid("a question has another answer"));
            }
            let value = read(&mut answer)?;
            answer.end()?;
            Ok(value)
        });
        answer.unwrap_or_else(|error| lost(error))
    }

    /// Asks `question` about one span.
    fn of<T>(
        &mut self,
        question: Question,
        span: u32,
        read: impl FnOnce(&mut Reader) -> io::Result<T>,
    ) -> T {
        self.ask(question, |request| request.word(span), read)
    }

    fn remark(&mut self, remark: Remark, state: impl FnOnce(&mut Writer)) {
        let mut message = Writer::new(Message::Remark);
        message.byte(remark as u8);
        state(&mut message);
        send(message).unwrap_or_else(|error| lost(error));
    }
}

fn diagnostic(message: &mut Writer, diagnostic: &Diagnostic<u32>) {
    message.byte(match diagnostic.level {
        Level::Error => 0,
        Level::Warning => 1,
        Level::Note => 2,
        _ => 3,
    });
    message.text(&diagnostic.message);
    message.size(diagnostic.spans.len());
    for &span in &diagnostic.spans {
        message.word(span);
    }
    message.size(diagnostic.children.len());
    for child in &diagnostic.children {
        self::diagnostic(message, child);
    }
}

fn bound(request: &mut Writer, bound: Bound<usize>) {
    match bound {
        Bound::Included(at) => {
            request.byte(0);
            request.size(at);
        }
        Bound::Excluded(at) => {
            request.byte(1);
            request.size(at);
        }
        Bound::Unbounded => request.byte(2),
    }
}

impl Server for Compilation<'_> {
    type TokenStream = Tokens;
    type Span = u32;
    type Symbol = Rc<str>;

    fn globals(&mut self) -> ExpnGlobals<u32> {
        self.sites.clone()
    }

    fn intern_symbol(text: &str) -> Rc<str> {
        text.into()
    }

    fn with_symbol_string(symbol: &Rc<str>, f: impl FnOnce(&str)) {
        f(symbol);
    }

    /// No option of the compiler sets a variable for macros alone.
    fn injected_env_var(&mut self, _: &str) -> Option<String> {
        None
    }

    fn track_env_var(&mut self, var: &str, value: Option<&str>) {
        self.remark(Remark::Variable, |message| {
            message.text(var);
            message.optional_text(value);
        });
    }

    fn track_path(&mut self, path: &str) {
        self.remark(Remark::File, |message| message.text(path));
    }

    fn literal_from_str(&mut self, text: &str) -> Result<bridge::Literal<u32, Rc<str>>, String> {
        self.ask(
            Question::LexLiteral,
            |request| request.text(text),
            |answer| {
                if answer.flag()? {
                    return answer.text().map(Err);
                }
                match Rc::unwrap_or_clone(answer.stream()?).pop() {
                    Some(Spaced {
                        tree: Tree::Literal(literal),
                        ..
                    }) => Ok(Ok(literal_from_wire(literal))),
                    _ => Err(wire::invalid("the answer is not a literal")),
                }
            },
        )
    }

    fn emit_diagnostic(&mut self, diagnostic: Diagnostic<u32>) {
        self.remark(Remark::Diagnostic, |message| {
            self::diagnostic(message, &diagnostic);
        });
    }

    fn ts_drop(&mut self, stream: Tokens) {
        drop(stream);
    }

    fn ts_clone(&mut self, stream: &Tokens) -> Tokens {
        stream.clone()
    }

    fn ts_is_empty(&mut self, stream: &Tokens) -> bool {
        stream.0.is_empty()
    }

    /// Nothing is expanded before the macro returns.
    fn ts_expand_expr(&mut self, _: &Tokens) -> Result<Tokens, ()> {
        Err(())
    }

    fn ts_from_str(&mut self, text: &str) -> Result<Tokens, String> {
        self.ask(
            Question::Lex,
            |request| request.text(text),
            |answer| {
                Ok(match answer.flag()? {
                    true => Err(answer.text()?),
                    false => Ok(Tokens(answer.stream()?)),
                })
            },
        )
    }

    fn ts_to_string(&mut self, stream: &Tokens) -> String {
        self.ask(
            Question::Print,
            |request| request.stream(&stream.0),
            |answer| answer.text(),
        )
    }

    fn ts_from_token_tree(&mut self, tree: TokenTree<Tokens, u32, Rc<str>>) -> Tokens {
        let mut stream = Tokens::default();
        stream.push(tree);
        stream
    }

    fn ts_concat_trees(
        &mut self,
        base: Option<Tokens>,
        trees: Vec<TokenTree<Tokens, u32, Rc<str>>>,
    ) -> Tokens {
        let mut stream = base.unwrap_or_default();
        for tree in trees {
            stream.push(tree);
        }
        stream
    }

    fn ts_concat_streams(&mut self, base: Option<Tokens>, streams: Vec<Tokens>) -> Tokens {
        let mut parts = base.into_iter().chain(streams);
        // The first stream with a tree is extended where it is.
        let first = parts.find(|stream| !stream.0.is_empty());
        let mut stream = first.unwrap_or_default();
        for part in parts.filter(|part| !part.0.is_empty()) {
            let trees = Rc::make_mut(&mut stream.0);
            match Rc::try_unwrap(part.0) {
                Ok(mut own) => trees.append(&mut own),
                Err(shared) => trees.extend_from_slice(&shared),
            }
        }
        stream
    }

    fn ts_into_trees(&mut self, stream: Tokens) -> Vec<TokenTree<Tokens, u32, Rc<str>>> {
        let trees = Rc::unwrap_or_clone(stream.0);
        trees
            .into_iter()
            .map(|spaced| from_wire(spaced.tree))
            .collect()
    }

    fn span_debug(&mut self, span: u32) -> String {
        self.of(Question::Describe, span, |answer| answer.text())
    }

    fn span_parent(&mut self, span: u32) -> Option<u32> {
        self.of(Question::Parent, span, |answer| answer.optional_word())
    }

    fn span_source(&mut self, span: u32) -> u32 {
        self.of(Question::Origin, span, |answer| answer.word())
    }

    fn span_byte_range(&mut self, span: u32) -> Range<usize> {
        self.of(Question::Bytes, span, |answer| {
            Ok(answer.size()?..answer.size()?)
        })
    }

    fn span_start(&mut self, span: u32) -> u32 {
        self.of(Question::Before, span, |answer| answer.word())
    }

    fn span_end(&mut self, span: u32) -> u32 {
        self.of(Question::After, span, |answer| answer.word())
    }

    fn span_line(&mut self, span: u32) -> usize {
        self.of(Question::Line, span, |answer| answer.size())
    }

    fn span_column(&mut self, span: u32) -> usize {
        self.of(Question::Column, span, |answer| answer.size())
    }

    fn span_file(&mut self, span: u32) -> String {
        self.of(Question::File, span, |answer| answer.text())
    }

    fn span_local_file(&mut self, span: u32) -> Option<String> {
        self.of(Question::LocalFile, span, |answer| answer.optional_text())
    }

    fn span_join(&mut self, span: u32, other: u32) -> Option<u32> {
        self.ask(
            Question::Join,
            |request| {
                request.word(span);
                request.word(other);
            },
            |answer| answer.optional_word(),
        )
    }

    fn span_subspan(&mut self, span: u32, start: Bound<usize>, end: Bound<usize>) -> Option<u32> {
        self.ask(
            Question::Part,
            |request| {
                request.word(span);
                bound(request, start);
                bound(request, end);
            },
            |answer| answer.optional_word(),
        )
    }

    fn span_resolved_at(&mut self, span: u32, at: u32) -> u32 {
        self.ask(
            Question::Resolve,
            |request| {
                request.word(span);
                request.word(at);
            },
            |answer| answer.word(),
        )
    }

    fn span_source_text(&mut self, span: u32) -> Option<String> {
        self.of(Question::Text, span, |answer| answer.optional_text())
    }

    /// `quote!` keeps the spans of its tokens with the macro crate's
    /// metadata, which has no place for them.
    fn span_save_span(&mut self, _: u32) -> usize {
        panic!("a macro cannot save a span for `proc_macro::quote!`")
    }

    fn span_recover_proc_macro_span(&mut self, _: usize) -> u32 {
        panic!("`proc_macro::quote!` saved no span")
    }

    fn symbol_normalize_and_validate_ident(&mut self, text: &str) -> Result<Rc<str>, ()> {
        self.ask(
            Question::Identifier,
            |request| request.text(text),
            |answer| {
                Ok(match answer.flag()? {
                    true => Err(()),
                    false => Ok(answer.text()?.into()),
                })
            },
        )
    }
}
