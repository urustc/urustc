//! Attribute macros and derives of procedural macro crates.
//!
//! An attribute entry receives its arguments, the tokens inside the
//! attribute's delimiters, and the item with every other outer attribute
//! still on it: a selected `cfg_attr`'s attributes each framed as its own
//! `#[...]` (rustc's `expand_cfg_attr_item`), nested attributes as
//! written. Its output replaces the item in the item's slot and expands
//! next ([`crate::expand::attrs`]).
//!
//! A derive entry receives the item configured (rustc's `cfg_eval`): a
//! field, variant, generic parameter or other attributed node whose `cfg`
//! fails is gone with its comma, and the `cfg_attr`s of the others are
//! expanded, a selected `cfg` kept. The derive
//! attribute keeps its item and appends each entry's output after it, in
//! list order ([`crate::expand::derive`]).
//!
//! The item's tokens are read from its unit's text through the origins
//! that made them, as a `macro_rules!` fragment's are: a substituted
//! fragment is an invisible group, and each token keeps the spacing its
//! own expansion gave it ([`Input::range`]).

use super::interface::EntryKind;
use super::server::{CALL_SITE, DEF_SITE, Input, MIXED_SITE};
use super::tokens::{Spacing, TT, Tok};
use super::wire::{Delimiter, Message, Writer};
use crate::attr::{AttrInput, AttrItem, AttrKind};
use crate::configuration::{AttrEffect, Effect};
use crate::expand::attrs::{AttrWork, peek_name};
use crate::expand::derive::{unwrapped, unwrapped_entry};
use crate::expand::{ExpandError, InvPos, MacroKind, Pending, Session};
use crate::lexer::{Punct, Span};
use crate::names::collect::Assoc;
use crate::names::{NONE, NameError};
use crate::syntax::generated::ItemContext;
use crate::syntax::{Ast, AttrCapture, ItemKind, Kind, NodeId};
use crate::tree::Style;

const FILE_MODULE: &str = "file modules in proc macro input are unstable";

/// A change the configured view of a derive's item makes to its tokens.
struct Edit {
    lo: u32,
    hi: u32,
    kind: EditKind,
}

enum EditKind {
    /// A configured-out entry, gone with the comma after it.
    Drop,
    /// A configured-out function parameter: rustc's tokens of one hold no
    /// comma, which stays.
    Remove,
    /// A selected `cfg_attr`, replaced by the attributes it selects.
    Replace(Vec<TT>),
}

