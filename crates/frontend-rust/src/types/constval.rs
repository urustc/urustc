//! Product constant values: tuple, array and repeat construction,
//! constructor calls and struct expressions (with an update base), field
//! and index reads, borrows, dereferences and text literals, on the shared
//! constant evaluator ([`super::discr`]).
//!
//! A product's elements are appended to the evaluation arena once and
//! named by index, so a constant naming another shares its value, and a
//! repeat keeps one element and its length however long it is.

use super::discr::{EResult, Eval, NOT_CONSTANT, Origin, Root, Value};
use super::ty::{self, TyKind};
use super::{Fact, UNSUPPORTED};
use crate::literal::IntTy;
use crate::names::{DefKind, Ns};
use crate::syntax::{Kind, ListId, LitId, LitValue, NodeId, UnOp};

pub(super) const OUT_OF_BOUNDS: &str = "constant index is out of bounds";
const MOVE_BORROWED: &str =
    "cannot move a non-Copy constant value out of borrowed or static storage";
const MOVE_STATIC: &str = "cannot move a non-Copy constant value out of static storage";

impl Eval<'_, '_> {
    pub fn push(&self, value: Value) -> u32 {
        let mut arena = self.arena.borrow_mut();
        arena.values.push(value);
        arena.values.len() as u32 - 1
    }

    pub(super) fn get(&self, at: u32) -> Value {
        self.arena.borrow().values[at as usize]
    }

    /// Appends evaluated values contiguously; returns the first index.
    pub(super) fn push_all(&self, values: &[Value]) -> u32 {
        let mut arena = self.arena.borrow_mut();
        let first = arena.values.len() as u32;
        arena.values.extend_from_slice(values);
        first
    }

    pub(super) fn active(&self, file: u32, list: ListId) -> Vec<NodeId> {
        let source = &self.cx.k.files[file as usize];
        let ast = &source.ast;
        ast.list(list)
            .iter()
            .filter_map(|&raw| {
                crate::names::walk::active(ast, &source.configured, NodeId::from_index(raw))
            })
            .collect()
    }

    /// A string literal is a reference to its bytes; a byte string is a
    /// reference to an array of bytes, and a C string one to a `CStr`
    /// ([`Self::cstr_value`]).
    pub fn text_literal(&self, file: u32, node: NodeId, lit: LitId) -> EResult<Value> {
        let source = &self.cx.k.files[file as usize];
        let ast = &source.ast;
        let (text, bytes) = match ast.literal(lit) {
            LitValue::Str(text) => (text, false),
            LitValue::ByteStr(text) => (text, true),
            LitValue::CStr(text) => {
                let mut data = ast.text(&source.text, *text).to_vec();
                data.push(0);
                return (self.cstr_value(&data))
                    .ok_or_else(|| self.error(file, node, NOT_CONSTANT));
            }
            _ => return Err(self.error(file, node, NOT_CONSTANT)),
        };
        let data = ast.text(&source.text, *text).to_vec();
        Ok(self.text_value(&data, bytes))
    }

    /// A reference to a string's bytes `data`, or with `bytes` to an
    /// array of them.
    pub(super) fn text_value(&self, data: &[u8], bytes: bool) -> Value {
        if bytes {
            let values: Vec<Value> = data
                .iter()
                .map(|&b| Value::Int(u128::from(b), IntTy::U8))
                .collect();
            let first = self.push_all(&values);
            let array = self.push(Value::Array(first, values.len() as u32));
            self.arena.borrow_mut().byte_strings.insert(array, ());
            return Value::Ref(array);
        }
        let start = {
            let mut arena = self.arena.borrow_mut();
            let start = arena.bytes.len() as u32;
            arena.bytes.extend_from_slice(data);
            start
        };
        Value::Ref(self.push(Value::Str(start, data.len() as u32)))
    }

