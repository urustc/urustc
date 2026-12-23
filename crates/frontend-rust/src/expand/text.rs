//! The `--emit-expanded-crate` view (PA8) and the `stringify!` layout.

use std::io::{self, Write};

use super::procedural::tokens::Spacing;
use super::{Expanded, FileInfo, INHERIT, MacroKind};
use crate::ast_text;
use crate::edition::Edition;
use crate::lexer::{Punct, TokenKind};
use crate::names::{self, DefKind, NONE};
use crate::records::Records;
use crate::syntax::Ast;
use crate::tree::{Delim, Forest, NodeKind};

/// Writes the whole view.
pub fn write_view(expanded: &Expanded, out: &mut impl Write) -> io::Result<()> {
    let k = &expanded.krate;
    let state = &expanded.state;
    let numbering = super::numbering::number(expanded);
    let order = super::order::order(&expanded.krate, &expanded.state);
    let view = names::text::View {
        names: &numbering.names,
        ids: Some(&numbering.ids),
        order: order.as_ref(),
    };
    let mut records = Records::new(out);
    records.push(b"expanded-crate 1");
    records.end()?;
    for (id, rec) in state.macros.iter().enumerate() {
        records.push(b"macro");
        records.field_u32(id as u32);
        records.push(b" name=");
        records.push_u32(view.name(rec.name));
        records.push(b" module=");
        records.push_u32(rec.module);
        records.push(b" context=");
        records.push_u32(rec.context);
        records.push(b" introduction=");
        records.push_u32(rec.introduction);
        match rec.kind {
            MacroKind::Rules {
                file,
                node,
                rules,
                local_inner,
                ..
            } => {
                records.push(b" source=");
                records.push_u32(file);
                records.push(b":");
                records.push_u32(node);
                records.push(b" rules=");
                records.push_u32(rules);
                records.push(if local_inner {
                    b" local-inner=true"
                } else {
                    b" local-inner=false"
                });
            }
            MacroKind::Builtin(builtin) => {
                records.push(b" source=builtin builtin=");
                records.push(builtin.name().as_bytes());
            }
            MacroKind::Attr(attr) => {
                records.push(b" source=builtin builtin=");
                records.push(attr.name().as_bytes());
            }
            MacroKind::Procedural { krate, entry, .. } => {
                records.push(b" source=procedural crate=");
                records.push_u32(krate);
                records.push(b" entry=");
                records.push_u32(entry);
            }
        }
        records.end()?;
    }
    for (id, inv) in state.invocations.iter().enumerate() {
        records.push(b"invocation");
        records.field_u32(id as u32);
        records.push(b" context=");
        records.push_u32(id as u32 + 1);
        records.push(b" parent=");
        records.push_u32(inv.parent);
        records.push(b" macro=");
        records.push_u32(inv.mac);
        span_field(&mut records, b" source=", inv.file, inv.slot);
        span_field(
            &mut records,
            b" original=",
            inv.original.lo,
            inv.original.hi,
        );
        span_field(
            &mut records,
            b" generated=",
            inv.generated.lo,
            inv.generated.hi,
        );
        if inv.rule == NONE {
            records.push(b" rule=builtin");
        } else {
            records.push(b" rule=");
            records.push_u32(inv.rule);
        }
        records.push(b" parser-calls=");
        records.push_u32(inv.parser_calls);
        records.end()?;
    }
    for (id, source) in k.files.iter().enumerate() {
        let info = &state.files[id];
        records.push(b"file");
        records.field_u32(id as u32);
        records.end()?;
        if let Some(template) = info.template {
            records.push(b"include-template ");
            records.push(template.as_bytes());
            records.end()?;
        }
        ast_text::write_configuration(&mut records, &source.configured)?;
        let active = active_nodes(&source.ast, &source.configured, info);
        ast_text::write_active(&mut records, active.into_iter())?;
        ast_text::write_nodes(&mut records, &source.text, &source.ast)?;
        ast_text::write_attribute_captures(&mut records, &source.text, &source.ast)?;
        ast_text::write_captures(&mut records, &source.text, &source.ast)?;
        records.push(b"root");
        records.field_u32(source.ast.root().index());
        records.end()?;
        records.push(b"eof");
        records.field_u32(source.text.len() as u32);
        records.end()?;
        for origin in &info.origins {
            span_field(&mut records, b"origin ", origin.lo, origin.hi);
            span_field(&mut records, b" source=", origin.file, origin.src_lo);
            records.push(b":");
            records.push_u32(origin.src_hi);
            if origin.context == INHERIT {
                records.push(b" context=inherit");
            } else {
                records.push(b" context=");
                records.push_u32(origin.context);
            }
            records.end()?;
        }
        records.push(b"end-file");
        records.field_u32(id as u32);
        records.end()?;
    }
    // The names records stream to the output in their own chunks.
    names::text::write_records_filtered(
        k,
        records.flushed_out()?,
        |d| !matches!(d.kind, DefKind::Local | DefKind::Parameter | DefKind::Label),
        &view,
    )?;
    let line = format!(
        "end-expanded-crate files {} modules {} macros {} invocations {} captures {} definitions {} references {}",
        k.files.len(),
        k.modules.len(),
        state.macros.len(),
        state.invocations.len(),
        used_captures(state),
        k.defs.len(),
        k.refs.len()
    );
    records.push(line.as_bytes());
    records.end()?;
    records.flush()
}

