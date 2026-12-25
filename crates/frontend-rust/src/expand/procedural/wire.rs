//! What a compilation and the host of a macro crate say to each other.
//!
//! They are two processes of one machine on a Unix socket. This file is
//! compiled into both, so it names nothing of either: the compiler has it as
//! a module, and the host's bridge server as another.
//!
//! The host connects and says [`Message::Hello`]. Each [`Message::Run`] of the
//! compilation then runs one entry, which the host closes with
//! [`Message::Output`] or [`Message::Panicked`]. Until then the host may
//! [`Message::Ask`] for what only the compilation knows (its spans, lexer and
//! printer) and wait for the [`Message::Answer`], or [`Message::Remark`] on
//! something that needs none. [`Message::Reads`] says what an entry read.
//!
//! A frame is its length, four bytes little-endian, and as many bytes: the
//! message and its fields. A number is a base-128 varint, a text its length
//! and its bytes, and a list its length and its elements.

use std::io::{self, Read, Write};
use std::rc::Rc;

/// Both ends state it: raised with any change of this file's format.
pub const VERSION: u32 = 2;
/// The longest frame, beyond any token stream a crate can hold.
const MAX_FRAME: usize = 1 << 30;
/// The deepest nesting of groups and of diagnostics: each is read and
/// written by recursion, and a host has an ordinary main thread.
pub const MAX_DEPTH: u32 = 4096;

pub fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_owned())
}

/// Declares an enum without fields that travels as one byte.
macro_rules! one_byte {
    ($(#[$doc:meta])* $name:ident: $what:literal { $($(#[$about:meta])* $case:ident,)+ }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
        #[repr(u8)]
        pub enum $name {
            $($(#[$about])* $case,)+
        }

        impl $name {
            const ALL: &'static [$name] = &[$($name::$case),+];

            pub fn from_byte(byte: u8) -> io::Result<$name> {
                let found = $name::ALL.get(usize::from(byte)).copied();
                found.ok_or_else(|| invalid(concat!("unknown ", $what)))
            }
        }
    };
}

one_byte! {
    /// What a frame says.
    Message: "message" {
        /// Host: its [`VERSION`] and the identity of its build.
        Hello,
        /// Compilation: the entry to run, its kind, the spans of the
        /// definition, call and mixed sites, and its one or two inputs.
        Run,
        /// Host: a [`Question`] and its operands.
        Ask,
        /// Compilation: the answer to the last question.
        Answer,
        /// Host: a [`Remark`] and its operands.
        Remark,
        /// Host: what macros read that it has not told yet, each an
        /// [`Access`] and a name. Only for a compilation that asked for it.
        Reads,
        /// Host: the entry's output.
        Output,
        /// Host: the entry panicked, with the text of its payload if it is
        /// a string, and whether the host goes on. One that aborts says so
        /// before it does.
        Panicked,
        /// Compilation: there is no more to run.
        Quit,
    }
}

one_byte! {
    /// What only the compilation can say.
    Question: "question" {
        /// The tokens of a text.
        Lex,
        /// The one literal a text is.
        LexLiteral,
        /// The text of a stream.
        Print,
        /// An identifier normalized, if it is one.
        Identifier,
        /// A span's debugging text.
        Describe,
        /// The text a span covers.
        Text,
        /// The span of the invocation a span's tokens come from.
        Parent,
        /// The span a chain of expansions starts at.
        Origin,
        /// A span's first and last byte.
        Bytes,
        /// The empty span before a span, and after it.
        Before,
        After,
        /// The line and column a span starts at.
        Line,
        Column,
        /// The file a span is in, as shown and as it can be opened.
        File,
        LocalFile,
        /// The span from one to another, and a part of one.
        Join,
        Part,
        /// One span's place with another's hygiene.
        Resolve,
    }
}

one_byte! {
    /// What a macro says beside its output.
    Remark: "remark" {
        /// A diagnostic: its level, text, spans and children.
        Diagnostic,
        /// A variable of the environment it read, and its value.
        Variable,
        /// A file it read.
        File,
    }
}

one_byte! {
    /// How a macro read something that it did not tell of. A name is a path
    /// but for the first and the last.
    Access: "access" {
        /// A variable of the environment.
        Variable,
        /// What a file has, or a folder that was opened as one.
        File,
        /// The entries of a folder.
        Folder,
        /// What is there, if anything.
        Entry,
        /// The same of a link itself.
        Link,
        /// The path without links.
        Place,
        /// Something that cannot be compared later: what the macro does.
        Beyond,
    }
}

one_byte! {
    Delimiter: "delimiter" {
        Parenthesis,
        Brace,
        Bracket,
        None,
    }
}

/// What a literal is, a raw one with its number of `#`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LitKind {
    Byte,
    Char,
    Integer,
    Float,
    Str,
    ByteStr,
    CStr,
    StrRaw(u8),
    ByteStrRaw(u8),
    CStrRaw(u8),
    Err,
}

/// A literal: what is between its quotes, and its suffix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Literal {
    pub kind: LitKind,
    pub symbol: Rc<str>,
    pub suffix: Option<Rc<str>>,
    pub span: u32,
}

/// A token tree as `proc_macro` has it. A span is a number the compilation
/// gave out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tree {
    Group {
        delimiter: Delimiter,
        open: u32,
        close: u32,
        entire: u32,
        stream: Stream,
    },
    Punct {
        ch: u8,
        joint: bool,
        span: u32,
    },
    Ident {
        sym: Rc<str>,
        raw: bool,
        span: u32,
    },
    Literal(Literal),
}

