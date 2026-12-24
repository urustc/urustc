//! Documentation attribute contracts: `#[rustc_doc_primitive]` and the
//! unstable `doc(..)` options, which the reference checks on every
//! enabled attribute owner with the `#[must_use]` pass
//! ([`super::attrs::check_must_use`] reports whichever comes first).
//!
//! Each attribute checks in order. A primitive's documentation needs an
//! actual module (an inline one, a `mod name;` item or a module file's
//! inner attributes), then `rustc_attrs` or an allowance of the macro
//! that spelled its `#`, then no earlier one on the module, then a
//! name-value string. A `doc` attribute takes no `unsafe(..)` wrapper;
//! its `cfg` and `auto_cfg` options need `doc_cfg`, `notable_trait`
//! needs `doc_notable_trait` (or the allowance); a `cfg` option holds
//! one parenthesized predicate that must parse whole before its gated
//! names need their cfg features ([`crate::configuration::Evaluator::documentation`]).
//!
//! `masked` needs `doc_masked` (or the allowance). Without it the error
//! names that feature when the crate requests `doc_cfg`,
//! `doc_notable_trait` or `allow_internal_unstable`, else the missing
//! macro provider (probes, macro-spelled or not). With it, an owner other
//! than an `extern crate` item is the `invalid_doc_attributes` lint at the
//! attribute (located, with its expansion notes), in scan order with the
//! errors.

use std::ops::Range;

use super::{LResult, LintError, Linter, linkage};
use crate::attr::{Attr, AttrInput, AttrItem, AttrKind, Safety};
use crate::configuration::{AttrEffect, Configurer, Effect, Evaluator};
use crate::lexer::{Punct, Token, TokenKind};
use crate::names::{FxMap, node_key, walk};
use crate::syntax::{ItemKind, Kind, NodeId};
use crate::tree::{Delim, NodeKind};

const PRIMITIVE_OWNER: &str = "primitive documentation requires an actual module";
const PRIMITIVE_GATE: &str = "primitive documentation requires rustc_attrs";
const PRIMITIVE_DUPLICATE: &str = "duplicate rustc_doc_primitive attribute";
const PRIMITIVE_FORM: &str = "primitive documentation requires a name-value string";
const PRIMITIVE_STRING: &str = "primitive documentation requires a string literal";
const PRIMITIVE_VALUE: &str = "primitive documentation requires an ordinary string value";
const DOC_UNSAFE: &str = "doc cannot use an unsafe attribute wrapper";
const DOC_OPTION: &str = "documentation option requires its feature or actual macro allowance";
const DOC_CFG_FORM: &str = "doc(cfg) requires one parenthesized predicate";
const DOC_PREDICATE: &str =
    "documentation predicate requires its cfg feature or actual macro allowance";
const DOC_MASKED: &str =
    "doc(masked) requires this crate's doc_masked feature or actual macro allowance";
const MASKED_PROVIDER: &str = "attribute allowance needs an actual macro provider";
pub(super) const MASKED_OWNER: &str =
    "this attribute can only be applied to an `extern crate` item";

/// Bucket of the single-pass attribute owner index ([`LayerIndex`]).
#[derive(Clone, Copy)]
pub(crate) enum LayerKind {
    Doc,
    LaneLimit,
    Unsafe,
    Roles,
    Coroutine,
    Gated,
}

/// Enabled attribute owners pre-indexed in one scan over non-doc captures,
/// avoiding six full-crate walks across `docattrs`, `lanelimits`, `attrlits`,
/// `roles`, `coroutines`, and `internal`.
pub(crate) struct LayerIndex {
    doc: Vec<(u32, NodeId)>,
    lane_limit: Vec<(u32, NodeId)>,
    unsafe_wrap: Vec<(u32, NodeId)>,
    roles: Vec<(u32, NodeId)>,
    coroutine: Vec<(u32, NodeId)>,
    gated: Vec<(u32, NodeId)>,
}

