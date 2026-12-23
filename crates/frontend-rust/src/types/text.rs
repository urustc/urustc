//! The `--emit-types` view (PA9).

use std::io::{self, Write};

use super::ty::{List, TyId, TyKind};
use super::{Fact, RegionRecord, Scalar, Typed};
use crate::literal::FloatTy;
use crate::names::{Crate, DefKind, NONE};
use crate::records::Records;
use crate::syntax::{BinOp, Kind, NodeId, UnOp};

/// A function's definition, source, signature and body.
type FunctionRow = (u32, (u32, u32), TyId, Option<(u32, u32)>);

/// PA4's typed punctuation name of a binary operator.
pub fn op_name(op: BinOp) -> &'static str {
    use BinOp::*;
    match op {
        Add => "Plus",
        Sub => "Minus",
        Mul => "Star",
        Div => "Slash",
        Rem => "Percent",
        And => "AndAnd",
        Or => "OrOr",
        BitXor => "Caret",
        BitAnd => "And",
        BitOr => "Or",
        Shl => "ShiftLeft",
        Shr => "ShiftRight",
        Eq => "EqualEqual",
        Lt => "Less",
        Le => "LessEqual",
        Ne => "BangEqual",
        Ge => "GreaterEqual",
        Gt => "Greater",
        Assign => "Equal",
        AddAssign => "PlusEqual",
        SubAssign => "MinusEqual",
        MulAssign => "StarEqual",
        DivAssign => "SlashEqual",
        RemAssign => "PercentEqual",
        BitXorAssign => "CaretEqual",
        BitAndAssign => "AndEqual",
        BitOrAssign => "OrEqual",
        ShlAssign => "ShiftLeftEqual",
        ShrAssign => "ShiftRightEqual",
    }
}

fn pair(records: &mut Records<'_, impl Write>, label: &[u8], (file, node): (u32, u32)) {
    records.push(label);
    records.push_u32(file);
    records.push(b":");
    records.push_u32(node);
}

fn typed(records: &mut Records<'_, impl Write>, label: &[u8], ty: u32) {
    records.push(label);
    records.push_u32(ty);
}

