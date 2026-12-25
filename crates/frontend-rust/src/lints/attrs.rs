//! Attribute contracts: the forms and owners of `#[must_use]` and
//! `#[inline]`, their duplicates, diagnostic attributes that need a trait
//! owner, and builtin attributes on macro invocations.
//!
//! Every sourced item's lint levels are computed in definition order, so
//! a `forbid` violation is found even where no lint fires. A malformed
//! attribute is an error at the attribute; a duplicate is an
//! `unused_attributes` lint at the later attribute, and the first one
//! takes effect. Owners follow `rustc_attr_parsing`'s allowed targets:
//! `#[inline]` on anything but a function is an error (an associated
//! constant only warns), and `#[must_use]` on anything but a function,
//! type or trait is an `unused_attributes` lint. Statements and other
//! expressions in bodies are checked as their lint scopes are evaluated
//! ([`super::Linter::scope_levels`]), after type checking.
//!
//! `repr` attributes are parsed by [`crate::types::repr`]: a malformed
//! form or alignment is an error at the attribute, a hint its owner does
//! not allow an error at the owner. After every item's attributes and
//! the target feature contracts, rustc's `check_repr` conflicts follow
//! ([`repr_conflicts`]), with the SIMD lane limits
//! ([`super::lanelimits`]) in item order.

use super::{LResult, Levels, Lint, LintError, Linter, linkage, unimplemented};
use crate::attr::{AttrInput, AttrKind, Safety};
use crate::configuration::AttrEffect;
use crate::lexer::{Token, TokenKind};
use crate::literal::{self, Literal};
use crate::names::{DefKind, FxMap, NONE, Ns, ScopeKind, walk};
use crate::syntax::{ItemKind, Kind, NodeId, Shape};
use crate::tree::{Forest, NodeKind};
use crate::types::repr;

const MUST_USE_UNSAFE: &str = "must_use attribute cannot use an unsafe wrapper";
const MUST_USE_FORM: &str =
    "must_use attribute requires no arguments or one string literal message";
const MUST_USE_MESSAGE: &str = "must_use message requires a string literal";
const MUST_USE_OWNER: &str = "must_use attribute requires a function, nominal type or trait";
const INLINE_UNSAFE: &str = "inline attribute cannot use an unsafe wrapper";
const NAKED: &str = "invalid naked function attribute";
const NAKED_DUPLICATE: &str = "duplicate naked function attribute";
const INLINE_FORM: &str = "inline attribute requires exactly always or never";
const INLINE_OWNER: &str = "inline attribute requires a function or closure";

/// What an attribute is applied to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    /// A function or method.
    Function,
    /// A struct, union or enum.
    Type,
    Trait,
    /// An associated constant, where `#[inline]` only warns.
    AssocConst,
    /// A closure expression: `#[inline]` applies, other attributes check
    /// as on any expression.
    Closure,
    /// A module, constant, static, alias, variant, macro definition,
    /// extern crate, the crate root, a statement or an expression.
    Other,
}

/// Checks the lint levels and attribute contracts of every sourced item.
const COMPTIME_FEATURE: &str = "rustc_comptime requires its rustc_attrs request";
const COMPTIME_CONST: &str = "a function cannot be both comptime and const";
const PROMOTABLE_STAGED: &str = "rustc_promotable requires staged_api and its completed inventory";
const PROMOTABLE_SOURCE: &str = "promotable declaration lacks its recorded source header";
const PROMOTABLE_CONST: &str = "promotable const stability belongs to another declaration";
/// The caller-tracking contracts, checked in this order.
const POLICY_WORD: &str = "caller and intrinsic const policy require word attributes";
const TRACK_OWNER: &str = "caller policy requires a function";
const TRACK_ABI: &str = "track_caller requires the Rust ABI";
const TRACK_SOURCE: &str = "ordinary caller tracking requires a checked source header";

/// Whether function `def` is declared `const`.
fn is_const_fn(linter: &Linter<'_>, def: u32) -> bool {
    let d = linter.k.defs[def as usize];
    let ast = &linter.k.files[d.file as usize].ast;
    matches!(ast.node(NodeId::from_index(d.node)).kind,
        crate::syntax::Kind::Item(id) if matches!(ast.item(id).kind, crate::syntax::ItemKind::Function(sig) if sig.is_const))
}

/// Both passes of the item attribute contracts (the CLI reports the
/// deprecated imports between them).
#[cfg(test)]
pub fn check_items(linter: &mut Linter<'_>) -> LResult<()> {
    check_must_use(linter)?;
    check_contracts(linter)
}

