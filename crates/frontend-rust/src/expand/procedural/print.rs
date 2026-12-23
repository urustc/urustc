//! `TokenStream::to_string`: rustc's token printer (`print_tts` of
//! `rustc_ast_pretty`) over its Oppen-style pretty printer (`pp.rs`), whose
//! line breaking at 78 columns is part of the text macros see.
use std::collections::VecDeque;

use super::tokens::{Spacing, TT, Tok, spelling};
use super::wire::Delimiter;
use crate::edition::Edition;

const SIZE_INFINITY: isize = 0xffff;
const MARGIN: isize = 78;
const MIN_SPACE: isize = 60;
const INDENT_UNIT: isize = 4;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Breaks {
    Consistent,
    Inconsistent,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct BreakToken {
    offset: isize,
    blank_space: isize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct BeginToken {
    offset: isize,
    breaks: Breaks,
}

#[derive(Clone, PartialEq, Eq)]
enum Token {
    String(String),
    Break(BreakToken),
    Begin(BeginToken),
    End,
}

const HARDBREAK: Token = Token::Break(BreakToken {
    offset: 0,
    blank_space: SIZE_INFINITY,
});

#[derive(Clone, Copy)]
enum PrintFrame {
    Fits,
    Broken { indent: usize, breaks: Breaks },
}

struct BufEntry {
    token: Token,
    size: isize,
}

/// The pretty printer: a ring buffer of tokens whose sizes are settled
/// as the scan advances, then printed with breaks where they do not fit.
struct Printer {
    out: String,
    space: isize,
    buf: VecDeque<BufEntry>,
    /// The ring index of `buf[0]`.
    offset: usize,
    left_total: isize,
    right_total: isize,
    scan_stack: VecDeque<usize>,
    print_stack: Vec<PrintFrame>,
    indent: usize,
    pending_indentation: isize,
    last_printed: Option<Token>,
}

impl Printer {
    fn new() -> Printer {
        Printer {
            out: String::new(),
            space: MARGIN,
            buf: VecDeque::new(),
            offset: 0,
            left_total: 0,
            right_total: 0,
            scan_stack: VecDeque::new(),
            print_stack: Vec::new(),
            indent: 0,
            pending_indentation: 0,
            last_printed: None,
        }
    }

    fn push(&mut self, entry: BufEntry) -> usize {
        let index = self.offset + self.buf.len();
        self.buf.push_back(entry);
        index
    }

    fn entry(&mut self, index: usize) -> &mut BufEntry {
        let at = index - self.offset;
        &mut self.buf[at]
    }

    fn last_token(&self) -> Option<&Token> {
        self.buf
            .back()
            .map(|e| &e.token)
            .or(self.last_printed.as_ref())
    }

    fn scan_eof(&mut self) {
        if !self.scan_stack.is_empty() {
            self.check_stack(0);
            self.advance_left();
        }
    }

    fn scan_begin(&mut self, token: BeginToken) {
        if self.scan_stack.is_empty() {
            self.left_total = 1;
            self.right_total = 1;
            self.buf.clear();
        }
        let size = -self.right_total;
        let right = self.push(BufEntry {
            token: Token::Begin(token),
            size,
        });
        self.scan_stack.push_back(right);
    }

    fn scan_end(&mut self) {
        if self.scan_stack.is_empty() {
            self.print_end();
        } else {
            let right = self.push(BufEntry {
                token: Token::End,
                size: -1,
            });
            self.scan_stack.push_back(right);
        }
    }

    fn scan_break(&mut self, token: BreakToken) {
        if self.scan_stack.is_empty() {
            self.left_total = 1;
            self.right_total = 1;
            self.buf.clear();
        } else {
            self.check_stack(0);
        }
        let size = -self.right_total;
        let right = self.push(BufEntry {
            token: Token::Break(token),
            size,
        });
        self.scan_stack.push_back(right);
        self.right_total += token.blank_space;
    }

    fn scan_string(&mut self, string: String) {
        if self.scan_stack.is_empty() {
            self.print_string(&string);
        } else {
            let len = string.len() as isize;
            self.push(BufEntry {
                token: Token::String(string),
                size: len,
            });
            self.right_total += len;
            self.check_stream();
        }
    }

    fn check_stream(&mut self) {
        while self.right_total - self.left_total > self.space {
            if self.scan_stack.front() == Some(&self.offset) {
                self.scan_stack.pop_front();
                if let Some(first) = self.buf.front_mut() {
                    first.size = SIZE_INFINITY;
                }
            }
            self.advance_left();
            if self.buf.is_empty() {
                break;
            }
        }
    }

    fn advance_left(&mut self) {
        while self.buf.front().is_some_and(|first| first.size >= 0) {
            let Some(left) = self.buf.pop_front() else {
                break;
            };
            self.offset += 1;
            match &left.token {
                Token::String(string) => {
                    self.left_total += string.len() as isize;
                    self.print_string(string);
                }
                Token::Break(token) => {
                    self.left_total += token.blank_space;
                    self.print_break(*token, left.size);
                }
                Token::Begin(token) => self.print_begin(*token, left.size),
                Token::End => self.print_end(),
            }
            self.last_printed = Some(left.token);
            if self.buf.is_empty() {
                break;
            }
        }
    }

    fn check_stack(&mut self, mut depth: usize) {
        while let Some(&index) = self.scan_stack.back() {
            let right_total = self.right_total;
            let entry = self.entry(index);
            match entry.token {
                Token::Begin(_) => {
                    if depth == 0 {
                        break;
                    }
                    entry.size += right_total;
                    self.scan_stack.pop_back();
                    depth -= 1;
                }
                Token::End => {
                    entry.size = 1;
                    self.scan_stack.pop_back();
                    depth += 1;
                }
                _ => {
                    entry.size += right_total;
                    self.scan_stack.pop_back();
                    if depth == 0 {
                        break;
                    }
                }
            }
        }
    }

    fn get_top(&self) -> PrintFrame {
        self.print_stack
            .last()
            .copied()
            .unwrap_or(PrintFrame::Broken {
                indent: 0,
                breaks: Breaks::Inconsistent,
            })
    }

    fn print_begin(&mut self, token: BeginToken, size: isize) {
        if size > self.space {
            self.print_stack.push(PrintFrame::Broken {
                indent: self.indent,
                breaks: token.breaks,
            });
            self.indent = (self.indent as isize + token.offset).max(0) as usize;
        } else {
            self.print_stack.push(PrintFrame::Fits);
        }
    }

    fn print_end(&mut self) {
        if let Some(PrintFrame::Broken { indent, .. }) = self.print_stack.pop() {
            self.indent = indent;
        }
    }

    fn print_break(&mut self, token: BreakToken, size: isize) {
        let fits = match self.get_top() {
            PrintFrame::Fits => true,
            PrintFrame::Broken {
                breaks: Breaks::Consistent,
                ..
            } => false,
            PrintFrame::Broken {
                breaks: Breaks::Inconsistent,
                ..
            } => size <= self.space,
        };
        if fits {
            self.pending_indentation += token.blank_space;
            self.space -= token.blank_space;
        } else {
            self.out.push('\n');
            let indent = self.indent as isize + token.offset;
            self.pending_indentation = indent;
            self.space = (MARGIN - indent).max(MIN_SPACE);
        }
    }

    fn print_string(&mut self, string: &str) {
        for _ in 0..self.pending_indentation.max(0) {
            self.out.push(' ');
        }
        self.pending_indentation = 0;
        self.out.push_str(string);
        self.space -= string.len() as isize;
    }

    fn ibox(&mut self, indent: isize) {
        self.scan_begin(BeginToken {
            offset: indent,
            breaks: Breaks::Inconsistent,
        });
    }

    fn cbox(&mut self, indent: isize) {
        self.scan_begin(BeginToken {
            offset: indent,
            breaks: Breaks::Consistent,
        });
    }

    fn end(&mut self) {
        self.scan_end();
    }

    fn break_offset(&mut self, n: isize, offset: isize) {
        self.scan_break(BreakToken {
            offset,
            blank_space: n,
        });
    }

    fn word(&mut self, text: String) {
        self.scan_string(text);
    }

    fn space(&mut self) {
        self.break_offset(1, 0);
    }

    fn hardbreak(&mut self) {
        self.break_offset(SIZE_INFINITY, 0);
    }

    fn is_beginning_of_line(&self) -> bool {
        match self.last_token() {
            Some(token) => *token == HARDBREAK,
            None => true,
        }
    }

    fn break_offset_if_not_bol(&mut self, n: isize, off: isize) {
        if !self.is_beginning_of_line() {
            self.break_offset(n, off);
        } else if off != 0
            && let Some(last) = self.buf.back_mut()
            && last.token == HARDBREAK
        {
            last.token = Token::Break(BreakToken {
                offset: off,
                blank_space: SIZE_INFINITY,
            });
        }
    }

    fn eof(mut self) -> String {
        self.scan_eof();
        self.out
    }
}

/// Whether an identifier is reserved in `edition` (rustc's
/// `Ident::is_reserved`: `async`, `await`, `dyn` and `try` from 2018,
/// `gen` from 2024).
pub(in crate::expand) fn reserved(sym: &str, edition: Edition) -> bool {
    match sym {
        "async" | "await" | "dyn" | "try" => return edition >= Edition::E2018,
        "gen" => return edition.at_least_2024(),
        _ => {}
    }
    matches!(
        sym,
        "_" | "$crate"
            | "as"
            | "break"
            | "const"
            | "continue"
            | "crate"
            | "else"
            | "enum"
            | "extern"
            | "false"
            | "fn"
            | "for"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "pub"
            | "ref"
            | "return"
            | "self"
            | "Self"
            | "static"
            | "struct"
            | "super"
            | "trait"
            | "true"
            | "type"
            | "unsafe"
            | "use"
            | "where"
            | "while"
            | "abstract"
            | "become"
            | "box"
            | "do"
            | "final"
            | "macro"
            | "override"
            | "priv"
            | "typeof"
            | "unsized"
            | "virtual"
            | "yield"
    )
}

/// The edition of the syntax a span handle names (rustc's
/// `Span::edition`).
pub type EditionOf<'a> = &'a dyn Fn(u32) -> Edition;

/// rustc's `space_between`: whether `Alone` spacing prints a space.
fn space_between(a: &TT, b: &TT, edition: EditionOf<'_>) -> bool {
    let op = |tt: &TT| match tt {
        TT::Token {
            tok: Tok::Op(text), ..
        } => Some(*text),
        _ => None,
    };
    let (left, right) = (op(a), op(b));
    match (a, b) {
        (
            TT::Token {
                tok: Tok::Doc { block: false, .. },
                ..
            },
            _,
        ) => false,
        _ if left == Some(".") && right.is_none() => false,
        (
            _,
            TT::Token {
                tok: Tok::Ident { .. },
                ..
            },
        ) if left == Some("$") => false,
        _ if left.is_none() && matches!(right, Some("," | ";" | ".")) => false,
        (
            TT::Token {
                tok:
                    Tok::Ident {
                        sym,
                        raw,
                        nt: false,
                    },
                span,
                ..
            },
            _,
        ) if right == Some("!") && (*raw || !reserved(sym, edition(*span))) => false,
        (
            TT::Token {
                tok:
                    Tok::Ident {
                        sym,
                        raw,
                        nt: false,
                    },
                span,
                ..
            },
            TT::Group {
                delim: Delimiter::Parenthesis,
                ..
            },
        ) if *raw
            || matches!(sym.as_str(), "fn" | "Self" | "pub")
            || !reserved(sym, edition(*span)) =>
        {
            false
        }
        (
            _,
            TT::Group {
                delim: Delimiter::Bracket,
                ..
            },
        ) if left == Some("#") => false,
        _ => true,
    }
}

fn idents_would_merge(a: &TT, b: &TT) -> bool {
    let ident = |tt: &TT| {
        matches!(
            tt,
            TT::Token {
                tok: Tok::Ident { .. },
                ..
            }
        )
    };
    ident(a) && ident(b)
}

fn print_tts(p: &mut Printer, tts: &[TT], edition: EditionOf<'_>) {
    for (i, tt) in tts.iter().enumerate() {
        let spacing = print_tt(p, tt, edition);
        if let Some(next) = tts.get(i + 1) {
            let apart = match spacing {
                Spacing::Alone => space_between(tt, next, edition),
                _ => idents_would_merge(tt, next),
            };
            if apart {
                p.space();
            }
        }
    }
}

fn print_tt(p: &mut Printer, tt: &TT, edition: EditionOf<'_>) -> Spacing {
    match tt {
        TT::Token { tok, spacing, .. } => {
            p.word(spelling(tok));
            if let Tok::Doc { .. } = tok {
                p.hardbreak();
            }
            *spacing
        }
        TT::Group {
            delim,
            open_spacing,
            close_spacing,
            stream,
            ..
        } => {
            print_group(p, *delim, *open_spacing, stream, edition);
            *close_spacing
        }
    }
}

fn print_group(
    p: &mut Printer,
    delim: Delimiter,
    open_spacing: Spacing,
    tts: &[TT],
    edition: EditionOf<'_>,
) {
    if delim == Delimiter::Brace {
        p.cbox(INDENT_UNIT);
        p.word("{".into());
        let open_space = open_spacing == Spacing::Alone && !tts.is_empty();
        if open_space {
            p.space();
        }
        p.ibox(0);
        print_tts(p, tts, edition);
        p.end();
        if open_space {
            p.break_offset_if_not_bol(1, -INDENT_UNIT);
        }
        p.word("}".into());
        p.end();
        return;
    }
    let (open, close) = match delim {
        Delimiter::Parenthesis => ("(", ")"),
        Delimiter::Bracket => ("[", "]"),
        _ => ("", ""),
    };
    p.word(open.into());
    p.ibox(0);
    print_tts(p, tts, edition);
    p.end();
    p.word(close.into());
}

/// rustc's `tts_to_string`; `edition` gives each identifier's edition.
pub fn tts_to_string(tts: &[TT], edition: EditionOf<'_>) -> String {
    let mut p = Printer::new();
    print_tts(&mut p, tts, edition);
    p.eof()
}
