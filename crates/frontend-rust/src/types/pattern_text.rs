//! The selected-pattern view (PA13): the canonical type table, then the
//! selected-pattern arenas, the match and arm records and the pending
//! region obligations, all in arena order.

use super::select::{FieldSel, PatKind, Patterns};
use super::ty::{List, ParamNames, TyId, TyKind};
use super::{RegionRecord, Typed};
use crate::names::{FxMap, NONE};
use crate::records::Records;
use std::io::{self, Write};

fn pair(records: &mut Records<'_, impl Write>, label: &[u8], file: u32, node: u32) {
    records.push(label);
    records.push_u32(file);
    records.push(b":");
    records.push_u32(node);
}

fn label_u32(records: &mut Records<'_, impl Write>, label: &[u8], value: u32) {
    records.push(label);
    records.push_u32(value);
}

fn optional(records: &mut Records<'_, impl Write>, label: &[u8], value: u32) {
    records.push(label);
    if value == NONE {
        records.push(b"-");
    } else {
        records.push_u32(value);
    }
}

fn span(records: &mut Records<'_, impl Write>, label: &[u8], first: u32, end: u32) {
    records.push(label);
    records.push_u32(first);
    records.push(b":");
    records.push_u32(end);
}

/// The file of every pattern, from its root.
fn pattern_files(p: &Patterns) -> Vec<u32> {
    let mut files = vec![0u32; p.pats.len()];
    let mut roots: Vec<_> = p.roots.iter().map(|r| (r.pat, r.file)).collect();
    roots.sort_unstable();
    // Roots own contiguous identity ranges in allocation order.
    for (i, &(first, file)) in roots.iter().enumerate() {
        let end = roots.get(i + 1).map_or(p.pats.len() as u32, |r| r.0);
        for slot in &mut files[first as usize..end as usize] {
            *slot = file;
        }
    }
    files
}

/// The view's printed identity of each type, in listing `order`: a generic
/// aggregate over its own lifetimes and parameters is its reserved
/// identity's one record, as in the semantic view (a generic tuple
/// constructor's result; fixture `empty-arms/nested-empty-arms`).
fn printed_ids(t: &Typed, order: &[TyId]) -> Vec<u32> {
    let types = &t.types;
    let mut reserved: FxMap<u32, TyId> = FxMap::default();
    let mut ids = vec![NONE; types.len()];
    let mut next = 0u32;
    for &ty in order {
        if let TyKind::Adt { def, args, targs } = types.kind(ty) {
            if args == List::EMPTY && targs == List::EMPTY {
                if t.param_names.adts.contains_key(&def) {
                    reserved.entry(def).or_insert(ty);
                }
            } else if let Some(&own) = reserved.get(&def)
                && t.param_names.is_identity(types, ty)
            {
                ids[ty as usize] = ids[own as usize];
                continue;
            }
        }
        ids[ty as usize] = next;
        next += 1;
    }
    ids
}

