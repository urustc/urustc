//! Library API stability across source providers (PA31).
//!
//! A `staged_api` crate's `#[stable(feature = ..)]`,
//! `#[unstable(feature = .., implied_by = .., old_name = ..)]` and
//! `rustc_const_(un)stable` attributes define its library features; each
//! `#[unstable]` declaration keeps its policy, which the metadata artifact
//! publishes for its published declarations ([`crate::metadata`]).
//!
//! After name resolution, before the item attribute contracts, a crate
//! checks its `#![feature(..)]` requests in order: an
//! imported or own `old_name` is diagnosed with its replacement, and a
//! request must name a language feature ([`super::language_features`])
//! or a library feature the crate or its graph defines. Then the first
//! path or import (by position) naming an imported unstable declaration
//! is an error unless the crate requests its feature or the feature named
//! by its `implied_by` (one step, not transitively).
//!
//! The work is one attribute pass over the definitions of a
//! `staged_api` crate and one pass over the resolved references and
//! import bindings when the graph publishes unstable declarations;
//! otherwise nothing.

use super::language_features::is_language_feature;
use crate::attr::{AttrInput, AttrKind};
use crate::lexer::Punct;
use crate::lints::{LResult, LintError, Linter};
use crate::names::{DefKind, FxMap, NONE, Origin, Target, walk};
use crate::syntax::{ItemKind, Kind, NodeId};
use crate::tree::ident_name;

/// An unstable declaration's policy.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Unstable {
    pub feature: String,
    /// A feature whose request also grants this one.
    pub implied_by: Option<String>,
    /// The feature's former name, whose request is diagnosed.
    pub old_name: Option<String>,
}

/// A crate's own stability facts.
#[derive(Debug, Default)]
pub struct Stability {
    /// The library features its stability attributes define, in first
    /// appearance order.
    pub defined: Vec<String>,
    /// Each `#[unstable]` declaration's policy, in definition order.
    pub unstable: Vec<(u32, Unstable)>,
    /// Each `#[rustc_const_unstable]` function's and trait's, whose calls
    /// in const contexts need the feature.
    pub const_unstable: Vec<(u32, Unstable)>,
    /// Each own trait marked `#[rustc_const_stable]`, in definition order.
    pub const_stable: Vec<u32>,
    /// Each `const` trait impl block and whether its own attribute makes
    /// it const-stable (`None` without one)
    /// ([`super::impl_stability::check_constness`]).
    pub const_impls: Vec<(u32, Option<bool>)>,
}

/// What a declaration's own attributes say of its uses.
#[derive(Clone, Debug, Default)]
pub struct Policies {
    pub used: Option<Unstable>,
    pub constant: Option<Unstable>,
    /// `#[rustc_const_stable]`.
    pub const_stable: bool,
}

impl Policies {
    /// Whether the attributes state any.
    fn any(&self) -> bool {
        self.used.is_some() || self.constant.is_some() || self.const_stable
    }

    /// The policies attributes `attrs` of a unit's forest and text state.
    pub fn of(forest: &crate::tree::Forest, src: &str, attrs: &[crate::cfg::AttrEffect]) -> Self {
        let mut policies = Policies::default();
        attrs_policy(forest, src, attrs, &mut Defined::default(), &mut policies);
        policies
    }
}

impl Unstable {
    /// Whether a crate whose requests are `requested` may use what it
    /// marks (`implied_by` one step, not transitively).
    pub fn granted<S: std::borrow::Borrow<str> + std::hash::Hash + Eq>(
        &self,
        requested: &FxMap<S, ()>,
    ) -> bool {
        requested.contains_key(self.feature.as_str())
            || (self.implied_by.as_deref()).is_some_and(|name| requested.contains_key(name))
    }

    /// The error of a use without the feature.
    pub fn denial(&self) -> String {
        let feature = &self.feature;
        format!("use of unstable library API requires feature `{feature}`")
    }
}

/// The stability attributes that define a library feature.
const ATTRS: [&str; 5] = [
    "stable",
    "unstable",
    "rustc_const_stable",
    "rustc_const_unstable",
    "rustc_default_body_unstable",
];