/// Which contracts a pass checks: the reference checks every item's
/// `#[must_use]` first (before the deprecated imports), then the
/// others; a body's own attributes check both at once.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    All,
    MustUse,
    Others,
}

/// The `#[must_use]` contracts of the crate root and every item, in
/// definition order; an item without one costs its attribute scan. The
/// documentation contracts check in the same pass: the first violation of
/// either by unit and offset is the error, and no warning of the other
/// pass at or after it is written (`#[doc(cfg(..))] fn a() {} #[must_use]
/// mod m {}` is only the documentation error). The warnings of both print
/// in unit and offset order.
pub fn check_must_use(linter: &mut Linter<'_>) -> LResult<()> {
    let scan = super::docattrs::first_error(linter);
    linter.hold();
    let mut documentation = scan.error;
    for &(file, owner, at) in &scan.masked {
        let levels = linter.node_chain_levels(file, owner)?;
        let lint = LintError::new(file, at, super::docattrs::MASKED_OWNER);
        if let Err(error) = linter.report(&levels, Lint::InvalidDocAttributes, lint) {
            documentation = Some(error);
            break;
        }
    }
    let docs = linter.release();
    linter.hold();
    let checked = items(linter, Phase::MustUse);
    let own = linter.release();
    let (result, doc_first) = match (checked, documentation) {
        (Err(error), Some(doc)) if (doc.file, doc.offset) < (error.file, error.offset) => {
            (Err(doc), true)
        }
        (Err(error), _) => (Err(error), false),
        (Ok(()), Some(error)) => (Err(error), true),
        (Ok(()), None) => (Ok(()), false),
    };
    let until = result
        .as_ref()
        .err()
        .map(|error| (error.file, error.offset));
    // The erring pass wrote its warnings before its error; the other's
    // count up to the error's position.
    let keep = |held: &super::Held, erring: bool| {
        erring || until.is_none_or(|until| (held.file, held.offset) < until)
    };
    let mut merged: Vec<&super::Held> = Vec::with_capacity(docs.len() + own.len());
    let (mut d, mut o) = (
        docs.iter().filter(|h| keep(h, doc_first)).peekable(),
        own.iter()
            .filter(|h| keep(h, !doc_first && until.is_some()))
            .peekable(),
    );
    loop {
        let next = match (d.peek(), o.peek()) {
            (Some(a), Some(b)) if (b.file, b.offset) < (a.file, a.offset) => o.next(),
            (Some(_), _) => d.next(),
            (None, Some(_)) => o.next(),
            (None, None) => break,
        };
        merged.extend(next);
    }
    for held in merged {
        Linter::emit(std::slice::from_ref(held));
    }
    result
}

/// The other attribute contracts of the crate root and every item, the
/// target feature contracts, then the representation conflicts with the
/// SIMD lane limits (the reference reports a target feature error
/// before an earlier item's conflict).
pub fn check_contracts(linter: &mut Linter<'_>) -> LResult<()> {
    items(linter, Phase::Others)?;
    super::targetfeatures::check(linter)?;
    let lanes = super::lanelimits::check(linter)?;
    repr_conflicts(linter, lanes)
}

/// Whether `attrs` hold a `#[must_use]`.
fn has_must_use(linter: &Linter<'_>, file: u32, attrs: &[AttrEffect]) -> bool {
    let source = &linter.k.files[file as usize];
    let forest = source.ast.attr_forest();
    attrs.iter().any(|effect| matches!(effect.attr.kind, AttrKind::Normal(item) if item.path.is_word(forest, &source.text, "must_use")))
}