/// How many parsed fragments the outputs hold: a fragment that its rule
/// does not write, or an earlier capture forwarded, is none.
fn used_captures(state: &super::State) -> usize {
    let captures = &state.engine.macros.captures;
    let mut used = vec![false; captures.len()];
    for opaque in state.files.iter().flat_map(|file| &file.opaques) {
        if let Some(used) = used.get_mut(opaque.capture as usize) {
            *used = true;
        }
    }
    captures
        .iter()
        .zip(used)
        .filter(|&(capture, used)| used && !capture.frag.is_transparent() && !capture.forwarded)
        .count()
}

/// Appends `LABEL A:B`.
fn span_field<W: Write>(records: &mut Records<'_, W>, label: &[u8], a: u32, b: u32) {
    records.push(label);
    records.push_u32(a);
    records.push(b":");
    records.push_u32(b);
}

/// The configured nodes reachable from the root through the final tree.
/// The configured nodes that expansion did not retire.
fn active_nodes(
    ast: &Ast,
    configured: &crate::syntax::config::Configured,
    info: &FileInfo,
) -> Vec<u32> {
    let len = ast.nodes().len();
    let mut retired = vec![false; len];
    for range in &info.retired {
        for id in range.clone() {
            retired[id as usize] = true;
        }
    }
    configured
        .active(len as u32)
        .filter(|&id| !retired[id as usize])
        .collect()
}

/// Where `stringify!` reads each token's spacing (rustc's `Spacing`,
/// PA38): a source token's from the text after it; an expansion image's
/// token's from its origin.
#[derive(Clone, Copy)]
pub struct Spacings<'a> {
    pub units: &'a [names::SourceFile],
    pub infos: &'a [FileInfo],
    pub file: u32,
    /// The ranges of the fragments substituted inside the one whose
    /// tokens these are.
    pub inners: &'a [(u32, u32)],
}

impl Spacings<'_> {
    /// Whether a fragment substituted inside this one ends at `hi`, or
    /// (`start`) starts at `lo`: rustc's invisible group, not the token
    /// there.
    fn inner(self, (lo, hi): (u32, u32), start: bool) -> bool {
        (self.inners.iter()).any(|i| if start { i.0 == lo } else { i.1 == hi })
    }

    /// Whether the token (a group's closing delimiter) of image node `at`
    /// is `Alone`, and whether it is a substituted identifier or lifetime
    /// (rustc's `NtIdent`/`NtLifetime`, transcribed `Alone`); `None` for a
    /// token of the unit's own source.
    fn after(self, forest: &Forest, at: u32) -> Option<(bool, bool)> {
        let node = *forest.node(at);
        let (lo, hi) = match node.kind {
            NodeKind::Group(_) => (node.span.hi - 1, node.span.hi),
            _ => (node.span.lo, node.span.hi),
        };
        if lo < self.infos[self.file as usize].src_len {
            return None;
        }
        // A substituted fragment: rustc's invisible group, `Alone`.
        if node.kind == NodeKind::Token(TokenKind::Opaque) || self.inner((lo, hi), false) {
            return Some((true, false));
        }
        let role = match node.kind {
            NodeKind::Group(delim) => Role::Close(delim),
            _ => Role::Token,
        };
        let (spacing, substituted) = self.walk(lo, hi, role);
        Some((spacing == Spacing::Alone, substituted))
    }

    /// Whether image group `at`'s opening delimiter is `Alone`.
    fn open(self, forest: &Forest, at: u32) -> Option<bool> {
        let lo = forest.node(at).span.lo;
        if lo < self.infos[self.file as usize].src_len {
            return None;
        }
        Some(self.walk(lo, lo + 1, Role::Open).0 == Spacing::Alone)
    }

    /// The spacing of image token `lo..hi` of unit `file` in `role`,
    /// fixed by the expansion that made it: a `macro_rules!` template's
    /// token is `Alone`, as is its `]` (rustc's transcriber), a
    /// substituted identifier or lifetime is `Alone` (and stays one
    /// token), and a copied token or other template delimiter keeps its
    /// source's spacing. Returns the spacing and whether it is
    /// substituted.
    pub(in crate::expand) fn walk(self, mut lo: u32, mut hi: u32, role: Role) -> (Spacing, bool) {
        use super::procedural::server::{physical_spacing, source_spacing, through};
        let mut file = self.file;
        loop {
            let info = &self.infos[file as usize];
            if lo < info.src_len {
                return (physical_spacing(self.units, self.infos, file, hi), false);
            }
            // A token a procedural macro spelled: the spacing it gave, and
            // whether it is still an `NtIdent`.
            let at = info.spelled.partition_point(|t| t.0 < lo);
            if let Some(&(_, spacing, nt)) = info.spelled.get(at).filter(|t| t.0 == lo) {
                return (spacing, nt && role == Role::Token);
            }
            // A substituted identifier or lifetime; a token inside a
            // substituted fragment reads its own origin.
            if role == Role::Token {
                let at = info.metavars.partition_point(|m| m.lo < lo);
                if (info.metavars.get(at)).is_some_and(|m| m.lo == lo && !m.fragment) {
                    return (Spacing::Alone, true);
                }
            }
            let Some(origin) = super::find_origin(info, lo) else {
                return (Spacing::Alone, false);
            };
            if origin.context != INHERIT
                && matches!(role, Role::Token | Role::Close(Delim::Bracket))
            {
                return (Spacing::Alone, false);
            }
            if hi > origin.hi + 1 || lo > origin.hi {
                return (source_spacing(self.units, self.infos, file, lo, hi), false);
            }
            (lo, hi) = through(origin, lo, hi);
            file = origin.file;
        }
    }
}