/// What the compilation knows of a tree and `proc_macro` does not. The host
/// returns it with a tree the macro leaves as it is.
pub mod marks {
    /// Something follows without a space.
    pub const JOINT: u8 = 1;
    /// A group's first token follows its delimiter without a space; an
    /// identifier was substituted for a macro's variable.
    pub const OPEN: u8 = 1 << 1;
    /// The `#` of a documentation comment.
    pub const DOC: u8 = 1 << 2;
    /// That comment is a block.
    pub const BLOCK: u8 = 1 << 3;
    /// Every mark.
    pub(super) const ALL: u8 = (1 << 4) - 1;
}

/// A tree with its [`marks`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spaced {
    pub tree: Tree,
    pub marks: u8,
    /// The macro variable whose fragment a group without delimiters is.
    pub capture: Option<u32>,
}

/// Trees in order. A macro clones streams at every level it walks, so clones
/// share their trees.
pub type Stream = Rc<Vec<Spaced>>;

/// Whether every span in `stream` is below `spans` and every capture below
/// `captures`: a host can name only what it was given.
pub fn handles_within(stream: &[Spaced], spans: usize, captures: usize) -> bool {
    let known = |span: &u32| (*span as usize) < spans;
    stream.iter().all(|spaced| {
        spaced.capture.is_none_or(|c| (c as usize) < captures)
            && match &spaced.tree {
                Tree::Group {
                    open,
                    close,
                    entire,
                    stream,
                    ..
                } => {
                    [open, close, entire].into_iter().all(known)
                        && handles_within(stream, spans, captures)
                }
                Tree::Punct { span, .. } | Tree::Ident { span, .. } => known(span),
                Tree::Literal(literal) => known(&literal.span),
            }
    })
}

// A tree starts with a byte: its shape in the low two bits, its marks in the
// next four, then whether it has a capture, and one bit of the shape's own.
const PUNCT: u8 = 0;
const IDENT: u8 = 1;
const LITERAL: u8 = 2;
const GROUP: u8 = 3;
const MARKS: u32 = 2;
const CAPTURED: u8 = 1 << 6;
/// A joint punctuation character, a raw identifier, a suffixed literal.
const OWN: u8 = 1 << 7;

/// A frame to send.
pub struct Writer {
    bytes: Vec<u8>,
}

impl Writer {
    pub fn new(message: Message) -> Writer {
        Writer {
            bytes: vec![0, 0, 0, 0, message as u8],
        }
    }

    pub fn byte(&mut self, value: u8) {
        self.bytes.push(value);
    }

    pub fn flag(&mut self, value: bool) {
        self.byte(u8::from(value));
    }

    pub fn size(&mut self, value: usize) {
        let mut rest = value as u64;
        while rest >= 0x80 {
            self.byte(rest as u8 | 0x80);
            rest >>= 7;
        }
        self.byte(rest as u8);
    }

