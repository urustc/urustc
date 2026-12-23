//! The `ineffective_unstable_trait_impl` lint (PA41, deny by default): in
//! a staged crate, an `#[unstable]` trait impl whose trait and header are
//! fully stable cannot be hidden, as rustc's `CheckTraitImplStable`
//! decides. It is reported at the impl's own `#[unstable]` attribute
//! with the impl's levels, after the deprecated imports and before the
//! other attribute contracts (the reference's order).
//!
//! A header is fully stable unless a path in it (the trait's included)
//! resolves to an unstable declaration, it holds `!` other than a
//! function pointer's return type, or a function pointer with an
//! unstable calling convention. A declaration without its own
//! `#[stable]` or `#[unstable]` inherits an unstable parent's
//! stability; generic parameters and primitives have none. An
//! `#[unstable_feature_bound]` naming the impl's own feature keeps the
//! impl unstable in effect, so it is not linted.
//!
//! A `const` impl is as const-stable as its trait (rustc's
//! `TraitImplConstStabilityMismatch`), and is never marked const-stable
//! itself while `const_trait_impl` is unstable.

use crate::attr::{AttrInput, AttrKind};
use crate::lints::{LResult, Lint, LintError, Linter};
use crate::literal::Literal;
use crate::names::{DefKind, FxMap, NONE, Ns, Target, node_key};
use crate::syntax::{ItemKind, Kind, NodeId};
use crate::tree::ident_name;

const INEFFECTIVE: &str =
    "unstable annotation has no effect on an impl of stable types and a stable trait";

const MISMATCH: &str =
    "const stability on the impl does not match the const stability on the trait";
const CONST_STABLE: &str = "const impls cannot be marked const-stable";

/// The calling conventions a function pointer may name on stable Rust.
const STABLE_ABIS: [&str; 20] = [
    "Rust",
    "C",
    "C-unwind",
    "system",
    "system-unwind",
    "cdecl",
    "cdecl-unwind",
    "stdcall",
    "stdcall-unwind",
    "fastcall",
    "fastcall-unwind",
    "thiscall",
    "thiscall-unwind",
    "aapcs",
    "aapcs-unwind",
    "win64",
    "win64-unwind",
    "sysv64",
    "sysv64-unwind",
    "efiapi",
];

/// Reports each ineffective `#[unstable]` trait impl of a staged crate.
pub fn check(linter: &mut Linter<'_>) -> LResult<()> {
    let k = linter.k;
    let mut seen = FxMap::default();
    let candidates: Vec<(u32, String)> = (linter.stability.unstable.iter())
        .filter(|(def, _)| trait_impl(linter, *def).is_some())
        .filter(|(def, _)| {
            let d = k.defs[*def as usize];
            seen.insert(node_key(d.file, d.node), ()).is_none()
        })
        .map(|(def, policy)| (*def, policy.feature.clone()))
        .collect();
    if candidates.is_empty() {
        return Ok(());
    }
    let mut facts = Facts::new(linter);
    for (def, feature) in candidates {
        let attrs = linter.item_attrs(def)?;
        let d = k.defs[def as usize];
        let source = &k.files[d.file as usize];
        let (forest, src) = (source.ast.attr_forest(), source.text.as_str());
        let mut unstable = None;
        let mut bound = false;
        for effect in attrs.iter() {
            let AttrKind::Normal(item) = effect.attr.kind else {
                continue;
            };
            if item.path.is_word(forest, src, "unstable") {
                unstable = unstable.or(Some(effect.attr.span.lo));
            } else if item.path.is_word(forest, src, "unstable_feature_bound")
                && let AttrInput::Group(group) = item.input
            {
                bound |= forest.children(group).any(|id| {
                    ident_name(src, forest.node(id)).is_some_and(|(name, _)| name == feature)
                });
            }
        }
        let Some(at) = unstable else {
            continue;
        };
        if bound || !facts.header_stable(linter, def) {
            continue;
        }
        let levels = linter.levels_with(def, &attrs)?;
        let error = LintError::new(d.file, at, INEFFECTIVE);
        linter.report(&levels, Lint::IneffectiveUnstableTraitImpl, error)?;
    }
    Ok(())
}

