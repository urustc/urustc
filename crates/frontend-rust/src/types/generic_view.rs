//! The generic-semantics view's added rows (PA21): canonical quantified
//! clauses, associated type families, opaque declarations and retained
//! proofs, after PA20's trait-semantics rows.
//!
//! Rows are written from typed facts only. The writer sorts at this
//! boundary; it derives nothing the typer did not record.

use std::fmt::Write as _;
use std::io::{self, Write};

use super::semantic::Pred;
use super::ty::ParamNames;
use super::{Subject, Typed};
use crate::names::{FxMap, NONE};
use crate::records::Records;

/// The added rows' counts, for the `eof` summary, in the view's order.
#[derive(Default)]
pub struct Counts {
    quantifiers: usize,
    families: usize,
    family_bounds: usize,
    family_regions: usize,
    opaques: usize,
    opaque_bounds: usize,
    hidden_types: usize,
    opaque_body_results: usize,
    opaque_implementations: usize,
    proofs: usize,
    proof_scopes: usize,
    proof_blocks: usize,
    proof_sources: usize,
    proof_owned: usize,
    proof_relations: usize,
    proof_types: usize,
}

impl Counts {
    /// Appends the count fields to the `eof` line.
    pub fn write(&self, line: &mut String) {
        let _ = write!(
            line,
            " quantifiers={} families={} family-bounds={} family-regions={} opaques={} opaque-bounds={} \
             hidden-types={} opaque-body-results={} opaque-implementations={} proofs={} proof-scopes={} \
             proof-blocks={} proof-sources={} proof-owned={} proof-relations={} proof-types={}",
            self.quantifiers,
            self.families,
            self.family_bounds,
            self.family_regions,
            self.opaques,
            self.opaque_bounds,
            self.hidden_types,
            self.opaque_body_results,
            self.opaque_implementations,
            self.proofs,
            self.proof_scopes,
            self.proof_blocks,
            self.proof_sources,
            self.proof_owned,
            self.proof_relations,
            self.proof_types
        );
    }
}

/// Writes the PA21 rows and returns their counts.
pub fn write_records(
    t: &Typed,
    names: &ParamNames,
    quantifiers: &[String],
    records: &mut Records<'_, impl Write>,
    line: &mut String,
) -> io::Result<Counts> {
    let mut counts = Counts::default();
    for (q, row) in quantifiers.iter().enumerate() {
        line.clear();
        let _ = write!(line, "quantifier {q} {row}");
        records.push(line.as_bytes());
        records.end()?;
    }
    counts.quantifiers = quantifiers.len();
    let index = QIndex::new(quantifiers);
    write_families(t, names, &index, records, line, &mut counts)?;
    write_opaques(t, names, &index, records, line, &mut counts)?;
    let c = super::proofrows::write_proofs(&t.proofs, names, records, line)?;
    counts.proofs = c.proofs;
    counts.proof_scopes = c.scopes;
    counts.proof_blocks = c.blocks;
    counts.proof_sources = c.sources;
    counts.proof_owned = c.owned;
    counts.proof_relations = c.relations;
    counts.proof_types = c.types;
    Ok(counts)
}