/// Collects the crate's stability, then checks its feature requests and
/// its uses of imported unstable declarations.
pub fn check(linter: &mut Linter<'_>) -> LResult<()> {
    let requests = requested(linter)?;
    if requests.iter().any(|name| name == "staged_api") {
        linter.stability = collect(linter)?;
    }
    // An ordinary crate's requests and wide types are checked too (PA41).
    check_requests(linter, &requests)?;
    check_wide_types(linter)?;
    let mut imported = linter.k.imported.graph.crates.iter();
    if !imported.any(|artifact| artifact.stability().has_unstable()) {
        return Ok(());
    }
    check_uses(linter, &requests)
}

const WIDE_FLOAT: &str =
    "wide floating type requires its feature or actual literal macro allowance";

/// A crate's `f16` and `f128` types need their feature or the expanding
/// macro's allowance: the reference reports the first such type path
/// after the feature requests, before the attribute contracts (PA31
/// `loop171/wide`; an ordinary crate's since PA41, whose literals remain
/// the typer's).
fn check_wide_types(linter: &Linter<'_>) -> LResult<()> {
    use crate::expand::Allowance;
    let k = linter.k;
    // Each crate of a whole graph requests its own (PA45 audit).
    let gated = |file: u32, feature: &str| !linter.requests(file, feature);
    if !(0..k.files.len() as u32).any(|f| gated(f, "f16") || gated(f, "f128")) {
        return Ok(());
    }
    // A suffixed literal first, anywhere in the crate (PA41: `fn f(x: f16)
    // {} const C: f128 = 1.0_f128;` reports the literal).
    if let Some((file, at)) = first_wide_literal(linter) {
        return Err(LintError::new(file, at, WIDE_FLOAT));
    }
    let primitive = |name: &str| {
        crate::names::PRIMITIVES
            .iter()
            .position(|p| *p == name)
            .map_or(NONE, |i| k.primitives[i])
    };
    let (f16, f128) = (primitive("f16"), primitive("f128"));
    let mut first: Option<(u32, u32)> = None;
    for r in &k.refs {
        let Target::Def(def) = r.target else {
            continue;
        };
        if r.ns != crate::names::Ns::Type || def == NONE || (def != f16 && def != f128) {
            continue;
        }
        let (feature, allowance) = if def == f16 {
            ("f16", Allowance::F16)
        } else {
            ("f128", Allowance::F128)
        };
        let at = k.files[r.file as usize]
            .ast
            .node(NodeId::from_index(r.node))
            .span
            .lo;
        if first.is_none_or(|f| (r.file, at) < f)
            && gated(r.file, feature)
            && !linter.expanded.state.allows(r.file, at, allowance)
        {
            first = Some((r.file, at));
        }
    }
    match first {
        Some((file, at)) => Err(LintError::new(file, at, WIDE_FLOAT)),
        None => Ok(()),
    }
}

/// The first active float literal suffixed with a gated width its
/// expansion does not allow, by position. The literal tables are scanned
/// first; only a file holding one scans its nodes.
fn first_wide_literal(linter: &Linter<'_>) -> Option<(u32, u32)> {
    use crate::expand::Allowance;
    use crate::literal::FloatTy;
    use crate::syntax::{Kind, LitValue};
    let state = &linter.expanded.state;
    for (file, source) in linter.k.files.iter().enumerate() {
        let file = file as u32;
        let ast = &source.ast;
        let widths: Vec<FloatTy> = [(FloatTy::F16, "f16"), (FloatTy::F128, "f128")]
            .into_iter()
            .filter_map(|(width, feature)| (!linter.requests(file, feature)).then_some(width))
            .collect();
        if widths.is_empty() || !ast.has_float_suffix(&widths) {
            continue;
        }
        let literal = ast.nodes().iter().enumerate().filter_map(|(node, n)| {
            let Kind::Literal(lit) = n.kind else {
                return None;
            };
            let allowance = match ast.literal(lit) {
                LitValue::Float { ty: Some(t), .. } if widths.contains(t) => match t {
                    FloatTy::F16 => Allowance::F16,
                    _ => Allowance::F128,
                },
                _ => return None,
            };
            let at = n.span.lo;
            (!walk::is_disabled(&source.configured, NodeId::from_index(node as u32))
                && !state.allows(file, at, allowance))
            .then_some(at)
        });
        if let Some(at) = literal.min() {
            return Some((file, at));
        }
    }
    None
}

/// What each crate's features allow the destructions of its const-checked
/// bodies (rustc's gates are per crate, PA45 audit).
#[derive(Debug, Default)]
pub struct ConstDrops {
    /// Each crate of the graph, the root first.
    crates: Vec<CrateDrops>,
    /// The `const fn`s of the `staged_api` crates that are checked after
    /// drop elaboration, sorted.
    staged: Vec<u32>,
}