/// Writes the whole view.
pub fn write_view(k: &Crate, typed_crate: &Typed, out: &mut impl Write) -> io::Result<()> {
    let t = typed_crate;
    let mut records = Records::new(out);
    records.push(b"typed-crate 1");
    records.end()?;
    let mut line = String::new();
    let mut names = t.param_names.clone();
    let (rows, ids) = view_ids(t);
    names.ids = ids;
    // A library callable trait's `Args` prints as its trait's parameter.
    let first = k.library.fn_traits;
    if first != NONE {
        for def in [first, first + 3, first + 6] {
            names.params.insert(def + 2, (def, 0));
        }
    }
    // (`Fn`'s definition; a crate without the library's has none.)
    let fn_trait = if first == NONE { NONE } else { first + 6 };
    let names = &names;
    let id = |ty: TyId| if ty == NONE { ty } else { names.id(ty) };
    for &ty in &rows {
        line.clear();
        match t.types.kind(ty) {
            TyKind::Dynamic { .. } => write_dynamic(t, names, (ty, fn_trait), &mut line),
            _ => t.types.write_record(ty, names, &mut line),
        }
        records.push(line.as_bytes());
        if records.buf.len() >= crate::records::CHUNK {
            records.flush()?;
        }
    }
    let defs = super::itemview::def_rows(k, t);
    for &(def, ty) in &defs {
        let d = k.defs[def as usize];
        records.push(b"def");
        records.field_u32(def);
        typed(&mut records, b" type=", id(ty));
        records.push(b" name=\"");
        records.quoted(k.name(d.name).as_bytes())?;
        records.push(b"\"");
        if d.file != NONE {
            pair(&mut records, b" source=", (d.file, d.node));
        }
        records.end()?;
    }
    // A foreign function's row has no body (`body=-`, the reference's
    // PA40 views), nor has a bodiless trait function's (PA41). They stay
    // out of `functions`, whose consumers each take a body.
    let mut functions: Vec<FunctionRow> = t
        .functions
        .iter()
        .map(|f| (f.def, f.source, f.signature, Some(f.body)))
        .collect();
    for (def, source, sig) in super::itemview::library_functions(k, t) {
        functions.push((def, source, sig, None));
    }
    for &(def, ty) in &t.def_types {
        let bodiless = k.foreign.contains_key(&def) || super::itemview::bodiless_trait_fn(k, def);
        if let (true, TyKind::FnItem { sig, .. }) = (bodiless, t.types.kind(ty)) {
            let d = k.defs[def as usize];
            functions.push((def, (d.file, d.node), sig, None));
        }
    }
    // In declaration order, their item types' (the reference's: early
    // language members, a copied `Clone`'s, then definition order; PA41
    // `source-field-autorefs`).
    let item_ty = |def: u32| match t.def_types.binary_search_by_key(&def, |r| r.0) {
        Ok(at) => t.def_types[at].1,
        Err(_) => NONE,
    };
    functions.sort_by_key(|f| (item_ty(f.0), f.0));
    for &(def, source, signature, body) in &functions {
        records.push(b"function def=");
        records.push_u32(def);
        pair(&mut records, b" source=", source);
        typed(&mut records, b" signature=", id(signature));
        match body {
            Some(body) => pair(&mut records, b" body=", body),
            None => records.push(b" body=-"),
        }
        records.end()?;
    }
    // Each Drop impl's destructor (PA41 audit).
    for d in &t.destructor_rows {
        records.push(b"destructor item=");
        records.push_u32(d.item);
        typed(&mut records, b" self=", d.self_def);
        typed(&mut records, b" method=", d.method);
        typed(&mut records, b" target=", id(d.target));
        typed(&mut records, b" captures=", d.captures);
        pair(&mut records, b" source=", d.source);
        records.push(b" cleanup=pending");
        records.end()?;
    }
    // Each function's `self` parameter (PA41), whose node a bodiless
    // function's rows add.
    let receivers = super::itemview::receivers(k, t, functions.iter().map(|f| (f.0, f.2)));
    for r in &receivers {
        pair(&mut records, b"receiver parameter=", (r.file, r.param));
        pair(&mut records, b" binding=", (r.file, r.binding));
        typed(&mut records, b" def=", r.def);
        typed(&mut records, b" type=", id(r.ty));
        records.push(if r.mutable {
            b" mutable=true"
        } else {
            b" mutable=false"
        });
        records.end()?;
    }
    let generic_rows = super::itemview::generic_nodes(k, t);
    let mut generics = generic_rows.iter().peekable();
    let mut params = receivers
        .iter()
        .map(|r| (crate::names::node_key(r.file, r.param), r.ty))
        .peekable();
    let mut initializers = t.initializers.clone();
    initializers.sort_by_key(|i| i.def);
    for i in &initializers {
        records.push(b"initializer ");
        records.push(i.kind.name().as_bytes());
        records.push(b" def=");
        records.push_u32(i.def);
        typed(&mut records, b" type=", id(i.ty));
        pair(&mut records, b" source=", i.source);
        pair(&mut records, b" value=", i.value);
        records.end()?;
    }
    for region in t.region_records() {
        write_region_mapped(&mut records, region, names);
        records.end()?;
    }
    let mut facts = t.facts.iter().peekable();
    let mut node_count = 0u32;
    let items = super::itemview::item_nodes(k, t);
    let mut items = items.iter().peekable();
    let awaits = t.await_plans(k);
    for (file, types) in t.node_types.iter().enumerate() {
        let file = file as u32;
        let ast = &k.files[file as usize].ast;
        let shapes = Shapes::of(ast, types);
        for (node, &recorded) in types.iter().enumerate() {
            let node = node as u32;
            let key = crate::names::node_key(file, node);
            while items.next_if(|i| i.0 < key).is_some() {}
            let item = items.next_if(|i| i.0 == key).map(|i| i.1);
            while params.next_if(|p| p.0 < key).is_some() {}
            let param = params.next_if(|p| p.0 == key).map(|p| p.1);
            while generics.next_if(|g| g.0 < key).is_some() {}
            let generic = generics.next_if(|g| g.0 == key);
            let row = row_type(ast, types, (node, recorded, item), &shapes.counts);
            let Some(mut ty) = row.or(param).or(generic.map(|g| g.1)) else {
                continue;
            };
            let mut span = ast.nodes()[node as usize].span;
            if let Some(&(lo, hi, stmt)) = shapes.moved.get(&node) {
                (span.lo, span.hi) = (lo, hi);
                if stmt != node
                    && let Some(stmt_ty) =
                        row_type(ast, types, (stmt, types[stmt as usize], None), &[])
                {
                    ty = stmt_ty;
                }
            }
            node_count += 1;
            pair(&mut records, b"node ", (file, node));
            typed(&mut records, b" type=", id(ty));
            records.push(b" span=");
            records.push_u32(span.lo);
            records.push(b":");
            records.push_u32(span.hi);
            // A type parameter's generic node binds its definition.
            if let Some(&(_, _, def)) = generic {
                typed(&mut records, b" binding=", def);
            }
            while let Some(&&(at, fact)) = facts.peek() {
                if at > key {
                    break;
                }
                if at == key {
                    match fact {
                        Fact::Binding(def) => typed(&mut records, b" binding=", def),
                        Fact::Control(target) => pair(&mut records, b" control=", (file, target)),
                        _ => break,
                    }
                }
                facts.next();
            }
            records.end()?;
            let lo = t.facts.partition_point(|f| f.0 < key);
            let hi = lo + t.facts[lo..].partition_point(|f| f.0 == key);
            let plan = awaits.get(&key).copied();
            match plan {
                Some(plan) => {
                    pair(&mut records, b"operation ", (file, node));
                    typed(&mut records, b" await plan=", plan);
                    records.end()?;
                }
                None => write_operation(&mut records, k, t, (file, node), &t.facts[lo..hi])?,
            }
            while let Some(&&(at, fact)) = facts.peek() {
                if at != key {
                    break;
                }
                if has_row(fact) {
                    // A field's overloaded `Deref` step prints no call
                    // (PA41 `source-field-autorefs/raw-warn`), nor an
                    // await its `into_future`'s.
                    let quiet = plan.is_some()
                        || matches!(ast.node(NodeId::from_index(node)).kind, Kind::Field { .. });
                    if quiet && matches!(fact, Fact::Call { .. }) {
                        facts.next();
                        continue;
                    }
                    let place = matches!(fact, Fact::Assign { def, .. } if assigns_place(k, ast, node, def));
                    write_fact(&mut records, (file, node), fact, (place, names));
                    records.end()?;
                }
                facts.next();
            }
        }
    }
    records.push(b"eof types=");
    records.push_u32(rows.len() as u32);
    records.push(b" definitions=");
    records.push_u32(defs.len() as u32);
    records.push(b" nodes=");
    records.push_u32(node_count);
    records.push(b" functions=");
    records.push_u32(functions.len() as u32);
    records.push(b" initializers=");
    records.push_u32(t.initializers.len() as u32);
    if !receivers.is_empty() || !t.destructor_rows.is_empty() {
        records.push(b" destructors=");
        records.push_u32(t.destructor_rows.len() as u32);
        records.push(b" receivers=");
        records.push_u32(receivers.len() as u32);
    }
    records.end()?;
    records.flush()
}

