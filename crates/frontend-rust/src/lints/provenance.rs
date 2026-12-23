//! `implicit_provenance_casts` and `ptr_to_integer_transmute_in_consts`
//! (PA32's diagnostics used by core), after rustc_lint's
//! `ImplicitProvenanceCasts` and `CheckTransmutes`:
//!
//! - an `as` cast whose checked operand is a raw pointer and whose result
//!   is an integer is "pointer-to-integer cast uses exposed provenance";
//!   an integer cast to a raw pointer is "integer-to-pointer cast uses
//!   exposed provenance" (a function or reference operand is neither).
//!   Allow by default; the reference honors its levels without the
//!   `strict_provenance_lints` gate;
//! - a call of the `transmute` intrinsic (a source core's declaration,
//!   local or imported: [`declared_intrinsic`]) from a raw pointer to an
//!   integer, in the body of a `const fn` (a const impl's or const
//!   trait's member included) or of an associated constant, but not in a
//!   closure or inline `const` block there, is "pointers cannot be
//!   transmuted to integers during const evaluation". Warn by default.
//!
//! Each reports at its expression, at the levels there, so an `expect`
//! over an actual cast or transmute holds. They run in
//! [`super::staticrefs`]'s body pass, ordered as the reference orders them
//! (probes `student.tests/pa32/audit/provenance`): per closure unit,
//! after the body's unsafety, its transmutes in source order, then its
//! casts inner first (rustc's expression postorder), then its `static
//! mut` references and unreachable arms. Under `--cap-lints=allow` none
//! is looked for; casts only when an attribute names the lint, since
//! nothing else raises it from `allow`. Finding them is one scan of the
//! typed facts; only the files holding one walk their bodies.

use super::{Linter, expect::names_word};
use crate::lower::declared_intrinsic;
use crate::names::{FxMap, node_key};
use crate::syntax::{Kind, NodeId};
use crate::types::{
    CastKind, Fact, Typed,
    ty::{self, TyKind},
};

pub const POINTER_TO_INTEGER: &str = "pointer-to-integer cast uses exposed provenance";
pub const INTEGER_TO_POINTER: &str = "integer-to-pointer cast uses exposed provenance";
pub const TRANSMUTE: &str = "pointers cannot be transmuted to integers during const evaluation";

/// One finding's form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    PointerToInteger,
    IntegerToPointer,
    /// A pointer-to-integer `transmute` call, linted in a const body.
    Transmute,
}

impl Found {
    pub fn message(self) -> &'static str {
        match self {
            Found::PointerToInteger => POINTER_TO_INTEGER,
            Found::IntegerToPointer => INTEGER_TO_POINTER,
            Found::Transmute => TRANSMUTE,
        }
    }

    pub fn lint(self) -> super::Lint {
        match self {
            Found::Transmute => super::Lint::PtrToIntegerTransmuteInConsts,
            _ => super::Lint::ImplicitProvenanceCasts,
        }
    }
}

/// The crate's candidate casts and transmutes by node key, and the files
/// holding one.
#[derive(Default)]
pub struct Candidates {
    at: FxMap<u64, Found>,
    files: Vec<u32>,
}

impl Candidates {
    /// The candidates the lints may report (see the module docs).
    pub fn collect(linter: &Linter<'_>, typed: &Typed) -> Candidates {
        let mut found = Candidates::default();
        if linter.silent() {
            return found;
        }
        let k = linter.k;
        let transmute = k.names.find("transmute");
        let mut casts = false;
        for &(key, fact) in &typed.facts {
            let form = match fact {
                Fact::Cast {
                    kind: CastKind::PointerToInteger,
                    source,
                    ..
                } if matches!(typed.types.kind(source), TyKind::Pointer { .. }) => {
                    Found::PointerToInteger
                }
                Fact::Cast {
                    kind: CastKind::IntegerToPointer,
                    ..
                } => Found::IntegerToPointer,
                Fact::Call { .. }
                    if transmute.is_some() && pointer_transmute(linter, typed, key, transmute) =>
                {
                    Found::Transmute
                }
                _ => continue,
            };
            casts |= form != Found::Transmute;
            found.at.insert(key, form);
        }
        if casts && !names_lint(linter) {
            found.at.retain(|_, form| *form == Found::Transmute);
        }
        found.files = found.at.keys().map(|&key| (key >> 32) as u32).collect();
        found.files.sort_unstable();
        found.files.dedup();
        found
    }

    /// Whether file `file` holds a candidate.
    pub fn in_file(&self, file: u32) -> bool {
        self.files.binary_search(&file).is_ok()
    }

    /// The candidate at `node` of `file`.
    pub fn at(&self, file: u32, node: NodeId) -> Option<Found> {
        if self.at.is_empty() {
            return None;
        }
        self.at.get(&node_key(file, node.index())).copied()
    }
}

/// Whether the call fact at `key` calls `transmute` (name `name`) from a
/// raw pointer to an integer.
fn pointer_transmute(
    linter: &Linter<'_>,
    typed: &Typed,
    key: u64,
    name: Option<crate::names::intern::NameId>,
) -> bool {
    let k = linter.k;
    let (file, node) = ((key >> 32) as u32, key as u32);
    let ast = &k.files[file as usize].ast;
    let Kind::Call { callee, .. } = ast.node(NodeId::from_index(node)).kind else {
        return false;
    };
    let Some(&callee) = typed
        .node_types
        .get(file as usize)
        .and_then(|types| types.get(callee.index() as usize))
    else {
        return false;
    };
    if callee == crate::names::NONE {
        return false;
    }
    let TyKind::FnItem { def, targs, .. } = typed.types.kind(callee) else {
        return false;
    };
    if Some(k.defs[def as usize].name) != name || !declared_intrinsic(k, def) {
        return false;
    }
    match typed.types.list(targs) {
        &[src, dst] => {
            matches!(typed.types.kind(src), TyKind::Pointer { .. }) && ty::as_int(dst).is_some()
        }
        _ => false,
    }
}

/// Whether an attribute of the crate names `implicit_provenance_casts`:
/// without one the lint stays at `allow` everywhere.
fn names_lint(linter: &Linter<'_>) -> bool {
    linter.k.files.iter().any(|source| {
        let (ast, src) = (&source.ast, source.text.as_str());
        let forest = ast.attr_forest();
        ast.attr_captures()
            .iter()
            .any(|c| names_word(forest, src, (c.first, c.after), "implicit_provenance_casts"))
    })
}
