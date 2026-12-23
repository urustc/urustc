//! The constants view (PA25): `--emit-constants` prints a checked
//! crate's constant declarations and the value graph of its completed
//! constants.
//!
//! ```text
//! constants 1
//! declaration def=D kind=KIND type=T const=BOOL status=STATUS
//! declaration source=F:N kind=inline type=T const=true status=STATUS parent=F:N
//! root initializer def=D type=T value=vV storage=none|aA
//! associated-value instance=D:ARGS status=source-complete result=deferred
//! root inline source=F:N type=T value=vV
//! root inline-instance instance=F:N@callable:T type=T value=vV
//! root promotion owner=OWNER instance=none expression=E type=T value=vV
//! value vV type=T PAYLOAD metadata=METADATA
//! allocation aA type=T ORIGIN
//! eof declarations=N roots=N values=N allocations=N
//! ```
//!
//! The typer evaluates the values ([`crate::types::constview`]); this
//! module numbers them. Values and allocations are numbered separately in
//! breadth-first discovery order from the roots, one queue for both: a
//! value's children and a pointer's allocation are discovered when it is
//! visited. Identity follows the reference's (PA25 probes `l149/id`):
//!
//! - scalars are interned by type and bits, and a fieldless variant by
//!   type and variant;
//! - a product or repeat is the evaluation's own, shared by the
//!   constants that read it; a unit tuple is its own at each place;
//! - a pointer is its allocation's, with its type and metadata;
//! - an allocation is a static's storage, a literal's bytes, or a
//!   borrowed referent (each borrow its own); a borrow of a static's
//!   field or element is a projection of the static's allocation, each
//!   selection a fresh allocation aliasing its base.
//!
//! A promotion's `expression` is its promoted temporary's BodyIR value
//! number (PA10), its value the typer's value of the borrow's operand.

mod argids;

use std::collections::VecDeque;
use std::fmt::Write as _;

use crate::bodies::{Bodies, BodyKind, Place, Rvalue, StmtKind};
use crate::literal::FloatTy;
use crate::names::{Crate, FxMap, NONE, node_key};
use crate::types::Typed;
use crate::types::constview::ConstData;
use crate::types::discr::{Root, Value};
use crate::types::inlineconst::InlineStatus;
use crate::types::ty::{self, List, Subst, TyId, TyKind};

