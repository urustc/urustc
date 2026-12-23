//! Declared intrinsics (PA31): a source core's free `#[rustc_intrinsic]`
//! functions, bodiless or with a fallback body, bound by name to the
//! pinned rust-1.98.0 declarations ([`PINNED`], generated from
//! `library/core/src/intrinsics` by
//! `student.tests/pa31/loop171/gen_intrinsics.py`).
//!
//! Binding follows name resolution and the feature checks and precedes
//! the attribute contracts. Each declaration, in definition order, at its
//! item (after its attributes), must have:
//!
//! 1. the crate's `intrinsics` and `rustc_attrs` feature requests:
//!    "intrinsic binding requires explicit source features";
//! 2. a pinned name: "unsupported source intrinsic";
//! 3. the pinned number of type and const parameters (lifetimes are not
//!    counted): "source intrinsic has the wrong owned generic counts",
//!    then their order: "source intrinsic changed its ordered generic
//!    kinds";
//! 4. the Rust convention: "source intrinsic requires its exact Rust
//!    function signature";
//! 5. the pinned safety ("source intrinsic safety differs from its pinned
//!    declaration"); constness is the declaration's own;
//! 6. the pinned parameter count ("source intrinsic signature arity
//!    differs from its pinned declaration") and types ("source intrinsic
//!    signature differs from its pinned declaration"). Bounds,
//!    predicates, names and lifetimes are not compared, and an alias is
//!    its target.
//!
//! A pinned type is one prefix-form token tree: `&`, `&mut`, `*const`,
//! `*mut`, `[]` (slice) and `[;]` (array, any length) take one operand,
//! `(N` a tuple of N; the leaves are primitives, `#I` (the I-th type or
//! const parameter), `!` and `?`. A pinned `?` (a nominal, projection or
//! function pointer type) matches any written type: the reference's
//! family-specific checks of those (layout intrinsics, `caller_location`'s
//! panic nominal, `transmute`, ...) are not implemented.
//!
//! The typer accepts a bound declaration without a body
//! ([`is_declared`]); a source core emits no code for it.

use crate::attr::AttrKind;
use crate::lints::{LResult, LintError, Linter};
use crate::names::{Crate, DefKind, FxMap, NONE, Ns, PRIMITIVES, ScopeKind, Target, node_key};
use crate::syntax::{GenericKind, ItemKind, Kind, NodeId, Safety, TyFlavor};

/// One pinned intrinsic declaration.
pub(super) struct Pinned {
    pub name: &'static str,
    /// `T` per type parameter and `C` per const parameter, in order.
    pub kinds: &'static str,
    pub is_unsafe: bool,
    /// The parameter types, separated by ` , `.
    pub params: &'static str,
    pub result: &'static str,
}

use super::intrinsic_table::PINNED;

const FEATURES: &str = "intrinsic binding requires explicit source features";
const UNSUPPORTED: &str = "unsupported source intrinsic";
const COUNTS: &str = "source intrinsic has the wrong owned generic counts";
const KINDS: &str = "source intrinsic changed its ordered generic kinds";
const CONVENTION: &str = "source intrinsic requires its exact Rust function signature";
const SAFETY: &str = "source intrinsic safety differs from its pinned declaration";
const ARITY: &str = "source intrinsic signature arity differs from its pinned declaration";
const SIGNATURE: &str = "source intrinsic signature differs from its pinned declaration";

/// The guard on alias expansion while rendering one written type.
const ALIAS_DEPTH: u32 = 64;

/// Whether `def` is a free function carrying `#[rustc_intrinsic]` in a
/// `no_core` crate: a declared intrinsic, which binding validated before
/// typing. `has_attr` reads whether the item carries a plain attribute.
pub fn is_declared(k: &Crate, def: u32, has_attr: impl FnOnce(&str) -> bool) -> bool {
    let d = &k.defs[def as usize];
    k.no_core
        && d.kind == DefKind::Function
        && d.file != NONE
        && !k.foreign.contains_key(&def)
        && !matches!(
            k.scopes[d.scope as usize].kind,
            ScopeKind::AssocItem | ScopeKind::Trait | ScopeKind::Impl
        )
        && has_attr("rustc_intrinsic")
}