/// Whether the view lists `fact`: PA12's selections have no PA9 record,
/// nor has an assembly block (PA42 `student.tests/pa42/asm/c11.rs`).
fn has_row(fact: Fact) -> bool {
    !matches!(
        fact,
        Fact::Field(_)
            | Fact::Aggregate(_)
            | Fact::AutoDeref(_)
            | Fact::Uncoerced
            | Fact::OpenReferent
            | Fact::OpenElement
            | Fact::FreeElement
            | Fact::WrittenArgs(_)
            | Fact::Method { .. }
            | Fact::Residual { .. }
            | Fact::Poll { .. }
            | Fact::Callable { .. }
            | Fact::AsyncCall { .. }
            | Fact::OffsetStep { .. }
            | Fact::Asm { .. }
            | Fact::DerefStep { .. }
            | Fact::CoerceStep { .. }
    )
}

pub fn write_region(records: &mut Records<'_, impl Write>, region: &RegionRecord) {
    write_region_mapped(records, region, &super::ty::ParamNames::default());
}

/// [`write_region`] with the view's printed type identities.
pub fn write_region_mapped(
    records: &mut Records<'_, impl Write>,
    region: &RegionRecord,
    names: &super::ty::ParamNames,
) {
    match *region {
        RegionRecord::Var {
            id,
            body,
            source,
            origin,
        } => {
            records.push(b"region-var region:");
            records.push_u32(id);
            pair(records, b" body=", body);
            pair(records, b" source=", source);
            records.push(b" origin=");
            records.push(origin.as_bytes());
            records.push(b" pending");
        }
        RegionRecord::Coercion {
            body,
            source,
            actual,
            expected,
            kind,
        } => {
            records.push(b"region-coercion");
            pair(records, b" body=", body);
            pair(records, b" source=", source);
            typed(records, b" actual=", names.id(actual));
            typed(records, b" expected=", names.id(expected));
            records.push(b" kind=");
            records.push(kind.strip_prefix("receiver:").unwrap_or(kind).as_bytes());
            records.push(b" pending");
        }
        RegionRecord::Equal { body, left, right } => {
            records.push(b"region-equal");
            pair(records, b" body=", body);
            records.push(b" left=");
            region_text(records, left);
            records.push(b" right=");
            region_text(records, right);
        }
        RegionRecord::TypeOutlives {
            body,
            source,
            ty,
            shorter,
        } => {
            records.push(b"type-outlives");
            pair(records, b" body=", body);
            pair(records, b" source=", source);
            typed(records, b" type=", names.id(ty));
            records.push(b" shorter=");
            region_text(records, shorter);
            records.push(b" pending");
        }
        RegionRecord::RegionOutlives {
            body,
            source,
            longer,
            shorter,
        } => {
            records.push(b"region-outlives");
            pair(records, b" body=", body);
            pair(records, b" source=", source);
            records.push(b" longer=");
            region_text(records, longer);
            records.push(b" shorter=");
            region_text(records, shorter);
            records.push(b" pending");
        }
    }
}