fn items(linter: &mut Linter<'_>, phase: Phase) -> LResult<()> {
    let k = linter.k;
    let root = linter.item_attrs(k.root_def)?;
    // The `link_cfg` gate goes with the `#[must_use]` pass, item by item
    // (external blocks among the definitions).
    let gate = phase == Phase::MustUse;
    let mut blocks = k.extern_blocks.iter().peekable();
    if gate {
        linkage::check_link_cfg(linter, 0, &root)?;
    }
    // Every other owner's (fields, parameters, generics, statements,
    // expressions, `use` and `impl` items): before the first checked
    // definition of its unit that starts after it, as in the reference's
    // preorder walk, else after the last.
    let ungated = match gate {
        true => linkage::ungated_link_cfgs(linter),
        false => Vec::new(),
    };
    let mut first_ungated: FxMap<u32, u32> = FxMap::default();
    for &(file, at) in &ungated {
        first_ungated.entry(file).or_insert(at);
    }
    if phase != Phase::MustUse || has_must_use(linter, 0, &root) {
        let levels = linter.levels_with(k.root_def, &root)?;
        contracts(linter, 0, &root, (Target::Other, phase), &levels, NONE, 0)?;
    }
    for def in k.own_defs() {
        while gate && let Some(&(file, node, _)) = blocks.next_if(|block| block.2 <= def) {
            let attrs = linter.wrapper_attrs(file, node)?;
            linkage::check_link_cfg(linter, file, &attrs)?;
        }
        let d = k.defs[def as usize];
        let target = match d.kind {
            DefKind::Function => Target::Function,
            DefKind::Struct | DefKind::Enum => Target::Type,
            // A unit or tuple variant's value definition shares its node.
            DefKind::Variant if d.ns == Ns::Value => continue,
            DefKind::Trait => Target::Trait,
            DefKind::Const if is_associated(linter, d.scope) => Target::AssocConst,
            DefKind::Module
            | DefKind::Alias
            | DefKind::Const
            | DefKind::Static
            | DefKind::Variant
            | DefKind::Macro
            | DefKind::ExternCrate => Target::Other,
            _ => continue,
        };
        if d.file == NONE || def == k.root_def {
            continue;
        }
        if !first_ungated.is_empty()
            && let Some(&at) = first_ungated.get(&d.file)
            && at
                < k.files[d.file as usize]
                    .ast
                    .node(NodeId::from_index(d.node))
                    .span
                    .lo
        {
            return Err(LintError::new(d.file, at, linkage::LINK_CFG_GATE));
        }
        // One configuration of the attributes serves levels and contracts;
        // a module file's inner attributes index that file's forest.
        let (attrs, inner) = linter.item_attr_files(def)?;
        if gate {
            linkage::check_link_cfg(linter, d.file, &attrs)?;
            if let Some((file, inner)) = &inner {
                linkage::check_link_cfg(linter, *file, inner)?;
            }
        }
        let must_use = |linter: &Linter<'_>| {
            has_must_use(linter, d.file, &attrs)
                || inner
                    .as_ref()
                    .is_some_and(|(file, inner)| has_must_use(linter, *file, inner))
        };
        if phase == Phase::MustUse && !must_use(linter) {
            continue;
        }
        let levels = match &inner {
            None => linter.levels_with(def, &attrs)?,
            Some((_, inner)) => {
                let all: Vec<_> = attrs.iter().chain(inner.iter()).cloned().collect();
                linter.levels_with(def, &all)?
            }
        };
        let at = k.files[d.file as usize]
            .ast
            .node(NodeId::from_index(d.node))
            .span
            .lo;
        contracts(linter, d.file, &attrs, (target, phase), &levels, def, at)?;
        if let Some((file, inner)) = &inner {
            contracts(linter, *file, inner, (target, phase), &levels, def, at)?;
        }
    }
    for &(file, node, _) in blocks.filter(|_| gate) {
        let attrs = linter.wrapper_attrs(file, node)?;
        linkage::check_link_cfg(linter, file, &attrs)?;
    }
    match ungated.first() {
        Some(&(file, at)) => Err(LintError::new(file, at, linkage::LINK_CFG_GATE)),
        None => Ok(()),
    }
}