/// Reports a staged crate's first `const` trait impl marked const-stable,
/// or whose const stability (an unmarked one's is stable) differs from
/// its trait's; a trait without one is not compared.
pub fn check_constness(linter: &Linter<'_>) -> LResult<()> {
    let k = linter.k;
    let stability = &linter.stability;
    // Per trait path of such an impl, its place in `const_impls`.
    let mut paths: FxMap<u64, u32> = FxMap::default();
    for (at, &(def, _)) in stability.const_impls.iter().enumerate() {
        let file = k.defs[def as usize].file;
        if linter.requests(file, "const_trait_impl")
            && let Some((trait_path, _)) = trait_impl(linter, def)
        {
            paths.insert(node_key(file, trait_path.index()), at as u32);
        }
    }
    if paths.is_empty() {
        return Ok(());
    }
    // The traits' own const stability, if any.
    let of_trait = |def: u32| {
        let unstable = match k.imported.contains(def) {
            true => k.imported.const_unstable(def).is_some(),
            false => (stability.const_unstable)
                .binary_search_by_key(&def, |p| p.0)
                .is_ok(),
        };
        let stable = stability.const_stable.binary_search(&def).is_ok();
        (unstable || stable).then_some(stable)
    };
    let mut first: Option<(u32, u32, &str)> = None;
    for r in &k.refs {
        let Target::Def(def) = r.target else {
            continue;
        };
        if r.ns != Ns::Type || def == NONE || k.defs[def as usize].kind != DefKind::Trait {
            continue;
        }
        let Some(&at) = paths.get(&node_key(r.file, r.node)) else {
            continue;
        };
        let (block, own) = stability.const_impls[at as usize];
        let message = match (own, of_trait(def)) {
            (Some(true), _) => CONST_STABLE,
            (own, Some(stable)) if own.is_none_or(|own| own) != stable => MISMATCH,
            _ => continue,
        };
        let d = k.defs[block as usize];
        let ast = &k.files[d.file as usize].ast;
        let lo = ast.node(NodeId::from_index(d.node)).span.lo;
        if first.is_none_or(|f| (d.file, lo) < (f.0, f.1)) {
            first = Some((d.file, lo, message));
        }
    }
    match first {
        Some((file, at, message)) => Err(LintError::new(file, at, message)),
        None => Ok(()),
    }
}

/// Whether impl block `def` is a derived one: a `const` one is
/// const-unstable in a staged crate, as rustc's derive marks it.
pub(super) fn is_derived(linter: &Linter<'_>, def: u32) -> LResult<bool> {
    let source = &linter.k.files[linter.k.defs[def as usize].file as usize];
    let (forest, src) = (source.ast.attr_forest(), source.text.as_str());
    Ok(
        (linter.item_attrs(def)?.iter()).any(|effect| match effect.attr.kind {
            AttrKind::Normal(item) => item.path.is_word(forest, src, "automatically_derived"),
            _ => false,
        }),
    )
}

/// Whether `def` is the block of a `const` impl of a trait.
pub(super) fn is_const_impl(linter: &Linter<'_>, def: u32) -> bool {
    let d = linter.k.defs[def as usize];
    let ast = &linter.k.files[d.file as usize].ast;
    let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
        return false;
    };
    matches!(
        ast.item(id).kind,
        ItemKind::Impl {
            is_const: true,
            trait_path: Some(_),
            ..
        }
    )
}

/// The trait path and self type nodes of impl block `def`'s item when it
/// implements a trait.
fn trait_impl(linter: &Linter<'_>, def: u32) -> Option<(NodeId, NodeId)> {
    let d = linter.k.defs[def as usize];
    if d.kind != DefKind::SelfType || d.file == NONE {
        return None;
    }
    let ast = &linter.k.files[d.file as usize].ast;
    let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
        return None;
    };
    match ast.item(id).kind {
        ItemKind::Impl {
            trait_path: Some(trait_path),
            ty,
            ..
        } => Some((trait_path, ty)),
        _ => None,
    }
}

/// The resolutions and stabilities the headers read, once.
struct Facts {
    /// Each resolved path node, by `node_key(unit, node)`.
    resolved: FxMap<u64, u32>,
    /// The imported declarations their metadata marks unstable.
    imported: FxMap<u32, ()>,
    /// Each declaration's stability, once read.
    stable: FxMap<u32, bool>,
}

impl Facts {
    fn new(linter: &Linter<'_>) -> Facts {
        let k = linter.k;
        let resolved = (k.refs.iter())
            .filter_map(|r| match r.target {
                Target::Def(def) if def != NONE => Some((node_key(r.file, r.node), def)),
                _ => None,
            })
            .collect();
        let imported = (0..k.imported.graph.crates.len() as u32)
            .flat_map(|c| {
                (k.imported.artifact(c).stability().unstable())
                    .map(move |(ordinal, _)| (k.imported.def_of(c, ordinal), ()))
            })
            .collect();
        Facts {
            resolved,
            imported,
            stable: FxMap::default(),
        }
    }