/// Writes the whole view.
pub fn write_patterns(t: &Typed, out: &mut impl Write) -> io::Result<()> {
    let p = &t.patterns;
    let mut records = Records::new(out);
    records.push(b"selected-patterns 1");
    records.end()?;
    let mut line = String::new();
    let order = t.types.listing_order(0..t.types.len() as u32);
    let names = ParamNames {
        ids: printed_ids(t, &order),
        ..t.param_names.clone()
    };
    let mut printed = 0u32;
    for ty in order {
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
    let mut roots = p.roots.clone();
    roots.sort_by_key(|r| (r.file, r.node));
    for root in &roots {
        pair(&mut records, b"root ", root.file, root.node);
        label_u32(&mut records, b" pattern=", root.pat);
        records.end()?;
    }
    let files = pattern_files(p);
    for (id, pat) in p.pats.iter().enumerate() {
        label_u32(&mut records, b"pattern ", id as u32);
        pair(&mut records, b" source=", files[id], pat.node);
        label_u32(&mut records, b" input=", names.id(pat.input));
        write_kind(&mut records, t, &names, pat.kind);
        records.end()?;
    }
    for (id, field) in p.fields.iter().enumerate() {
        label_u32(&mut records, b"field ", id as u32);
        match field.sel {
            FieldSel::Tuple(at) => label_u32(&mut records, b" tuple=", at),
            // The crate-wide field identity, like a product's variant
            // (fixture `empty-arms/nested-empty-arms`).
            FieldSel::Nominal(field) => label_u32(&mut records, b" nominal=", field),
            FieldSel::Index(at) => label_u32(&mut records, b" index=", at),
            FieldSel::FromEnd(at, _) => label_u32(&mut records, b" from-end=", at),
            FieldSel::Subarray(lo, hi) => span(&mut records, b" subarray=", lo, hi),
            FieldSel::Subslice(lo, hi) => span(&mut records, b" subslice=", lo, hi),
        }
        label_u32(&mut records, b" pattern=", field.pat);
        records.end()?;
    }
    for (id, &alt) in p.alts.iter().enumerate() {
        label_u32(&mut records, b"alternative ", id as u32);
        label_u32(&mut records, b" pattern=", alt);
        records.end()?;
    }
    for (id, range) in p.ranges.iter().enumerate() {
        label_u32(&mut records, b"range ", id as u32);
        records.push(b" ranks=");
        records.push(range.lo.to_string().as_bytes());
        records.push(b":");
        records.push(range.hi.to_string().as_bytes());
        records.end()?;
    }
    let mut work = 0u64;
    for (id, m) in p.matches.iter().enumerate() {
        work += m.work;
        label_u32(&mut records, b"match ", id as u32);
        pair(&mut records, b" source=", m.file, m.node);
        pair(&mut records, b" input=", m.file, m.scrutinee);
        span(&mut records, b" arms=", m.first, m.end);
        records.push(b" exhaustive=true uninhabited=");
        records.push(if m.uninhabited { b"true" } else { b"false" });
        records.push(b" work=");
        records.push(m.work.to_string().as_bytes());
        records.end()?;
    }
    let mut arm_files = vec![0u32; p.arms.len()];
    for m in &p.matches {
        arm_files[m.first as usize..m.end as usize].fill(m.file);
    }
    for (id, arm) in p.arms.iter().enumerate() {
        let file = arm_files[id];
        label_u32(&mut records, b"arm ", id as u32);
        pair(&mut records, b" source=", file, arm.node);
        label_u32(&mut records, b" pattern=", arm.pat);
        if arm.guard == NONE {
            records.push(b" guard=-");
        } else {
            pair(&mut records, b" guard=", file, arm.guard);
        }
        records.push(b" useful=");
        records.push(if arm.useful { b"true" } else { b"false" });
        pair(&mut records, b" value=", file, arm.value);
        records.end()?;
    }
    let mut conditions = p.conditions.clone();
    conditions.sort_by_key(|c| (c.file, c.node));
    for c in &conditions {
        pair(&mut records, b"condition source=", c.file, c.node);
        pair(&mut records, b" input=", c.file, c.input);
        label_u32(&mut records, b" pattern=", c.pat);
        if c.otherwise == NONE {
            records.push(b" otherwise=-");
        } else {
            pair(&mut records, b" otherwise=", c.file, c.otherwise);
        }
        records.end()?;
    }
    let (mut vars, mut equalities) = (0u32, 0u32);
    for region in t.region_records() {
        match region {
            RegionRecord::Var { .. } => vars += 1,
            RegionRecord::Equal { .. } => equalities += 1,
            RegionRecord::Coercion { .. }
            | RegionRecord::TypeOutlives { .. }
            | RegionRecord::RegionOutlives { .. } => {}
        }
        super::text::write_region_mapped(&mut records, region, &names);
        records.end()?;
    }
    records.push(b"eof");
    for (label, value) in [
        (&b" roots="[..], p.roots.len() as u64),
        (b" patterns=", p.pats.len() as u64),
        (b" fields=", p.fields.len() as u64),
        (b" alternatives=", p.alts.len() as u64),
        (b" ranges=", p.ranges.len() as u64),
        (b" matches=", p.matches.len() as u64),
        (b" arms=", p.arms.len() as u64),
        (b" coverage-work=", work),
        (b" region-vars=", vars as u64),
        (b" region-equalities=", equalities as u64),
        (b" conditions=", p.conditions.len() as u64),
        (b" chains=", p.chains),
    ] {
        records.push(label);
        records.push(value.to_string().as_bytes());
    }
    records.end()?;
    records.flush()
}

fn write_kind(records: &mut Records<'_, impl Write>, t: &Typed, names: &ParamNames, kind: PatKind) {
    match kind {
        PatKind::Wildcard => records.push(b" wildcard"),
        PatKind::Range(range) => label_u32(records, b" range=", range),
        PatKind::Bind {
            def,
            local,
            mutable,
            capture,
            region,
            sub,
        } => {
            label_u32(records, b" bind def=", def);
            label_u32(records, b" local=", names.id(local));
            records.push(if mutable {
                b" mutable=true"
            } else {
                b" mutable=false"
            });
            records.push(b" capture=");
            records.push(capture.name().as_bytes());
            if region != NONE {
                label_u32(records, b" region=region:", region);
                records.push(b" loan=pending");
            }
            optional(records, b" subpattern=", sub);
        }
        PatKind::Deref {
            mutable,
            implicit,
            pat,
        } => {
            records.push(b" deref mutable=");
            records.push(if mutable { b"true" } else { b"false" });
            records.push(b" implicit=");
            records.push(if implicit { b"true" } else { b"false" });
            label_u32(records, b" pattern=", pat);
        }
        PatKind::Product {
            variant,
            first,
            end,
        } => {
            records.push(b" product");
            if variant == NONE {
                records.push(b" variant=-");
            } else {
                // The crate-wide variant identity (fixture
                // `coverage/accept-enum-nested`).
                label_u32(records, b" variant=", variant);
            }
            span(records, b" fields=", first, end);
        }
        PatKind::Slice {
            minimum,
            exact,
            first,
            end,
        } => {
            label_u32(records, b" slice minimum=", minimum);
            records.push(if exact {
                b" exact=true"
            } else {
                b" exact=false"
            });
            span(records, b" fields=", first, end);
        }
        PatKind::Or { first, end } => span(records, b" or alternatives=", first, end),
        PatKind::Text(text) => {
            records.push(b" text=\"");
            for &b in t.patterns.text(text) {
                match b {
                    b'"' | b'\\' => records.push(&[b'\\', b]),
                    0x20..=0x7e => records.push(&[b]),
                    _ => {
                        const HEX: &[u8; 16] = b"0123456789abcdef";
                        records.push(&[
                            b'\\',
                            b'x',
                            HEX[(b >> 4) as usize],
                            HEX[(b & 15) as usize],
                        ]);
                    }
                }
            }
            records.push(b"\"");
        }
    }
}