/// A raw region ([`super::ty::Region::raw`]) as the type table spells it.
fn region_text(records: &mut Records<'_, impl Write>, raw: u32) {
    let mut text = String::new();
    let _ = super::ty::Region::from_raw(raw).write(&mut text);
    records.push(text.as_bytes());
}

/// The types view's listed types in order and the printed identity of
/// each type (PA41, as the semantic view's
/// [`super::semantic_text::printed_ids`]): the table's listing order (a
/// hidden type at its first later interning, never when none met it:
/// [`super::ty::Types::listing_order`]); a const parameter's term and a
/// const value are no types of the view (probes `/tmp/pa41/recv/g2.rs`,
/// `rows/repeat-counts-2024.rs`), and an aggregate instantiated with
/// its own parameters (a generic tuple constructor's result,
/// `/tmp/pa41/recv/ad.rs`) is its template's identity.
/// The types view's record of dynamic type `ty` (PA41): a builtin auto
/// trait by name, and a library callable object as the reference's
/// `Output` binding over its arguments tuple (`bindings=[Output@FnOnce/1]
/// binders=N arguments=[tuple,tuple,output]`,
/// `edition-tokens/bare-bounds-2018`).
fn write_dynamic(
    t: &Typed,
    names: &super::ty::ParamNames,
    (ty, once): (TyId, u32),
    line: &mut String,
) {
    use std::fmt::Write as _;
    let TyKind::Dynamic {
        shape,
        region,
        targs,
        ..
    } = t.types.kind(ty)
    else {
        return;
    };
    let shape = t.types.dyn_shape(shape);
    let autos: Vec<String> = (shape.autos.iter())
        .map(|&a| match names.autos.iter().position(|&d| d == a) {
            Some(at) => crate::names::library::AUTO_TRAITS[at].to_owned(),
            None => a.to_string(),
        })
        .collect();
    let sig = t.types.list(targs).first().copied().unwrap_or(NONE);
    // A principal of the callable family (`Fn`, `FnMut`, `FnOnce`).
    let callable = once
        .checked_sub(shape.principal)
        .is_some_and(|d| matches!(d, 0 | 3 | 6));
    let parts = callable.then(|| t.callable_objects.get(&sig)).flatten();
    let Some(&(tuple, output)) = parts else {
        t.types.write_record(ty, names, line);
        let written: Vec<String> = (shape.autos.iter())
            .map(|&a| names.id(a).to_string())
            .collect();
        let (from, to) = (written.join(","), autos.join(","));
        if from != to {
            *line = line.replacen(&format!("auto=[{from}]"), &format!("auto=[{to}]"), 1);
        }
        return;
    };
    let binders = match t.types.kind(sig) {
        TyKind::Function { binders, .. } => binders,
        _ => 0,
    };
    let _ = write!(
        line,
        "type {} dynamic principal={} trait-arguments=1 auto=[{}] bindings=[{}@{once}/1] binders={binders} region=",
        names.id(ty),
        shape.principal,
        autos.join(","),
        once + 3,
    );
    let _ = region.write(line);
    let (tuple, output) = (names.id(tuple), names.id(output));
    let _ = writeln!(line, " arguments=[type:{tuple},type:{tuple},type:{output}]");
}