/// Renders the view, or names the value it cannot print.
pub fn render(
    k: &Crate,
    typed: &mut Typed,
    bodies: &Bodies,
    promoted: &FxMap<u64, ()>,
) -> Result<Vec<u8>, String> {
    let Some(data) = typed.constants.take() else {
        return Err("the constants view without collected values".into());
    };
    let ids = crate::types::printed_type_ids(typed);
    let mut g = Graph {
        ids: Printed::new(ids),
        typed,
        data: &data,
        values: FxMap::default(),
        allocs: FxMap::default(),
        alloc_types: FxMap::default(),
        value_rows: Vec::new(),
        alloc_rows: Vec::new(),
        queue: VecDeque::new(),
        units: 0,
    };
    let mut out = String::from("constants 1\n");
    for d in &data.decls {
        let _ = writeln!(
            out,
            "declaration def={} kind={} type={} const={} status={}",
            d.def,
            d.kind,
            g.ids.of(d.ty),
            d.is_const,
            d.status
        );
    }
    for c in &data.inline {
        let _ = writeln!(
            out,
            "declaration source={}:{} kind=inline type={} const=true status={} parent={}:{}",
            c.file,
            c.node,
            g.ids.of(c.ty),
            c.status.name(),
            c.file,
            c.parent
        );
    }
    let mut roots = String::new();
    let mut count = 0usize;
    for d in &data.decls {
        if d.status != "checked-value" {
            continue;
        }
        let Some(&value) = data.values.get(&d.def) else {
            return Err(format!("the constant value of definition {}", d.def));
        };
        let v = g.value(d.ty, value)?;
        let storage = if d.kind == "const" {
            "none".to_owned()
        } else {
            format!("a{}", g.alloc(AKey::Static(d.def), d.ty))
        };
        let _ = writeln!(
            roots,
            "root initializer def={} type={} value=v{v} storage={storage}",
            d.def,
            g.ids.of(d.ty)
        );
        count += 1;
    }
    let assoc = argids::number(g.typed, &data.assoc, &|ty| g.ids.of(ty));
    for (def, args) in assoc {
        let _ = writeln!(
            roots,
            "associated-value instance={def}:{args} status=source-complete result=deferred"
        );
        count += 1;
    }
    for c in data
        .inline
        .iter()
        .filter(|c| c.status == InlineStatus::Checked)
    {
        let Some(value) = c.value else {
            return Err(format!(
                "the inline constant value at {}:{}",
                c.file, c.node
            ));
        };
        let v = g.value(c.ty, value)?;
        let _ = writeln!(
            roots,
            "root inline source={}:{} type={} value=v{v}",
            c.file,
            c.node,
            g.ids.of(c.ty)
        );
        count += 1;
    }
    // A lifetime-generic callable's inline constants follow, each at the
    // callable's instance (reference probes `l211/lb`).
    for c in data.inline.iter().filter(|c| c.instance != NONE) {
        let Some(value) = c.value else {
            return Err(format!(
                "the inline instance value at {}:{}",
                c.file, c.node
            ));
        };
        let v = g.value(c.ty, value)?;
        let _ = writeln!(
            roots,
            "root inline-instance instance={}:{}@callable:{} type={} value=v{v}",
            c.file,
            c.node,
            g.ids.of(c.instance),
            g.ids.of(c.ty)
        );
        count += 1;
    }
    for p in promotions(bodies, promoted, &data, &inline_ranges(k, &data)) {
        // An inline constant's promoted storage is its value's own.
        let value = match p.referent {
            Some(at) => Some(data.arena.values[at as usize]),
            None => data.operands.get(&p.operand).copied(),
        };
        let Some(value) = value else {
            return Err(format!("the promoted value of {}", p.owner));
        };
        let v = g.value(p.ty, value)?;
        let _ = writeln!(
            roots,
            "root promotion owner={} instance=none expression={} type={} value=v{v}",
            p.owner,
            p.expression,
            g.ids.of(p.ty)
        );
        count += 1;
    }
    g.drain()?;
    out.push_str(&roots);
    for row in &g.value_rows {
        out.push_str(row);
    }
    for row in &g.alloc_rows {
        out.push_str(row);
    }
    let _ = writeln!(
        out,
        "eof declarations={} roots={count} values={} allocations={}",
        data.decls.len() + data.inline.len(),
        g.value_rows.len(),
        g.alloc_rows.len()
    );
    Ok(out.into_bytes())
}

/// The definition number of the first closure in the view.
const CLOSURE_DEFS: u32 = 1 << 31;

/// A promoted borrow's root row.
struct Promotion {
    owner: String,
    expression: u32,
    ty: TyId,
    /// The borrow operand's node key.
    operand: u64,
    /// An inline constant's borrow: the referent its evaluation made.
    referent: Option<u32>,
}

