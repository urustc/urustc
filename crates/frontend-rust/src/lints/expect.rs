//! Lint expectations: each lint of an `#[expect(..)]` list is an
//! expectation, which a lint it suppresses fulfills. The reference
//! registers them before the declaration checks, rejecting a lint or group
//! it has no producer for (a tool's too) at the attribute's `#`, body
//! attributes and macro expansions included; after the body lints it
//! reports each unfulfilled one at the attribute as
//! `unfulfilled_lint_expectations` at that lint's level there (warn by
//! default), in definition order, with `: reason`. Under
//! `--cap-lints=allow` neither applies. An expectation of a lint the
//! reference produces and this compiler does not is never reported:
//! whether it held is unknown. `ffi_unwind_calls` fires under
//! `--panic=unwind` only ([`crate::types::foreign::BodyLint`]). The
//! provenance casts and pointer transmutes fulfill theirs
//! ([`super::provenance`]).
//!
//! On rustc's command line none is rejected: one without a producer
//! here is of the kind whose outcome is unknown.

use std::cell::Cell;

use super::{
    LINTS, LResult, Level, Levels, Lint, LintError, LintPath, Linter, elements, is_reason,
    lint_path, named,
};
use crate::attr::{AttrInput, AttrKind};
use crate::configuration::AttrEffect;
use crate::lexer::TokenKind;
use crate::names::{FxMap, NONE, node_key};
use crate::syntax::{Kind, NodeId};
use crate::tree::{Delim, Forest, NodeKind};

/// The lints and groups the reference may find, so an expectation of one
/// may hold (sorted): its verdict on each lint and group rustc 1.98 lists
/// (`rustc -W help`).
pub(super) const EXPECTABLE: [&str; 43] = [
    "ambiguous_derive_helpers",
    "anonymous_parameters",
    "bare_trait_objects",
    "dangerous_implicit_autorefs",
    "dead_code",
    "deprecated",
    "deprecated_in_future",
    "deprecated_safe",
    "deprecated_safe_2024",
    "duplicate_macro_attributes",
    "ellipsis_inclusive_range_patterns",
    "ffi_unwind_calls",
    "future_incompatible",
    "hidden_glob_reexports",
    "implicit_provenance_casts",
    "ineffective_unstable_trait_impl",
    "invalid_atomic_ordering",
    "invalid_doc_attributes",
    "invalid_null_arguments",
    "late_bound_lifetime_arguments",
    "malformed_diagnostic_attributes",
    "malformed_diagnostic_format_literals",
    "misplaced_diagnostic_attributes",
    "missing_debug_implementations",
    "missing_docs",
    "multiple_supertrait_upcastable",
    "non_camel_case_types",
    "overflowing_literals",
    "private_bounds",
    "ptr_to_integer_transmute_in_consts",
    "rust_2018_compatibility",
    "rust_2021_compatibility",
    "rust_2021_incompatible_or_patterns",
    "static_mut_refs",
    "unfulfilled_lint_expectations",
    "unknown_or_malformed_diagnostic_attributes",
    "unreachable_code",
    "unreachable_patterns",
    "unreachable_pub",
    "unsafe_op_in_unsafe_fn",
    "unused_attributes",
    "unused_must_use",
    "unused_visibilities",
];

pub(super) const UNSUPPORTED: &str =
    "unsupported lint expectation requires an implemented lint producer";
const UNFULFILLED: &str = "this lint expectation is unfulfilled";
const ITSELF: &str = "; unfulfilled_lint_expectations cannot be expected";
const SELF_NAME: &str = "unfulfilled_lint_expectations";

/// One expected lint of an `expect` attribute.
#[derive(Debug)]
pub struct Expectation {
    file: u32,
    /// The attribute's `#`; the lint's name on rustc's command line.
    at: u32,
    /// The definition whose levels hold it: the report order.
    owner: u32,
    /// Whether this compiler would know it held: a lint it produces.
    known: bool,
    /// `expect(unfulfilled_lint_expectations)`, which never holds.
    itself: bool,
    reason: Option<String>,
    /// The `unfulfilled_lint_expectations` level where it is written,
    /// once its levels are evaluated.
    level: Option<Level>,
    fulfilled: Cell<bool>,
}