    pub fn word(&mut self, value: u32) {
        self.size(value as usize);
    }

    pub fn text(&mut self, value: &str) {
        self.size(value.len());
        self.bytes.extend_from_slice(value.as_bytes());
    }

    pub fn optional_text(&mut self, value: Option<&str>) {
        self.flag(value.is_some());
        if let Some(value) = value {
            self.text(value);
        }
    }

    pub fn optional_word(&mut self, value: Option<u32>) {
        self.flag(value.is_some());
        if let Some(value) = value {
            self.word(value);
        }
    }

    pub fn stream(&mut self, stream: &[Spaced]) {
        self.size(stream.len());
        for spaced in stream {
            let captured = if spaced.capture.is_some() {
                CAPTURED
            } else {
                0
            };
            self.tree(&spaced.tree, (spaced.marks << MARKS) | captured);
            if let Some(capture) = spaced.capture {
                self.word(capture);
            }
        }
    }

    fn tree(&mut self, tree: &Tree, head: u8) {
        let own = |set: bool| if set { OWN } else { 0 };
        match tree {
            Tree::Punct { ch, joint, span } => {
                self.byte(head | PUNCT | own(*joint));
                self.byte(*ch);
                self.word(*span);
            }
            Tree::Ident { sym, raw, span } => {
                self.byte(head | IDENT | own(*raw));
                self.text(sym);
                self.word(*span);
            }
            Tree::Literal(literal) => {
                self.byte(head | LITERAL | own(literal.suffix.is_some()));
                self.literal(literal);
            }
            Tree::Group {
                delimiter,
                open,
                close,
                entire,
                stream,
            } => {
                self.byte(head | GROUP);
                self.byte(*delimiter as u8);
                self.word(*open);
                self.word(*close);
                self.word(*entire);
                self.stream(stream);
            }
        }
    }

    /// The fields of a literal after its tree's first byte.
    fn literal(&mut self, literal: &Literal) {
        let (kind, hashes) = match literal.kind {
            LitKind::Byte => (0, None),
            LitKind::Char => (1, None),
            LitKind::Integer => (2, None),
            LitKind::Float => (3, None),
            LitKind::Str => (4, None),
            LitKind::ByteStr => (5, None),
            LitKind::CStr => (6, None),
            LitKind::StrRaw(hashes) => (7, Some(hashes)),
            LitKind::ByteStrRaw(hashes) => (8, Some(hashes)),
            LitKind::CStrRaw(hashes) => (9, Some(hashes)),
            LitKind::Err => (10, None),
        };
        self.byte(kind);
        if let Some(hashes) = hashes {
            self.byte(hashes);
        }
        self.text(&literal.symbol);
        if let Some(suffix) = &literal.suffix {
            self.text(suffix);
        }
        self.word(literal.span);
    }

    /// Sends the frame.
    pub fn send(mut self, out: &mut impl Write) -> io::Result<()> {
        let size = self.bytes.len() - 4;
        if size > MAX_FRAME {
            return Err(invalid("a message is too long"));
        }
        self.bytes[..4].copy_from_slice(&(size as u32).to_le_bytes());
        out.write_all(&self.bytes)?;
        out.flush()
    }
}

/// A frame received, read in order.
pub struct Reader {
    bytes: Vec<u8>,
    at: usize,
}

impl Reader {
    pub fn receive(input: &mut impl Read) -> io::Result<(Message, Reader)> {
        let mut size = [0; 4];
        input.read_exact(&mut size)?;
        let size = u32::from_le_bytes(size) as usize;
        if size > MAX_FRAME {
            return Err(invalid("a message is too long"));
        }
        let mut bytes = vec![0; size];
        input.read_exact(&mut bytes)?;
        let mut reader = Reader { bytes, at: 0 };
        let message = Message::from_byte(reader.byte()?)?;
        Ok((message, reader))
    }

    pub fn byte(&mut self) -> io::Result<u8> {
        let byte = self.bytes.get(self.at).copied();
        self.at += 1;
        byte.ok_or_else(|| invalid("a message ends early"))
    }