/// The promoted borrows of the checked (non-template) bodies, in
/// definition and value order: PA15's promoted borrows of a function body, and every
/// borrowed temporary of an initializer.
fn promotions(
    bodies: &Bodies,
    promoted: &FxMap<u64, ()>,
    data: &ConstData,
    inline: &[(u32, u32, u32)],
) -> Vec<Promotion> {
    let deferred: FxMap<u32, ()> = data
        .decls
        .iter()
        .filter(|d| d.status.starts_with("deferred"))
        .map(|d| (d.def, ()))
        .collect();
    let mut out = Vec::new();
    let mut anonymous: Vec<(usize, Promotion)> = Vec::new();
    // Definition order: the items' bodies, then the closures', whose
    // definitions the reference numbers after every item's.
    let owner_def = |at: usize| match bodies.bodies[at].closure {
        NONE => bodies.bodies[at].def,
        closure => CLOSURE_DEFS + closure,
    };
    let mut order: Vec<usize> = (0..bodies.bodies.len()).collect();
    order.sort_by_key(|&at| owner_def(at));
    for at in order {
        let body = bodies.bodies[at];
        if deferred.contains_key(&body.def) {
            continue;
        }
        let owner = format!("def:{}", owner_def(at));
        let file = body.source.0;
        let [_, values, stmts, _, _] = bodies.ranges(at);
        let mut sources: FxMap<u32, u32> = FxMap::default();
        for stmt in &bodies.stmts[stmts.clone()] {
            if let StmtKind::Value(v) = stmt.kind {
                sources.insert(v, stmt.source);
            }
        }
        for stmt in &bodies.stmts[stmts] {
            // Values are numbered within their body.
            let StmtKind::Value(v) = stmt.kind else {
                continue;
            };
            let Rvalue::Borrow(Place::Temporary(t)) =
                bodies.values[values.start + v as usize].rvalue
            else {
                continue;
            };
            // An initializer's borrowed temporaries live in its own
            // storage: each is a promotion (PA25 probe `l149/pr1`).
            let initializer = matches!(body.kind, BodyKind::Initializer(_));
            if !initializer && !promoted.contains_key(&node_key(file, stmt.source)) {
                continue;
            }
            let global = values.start as u32 + t;
            let Some(&operand) = sources.get(&t) else {
                continue;
            };
            let ty = bodies.values[global as usize].ty;
            let operand_key = node_key(file, operand);
            // A borrow inside an inline constant is that constant's, its
            // values numbered from the constant's first.
            let enclosing = inline
                .iter()
                .position(|&(f, lo, hi)| f == file && (lo..=hi).contains(&operand));
            // An instance's borrows are its evaluation's allocations.
            if enclosing.is_some_and(|i| data.inline[i].instance != NONE) {
                continue;
            }
            if let Some(i) = enclosing {
                let (_, lo, hi) = inline[i];
                let first = (0..t)
                    .find(|v| sources.get(v).is_some_and(|s| (lo..=hi).contains(s)))
                    .unwrap_or(t);
                anonymous.push((
                    i,
                    Promotion {
                        owner: format!("anonymous:{file}:{hi}"),
                        expression: t - first,
                        ty,
                        operand: operand_key,
                        referent: data
                            .arena
                            .inline_borrows
                            .get(&node_key(file, stmt.source))
                            .copied(),
                    },
                ));
                continue;
            }
            out.push(Promotion {
                owner: owner.clone(),
                expression: t,
                ty,
                operand: operand_key,
                referent: None,
            });
        }
    }
    // The inline constants' bodies follow, in source order.
    anonymous.sort_by_key(|&(i, ref p)| (i, p.expression));
    out.extend(anonymous.into_iter().map(|(_, p)| p));
    out
}

/// Each inline constant's node range `(file, first, last)`: its block and
/// the nodes it encloses (children precede their parents).
fn inline_ranges(k: &Crate, data: &ConstData) -> Vec<(u32, u32, u32)> {
    data.inline
        .iter()
        .map(|c| {
            let ast = &k.files[c.file as usize].ast;
            let span = ast.node(crate::syntax::NodeId::from_index(c.node)).span;
            let mut first = c.node;
            while first > 0 {
                let s = ast.node(crate::syntax::NodeId::from_index(first - 1)).span;
                if s.lo < span.lo || s.hi > span.hi {
                    break;
                }
                first -= 1;
            }
            (c.file, first, c.node)
        })
        .collect()
}

/// A value's identity.
#[derive(Clone, PartialEq, Eq, Hash)]
enum VKey {
    Scalar(TyId, u128),
    Variant(TyId, u32),
    /// A tuple, array or variant with fields: its first element's arena
    /// index, its length and its kind.
    Product(TyId, u32, u32, u8),
    Unit(u32),
    Repeat(TyId, u32, u64),
    Pointer(TyId, AKey),
    Function(TyId, TyId),
}