#[derive(Clone, Copy, Debug)]
struct CrateDrops {
    /// `#![feature(const_precise_live_drops)]`.
    precise: bool,
    staged: bool,
    /// [`crate::types::runs_destructors`].
    destruct: bool,
}

impl ConstDrops {
    /// Whether const-checked body `def` of crate `krate` (a `const fn`
    /// when `const_fn`, otherwise an initializer) is checked after drop
    /// elaboration (`const_precise_live_drops`, PA32; `rustc_const_eval`'s
    /// `post_drop_elaboration::checking_enabled`): with the crate's
    /// feature, every const-checked body, except that a `staged_api`
    /// crate's `const fn` that is safe to expose on stable (recursively
    /// const-checked) needs `#[rustc_allow_const_fn_unstable(
    /// const_precise_live_drops)]`.
    pub fn precise(&self, krate: u32, def: u32, const_fn: bool) -> bool {
        let own = self.crates[krate as usize];
        own.precise && !(own.staged && const_fn && self.staged.binary_search(&def).is_err())
    }

    /// Whether crate `krate`'s constants may run a `const` destructor.
    pub fn destructs(&self, krate: u32) -> bool {
        self.crates[krate as usize].destruct
    }
}

/// The graph's [`ConstDrops`]: one attribute read per sourced `const fn`
/// of a `staged_api` crate that requests `const_precise_live_drops`,
/// otherwise its crates' features alone.
pub fn const_drops(linter: &Linter<'_>) -> LResult<ConstDrops> {
    let k = linter.k;
    let crates: Vec<CrateDrops> = (0..=k.guests.len() as u32)
        .map(|krate| {
            let root = k.modules[k.root_of_crate(krate) as usize].file;
            CrateDrops {
                precise: linter.requests(root, "const_precise_live_drops"),
                staged: linter.requests(root, "staged_api"),
                destruct: crate::types::runs_destructors(
                    k,
                    krate,
                    linter.requests(root, "const_destruct"),
                ),
            }
        })
        .collect();
    let mut staged = Vec::new();
    if crates.iter().any(|own| own.precise && own.staged) {
        for (def, d) in k
            .own_defs()
            .map(|def| (def as usize, &k.defs[def as usize]))
        {
            let def = def as u32;
            if d.file == NONE || d.kind != DefKind::Function || k.imported.contains(def) {
                continue;
            }
            let ast = &k.files[d.file as usize].ast;
            let crate::syntax::Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
                continue;
            };
            let crate::syntax::ItemKind::Function(sig) = ast.item(id).kind else {
                continue;
            };
            let own = crates[k.crate_of_file(d.file) as usize];
            if sig.is_const
                && sig.body.is_some()
                && own.precise
                && own.staged
                && !exposed(linter, def)?
            {
                staged.push(def);
            }
        }
    }
    Ok(ConstDrops { crates, staged })
}

/// Whether `const fn` `def` of a `staged_api` crate is recursively
/// const-checked without the precise drops (rustc's
/// `enforce_recursive_const_stability` and `rustc_allow_const_fn_unstable`;
/// `lookup_const_stability` in `rustc_passes/src/stability.rs`): it is
/// safe to expose on stable (const-stable, `rustc_const_stable_indirect`,
/// or unmarked: an unmarked one under a regular `#[unstable]` is
/// indirectly stable, one in an impl or trait has the block's const
/// stability) and does not allow `const_precise_live_drops`. A regular
/// stability inherited from an enclosing module is not read: it decides
/// only an unmarked `const fn` in a const-unstable block (core has none).
fn exposed(linter: &Linter<'_>, def: u32) -> LResult<bool> {
    let own = const_attrs(linter, def)?;
    if own.allows {
        return Ok(false);
    }
    if own.stable || own.unstable {
        return Ok(own.stable || own.indirect);
    }
    if own.regular_unstable {
        return Ok(true);
    }
    let k = linter.k;
    let mut scope = k.defs[def as usize].scope;
    while scope != NONE {
        let sc = k.scopes[scope as usize];
        match sc.kind {
            crate::names::ScopeKind::AssocItem => scope = sc.parent,
            crate::names::ScopeKind::Impl | crate::names::ScopeKind::Trait => {
                let Some(block) = linter.block_self(scope) else {
                    break;
                };
                let block = const_attrs(linter, block)?;
                return Ok(!block.unstable || block.indirect);
            }
            _ => break,
        }
    }
    Ok(true)
}

