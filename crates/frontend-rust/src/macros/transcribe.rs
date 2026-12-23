//! One transcription step: rustc's `transcribe` over flat template
//! pieces.
//!
//! The template runs on an explicit frame stack. A repetition takes its
//! iteration count from the bound variables anywhere inside it (rustc's
//! `lockstep_iter_size`): unbound and outer scalar variables do not
//! constrain it, differing counts are an error, and at least one
//! repeating variable is required. Substitutions look the binding up at
//! the current repetition indices; a transparent capture is copied as its
//! invocation tokens, a parsed one stays one opaque piece.

use super::input::Input;
use super::matcher::{Binding, Matcher, token_at_pos};
use super::{ConcatElem, Frag, Macros, Op, Origin, Piece, TPiece, msg};
use crate::lexer::TokenKind;

/// Appends a token a metavariable expression at `span` generated, spelled
/// `text`.
fn generate(macros: &mut Macros, kind: TokenKind, span: crate::lexer::Span, text: &str) {
    macros.push_generated(kind, span, text);
}

/// The contents of a string literal without escapes: the text between
/// its quotes.
fn string_contents(literal: &str) -> &str {
    let start = literal.find('"').map_or(0, |at| at + 1);
    let end = literal
        .rfind('"')
        .filter(|&end| end >= start)
        .unwrap_or(literal.len());
    &literal[start..end]
}

/// Whether `text` lexes as exactly one identifier (rustc's `is_ident`).
fn is_identifier(text: &str) -> bool {
    let mut tokens = crate::lexer::Lexer::new(text);
    matches!(tokens.next(), Some(Ok(token)) if token.kind == TokenKind::Ident && token.span.hi as usize == text.len())
        && tokens.next().is_none()
}

/// The transcription work of one invocation.
const WORK_LIMIT: u64 = 1_000_000;

struct Frame {
    /// The first piece of the repetition body.
    body: u32,
    /// The piece after the repetition.
    end: u32,
    sep: Option<super::DefTok>,
    /// A `$(..)*` or `$(..)+` without a separator whose body is one tree:
    /// rustc records no metavariable spans of its `tt` substitutions.
    undelimited: bool,
}

#[derive(Default)]
pub(super) struct Transcriber {
    frames: Vec<Frame>,
    /// Per open repetition: the current index and the count.
    repeats: Vec<(u32, u32)>,
}