/// An allocation's identity.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum AKey {
    Static(u32),
    /// A borrowed referent at an arena index.
    Referent(u32),
    /// A literal's bytes.
    Literal(Vec<u8>),
    /// The first `n` selections of the place a borrow's referent `at`
    /// names.
    Projection(u32, usize),
}

enum Item {
    Value(u32),
    Alloc(u32),
}

/// The printed id of each type: the semantic views' numbering, which
/// skips const terms. A type the view interns later follows them.
struct Printed {
    ids: Vec<u32>,
    skipped: u32,
}

impl Printed {
    fn new(ids: Vec<u32>) -> Self {
        let printed = ids
            .iter()
            .filter(|&&i| i != NONE)
            .max()
            .map_or(0, |&m| m + 1);
        let skipped = (ids.len() as u32).saturating_sub(printed);
        Printed { ids, skipped }
    }

    fn of(&self, ty: TyId) -> u32 {
        match self.ids.get(ty as usize) {
            Some(&id) if id != NONE => id,
            _ => ty.saturating_sub(self.skipped),
        }
    }
}

struct Graph<'a> {
    ids: Printed,
    typed: &'a mut Typed,
    data: &'a ConstData,
    values: FxMap<VKey, u32>,
    allocs: FxMap<AKey, u32>,
    /// Each discovered allocation's type.
    alloc_types: FxMap<AKey, TyId>,
    /// Per value or allocation, its row once visited.
    value_rows: Vec<String>,
    alloc_rows: Vec<String>,
    queue: VecDeque<(Item, TyId, Option<Value>, Option<AKey>)>,
    units: u32,
}