/// A definition's own const stability attributes.
#[derive(Default)]
struct ConstAttrs {
    stable: bool,
    unstable: bool,
    indirect: bool,
    regular_unstable: bool,
    /// `#[rustc_allow_const_fn_unstable(const_precise_live_drops)]`.
    allows: bool,
}

fn const_attrs(linter: &Linter<'_>, def: u32) -> LResult<ConstAttrs> {
    let k = linter.k;
    let (own, inner) = linter.item_attr_files(def)?;
    let mut out = ConstAttrs::default();
    for (file, attrs) in std::iter::once((k.defs[def as usize].file, own)).chain(inner) {
        let source = &k.files[file as usize];
        let (forest, src) = (source.ast.attr_forest(), source.text.as_str());
        for effect in attrs.iter() {
            let AttrKind::Normal(item) = effect.attr.kind else {
                continue;
            };
            let is = |name: &str| item.path.is_word(forest, src, name);
            out.stable |= is("rustc_const_stable");
            out.unstable |= is("rustc_const_unstable");
            out.indirect |= is("rustc_const_stable_indirect");
            out.regular_unstable |= is("unstable");
        }
        out.allows |= crate::names::walk::lists_word(
            &source.ast,
            src,
            &attrs,
            "rustc_allow_const_fn_unstable",
            "const_precise_live_drops",
        );
    }
    Ok(out)
}

/// The crate's `#![feature(..)]` requests in order.
pub(super) fn requested(linter: &Linter<'_>) -> LResult<Vec<String>> {
    requested_in(linter, 0)
}

/// The feature requests of the crate whose root module is `root` (PA33:
/// a whole-graph guest's own).
pub(crate) fn requested_in(linter: &Linter<'_>, root: u32) -> LResult<Vec<String>> {
    let k = linter.k;
    let module = &k.modules[root as usize];
    let source = &k.files[module.file as usize];
    let forest = source.ast.attr_forest();
    let src = source.text.as_str();
    let mut out = Vec::new();
    let def = if root == 0 { k.root_def } else { module.def };
    for effect in linter.item_attrs(def)?.iter() {
        let AttrKind::Normal(item) = effect.attr.kind else {
            continue;
        };
        let AttrInput::Group(group) = item.input else {
            continue;
        };
        if !item.path.is_word(forest, src, "feature") {
            continue;
        }
        for id in forest.children(group) {
            if let Some((name, _)) = ident_name(src, forest.node(id)) {
                out.push(name.to_owned());
            }
        }
    }
    Ok(out)
}

/// The stability attributes of the root and each sourced definition.
fn collect(linter: &Linter<'_>) -> LResult<Stability> {
    let k = linter.k;
    let mut stability = Stability::default();
    // One attribute read per item node (a struct and its constructor,
    // a variant's two namespaces), as an index into what they state (most
    // state nothing, the first).
    let mut read: FxMap<u64, u32> = FxMap::default();
    let mut stated = vec![Policies::default()];
    let mut defined = Defined::default();
    // The crate's own feature (`#![unstable(feature = ..)]`) is defined,
    // not a declaration's policy.
    attrs_of(linter, k.root_def, &mut defined)?;
    for def in k.own_defs() {
        let d = k.defs[def as usize];
        if d.file == NONE
            || def == k.root_def
            || k.imported.contains(def)
            || matches!(
                d.kind,
                DefKind::Generic
                    | DefKind::Local
                    | DefKind::Parameter
                    | DefKind::Label
                    | DefKind::Lifetime
            )
        {
            continue;
        }
        let key = crate::names::node_key(d.file, d.node);
        let at = match read.get(&key) {
            Some(&at) => at,
            None => {
                let policies = attrs_of(linter, def, &mut defined)?;
                let mut at = 0;
                if policies.any() {
                    at = stated.len() as u32;
                    stated.push(policies);
                }
                read.insert(key, at);
                at
            }
        };
        let policies = &stated[at as usize];
        if let Some(policy) = &policies.used {
            stability.unstable.push((def, policy.clone()));
        }
        match d.kind {
            DefKind::Trait if policies.const_stable => stability.const_stable.push(def),
            DefKind::SelfType if super::impl_stability::is_const_impl(linter, def) => {
                let unstable =
                    policies.constant.is_some() || super::impl_stability::is_derived(linter, def)?;
                let own = match unstable {
                    true => Some(false),
                    false => policies.const_stable.then_some(true),
                };
                stability.const_impls.push((def, own));
            }
            _ => {}
        }
        if let Some(policy) = &policies.constant
            && matches!(d.kind, DefKind::Function | DefKind::Trait)
        {
            stability.const_unstable.push((def, policy.clone()));
        }
    }
    stability.defined = defined.order;
    Ok(stability)
}