    /// A reference to the `CStr` of the characters `data`, its terminator
    /// included: a struct over a slice of them. `None` without the actual
    /// `CStr` of that form.
    pub(super) fn cstr_value(&self, data: &[u8]) -> Option<Value> {
        let typed = &self.cx.out;
        let TyKind::Adt { def, .. } = typed.types.kind(self.cx.source_cstr().ok()?) else {
            return None;
        };
        let variant = typed.records.adts[*typed.records.of_def.get(&def)? as usize].first;
        let &[field] = typed.records.variant_fields(variant) else {
            return None;
        };
        let TyKind::Slice(elem) = typed.types.kind(field.ty) else {
            return None;
        };
        let character = |&b: &u8| match elem {
            ty::U8 => Value::Int(u128::from(b), IntTy::U8),
            _ => Value::Int(u128::from(b), IntTy::I8),
        };
        let values: Vec<Value> = data.iter().map(character).collect();
        let first = self.push_all(&values);
        let tail = self.push(Value::Array(first, values.len() as u32));
        Some(Value::Ref(self.push(Value::Adt(variant, tail))))
    }

    /// `(a, b)` or `[a, b]`.
    pub fn elements(&self, file: u32, items: ListId, depth: u32, array: bool) -> EResult<Value> {
        let items = self.active(file, items);
        if items.is_empty() && !array {
            // A unit tuple is a product of its own, which the constants
            // that read it share (the constants view): its arena slot
            // is its identity.
            return Ok(Value::Tuple(self.push(Value::Unit), 0));
        }
        let mut values = Vec::with_capacity(items.len());
        for &item in &items {
            values.push(self.expr(file, item, depth)?);
        }
        let first = self.push_all(&values);
        let len = values.len() as u32;
        Ok(if array {
            Value::Array(first, len)
        } else {
            Value::Tuple(first, len)
        })
    }

    /// `[value; N]`, its length from the expression's array type.
    pub fn repeat(&self, file: u32, node: NodeId, value: NodeId, depth: u32) -> EResult<Value> {
        let v = self.expr(file, value, depth)?;
        let len = match self.cx.out.types.kind(self.node_ty(file, node)) {
            TyKind::Array { len_lo, len_hi, .. } => u64::from(len_lo) | u64::from(len_hi) << 32,
            // A length of the instance's const parameter.
            TyKind::ArrayN { len, .. } => match self.env_len(len) {
                Some(len) => len,
                None => return Err(self.error(file, node, NOT_CONSTANT)),
            },
            _ => return Err(self.error(file, node, NOT_CONSTANT)),
        };
        let element = self.push(v);
        Ok(Value::Repeat(element, len))
    }

    /// A tuple struct or tuple variant constructor call.
    pub fn construct(
        &self,
        file: u32,
        node: NodeId,
        callee: NodeId,
        args: ListId,
        depth: u32,
    ) -> EResult<Value> {
        let variant = self.callee(file, callee, depth)?;
        let args = self.active(file, args);
        // A `const fn` call runs on the constant machine.
        let Some(variant) = variant else {
            return self.call(file, node, callee, &args, depth);
        };
        self.construct_owned(file, node, variant)?;
        if args.is_empty() {
            return Ok(Value::Variant(variant));
        }
        let mut values = Vec::with_capacity(args.len());
        for &arg in &args {
            values.push(self.expr(file, arg, depth)?);
        }
        Ok(Value::Adt(variant, self.push_all(&values)))
    }

    /// The constructor a callee selects: through groups, statement-free
    /// blocks and lazily evaluated `if`s.
    fn callee(&self, file: u32, mut callee: NodeId, depth: u32) -> EResult<Option<u32>> {
        let ast = &self.cx.k.files[file as usize].ast;
        loop {
            match ast.node(callee).kind {
                Kind::Group(inner) => callee = inner,
                Kind::Block {
                    stmts,
                    tail: Some(tail),
                    ..
                } if ast.list(stmts).is_empty() => callee = tail,
                Kind::If {
                    cond,
                    then,
                    els: Some(els),
                } => {
                    let Value::Bool(c) = self.expr(file, cond, depth)? else {
                        return Err(self.error(file, cond, NOT_CONSTANT));
                    };
                    callee = if c { then } else { els };
                }
                _ => break,
            }
        }
        Ok(self
            .cx
            .reference(file, callee, Ns::Value)
            .filter(|&def| {
                matches!(
                    self.cx.k.defs[def as usize].kind,
                    DefKind::Constructor | DefKind::Variant
                )
            })
            .and_then(|def| self.cx.out.records.variant_of.get(&def).copied()))
    }