/// The quantifier of each of `preds` (the predicate rows, in order) that
/// a `for<..>` binder scopes, and the distinct quantifiers in first-use
/// order: `regions=n subject=S bound=..`, the binder's own lifetimes
/// `bound:0:i` and enclosing ones one binder further out (the
/// environment form's [`super::quantified::QDEPTH`] undone).
pub fn quantifier_table(
    k: &crate::names::Crate,
    t: &Typed,
    names: &ParamNames,
    preds: &[&Pred],
) -> (Vec<Option<u32>>, Vec<String>) {
    let mut rows = QuantifierRows::default();
    let mut foralls = Vec::with_capacity(preds.len());
    // A function's quantified opaque bounds precede its predicates'
    // (reference probes `/tmp/l130/D/probes/r{1..6}`: the result is
    // lowered before the where-clauses, an inline bound's too).
    let mut opaque = opaque_rows(t, names).into_iter().peekable();
    // A function's signature family applications instantiate their
    // quantified clauses before its own predicates; an impl's family
    // clauses follow every other declaration's (reference probes
    // `/tmp/l130/E/probes/q*.rs`, `unused-quantifier`).
    let mut instances = signature_instances(t, names, preds).into_iter().peekable();
    let impl_family = |owner: u32| {
        t.traits.families.contains_key(&owner)
            && t.traits
                .impls
                .iter()
                .any(|i| i.assoc.iter().any(|m| m.1 == owner))
    };
    let mut deferred: Vec<(usize, String)> = Vec::new();
    // A hidden quantified predicate numbers its quantifier in its place
    // (PA21 `result-header-result`: `T: Family` with `trait Family where
    // for<'a> Self::Item: A<'a>` before its listed equality's).
    let mut hidden: Vec<&(u32, u32, Pred)> = t.hidden_quantified.iter().collect();
    hidden.sort_by_key(|h| (h.0, h.1));
    let mut hidden = hidden.into_iter().peekable();
    let hidden_row = |rows: &mut QuantifierRows, h: &(u32, u32, Pred)| {
        if let super::semantic::Bound::Trait(r) = h.2.bound {
            rows.id(quantifier_row(
                t,
                names,
                &h.2,
                super::quantified::local_count(&t.types, &r),
            ));
        }
    };
    let mut listed: (u32, u32) = (u32::MAX, 0);
    for p in preds {
        while let Some((_, row)) = opaque.next_if(|o| o.0 <= p.owner) {
            rows.id(row);
        }
        while let Some((_, row)) = instances.next_if(|o| o.0 <= p.owner) {
            rows.id(row);
        }
        listed = if listed.0 == p.owner {
            (p.owner, listed.1 + 1)
        } else {
            (p.owner, 0)
        };
        while let Some(h) = hidden.next_if(|h| h.0 < p.owner || (h.0 == p.owner && h.1 <= listed.1))
        {
            hidden_row(&mut rows, h);
        }
        let key = crate::names::node_key(p.source.0, p.source.1);
        let count = t
            .semantic
            .callable_counts
            .get(&key)
            .or_else(|| t.traits.quantified.get(&key))
            .copied()
            .or_else(|| {
                let ast = &k.files.get(p.source.0 as usize)?.ast;
                match ast.node(crate::syntax::NodeId::from_index(p.source.1)).kind {
                    crate::syntax::Kind::Bound {
                        has_binder: true,
                        binders,
                        ..
                    } => Some(ast.list(binders).len() as u32),
                    // An elaborated quantified supertrait (PA21 `supertrait-
                    // bound`: `T: B` with `trait B: for<'a> A<'a>`).
                    _ => match p.bound {
                        super::semantic::Bound::Trait(r) => {
                            Some(super::quantified::local_count(&t.types, &r)).filter(|&n| n > 0)
                        }
                        // Its equality too (`result-inherited-result`).
                        super::semantic::Bound::Equal(v) => {
                            let mut regions = Vec::new();
                            super::semantic::regions_of(&t.types, p.subject, &mut regions);
                            super::semantic::regions_of(&t.types, v, &mut regions);
                            regions
                                .iter()
                                .filter(|&&x| super::quantified::is_local(x))
                                .filter_map(|x| x.as_bound())
                                .map(|(_, i)| i + 1)
                                .max()
                        }
                        _ => None,
                    },
                }
            });
        match count {
            Some(count) if impl_family(p.owner) => {
                deferred.push((foralls.len(), quantifier_row(t, names, p, count)));
                foralls.push(None);
            }
            Some(count) => foralls.push(Some(rows.id(quantifier_row(t, names, p, count)))),
            None => foralls.push(None),
        }
    }
    for h in hidden {
        hidden_row(&mut rows, h);
    }
    for (_, row) in instances {
        rows.id(row);
    }
    for (_, row) in opaque {
        rows.id(row);
    }
    for (at, row) in deferred {
        foralls[at] = Some(rows.id(row));
    }
    // The bodies' instances follow the declarations'.
    for &(count, subject, b) in t.quantified_instances.iter().chain(&t.super_instances) {
        let mut bound = String::new();
        super::semantic_text::write_bound(t, names, b, &mut bound);
        rows.id(format!(
            "regions={count} subject={} bound={}",
            names.id(subject),
            canonical_regions(&bound)
        ));
    }
    (foralls, rows.into_rows())
}