/// The defined features in first appearance order, each once.
#[derive(Default)]
struct Defined {
    order: Vec<String>,
    seen: FxMap<String, ()>,
}

/// Reads one definition's stability attributes: each defines its
/// feature; the `unstable` ones are the definition's policies.
fn attrs_of(linter: &Linter<'_>, def: u32, defined: &mut Defined) -> LResult<Policies> {
    let k = linter.k;
    let file = if def == k.root_def {
        0
    } else {
        k.defs[def as usize].file
    };
    let (own, inner) = linter.item_attr_files(def)?;
    let mut groups = vec![(file, own)];
    groups.extend(inner);
    let mut policies = Policies::default();
    for (file, attrs) in groups {
        let source = &k.files[file as usize];
        attrs_policy(
            source.ast.attr_forest(),
            source.text.as_str(),
            &attrs,
            defined,
            &mut policies,
        );
    }
    Ok(policies)
}

/// Records the features the stability attributes `attrs` (of a unit
/// whose forest and text are `forest` and `src`) define, and the first
/// policy of each kind.
fn attrs_policy(
    forest: &crate::tree::Forest,
    src: &str,
    attrs: &[crate::cfg::AttrEffect],
    defined: &mut Defined,
    policies: &mut Policies,
) {
    for effect in attrs {
        let AttrKind::Normal(item) = effect.attr.kind else {
            continue;
        };
        let AttrInput::Group(group) = item.input else {
            continue;
        };
        let word = item.path.word(forest, src);
        let Some(attr) = word.filter(|word| ATTRS.contains(word)) else {
            continue;
        };
        let mut unstable = Unstable::default();
        let children = forest.children(group);
        let mut start = children.start;
        while start < children.end {
            let end = forest.find_sibling(start, children.end, Punct::Comma);
            let key = ident_name(src, forest.node(start)).map(|(name, _)| name);
            let value = (end > start + 2 && forest.node(start + 1).is_punct(Punct::Eq))
                .then(|| crate::lints::attrs::string_value(forest, src, start + 2, end))
                .flatten();
            match (key, value) {
                (Some("feature"), Some(value)) => unstable.feature = value,
                (Some("implied_by"), Some(value)) => unstable.implied_by = Some(value),
                (Some("old_name"), Some(value)) => unstable.old_name = Some(value),
                _ => {}
            }
            start = end + 1;
        }
        if unstable.feature.is_empty() {
            continue;
        }
        if !defined.seen.contains_key(&unstable.feature) {
            defined.seen.insert(unstable.feature.clone(), ());
            defined.order.push(unstable.feature.clone());
        }
        let policy = match attr {
            "unstable" => &mut policies.used,
            "rustc_const_unstable" => &mut policies.constant,
            "rustc_const_stable" => {
                policies.const_stable = true;
                continue;
            }
            _ => continue,
        };
        policy.get_or_insert(unstable);
    }
}

/// Each request in order: a former name is diagnosed with its
/// replacement; any other must be a language feature or a
/// defined library feature.
fn check_requests(linter: &Linter<'_>, requests: &[String]) -> LResult<()> {
    if requests.is_empty() {
        return Ok(());
    }
    let imported = || linter.k.imported.graph.crates.iter().map(|c| c.stability());
    let own = &linter.stability;
    // Each former name's replacement (the first policy naming it), and
    // the defined features, read for a request that is no language's.
    let mut renamed: FxMap<&str, &str> = FxMap::default();
    for policy in own
        .unstable
        .iter()
        .map(|(_, policy)| policy)
        .chain(imported().flat_map(|provider| provider.unstable().map(|(_, policy)| policy)))
    {
        if let Some(old) = &policy.old_name {
            renamed
                .entry(old.as_str())
                .or_insert(policy.feature.as_str());
        }
    }
    let mut defined: Option<FxMap<&str, ()>> = None;
    for name in requests {
        if let Some(feature) = renamed.get(name.as_str()) {
            let message = format!("library feature `{name}` has been renamed to `{feature}`");
            return Err(LintError::new(0, 0, message));
        }
        if is_language_feature(name) {
            continue;
        }
        let defined = defined.get_or_insert_with(|| {
            let features = imported().flat_map(|provider| &provider.features);
            (own.defined.iter().chain(features))
                .map(|feature| (feature.as_str(), ()))
                .collect()
        });
        if !defined.contains_key(name.as_str()) {
            let message = format!(
                "unsupported active source-core feature or undefined library feature request `{name}`"
            );
            return Err(LintError::new(0, 0, message));
        }
    }
    Ok(())
}