    /// `Path { field: value, .., ..base }`: the written fields, then the
    /// base's for the rest (the base is evaluated even when every field is
    /// written).
    pub fn record(
        &self,
        file: u32,
        node: NodeId,
        fields: ListId,
        base: Option<NodeId>,
        depth: u32,
    ) -> EResult<Value> {
        let Some(Fact::Aggregate(variant)) = self.fact(file, node, 3) else {
            return Err(self.error(file, node, NOT_CONSTANT));
        };
        let v = self.cx.out.records.variants[variant as usize];
        if self.cx.out.records.adts[v.adt as usize].is_union {
            return self.union_record(file, node, variant, fields, depth);
        }
        self.construct_owned(file, node, variant)?;
        let mut values: Vec<Option<Value>> = vec![None; v.count as usize];
        let ast = &self.cx.k.files[file as usize].ast;
        for init in self.active(file, fields) {
            let Kind::FieldInit { value, .. } = ast.node(init).kind else {
                return Err(self.error(file, init, UNSUPPORTED));
            };
            let Some(Fact::Field(field)) = self.fact(file, init, 3) else {
                return Err(self.error(file, init, NOT_CONSTANT));
            };
            values[(field - v.first) as usize] = Some(self.expr(file, value, depth)?);
        }
        if let Some(base) = base {
            // It gives the fields it fills alone.
            let fields = match self.scrutinee(file, base, depth)? {
                Value::Adt(_, first) => Some(first),
                Value::Variant(_) => None,
                _ => return Err(self.error(file, base, NOT_CONSTANT)),
            };
            for (at, slot) in values.iter_mut().enumerate() {
                if slot.is_none()
                    && let Some(first) = fields
                {
                    *slot = Some(self.get(first + at as u32));
                }
            }
        }
        let values: Option<Vec<Value>> = values.into_iter().collect();
        let Some(values) = values else {
            return Err(self.error(file, node, NOT_CONSTANT));
        };
        if values.is_empty() {
            return Ok(Value::Variant(variant));
        }
        Ok(Value::Adt(variant, self.push_all(&values)))
    }

    /// A union expression `U { f: value }`: the union holding `f`.
    fn union_record(
        &self,
        file: u32,
        node: NodeId,
        variant: u32,
        fields: ListId,
        depth: u32,
    ) -> EResult<Value> {
        let ast = &self.cx.k.files[file as usize].ast;
        let first = self.cx.out.records.variants[variant as usize].first;
        let [init] = self.active(file, fields)[..] else {
            return Err(self.error(file, node, NOT_CONSTANT));
        };
        let (Kind::FieldInit { value, .. }, Some(Fact::Field(field))) =
            (ast.node(init).kind, self.fact(file, init, 3))
        else {
            return Err(self.error(file, init, NOT_CONSTANT));
        };
        let value = self.expr(file, value, depth)?;
        Ok(Value::Union(variant, field - first, self.push(value)))
    }

    /// A range expression (`..`, `a..`, `..b`, `a..b`, `..=b`, `a..=b`):
    /// its `RangeInclusive::new` call for a source-core `a..=b`, else its
    /// range aggregate record.
    pub fn range(
        &self,
        file: u32,
        node: NodeId,
        (start, end, inclusive): (Option<NodeId>, Option<NodeId>, bool),
        depth: u32,
    ) -> EResult<Value> {
        if let (Some(start), Some(end), true) = (start, end, inclusive)
            && let Some(callee) =
                self.cx
                    .facts_at(file, node)
                    .iter()
                    .find_map(|&(_, fact)| match fact {
                        Fact::Method { callee, .. } => Some(callee),
                        _ => None,
                    })
        {
            return self.call_item(file, node, callee, None, &[start, end], depth);
        }
        let Some(Fact::Aggregate(variant)) = self.fact(file, node, 3) else {
            return Err(self.error(file, node, NOT_CONSTANT));
        };
        self.construct_owned(file, node, variant)?;
        let mut values = Vec::with_capacity(2);
        if let Some(start) = start {
            values.push(self.expr(file, start, depth)?);
        }
        if let Some(end) = end {
            values.push(self.expr(file, end, depth)?);
        }
        if values.is_empty() {
            return Ok(Value::Variant(variant));
        }
        Ok(Value::Adt(variant, self.push_all(&values)))
    }

