//! Configuration of a parsed crate.
//!
//! Owners are visited in preorder from the root. Each evaluates its
//! attribute captures in order with the token trees's configurer; the
//! first false cfg fact disables the owner, ends evaluation of its
//! remaining attributes and skips every owner inside it. A disabled
//! owner's subtree is the contiguous node range `start..=node` (postorder
//! construction), so the active map is the complement of a sorted list of
//! disjoint intervals and configuration never walks enabled syntax.
//! Afterwards, only the deferred literals outside disabled subtrees are
//! decoded through literal decoding, in ascending node order.

use std::ops::Range;

use super::{Ast, Kind, NodeId, Owner};
use crate::configuration::Config;
use crate::configuration::{AttrEffect, Configurer, Effect};
use crate::diagnostics::SourceError;
use crate::lexer::{Punct, TokenKind, keyword};
use crate::tree::{Delim, Forest, NodeKind};

/// One evaluated owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnerRecord {
    pub node: NodeId,
    pub enabled: bool,
    /// Its effects in [`Configured::effects`].
    pub effects: (u32, u32),
}

/// One configuration effect: 12 bytes (unit test
/// `crate_payloads_are_compact`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectRecord {
    /// The attribute capture the effect comes from.
    pub capture: u32,
    /// The effect ID of the producing `cfg_attr`, or `u32::MAX` for a
    /// source attribute.
    parent: u32,
    pub effect: Effect,
}

impl EffectRecord {
    pub fn parent(self) -> Option<u32> {
        (self.parent != u32::MAX).then_some(self.parent)
    }
}

/// The configuration facts of a crate.
#[derive(Debug, Default)]
pub struct Configured {
    /// Evaluated owners in traversal (preorder) order.
    pub owners: Vec<OwnerRecord>,
    /// Every effect, in one dense array; IDs are indices.
    pub effects: Vec<EffectRecord>,
    /// Disabled subtrees as sorted, disjoint node ranges.
    pub disabled: Vec<Range<u32>>,
    /// Those nodes as a bit set.
    disabled_bits: Vec<u64>,
    /// The nodes before this ID have had their deferred literals decoded
    /// or kept disabled (configures appended syntax incrementally).
    literals_from: u32,
    /// Subtrees removed after configuration, not yet in `disabled`.
    removed: Vec<Range<u32>>,
    /// `(owner node, attribute offset)` of each kept `#[link(.., cfg(..))]`
    /// of an enabled owner, in configuration order: the `link_cfg` gate
    /// covers every attribute owner, as rustc's attribute parser does.
    pub link_cfgs: Vec<(u32, u32)>,
}

impl Configured {
    /// The active node IDs, ascending.
    pub fn active(&self, node_count: u32) -> impl Iterator<Item = u32> + '_ {
        let mut gaps = Vec::with_capacity(self.disabled.len() + 1);
        let mut at = 0;
        for range in &self.disabled {
            gaps.push(at..range.start);
            at = range.end;
        }
        gaps.push(at..node_count);
        gaps.into_iter().flatten()
    }

    /// Queues the subtree `range` for removal after configuration: an
    /// item an attribute macro removes (attribute checking's `#[test]`).
    /// Its collection never revisits it; [`Configured::settle_removed`]
    /// disables it.
    pub fn remove_later(&mut self, range: Range<u32>) {
        self.removed.push(range);
    }

    /// Keeps the last node `slot` of a queued removal: an attribute
    /// macro's output takes the removed entry's place (source derives).
    pub fn keep_slot(&mut self, slot: u32) {
        for range in &mut self.removed {
            if range.end == slot + 1 {
                range.end = slot;
            }
        }
    }

    /// Whether node `id` is disabled.
    #[inline]
    pub fn is_disabled(&self, id: u32) -> bool {
        (self.disabled_bits.get(id as usize >> 6)).is_some_and(|word| word >> (id & 63) & 1 != 0)
    }

    /// Adds the nodes of `range` to the bit set.
    fn mark_disabled(&mut self, range: Range<u32>) {
        if range.start >= range.end {
            return;
        }
        let needed = (range.end as usize - 1) / 64 + 1;
        if self.disabled_bits.len() < needed {
            self.disabled_bits.resize(needed, 0);
        }
        let (lo, hi) = (range.start as usize, range.end as usize);
        let mut w = lo >> 6;
        while (w << 6) < hi {
            let from = lo.max(w << 6) - (w << 6);
            let to = hi.min((w << 6) + 64) - (w << 6);
            let mask = (u64::MAX >> (64 - (to - from))) << from;
            self.disabled_bits[w] |= mask;
            w += 1;
        }
    }

    /// Disables the queued removals with one sort and one merge with the
    /// disabled subtrees they contain, so the list stays sorted and
    /// disjoint without shifting it once per removal.
    pub fn settle_removed(&mut self) {
        if self.removed.is_empty() {
            return;
        }
        let mut removed = std::mem::take(&mut self.removed);
        for range in &removed {
            self.mark_disabled(range.clone());
        }
        removed.sort_unstable_by_key(|range| range.start);
        let disabled = std::mem::take(&mut self.disabled);
        let mut merged: Vec<Range<u32>> = Vec::with_capacity(disabled.len() + removed.len());
        let (mut a, mut b) = (
            disabled.into_iter().peekable(),
            removed.into_iter().peekable(),
        );
        while let Some(next) = match (a.peek(), b.peek()) {
            (Some(x), Some(y)) if y.start < x.start => b.next(),
            (Some(_), _) => a.next(),
            (None, _) => b.next(),
        } {
            match merged.last_mut() {
                Some(last) if next.start < last.end => last.end = last.end.max(next.end),
                _ => merged.push(next),
            }
        }
        self.disabled = merged;
    }
}

