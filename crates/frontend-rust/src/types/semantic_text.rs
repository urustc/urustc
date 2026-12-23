//! The `--emit-semantics` writer (PA19): the declaration records
//! [`super::semantic`] gathers and the selections body typing made,
//! printed with the view's type identities; maps sort by declaration or
//! `(file, node)` identity only here.

use std::io::{self, Write};

use super::Typed;
use super::semantic::{Arg, Bound, Call, ImplUse, Origin, OwnerKind, Param, Path, PathKind, Pred};
use super::traits::TraitRef;
use super::ty::{List, Region, TyId, TyKind};
use crate::names::{Crate, FxMap, NONE};
use crate::records::Records;

fn pair(records: &mut Records<'_, impl Write>, label: &[u8], (file, node): (u32, u32)) {
    records.push(label);
    records.push_u32(file);
    records.push(b":");
    records.push_u32(node);
}

/// The printed identities of the types: const parameter terms and
/// const values are not types of the view, and an aggregate
/// instantiated with its own parameters is its reserved identity.
pub(super) fn printed_ids(t: &Typed) -> Vec<u32> {
    let types = &t.types;
    let mut reserved: FxMap<u32, TyId> = FxMap::default();
    let mut ids = vec![NONE; types.len()];
    let mut next = 0u32;
    for ty in types.listing_order(t.library_types.print_order(types.len() as u32)) {
        if t.layout_only.contains(&ty) {
            continue;
        }
        // A quantified predicate's environment form prints as its
        // canonical type (PA21).
        if let Some(&c) = t.quantified_alias.get(&ty)
            && c < ty
            && super::quantified::same_but_regions(types, c, ty)
        {
            ids[ty as usize] = ids[c as usize];
            continue;
        }
        match types.kind(ty) {
            TyKind::ConstParam { .. } | TyKind::ConstValue { .. } => continue,
            // A builtin auto trait's `Self` (PA23).
            TyKind::Param { def, .. } if t.param_names.autos.contains(&def) => continue,
            TyKind::Adt { def, args, targs } if args == List::EMPTY && targs == List::EMPTY => {
                if t.param_names.adts.contains_key(&def) {
                    reserved.entry(def).or_insert(ty);
                }
            }
            TyKind::Adt { def, .. } => {
                if let Some(&own) = reserved.get(&def)
                    && t.param_names.is_identity(types, ty)
                {
                    ids[ty as usize] = ids[own as usize];
                    continue;
                }
            }
            _ => {}
        }
        ids[ty as usize] = next;
        next += 1;
    }
    ids
}

/// Writes a predicate's `bound=` value.
pub(super) fn write_bound(
    t: &Typed,
    names: &super::ty::ParamNames,
    bound: Bound,
    line: &mut String,
) {
    use std::fmt::Write as _;
    match bound {
        Bound::Copy => line.push_str("copy"),
        Bound::Clone => line.push_str("clone"),
        Bound::Sized => line.push_str("sized"),
        Bound::Outlives(r) => {
            line.push_str("outlives:");
            let _ = r.write(line);
        }
        Bound::Trait(tref) => match names.autos.iter().position(|&d| d == tref.def) {
            Some(index) => {
                let _ = write!(line, "auto:{}", crate::names::library::AUTO_TRAITS[index]);
            }
            None => {
                let _ = write!(line, "trait:{} ", tref.def);
                write_trait_args(t, names, tref, line);
            }
        },
        Bound::Equal(ty) => {
            let _ = write!(line, "projection-equal:{}", names.id(ty));
        }
    }
}

fn write_trait_args(t: &Typed, names: &super::ty::ParamNames, tref: TraitRef, out: &mut String) {
    out.push_str("arguments=[");
    let mut first = true;
    for &r in t.types.list(tref.args) {
        if !first {
            out.push(',');
        }
        first = false;
        out.push_str("region:");
        let _ = Region::from_raw(r).write(out);
    }
    for &a in t.types.list(tref.targs).iter().skip(1) {
        if !first {
            out.push(',');
        }
        first = false;
        t.types.write_argument(a, names, out);
    }
    out.push(']');
}