fn view_ids(t: &Typed) -> (Vec<TyId>, Vec<u32>) {
    let types = &t.types;
    let listed = types.listed();
    let mut reserved: crate::names::FxMap<u32, TyId> = crate::names::FxMap::default();
    let mut ids = vec![NONE; types.len()];
    let mut rows = Vec::with_capacity(listed as usize);
    let mut next = 0u32;
    for ty in types.listing_order(0..types.len() as u32) {
        // A type revealed again is listed once; the instance records'
        // own types are not the view's (PA42).
        if ids[ty as usize] != NONE || t.layout_only.contains(&ty) {
            continue;
        }
        match types.kind(ty) {
            TyKind::ConstParam { .. } | TyKind::ConstValue { .. } => continue,
            // A builtin auto trait's `Self`.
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
        // The closures' call signatures are unlisted
        // ([`super::ty::Types::listed`]).
        if ty < listed {
            rows.push(ty);
        }
    }
    (rows, ids)
}

/// The PA41 view's operation rows of expression `node` that no PA9 fact
/// writes (probes `/tmp/pa41/recv/o1.rs`, `o2.rs`): a field selection
/// (`Nominal(FieldId(field))`, or `Tuple(index)` of a tuple) and its
/// automatic dereferences, a field initializer, a struct expression's or
/// unit path's construction, a borrow, a raw borrow (`address`) and a
/// dereference. Patterns have none.
fn write_operation(
    records: &mut Records<'_, impl Write>,
    k: &Crate,
    t: &Typed,
    (file, node): (u32, u32),
    facts: &[(u64, Fact)],
) -> io::Result<()> {
    let ast = &k.files[file as usize].ast;
    let id = NodeId::from_index(node);
    let field = facts.iter().find_map(|&(_, f)| match f {
        Fact::Field(field) => Some(field),
        _ => None,
    });
    let aggregate = facts.iter().find_map(|&(_, f)| match f {
        Fact::Aggregate(variant) => Some(variant),
        _ => None,
    });
    let row: &[u8] = match ast.node(id).kind {
        Kind::Field { value, .. } => {
            let Some(field) = field else {
                return Ok(());
            };
            pair(records, b"operation ", (file, node));
            match tuple_base(t, file, value) {
                true => records.push(b" field Tuple("),
                false => records.push(b" field Nominal(FieldId("),
            }
            records.push_u32(field);
            records.push(if tuple_base(t, file, value) {
                b")"
            } else {
                b"))"
            });
            records.end()?;
            return write_autoderef(records, (file, node), facts);
        }
        // A built-in index: its base's length below its references.
        Kind::Index { value, .. } => {
            if facts.iter().any(|(_, f)| matches!(f, Fact::Method { .. })) {
                return Ok(());
            }
            let mut ty = t.node_types[file as usize]
                .get(value.index() as usize)
                .copied()
                .unwrap_or(NONE);
            while ty != NONE
                && let TyKind::Reference { referent, .. } = t.types.kind(ty)
            {
                ty = referent;
            }
            if ty == NONE {
                return Ok(());
            }
            pair(records, b"operation ", (file, node));
            match t.types.kind(ty) {
                TyKind::Array { len_lo, len_hi, .. } => {
                    records.push(b" index length=");
                    records.push(
                        (u64::from(len_hi) << 32 | u64::from(len_lo))
                            .to_string()
                            .as_bytes(),
                    );
                }
                TyKind::Slice(_) => records.push(b" index length=dynamic"),
                _ => records.push(b" index"),
            }
            records.end()?;
            return write_autoderef(records, (file, node), facts);
        }
        Kind::FieldInit { .. } => {
            if let Some(field) = field {
                pair(records, b"operation ", (file, node));
                records.push(b" field-init field=");
                records.push_u32(field);
                records.end()?;
            }
            return Ok(());
        }
        Kind::Struct { .. } | Kind::Name | Kind::Path { .. } => {
            let variant = match ast.node(id).kind {
                Kind::Struct { .. } => aggregate,
                // A unit value (a pattern's path has its `Aggregate`).
                _ if aggregate.is_none() => t
                    .value_ref(file, id)
                    .filter(|&def| {
                        let kind = k.defs[def as usize].kind;
                        matches!(kind, DefKind::Constructor | DefKind::Variant)
                    })
                    .filter(|_| {
                        let ty = t.node_types[file as usize][node as usize];
                        ty != NONE && matches!(t.types.kind(ty), TyKind::Adt { .. })
                    })
                    .and_then(|def| t.adts.variant_of.get(&def).copied()),
                _ => None,
            };
            if let Some(variant) = variant {
                pair(records, b"operation ", (file, node));
                records.push(b" construct variant=");
                records.push_u32(variant);
                records.end()?;
            }
            return Ok(());
        }
        Kind::Unary {
            op: UnOp::Deref, ..
        } => b" deref",
        Kind::Unary {
            op: UnOp::Borrow | UnOp::BorrowMut,
            ..
        } => b" borrow",
        Kind::Unary {
            op: UnOp::RawConst | UnOp::RawMut,
            ..
        } => b" address",
        _ => return Ok(()),
    };
    pair(records, b"operation ", (file, node));
    records.push(row);
    records.end()
}

/// The `autoderef` row of a field or index node dereferencing references
/// before it selects.
fn write_autoderef(
    records: &mut Records<'_, impl Write>,
    at: (u32, u32),
    facts: &[(u64, Fact)],
) -> io::Result<()> {
    let derefs = facts.iter().find_map(|&(_, f)| match f {
        Fact::AutoDeref(n) => Some(n),
        _ => None,
    });
    if let Some(n) = derefs.filter(|&n| n > 0) {
        pair(records, b"autoderef ", at);
        records.push(b" count=");
        records.push_u32(n);
        records.end()?;
    }
    Ok(())
}

/// Whether field expression base `value` is a tuple, below its
/// references.
fn tuple_base(t: &Typed, file: u32, value: NodeId) -> bool {
    let mut ty = t.node_types[file as usize]
        .get(value.index() as usize)
        .copied()
        .unwrap_or(NONE);
    while ty != NONE {
        match t.types.kind(ty) {
            TyKind::Reference { referent, .. } => ty = referent,
            TyKind::Tuple(_) => return true,
            _ => return false,
        }
    }
    false
}

/// Whether assignment `node` writes a place other than a local, written
/// `assign-place` (PA41): a field, a dereference, an index or a static.
fn assigns_place(k: &Crate, ast: &crate::syntax::Ast, node: u32, def: u32) -> bool {
    let Kind::Binary { left, .. } = ast.node(NodeId::from_index(node)).kind else {
        return false;
    };
    let mut left = left;
    while let Kind::Group(inner) = ast.node(left).kind {
        left = inner;
    }
    let local = def != NONE
        && matches!(
            k.defs[def as usize].kind,
            DefKind::Local | DefKind::Parameter
        );
    !(local && matches!(ast.node(left).kind, Kind::Name | Kind::Path { .. }))
}

fn write_fact(
    records: &mut Records<'_, impl Write>,
    at: (u32, u32),
    fact: Fact,
    (place, names): (bool, &super::ty::ParamNames),
) {
    let id = |ty: TyId| if ty == NONE { ty } else { names.id(ty) };
    match fact {
        Fact::Binding(_) | Fact::Control(_) => unreachable!("written on the node record"),
        Fact::Field(_)
        | Fact::Aggregate(_)
        | Fact::AutoDeref(_)
        | Fact::Uncoerced
        | Fact::OpenReferent
        | Fact::OpenElement
        | Fact::FreeElement
        | Fact::WrittenArgs(_)
        | Fact::Method { .. }
        | Fact::Residual { .. }
        | Fact::Poll { .. }
        | Fact::Callable { .. }
        | Fact::AsyncCall { .. }
        | Fact::OffsetStep { .. }
        | Fact::Asm { .. }
        | Fact::DerefStep { .. }
        | Fact::CoerceStep { .. } => {
            unreachable!("selections have no record")
        }
        Fact::Scalar(scalar) => {
            pair(records, b"scalar ", at);
            match scalar {
                Scalar::Integer(bits) => {
                    records.push(b" integer bits=");
                    hex(records, bits.get(), 32);
                }
                Scalar::Float(ty, bits) => {
                    records.push(b" ");
                    records.push(ty.name().as_bytes());
                    records.push(b" bits=");
                    let digits = match ty {
                        FloatTy::F16 => 4,
                        FloatTy::F32 => 8,
                        FloatTy::F64 => 16,
                        FloatTy::F128 => 32,
                    };
                    hex(records, bits.get(), digits);
                }
                Scalar::Bool(value) => {
                    records.push(if value { b" bool true" } else { b" bool false" });
                }
                Scalar::Char(c) => {
                    records.push(format!(" char U+{:06X}", u32::from(c)).as_bytes());
                }
            }
        }
        Fact::Unary {
            negate,
            operand,
            literal,
        } => {
            pair(records, b"operation ", at);
            records.push(if negate {
                b" unary negate"
            } else {
                b" unary not"
            });
            typed(records, b" operand=", id(operand));
            records.push(if literal {
                b" literal=true"
            } else {
                b" literal=false"
            });
        }
        Fact::Binary { op, left, right } => {
            pair(records, b"operation ", at);
            records.push(b" binary ");
            records.push(op_name(op).as_bytes());
            typed(records, b" left=", id(left));
            typed(records, b" right=", id(right));
        }
        Fact::Cast {
            kind,
            source,
            target,
        } => {
            pair(records, b"operation ", at);
            records.push(b" cast ");
            records.push(kind.name().as_bytes());
            typed(records, b" source=", id(source));
            typed(records, b" target=", id(target));
        }
        Fact::Call { signature } => {
            pair(records, b"operation ", at);
            typed(records, b" call signature=", id(signature));
        }
        Fact::Assign {
            def,
            op,
            left,
            right,
        } => {
            pair(records, b"operation ", at);
            if place {
                records.push(b" assign-place operator=");
                match op {
                    Some(op) => {
                        records.push(b"Some(");
                        records.push(op_name(op).as_bytes());
                        records.push(b")");
                    }
                    None => records.push(b"None"),
                }
            } else {
                typed(records, b" assign def=", def);
                records.push(b" operator=");
                records.push(op.map_or("=", op_name).as_bytes());
            }
            typed(records, b" left=", id(left));
            typed(records, b" right=", id(right));
        }
        Fact::Adjust { kind, target } => {
            pair(records, b"adjustment ", at);
            records.push(b" ");
            records.push(kind.name().as_bytes());
            typed(records, b" target=", id(target));
        }
        Fact::Reborrow {
            borrow,
            unsize,
            derefs,
        } => {
            pair(records, b"reference-adjustment ", at);
            records.push(b" dereferences=");
            records.push(derefs.to_string().as_bytes());
            records.push(if unsize {
                b" unsize=true two-phase=false"
            } else {
                b" unsize=false two-phase=false"
            });
            typed(records, b" borrow=", id(borrow));
        }
    }
}

fn hex(records: &mut Records<'_, impl Write>, value: u128, digits: u32) {
    records.push(b"0x");
    for shift in (0..digits).rev() {
        let digit = ((value >> (4 * shift)) & 0xF) as u8;
        records.push(&[if digit < 10 {
            b'0' + digit
        } else {
            b'a' + digit - 10
        }]);
    }
}

/// The `--emit-layouts` view (PA12): the type table, the named type
/// declarations and one layout record per canonical type.
pub fn write_layouts(k: &Crate, t: &Typed, out: &mut impl Write) -> io::Result<()> {
    use super::layout::{INHABITED, LayoutKind, NULL_CARRIER, REFERENCES};
    use crate::names::DefKind;
    let mut records = Records::new(out);
    records.push(b"layouts 1 target=x86_64-unknown-linux-gnu");
    records.end()?;
    let mut line = String::new();
    for ty in 0..t.types.len() as u32 {
        line.clear();
        t.types.write_record(ty, &t.param_names, &mut line);
        records.push(line.as_bytes());
        if records.buf.len() >= crate::records::CHUNK {
            records.flush()?;
        }
    }
    for &(def, ty) in &t.def_types {
        let d = k.defs[def as usize];
        if !matches!(
            d.kind,
            DefKind::Struct | DefKind::Enum | DefKind::Alias | DefKind::Primitive
        ) {
            continue;
        }
        records.push(b"def");
        records.field_u32(def);
        typed(&mut records, b" type=", ty);
        records.push(b" name=\"");
        records.quoted(k.name(d.name).as_bytes())?;
        records.push(b"\"");
        if d.file != NONE {
            pair(&mut records, b" source=", (d.file, d.node));
        }
        records.end()?;
    }
    let (mut layouts, mut variants, mut fields) = (0u32, 0u32, 0u32);
    let flag = |l: &super::layout::Layout, bit| if l.flags & bit != 0 { "true" } else { "false" };
    for ty in 0..t.types.len() as u32 {
        let l = *t.layouts.get(ty);
        records.push(b"layout");
        records.field_u32(ty);
        if !l.is_sized() {
            records.push(b" unsized");
            records.end()?;
            continue;
        }
        layouts += 1;
        records.push(b" size=");
        crate::records::push_u64(&mut records.buf, l.size);
        records.push(b" align=");
        records.push_u32(l.align);
        records.push(b" inhabited=");
        records.push(flag(&l, INHABITED).as_bytes());
        records.push(b" references=");
        records.push(flag(&l, REFERENCES).as_bytes());
        match l.kind {
            LayoutKind::Scalar => records.push(b" scalar"),
            LayoutKind::Array => {
                let super::ty::TyKind::Array {
                    elem,
                    len_lo,
                    len_hi,
                } = t.types.kind(ty)
                else {
                    unreachable!("an array layout");
                };
                typed(&mut records, b" array element=", elem);
                records.push(b" stride=");
                crate::records::push_u64(&mut records.buf, t.layouts.get(elem).size);
                records.push(b" length=");
                crate::records::push_u64(
                    &mut records.buf,
                    u64::from(len_lo) | u64::from(len_hi) << 32,
                );
            }
            LayoutKind::Aggregate => {
                records.push(b" aggregate tag=");
                if l.tag == NONE {
                    records.push(b"-");
                } else {
                    // A nullable pointer carrier's tag is its reference
                    // field, which has no primitive spelling: its type.
                    match l.flags & NULL_CARRIER {
                        0 => records.push(crate::names::PRIMITIVES[l.tag as usize - 2].as_bytes()),
                        _ => records.push_u32(l.tag),
                    }
                    records.push(b"@");
                    records.push_u32(l.tag_offset);
                }
            }
        }
        records.end()?;
        if l.kind != LayoutKind::Aggregate {
            continue;
        }
        let mut at = 0;
        let mut group = |records: &mut Records<'_, _>, ordinal: u32, discr: u128, tys: &[u32]| {
            records.push(b"variant ");
            records.push_u32(ty);
            records.push(b":");
            records.push_u32(ordinal);
            records.push(b" discriminant=");
            crate::records::push_u128(&mut records.buf, discr);
            records.end()?;
            for (ordinal_field, &field) in tys.iter().enumerate() {
                records.push(b"field ");
                records.push_u32(ty);
                records.push(b":");
                records.push_u32(ordinal);
                records.push(b":");
                records.push_u32(ordinal_field as u32);
                typed(records, b" type=", field);
                records.push(b" offset=");
                crate::records::push_u64(&mut records.buf, t.layouts.offset(ty, at));
                records.end()?;
                at += 1;
            }
            io::Result::Ok(())
        };
        match t.types.kind(ty) {
            super::ty::TyKind::Tuple(list) => {
                variants += 1;
                fields += t.types.list(list).len() as u32;
                group(&mut records, 0, 0, t.types.list(list))?;
            }
            _ => {
                let adts = &t.adts;
                let a = adts.adts[adts.of_ty(&t.types, ty).expect("an aggregate") as usize];
                for (ordinal, v) in (a.first..a.first + a.count).enumerate() {
                    let tys: Vec<u32> = adts.variant_fields(v).iter().map(|f| f.ty).collect();
                    variants += 1;
                    fields += tys.len() as u32;
                    group(&mut records, ordinal as u32, adts.discrs[v as usize], &tys)?;
                }
            }
        }
    }
    records.push(b"eof types");
    records.field_u32(t.types.len() as u32);
    records.push(b" layouts");
    records.field_u32(layouts);
    records.push(b" variants");
    records.field_u32(variants);
    records.push(b" fields");
    records.field_u32(fields);
    records.end()?;
    records.flush()
}