impl LayerIndex {
    fn build(linter: &Linter<'_>) -> LayerIndex {
        let k = linter.k;
        // Precompute only unsettled gated attribute names per crate.
        let unsettled: Vec<crate::names::FxSet<&'static str>> = linter
            .features
            .iter()
            .map(|requested| {
                let requests = |feature: &str| requested.iter().any(|word| word == feature);
                let mut set = crate::names::FxSet::default();
                for &(name, feature) in &super::internal::GATED {
                    // (`thread_local` has an owner and a form to check too.)
                    let ok = requests(feature)
                        && name != "thread_local"
                        && (name != "rustc_paren_sugar" || requests("unboxed_closures"));
                    if !ok {
                        set.insert(name);
                    }
                }
                set
            })
            .collect();
        let mut idx = LayerIndex {
            doc: Vec::new(),
            lane_limit: Vec::new(),
            unsafe_wrap: Vec::new(),
            roles: Vec::new(),
            coroutine: Vec::new(),
            gated: Vec::new(),
        };
        for (file, source) in k.files.iter().enumerate() {
            let file = file as u32;
            let ast = &source.ast;
            let src = source.text.as_str();
            let configured = &source.configured;
            let forest = ast.attr_forest();
            let captures = ast.attr_captures();
            let gated_set = &unsettled[k.crate_of_file(file) as usize];
            let check_gated = !gated_set.is_empty();
            for owner in &configured.owners {
                if !owner.enabled || walk::is_disabled(configured, owner.node) {
                    continue;
                }
                let Kind::Attributed { first, end, .. } = ast.node(owner.node).kind else {
                    continue;
                };
                let mut mask = 0u8;
                for capture in &captures[first as usize..end as usize] {
                    if capture.first < capture.after
                        && matches!(
                            forest.node(capture.first).kind,
                            NodeKind::Token(
                                TokenKind::OuterLineDoc
                                    | TokenKind::InnerLineDoc
                                    | TokenKind::OuterBlockDoc
                                    | TokenKind::InnerBlockDoc
                            )
                        )
                    {
                        continue;
                    }
                    for at in capture.first..capture.after {
                        let node = forest.node(at);
                        if node.kind != NodeKind::Token(TokenKind::Ident) {
                            continue;
                        }
                        let word = &src[node.span.range()];
                        match word {
                            "doc" | "rustc_doc_primitive" => mask |= 1 << 0,
                            "rustc_simd_monomorphize_lane_limit" => mask |= 1 << 1,
                            "unsafe" => mask |= 1 << 2,
                            "lang" | "rustc_diagnostic_item" => mask |= 1 << 3,
                            "coroutine" => mask |= 1 << 4,
                            _ => {}
                        }
                        if check_gated && (mask & (1 << 5)) == 0 && gated_set.contains(word) {
                            mask |= 1 << 5;
                        }
                    }
                }
                if mask == 0 {
                    continue;
                }
                if (mask & (1 << 0)) != 0 {
                    idx.doc.push((file, owner.node));
                }
                if (mask & (1 << 1)) != 0 {
                    idx.lane_limit.push((file, owner.node));
                }
                if (mask & (1 << 2)) != 0 {
                    idx.unsafe_wrap.push((file, owner.node));
                }
                if (mask & (1 << 3)) != 0 {
                    idx.roles.push((file, owner.node));
                }
                if (mask & (1 << 4)) != 0 {
                    idx.coroutine.push((file, owner.node));
                }
                if (mask & (1 << 5)) != 0 {
                    idx.gated.push((file, owner.node));
                }
            }
        }
        idx
    }

    fn list(&self, kind: LayerKind) -> &[(u32, NodeId)] {
        match kind {
            LayerKind::Doc => &self.doc,
            LayerKind::LaneLimit => &self.lane_limit,
            LayerKind::Unsafe => &self.unsafe_wrap,
            LayerKind::Roles => &self.roles,
            LayerKind::Coroutine => &self.coroutine,
            LayerKind::Gated => &self.gated,
        }
    }
}