    /// `value.field`.
    pub fn project(&self, file: u32, node: NodeId, value: NodeId, depth: u32) -> EResult<Value> {
        let Some(Fact::Field(field)) = self.fact(file, node, 3) else {
            return Err(self.error(file, node, NOT_CONSTANT));
        };
        self.check_mutable_base(file, value)?;
        let base = self.place_expr(file, value, depth)?;
        let base = self.autoderef(file, node, base)?;
        if let Value::Union(variant, held, at) = base {
            return self.union_read(
                file,
                node,
                self.based_ty(file, node, value),
                (variant, held, at),
                field,
            );
        }
        self.select_field(file, node, field, base).map(|(v, _)| v)
    }

    /// Field `field` of `base`, and its position among the fields.
    fn select_field(
        &self,
        file: u32,
        node: NodeId,
        field: u32,
        base: Value,
    ) -> EResult<(Value, u64)> {
        Ok(match base {
            Value::Tuple(first, len) if field < len => (self.get(first + field), u64::from(field)),
            Value::Adt(variant, first) => {
                let v = self.cx.out.records.variants[variant as usize];
                if !(v.first..v.first + v.count).contains(&field) {
                    return Err(self.error(file, node, NOT_CONSTANT));
                }
                (
                    self.get(first + field - v.first),
                    u64::from(field - v.first),
                )
            }
            Value::Vacant => (base, u64::from(field)),
            _ => return Err(self.error(file, node, NOT_CONSTANT)),
        })
    }

    /// `value[index]` with a constant index.
    pub fn element(
        &self,
        file: u32,
        node: NodeId,
        value: NodeId,
        index: NodeId,
        depth: u32,
    ) -> EResult<Value> {
        self.check_mutable_base(file, value)?;
        let base = self.place_expr(file, value, depth)?;
        let base = self.autoderef(file, node, base)?;
        match self.select_element(file, node, base, index, depth)? {
            (Value::Vacant, _) => Err(self.error(file, node, super::constframe::INDEXED)),
            (value, _) => Ok(value),
        }
    }

    /// The element of `base` that index expression `index` selects, and
    /// its position.
    fn select_element(
        &self,
        file: u32,
        node: NodeId,
        base: Value,
        index: NodeId,
        depth: u32,
    ) -> EResult<(Value, u64)> {
        let Value::Int(at, _) = self.expr(file, index, depth)? else {
            return Err(self.error(file, index, NOT_CONSTANT));
        };
        if let Value::Str(start, len) = base {
            if at >= u128::from(len) {
                return Err(self.error(file, node, OUT_OF_BOUNDS));
            }
            let b = self.arena.borrow().bytes[(u64::from(start) + at as u64) as usize];
            return Ok((Value::Int(u128::from(b), IntTy::U8), at as u64));
        }
        let (first, len, repeat) = match base {
            Value::Array(first, len) => (first, u64::from(len), false),
            Value::Repeat(element, count) => (element, count, true),
            Value::Vacant => return Err(self.error(file, node, super::constframe::INDEXED)),
            _ => return Err(self.error(file, node, NOT_CONSTANT)),
        };
        if at >= u128::from(len) {
            return Err(self.error(file, node, OUT_OF_BOUNDS));
        }
        let value = if repeat {
            self.get(first)
        } else {
            self.get(first + at as u32)
        };
        Ok((value, at as u64))
    }