/// Evaluates the owners of `ast` under `config` and decodes the active
/// literals.
pub fn configure(ast: &mut Ast, src: &str, config: &Config) -> Result<Configured, SourceError> {
    let mut configured = Configured::default();
    configure_more(ast, src, config, &mut configured, 0, None)?;
    Ok(configured)
}

/// Evaluates the owners from `owners_from` on, which generated syntax
/// appended after `configured` was computed, and decodes the newly
/// active literals.
pub fn configure_more(
    ast: &mut Ast,
    src: &str,
    config: &Config,
    configured: &mut Configured,
    owners_from: usize,
    ext: Option<crate::configuration::Ext<'_>>,
) -> Result<(), SourceError> {
    let disabled_before = configured.disabled.len();
    if owners_from < ast.owners.len() {
        configure_owners(ast, src, config, configured, owners_from, ext)?;
    }
    let from = configured.literals_from;
    configured.literals_from = ast.nodes.len() as u32;
    if configured.disabled.len() > disabled_before {
        retail_blocks(ast, &configured.disabled, from);
    }
    decode_active_literals(ast, src, &configured.disabled, from)?;
    obsolete_ranges(ast, src, config, &configured.disabled, from)?;
    match unfit_items(ast, &configured.disabled, from, false).next() {
        Some(unfit) => Err(SourceError::new(unfit.offset, unfit.kind.message())),
        None => Ok(()),
    }
}

/// Whether the attribute of the sibling nodes `range` configures nothing
/// and is well formed: a comment, or one name and its arguments or
/// value. The others are read whole.
fn is_plain(forest: &Forest, src: &str, range: Range<u32>) -> bool {
    let head = forest.node(range.start);
    match head.kind {
        NodeKind::Token(
            TokenKind::OuterLineDoc
            | TokenKind::InnerLineDoc
            | TokenKind::OuterBlockDoc
            | TokenKind::InnerBlockDoc,
        ) => return true,
        NodeKind::Token(TokenKind::Punct(Punct::Pound)) => {}
        _ => return false,
    }
    let inner = u32::from(forest.is_punct_in(range.start + 1, &range, Punct::Not));
    let bracket = range.start + 1 + inner;
    if !range.contains(&bracket) || forest.node(bracket).group() != Some(Delim::Bracket) {
        return false;
    }
    let item = forest.children(bracket);
    if item.is_empty() {
        return false;
    }
    let name = forest.node(item.start);
    let word = &src[name.span.range()];
    let input = item.start + 1;
    name.kind == NodeKind::Token(TokenKind::Ident)
        && !matches!(word, "cfg" | "cfg_attr" | "link")
        && keyword(word.as_bytes()).is_none()
        && (input == item.end
            || forest.node(input).group().is_some() && forest.node(input).after == item.end
            || forest.node(input).is_punct(Punct::Eq) && input + 1 < item.end)
}