/// Calls `visit` with each pre-indexed enabled owner's configured attributes
/// for `kind`, in unit and source order.
pub(crate) fn for_indexed_layers(
    linter: &Linter<'_>,
    kind: LayerKind,
    mut visit: impl FnMut(u32, NodeId, &[AttrEffect]) -> LResult<()>,
) -> LResult<()> {
    let index = linter.layer_index.get_or_init(|| LayerIndex::build(linter));
    for &(file, owner) in index.list(kind) {
        let ast = &linter.k.files[file as usize].ast;
        let Kind::Attributed { first, end, .. } = ast.node(owner).kind else {
            continue;
        };
        let attrs = layer_attrs(linter, file, first..end)?;
        visit(file, owner, &attrs)?;
    }
    Ok(())
}

/// The attributes in effect of captures `captures` of unit `file`, under
/// its crate's configuration.
fn layer_attrs(linter: &Linter<'_>, file: u32, captures: Range<u32>) -> LResult<Vec<AttrEffect>> {
    let k = linter.k;
    let source = &k.files[file as usize];
    let state = &linter.expanded.state;
    let config = linkage::crate_config(&linter.expanded.state, k.crate_of_file(file));
    let allowance = |_, _: &str| true;
    let mut ext = state.cfg_ext(file, 0, &allowance);
    if let Some(captured) = &mut ext.captured {
        captured.unit = Some(&source.ast);
    }
    let forest = source.ast.attr_forest();
    let src = source.text.as_str();
    let fail = |offset, message| LintError::new(file, offset, message);
    let mut configurer = Configurer::with_ext(forest, src, config, ext);
    let mut out = Vec::new();
    for id in captures {
        let capture = source.ast.attr_captures()[id as usize];
        let parsed = crate::attr::parse_attribute(forest, src, capture.first, capture.after)
            .map_err(|error| fail(error.offset, error.kind.message()))?;
        if let Some((attr, _)) = parsed {
            (configurer.apply(attr, &mut out))
                .map_err(|error| fail(error.offset, error.kind.message()))?;
        }
    }
    out.retain(|effect| effect.effect == Effect::Keep);
    Ok(out)
}

/// What the documentation contracts know of the crate graph.
struct Docs<'l, 'a> {
    linter: &'l Linter<'a>,
    /// Each module file to its `mod name;` item, `node_key(unit, node)`.
    declared: FxMap<u32, u64>,
    /// The modules whose primitive documentation was seen, by item.
    documented: FxMap<u64, ()>,
    /// The `invalid_doc_attributes` sites so far ([`Scan::masked`]).
    masked: Vec<(u32, NodeId, u32)>,
}

/// The documentation contracts of the crate graph in scan order: the
/// `doc(masked)` attributes of owners other than an `extern crate`, each
/// `(unit, owner, attribute offset)`, before the first violation.
pub struct Scan {
    pub masked: Vec<(u32, NodeId, u32)>,
    pub error: Option<LintError>,
}

/// The first documentation contract violation of the crate graph.
pub fn first_error(linter: &Linter<'_>) -> Scan {
    let k = linter.k;
    let mut docs = Docs {
        linter,
        declared: FxMap::default(),
        documented: FxMap::default(),
        masked: Vec::new(),
    };
    for module in &k.modules {
        let d = k.defs[module.def as usize];
        if matches!(module.body, crate::names::load::Body::FileRoot)
            && d.file != crate::names::NONE
            && d.file != module.file
        {
            docs.declared.insert(module.file, node_key(d.file, d.node));
        }
    }
    let error = for_indexed_layers(linter, LayerKind::Doc, |file, owner, attrs| {
        let source = &k.files[file as usize];
        let forest = source.ast.attr_forest();
        let src = source.text.as_str();
        for effect in attrs {
            let AttrKind::Normal(item) = effect.attr.kind else {
                continue;
            };
            let mut segments = item.path.segments(forest, src);
            match (segments.next(), segments.next()) {
                (Some("rustc_doc_primitive"), None) => {
                    let module = docs.module(file, owner);
                    docs.primitive(file, &effect.attr, item, module)?;
                }
                (Some("doc"), None) => docs.options((file, owner), &effect.attr, item)?,
                _ => {}
            }
        }
        Ok(())
    })
    .err();
    Scan {
        masked: docs.masked,
        error,
    }
}