/// What [`super::apply_to`] records of an `expect` attribute.
pub struct Sink<'s> {
    /// Each expectation by its list element, `node_key(file, offset)`.
    pub at: &'s FxMap<u64, u32>,
    pub frames: &'s mut Vec<[u32; LINTS.len()]>,
    /// The expectations the attributes wrote, for their levels.
    pub touched: &'s mut Vec<u32>,
}

impl Sink<'_> {
    /// Records list element `key`'s expectation of lint or group `name`
    /// in `levels`. Returns whether the element sets no level:
    /// `unfulfilled_lint_expectations` cannot be expected.
    pub fn expect(&mut self, levels: &mut Levels, key: u64, name: &str) -> bool {
        let Some(&id) = self.at.get(&key) else {
            return false;
        };
        self.touched.push(id);
        if name == SELF_NAME {
            return true;
        }
        let lints = named(name);
        if !lints.is_empty() {
            let mut frame = match levels.expects {
                NONE => [NONE; LINTS.len()],
                at => self.frames[at as usize],
            };
            for &lint in lints {
                frame[lint as usize] = id;
            }
            levels.expects = self.frames.len() as u32;
            self.frames.push(frame);
        }
        false
    }
}

/// Whether attribute tokens `first..after` hold identifier `word`
/// anywhere: `expect` for the candidates of
/// [`Linter::collect_expectations`].
pub(super) fn names_word(
    forest: &Forest,
    src: &str,
    (first, after): (u32, u32),
    word: &str,
) -> bool {
    (first..after).any(|id| {
        let node = forest.node(id);
        matches!(node.kind, NodeKind::Token(TokenKind::Ident)) && &src[node.span.range()] == word
    })
}

fn names_expect(forest: &Forest, src: &str, first: u32, after: u32) -> bool {
    names_word(forest, src, (first, after), "expect")
}

/// The parenthesized list of an `expect` attribute.
fn expect_list(forest: &Forest, src: &str, effect: &AttrEffect) -> Option<u32> {
    let AttrKind::Normal(item) = effect.attr.kind else {
        return None;
    };
    let mut segments = item.path.segments(forest, src);
    let (Some("expect"), None) = (segments.next(), segments.next()) else {
        return None;
    };
    let AttrInput::Group(group) = item.input else {
        return None;
    };
    (forest.node(group).group() == Some(Delim::Paren)).then_some(group)
}

/// One `expect` attribute before its owner is known: the attributed
/// node, the node it owns, the attribute's `#`, its reason, and its
/// lints as `(element offset, known, itself)`, or whether one is
/// unsupported.
struct Pending {
    file: u32,
    node: NodeId,
    owned: NodeId,
    at: u32,
    reason: Option<String>,
    lints: Vec<(u32, bool, bool)>,
    unsupported: bool,
}