/// What an image token's spacing is asked for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::expand) enum Role {
    Token,
    Open,
    Close(Delim),
}

/// Prints the substituted fragment at image `range`, rustc's invisible
/// group: its tokens with the spacing their own origins give them.
/// Returns whether its text lexes.
fn print_fragment(
    text: &str,
    (spacings, edition): (Spacings<'_>, Edition),
    range: std::ops::Range<u32>,
    out: &mut String,
) -> bool {
    let Ok(forest) = Forest::build_range(text, range.clone()) else {
        return false;
    };
    let mut inners = Vec::new();
    super::procedural::fragments::inner_fragments(
        spacings.units,
        spacings.infos,
        spacings.file,
        (range.start, range.end),
        &mut inners,
    );
    let inners: Vec<(u32, u32)> = (inners.iter())
        .filter(|i| i.var.fragment)
        .map(|i| (i.lo, i.hi))
        .collect();
    let spacings = Spacings {
        inners: &inners,
        ..spacings
    };
    let roots = forest.roots();
    let to = (Some(spacings), edition);
    print_seq(&forest, text, to, roots.start, roots.end, out);
    true
}

/// The `stringify!` value of a capture's tokens.
pub fn stringify(forest: &Forest, text: &str, spacings: Spacings<'_>, edition: Edition) -> String {
    let mut out = String::new();
    let range = forest.children(0);
    print_seq(
        forest,
        text,
        (Some(spacings), edition),
        range.start,
        range.end,
        &mut out,
    );
    out
}

/// `stringify!` of the siblings `start..end` of `forest`.
pub fn stringify_range(
    forest: &Forest,
    text: &str,
    start: u32,
    end: u32,
    edition: Edition,
) -> String {
    let mut out = String::new();
    print_seq(forest, text, (None, edition), start, end, &mut out);
    out
}

/// Prints the siblings `at..end`.
fn print_seq(
    forest: &Forest,
    text: &str,
    (spacings, edition): (Option<Spacings<'_>>, Edition),
    mut at: u32,
    end: u32,
    out: &mut String,
) {
    while at < end {
        let node = *forest.node(at);
        let next = node.after;
        print_tree(forest, text, (spacings, edition), at, out);
        if next < end {
            if matches!(
                node.kind,
                NodeKind::Token(TokenKind::OuterLineDoc | TokenKind::InnerLineDoc)
            ) {
                out.push('\n');
            } else if spaced(forest, text, (spacings, edition), at, next) {
                out.push(' ');
            }
        }
        at = next;
    }
}

fn print_tree(
    forest: &Forest,
    text: &str,
    (spacings, edition): (Option<Spacings<'_>>, Edition),
    at: u32,
    out: &mut String,
) {
    let node = *forest.node(at);
    match node.kind {
        // Identifiers and lifetimes print their NFC symbols.
        NodeKind::Token(
            TokenKind::Ident | TokenKind::RawIdent | TokenKind::Lifetime | TokenKind::RawLifetime,
        ) => out.push_str(&names::nfc_normalized(&text[node.span.range()])),
        NodeKind::Token(TokenKind::Opaque)
            if spacings.is_some_and(|s| {
                let range = node.span.lo..node.span.hi;
                print_fragment(text, (s, edition), range, out)
            }) => {}
        NodeKind::Token(_) => out.push_str(&text[node.span.range()]),
        NodeKind::Group(delim) => {
            let (open, close) = match delim {
                Delim::Paren => ('(', ')'),
                Delim::Bracket => ('[', ']'),
                Delim::Brace => ('{', '}'),
            };
            out.push(open);
            let children = forest.children(at);
            // rustc spaces a brace group's contents when its source does
            // (the opening brace's `Alone` spacing), on both sides.
            let open_space = !children.is_empty()
                && match spacings.and_then(|s| s.open(forest, at)) {
                    Some(alone) => alone,
                    None => node.span.lo + 1 < forest.node(children.start).span.lo,
                };
            let (start, end) = (children.start, children.end);
            if delim == Delim::Brace && open_space {
                out.push(' ');
                print_seq(forest, text, (spacings, edition), start, end, out);
                out.push(' ');
            } else {
                print_seq(forest, text, (spacings, edition), start, end, out);
            }
            out.push(close);
        }
    }
}

/// Whether a space separates sibling `a` from the following `b`: `a` is
/// `Alone` (the source has whitespace after it) and rustc's
/// `space_between` allows one.
fn spaced(
    forest: &Forest,
    text: &str,
    (spacings, edition): (Option<Spacings<'_>>, Edition),
    a: u32,
    b: u32,
) -> bool {
    let mut left = *forest.node(a);
    let mut right = *forest.node(b);
    // A fragment's last or first token is its group's.
    for (node, start) in [(&mut left, false), (&mut right, true)] {
        if spacings.is_some_and(|s| s.inner((node.span.lo, node.span.hi), start)) {
            node.kind = NodeKind::Token(TokenKind::Opaque);
        }
    }
    let ident = |kind: NodeKind| {
        matches!(
            kind,
            NodeKind::Token(TokenKind::Ident | TokenKind::RawIdent)
        )
    };
    let substituted = match spacings.and_then(|s| s.after(forest, a)) {
        Some((alone, substituted)) => {
            if !alone {
                // Identifiers a capture's spacing would merge are spaced
                // (rustc's `idents_would_merge`).
                return ident(left.kind) && ident(right.kind);
            }
            substituted
        }
        None => {
            if left.span.hi >= right.span.lo
                || text[left.span.hi as usize..right.span.lo as usize].is_empty()
            {
                return false;
            }
            false
        }
    };
    let punct = |kind: NodeKind| match kind {
        NodeKind::Token(TokenKind::Punct(p)) => Some(p),
        _ => None,
    };
    let lp = punct(left.kind);
    let rp = punct(right.kind);
    if lp == Some(Punct::Dot) && rp.is_none() {
        return false;
    }
    if lp == Some(Punct::Dollar) && matches!(right.kind, NodeKind::Token(TokenKind::Ident)) {
        return false;
    }
    if lp.is_none() && matches!(rp, Some(Punct::Comma | Punct::Semi | Punct::Dot)) {
        return false;
    }
    if lp == Some(Punct::Pound) && matches!(right.kind, NodeKind::Group(Delim::Bracket)) {
        return false;
    }
    // An identifier that is not reserved (or a raw one) before `!`:
    // `println!()`, but `if !x`.
    if !substituted && rp == Some(Punct::Not) {
        match left.kind {
            NodeKind::Token(TokenKind::RawIdent) => return false,
            NodeKind::Token(TokenKind::Ident)
                if !super::procedural::print::reserved(&text[left.span.range()], edition) =>
            {
                return false;
            }
            _ => {}
        }
    }
    // An identifier that is not reserved (or `fn`, `Self`, `pub`, or a raw
    // one) before `(`: `f(3)`, `fn(x: u8)`, but `let (a, b)`.
    if !substituted && matches!(right.kind, NodeKind::Group(Delim::Paren)) {
        match left.kind {
            NodeKind::Token(TokenKind::RawIdent) => return false,
            NodeKind::Token(TokenKind::Ident) => {
                let word = &text[left.span.range()];
                let reserved = super::procedural::print::reserved(word, edition);
                if !reserved || matches!(word, "fn" | "Self" | "pub") {
                    return false;
                }
            }
            _ => {}
        }
    }
    true
}