    pub fn flag(&mut self) -> io::Result<bool> {
        match self.byte()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(invalid("a flag is neither set nor clear")),
        }
    }

    pub fn size(&mut self) -> io::Result<usize> {
        let mut value = 0u64;
        for shift in (0..u64::BITS).step_by(7) {
            let byte = self.byte()?;
            let bits = u64::from(byte & 0x7f);
            if bits << shift >> shift != bits {
                break;
            }
            value |= bits << shift;
            if byte & 0x80 == 0 {
                return usize::try_from(value).map_err(|_| invalid("a number is too large"));
            }
        }
        Err(invalid("a number is too large"))
    }

    pub fn word(&mut self) -> io::Result<u32> {
        u32::try_from(self.size()?).map_err(|_| invalid("a number is too large"))
    }

    /// The length of a text or a list, of at least a byte for each element.
    fn length(&mut self) -> io::Result<usize> {
        let length = self.size()?;
        if length > self.bytes.len().saturating_sub(self.at) {
            return Err(invalid("a message ends early"));
        }
        Ok(length)
    }

    pub fn text(&mut self) -> io::Result<String> {
        let length = self.length()?;
        let bytes = &self.bytes[self.at..self.at + length];
        self.at += length;
        let text = std::str::from_utf8(bytes).map_err(|_| invalid("a text is not UTF-8"))?;
        Ok(text.to_owned())
    }

    pub fn optional_text(&mut self) -> io::Result<Option<String>> {
        match self.flag()? {
            true => self.text().map(Some),
            false => Ok(None),
        }
    }

    pub fn optional_word(&mut self) -> io::Result<Option<u32>> {
        match self.flag()? {
            true => self.word().map(Some),
            false => Ok(None),
        }
    }

    pub fn stream(&mut self) -> io::Result<Stream> {
        self.nested(0)
    }

    fn nested(&mut self, depth: u32) -> io::Result<Stream> {
        if depth > MAX_DEPTH {
            return Err(invalid("groups nest too deeply"));
        }
        let length = self.length()?;
        let mut stream = Vec::with_capacity(length);
        for _ in 0..length {
            let head = self.byte()?;
            let tree = self.tree(head, depth)?;
            let capture = match head & CAPTURED != 0 {
                true => Some(self.word()?),
                false => None,
            };
            stream.push(Spaced {
                tree,
                marks: head >> MARKS & marks::ALL,
                capture,
            });
        }
        Ok(Rc::new(stream))
    }

    fn tree(&mut self, head: u8, depth: u32) -> io::Result<Tree> {
        let own = head & OWN != 0;
        Ok(match head & 3 {
            PUNCT => {
                let ch = self.byte()?;
                // What `proc_macro::Punct` takes.
                if !b"=<>!~+-*/%^&|@.,;:#$?'".contains(&ch) {
                    return Err(invalid("a character is not punctuation"));
                }
                Tree::Punct {
                    ch,
                    joint: own,
                    span: self.word()?,
                }
            }
            IDENT => Tree::Ident {
                sym: self.text()?.into(),
                raw: own,
                span: self.word()?,
            },
            LITERAL => Tree::Literal(self.literal(own)?),
            _ => Tree::Group {
                delimiter: Delimiter::from_byte(self.byte()?)?,
                open: self.word()?,
                close: self.word()?,
                entire: self.word()?,
                stream: self.nested(depth + 1)?,
            },
        })
    }

    fn literal(&mut self, suffixed: bool) -> io::Result<Literal> {
        let kind = match self.byte()? {
            0 => LitKind::Byte,
            1 => LitKind::Char,
            2 => LitKind::Integer,
            3 => LitKind::Float,
            4 => LitKind::Str,
            5 => LitKind::ByteStr,
            6 => LitKind::CStr,
            7 => LitKind::StrRaw(self.byte()?),
            8 => LitKind::ByteStrRaw(self.byte()?),
            9 => LitKind::CStrRaw(self.byte()?),
            10 => LitKind::Err,
            _ => return Err(invalid("unknown literal")),
        };
        Ok(Literal {
            kind,
            symbol: self.text()?.into(),
            suffix: match suffixed {
                true => Some(self.text()?.into()),
                false => None,
            },
            span: self.word()?,
        })
    }

    /// The frame has no more than what was read.
    pub fn end(&self) -> io::Result<()> {
        match self.at == self.bytes.len() {
            true => Ok(()),
            false => Err(invalid("a message has more than its fields")),
        }
    }
}