/// Evaluates the owners from `owners_from` on.
fn configure_owners(
    ast: &mut Ast,
    src: &str,
    config: &Config,
    configured: &mut Configured,
    owners_from: usize,
    ext: Option<crate::configuration::Ext<'_>>,
) -> Result<(), SourceError> {
    let mut order: Vec<Owner> = ast.owners[owners_from..].to_vec();
    // Preorder: an owner precedes the owners inside it, which start no
    // earlier and end before it.
    order.sort_unstable_by(|a, b| {
        a.start
            .cmp(&b.start)
            .then(b.node.index().cmp(&a.node.index()))
    });
    let view: &Ast = ast;
    let mut configurer = match ext {
        Some(ext) => {
            // A fresh copy, whose unit borrows `ast` (a pattern's binding
            // keeps the argument's lifetime).
            let mut ext: crate::configuration::Ext<'_> = ext;
            if let Some(captured) = &mut ext.captured {
                captured.unit = Some(view);
            }
            Configurer::with_ext(view.attr_forest(), src, config, ext)
        }
        None => Configurer::new(view.attr_forest(), src, config),
    };
    let mut scratch: Vec<AttrEffect> = Vec::new();
    // The kept `#[link(..)]` attributes of the current owner.
    let mut links: Vec<crate::attr::Attr> = Vec::new();
    let mut skip_through: Option<u32> = None;
    let from = configured.literals_from;
    // The outermost owners an attribute macro may replace, in order, when
    // some item may be unfit.
    let unfit = !ast.unfit_from(from).is_empty();
    let mut replaced: Vec<Range<u32>> = Vec::new();
    for owner in order {
        let node = owner.node.index();
        if let Some(last) = skip_through {
            if node <= last {
                continue;
            }
            skip_through = None;
        }
        let Kind::Attributed { first, end, .. } = ast.nodes[node as usize].kind else {
            unreachable!("an owner is an attributed node");
        };
        let effects_start = configured.effects.len() as u32;
        let mut enabled = true;
        let mut candidate = false;
        for capture_id in first..end {
            let capture = ast.attr_captures[capture_id as usize];
            if !unfit && is_plain(view.attr_forest(), src, capture.first..capture.after) {
                configured.effects.push(EffectRecord {
                    capture: capture_id,
                    parent: u32::MAX,
                    effect: Effect::Keep,
                });
                continue;
            }
            let (attr, _) =
                crate::attr::parse_attribute(ast.attr_forest(), src, capture.first, capture.after)
                    .map_err(SourceError::from)?
                    .expect("a capture holds one attribute");
            scratch.clear();
            let base = configured.effects.len() as u32;
            enabled = configurer
                .apply_until_disabled(attr, &mut scratch)
                .map_err(SourceError::from)?;
            candidate |= unfit
                && crate::expand::attrs::has_candidate(
                    view.attr_forest(),
                    src,
                    &scratch,
                    config.no_prelude,
                );
            for effect in &scratch {
                if effect.effect == Effect::Keep
                    && crate::configuration::is_link(view.attr_forest(), src, &effect.attr)
                {
                    links.push(effect.attr);
                }
            }
            configured
                .effects
                .extend(scratch.iter().map(|effect| EffectRecord {
                    capture: capture_id,
                    parent: effect.parent.map_or(u32::MAX, |parent| parent + base),
                    effect: effect.effect,
                }));
            if !enabled {
                break;
            }
        }
        // An enabled owner's `#[link(..)]` arguments (the reference
        // checks them as it configures the crate).
        for attr in links.drain(..) {
            if enabled && configurer.check_link(attr).map_err(SourceError::from)? {
                configured.link_cfgs.push((node, attr.span.lo));
            }
        }
        configured.owners.push(OwnerRecord {
            node: owner.node,
            enabled,
            effects: (effects_start, configured.effects.len() as u32),
        });
        if !enabled {
            configured.mark_disabled(owner.start..node + 1);
            configured.disabled.push(owner.start..node + 1);
            skip_through = Some(node);
        } else if candidate && replaced.last().is_none_or(|outer| outer.end <= node) {
            replaced.push(owner.start..node + 1);
        }
    }
    if !replaced.is_empty() {
        let first = ast.unfit.partition_point(|unfit| unfit.node < from);
        for unfit in &mut ast.unfit[first..] {
            unfit.late |= within(&replaced, unfit.node);
        }
    }
    Ok(())
}