/// Writes the method-call, path and implementation-use records.
fn write_body_records(
    t: &Typed,
    names: &super::ty::ParamNames,
    records: &mut Records<'_, impl Write>,
    line: &mut String,
) -> io::Result<()> {
    use std::fmt::Write as _;
    let s = &t.semantic;
    let id = |ty: TyId| names.id(ty);
    let mut calls: Vec<&Call> = s.calls.iter().collect();
    calls.sort_by_key(|c| c.source);
    for c in calls {
        line.clear();
        let _ = write!(
            line,
            "method-call source={}:{} method={} callable={} dereferences={} borrow=",
            c.source.0,
            c.source.1,
            c.method,
            id(c.callable),
            c.derefs
        );
        if c.borrow == NONE {
            line.push('-');
        } else {
            let _ = write!(line, "{}", id(c.borrow));
        }
        let origin = match c.origin {
            Origin::Inherent => "inherent",
            Origin::Bound => "bound",
            Origin::Lexical => "lexical",
        };
        let _ = write!(line, " receiver={} origin={origin}", id(c.receiver));
        records.push(line.as_bytes());
        records.end()?;
    }
    // Inherent paths, then trait paths, each by source.
    let mut paths: Vec<&Path> = s.paths.iter().collect();
    paths.sort_by_key(|p| (matches!(p.kind, PathKind::Trait { .. }), p.source));
    for p in paths {
        line.clear();
        match p.kind {
            PathKind::Inherent {
                implementation,
                prefix,
                annotation,
            } => {
                let _ = write!(
                    line,
                    "inherent-path source={}:{} method={} implementation={implementation} prefix={}:{} annotation={annotation}",
                    p.source.0, p.source.1, p.method, prefix.0, prefix.1
                );
            }
            PathKind::Trait {
                trait_def,
                explicit,
                bound,
                subject,
            } => {
                let _ = write!(
                    line,
                    "trait-path source={}:{} method={} trait={trait_def} qualifier={} origin={} subject-source=",
                    p.source.0,
                    p.source.1,
                    p.method,
                    if explicit { "explicit" } else { "implicit" },
                    if bound { "bound" } else { "ordinary" }
                );
                match subject {
                    Some((f, n)) => {
                        let _ = write!(line, "{f}:{n}");
                    }
                    None => line.push('-'),
                }
            }
        }
        records.push(line.as_bytes());
        records.end()?;
    }
    let mut uses: Vec<&ImplUse> = s.impl_uses.iter().collect();
    uses.sort_by_key(|u| u.source);
    for u in uses {
        line.clear();
        let _ = write!(
            line,
            "implementation-use source={}:{} owner={} arguments=[",
            u.source.0, u.source.1, u.owner
        );
        let mut first = true;
        for &r in t.types.list(u.args) {
            if !first {
                line.push(',');
            }
            first = false;
            line.push_str("region:");
            let _ = Region::from_raw(r).write(line);
        }
        for &a in t.types.list(u.targs) {
            if !first {
                line.push(',');
            }
            first = false;
            t.types.write_argument(a, names, line);
        }
        line.push(']');
        records.push(line.as_bytes());
        records.end()?;
    }
    Ok(())
}

/// Which semantic inspection a run writes: PA19's crate view, PA20's
/// trait view or PA21's generic view.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum SemanticLevel {
    Crate,
    Trait,
    Generic,
}