/// The quantifier rows each function's signature instantiates, by owner:
/// each family application its (written) signature names, in order,
/// instantiates the family's quantified clauses over one of its own type
/// parameters with that argument (`fn f<T>(x: Self::Out<T>)` and `type
/// Out<T> where for<'a> T: 'static` give `for<'a> T_f: 'static`).
fn signature_instances(t: &Typed, names: &ParamNames, preds: &[&Pred]) -> Vec<(u32, String)> {
    use super::ty::TyKind;
    let mut clauses: FxMap<u32, Vec<(u32, super::ty::TyId, String)>> = FxMap::default();
    for p in preds
        .iter()
        .filter(|p| t.traits.families.contains_key(&p.owner))
    {
        let key = crate::names::node_key(p.source.0, p.source.1);
        let Some(&count) = t.traits.quantified.get(&key) else {
            continue;
        };
        let super::semantic::Bound::Outlives(_) = p.bound else {
            continue;
        };
        let mut bound = String::new();
        super::semantic_text::write_bound(t, names, p.bound, &mut bound);
        clauses
            .entry(p.owner)
            .or_default()
            .push((count, p.subject, canonical_regions(&bound)));
    }
    let mut out = Vec::new();
    if clauses.is_empty() {
        return out;
    }
    for &(def, ty) in &t.def_types {
        let item = t.assoc.declared_fns.get(&def).copied().unwrap_or(ty);
        let TyKind::FnItem { sig, .. } = t.types.kind(item) else {
            continue;
        };
        let TyKind::Function { params, result, .. } = t.types.kind(sig) else {
            continue;
        };
        let mut stack: Vec<super::ty::TyId> = vec![result];
        stack.extend(t.types.list(params).iter().rev());
        while let Some(x) = stack.pop() {
            if !t.types.has_projections(x) {
                continue;
            }
            match t.types.kind(x) {
                TyKind::Projection {
                    def: family, targs, ..
                } => {
                    let items = t.types.list(targs);
                    for (count, subject, bound) in clauses.get(&family).into_iter().flatten() {
                        // A parameter subject is its argument; a composite
                        // one the instance its lowering interned
                        // ([`super::Cx::family_subject_instances`]).
                        let instance = match t.types.kind(*subject) {
                            TyKind::Param { index, .. } => items.get(index as usize).copied(),
                            _ => t.semantic.family_subjects.get(&(*subject, targs)).copied(),
                        };
                        if let Some(instance) = instance {
                            out.push((
                                def,
                                format!(
                                    "regions={count} subject={} bound={bound}",
                                    names.id(instance)
                                ),
                            ));
                        }
                    }
                }
                TyKind::Reference { referent: e, .. }
                | TyKind::Pointer { pointee: e, .. }
                | TyKind::Slice(e) => stack.push(e),
                TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                    stack.extend(t.types.list(items).iter().rev())
                }
                _ => {}
            }
        }
    }
    out.sort_by_key(|o| o.0);
    out
}

/// The quantifier rows of the opaque declarations' quantified bounds
/// with their owners, by owner (declaration order within one).
fn opaque_rows(t: &Typed, names: &ParamNames) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    for d in &t.opaques.decls {
        for (at, (&(subject, bound), &forall)) in d.bounds.iter().zip(&d.foralls).enumerate() {
            if let Some(count) = forall {
                out.push((d.owner, opaque_row(t, names, count, subject, bound)));
                for &(_, s, b) in d.elaborated.iter().filter(|e| e.0 == at as u32) {
                    out.push((d.owner, opaque_row(t, names, count, s, b)));
                }
            }
        }
    }
    out.sort_by_key(|o| o.0);
    out
}

