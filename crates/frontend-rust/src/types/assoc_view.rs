//! The trait-semantics view's associated-item rows (PA20): each impl's
//! selected associated type definitions, the associated declarations and
//! their result contracts, and the retained normalizations.
//!
//! Rows are written from typed facts only: the trait and impl tables'
//! associated maps, the definitions' types, and the result bounds and
//! normalizations type checking retained ([`super::Typed::assoc`]). The
//! writer sorts by declaration or `(file, node)` identity at this boundary.

use std::fmt::Write as _;
use std::io::{self, Write};

use super::Typed;
use super::semantic::Bound;
use super::ty::{List, ParamNames, TyId};
use crate::names::FxMap;
use crate::records::Records;

/// A declaration and its arguments, and the constant selected for them and
/// its arguments: each `(lifetimes as raw regions, types)`.
pub type Dispatch = (u32, (List, List), u32, (List, List));

/// A result requirement of an associated type declaration: its subject
/// (the formal projection or a projection over it) and bound.
#[derive(Clone, Copy, Debug)]
pub struct ResultBound {
    pub subject: TyId,
    pub bound: ResultKind,
}

#[derive(Clone, Copy, Debug)]
pub enum ResultKind {
    /// One of PA19's predicate bounds.
    Pred(Bound),
    /// `<subject> == ty`: an associated equality.
    Equal(TyId),
}

/// The associated facts type checking retains for the trait view.
#[derive(Default)]
pub struct AssocView {
    /// Each associated type declaration's result bounds in contract order.
    pub results: FxMap<u32, Vec<ResultBound>>,
    /// A function's declared item type when its signature normalizes to
    /// another (its uses instantiate the contracts it names).
    pub declared_fns: FxMap<u32, TyId>,
    /// `(file, node)`, original and normal form of each retained source
    /// type that names a projection.
    pub nodes: Vec<((u32, u32), TyId, TyId)>,
    /// Header predicate nodes normalized under their owner's assumptions
    /// (listed over `nodes`' rows for the same source).
    pub header_nodes: Vec<((u32, u32), TyId, TyId)>,
    /// A declaration template's original and normal form.
    pub defs: Vec<(u32, TyId, TyId)>,
    /// Every associated constant (trait, trait impl and inherent) whose
    /// declaration is checked.
    pub consts: Vec<u32>,
    /// The inherent associated type aliases whose target is lowered.
    pub inherent_types: Vec<u32>,
    /// Each completed value dispatch: the declaration and its arguments,
    /// the selected constant and its arguments (each `(lifetimes as raw
    /// regions, types)`).
    pub dispatches: Vec<Dispatch>,
    /// A quantified result bound's subject in its binder's canonical form
    /// by its item form, when that differs (PA21 `result-captured-owner`:
    /// `<Self as Family<'^1_0>>::Item` for `<Self as Family<'^0_0>>::Item`
    /// under `type Item: for<'a> A<'a, ..>`), for its `forall` row.
    pub quantified_subjects: FxMap<TyId, TyId>,
}

/// The added rows' counts, for the `eof` summary.
#[derive(Default)]
pub struct Counts {
    type_members: usize,
    constant_members: usize,
    result_contracts: usize,
    result_bounds: usize,
    impl_constants: usize,
    constant_uses: usize,
    constant_dispatches: usize,
    normalized_nodes: usize,
    normalized_definitions: usize,
}

impl Counts {
    /// Appends the count fields to the `eof` line.
    pub fn write(&self, line: &mut String) {
        let _ = write!(
            line,
            " type-members={} constant-members={} result-contracts={} result-bounds={} impl-constants={} \
             constant-uses={} constant-dispatches={} normalized-nodes={} normalized-definitions={}",
            self.type_members,
            self.constant_members,
            self.result_contracts,
            self.result_bounds,
            self.impl_constants,
            self.constant_uses,
            self.constant_dispatches,
            self.normalized_nodes,
            self.normalized_definitions
        );
    }
}

/// The type of definition `def`, or `None`.
fn def_type(t: &Typed, def: u32) -> Option<TyId> {
    t.def_types
        .binary_search_by_key(&def, |d| d.0)
        .ok()
        .map(|at| t.def_types[at].1)
}