    /// A borrowed place's value, and the storage it selects from when
    /// that storage has identity: a (non-`mut`) static, or the referent
    /// of a reference, with the positions of the fields and elements
    /// selected from it (the constants view's allocations).
    pub fn place_origin(
        &self,
        file: u32,
        node: NodeId,
        depth: u32,
    ) -> EResult<(Value, Option<Origin>)> {
        let ast = &self.cx.k.files[file as usize].ast;
        match ast.node(node).kind {
            Kind::Group(inner) => self.place_origin(file, inner, depth),
            Kind::Field { value, .. } => {
                let Some(Fact::Field(field)) = self.fact(file, node, 3) else {
                    return Err(self.error(file, node, NOT_CONSTANT));
                };
                self.check_mutable_base(file, value)?;
                let (base, origin) = self.base_origin(file, node, value, depth)?;
                if let Value::Union(variant, held, at) = base {
                    return Ok((
                        self.union_read(
                            file,
                            node,
                            self.based_ty(file, node, value),
                            (variant, held, at),
                            field,
                        )?,
                        None,
                    ));
                }
                let (v, at) = self.select_field(file, node, field, base)?;
                Ok((v, origin.map(|o| o.select(at))))
            }
            Kind::Index { value, index } => {
                self.check_mutable_base(file, value)?;
                let (base, origin) = self.base_origin(file, node, value, depth)?;
                let (v, at) = self.select_element(file, node, base, index, depth)?;
                Ok((v, origin.map(|o| o.select(at))))
            }
            Kind::Unary {
                op: UnOp::Deref,
                operand,
            } => match self.expr(file, operand, depth)? {
                Value::Ref(at) => Ok((self.get(at), Some(self.referent(at)))),
                Value::Mut(p) => Ok((
                    self.load(file, node, p, self.here(self.node_ty(file, node)))?,
                    None,
                )),
                _ => Err(self.error(file, node, NOT_CONSTANT)),
            },
            Kind::Name | Kind::Path { .. } | Kind::Qualified { .. } => {
                let v = self.path(file, node, depth)?;
                let origin = self
                    .cx
                    .reference(file, node, Ns::Value)
                    .filter(|&def| self.cx.k.defs[def as usize].kind == DefKind::Static)
                    .map(|def| Origin {
                        root: Root::Static(def),
                        path: Vec::new(),
                    });
                Ok((v, origin))
            }
            _ => Ok((self.expr(file, node, depth)?, None)),
        }
    }

    /// The base a field or index expression at `node` selects from, with
    /// its storage: below the references the node dereferences
    /// automatically, the last one's referent.
    fn base_origin(
        &self,
        file: u32,
        node: NodeId,
        value: NodeId,
        depth: u32,
    ) -> EResult<(Value, Option<Origin>)> {
        let (mut base, mut origin) = self.place_origin(file, value, depth)?;
        let Some(Fact::AutoDeref(count)) = self.fact(file, node, 6) else {
            return Ok((base, origin));
        };
        for _ in 0..count {
            match base {
                Value::Ref(at) => {
                    origin = Some(self.referent(at));
                    base = self.get(at);
                }
                Value::Mut(_) => {
                    origin = None;
                    base = self.load_plain(file, node, base)?;
                }
                _ => return Err(self.error(file, node, NOT_CONSTANT)),
            }
        }
        Ok((base, origin))
    }

    /// The storage of the referent at arena index `at`.
    fn referent(&self, at: u32) -> Origin {
        self.arena
            .borrow()
            .places
            .get(&at)
            .cloned()
            .unwrap_or(Origin {
                root: Root::Referent(at),
                path: Vec::new(),
            })
    }

    /// The value a field or index expression at `node` selects from:
    /// `base` below the references the node dereferences automatically.
    fn autoderef(&self, file: u32, node: NodeId, mut base: Value) -> EResult<Value> {
        let Some(Fact::AutoDeref(count)) = self.fact(file, node, 6) else {
            return Ok(base);
        };
        for _ in 0..count {
            base = self.load_plain(file, node, base)?;
        }
        Ok(base)
    }

