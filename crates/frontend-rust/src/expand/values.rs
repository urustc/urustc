//! The attribute values the crate's meaning needs expanded: the string an
//! item's `link_name`, `export_name` or `link_section` spells, the message
//! of its `deprecated` or `must_use`, or the role its `lang` or
//! `rustc_diagnostic_item` names, which may be a macro call or a
//! substituted fragment.
//!
//! Collection lists such a value where it reaches its owner. Once the
//! collection is done its tokens parse as an expression of their own,
//! which no syntax holds: a macro call waits for its expansion like any
//! other, and what is left must be a string literal. Every reader of one
//! of these attributes asks [`State::attr_string`].

use super::builtins::flatten_nodes;
use super::{Awaited, Eager, ExpandError, InvPos, Pending, Session, State};
use crate::attr::{Attr, AttrInput, AttrKind};
use crate::diagnostics::SourceError;
use crate::lexer::{Punct, TokenKind};
use crate::literal::Literal;
use crate::names::collect::Ctx;
use crate::names::{NONE, NameError, node_key};
use crate::syntax::generated::Grammar;
use crate::syntax::{Ast, Kind, NodeId};
use crate::tree::{Forest, NodeKind};

const NOT_STRING: &str = "attribute value requires a string literal";
/// A diagnostic item in a crate that may not name one.
pub const DIAGNOSTIC_GATE: &str = "rustc_diagnostic_item requires rustc_attrs";
pub const DIAGNOSTIC: &str = "rustc_diagnostic_item";

/// An attribute value to expand: its token nodes `first..after` in the
/// attributes of `ctx`'s unit, and the textual scope of its item.
#[derive(Clone, Copy, Debug)]
pub(super) struct ValueWork {
    ctx: Ctx,
    first: u32,
    after: u32,
    textual: u32,
}

/// Whether an attribute's value at token nodes `first..after` is no string
/// literal, which one that expands may still become.
pub(crate) fn is_open(forest: &Forest, first: u32, after: u32) -> bool {
    first < after
        && (after != first + 1 || forest.node(first).kind == NodeKind::Token(TokenKind::Opaque))
}

/// Whether the attribute name at token node `at`, whose value would be the
/// token nodes `first..after`, takes a value that expands. A string needs
/// no work, and any other single written token is refused by the
/// attribute's own contract, a diagnostic item's by its gate here. Nearly
/// every attribute has no `=`, or a string after it, and is not named.
pub(super) fn expands_value(forest: &Forest, src: &str, at: u32, first: u32, after: u32) -> bool {
    if first >= after || !forest.node(at + 1).is_punct(Punct::Eq) {
        return false;
    }
    let written = after == first + 1;
    let kind = forest.node(first).kind;
    if written && matches!(kind, NodeKind::Token(TokenKind::Str | TokenKind::RawStr)) {
        return false;
    }
    match &src[forest.node(at).span.range()] {
        "link_name" | "export_name" | "link_section" | "lang" | "deprecated" | "must_use" => {
            is_open(forest, first, after)
        }
        name => name == DIAGNOSTIC,
    }
}

/// The token nodes of kept attribute `attr`'s value, when it expands.
pub(super) fn expanding(forest: &Forest, src: &str, attr: &Attr) -> Option<(u32, u32)> {
    let AttrKind::Normal(item) = attr.kind else {
        return None;
    };
    let AttrInput::Value { first, after } = item.input else {
        return None;
    };
    let name = item.path.lo;
    (item.path.hi == name + 1 && expands_value(forest, src, name, first, after))
        .then_some((first, after))
}

impl State {
    /// Lists the values to expand among the attributes of item `node`.
    pub(crate) fn attribute_values(
        &mut self,
        ast: &Ast,
        src: &str,
        ctx: Ctx,
        (mut node, textual): (NodeId, u32),
    ) -> Result<(), SourceError> {
        let forest = ast.attr_forest();
        while let Kind::Attributed { owned, .. } = ast.node(node).kind {
            for effect in self.effective_attrs(ast, src, ctx.file, node)?.iter() {
                if let Some((first, after)) = expanding(forest, src, &effect.attr) {
                    self.found_values.push(ValueWork {
                        ctx,
                        first,
                        after,
                        textual,
                    });
                }
            }
            node = owned;
        }
        Ok(())
    }

    /// The string of the attribute value at token nodes `value` of the
    /// attributes of unit `file`, whose syntax is `ast`: a literal, a
    /// captured one, or what it expanded to.
    pub fn attr_string(
        &self,
        ast: &Ast,
        src: &str,
        file: u32,
        value: (u32, u32),
    ) -> Option<String> {
        let (first, after) = value;
        if first >= after {
            return None;
        }
        let forest = ast.attr_forest();
        crate::lints::attrs::string_value(forest, src, first, after).or_else(|| {
            if let Some(&node) = self.attribute_values.get(&node_key(file, first)) {
                return string(ast, src, node);
            }
            let node = forest.node(first);
            let captured = after == first + 1 && node.kind == NodeKind::Token(TokenKind::Opaque);
            captured.then(|| self.captured_str(file, src, node))?
        })
    }