impl Docs<'_, '_> {
    /// The module an owner layer's attributes document, by item.
    fn module(&self, file: u32, owner: NodeId) -> Option<u64> {
        let ast = &self.linter.k.files[file as usize].ast;
        if owner == ast.root() {
            return self.declared.get(&file).copied();
        }
        let mut item = owner;
        while let Kind::Attributed { owned, .. } = ast.node(item).kind {
            item = owned;
        }
        match ast.node(item).kind {
            Kind::Item(id) if matches!(ast.item(id).kind, ItemKind::Module { .. }) => {
                Some(node_key(file, item.index()))
            }
            _ => None,
        }
    }

    /// Whether the crate of unit `file` requests `feature`, or the macro
    /// that spelled `at` allows it.
    fn allowed(&mut self, file: u32, at: u32, feature: &str) -> bool {
        self.linter.requests(file, feature)
            || self.linter.expanded.state.allows_library(file, at, feature)
    }

    /// The contract of a `doc(masked)` option of `owner` at `at`.
    fn masked(&mut self, (file, owner): (u32, NodeId), at: u32) -> LResult<()> {
        if self.allowed(file, at, "doc_masked") {
            if !self.is_extern_crate(file, owner) {
                self.masked.push((file, owner, at));
            }
            return Ok(());
        }
        let message = if ["doc_cfg", "doc_notable_trait", "allow_internal_unstable"]
            .iter()
            .any(|feature| self.linter.requests(file, feature))
        {
            DOC_MASKED
        } else {
            MASKED_PROVIDER
        };
        Err(LintError::at_unit(file, at, message))
    }

    /// Whether attributed `owner` is an `extern crate` item.
    fn is_extern_crate(&self, file: u32, owner: NodeId) -> bool {
        let ast = &self.linter.k.files[file as usize].ast;
        let mut item = owner;
        while let Kind::Attributed { owned, .. } = ast.node(item).kind {
            item = owned;
        }
        matches!(ast.node(item).kind,
            Kind::Item(id) if matches!(ast.item(id).kind, ItemKind::ExternCrate { .. }))
    }

    /// The contracts of one `#[rustc_doc_primitive]`.
    fn primitive(
        &mut self,
        file: u32,
        attr: &Attr,
        item: AttrItem,
        module: Option<u64>,
    ) -> LResult<()> {
        let at = attr.span.lo;
        let fail = |message| Err(LintError::at_unit(file, at, message));
        let Some(module) = module else {
            return fail(PRIMITIVE_OWNER);
        };
        if !self.allowed(file, at, "rustc_attrs") {
            return fail(PRIMITIVE_GATE);
        }
        if self.documented.insert(module, ()).is_some() {
            return fail(PRIMITIVE_DUPLICATE);
        }
        let AttrInput::Value { first, after } = item.input else {
            return fail(PRIMITIVE_FORM);
        };
        if item.safety == Safety::Unsafe || after != first + 1 {
            return fail(PRIMITIVE_VALUE);
        }
        let source = &self.linter.k.files[file as usize];
        let node = source.ast.attr_forest().node(first);
        match node.kind {
            NodeKind::Token(kind @ (TokenKind::Str | TokenKind::RawStr)) => {
                let token = Token {
                    span: node.span,
                    kind,
                };
                match crate::literal::decode(&source.text, token, &mut Vec::new()) {
                    Ok(_) => Ok(()),
                    Err(error) => fail(error.kind.message()),
                }
            }
            NodeKind::Token(
                TokenKind::Ident
                | TokenKind::RawIdent
                | TokenKind::Integer
                | TokenKind::Float
                | TokenKind::Char
                | TokenKind::Byte
                | TokenKind::ByteStr
                | TokenKind::RawByteStr
                | TokenKind::CStr
                | TokenKind::RawCStr,
            ) => fail(PRIMITIVE_STRING),
            // A captured literal fragment.
            NodeKind::Token(TokenKind::Opaque) => Ok(()),
            _ => fail(PRIMITIVE_VALUE),
        }
    }