    /// The referent of a shared borrow of `operand`, an explicit one or
    /// a method receiver's.
    pub(super) fn borrowed_operand(&self, file: u32, operand: NodeId, depth: u32) -> EResult<u32> {
        // A reference to a `static mut`, or to a part of one through its
        // raw address, is not a read (the reference denies it as an
        // edition 2024 reference to a mutable static, which this
        // evaluator leaves open).
        let promoted = self.promoted_operand(file, operand)?;
        let (v, origin) = match promoted.map_or_else(
            || self.place_origin(file, operand, depth),
            |v| Ok((v, None)),
        ) {
            Err(super::discr::Stop::Fail(error))
                if matches!(
                    error.message,
                    super::discr::MUTABLE_STATIC
                        | super::discr::MUTABLE_PROJECTION
                        | super::constframe::EXEC_MUTABLE_STATIC
                ) =>
            {
                return Err(self.error(file, operand, NOT_CONSTANT));
            }
            v => v?,
        };
        let at = self.push(v);
        if let Some(origin) = origin {
            self.arena.borrow_mut().places.insert(at, origin);
        }
        Ok(at)
    }

    /// A place expression's value for a borrow or a projection, which
    /// moves nothing out of its storage.
    pub fn place_expr(&self, file: u32, node: NodeId, depth: u32) -> EResult<Value> {
        let ast = &self.cx.k.files[file as usize].ast;
        match ast.node(node).kind {
            Kind::Group(inner) => self.place_expr(file, inner, depth),
            Kind::Field { value, .. } => self.project(file, node, value, depth),
            Kind::Index { value, index } => self.element(file, node, value, index, depth),
            Kind::Unary {
                op: UnOp::Deref,
                operand,
            } => self.deref(file, node, operand, depth),
            Kind::Name | Kind::Path { .. } | Kind::Qualified { .. } => self.path(file, node, depth),
            _ => self.expr(file, node, depth),
        }
    }

    /// Value `v` of place expression `node` as an operand, which takes it
    /// out of its place.
    pub fn taken(&self, file: u32, node: NodeId, v: Value) -> EResult<Value> {
        if matches!(v, Value::Vacant) {
            return self.vacant(file, node, super::constframe::UNINITIALIZED);
        }
        let copied = (self.cx.out.records).is_copy(&self.cx.out.types, self.node_ty(file, node));
        if !copied {
            self.check_move(file, node)?;
            if self.cx.k.no_core {
                self.vacate(file, node)?;
            }
        }
        Ok(v)
    }

    /// Whether place expression `node` is a field path of a bound local,
    /// whose storage is its own.
    pub(super) fn names_local(&self, file: u32, mut node: NodeId) -> bool {
        let ast = &self.cx.k.files[file as usize].ast;
        loop {
            node = match ast.node(node).kind {
                Kind::Group(inner) => inner,
                Kind::Field { value, .. }
                    if !matches!(self.fact(file, node, 6), Some(Fact::AutoDeref(_))) =>
                {
                    value
                }
                Kind::Name | Kind::Path { .. } => {
                    let def = self.cx.reference(file, node, Ns::Value);
                    return def.is_some_and(|def| self.local_slot(def).is_some());
                }
                _ => return false,
            }
        }
    }

    /// Empties the local or field `node` names, whose non-`Copy` value an
    /// expression took: a source core's evaluation finds the next read
    /// itself. A generic body's own types are left to its ownership check.
    fn vacate(&self, file: u32, node: NodeId) -> EResult<()> {
        if self.names_local(file, node)
            && !self.cx.out.types.has_params(self.node_ty(file, node))
            && let Some(place) = self.place(file, node, 0)?
        {
            self.write(place.slot, Value::Vacant);
        }
        Ok(())
    }

    /// Fails when the place expression at `node`, used by value, moves a
    /// non-`Copy` value out of borrowed or static storage (fixtures
    /// `references/reject-move-shared`, `references/reject-static-cache-move`).
    fn check_move(&self, file: u32, node: NodeId) -> EResult<()> {
        let ast = &self.cx.k.files[file as usize].ast;
        let mut at = node;
        loop {
            match ast.node(at).kind {
                Kind::Group(inner) => at = inner,
                Kind::Unary {
                    op: UnOp::Deref, ..
                } => return Err(self.error(file, node, MOVE_BORROWED)),
                Kind::Field { value, .. } | Kind::Index { value, .. } => {
                    if matches!(self.fact(file, at, 6), Some(Fact::AutoDeref(_))) {
                        return Err(self.error(file, node, MOVE_BORROWED));
                    }
                    at = value;
                }
                Kind::Name | Kind::Path { .. } => {
                    let def = self.cx.reference(file, at, Ns::Value);
                    let Some(def) = def else { return Ok(()) };
                    if self.cx.k.defs[def as usize].kind != DefKind::Static {
                        return Ok(());
                    }
                    // A direct read moves the static's own value; an
                    // imported static's storage is its provider's, the
                    // move reported at the read.
                    if at == node && !self.cx.k.imported.contains(def) {
                        let dep = super::discr::Dep::Def(def);
                        return Err(super::discr::Stop::Fail(
                            self.cx.dep_error(dep, MOVE_STATIC),
                        ));
                    }
                    return Err(self.error(file, node, MOVE_BORROWED));
                }
                _ => return Ok(()),
            }
        }
    }