/// Whether the `use` item of `import` is itself unstable, by its own
/// attribute or, without one, by the nearest enclosing module's: such a
/// re-export may name an unstable declaration (rustc's
/// `is_unstable_reexport`; PA46: alloc's `__export`).
fn unstable_reexport(linter: &Linter<'_>, import: &crate::names::imports::Import) -> LResult<bool> {
    let k = linter.k;
    if linter.stability.unstable.is_empty() && linter.stability.defined.is_empty() {
        return Ok(false);
    }
    let source = &k.files[import.file as usize];
    let level = |file: u32, attrs: &[crate::cfg::AttrEffect]| {
        let source = &k.files[file as usize];
        let forest = source.ast.attr_forest();
        attrs.iter().find_map(|effect| match effect.attr.kind {
            AttrKind::Normal(item) => ["unstable", "stable"]
                .into_iter()
                .find(|name| item.path.is_word(forest, source.text.as_str(), name)),
            _ => None,
        })
    };
    let item = (0..source.ast.nodes().len() as u32).find(|&node| {
        let node = source.ast.node(NodeId::from_index(node));
        matches!(&node.kind, Kind::Item(item) if matches!(source.ast.item(*item).kind, ItemKind::Use(_)))
            && (node.span.lo..node.span.hi).contains(&import.offset)
    });
    if let Some(item) = item {
        let attrs = linter.wrapper_attrs(import.file, item)?;
        if let Some(level) = level(import.file, &attrs) {
            return Ok(level == "unstable");
        }
    }
    let mut module = import.module;
    while module != NONE {
        let m = &k.modules[module as usize];
        let (own, inner) = linter.item_attr_files(m.def)?;
        let file = if m.def == k.root_def {
            0
        } else {
            k.defs[m.def as usize].file
        };
        let found = level(file, &own).or_else(|| inner.and_then(|(file, a)| level(file, &a)));
        if let Some(level) = found {
            return Ok(level == "unstable");
        }
        module = m.parent;
    }
    Ok(false)
}

/// The first path or import, by position, that names an imported
/// unstable declaration its requests do not grant.
fn check_uses(linter: &Linter<'_>, requests: &[String]) -> LResult<()> {
    let k = linter.k;
    let requested: FxMap<&str, ()> = requests.iter().map(|name| (name.as_str(), ())).collect();
    let granted = |policy: &Unstable| policy.granted(&requested);
    // A macro's `#[allow_internal_unstable]` grants its feature to the
    // syntax its expansion produced (PA32: core's derives).
    let state = &linter.expanded.state;
    let mut first: Option<(u32, u32, &Unstable)> = None;
    let mut note = |file, offset, policy| {
        if !granted(policy)
            && first.is_none_or(|(f, o, _)| (file, offset) < (f, o))
            && !state.allows_library(file, offset, &policy.feature)
        {
            first = Some((file, offset, policy));
        }
    };
    for r in &k.refs {
        if let Target::Def(def) = r.target
            && let Some(policy) = k.imported.unstable(def)
        {
            let offset = k.files[r.file as usize]
                .ast
                .node(NodeId::from_index(r.node))
                .span
                .lo;
            note(r.file, offset, policy);
        }
    }
    for &at in &k.import_bindings {
        let b = &k.bindings[at as usize];
        if b.origin == Origin::Import
            && b.import != NONE
            && let Some(policy) = k.imported.unstable(b.def)
        {
            let import = &k.imports[b.import as usize];
            if granted(policy) || unstable_reexport(linter, import)? {
                continue;
            }
            note(import.file, import.offset, policy);
        }
    }
    match first {
        Some((file, offset, policy)) => Err(LintError::new(file, offset, policy.denial())),
        None => Ok(()),
    }
}