/// rustc's `check_repr` on every struct and enum, after every item's
/// attributes are parsed: `transparent` with another hint, `Rust` with
/// `C`, an integer or `simd`, and `simd` with `C` are errors, at the
/// `repr` attribute whose hints make the conflict (the reference's
/// `d01`–`d03`); two integers or `C` with an integer on an enum of unit
/// variants the `conflicting_repr_hints` lint, at the first `repr`
/// attribute.
fn repr_conflicts(
    linter: &mut Linter<'_>,
    lanes: Option<super::lanelimits::Invalid>,
) -> LResult<()> {
    let k = linter.k;
    let mut hints = Vec::new();
    for def in k.own_defs() {
        let d = k.defs[def as usize];
        let owner = match d.kind {
            DefKind::Struct => repr::Owner::Struct,
            DefKind::Enum => repr::Owner::Enum,
            _ => continue,
        };
        if d.file == NONE {
            continue;
        }
        // An invalid lane limit of an earlier owner comes first; one of
        // this item after its conflicts.
        if let Some((file, at, error)) = &lanes {
            let item = k.files[d.file as usize]
                .ast
                .node(NodeId::from_index(d.node));
            if (*file, *at) < (d.file, item.span.lo) {
                return Err(error.clone());
            }
        }
        let attrs = linter.item_attrs(def)?;
        let source = &k.files[d.file as usize];
        let forest = source.ast.attr_forest();
        let src = source.text.as_str();
        hints.clear();
        let (mut first, mut conflict_at) = (None, None);
        for effect in attrs.iter() {
            if let AttrKind::Normal(item) = effect.attr.kind
                && item.path.is_word(forest, src, "repr")
            {
                first.get_or_insert(effect.attr.span.lo);
                // The contracts reported any malformed hint.
                let captured = |node: &_| linter.expanded.state.captured_token(d.file, src, node);
                let _ = repr::parse((forest, src, &captured), &item, owner, &mut hints);
                if conflict_at.is_none()
                    && repr::conflict(&hints, false) == Some(repr::Conflict::Error)
                {
                    conflict_at = Some(effect.attr.span.lo);
                }
            }
        }
        let Some(at) = first else {
            continue;
        };
        let c_like = owner == repr::Owner::Enum && is_c_like(linter, d.file, d.node);
        match repr::conflict(&hints, c_like) {
            Some(repr::Conflict::Error) => {
                return Err(LintError::new(
                    d.file,
                    conflict_at.unwrap_or(at),
                    repr::CONFLICT,
                ));
            }
            Some(repr::Conflict::Lint) => {
                let levels = linter.levels_with(def, &attrs)?;
                let lint = LintError::new(d.file, at, repr::CONFLICT);
                linter.report(&levels, Lint::ConflictingReprHints, lint)?;
            }
            None => {}
        }
    }
    match lanes {
        Some((_, _, error)) => Err(error),
        None => Ok(()),
    }
}

/// Whether an enum item's configured variants are all units (rustc's
/// `is_c_like_enum`).
fn is_c_like(linter: &Linter<'_>, file: u32, node: u32) -> bool {
    let source = &linter.k.files[file as usize];
    let ast = &source.ast;
    let Kind::Item(id) = ast.node(NodeId::from_index(node)).kind else {
        return false;
    };
    let ItemKind::Enum { variants } = ast.item(id).kind else {
        return false;
    };
    ast.list(variants).iter().all(|&raw| {
        match walk::active(ast, &source.configured, NodeId::from_index(raw)) {
            Some(v) => match ast.node(v).kind {
                Kind::Variant(vid) => ast.variant(vid).shape == Shape::Unit,
                _ => false,
            },
            None => true,
        }
    })
}

fn is_associated(linter: &Linter<'_>, scope: u32) -> bool {
    scope != NONE
        && matches!(
            linter.k.scopes[scope as usize].kind,
            ScopeKind::Impl | ScopeKind::Trait | ScopeKind::AssocItem
        )
}

/// The contracts of a body scope's own attributes: a statement or other
/// expression owner.
pub fn check_expression(
    linter: &mut Linter<'_>,
    file: u32,
    attrs: &[AttrEffect],
    levels: &Levels,
    (owner_at, closure): (u32, bool),
) -> LResult<()> {
    let target = if closure {
        Target::Closure
    } else {
        Target::Other
    };
    contracts(
        linter,
        file,
        attrs,
        (target, Phase::All),
        levels,
        NONE,
        owner_at,
    )
}

/// rustc ignores the builtin attributes of a macro invocation (other than
/// `cfg` and `cfg_attr`, already applied), each an `unused_attributes`
/// lint at the attribute (`rustc_expand`'s `check_attributes`).
pub fn check_invocation(
    linter: &Linter<'_>,
    file: u32,
    attrs: &[AttrEffect],
    levels: &Levels,
) -> LResult<()> {
    let source = &linter.k.files[file as usize];
    let forest = source.ast.attr_forest();
    let src = source.text.as_str();
    for effect in attrs {
        let AttrKind::Normal(item) = effect.attr.kind else {
            continue;
        };
        let mut segments = item.path.segments(forest, src);
        let (Some(name), None) = (segments.next(), segments.next()) else {
            continue;
        };
        if matches!(name, "cfg" | "cfg_attr") || !crate::expand::attrs::is_builtin_attr(name) {
            continue;
        }
        let message = format!("{name} attribute on a macro invocation has no effect");
        let unused = LintError::new(file, effect.attr.span.lo, message);
        linter.report(levels, Lint::UnusedAttributes, unused)?;
    }
    Ok(())
}