/// Writes the `impl-type` rows of the trait impl whose `Self` is
/// `self_def`, in its trait's declaration order.
pub fn write_impl_types(
    t: &Typed,
    self_def: u32,
    records: &mut Records<'_, impl Write>,
    line: &mut String,
) -> io::Result<()> {
    let Some(&at) = t.traits.impl_of.get(&self_def) else {
        return Ok(());
    };
    for &(declared, own) in &t.traits.impls[at as usize].assoc {
        line.clear();
        let _ = write!(
            line,
            "impl-type owner={self_def} declaration={declared} definition={own}"
        );
        records.push(line.as_bytes());
        records.end()?;
    }
    Ok(())
}

/// An associated member row's kind.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Member {
    /// A trait's associated type declaration.
    Declared,
    /// A trait impl's associated type definition.
    Defined,
    /// An associated constant (trait, impl or inherent).
    Constant,
}

/// Writes lifetime arguments `regions` (raw) and then `items` as
/// `arguments=[...]` values.
fn write_regions_items(
    t: &Typed,
    names: &ParamNames,
    regions: List,
    items: List,
    line: &mut String,
) {
    line.push('[');
    for (i, &r) in t.types.list(regions).iter().enumerate() {
        if i > 0 {
            line.push(',');
        }
        line.push_str("region:");
        let _ = super::ty::Region::from_raw(r).write(line);
    }
    for (i, &a) in t.types.list(items).iter().enumerate() {
        if i > 0 || regions != List::EMPTY {
            line.push(',');
        }
        t.types.write_argument(a, names, line);
    }
    line.push(']');
}

/// Writes `items` as `arguments=[...]` values (types and const values).
fn write_items(t: &Typed, names: &ParamNames, items: List, line: &mut String) {
    line.push('[');
    for (i, &a) in t.types.list(items).iter().enumerate() {
        if i > 0 {
            line.push(',');
        }
        t.types.write_argument(a, names, line);
    }
    line.push(']');
}

/// Writes the `impl-constant` rows (impls in the view's validation
/// order, members in their trait's declaration order), the `constant-use` rows by
/// `(file, node)` and the completed dispatches by declaration and
/// arguments.
fn write_constants(
    t: &Typed,
    names: &ParamNames,
    records: &mut Records<'_, impl Write>,
    line: &mut String,
    counts: &mut Counts,
) -> io::Result<()> {
    for i in &t.semantic.impls {
        let Some(&at) = t.traits.impl_of.get(&i.self_def) else {
            continue;
        };
        let imp = &t.traits.impls[at as usize];
        for &(declared, own) in &imp.consts {
            let (selected, default) = if own == crate::names::NONE {
                (declared, true)
            } else {
                (own, false)
            };
            line.clear();
            let _ = write!(
                line,
                "impl-constant owner={} declaration={declared} selected={selected} default={default}",
                imp.self_def
            );
            records.push(line.as_bytes());
            records.end()?;
            counts.impl_constants += 1;
        }
    }
    let mut uses: Vec<(u64, (u32, List))> = t.const_uses.iter().map(|(&k, &v)| (k, v)).collect();
    uses.sort_unstable_by_key(|u| u.0);
    for (key, (def, args)) in uses {
        line.clear();
        let _ = write!(
            line,
            "constant-use source={}:{} definition={def} arguments=",
            key >> 32,
            key as u32
        );
        match t.const_regions.get(&key) {
            Some(&regions) => write_regions_items(t, names, regions, args, line),
            None => write_items(t, names, args, line),
        }
        records.push(line.as_bytes());
        records.end()?;
        counts.constant_uses += 1;
    }
    for &(declared, (regions, args), selected, (sregions, sargs)) in &t.assoc.dispatches {
        line.clear();
        let _ = write!(line, "constant-dispatch declaration={declared} arguments=");
        write_regions_items(t, names, regions, args, line);
        let _ = write!(line, " selected={selected} arguments=");
        write_regions_items(t, names, sregions, sargs, line);
        records.push(line.as_bytes());
        records.end()?;
        counts.constant_dispatches += 1;
    }
    Ok(())
}

/// Writes one result bound's `bound=` value.
fn write_bound(t: &Typed, names: &ParamNames, bound: ResultKind, line: &mut String) {
    match bound {
        ResultKind::Equal(ty) => {
            let _ = write!(line, "projection-equal:{}", names.id(ty));
        }
        ResultKind::Pred(bound) => super::semantic_text::write_bound(t, names, bound, line),
    }
}