/// The type of node `node`'s row, recorded or an item's, or `None` for
/// no row (PA41's typed view): a match arm has its body's type, an
/// expression statement with `;` is unit unless its expression diverges,
/// and neither a field declaration nor a literal repeat count has a
/// row.
fn row_type(
    ast: &crate::syntax::Ast,
    types: &[TyId],
    (node, recorded, item): (u32, TyId, Option<TyId>),
    counts: &[u32],
) -> Option<TyId> {
    use crate::syntax::Kind;
    let kind = ast.nodes()[node as usize].kind;
    match (recorded, item) {
        (NONE, Some(item)) => Some(item),
        (NONE, None) => match kind {
            Kind::Arm { body, .. } => types
                .get(body.index() as usize)
                .copied()
                .filter(|&body| body != NONE),
            _ => None,
        },
        _ if matches!(kind, Kind::FieldDef(_)) || counts.binary_search(&node).is_ok() => None,
        (super::ty::NEVER, _) => Some(super::ty::NEVER),
        _ if matches!(kind, Kind::Statement { semi: true, .. }) => Some(super::ty::UNIT),
        _ => Some(recorded),
    }
}

/// A file's row shapes the reference's syntax gives differently (PA41).
struct Shapes {
    /// The typed literal array repeat counts, ascending: the reference
    /// types any other count (`[7; N]`, `[7; 1 + 2]`).
    counts: Vec<u32>,
    /// Attributed expressions whose rows have another span: a
    /// statement's (the reference attaches the attributes to the
    /// statement, whose row spans from the expression through the
    /// statement's end with the statement's type, the statement node
    /// standing for its attributed node) or a block tail's (through the
    /// block's end). By node: the span and the node of the row's type.
    moved: crate::names::FxMap<u32, (u32, u32, u32)>,
}