impl Graph<'_> {
    fn arena(&self, at: u32) -> Value {
        self.data.arena.values[at as usize]
    }

    /// The number of `value` of type `ty`, discovering it if new.
    fn value(&mut self, ty: TyId, value: Value) -> Result<u32, String> {
        let key = self.value_key(ty, value)?;
        if let Some(&v) = self.values.get(&key) {
            return Ok(v);
        }
        let v = self.values.len() as u32;
        self.values.insert(key, v);
        self.value_rows.push(String::new());
        self.queue
            .push_back((Item::Value(v), ty, Some(value), None));
        Ok(v)
    }

    /// The number of allocation `key` of type `ty`, discovering it if new.
    fn alloc(&mut self, key: AKey, ty: TyId) -> u32 {
        if let Some(&a) = self.allocs.get(&key) {
            return a;
        }
        let a = self.allocs.len() as u32;
        self.allocs.insert(key.clone(), a);
        self.alloc_types.insert(key.clone(), ty);
        self.alloc_rows.push(String::new());
        self.queue.push_back((Item::Alloc(a), ty, None, Some(key)));
        a
    }

    fn value_key(&mut self, ty: TyId, value: Value) -> Result<VKey, String> {
        Ok(match value {
            Value::Int(bits, _) => VKey::Scalar(ty, bits),
            Value::Bool(b) => VKey::Scalar(ty, u128::from(b)),
            Value::Char(c) => VKey::Scalar(ty, u128::from(c)),
            Value::Float(x, float) => VKey::Scalar(ty, float_bits(x, float)?),
            Value::Quad(_) => return Err("a half or quad float constant".into()),
            Value::Vacant => return Err("uninitialized storage".into()),
            Value::Variant(v) => VKey::Variant(ty, v),
            Value::Unit => {
                self.units += 1;
                VKey::Unit(self.units)
            }
            Value::Tuple(first, len) => VKey::Product(ty, first, len, 0),
            Value::Array(first, len) => VKey::Product(ty, first, len, 1),
            Value::Adt(v, first) => VKey::Product(ty, first, v, 2),
            Value::Repeat(element, len) => VKey::Repeat(ty, element, len),
            Value::Ref(at) => VKey::Pointer(ty, self.referent_key(at)),
            Value::Fn(f) => VKey::Function(ty, f),
            Value::Str(..) | Value::Ptr | Value::Address(_) | Value::Mut(_) => {
                return Err("a raw pointer constant".into());
            }
            Value::Union(..) => return Err("a union constant".into()),
        })
    }

    /// The allocation a reference to arena index `at` points to.
    fn referent_key(&self, at: u32) -> AKey {
        if let Some(origin) = self.data.arena.places.get(&at) {
            return match (origin.root, origin.path.len()) {
                (Root::Static(def), 0) => AKey::Static(def),
                (Root::Referent(r), 0) => AKey::Referent(r),
                (_, n) => AKey::Projection(at, n),
            };
        }
        if let Some(bytes) = self.literal_bytes(at) {
            return AKey::Literal(bytes);
        }
        AKey::Referent(at)
    }

    /// The bytes of the string or byte string literal at `at`, if it is
    /// one.
    fn literal_bytes(&self, at: u32) -> Option<Vec<u8>> {
        let arena = &self.data.arena;
        match self.arena(at) {
            Value::Str(start, len) => {
                Some(arena.bytes[start as usize..(start + len) as usize].to_vec())
            }
            Value::Array(first, len) if arena.byte_strings.contains_key(&at) => Some(
                (first..first + len)
                    .map(|i| match arena.values[i as usize] {
                        Value::Int(b, _) => b as u8,
                        _ => 0,
                    })
                    .collect(),
            ),
            _ => None,
        }
    }

    /// Visits every discovered value and allocation.
    fn drain(&mut self) -> Result<(), String> {
        while let Some((item, ty, value, key)) = self.queue.pop_front() {
            match (item, value, key) {
                (Item::Value(v), Some(value), _) => {
                    let row = self.value_row(ty, value)?;
                    self.value_rows[v as usize] =
                        format!("value v{v} type={} {row}\n", self.ids.of(ty));
                }
                (Item::Alloc(a), _, Some(key)) => {
                    let row = self.alloc_row(ty, key)?;
                    self.alloc_rows[a as usize] =
                        format!("allocation a{a} type={} {row}\n", self.ids.of(ty));
                }
                _ => unreachable!("a queued value or allocation"),
            }
        }
        Ok(())
    }

    fn value_row(&mut self, ty: TyId, value: Value) -> Result<String, String> {
        let types = &self.typed.types;
        Ok(match value {
            Value::Int(bits, _) => format!("integer bits={bits:032x} metadata=none"),
            Value::Bool(b) => format!("bool bits={} metadata=none", u8::from(b)),
            Value::Char(c) => format!("char bits={c:08x} metadata=none"),
            Value::Float(x, FloatTy::F32) => {
                format!("f32 bits={:08x} metadata=none", (x as f32).to_bits())
            }
            Value::Float(x, FloatTy::F64) => format!("f64 bits={:016x} metadata=none", x.to_bits()),
            Value::Float(..) | Value::Quad(_) => {
                return Err("a half or quad float constant".into());
            }
            Value::Vacant => return Err("uninitialized storage".into()),
            Value::Variant(v) => format!("product variant={v} fields=[] metadata=none"),
            Value::Unit => "product variant=none fields=[] metadata=none".to_owned(),
            Value::Tuple(first, _) => {
                let TyKind::Tuple(list) = types.kind(ty) else {
                    return Err(format!("a tuple constant of type {ty}"));
                };
                let tys = types.list(list).to_vec();
                let fields = self.fields(first, &tys)?;
                format!("product variant=none fields=[{fields}] metadata=none")
            }
            Value::Array(first, len) => {
                let elem = self.element_ty(ty)?;
                let fields = self.fields(first, &vec![elem; len as usize])?;
                format!("product variant=none fields=[{fields}] metadata=none")
            }
            Value::Adt(variant, first) => {
                let tys = self.variant_fields(ty, variant)?;
                let fields = self.fields(first, &tys)?;
                format!("product variant={variant} fields=[{fields}] metadata=none")
            }
            Value::Repeat(element, len) => {
                let elem = self.element_ty(ty)?;
                let element = match len {
                    0 => "none".to_owned(),
                    _ => format!("v{}", self.value(elem, self.arena(element))?),
                };
                format!("repeat length={len} element={element} metadata=none")
            }
            Value::Ref(at) => self.pointer_row(ty, at)?,
            Value::Fn(f) => self.function_row(ty, f)?,
            Value::Str(..) | Value::Ptr | Value::Address(_) | Value::Mut(_) => {
                return Err("a raw pointer constant".into());
            }
            Value::Union(..) => return Err("a union constant".into()),
        })
    }

    /// The comma-separated numbers of the `tys.len()` values from arena
    /// index `first`.
    fn fields(&mut self, first: u32, tys: &[TyId]) -> Result<String, String> {
        let mut out = String::new();
        for (i, &t) in tys.iter().enumerate() {
            let v = self.value(t, self.arena(first + i as u32))?;
            if i > 0 {
                out.push(',');
            }
            let _ = write!(out, "v{v}");
        }
        Ok(out)
    }

    fn element_ty(&self, ty: TyId) -> Result<TyId, String> {
        match self.typed.types.kind(ty) {
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                Ok(elem)
            }
            _ => Err(format!("an array constant of type {ty}")),
        }
    }

    /// The field types of variant `variant` of aggregate type `ty`.
    fn variant_fields(&mut self, ty: TyId, variant: u32) -> Result<Vec<TyId>, String> {
        let TyKind::Adt { args, targs, .. } = self.typed.types.kind(ty) else {
            return Err(format!("an aggregate constant of type {ty}"));
        };
        let v = self.typed.adts.variants[variant as usize];
        let templates: Vec<TyId> = (v.first..v.first + v.count)
            .map(|f| self.typed.adts.fields[f as usize].ty)
            .collect();
        if args == List::EMPTY && targs == List::EMPTY {
            return Ok(templates);
        }
        let types = &mut self.typed.types;
        let regions: Vec<ty::Region> = types
            .list(args)
            .iter()
            .map(|&r| ty::Region::from_raw(r))
            .collect();
        let targs = types.list(targs).to_vec();
        Ok(templates
            .into_iter()
            .map(|t| {
                types.subst(
                    t,
                    Subst {
                        regions: Some(&regions),
                        types: &targs,
                    },
                )
            })
            .collect())
    }

    fn pointer_row(&mut self, ty: TyId, at: u32) -> Result<String, String> {
        let TyKind::Reference {
            mutable: false,
            referent,
            ..
        } = self.typed.types.kind(ty)
        else {
            return Err(format!("a pointer constant of type {ty}"));
        };
        let key = self.referent_key(at);
        if let AKey::Literal(bytes) = &key {
            let len = bytes.len();
            let a = self.alloc(key, ty::U8);
            let kind = if referent == ty::STR { "text" } else { "bytes" };
            return Ok(format!("{kind} allocation=a{a} length={len} metadata=none"));
        }
        let (alloc_ty, metadata) = match self.typed.types.kind(referent) {
            TyKind::Slice(elem) => {
                let len = match self.arena(at) {
                    Value::Array(_, len) => u64::from(len),
                    Value::Repeat(_, len) => len,
                    _ => return Err(format!("a slice constant of type {ty}")),
                };
                let array = self.typed.types.intern(TyKind::array(elem, len));
                (array, format!("length:{len}"))
            }
            _ if referent == ty::STR => return Err("a string constant without a literal".into()),
            TyKind::Dynamic { .. } => return Err("a trait object constant".into()),
            _ => (referent, "none".to_owned()),
        };
        let a = self.alloc(key, alloc_ty);
        Ok(format!(
            "pointer allocation=a{a} write=shared-derived metadata={metadata}"
        ))
    }

    fn function_row(&mut self, ty: TyId, f: TyId) -> Result<String, String> {
        let types = &self.typed.types;
        let signature = match types.kind(ty) {
            TyKind::Function { .. } => ty,
            _ => match types.kind(f) {
                TyKind::FnItem { sig, .. } => sig,
                _ => return Err(format!("a function constant of type {ty}")),
            },
        };
        match types.kind(f) {
            TyKind::FnItem { def, .. } => {
                let is_const = self.data.decls.iter().any(|d| d.def == def && d.is_const);
                let (f, signature) = (self.ids.of(f), self.ids.of(signature));
                Ok(format!(
                    "function def={def} instance={f} signature={signature} const={is_const} metadata=none"
                ))
            }
            TyKind::Closure { id, .. } => {
                let index = self.typed.closures.recs[id as usize].index;
                let (f, signature) = (self.ids.of(f), self.ids.of(signature));
                Ok(format!(
                    "function closure={index} instance={f} signature={signature} const=false metadata=none"
                ))
            }
            _ => Err(format!("a function constant of type {ty}")),
        }
    }

    fn alloc_row(&mut self, ty: TyId, key: AKey) -> Result<String, String> {
        Ok(match key {
            AKey::Static(def) => {
                let Some(&value) = self.data.values.get(&def) else {
                    return Err(format!("the static value of definition {def}"));
                };
                let v = self.value(ty, value)?;
                format!("origin=static:{def} contents=v{v}")
            }
            AKey::Referent(at) => {
                let v = self.value(ty, self.arena(at))?;
                format!("origin=allocation contents=v{v}")
            }
            AKey::Literal(bytes) => {
                let mut hex = String::with_capacity(bytes.len() * 2);
                for b in bytes {
                    let _ = write!(hex, "{b:02x}");
                }
                format!("origin=literal bytes={hex}")
            }
            AKey::Projection(at, n) => {
                let origin = &self.data.arena.places[&at];
                let index = origin.path[n - 1];
                let (base_key, base_ty) = self.prefix(at, n - 1)?;
                let base = self.alloc(base_key, base_ty);
                format!("origin=projection:a{base}:{index} contents=alias")
            }
        })
    }

    /// The allocation of the first `n` selections of referent `at`'s
    /// place, and its type.
    fn prefix(&mut self, at: u32, n: usize) -> Result<(AKey, TyId), String> {
        let origin = self.data.arena.places[&at].clone();
        let (key, mut ty, mut value) = match origin.root {
            Root::Static(def) => {
                let d = self.data.decls.iter().find(|d| d.def == def);
                let (Some(d), Some(&value)) = (d, self.data.values.get(&def)) else {
                    return Err(format!("the static value of definition {def}"));
                };
                (AKey::Static(def), d.ty, value)
            }
            Root::Referent(r) => {
                let Some(ty) = self.alloc_types.get(&AKey::Referent(r)).copied() else {
                    return Err("a projection of a borrowed referent".into());
                };
                (AKey::Referent(r), ty, self.arena(r))
            }
        };
        if n == 0 {
            return Ok((key, ty));
        }
        for &index in &origin.path[..n] {
            let (t, v) = self.select(ty, value, index)?;
            ty = t;
            value = v;
        }
        Ok((AKey::Projection(at, n), ty))
    }

    /// The type and value of position `index` of `value` of type `ty`.
    fn select(&mut self, ty: TyId, value: Value, index: u64) -> Result<(TyId, Value), String> {
        let i = index as u32;
        match value {
            Value::Tuple(first, _) => {
                let TyKind::Tuple(list) = self.typed.types.kind(ty) else {
                    return Err(format!("a tuple constant of type {ty}"));
                };
                Ok((
                    self.typed.types.list(list)[i as usize],
                    self.arena(first + i),
                ))
            }
            Value::Array(first, _) => Ok((self.element_ty(ty)?, self.arena(first + i))),
            Value::Repeat(element, _) => Ok((self.element_ty(ty)?, self.arena(element))),
            Value::Adt(variant, first) => {
                let tys = self.variant_fields(ty, variant)?;
                Ok((tys[i as usize], self.arena(first + i)))
            }
            _ => Err(format!("a projection of a constant of type {ty}")),
        }
    }
}

/// The bits of float `x` of type `float`.
fn float_bits(x: f64, float: FloatTy) -> Result<u128, String> {
    match float {
        FloatTy::F32 => Ok(u128::from((x as f32).to_bits())),
        FloatTy::F64 => Ok(u128::from(x.to_bits())),
        _ => Err("a half or quad float constant".into()),
    }
}