/// Binds the `no_core` crate's declared intrinsics (see the module docs).
pub fn check(linter: &Linter<'_>) -> LResult<()> {
    let k = linter.k;
    if !k.no_core {
        return Ok(());
    }
    let mut declared = Vec::new();
    for def in k.own_defs() {
        let d = &k.defs[def as usize];
        if d.kind != DefKind::Function || d.file == NONE || k.imported.contains(def) {
            continue;
        }
        if is_declared(k, def, |name| has_word(linter, def, name)) {
            declared.push(def);
        }
    }
    if declared.is_empty() {
        return Ok(());
    }
    // Each crate's own requests (PA33: a whole-graph guest's).
    let mut gated_of: FxMap<u32, bool> = FxMap::default();
    // The written types' resolutions, read once.
    let mut types: FxMap<u64, u32> = FxMap::default();
    for r in &k.refs {
        if let (Ns::Type, Target::Def(def)) = (r.ns, r.target) {
            types.entry(node_key(r.file, r.node)).or_insert(def);
        }
    }
    for def in declared {
        let root = k.crate_root(k.scopes[k.defs[def as usize].scope as usize].module);
        let gated = match gated_of.get(&root) {
            Some(&gated) => gated,
            None => {
                let requested = super::stability::requested_in(linter, root)?;
                let gated = ["intrinsics", "rustc_attrs"]
                    .iter()
                    .all(|f| requested.iter().any(|r| r == f));
                *gated_of.entry(root).or_insert(gated)
            }
        };
        bind(k, &types, gated, def)?;
    }
    Ok(())
}

/// Whether item `def` carries the plain attribute `name`.
fn has_word(linter: &Linter<'_>, def: u32, name: &str) -> bool {
    let d = &linter.k.defs[def as usize];
    let source = &linter.k.files[d.file as usize];
    let forest = source.ast.attr_forest();
    linter.item_attrs(def).is_ok_and(|attrs| {
        attrs.iter().any(|effect| matches!(effect.attr.kind, AttrKind::Normal(item) if item.path.is_word(forest, &source.text, name)))
    })
}

fn bind(k: &Crate, types: &FxMap<u64, u32>, gated: bool, def: u32) -> LResult<()> {
    let d = &k.defs[def as usize];
    let source = &k.files[d.file as usize];
    let ast = &source.ast;
    let node = NodeId::from_index(d.node);
    let error = |message| Err(LintError::new(d.file, ast.node(node).span.lo, message));
    if !gated {
        return error(FEATURES);
    }
    let Kind::Item(id) = ast.node(node).kind else {
        return Ok(());
    };
    let item = ast.item(id);
    let ItemKind::Function(sig) = item.kind else {
        return Ok(());
    };
    let name = k.name(d.name);
    let Ok(at) = PINNED.binary_search_by(|p| p.name.cmp(name)) else {
        return error(UNSUPPORTED);
    };
    let pinned = &PINNED[at];
    // The type and const parameters, by definition.
    let mut kinds = String::new();
    let mut generics: FxMap<u32, usize> = FxMap::default();
    for &raw in ast.list(item.generics) {
        let Kind::Generic(g) = ast.node(NodeId::from_index(raw)).kind else {
            continue;
        };
        let kind = match ast.generic(g).kind {
            GenericKind::Lifetime => continue,
            GenericKind::Type => 'T',
            GenericKind::Const => 'C',
        };
        generics.insert(raw, kinds.len());
        kinds.push(kind);
    }
    if kinds.len() != pinned.kinds.len() {
        return error(COUNTS);
    }
    if kinds != pinned.kinds {
        return error(KINDS);
    }
    let rust = !sig.is_extern
        || sig.abi.is_some_and(|abi| {
            matches!(ast.node(abi).kind, Kind::Literal(lit)
                if matches!(ast.literal_value(&source.text, lit), crate::literal::Literal::Str("Rust")))
        });
    if !rust {
        return error(CONVENTION);
    }
    if (sig.safety == Safety::Unsafe) != pinned.is_unsafe {
        return error(SAFETY);
    }
    let params = ast.list(sig.params);
    let expected: Vec<&str> = pinned
        .params
        .split(" , ")
        .filter(|p| !p.is_empty())
        .collect();
    if params.len() != expected.len() {
        return error(ARITY);
    }
    let render = Render {
        k,
        types,
        generics: &generics,
        file: d.file,
    };
    let mut written = Vec::new();
    for (&raw, expected) in params.iter().zip(&expected) {
        written.clear();
        if let Kind::Parameter { ty: Some(ty), .. } = ast.node(NodeId::from_index(raw)).kind {
            render.ty(ty, 0, &mut written);
        }
        if !matches(expected, &written) {
            return error(SIGNATURE);
        }
    }
    written.clear();
    match sig.result {
        Some(result) => render.ty(result, 0, &mut written),
        None => written.push("(0".into()),
    }
    if !matches(pinned.result, &written) {
        return error(SIGNATURE);
    }
    Ok(())
}