/// Checks one owner's attributes; `def` is a function, type or trait whose `#[must_use]`
/// message is recorded, or [`NONE`]; `owner_at` is the owner's offset.
fn contracts(
    linter: &mut Linter<'_>,
    file: u32,
    attrs: &[AttrEffect],
    (target, phase): (Target, Phase),
    levels: &Levels,
    def: u32,
    owner_at: u32,
) -> LResult<()> {
    let k = linter.k;
    let source = &k.files[file as usize];
    let forest = source.ast.attr_forest();
    let src = source.text.as_str();
    let mut must_use = false;
    let mut inline = false;
    let mut naked = false;
    let owner = match (def, target) {
        (NONE, _)
        | (
            _,
            Target::Function | Target::Trait | Target::AssocConst | Target::Closure | Target::Other,
        ) => repr::Owner::Other,
        (def, Target::Type) => match k.defs[def as usize].kind {
            DefKind::Enum => repr::Owner::Enum,
            DefKind::Struct => repr::Owner::Struct,
            _ => repr::Owner::Other,
        },
    };
    let mut hints = Vec::new();
    let mut directive = None;
    for effect in attrs {
        let AttrKind::Normal(item) = effect.attr.kind else {
            continue;
        };
        let at = effect.attr.span.lo;
        let error = |message: &'static str| Err(LintError::new(file, at, message));
        let unused = |message: &'static str| LintError::new(file, at, message);
        let mut segments = item.path.segments(forest, src);
        let name = (segments.next(), segments.next(), segments.next());
        let is_must_use = matches!(name, (Some("must_use"), None, _));
        match phase {
            Phase::MustUse if !is_must_use => continue,
            Phase::Others if is_must_use => continue,
            _ => {}
        }
        match name {
            (Some("must_use"), None, _) => {
                if item.safety == Safety::Unsafe {
                    return error(MUST_USE_UNSAFE);
                }
                let message = match item.input {
                    AttrInput::Word => None,
                    AttrInput::Value { first, after } => {
                        let state = &linter.expanded.state;
                        match state.attr_string(&source.ast, src, file, (first, after)) {
                            Some(message) => Some(message),
                            None => return error(MUST_USE_MESSAGE),
                        }
                    }
                    AttrInput::Group(_) => return error(MUST_USE_FORM),
                };
                if !matches!(target, Target::Function | Target::Type | Target::Trait) {
                    linter.report(levels, Lint::UnusedAttributes, unused(MUST_USE_OWNER))?;
                }
                if std::mem::replace(&mut must_use, true) {
                    let duplicate = unused("duplicate must_use attribute");
                    linter.report(levels, Lint::UnusedAttributes, duplicate)?;
                } else if def != NONE
                    && matches!(target, Target::Function | Target::Type | Target::Trait)
                {
                    linter.must_use.insert(def, message);
                }
            }
            (Some("inline"), None, _) => {
                if item.safety == Safety::Unsafe {
                    return error(INLINE_UNSAFE);
                }
                match item.input {
                    AttrInput::Word => {}
                    AttrInput::Group(group) if !super::is_paren(forest, group) => {
                        return error(super::LIST_PARENS);
                    }
                    AttrInput::Group(group) if super::is_inline_list(forest, src, group) => {}
                    _ => return error(INLINE_FORM),
                }
                match target {
                    Target::Function if is_bodiless(k, def) => {
                        let ignored =
                            unused("inline attribute on a function without a body has no effect");
                        linter.report(levels, Lint::UnusedAttributes, ignored)?;
                    }
                    Target::Function | Target::Closure => {}
                    Target::AssocConst => {
                        linter.report(levels, Lint::UnusedAttributes, unused(INLINE_OWNER))?;
                    }
                    _ => return error(INLINE_OWNER),
                }
                if std::mem::replace(&mut inline, true) {
                    let duplicate = unused("duplicate inline attribute");
                    linter.report(levels, Lint::UnusedAttributes, duplicate)?;
                } else if matches!(target, Target::Function) && def != NONE {
                    // The first one takes effect (the target feature
                    // conflict, and what the backend is asked).
                    let hint = match item.input {
                        AttrInput::Group(group) if super::is_inline_always(forest, src, group) => {
                            linter.inline_always.insert(def, (file, at));
                            linkage::HINT_ALWAYS
                        }
                        AttrInput::Group(_) => linkage::HINT_NEVER,
                        _ => linkage::HINT_INLINE,
                    };
                    *linter.linkage.hints.entry(def).or_default() |= hint;
                }
            }
            (Some("cold"), None, _) if matches!(target, Target::Function) && def != NONE => {
                *linter.linkage.hints.entry(def).or_default() |= linkage::HINT_COLD;
            }
            // `#[unsafe(naked)]` on a function, its only form (the
            // reference's one message).
            (Some("naked"), None, _) => {
                if item.safety != Safety::Unsafe
                    || item.input != AttrInput::Word
                    || target != Target::Function
                    || def == NONE
                {
                    return error(NAKED);
                }
                if std::mem::replace(&mut naked, true) {
                    return error(NAKED_DUPLICATE);
                }
            }
            // A statement or expression is no function; an item's waits
            // for the target feature pass.
            (Some("target_feature"), None, _) if phase == Phase::All => {
                return error(crate::isa::features::OWNER);
            }
            // A function body's inner attribute is no function's (the
            // reference's owner, `tf/p/r01`, `k02`).
            (Some("target_feature"), None, _) => {
                let function = target == Target::Function
                    && def != NONE
                    && effect.attr.style != crate::tree::Style::Inner;
                linter.target_attrs.push(super::targetfeatures::Pending {
                    file,
                    def,
                    at,
                    input: item.input,
                    function,
                    unsafe_wrapper: item.safety == Safety::Unsafe,
                });
            }
            (Some("repr"), None, _) => {
                let before = hints.len();
                let captured = |node: &_| linter.expanded.state.captured_token(file, src, node);
                let written = (forest, src, &captured as repr::Captured<'_>);
                repr::parse(written, &item, owner, &mut hints).map_err(|e| match e.site {
                    repr::Site::Attribute => LintError::new(file, at, e.message),
                    repr::Site::Owner => LintError::new(file, owner_at, e.message),
                })?;
                // `simd` is gated at its attribute, whatever its owner.
                // An expansion of a macro allowing it permits it too
                // (rustc's `allows_unstable` at the attribute).
                if hints[before..].contains(&repr::Hint::Simd)
                    && !linter.requests(file, "repr_simd")
                    && !linter.expanded.state.allows_library(file, at, "repr_simd")
                {
                    return error(repr::SIMD_FEATURE);
                }
                if repr::is_empty(forest, &item) {
                    let empty = unused("repr attribute with an empty list has no effect");
                    linter.report(levels, Lint::UnusedAttributes, empty)?;
                }
            }
            (Some(name @ ("no_mangle" | "export_name" | "link_name")), None, _) => {
                let kind = match name {
                    "no_mangle" => linkage::Attr::NoMangle,
                    "export_name" => linkage::Attr::ExportName,
                    _ => linkage::Attr::LinkName,
                };
                let item_owner = target == Target::Function
                    || def != NONE && k.defs[def as usize].kind == DefKind::Static;
                linkage::attribute(
                    linter,
                    (file, at),
                    def,
                    item_owner,
                    (kind, item.safety, item.input),
                    src,
                )?;
            }
            (Some("link_section"), None, _) => {
                let item_owner = def != NONE
                    && (target == Target::Function || k.defs[def as usize].kind == DefKind::Static);
                let written = (item.safety, item.input);
                linkage::section(linter, (file, at), (def, item_owner), written, src)?;
            }
            (Some("used"), None, _) => {
                linkage::used(linter, (file, at), def, item.input, (forest, src))?;
            }
            (Some("linkage"), None, _) => {
                linkage::import_linkage(linter, file, def, item.input, src)
            }
            // The panic handler is exported as the weak language item a
            // source core's extern blocks declare.
            (Some("panic_handler"), None, _) if target == Target::Function && def != NONE => {
                linkage::panic_handler(linter, def)
            }
            (Some("rustc_std_internal_symbol"), None, _)
                if target == Target::Function && def != NONE =>
            {
                linkage::internal_symbol(linter, def)
            }
            // std's personality routine under `--panic=unwind` (macro
            // hosts): the `eh_personality` language item keeps its
            // identifier, `rust_eh_personality` (rustc's
            // `mangle_internal_symbol`), which the link step binds the
            // object's unwind tables to.
            (Some("lang"), None, _)
                if target == Target::Function
                    && def != NONE
                    && linter.expanded.state.config.unwind
                    && matches!(item.input, AttrInput::Value { first, after }
                        if linter.expanded.state.attr_string(&source.ast, src, file, (first, after)).as_deref()
                            == Some("eh_personality")) =>
            {
                linkage::internal_symbol(linter, def)
            }
            // A compile-time-only function: an internal attribute of a
            // function that is not also `const`.
            (Some("rustc_comptime"), None, _) => {
                if !linter.requests(file, "rustc_attrs") {
                    return error(COMPTIME_FEATURE);
                }
                if target == Target::Function && def != NONE && is_const_fn(linter, def) {
                    return error(COMPTIME_CONST);
                }
                if target == Target::Function && def != NONE {
                    linter.comptime.insert(def, ());
                }
            }
            // A promotable `const fn`: its calls with constant
            // arguments are promoted. Only a staged source core's
            // declarations are (the reference's inventory).
            (Some("rustc_promotable"), None, _) => {
                if !linter.expanded.state.staged {
                    return error(PROMOTABLE_STAGED);
                }
                if !linter.source_core {
                    return error(PROMOTABLE_SOURCE);
                }
                // Its own const stability, as rustc pairs them.
                let const_stability = attrs.iter().any(|e| {
                    matches!(e.attr.kind, AttrKind::Normal(i) if i.path.is_word(forest, src, "rustc_const_stable") || i.path.is_word(forest, src, "rustc_const_unstable"))
                });
                if !const_stability {
                    return error(PROMOTABLE_CONST);
                }
                if linter.requests(file, "rustc_attrs")
                    && target == Target::Function
                    && def != NONE
                    && is_const_fn(linter, def)
                {
                    linter.promotable.insert(def, ());
                }
            }
            // A caller-tracking function: a word attribute of a
            // Rust-ABI function of a source core.
            (Some("track_caller"), None, _) => {
                if !matches!(item.input, AttrInput::Word) {
                    return error(POLICY_WORD);
                }
                if target != Target::Function {
                    return error(TRACK_OWNER);
                }
                if def != NONE && !is_rust_abi_fn(k, def) {
                    return error(TRACK_ABI);
                }
                if !linter.source_core && !k.hosted {
                    return error(TRACK_SOURCE);
                }
                if def != NONE {
                    linter.tracked.insert(def, ());
                }
            }
            (Some("rustc_legacy_const_generics"), None, _) => {
                super::legacy::attribute(linter, (file, at), def, item.input, (forest, src))?;
            }
            (
                Some(
                    word @ ("fundamental"
                    | "rustc_specialization_trait"
                    | "rustc_unsafe_specialization_marker"),
                ),
                None,
                None,
            ) if def != NONE => {
                *linter.coherence.entry(def).or_default() |= match word {
                    "fundamental" => crate::metadata::HEAD_FUNDAMENTAL,
                    "rustc_specialization_trait" => crate::metadata::HEAD_SPECIALIZATION,
                    _ => crate::metadata::HEAD_SPECIALIZATION_MARKER,
                };
            }
            (Some("rustc_skip_during_method_dispatch"), None, _) if def != NONE => {
                if let AttrInput::Group(group) = item.input {
                    let lists = |word: &str| walk::group_lists(forest, src, group, word);
                    *linter.coherence.entry(def).or_default() |= walk::dispatch_skips(lists);
                }
            }
            (Some("rustc_deprecated_safe_2024"), None, _) if def != NONE => {
                *linter.coherence.entry(def).or_default() |= crate::metadata::HEAD_WAS_SAFE;
            }
            (Some("rustc_inherit_overflow_checks"), None, _) => match target {
                Target::Function if def != NONE => {
                    *linter.coherence.entry(def).or_default() |= crate::metadata::HEAD_INHERITS;
                }
                Target::Closure => {
                    linter.inheriting.insert((file, owner_at), ());
                }
                _ => {}
            },
            (Some("rustc_intrinsic_const_stable_indirect"), None, _)
                if !matches!(item.input, AttrInput::Word) =>
            {
                return error(POLICY_WORD);
            }
            (Some("rustc_on_unimplemented"), None, _) => {
                if !linter.requests(file, "rustc_attrs") {
                    let path_at = forest.node(item.path.lo).span.lo;
                    return Err(LintError::new(
                        file,
                        path_at,
                        "rustc_on_unimplemented requires rustc_attrs",
                    ));
                }
                if target != Target::Trait {
                    let misplaced = unused("rustc_on_unimplemented requires a trait owner");
                    linter.report(levels, Lint::UnusedAttributes, misplaced)?;
                } else {
                    on_unimplemented(
                        linter,
                        levels,
                        (file, at, def),
                        item.input,
                        true,
                        &mut directive,
                    )?;
                }
            }
            (Some("diagnostic"), Some("on_unimplemented"), None) => {
                if target != Target::Trait {
                    let misplaced = unused("diagnostic::on_unimplemented requires a trait owner");
                    linter.report(levels, Lint::MisplacedDiagnosticAttributes, misplaced)?;
                } else {
                    on_unimplemented(
                        linter,
                        levels,
                        (file, at, def),
                        item.input,
                        false,
                        &mut directive,
                    )?;
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// One `on_unimplemented` attribute of trait `def` at `at`: its form and
/// option warnings, its templates' parameter names, and its merge into
/// an earlier attribute of the trait (two internal ones are an error).
fn on_unimplemented(
    linter: &Linter<'_>,
    levels: &Levels,
    (file, at, def): (u32, u32, u32),
    input: AttrInput,
    rustc: bool,
    first: &mut Option<unimplemented::Directive>,
) -> LResult<()> {
    let source = &linter.k.files[file as usize];
    let forest = source.ast.attr_forest();
    let mut problems = Vec::new();
    let parsed = unimplemented::parse(forest, &source.text, input, rustc, &mut problems);
    let mut multiple = false;
    if let Some(parsed) = &parsed {
        let params = trait_params(linter.k, def);
        if parsed.names_unknown(&params) {
            problems.push(unimplemented::Problem::UnknownParameter);
        }
    }
    match (first.as_mut(), parsed) {
        (Some(first), Some(parsed)) => {
            multiple = unimplemented::merge(first, parsed, &mut problems)
        }
        (None, parsed) => *first = parsed,
        (Some(_), None) => {}
    }
    for problem in problems {
        let lint = match problem {
            unimplemented::Problem::UnknownParameter => Lint::MalformedDiagnosticFormatLiterals,
            _ => Lint::MalformedDiagnosticAttributes,
        };
        linter.report(levels, lint, LintError::new(file, at, problem.message()))?;
    }
    if multiple {
        return Err(LintError::new(
            file,
            at,
            "multiple rustc_on_unimplemented contracts are not supported",
        ));
    }
    Ok(())
}

/// The names of a trait's type and const parameters, in order.
pub fn trait_params(k: &crate::names::Crate, def: u32) -> Vec<&str> {
    let d = k.defs[def as usize];
    let source = &k.files[d.file as usize];
    let ast = &source.ast;
    let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for &raw in ast.list(ast.item(id).generics) {
        let Some(node) = walk::active(ast, &source.configured, NodeId::from_index(raw)) else {
            continue;
        };
        if let Kind::Generic(g) = ast.node(node).kind
            && ast.generic(g).kind != crate::syntax::GenericKind::Lifetime
        {
            let name = &source.text[ast.generic(g).name.range()];
            out.push(name.strip_prefix("r#").unwrap_or(name));
        }
    }
    out
}

/// Whether a function definition has no body (a required trait method
/// or a foreign function).
fn is_bodiless(k: &crate::names::Crate, def: u32) -> bool {
    if def == NONE {
        return false;
    }
    let d = k.defs[def as usize];
    let ast = &k.files[d.file as usize].ast;
    let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
        return false;
    };
    matches!(ast.item(id).kind, ItemKind::Function(sig) if sig.body.is_none())
}

/// Whether function `def` has the Rust ABI: no `extern`, or `extern
/// "Rust"`.
fn is_rust_abi_fn(k: &crate::names::Crate, def: u32) -> bool {
    let d = k.defs[def as usize];
    let source = &k.files[d.file as usize];
    let ast = &source.ast;
    let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
        return true;
    };
    let ItemKind::Function(sig) = ast.item(id).kind else {
        return true;
    };
    match (sig.is_extern, sig.abi) {
        (false, _) => true,
        (true, None) => false,
        (true, Some(abi)) => match ast.node(abi).kind {
            Kind::Literal(lit) => matches!(
                ast.literal_value(&source.text, lit),
                crate::literal::Literal::Str("Rust")
            ),
            _ => false,
        },
    }
}

/// The value of an attribute input that is one string literal.
pub(crate) fn string_value(forest: &Forest, src: &str, first: u32, after: u32) -> Option<String> {
    if after != first + 1 {
        return None;
    }
    let node = forest.node(first);
    let NodeKind::Token(kind @ (TokenKind::Str | TokenKind::RawStr)) = node.kind else {
        return None;
    };
    let token = Token {
        span: node.span,
        kind,
    };
    let mut scratch = Vec::new();
    match literal::decode(src, token, &mut scratch) {
        Ok(Some(Literal::Str(value))) => Some(value.to_owned()),
        _ => None,
    }
}