impl Linter<'_> {
    /// Registers the crate's expectations in report order; the first
    /// unsupported one is the error (the module comment's rules).
    pub fn collect_expectations(&mut self) -> LResult<()> {
        if self.silent() {
            return Ok(());
        }
        let k = self.k;
        let hosted = self.expanded.state.config.session.is_some();
        let mut pending = Vec::new();
        for (file, source) in k.files.iter().enumerate() {
            let file = file as u32;
            let (ast, src) = (&source.ast, source.text.as_str());
            let forest = ast.attr_forest();
            let captures = ast.attr_captures();
            let mut expects = false;
            for c in captures {
                for id in c.first..c.after {
                    let node = forest.node(id);
                    let length = node.span.hi - node.span.lo;
                    if (length == 6 || length == 16)
                        && matches!(node.kind, NodeKind::Token(TokenKind::Ident))
                    {
                        match &src[node.span.range()] {
                            "expect" => expects = true,
                            // The names that ask for `unreachable_code`.
                            "unused" | "unreachable_code" => self.asks_unreachable = true,
                            _ => {}
                        }
                    }
                }
            }
            if !expects || self.silent_in(file) {
                continue;
            }
            for node in source.configured.active(ast.nodes().len() as u32) {
                let Kind::Attributed { first, end, owned } =
                    ast.node(NodeId::from_index(node)).kind
                else {
                    continue;
                };
                if !captures[first as usize..end as usize]
                    .iter()
                    .any(|c| names_expect(forest, src, c.first, c.after))
                {
                    continue;
                }
                let node = NodeId::from_index(node);
                for effect in self.node_attrs(file, node)?.iter() {
                    let Some(group) = expect_list(forest, src, effect) else {
                        continue;
                    };
                    let mut p = Pending {
                        file,
                        node,
                        owned,
                        at: effect.attr.span.lo,
                        reason: None,
                        lints: Vec::new(),
                        unsupported: false,
                    };
                    for element in elements(forest, group) {
                        if element.last && is_reason(forest, src, element) {
                            p.reason = self.expanded.state.attr_string(
                                ast,
                                src,
                                file,
                                (element.start + 2, element.end),
                            );
                            continue;
                        }
                        match lint_path(forest, src, element) {
                            Some(LintPath::Name(name))
                                if EXPECTABLE.binary_search(&name).is_ok() =>
                            {
                                let itself = name == SELF_NAME;
                                let known = itself || !named(name).is_empty();
                                p.lints.push((forest.offset(element.start), known, itself));
                            }
                            // A malformed element is the levels' error.
                            None => {}
                            // rustc's command line takes every lint, a
                            // tool's too; whether one without a producer
                            // here held is unknown.
                            Some(_) if hosted => {
                                p.lints.push((forest.offset(element.start), false, false));
                            }
                            Some(_) => p.unsupported = true,
                        }
                    }
                    pending.push(p);
                }
            }
        }
        if pending.is_empty() {
            return Ok(());
        }
        let owners = self.expectation_owners(&pending);
        let unsupported = (pending.iter().zip(&owners))
            .filter(|(p, _)| p.unsupported)
            .map(|(p, &owner)| (owner, p.file, p.at))
            .min();
        if let Some((_, file, at)) = unsupported {
            return Err(LintError::new(file, at, UNSUPPORTED));
        }
        let mut found = Vec::new();
        for (p, &owner) in pending.into_iter().zip(&owners) {
            for &(offset, known, itself) in &p.lints {
                // rustc's place, which its command line's report states.
                let at = if hosted { offset } else { p.at };
                let (file, reason) = (p.file, p.reason.clone());
                let e = Expectation {
                    file,
                    at,
                    owner,
                    known,
                    itself,
                    reason,
                    level: None,
                    fulfilled: Cell::new(false),
                };
                found.push(((owner, file, offset), e));
            }
        }
        found.sort_by_key(|f| f.0);
        for (id, ((_, file, offset), e)) in found.into_iter().enumerate() {
            self.expectation_at
                .insert(node_key(file, offset), id as u32);
            self.expectations.push(e);
        }
        Ok(())
    }

    /// The definition whose levels each pending attribute belongs to: the
    /// crate root's or a module file's for a file root's, an item's own,
    /// else the innermost item around it (a body's attributes), found in
    /// one sweep over each file's item spans.
    fn expectation_owners(&self, pending: &[Pending]) -> Vec<u32> {
        let k = self.k;
        let items: FxMap<u64, u32> = (k
            .own_defs()
            .map(|def| (def as usize, &k.defs[def as usize])))
        .filter(|(_, d)| d.file != NONE && d.node != NONE)
        .map(|(def, d)| (node_key(d.file, d.node), def as u32))
        .collect();
        let module_of: FxMap<u32, u32> = self
            .module_files
            .iter()
            .map(|(&def, &file)| (file, def))
            .collect();
        let mut owners = vec![k.root_def; pending.len()];
        let mut inner = Vec::new();
        for (i, p) in pending.iter().enumerate() {
            let ast = &k.files[p.file as usize].ast;
            if p.node == ast.root() {
                owners[i] = module_of
                    .get(&p.file)
                    .copied()
                    .filter(|_| p.file != 0)
                    .unwrap_or(k.root_def);
            } else if let Some(&def) = items.get(&node_key(p.file, p.owned.index())) {
                owners[i] = def;
            } else {
                inner.push((p.file, ast.node(p.node).span.lo, i));
            }
        }
        if inner.is_empty() {
            return owners;
        }
        inner.sort_unstable();
        // Item spans of those files, outer first at a shared start.
        let mut spans = Vec::new();
        for (def, d) in k
            .own_defs()
            .map(|def| (def as usize, &k.defs[def as usize]))
        {
            if d.file == NONE
                || d.node == NONE
                || inner.binary_search_by_key(&d.file, |q| q.0).is_err()
            {
                continue;
            }
            let ast = &k.files[d.file as usize].ast;
            if (d.node as usize) < ast.nodes().len()
                && matches!(ast.node(NodeId::from_index(d.node)).kind, Kind::Item(_))
            {
                let span = ast.node(NodeId::from_index(d.node)).span;
                spans.push((d.file, span.lo, std::cmp::Reverse(span.hi), def as u32));
            }
        }
        spans.sort_unstable();
        let (mut stack, mut next, mut current) = (Vec::<(u32, u32)>::new(), 0, NONE);
        for &(file, at, i) in &inner {
            if file != current {
                stack.clear();
                current = file;
                while next < spans.len() && spans[next].0 < file {
                    next += 1;
                }
            }
            while next < spans.len() && spans[next].0 == file && spans[next].1 <= at {
                let (_, lo, std::cmp::Reverse(hi), def) = spans[next];
                while stack.last().is_some_and(|&(end, _)| end <= lo) {
                    stack.pop();
                }
                stack.push((hi, def));
                next += 1;
            }
            while stack.last().is_some_and(|&(end, _)| end <= at) {
                stack.pop();
            }
            owners[i] = stack.last().map_or(k.root_def, |&(_, def)| def);
        }
        owners
    }

    /// Records the `unfulfilled_lint_expectations` level of the
    /// expectations `touched` wrote at their final `levels`.
    pub(super) fn settle_expectations(&mut self, touched: &[u32], levels: &Levels) {
        let level = levels.level(Lint::UnfulfilledLintExpectations);
        for &id in touched {
            self.expectations[id as usize].level = Some(level);
        }
    }

    /// Fulfills the expectation that suppressed `lint` at `levels`.
    pub(super) fn fulfill(&self, levels: &Levels, lint: Lint) {
        if levels.expects == NONE {
            return;
        }
        let id = self.frames[levels.expects as usize][lint as usize];
        if let Some(expectation) = self.expectations.get(id as usize) {
            expectation.fulfilled.set(true);
        }
    }

    /// Reports the unfulfilled expectations after the body lints: a
    /// warning each, or the first one denied as the error.
    pub fn report_expectations(&mut self) -> LResult<()> {
        for id in 0..self.expectations.len() {
            let e = &self.expectations[id];
            if e.level.is_some() || e.fulfilled.get() || !e.known {
                continue;
            }
            // Levels not evaluated yet: its owner's.
            let owner = e.owner;
            let levels = self.levels(owner)?;
            let e = &mut self.expectations[id];
            e.level = e
                .level
                .or(Some(levels.level(Lint::UnfulfilledLintExpectations)));
        }
        for e in &self.expectations {
            if e.fulfilled.get() || !e.known {
                continue;
            }
            let mut message = String::from(UNFULFILLED);
            if e.itself {
                message.push_str(ITSELF);
            }
            if let Some(reason) = &e.reason {
                message.push_str(": ");
                message.push_str(reason);
            }
            let level = e.level.unwrap_or(Level::Warn);
            self.report_at(
                level,
                Lint::UnfulfilledLintExpectations,
                LintError::new(e.file, e.at, message),
            )?;
        }
        Ok(())
    }
}