    /// The contracts of one `#[doc]` of `owner`: its wrapper, then each
    /// option.
    fn options(
        &mut self,
        (file, owner): (u32, NodeId),
        attr: &Attr,
        item: AttrItem,
    ) -> LResult<()> {
        if item.safety == Safety::Unsafe {
            return Err(LintError::at_unit(file, attr.span.lo, DOC_UNSAFE));
        }
        let AttrInput::Group(group) = item.input else {
            return Ok(());
        };
        let forest = self.linter.k.files[file as usize].ast.attr_forest();
        let options = forest.children(group);
        let mut at = options.start;
        while at < options.end {
            let end = forest.find_sibling(at, options.end, Punct::Comma);
            self.option((file, owner), attr, at..end)?;
            at = end + 1;
        }
        Ok(())
    }

    /// One `doc` option of `owner`, the sibling nodes `nodes`.
    fn option(
        &mut self,
        (file, owner): (u32, NodeId),
        attr: &Attr,
        nodes: Range<u32>,
    ) -> LResult<()> {
        let source = &self.linter.k.files[file as usize];
        let forest = source.ast.attr_forest();
        let src = source.text.as_str();
        let name = forest.node(nodes.start);
        if name.kind != NodeKind::Token(TokenKind::Ident) {
            return Ok(());
        }
        let name = &src[name.span.range()];
        let feature = match name {
            "cfg" | "auto_cfg" => "doc_cfg",
            "notable_trait" => "doc_notable_trait",
            "masked" => return self.masked((file, owner), attr.span.lo),
            _ => return Ok(()),
        };
        let fail = |at, message| Err(LintError::at_unit(file, at, message));
        if !self.allowed(file, attr.span.lo, feature) {
            return fail(attr.span.lo, DOC_OPTION);
        }
        if name != "cfg" {
            return Ok(());
        }
        let group = nodes.start + 1;
        let one = group < nodes.end
            && forest.node(group).group() == Some(Delim::Paren)
            && forest.node(group).after == nodes.end;
        if !one {
            return fail(attr.span.lo, DOC_CFG_FORM);
        }
        let operands = forest.children(group);
        if operands.is_empty() {
            return fail(
                attr.span.hi,
                crate::configuration::CfgErrorKind::ExpectedPredicate.message(),
            );
        }
        let state = &self.linter.expanded.state;
        let allowance = |_, _: &str| true;
        let mut ext = state.cfg_ext(file, 0, &allowance);
        if let Some(captured) = &mut ext.captured {
            captured.unit = Some(&source.ast);
        }
        let config = linkage::crate_config(
            &self.linter.expanded.state,
            self.linter.k.crate_of_file(file),
        );
        let mut predicate = Evaluator::new(forest, src, config)
            .with_ext(ext)
            .documentation();
        if let Err(error) = predicate.predicate(operands.start, operands.end, 1) {
            return fail(error.offset, error.kind.message());
        }
        for &(at, feature) in &predicate.gated {
            if !self.allowed(file, at, feature) {
                return fail(at, DOC_PREDICATE);
            }
        }
        Ok(())
    }
}