impl Session<'_> {
    /// Applies attribute entry `entry` of macro crate `krate` (macro
    /// `mac`) to the item candidate `w` removed: the entry's output takes
    /// the item's slot.
    pub(in crate::expand) fn apply_procedural_attr(
        &mut self,
        w: &AttrWork,
        mac: u32,
        krate: u32,
        entry: u32,
    ) -> Result<(), ExpandError> {
        let file = w.ctx.file;
        if let Some(at) = file_module(&self.c.krate.files[file as usize].ast, w.outer) {
            return Err(self.name_error(NameError::new(file, at, FILE_MODULE)));
        }
        let id = self.record_derive(w, mac, NONE);
        self.begin_expansion(file, w.attr.span, id);
        let item = self.item_input(w, false)?;
        let args = self.attr_args(w);
        let (item, args) = (self.wire(&item), self.wire(&args));
        let mut request = Writer::new(Message::Run);
        request.word(entry);
        request.byte(EntryKind::Attribute as u8);
        request.word(DEF_SITE);
        request.word(CALL_SITE);
        request.word(MIXED_SITE);
        request.stream(&item);
        request.stream(&args);
        drop((item, args));
        let output = match self.run_entry(krate, request) {
            Ok(output) => output,
            Err(message) => {
                return Err(self.expansion_error(id, file, w.attr.span.lo, message.into()));
            }
        };
        let p = entry_pending(w);
        let lo = self.c.krate.files[file as usize].text.len() as u32 + 1;
        self.spell_output(&p, id, &output, false)?;
        // Derive helpers in scope at the attribute stay in scope in its
        // output (rustc's `Scope::DeriveHelpers` through attribute
        // expansions), not in a bang macro's or a derive's.
        let hi = self.c.krate.files[file as usize].text.len() as u32;
        let state = self.state();
        if let Some(scope) = state.helpers_at(file, w.attr.span.lo) {
            let names = scope.names.clone();
            state.push_helpers(file, (lo, hi), names);
        }
        self.c.krate.files[file as usize]
            .configured
            .keep_slot(w.outer.index());
        self.install(&p, id, p.pos.grammar())
            .map_err(|error| ExpandError {
                message: format!("procedural macro output does not parse: {}", error.message)
                    .into(),
                ..error
            })
    }

    /// Runs derive entries `entries` (each a macro with its path in the
    /// list, rustc's call site) on the item derive attribute `w` applies
    /// to, inside expansion `derive_id`, and spells their outputs after
    /// the tokens already prepared for installation, in list order.
    pub(in crate::expand) fn run_procedural_derives(
        &mut self,
        w: &AttrWork,
        derive_id: u32,
        entries: &[(u32, Span)],
    ) -> Result<(), ExpandError> {
        let file = w.ctx.file;
        let p = entry_pending(w);
        for &(mac, path) in entries {
            let MacroKind::Procedural { krate, entry, .. } = self.state().macros[mac as usize].kind
            else {
                unreachable!("a derive entry is a procedural macro");
            };
            let id = self.record_derive(w, mac, derive_id);
            self.begin_expansion(file, path, id);
            let item = self.item_input(w, true)?;
            let item = self.wire(&item);
            let mut request = Writer::new(Message::Run);
            request.word(entry);
            request.byte(EntryKind::Derive as u8);
            request.word(DEF_SITE);
            request.word(CALL_SITE);
            request.word(MIXED_SITE);
            request.stream(&item);
            drop(item);
            let output = match self.run_entry(krate, request) {
                Ok(output) => output,
                Err(message) => {
                    return Err(self.expansion_error(id, file, path.lo, message.into()));
                }
            };
            self.spell_output(&p, id, &output, true)?;
        }
        Ok(())
    }

    /// The tokens inside the delimiters of attribute `w`'s arguments.
    fn attr_args(&mut self, w: &AttrWork) -> Vec<TT> {
        let AttrKind::Normal(item) = w.attr.kind else {
            return Vec::new();
        };
        let AttrInput::Group(group) = item.input else {
            return Vec::new();
        };
        let file = w.ctx.file;
        let Session { c, procedural, .. } = self;
        let state = c.pa8.as_deref().expect("expansion state");
        let source = &c.krate.files[file as usize];
        let forest = source.ast.attr_forest();
        let mut input = Input {
            forest,
            text: &source.text,
            file,
            units: &c.krate.files,
            state,
            runtime: procedural,
            inners: Vec::new(),
        };
        let range = forest.children(group);
        input.siblings(range.start, range.end, forest.node(group).span.hi - 1)
    }

    /// The item attribute `w` applies to, as a stream: its other outer
    /// attributes in order (a selected `cfg_attr`'s each framed as its
    /// own `#[...]`), then the item's tokens. `configured` (a derive's
    /// input) applies the item's configuration to its entries.
    fn item_input(&mut self, w: &AttrWork, configured: bool) -> Result<Vec<TT>, ExpandError> {
        let file = w.ctx.file;
        let result: Result<(Vec<TT>, Option<u32>), crate::diagnostics::SourceError> = {
            let Session { c, procedural, .. } = self;
            let state = c.pa8.as_deref().expect("expansion state");
            let source = &c.krate.files[file as usize];
            let (ast, src) = (&source.ast, source.text.as_str());
            let effects = state.effective_attrs(ast, src, file, w.outer);
            effects.and_then(|effects| {
                let captures = layer_captures(ast, w.outer);
                let forest = ast.attr_forest();
                let mut consumed = None;
                let mut input = Input {
                    forest,
                    text: src,
                    file,
                    units: &c.krate.files,
                    state,
                    runtime: procedural,
                    inners: Vec::new(),
                };
                let mut out = Vec::new();
                let inner = |capture: &AttrCapture| capture.style == Style::Inner;
                for effect in effects.iter() {
                    if state.is_course_derived(forest, src, file, &effect.attr) {
                        consumed.get_or_insert(effect.attr.span.lo);
                        continue;
                    }
                    if effect.attr == w.attr {
                        continue;
                    }
                    let Some(capture) = captures.iter().find(|c| c.span == effect.attr.span) else {
                        continue;
                    };
                    // It stays in the item's body.
                    if inner(capture) {
                        continue;
                    }
                    match (effect.parent, effect.attr.kind) {
                        (None, _) => {
                            let close = capture.span.hi;
                            out.extend(input.siblings(capture.first, capture.after, close));
                        }
                        (Some(_), AttrKind::Normal(item)) => {
                            out.extend(framed(&mut input, capture, &item));
                        }
                        (Some(_), AttrKind::Doc(_)) => {}
                    }
                }
                let item = unwrapped_entry(ast, w.outer);
                let span = ast.node(item).span;
                let lo = (captures.iter().filter(|c| !inner(c)).map(|c| c.span.hi))
                    .fold(span.lo, u32::max)
                    .min(span.hi);
                let edits = match configured {
                    true => {
                        let at = (w.outer, item);
                        configured_edits(&mut input, (ast, src, state), &source.configured, at)?
                    }
                    false => {
                        let mut edits = Vec::new();
                        inner_edits(&mut input, &captures, &effects, &mut edits);
                        if let Some(body) = attributed_body(ast, item) {
                            let body_effects = state.effective_attrs(ast, src, file, body)?;
                            let body_captures = layer_captures(ast, body);
                            inner_edits(&mut input, &body_captures, &body_effects, &mut edits);
                        }
                        edits
                    }
                };
                let trees = input.range(lo, span.hi);
                out.extend(apply_edits(&mut input, trees, &edits));
                Ok((out, consumed))
            })
        };
        let (out, consumed) = result
            .map_err(|error| self.name_error(NameError::new(file, error.offset, error.message)))?;
        // An attribute macro's output replaces the item, and the applied
        // course derive with it: the type checker refuses it still.
        if let Some(at) = consumed.filter(|_| !configured) {
            self.state().course_consumed.push((file, at));
        }
        Ok(out)
    }
}