/// Writes the associated declaration rows in declaration order, then the
/// normalizations, and returns the counts.
pub fn write_members(
    t: &Typed,
    names: &ParamNames,
    quantifiers: &[String],
    records: &mut Records<'_, impl Write>,
    line: &mut String,
) -> io::Result<Counts> {
    let mut counts = Counts::default();
    let quantifiers = super::generic_view::QIndex::new(quantifiers);
    let quantifiers = &quantifiers;
    // Types and constants interleave in declaration order.
    let mut members: Vec<(u32, Member)> = Vec::new();
    for decl in &t.traits.decls {
        members.extend(decl.assoc.iter().map(|&d| (d, Member::Declared)));
    }
    for imp in &t.traits.impls {
        members.extend(imp.assoc_defined.iter().map(|&d| (d, Member::Defined)));
    }
    members.extend(t.assoc.consts.iter().map(|&d| (d, Member::Constant)));
    members.extend(t.assoc.inherent_types.iter().map(|&d| (d, Member::Defined)));
    members.sort_unstable();
    members.dedup();
    for (def, member) in members {
        let Some(ty) = def_type(t, def) else {
            continue;
        };
        line.clear();
        if member == Member::Constant {
            let _ = write!(line, "associated-constant def={def} type={}", names.id(ty));
            records.push(line.as_bytes());
            records.end()?;
            counts.constant_members += 1;
            continue;
        }
        let _ = write!(line, "associated-type def={def} type={}", names.id(ty));
        records.push(line.as_bytes());
        records.end()?;
        counts.type_members += 1;
        if member == Member::Defined {
            continue;
        }
        line.clear();
        let _ = write!(
            line,
            "result-contract def={def} projection={}",
            names.id(ty)
        );
        records.push(line.as_bytes());
        records.end()?;
        counts.result_contracts += 1;
        let Some(bounds) = t.assoc.results.get(&def) else {
            continue;
        };
        for (index, b) in bounds.iter().enumerate() {
            line.clear();
            // A quantified result bound lists its quantifier (PA21).
            if let ResultKind::Pred(bound) = b.bound
                && let Some(q) = super::generic_view::result_quantifier(
                    t,
                    names,
                    quantifiers,
                    t.assoc
                        .quantified_subjects
                        .get(&b.subject)
                        .copied()
                        .unwrap_or(b.subject),
                    bound,
                )
            {
                let _ = write!(line, "result-bound def={def} index={index} forall={q}");
                records.push(line.as_bytes());
                records.end()?;
                counts.result_bounds += 1;
                continue;
            }
            // So does a quantified equality (PA21 `result-declared-result`:
            // `type Item: for<'a> A<'a, Out = &'a u8>`).
            if let ResultKind::Equal(value) = b.bound {
                let suffix = format!(
                    " subject={} bound=projection-equal:{}",
                    names.id(b.subject),
                    names.id(value)
                );
                if let Some(q) = quantifiers.ending(&suffix) {
                    let _ = write!(line, "result-bound def={def} index={index} forall={q}");
                    records.push(line.as_bytes());
                    records.end()?;
                    counts.result_bounds += 1;
                    continue;
                }
            }
            let _ = write!(
                line,
                "result-bound def={def} index={index} subject={} bound=",
                names.id(b.subject)
            );
            write_bound(t, names, b.bound, line);
            records.push(line.as_bytes());
            records.end()?;
            counts.result_bounds += 1;
        }
    }
    write_constants(t, names, records, line, &mut counts)?;
    let mut nodes = t.assoc.header_nodes.clone();
    nodes.extend_from_slice(&t.assoc.nodes);
    nodes.sort_by_key(|n| n.0);
    nodes.dedup_by_key(|n| n.0);
    for ((file, node), original, result) in nodes {
        line.clear();
        let _ = write!(
            line,
            "normalized-node source={file}:{node} original={} result={}",
            names.id(original),
            names.id(result)
        );
        records.push(line.as_bytes());
        records.end()?;
        counts.normalized_nodes += 1;
    }
    let mut defs = t.assoc.defs.clone();
    defs.sort_by_key(|d| d.0);
    defs.dedup_by_key(|d| d.0);
    for (def, original, result) in defs {
        line.clear();
        let _ = write!(
            line,
            "normalized-definition def={def} original={} result={}",
            names.id(original),
            names.id(result)
        );
        records.push(line.as_bytes());
        records.end()?;
        counts.normalized_definitions += 1;
    }
    Ok(counts)
}