    /// Whether impl block `def`'s trait path and self type are fully
    /// stable.
    fn header_stable(&mut self, linter: &Linter<'_>, def: u32) -> bool {
        let Some((trait_path, ty)) = trait_impl(linter, def) else {
            return false;
        };
        let file = linter.k.defs[def as usize].file;
        // The self type's subtree follows the trait path's (postorder).
        self.subtree_stable(linter, file, trait_path, 0)
            && self.subtree_stable(linter, file, ty, trait_path.index() + 1)
    }

    /// Whether the type subtree at `root` of unit `file`, whose nodes are
    /// the IDs from `floor` up to `root` within its span, is stable.
    fn subtree_stable(&mut self, linter: &Linter<'_>, file: u32, root: NodeId, floor: u32) -> bool {
        let source = &linter.k.files[file as usize];
        let ast = &source.ast;
        let span = ast.node(root).span;
        // `!` as a function pointer's return type is stable.
        let mut returns = Vec::new();
        for id in (floor..=root.index()).rev() {
            let node = ast.node(NodeId::from_index(id));
            if node.span.lo < span.lo || node.span.hi > span.hi {
                break;
            }
            match node.kind {
                Kind::NeverType if !returns.contains(&id) => return false,
                Kind::FunctionType(fn_type) => {
                    let fn_type = ast.fn_type(fn_type);
                    let stable_abi = fn_type.abi.is_none_or(|abi| match ast.node(abi).kind {
                        Kind::Literal(lit) => matches!(ast.literal_value(&source.text, lit),
                            Literal::Str(abi) if STABLE_ABIS.contains(&abi)),
                        _ => false,
                    });
                    if !stable_abi {
                        return false;
                    }
                    returns.extend(fn_type.result.map(NodeId::index));
                }
                _ => {}
            }
            if let Some(&def) = self.resolved.get(&node_key(file, id))
                && !self.declaration_stable(linter, def)
            {
                return false;
            }
        }
        true
    }

    /// Whether declaration `def` is stable: its own stability attribute,
    /// else an unstable parent's; a module path segment is not checked.
    fn declaration_stable(&mut self, linter: &Linter<'_>, def: u32) -> bool {
        if let Some(&stable) = self.stable.get(&def) {
            return stable;
        }
        let k = linter.k;
        let d = k.defs[def as usize];
        let stable = if k.imported.contains(def) {
            !self.imported.contains_key(&def)
        } else if d.file == NONE
            || matches!(
                d.kind,
                DefKind::Module
                    | DefKind::Generic
                    | DefKind::Local
                    | DefKind::Parameter
                    | DefKind::Lifetime
                    | DefKind::Primitive
                    | DefKind::SelfType
            )
        {
            true
        } else {
            match own_stability(linter, def) {
                Some(stable) => stable,
                None => self.inherited(linter, linter.lint_parent(def)),
            }
        };
        self.stable.insert(def, stable);
        stable
    }

    /// Whether a declaration without its own stability attribute under
    /// parent `parent` is stable: only an unstable ancestor makes it
    /// unstable.
    fn inherited(&mut self, linter: &Linter<'_>, mut parent: u32) -> bool {
        while parent != NONE {
            if let Some(stable) = own_stability(linter, parent) {
                return stable;
            }
            if parent == linter.k.root_def {
                break;
            }
            parent = linter.lint_parent(parent);
        }
        true
    }
}

/// Whether `def`'s own attributes mark it stable or unstable, if either.
fn own_stability(linter: &Linter<'_>, def: u32) -> Option<bool> {
    let k = linter.k;
    let file = match def == k.root_def {
        true => 0,
        false => k.defs[def as usize].file,
    };
    // A declaration without a source unit (a metadata crate's, such as a
    // host macro crate's `proc_macro` items) states no attribute here:
    // its parents decide, else it is stable.
    if file == NONE {
        return None;
    }
    let (own, inner) = linter.item_attr_files(def).ok()?;
    let groups = std::iter::once((file, own)).chain(inner);
    for (file, attrs) in groups {
        let source = &k.files[file as usize];
        let (forest, src) = (source.ast.attr_forest(), source.text.as_str());
        for effect in attrs.iter() {
            let AttrKind::Normal(item) = effect.attr.kind else {
                continue;
            };
            if item.path.is_word(forest, src, "stable") {
                return Some(true);
            }
            if item.path.is_word(forest, src, "unstable") {
                return Some(false);
            }
        }
    }
    None
}