/// The offset of the first file module (`mod name;`) in attributed item
/// `outer`, which an attribute macro may not receive (rustc's
/// `gate_proc_macro_input`): its file is never loaded.
fn file_module(ast: &Ast, outer: NodeId) -> Option<u32> {
    let start = ast.owner_start(outer).unwrap_or(outer.index()) as usize;
    let nodes = &ast.nodes()[start..=outer.index() as usize];
    nodes.iter().find_map(|node| match node.kind {
        Kind::Item(id) if matches!(ast.item(id).kind, ItemKind::Module { items: None }) => {
            Some(node.span.lo)
        }
        _ => None,
    })
}

/// The pending installation of the entry attribute candidate `w`
/// removed, in its item list.
fn entry_pending(w: &AttrWork) -> Pending {
    let owner = match w.ctx.assoc {
        Assoc::None => ItemContext::Module,
        Assoc::Impl | Assoc::TraitImpl => ItemContext::Impl,
        Assoc::Trait(_) => ItemContext::Trait,
        Assoc::Extern(_) => ItemContext::Extern,
    };
    Pending {
        ctx: w.ctx,
        node: w.outer,
        pos: InvPos::Items(owner),
        textual: w.textual,
        text_node: w.text_node,
        parent: w.parent,
        depth: w.depth,
        waiter: NONE,
        found: Default::default(),
    }
}

/// The attribute captures of attributed entry `node`, outermost layer
/// first.
fn layer_captures(ast: &Ast, mut node: NodeId) -> Vec<AttrCapture> {
    let mut out = Vec::new();
    while let Kind::Attributed { first, end, owned } = ast.node(node).kind {
        out.extend_from_slice(&ast.attr_captures()[first as usize..end as usize]);
        node = owned;
    }
    out
}