    /// `*value` of a reference.
    pub fn deref(&self, file: u32, node: NodeId, operand: NodeId, depth: u32) -> EResult<Value> {
        match self.expr(file, operand, depth)? {
            Value::Ref(at) => match self.slice_ptr_cell(at) {
                Some(cell) => Ok(self.get(cell)),
                None => Err(self.error(file, node, OUT_OF_BOUNDS)),
            },
            Value::Mut(p) => self.load(file, node, p, self.here(self.node_ty(file, node))),
            _ => Err(self.error(file, node, NOT_CONSTANT)),
        }
    }
}

/// Whether a constant of type `t` reaches, through its tuples, arrays and
/// references, a reference to an unsized value other than a slice or
/// `str` (rustc's `UnsizedPattern`: a `&S<[u8]>` constant cannot be a
/// pattern; unsizing unsized struct tails).
pub fn unsized_referent(cx: &super::Cx<'_>, t: ty::TyId) -> bool {
    let types = &cx.out.types;
    match types.kind(t) {
        TyKind::Tuple(list) => types.list(list).iter().any(|&e| unsized_referent(cx, e)),
        TyKind::Array { elem, .. } | TyKind::Slice(elem) => unsized_referent(cx, elem),
        TyKind::Reference { referent, .. } => {
            let slice = referent == ty::STR || matches!(types.kind(referent), TyKind::Slice(_));
            !slice && !types.is_sized(referent) || unsized_referent(cx, referent)
        }
        _ => false,
    }
}

/// Whether a value of `t` is laid out alike whatever the parameters `t`
/// names: rustc evaluates no constant pattern (`M::<T>::N`) of another.
fn known_layout(types: &ty::Types, t: ty::TyId) -> bool {
    match types.kind(t) {
        TyKind::Tuple(list) => types.list(list).iter().all(|&e| known_layout(types, e)),
        TyKind::Array { elem, .. } => known_layout(types, elem),
        TyKind::Adt { targs, .. } => types.list(targs).iter().all(|&e| known_layout(types, e)),
        TyKind::Pointer { .. } | TyKind::Reference { .. } | TyKind::Function { .. } => true,
        _ => !types.has_params(t),
    }
}

/// Whether a constant of type `t` may be a pattern as far as its type
/// tells: scalars, `str`, pointers, tuples, arrays, slices and references
/// of them, and aggregates deriving `PartialEq`.
pub fn structural(cx: &super::Cx<'_>, t: ty::TyId) -> bool {
    let types = &cx.out.types;
    match types.kind(t) {
        TyKind::Tuple(list) => types.list(list).iter().all(|&e| structural(cx, e)),
        TyKind::Array { elem, .. } | TyKind::Slice(elem) => structural(cx, elem),
        TyKind::Reference { referent, .. } => structural(cx, referent),
        TyKind::Adt { def, targs, .. } => {
            let records = &cx.out.records;
            let derived = records
                .of_def
                .get(&def)
                .is_some_and(|&a| records.adts[a as usize].derives & super::adt::PARTIAL_EQ != 0);
            derived
                && types
                    .list(targs)
                    .iter()
                    .all(|&arg| known_layout(types, arg))
        }
        // Which pointers may be patterns their value tells
        // ([`super::constpat`]).
        TyKind::Prim(_) | TyKind::Function { .. } | TyKind::Pointer { .. } => true,
        _ => false,
    }
}