impl Shapes {
    fn of(ast: &crate::syntax::Ast, types: &[TyId]) -> Shapes {
        use crate::syntax::Kind;
        let typed = |node: crate::syntax::NodeId| {
            types.get(node.index() as usize).is_some_and(|&t| t != NONE)
        };
        let mut shapes = Shapes {
            counts: Vec::new(),
            moved: crate::names::FxMap::default(),
        };
        for (id, n) in ast.nodes().iter().enumerate() {
            match n.kind {
                Kind::Repeat { count, .. }
                    if matches!(ast.node(count).kind, Kind::Literal(_)) && typed(count) =>
                {
                    shapes.counts.push(count.index());
                }
                Kind::Statement { expr, .. } => {
                    if let Kind::Attributed { owned, .. } = ast.node(expr).kind {
                        let lo = ast.node(owned).span.lo;
                        shapes
                            .moved
                            .insert(expr.index(), (lo, n.span.hi, id as u32));
                    }
                }
                Kind::Block {
                    tail: Some(tail), ..
                } if matches!(ast.node(tail).kind, Kind::Attributed { .. }) => {
                    let lo = ast.node(tail).span.lo;
                    shapes
                        .moved
                        .insert(tail.index(), (lo, n.span.hi, tail.index()));
                }
                _ => {}
            }
        }
        shapes.counts.sort_unstable();
        shapes
    }
}