/// Attribute `item`, which the `cfg_attr` captured at `capture` selects,
/// framed as its own `#[...]` with the `cfg_attr`'s `#` and brackets, and
/// with its `!` when it is an inner one.
fn framed(input: &mut Input<'_>, capture: &AttrCapture, item: &AttrItem) -> Vec<TT> {
    let forest = input.forest;
    let pound = *forest.node(capture.first);
    let mut bracket = capture.first + 1;
    let mut bang = None;
    if forest.node(bracket).is_punct(Punct::Not) {
        bang = Some(forest.node(bracket).span);
        bracket += 1;
    }
    let group = *forest.node(bracket);
    let end = match item.input {
        AttrInput::Word => item.path.hi,
        AttrInput::Group(g) => forest.node(g).after,
        AttrInput::Value { after, .. } => after,
    };
    let stream = input.siblings(item.path.lo, end, forest.node(end - 1).span.hi);
    let hash = input.span(pound.span.lo, pound.span.hi);
    let open = input.span(group.span.lo, group.span.lo + 1);
    let close = input.span(group.span.hi - 1, group.span.hi);
    let entire = input.span(group.span.lo, group.span.hi);
    let mut trees = vec![TT::Token {
        tok: Tok::Op("#"),
        span: hash,
        spacing: match bang {
            Some(_) => Spacing::Joint,
            None => Spacing::Alone,
        },
    }];
    if let Some(bang) = bang {
        trees.push(TT::Token {
            tok: Tok::Op("!"),
            span: input.span(bang.lo, bang.hi),
            spacing: Spacing::Alone,
        });
    }
    trees.push(TT::Group {
        delim: Delimiter::Bracket,
        open,
        close,
        entire,
        open_spacing: Spacing::Alone,
        close_spacing: Spacing::Alone,
        stream,
        capture: None,
    });
    trees
}

/// Adds the edits that configuration makes to the inner attributes among
/// `captures`, which an item starts its body with: a `cfg` is gone, and a
/// `cfg_attr` becomes the attributes among `effects` it selects. Any other
/// stays as it is.
fn inner_edits(
    input: &mut Input<'_>,
    captures: &[AttrCapture],
    effects: &[AttrEffect],
    edits: &mut Vec<Edit>,
) {
    for capture in captures.iter().filter(|c| c.style == Style::Inner) {
        let name = peek_name(input.forest, input.text, capture.first, capture.after);
        if !matches!(name, Some(("cfg" | "cfg_attr", false))) {
            continue;
        }
        let mut trees = Vec::new();
        for effect in effects.iter().filter(|e| e.attr.span == capture.span) {
            if let (Some(_), AttrKind::Normal(item)) = (effect.parent, effect.attr.kind) {
                trees.extend(framed(input, capture, &item));
            }
        }
        edits.push(Edit {
            lo: capture.span.lo,
            hi: capture.span.hi,
            kind: EditKind::Replace(trees),
        });
    }
}

/// The body of function `item`, when it starts with inner attributes,
/// which are the function's.
fn attributed_body(ast: &Ast, item: NodeId) -> Option<NodeId> {
    let Kind::Item(id) = ast.node(item).kind else {
        return None;
    };
    let ItemKind::Function(signature) = ast.item(id).kind else {
        return None;
    };
    (signature.body).filter(|&body| matches!(ast.node(body).kind, Kind::Attributed { .. }))
}

/// The edits configuration makes to derive target `item`, attributed
/// entry `outer` (rustc's `cfg_eval`, which configures every attributed
/// node of the item): each generic parameter, field, variant, statement
/// or other node it removes goes, and each `cfg_attr` on one it keeps
/// becomes the attributes it selects (none when unselected), a selected
/// `cfg` among them.
fn configured_edits(
    input: &mut Input<'_>,
    (ast, src, state): (&Ast, &str, &crate::expand::State),
    configured: &crate::syntax::config::Configured,
    (outer, item): (NodeId, NodeId),
) -> Result<Vec<Edit>, crate::diagnostics::SourceError> {
    let (file, forest) = (input.file, ast.attr_forest());
    let mut edits = Vec::new();
    // Nodes are in postorder: the item's subtree precedes it, and a
    // backward walk meets each attributed node before its inner layers
    // and its subtree.
    let start = ast.owner_start(outer).unwrap_or(item.index());
    let mut index = item.index();
    let mut inner = None;
    // The expression statement whose expression comes next, with the
    // end of its `;`, and the parameters of the closures met so far.
    let mut statement = None;
    let mut closures = Vec::new();
    while index > start {
        index -= 1;
        let node = NodeId::from_index(index);
        let owned = match ast.node(node).kind {
            Kind::Attributed { owned, .. } => owned,
            Kind::Statement { expr, semi: true } => {
                statement = Some((expr, ast.node(node).span.hi));
                continue;
            }
            Kind::Closure { params, .. } => {
                closures.extend_from_slice(ast.list(params));
                continue;
            }
            _ => continue,
        };
        let layer = inner.take() == Some(node);
        if matches!(ast.node(owned).kind, Kind::Attributed { .. }) {
            inner = Some(owned);
        }
        if layer {
            continue;
        }
        let span = ast.node(node).span;
        if unwrapped(ast, configured, node).is_none() {
            // The parser attaches a statement's attributes to its
            // expression: the statement goes with its `;`.
            let hi = match statement {
                Some((expr, hi)) if expr == node => hi,
                _ => span.hi,
            };
            let kind = match ast.node(unwrapped_entry(ast, node)).kind {
                Kind::Parameter { .. } if !closures.contains(&index) => EditKind::Remove,
                _ => EditKind::Drop,
            };
            edits.push(Edit {
                lo: span.lo,
                hi,
                kind,
            });
            index = ast.owner_start(node).unwrap_or(index);
            inner = None;
            continue;
        }
        // Configuration keeps the attributes each `cfg_attr` selects,
        // under the `cfg_attr`'s span; an unselected one is gone.
        let captures = layer_captures(ast, node);
        if !captures
            .iter()
            .any(|c| peek_name(forest, src, c.first, c.after) == Some(("cfg_attr", false)))
        {
            continue;
        }
        let effects = state.attr_effects(ast, src, file, node)?;
        for capture in captures {
            if peek_name(forest, src, capture.first, capture.after) != Some(("cfg_attr", false)) {
                continue;
            }
            let mut trees = Vec::new();
            let selected = effects.iter().filter(|e| {
                e.parent.is_some()
                    && e.attr.span == capture.span
                    && matches!(e.effect, Effect::Keep | Effect::Cfg(true))
            });
            for effect in selected {
                if let AttrKind::Normal(item) = effect.attr.kind {
                    trees.extend(framed(input, &capture, &item));
                }
            }
            edits.push(Edit {
                lo: capture.span.lo,
                hi: capture.span.hi,
                kind: EditKind::Replace(trees),
            });
        }
    }
    edits.sort_by_key(|edit| edit.lo);
    Ok(edits)
}