/// The quantifier row of canonical bound `subject: bound` over `count`
/// own lifetimes.
fn opaque_row(
    t: &Typed,
    names: &ParamNames,
    count: u32,
    subject: super::ty::TyId,
    bound: super::semantic::Bound,
) -> String {
    let mut text = String::new();
    super::semantic_text::write_bound(t, names, bound, &mut text);
    format!("regions={count} subject={} bound={text}", names.id(subject))
}

/// The quantifier row of quantified predicate `p` over `count` own
/// lifetimes.
fn quantifier_row(t: &Typed, names: &ParamNames, p: &Pred, count: u32) -> String {
    let key = crate::names::node_key(p.source.0, p.source.1);
    let mut bound = String::new();
    // An elaboration of the bound shares its source (`trait A<'a>: 'a`
    // gives `for<'a> T::Item: 'a` for `type Item: for<'a> A<'a>`, PA21
    // `result-explicit-static-result`): its own row.
    let same = |b: super::semantic::Bound| match (b, p.bound) {
        (super::semantic::Bound::Trait(x), super::semantic::Bound::Trait(y)) => x.def == y.def,
        (super::semantic::Bound::Equal(_), super::semantic::Bound::Equal(_)) => true,
        _ => false,
    };
    match t.quantified_canon.get(&key).filter(|c| same(c.1)) {
        Some(&(subject, b)) => {
            super::semantic_text::write_bound(t, names, b, &mut bound);
            format!(
                "regions={count} subject={} bound={bound}",
                names.id(subject)
            )
        }
        None => {
            super::semantic_text::write_bound(t, names, p.bound, &mut bound);
            format!(
                "regions={count} subject={} bound={}",
                names.id(p.subject),
                canonical_regions(&bound)
            )
        }
    }
}

/// The quantifier of family clause `p` among `quantifiers`, when a
/// `for<..>` binder scopes it (its where-clause's).
fn family_quantifier(
    t: &Typed,
    names: &ParamNames,
    quantifiers: &QIndex<'_>,
    p: &Pred,
) -> Option<usize> {
    let key = crate::names::node_key(p.source.0, p.source.1);
    let count = t.traits.quantified.get(&key).copied()?;
    let row = quantifier_row(t, names, p, count);
    quantifiers.row(&row)
}

/// The quantifier of a quantified result bound `subject: bound` (its
/// environment form names its own lifetimes) among `quantifiers`: the
/// row spelling its subject and canonical bound.
pub fn result_quantifier(
    t: &Typed,
    names: &ParamNames,
    quantifiers: &QIndex<'_>,
    subject: super::ty::TyId,
    bound: super::semantic::Bound,
) -> Option<usize> {
    let mut text = String::new();
    super::semantic_text::write_bound(t, names, bound, &mut text);
    let local = text.match_indices("bound:").any(|(at, _)| {
        let rest = &text[at + 6..];
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        rest[..digits]
            .parse::<u32>()
            .is_ok_and(|d| d >= super::quantified::QDEPTH)
    });
    if !local {
        return None;
    }
    let suffix = format!(
        " subject={} bound={}",
        names.id(subject),
        canonical_regions(&text)
    );
    quantifiers.ending(&suffix)
}

/// The distinct quantifier rows in first-use order, indexed by their
/// text (a scan per row was quadratic in a crate's quantified uses).
#[derive(Default)]
struct QuantifierRows(FxMap<String, u32>);

impl QuantifierRows {
    /// The identity of quantifier `row`, added when new.
    fn id(&mut self, row: String) -> u32 {
        let next = self.0.len() as u32;
        *self.0.entry(row).or_insert(next)
    }