    /// Gives the macro whose deprecation note is value `node` of unit
    /// `file`, if there is one, its text, consuming the pending entry.
    fn settle_note(&mut self, file: u32, node: NodeId, note: &str) {
        if let Some(mac) = self.late_note_nodes.remove(&node_key(file, node.index())) {
            self.deprecated.insert(
                mac,
                super::DeprecatedMacro {
                    note: Some(note.into()),
                    late: true,
                },
            );
        }
    }
}

/// The value of string literal `node`.
fn string(ast: &Ast, src: &str, node: NodeId) -> Option<String> {
    let Kind::Literal(lit) = ast.node(node).kind else {
        return None;
    };
    match ast.literal_value(src, lit) {
        Literal::Str(value) => Some(value.to_owned()),
        _ => None,
    }
}

impl Session<'_> {
    /// Parses the values the last collection listed and adds their macro
    /// calls to the invocations it found.
    #[cold]
    #[inline(never)]
    pub(super) fn parse_values(&mut self) -> Result<(), ExpandError> {
        for work in std::mem::take(&mut self.state().found_values) {
            self.parse_value(work)?;
        }
        Ok(())
    }

    fn parse_value(&mut self, work: ValueWork) -> Result<(), ExpandError> {
        let ctx = work.ctx;
        let file = ctx.file;
        let source = &self.c.krate.files[file as usize];
        let forest = source.ast.attr_forest();
        let lo = forest.node(work.first).span.lo;
        // The name is before the `=`.
        let name = forest.node(work.first - 2).span;
        if &source.text[name.range()] == DIAGNOSTIC && !self.grants(file, lo, "rustc_attrs") {
            return Err(self.name_error(NameError::new(file, lo, DIAGNOSTIC_GATE)));
        }
        let mut toks = std::mem::take(&mut self.toks);
        flatten_nodes(forest, &source.text, work.first..work.after, &mut toks);
        let eof = toks.last().map_or(lo, |tok| tok.span.hi);
        let parsed = self.parse_waiting(file, (lo, eof), &toks, Grammar::Expr);
        self.toks = toks;
        let node = parsed
            .map_err(|error| self.name_error(NameError::new(file, error.offset, error.message)))?;
        let (k, state) = self.parts();
        let key = node_key(file, work.first);
        state.attribute_values.insert(key, node);
        if !state.late_notes.is_empty()
            && let Some(mac) = state.late_notes.remove(&key)
        {
            state
                .late_note_nodes
                .insert(node_key(file, node.index()), mac);
        }
        if !matches!(
            k.files[file as usize].ast.node(node).kind,
            Kind::Macro { .. }
        ) {
            return self.check_value(file, node);
        }
        let waiter = self.eagers.len() as u32;
        let (k, state) = self.parts();
        let outer = std::mem::replace(&mut state.waiter, waiter);
        state.invocation(k, ctx, node, InvPos::Expr, work.textual);
        state.waiter = outer;
        self.eagers.push(Eager {
            pending: Pending {
                ctx,
                node,
                pos: InvPos::Expr,
                textual: work.textual,
                text_node: NONE,
                parent: 0,
                depth: 0,
                waiter: NONE,
                found: Default::default(),
            },
            id: NONE,
            awaited: Awaited::Value,
            args: node,
            remaining: 1,
            first_lo: lo,
        });
        Ok(())
    }

    /// Whether the crate of unit `file` requests `feature`, or a macro
    /// that may use it wrote `offset`.
    fn grants(&self, file: u32, offset: u32, feature: &str) -> bool {
        let state = self.c.pa8.as_deref().expect("expansion state");
        let k = &self.c.krate;
        let requested = || crate::lints::internal::requested(k, state, k.crate_of_file(file));
        state.allows_internal(file, offset, feature) || requested().iter().any(|f| f == feature)
    }

    /// Checks that value `node` of unit `file` has expanded to a string
    /// literal.
    pub(super) fn check_value(&mut self, file: u32, node: NodeId) -> Result<(), ExpandError> {
        let source = &self.c.krate.files[file as usize];
        if let Some(text) = string(&source.ast, &source.text, node) {
            if !self.state().late_note_nodes.is_empty() {
                self.state().settle_note(file, node, &text);
            }
            return Ok(());
        }
        let lo = source.ast.node(node).span.lo;
        Err(self.name_error(NameError::new(file, lo, NOT_STRING)))
    }
}