/// The active items from node `from` on that break their owner's
/// definition rule; `late` asks for those judged after expansion or for
/// the others.
pub(crate) fn unfit_items<'a>(
    ast: &'a Ast,
    disabled: &'a [Range<u32>],
    from: u32,
    late: bool,
) -> impl Iterator<Item = super::Unfit> + 'a {
    (ast.unfit_from(from).iter())
        .filter(move |unfit| unfit.late == late && !within(disabled, unfit.node))
        .copied()
}

/// Rejects the first active `...` range pattern from node `from` on in
/// edition 2021 and later, as configuration reaches it (before any
/// expansion error, never in disabled syntax); earlier editions lint them
/// as typing reaches them.
fn obsolete_ranges(
    ast: &Ast,
    src: &str,
    config: &Config,
    disabled: &[Range<u32>],
    from: u32,
) -> Result<(), SourceError> {
    if !config.edition.at_least_2021() {
        return Ok(());
    }
    let Some(&id) = (ast.ellipsis_ranges_from(from).iter()).find(|&&id| !within(disabled, id))
    else {
        return Ok(());
    };
    let message = if config.edition.at_least_2024() {
        "obsolete range pattern is unavailable in edition 2024"
    } else {
        "obsolete range pattern is unavailable in edition 2021"
    };
    let at = ast.ellipsis_offset(src, NodeId::from_index(id));
    Err(SourceError::new(at, message))
}

/// Whether node `id` lies in one of the sorted, disjoint `ranges`.
fn within(ranges: &[Range<u32>], id: u32) -> bool {
    let at = ranges.partition_point(|range| range.start <= id);
    at > 0 && ranges[at - 1].contains(&id)
}

/// The blocks from node `from` on whose tail, or whose trailing
/// statements, configuration disabled take their last active statement
/// as their tail when it is an expression statement without `;` (rustc's
/// `lower_block` takes a block's last `StmtKind::Expr` as its value: a
/// `#[cfg(not(..))] { .. }` before a stripped `#[cfg(..)] { .. }` tail,
/// core's `fmt/num.rs` `impl_Display`).
fn retail_blocks(ast: &mut Ast, disabled: &[Range<u32>], from: u32) {
    for id in from..ast.nodes.len() as u32 {
        let Kind::Block { stmts, tail, .. } = ast.nodes[id as usize].kind else {
            continue;
        };
        if tail.is_some_and(|t| !within(disabled, t.index())) {
            continue;
        }
        let items = ast.list(stmts);
        let mut at = items.len();
        let mut found = None;
        while at > 0 {
            at -= 1;
            let stmt = items[at];
            match ast.nodes[stmt as usize].kind {
                _ if within(disabled, stmt) => {}
                Kind::Statement { expr, .. } if within(disabled, expr.index()) => {}
                Kind::Statement { expr, semi: false } => {
                    found = Some(expr);
                    break;
                }
                _ => break,
            }
        }
        // Only a block whose disabled syntax ends it changes.
        if let Some(expr) = found
            && (tail.is_some() || at + 1 < items.len())
        {
            ast.retail_block(NodeId::from_index(id), at, expr);
        }
    }
}

/// Decodes the deferred literals of nodes `from..` outside `disabled`, in
/// ascending node order, and makes their nodes literal nodes. Earlier
/// deferred literals are disabled ones a previous pass kept; they stay.
fn decode_active_literals(
    ast: &mut Ast,
    src: &str,
    disabled: &[Range<u32>],
    from: u32,
) -> Result<(), SourceError> {
    let mut kept = std::mem::take(&mut ast.deferred);
    let split = kept.partition_point(|&id| id < from);
    let fresh = kept.split_off(split);
    let mut scratch = Vec::new();
    let mut gap = disabled.partition_point(|range| range.end <= from);
    for &id in &fresh {
        while gap < disabled.len() && disabled[gap].end <= id {
            gap += 1;
        }
        if gap < disabled.len() && disabled[gap].contains(&id) {
            kept.push(id);
            continue;
        }
        let node = ast.nodes[id as usize];
        let Kind::DeferredLiteral(kind) = node.kind else {
            unreachable!("a deferred literal node");
        };
        let token = crate::lexer::Token {
            span: node.span,
            kind,
        };
        let lit = ast
            .decode_literal(src, token, &mut scratch)
            .map_err(SourceError::from)?;
        ast.nodes[id as usize].kind = Kind::Literal(lit);
    }
    ast.deferred = kept;
    Ok(())
}