/// Writes the whole view.
pub fn write_semantics(
    k: &Crate,
    t: &Typed,
    level: SemanticLevel,
    out: &mut impl Write,
) -> io::Result<()> {
    use std::fmt::Write as _;
    let associated = level >= SemanticLevel::Trait;
    let s = &t.semantic;
    let mut names = t.param_names.clone();
    names.ids = printed_ids(t);
    let id = |ty: TyId| names.id(ty);
    let mut records = Records::new(out);
    records.push(match level {
        SemanticLevel::Crate => &b"semantic-crate 1"[..],
        SemanticLevel::Trait => b"trait-semantics 1",
        SemanticLevel::Generic => b"generic-semantics 1",
    });
    records.end()?;
    let mut line = String::new();
    let mut printed = 0u32;
    for ty in t
        .types
        .listing_order(t.library_types.print_order(t.types.len() as u32))
    {
        if names.ids[ty as usize] != printed {
            continue;
        }
        printed += 1;
        line.clear();
        t.types.write_record(ty, &names, &mut line);
        records.push(line.as_bytes());
        if records.buf.len() >= crate::records::CHUNK {
            records.flush()?;
        }
    }
    let mut defs: Vec<(u32, TyId)> = t.def_types.clone();
    defs.extend(s.defs.iter().copied());
    defs.sort_unstable_by_key(|d| d.0);
    defs.dedup_by_key(|d| d.0);
    // An alias lists its normal form (PA20 `e1`: `type P = <u8 as
    // A>::Out` is `u8`).
    let normal: FxMap<u32, TyId> = t
        .assoc
        .defs
        .iter()
        .map(|&(def, _, result)| (def, result))
        .collect();
    for d in &mut defs {
        if let Some(&r) = normal.get(&d.0) {
            d.1 = r;
        }
    }
    for &(def, ty) in &defs {
        let d = k.defs[def as usize];
        records.push(b"def");
        records.field_u32(def);
        records.push(b" type=");
        records.push_u32(id(ty));
        records.push(b" name=\"");
        records.quoted(k.name(d.name).as_bytes())?;
        records.push(b"\"");
        if d.file != NONE {
            pair(&mut records, b" source=", (d.file, d.node));
        }
        records.end()?;
    }
    for (at, o) in s.owners.iter().enumerate() {
        let d = k.defs[o.self_def as usize];
        line.clear();
        let kind = match o.kind {
            OwnerKind::Inherent => "inherent",
            OwnerKind::Trait => "trait",
            OwnerKind::TraitImpl => "trait-impl",
        };
        let _ = write!(
            line,
            "associated-owner {at} kind={kind} self-def={} self={} source={}:{}",
            o.self_def,
            id(o.self_ty),
            d.file,
            d.node
        );
        if o.is_auto {
            line.push_str(" auto=true");
        }
        if o.kind == OwnerKind::Trait {
            let _ = write!(line, " trait={}", o.trait_def);
        }
        let _ = write!(line, " unsafe={}", o.is_unsafe);
        if o.kind == OwnerKind::Trait {
            let name = k.name(k.defs[o.trait_def as usize].name);
            let _ = write!(line, " name=\"{name}\"");
        }
        records.push(line.as_bytes());
        records.end()?;
    }
    for m in &s.members {
        line.clear();
        let _ = write!(line, "associated-member def={} owner={}", m.def, m.owner);
        if let Some((ty, depth)) = m.receiver {
            let _ = write!(line, " receiver={} references={depth}", id(ty));
        }
        records.push(line.as_bytes());
        records.end()?;
    }
    let mut params: Vec<&Param> = s.params.iter().collect();
    params.sort_by_key(|p| p.owner);
    for p in params {
        line.clear();
        let _ = write!(
            line,
            "parameter owner={} binding={} argument=",
            p.owner, p.binding
        );
        match p.arg {
            Arg::Type(ty) => t.types.write_argument(ty, &names, &mut line),
            Arg::Region(r) => {
                line.push_str("region:");
                let _ = r.write(&mut line);
            }
        }
        if p.default == NONE {
            line.push_str(" default=-");
        } else {
            line.push_str(" default=");
            t.types.write_argument(p.default, &names, &mut line);
        }
        records.push(line.as_bytes());
        records.end()?;
    }
    let mut preds: Vec<&Pred> = s.preds.iter().collect();
    preds.sort_by_key(|p| p.owner);
    // Quantified predicates list their quantifiers (PA21).
    let (foralls, quantifiers) = super::generic_view::quantifier_table(k, t, &names, &preds);
    for (p, forall) in preds.into_iter().zip(foralls) {
        line.clear();
        if let Some(q) = forall {
            let _ = write!(
                line,
                "predicate owner={} source={}:{} forall={q}",
                p.owner, p.source.0, p.source.1
            );
            records.push(line.as_bytes());
            records.end()?;
            continue;
        }
        let _ = write!(
            line,
            "predicate owner={} source={}:{} subject={} bound=",
            p.owner,
            p.source.0,
            p.source.1,
            id(p.subject)
        );
        write_bound(t, &names, p.bound, &mut line);
        records.push(line.as_bytes());
        records.end()?;
    }
    // Impls keep their validation order; each one's methods follow it.
    let mut methods = s.impl_methods.clone();
    methods.sort_by_key(|m| m.0);
    for i in &s.impls {
        let d = k.defs[i.self_def as usize];
        line.clear();
        let _ = write!(
            line,
            "impl owner={} source={}:{} subject={} bound=trait:{} ",
            i.self_def,
            d.file,
            d.node,
            id(i.subject),
            i.tref.def
        );
        write_trait_args(t, &names, i.tref, &mut line);
        records.push(line.as_bytes());
        records.end()?;
        let mut next = methods.partition_point(|m| m.0 < i.self_def);
        while next < methods.len() && methods[next].0 == i.self_def {
            let (owner, declared, selected, default) = methods[next];
            next += 1;
            line.clear();
            let _ = write!(
                line,
                "impl-method owner={owner} declaration={declared} selected={selected} default={default}"
            );
            records.push(line.as_bytes());
            records.end()?;
        }
        if associated {
            super::assoc_view::write_impl_types(t, i.self_def, &mut records, &mut line)?;
        }
    }
    write_body_records(t, &names, &mut records, &mut line)?;
    for region in t.region_records() {
        super::write_region_mapped(&mut records, region, &names);
        records.end()?;
    }
    let counts = if associated {
        Some(super::assoc_view::write_members(
            t,
            &names,
            &quantifiers,
            &mut records,
            &mut line,
        )?)
    } else {
        None
    };
    let generic = if level == SemanticLevel::Generic {
        Some(super::generic_view::write_records(
            t,
            &names,
            &quantifiers,
            &mut records,
            &mut line,
        )?)
    } else {
        None
    };
    line.clear();
    let _ = write!(
        line,
        "eof owners={} members={} parameters={} predicates={} impls={} calls={} paths={} impl-uses={}",
        s.owners.len(),
        s.members.len(),
        s.params.len(),
        s.preds.len(),
        s.impls.len(),
        s.calls.len(),
        s.paths.len(),
        s.impl_uses.len()
    );
    if let Some(counts) = counts {
        counts.write(&mut line);
    }
    if let Some(generic) = generic {
        generic.write(&mut line);
    }
    records.push(line.as_bytes());
    records.end()?;
    records.flush()
}