impl Transcriber {
    /// Transcribes rule `rule` of definition `def` with the bindings the
    /// matcher left; the invocation's captures start at `captures_start`.
    pub fn transcribe(
        &mut self,
        macros: &mut Macros,
        input: &Input,
        matcher: &Matcher,
        def: u32,
        rule: u32,
        captures_start: u32,
    ) -> Result<(), &'static str> {
        let rule_id = macros.defs[def as usize].rules.0 + rule;
        let (lo, hi) = macros.rules[rule_id as usize].template;
        self.frames.clear();
        self.repeats.clear();
        let mut work = 0u64;
        let mut pos = lo;
        let mut end = hi;
        loop {
            work += 1;
            if work > WORK_LIMIT {
                return Err(msg::TRANSCRIBE_BUDGET);
            }
            if pos == end {
                let Some(frame) = self.frames.last() else {
                    return Ok(());
                };
                let repeat = self.repeats.last_mut().expect("a repetition per frame");
                repeat.0 += 1;
                if repeat.0 < repeat.1 {
                    if let Some(sep) = frame.sep {
                        macros.pieces.push(Piece::Token {
                            origin: Origin::Definition,
                            kind: sep.kind,
                            span: sep.span,
                        });
                    }
                    pos = frame.body;
                    continue;
                }
                pos = frame.end;
                self.repeats.pop();
                self.frames.pop();
                end = self.frames.last().map_or(hi, |frame| frame.end);
                continue;
            }
            match macros.template[pos as usize] {
                TPiece::Token(tok) => {
                    macros.pieces.push(Piece::Token {
                        origin: Origin::Definition,
                        kind: tok.kind,
                        span: tok.span,
                    });
                    pos += 1;
                }
                TPiece::Doc { inner, body } => {
                    macros.pieces.push(Piece::Doc { inner, body });
                    pos += 1;
                }
                TPiece::Crate(span) => {
                    macros.pieces.push(Piece::Crate(span));
                    pos += 1;
                }
                TPiece::Var { var, span } => {
                    let Binding::Single(capture) = matcher.lookup(var, &self.repeats) else {
                        return Err(msg::STILL_REPEATING);
                    };
                    let found = macros.captures[(captures_start + capture) as usize];
                    if found.frag.is_transparent() {
                        // A lifetime fragment is delimited by its
                        // metavariable, as an expression's is, and an
                        // identifier fragment prints as one token
                        // (rustc's `NtIdent`, PA38).
                        if matches!(
                            found.frag,
                            crate::macros::Frag::Lifetime | crate::macros::Frag::Ident
                        ) {
                            let at = macros.pieces.len() as u32;
                            macros.opaque_sites.push((at, span));
                        }
                        let at = macros.pieces.len() as u32;
                        let mut push = |kind, span| {
                            macros.pieces.push(Piece::Token {
                                origin: Origin::Invocation,
                                kind,
                                span,
                            });
                        };
                        let first = token_at_pos(&macros.text, input, found.start);
                        if let Some(kind) = first.kind {
                            push(kind, first.span);
                        }
                        let tokens =
                            &input.toks[found.start.index as usize + 1..found.end.index as usize];
                        work += tokens.len() as u64;
                        for tok in tokens {
                            push(tok.kind.expect("a listed token"), tok.span);
                        }
                        let last = macros.pieces.len() as u32;
                        if found.frag == Frag::Tt
                            && last > at
                            && !self.frames.last().is_some_and(|frame| frame.undelimited)
                        {
                            macros.tt_sites.push((at, span, last - 1));
                        }
                    } else {
                        let at = macros.pieces.len() as u32;
                        macros.opaque_sites.push((at, span));
                        macros.pieces.push(Piece::Opaque(capture));
                    }
                    pos += 1;
                }
                TPiece::Ignore(_) => pos += 1,
                TPiece::Index { depth, len, span } => {
                    let open = self.repeats.len();
                    let Some(&(index, count)) = open
                        .checked_sub(depth as usize + 1)
                        .map(|at| &self.repeats[at])
                    else {
                        return Err(msg::DEPTH);
                    };
                    generate(
                        macros,
                        TokenKind::Integer,
                        span,
                        &(if len { count } else { index }).to_string(),
                    );
                    pos += 1;
                }
                TPiece::Count { var, depth, span } => {
                    let count = matcher.count(var, &self.repeats, depth)?;
                    generate(macros, TokenKind::Integer, span, &count.to_string());
                    pos += 1;
                }
                TPiece::Concat { elems, span } => {
                    let mut text = String::new();
                    // The literal elements are spelled in the definition,
                    // which may live in another unit.
                    let def_text = macros.def_text.as_deref().unwrap_or(&macros.text);
                    for at in elems.0..elems.1 {
                        match macros.concat[at as usize] {
                            ConcatElem::Ident(span) => text.push_str(&def_text[span.range()]),
                            ConcatElem::Str(span) => {
                                text.push_str(string_contents(&def_text[span.range()]))
                            }
                            ConcatElem::Var(var) => {
                                let Binding::Single(capture) = matcher.lookup(var, &self.repeats)
                                else {
                                    return Err(msg::STILL_REPEATING);
                                };
                                let found = macros.captures[(captures_start + capture) as usize];
                                let spelling = match found.spelling {
                                    super::Spelling::Source(a, b) => {
                                        &macros.text[a as usize..b as usize]
                                    }
                                    super::Spelling::Image(a, b) => {
                                        &macros.images[a as usize..b as usize]
                                    }
                                };
                                let first = token_at_pos(&macros.text, input, found.start);
                                let piece = match (found.frag, first.kind) {
                                    (Frag::Ident | Frag::Tt, Some(TokenKind::Ident)) => {
                                        &macros.text[first.span.range()]
                                    }
                                    (Frag::Literal | Frag::Tt, Some(TokenKind::Str)) => {
                                        string_contents(spelling.trim())
                                    }
                                    (Frag::Literal | Frag::Tt, Some(TokenKind::Integer)) => {
                                        spelling.trim()
                                    }
                                    _ => return Err(msg::CONCAT_ELEM),
                                };
                                text.push_str(piece);
                            }
                        }
                    }
                    if !is_identifier(&text) {
                        return Err(msg::CONCAT_IDENT);
                    }
                    generate(macros, TokenKind::Ident, span, &text);
                    pos += 1;
                }
                TPiece::Seq {
                    end: seq_end,
                    sep,
                    op,
                    vars,
                } => {
                    let mut count = None;
                    for &var in &macros.seq_vars[vars.0 as usize..vars.1 as usize] {
                        if let Binding::Seq { len, .. } = matcher.lookup(var, &self.repeats) {
                            match count {
                                None => count = Some(len),
                                Some(count) if count != len => return Err(msg::MISMATCH),
                                Some(_) => {}
                            }
                        }
                    }
                    match count {
                        None => return Err(msg::NO_REPEAT),
                        Some(0) if op == Op::OneOrMore => return Err(msg::AT_LEAST_ONCE),
                        Some(0) => pos = seq_end,
                        Some(len) => {
                            self.frames.push(Frame {
                                body: pos + 1,
                                end: seq_end,
                                sep,
                                undelimited: sep.is_none()
                                    && op != Op::ZeroOrOne
                                    && seq_end == pos + 2,
                            });
                            self.repeats.push((0, len));
                            pos += 1;
                            end = seq_end;
                        }
                    }
                }
            }
        }
    }
}