/// Renders written types in the pinned prefix form.
struct Render<'a> {
    k: &'a Crate,
    types: &'a FxMap<u64, u32>,
    generics: &'a FxMap<u32, usize>,
    file: u32,
}

impl Render<'_> {
    fn ty(&self, node: NodeId, depth: u32, out: &mut Vec<String>) {
        let ast = &self.k.files[self.file as usize].ast;
        match ast.node(node).kind {
            Kind::Group(inner) => self.ty(inner, depth, out),
            Kind::NeverType => out.push("!".into()),
            Kind::Type { flavor, children } => {
                let children = ast.list(children);
                let child = |at: usize| NodeId::from_index(children[at]);
                match flavor {
                    TyFlavor::Tuple => {
                        out.push(format!("({}", children.len()));
                        for at in 0..children.len() {
                            self.ty(child(at), depth, out);
                        }
                    }
                    TyFlavor::Slice => {
                        out.push("[]".into());
                        self.ty(child(0), depth, out);
                    }
                    TyFlavor::Array => {
                        out.push("[;]".into());
                        self.ty(child(0), depth, out);
                    }
                    TyFlavor::PointerConst | TyFlavor::PointerMut => {
                        out.push(
                            if flavor == TyFlavor::PointerMut {
                                "*mut"
                            } else {
                                "*const"
                            }
                            .into(),
                        );
                        self.ty(child(0), depth, out);
                    }
                    TyFlavor::Ref | TyFlavor::RefMut => {
                        out.push(
                            if flavor == TyFlavor::RefMut {
                                "&mut"
                            } else {
                                "&"
                            }
                            .into(),
                        );
                        self.ty(child(children.len() - 1), depth, out);
                    }
                    TyFlavor::NotNull | TyFlavor::PatRange => out.push("?".into()),
                }
            }
            Kind::Path { .. } | Kind::Name => self.path(node, depth, out),
            _ => out.push("?".into()),
        }
    }

    /// A path: a primitive, one of the function's own parameters, or an
    /// alias's target; any other is `?`.
    fn path(&self, node: NodeId, depth: u32, out: &mut Vec<String>) {
        let k = self.k;
        let Some(&def) = self.types.get(&node_key(self.file, node.index())) else {
            out.push("?".into());
            return;
        };
        if let Some(index) = k.primitives.iter().position(|&p| p == def) {
            out.push(PRIMITIVES[index].into());
            return;
        }
        let d = &k.defs[def as usize];
        match d.kind {
            DefKind::Generic if d.file == self.file => match self.generics.get(&d.node) {
                Some(index) => out.push(format!("#{index}")),
                None => out.push("?".into()),
            },
            DefKind::Alias if d.file != NONE && depth < ALIAS_DEPTH => {
                let ast = &k.files[d.file as usize].ast;
                let target = match ast.node(NodeId::from_index(d.node)).kind {
                    Kind::Item(id) => match ast.item(id).kind {
                        ItemKind::TypeAlias { ty: Some(ty), .. }
                            if ast.list(ast.item(id).generics).is_empty() =>
                        {
                            Some(ty)
                        }
                        _ => None,
                    },
                    _ => None,
                };
                match target {
                    Some(ty) => Render {
                        file: d.file,
                        ..*self
                    }
                    .ty(ty, depth + 1, out),
                    None => out.push("?".into()),
                }
            }
            _ => out.push("?".into()),
        }
    }
}

/// The operand count of a prefix-form token.
fn arity(token: &str) -> usize {
    match token {
        "&" | "&mut" | "*const" | "*mut" | "[]" | "[;]" => 1,
        tuple if tuple.starts_with('(') => tuple[1..].parse().unwrap_or(0),
        _ => 0,
    }
}

/// Whether the written tokens match pinned type `expected`, whose `?`
/// matches any one written tree.
fn matches(expected: &str, written: &[String]) -> bool {
    let mut at = 0;
    for token in expected.split(' ') {
        if at >= written.len() {
            return false;
        }
        if token == "?" {
            // Skip one written tree.
            let mut open = 1;
            while open > 0 && at < written.len() {
                open += arity(&written[at]);
                open -= 1;
                at += 1;
            }
            continue;
        }
        if written[at] != token {
            return false;
        }
        at += 1;
    }
    at == written.len()
}
