//! Caller locations: the source position a `#[track_caller]` call or a
//! `caller_location` intrinsic passes, as `file!`, `line!` and `column!`
//! give it ([`super::builtins`]): the outermost expansion cause of the
//! syntax (rustc's `expansion_cause`), its requested path, its 1-based
//! line and its 1-based column in characters.

use super::{INHERIT, State, syntax_context};
use crate::lexer::{Lexer, Punct, TokenKind};
use crate::names::{Crate, FxMap};
use crate::syntax::{Ast, Kind, NodeId};

/// The line starts of each physical file located so far.
#[derive(Default)]
pub struct Lines {
    starts: FxMap<u32, Vec<u32>>,
    /// The last position found: its file, line start, offset and the
    /// characters before it on its line. Generated source may be one line
    /// of thousands of calls, whose positions follow each other.
    last: (u32, u32, u32, usize),
}

/// What a location of the expression at `node` is found by: the offset it
/// names, and that of the token which makes the expression what it is. A
/// `call` names a method's name (rustc's `fn_span`) and an overloaded
/// index's opening bracket (rustc's `brackets_span`: `v[i]` and `t[i] = x`
/// name the `[`). Anything else names its start.
fn site(ast: &Ast, text: &str, node: NodeId, call: bool) -> (u32, u32) {
    let n = ast.node(node);
    // The token after `operand`: the operator, `(` or `[`. One that a macro
    // made stands elsewhere, and the macro's call begins `node`: the token
    // after the call's group.
    let after = |operand: NodeId| {
        let at = ast.node(operand).span;
        let inside = n.span.lo <= at.lo && at.hi <= n.span.hi;
        let from = if inside { at.hi } else { n.span.lo };
        let mut lexer = Lexer::at(text, from as usize);
        let (mut depth, mut passed) = (0u32, inside);
        while let Some(Ok(token)) = lexer.next_significant_token() {
            if passed {
                return token.span.lo;
            }
            match token.kind {
                TokenKind::Punct(Punct::OpenParen | Punct::OpenBracket | Punct::OpenBrace) => {
                    depth += 1
                }
                TokenKind::Punct(Punct::CloseParen | Punct::CloseBracket | Punct::CloseBrace) => {
                    depth = depth.saturating_sub(1);
                    passed = depth == 0;
                }
                _ => {}
            }
        }
        n.span.lo
    };
    let own = match n.kind {
        Kind::MethodCall(id) if call => return (ast.method(id).name.lo, n.span.hi - 1),
        Kind::GenericMethodCall { method, .. } if call => {
            return (ast.node(method).span.lo, n.span.hi - 1);
        }
        Kind::Index { value, .. } => {
            let bracket = after(value);
            return (if call { bracket } else { n.span.lo }, bracket);
        }
        Kind::Binary { left, .. } => after(left),
        Kind::Call { callee, .. } => after(callee),
        _ => n.span.lo,
    };
    (n.span.lo, own)
}

impl State {
    /// Whether `offset` of unit `file` is in its source text, not in what
    /// an expansion appended to it.
    pub fn is_source(&self, file: u32, offset: u32) -> bool {
        offset < self.files[file as usize].src_len
    }

    /// The caller location of the `call` (else the check or definition) at
    /// `node` of unit `file`: its cause's requested path, line and column.
    pub fn caller_location<'s>(
        &'s self,
        k: &Crate,
        (file, node): (u32, NodeId),
        call: bool,
        lines: &mut Lines,
    ) -> (&'s str, u32, u32) {
        let unit = &k.files[file as usize];
        let (cause_file, cause_lo) = self.cause_of(&unit.ast, &unit.text, (file, node), call);
        let (physical, offset) = self.physical(cause_file, cause_lo);
        let (line, column) = self.position(k, physical, offset, lines);
        (
            super::requested_path(&self.files, cause_file, cause_lo),
            line,
            column,
        )
    }

    /// The cause of the expression at `node` of unit `file`. An operand a
    /// macro got from its call does not make the expression the call's:
    /// `$a / $b` is the macro's by its operator. The parentheses around an
    /// expression are part of it if they were written with it.
    fn cause_of(
        &self,
        ast: &Ast,
        text: &str,
        (file, node): (u32, NodeId),
        call: bool,
    ) -> (u32, u32) {
        let context = |at: u32| match syntax_context(&self.files, file, at) {
            INHERIT => 0,
            context => context,
        };
        let (start, own) = site(ast, text, node, call);
        let mut at = start;
        let mut found = context(start);
        if own != start && found == 0 {
            (at, found) = match context(own) {
                0 => (start, 0),
                context => (own, context),
            };
        }
        // A group is numbered right after what it holds.
        let mut inner = node;
        while start == ast.node(node).span.lo
            && let Some(outer) = ast.get(NodeId::from_index(inner.index() + 1))
            && outer.kind == Kind::Group(inner)
            && context(outer.span.lo) == found
        {
            at = outer.span.lo;
            inner = NodeId::from_index(inner.index() + 1);
        }
        self.cause_site(file, at)
    }

    /// The line and column of `offset` in physical file `physical`.
    pub(super) fn position(
        &self,
        k: &Crate,
        physical: u32,
        offset: u32,
        lines: &mut Lines,
    ) -> (u32, u32) {
        let text = &k.files[physical as usize].text;
        let cached = &self.files[physical as usize].line_starts;
        let starts: &[u32] = if !cached.is_empty() {
            cached
        } else {
            let src_len = (self.files[physical as usize].src_len as usize).min(text.len());
            lines
                .starts
                .entry(physical)
                .or_insert_with(|| crate::source::line_starts(&text.as_bytes()[..src_len]))
        };
        let line = starts.partition_point(|&start| start <= offset);
        let start = starts[line - 1];
        let (from, before) = match lines.last {
            (file, on, at, before) if (file, on) == (physical, start) && at <= offset => {
                (at, before)
            }
            _ => (start, 0),
        };
        let Some(passed) = text.get(from as usize..offset as usize) else {
            return (line as u32, 1);
        };
        let before = before + passed.chars().count();
        lines.last = (physical, start, offset, before);
        (line as u32, before as u32 + 1)
    }
}