/// The text range of tree `tree` of [`Input::range`] before its spans
/// move: an invisible group's is its trees'.
fn extent(input: &Input<'_>, tree: &TT) -> (u32, u32) {
    match tree {
        TT::Group {
            delim: Delimiter::None,
            stream,
            ..
        } => match (stream.first(), stream.last()) {
            (Some(first), Some(last)) => (extent(input, first).0, extent(input, last).1),
            _ => (u32::MAX, u32::MAX),
        },
        tree => input.extent(tree),
    }
}

/// `trees` (of [`Input::range`]) with `edits` (sorted) made, and their
/// spans moved as [`Input::move_trees`] moves them.
fn apply_edits(input: &mut Input<'_>, trees: Vec<TT>, edits: &[Edit]) -> Vec<TT> {
    if edits.is_empty() {
        input.move_trees(&trees);
        return trees;
    }
    let mut out = Vec::with_capacity(trees.len());
    let mut rest = trees.into_iter().peekable();
    let mut comma = false;
    while let Some(tree) = rest.next() {
        if std::mem::take(&mut comma)
            && matches!(
                &tree,
                TT::Token {
                    tok: Tok::Op(","),
                    ..
                }
            )
        {
            continue;
        }
        let (lo, hi) = extent(input, &tree);
        if let Some(edit) = edits.iter().find(|edit| edit.lo == lo) {
            while rest
                .next_if(|next| extent(input, next).0 < edit.hi)
                .is_some()
            {}
            match &edit.kind {
                EditKind::Drop => comma = true,
                EditKind::Remove => {}
                EditKind::Replace(trees) => out.extend(trees.iter().cloned()),
            }
            continue;
        }
        let first = edits.partition_point(|edit| edit.lo <= lo);
        let end = edits.partition_point(|edit| edit.lo < hi);
        match tree {
            TT::Group {
                delim,
                open,
                close,
                entire,
                open_spacing,
                close_spacing,
                stream,
                capture,
            } if first < end => {
                let stream = apply_edits(input, stream, &edits[first..end]);
                if delim != Delimiter::None {
                    let spans = &input.runtime.spans;
                    let (at, close_lo) = (spans[open as usize].lo, spans[close as usize].lo);
                    input.move_group((open, close, entire), at, close_lo);
                }
                out.push(TT::Group {
                    delim,
                    open,
                    close,
                    entire,
                    open_spacing,
                    close_spacing,
                    stream,
                    capture,
                });
            }
            tree => {
                input.move_trees(std::slice::from_ref(&tree));
                out.push(tree);
            }
        }
    }
    out
}