    /// The rows by identity.
    fn into_rows(self) -> Vec<String> {
        let mut rows = vec![String::new(); self.0.len()];
        for (row, at) in self.0 {
            rows[at as usize] = row;
        }
        rows
    }
}

/// The quantifier rows (distinct, in identity order) indexed by their
/// text and by the text after their region count (the first row with
/// it): a scan per lookup was quadratic in a crate's quantified clauses
/// (`trait Fam where for<'a> Self::Item: Bk<'a>, ..` with 8000 clauses).
pub struct QIndex<'q> {
    exact: FxMap<&'q str, usize>,
    suffix: FxMap<&'q str, usize>,
}

impl<'q> QIndex<'q> {
    pub fn new(rows: &'q [String]) -> QIndex<'q> {
        let mut exact = FxMap::default();
        let mut suffix = FxMap::default();
        for (at, row) in rows.iter().enumerate() {
            exact.entry(row.as_str()).or_insert(at);
            if let Some(rest) = row.strip_prefix("regions=") {
                let tail = &rest[rest.bytes().take_while(u8::is_ascii_digit).count()..];
                suffix.entry(tail).or_insert(at);
            }
        }
        QIndex { exact, suffix }
    }

    /// The row spelled `row`.
    pub fn row(&self, row: &str) -> Option<usize> {
        self.exact.get(row).copied()
    }

    /// The first row `regions=N<suffix>`.
    pub fn ending(&self, suffix: &str) -> Option<usize> {
        self.suffix.get(suffix).copied()
    }
}

/// `text` with each `bound:D:I` region in canonical form: an own
/// lifetime's depth less [`super::quantified::QDEPTH`], an enclosing one
/// a binder further out.
fn canonical_regions(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("bound:") {
        out.push_str(&rest[..at + 6]);
        rest = &rest[at + 6..];
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        match rest[..digits].parse::<u32>() {
            Ok(d) if d >= super::quantified::QDEPTH => {
                let _ = write!(out, "{}", d - super::quantified::QDEPTH);
            }
            Ok(d) => {
                let _ = write!(out, "{}", d + 1);
            }
            Err(_) => {}
        }
        rest = &rest[digits..];
    }
    out.push_str(rest);
    out
}

/// The opaque declarations in identity order, each with its bounds in
/// written order, then the defining bodies' results by function.
fn write_opaques(
    t: &Typed,
    names: &ParamNames,
    quantifiers: &QIndex<'_>,
    records: &mut Records<'_, impl Write>,
    line: &mut String,
    counts: &mut Counts,
) -> io::Result<()> {
    let own = |o: &&super::opaque::Opaque| o.source.0 != NONE;
    for (id, o) in t.opaques.decls.iter().filter(own).enumerate() {
        line.clear();
        let _ = write!(
            line,
            "opaque {id} owner={} source={}:{} application={} hidden=",
            o.owner,
            o.source.0,
            o.source.1,
            names.id(o.app)
        );
        // A hidden type naming a lifetime is private to its body.
        if o.view_hidden != NONE {
            let _ = write!(line, "{}", names.id(o.view_hidden));
            counts.hidden_types += 1;
        } else {
            line.push('-');
        }
        line.push_str(match o.trait_result {
            true => " role=trait-result storage-proof=pending",
            false => " role=defining-result storage-proof=pending",
        });
        records.push(line.as_bytes());
        records.end()?;
        counts.opaques += 1;
        for (index, &(subject, bound)) in o.bounds.iter().enumerate() {
            line.clear();
            let forall = o.foralls.get(index).copied().flatten().and_then(|count| {
                let row = opaque_row(t, names, count, subject, bound);
                quantifiers.row(&row)
            });
            if let Some(q) = forall {
                let _ = write!(line, "opaque-bound id={id} index={index} forall={q}");
                records.push(line.as_bytes());
                records.end()?;
                counts.opaque_bounds += 1;
                continue;
            }
            let _ = write!(
                line,
                "opaque-bound id={id} index={index} subject={} bound=",
                names.id(subject)
            );
            super::semantic_text::write_bound(t, names, bound, line);
            records.push(line.as_bytes());
            records.end()?;
            counts.opaque_bounds += 1;
        }
    }
    let mut results = t.opaques.body_results.clone();
    results.sort_by_key(|r| r.0);
    for (def, ty) in results {
        line.clear();
        let _ = write!(line, "opaque-body-result def={def} type={}", names.id(ty));
        records.push(line.as_bytes());
        records.end()?;
        counts.opaque_body_results += 1;
    }
    let mut impls: Vec<&super::opaque::Implementation> = t.opaques.implementations.iter().collect();
    impls.sort_by_key(|m| (m.owner, m.id));
    for m in impls {
        line.clear();
        let _ = write!(
            line,
            "opaque-implementation owner={} id={} type={} parent-regions={} regions=[",
            m.owner,
            m.id,
            names.id(m.ty),
            m.parent_regions
        );
        for (i, r) in m.regions.iter().enumerate() {
            if i > 0 {
                line.push(',');
            }
            let _ = r.write(line);
        }
        line.push(']');
        records.push(line.as_bytes());
        records.end()?;
        counts.opaque_implementations += 1;
    }
    Ok(())
}

/// The family rows by definition identity, each with its type-subject
/// contract (its predicate rows, in order) and its lifetime-subject
/// contract.
fn write_families(
    t: &Typed,
    names: &ParamNames,
    quantifiers: &QIndex<'_>,
    records: &mut Records<'_, impl Write>,
    line: &mut String,
    counts: &mut Counts,
) -> io::Result<()> {
    if t.traits.families.is_empty() {
        return Ok(());
    }
    let mut defs: Vec<u32> = t.traits.families.keys().copied().collect();
    defs.sort_unstable();
    let mut bounds: FxMap<u32, Vec<&Pred>> = FxMap::default();
    for p in &t.semantic.preds {
        if t.traits.families.contains_key(&p.owner) {
            bounds.entry(p.owner).or_default().push(p);
        }
    }
    for def in defs {
        let f = &t.traits.families[&def];
        line.clear();
        let _ = write!(
            line,
            "family def={def} captures={} regions={} complete=true",
            f.parent_regions,
            f.frame_regions()
        );
        records.push(line.as_bytes());
        records.end()?;
        counts.families += 1;
        // Its written contract rows come first; its result bounds (`type
        // Out<T>: A<T>`, `result-bound` rows) and elaborated rows follow.
        let written = t.semantic.family_rows.get(&def).copied().unwrap_or(0) as usize;
        let contract = bounds.get(&def).into_iter().flatten().take(written);
        for (index, p) in contract.enumerate() {
            line.clear();
            if let Some(q) = family_quantifier(t, names, quantifiers, p) {
                let _ = write!(line, "family-bound def={def} index={index} forall={q}");
                records.push(line.as_bytes());
                records.end()?;
                counts.family_bounds += 1;
                continue;
            }
            let _ = write!(
                line,
                "family-bound def={def} index={index} subject={} bound=",
                names.id(p.subject)
            );
            super::semantic_text::write_bound(t, names, p.bound, line);
            records.push(line.as_bytes());
            records.end()?;
            counts.family_bounds += 1;
        }
        let regions = f.outlives.iter().filter_map(|p| match p.subject {
            Subject::Region(r) => Some((r, p.bound)),
            Subject::Type(_) => None,
        });
        for (index, (longer, shorter)) in regions.enumerate() {
            line.clear();
            let _ = write!(line, "family-region def={def} index={index} longer=");
            let _ = longer.write(line);
            line.push_str(" shorter=");
            let _ = shorter.write(line);
            records.push(line.as_bytes());
            records.end()?;
            counts.family_regions += 1;
        }
    }
    Ok(())
}
