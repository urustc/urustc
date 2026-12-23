//! Caller locations (PA31): the source position a `#[track_caller]`
//! call or a `caller_location` intrinsic passes, as `file!`, `line!` and
//! `column!` give it ([`super::builtins`]): the outermost expansion
//! cause of the syntax (rustc's `expansion_cause`), its requested path,
//! its 1-based line and its 1-based column in characters.

use super::State;
use crate::names::{Crate, FxMap};
use crate::syntax::{Ast, Kind, NodeId};

/// The line starts of each physical file located so far.
#[derive(Default)]
pub struct Lines(FxMap<u32, Vec<u32>>);

/// The offset a call expression's location names: a method call's
/// name (rustc's `fn_span`), an overloaded index's opening bracket
/// (rustc's `brackets_span`: `v[i]` and `t[i] = x` name the `[`), else
/// the expression's start. `text` is the unit's text.
pub fn call_offset(ast: &Ast, text: &str, node: NodeId) -> u32 {
    let n = ast.node(node);
    match n.kind {
        Kind::MethodCall(id) => ast.method(id).name.lo,
        Kind::GenericMethodCall { method, .. } => ast.node(method).span.lo,
        Kind::Index { value, .. } => {
            let from = ast.node(value).span.hi;
            text.as_bytes()
                .get(from as usize..n.span.hi as usize)
                .and_then(|between| between.iter().position(|&b| b == b'['))
                .map_or(n.span.lo, |at| from + at as u32)
        }
        _ => n.span.lo,
    }
}

impl State {
    /// Whether `offset` of unit `file` is in its source text, not in what
    /// an expansion appended to it.
    pub fn is_source(&self, file: u32, offset: u32) -> bool {
        offset < self.files[file as usize].src_len
    }

    /// The caller location of the syntax at `offset` of unit `file`:
    /// its cause's requested path, line and column.
    pub fn caller_location<'s>(
        &'s self,
        k: &Crate,
        file: u32,
        offset: u32,
        lines: &mut Lines,
    ) -> (&'s str, u32, u32) {
        let (cause_file, cause_lo) = self.cause_site(file, offset);
        let (physical, offset) = self.physical(cause_file, cause_lo);
        let (line, column) = self.position(k, physical, offset, lines);
        (
            super::requested_path(&self.files, cause_file, cause_lo),
            line,
            column,
        )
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
                .0
                .entry(physical)
                .or_insert_with(|| crate::source::line_starts(&text.as_bytes()[..src_len]))
        };
        let line = starts.partition_point(|&start| start <= offset);
        let start = starts[line - 1] as usize;
        let column = text
            .get(start..offset as usize)
            .map_or(0, |s| s.chars().count())
            + 1;
        (line as u32, column as u32)
    }
}
