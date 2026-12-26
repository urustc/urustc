//! Pattern matching on the typer's constant machine: `if let` and
//! `match` over machine values (core's `uN::ilog2`'s `if let Some(log) =
//! self.checked_ilog2()`), on the typer's selected patterns
//! ([`super::select`]) rather than the syntax.
//!
//! A pattern matches a value as the selection describes it: a variant
//! product checks the value's variant and then its fields, a tuple or
//! array product its elements, a range the value's rank, an alternative
//! each choice in order; a binding binds a copy (`ref`: a reference to
//! one). The bindings of a matching pattern are locals of the arm's or
//! the `then` block's scope. A guard runs with them bound. A constant
//! pattern whose product is not filled in yet ([`super::constpat`], after
//! typing) compares with the constant's value part by part. A slice or
//! array pattern's rest is a view of the elements it selects; bound by
//! value it takes them out of their array ([`Eval::take_rests`]). Text
//! patterns and `ref mut` bindings are not computed here.

use super::constdrop::POINTER_COMPARE;
use super::constpat::{CEnd, TEXT_PATTERN, const_text};
use super::discr::{EResult, Eval, NOT_CONSTANT, Value};
use super::select::{Capture, FieldSel, PatKind, Range, ScalarClass};
use super::ty::TyKind;
use crate::names::{FxMap, NONE, walk};
use crate::syntax::{Ast, BinOp, Kind, ListId, NodeId};

/// The deepest pattern nesting a match walks.
const PATTERN_DEPTH: u32 = 256;
/// A match of storage without a value.
pub(super) const UNINITIALIZED_PATTERN: &str = "constant pattern requires initialized storage";

/// A matching pattern's binding: its local, pattern node and value.
struct Bound {
    def: u32,
    node: u32,
    value: Value,
    /// Whether it takes a rest's elements out of their array.
    takes: bool,
}

impl Eval<'_, '_> {
    /// `if COND { then } else { els }` where `COND` has `let` operands
    /// (`if let`, let chains): their bindings are the `then` block's.
    pub(super) fn if_let(
        &self,
        file: u32,
        cond: NodeId,
        then: NodeId,
        els: Option<NodeId>,
        depth: u32,
    ) -> EResult<Value> {
        let mark = self.scope_mark(file, cond)?;
        let holds = self.condition(file, cond, depth);
        if let Ok(true) = holds {
            let result = self.expr(file, then, depth);
            self.end_scope(mark);
            return result;
        }
        self.end_scope(mark);
        holds?;
        match els {
            Some(els) => self.expr(file, els, depth),
            None => Ok(Value::Unit),
        }
    }

    /// Whether condition `cond` holds, its `let` operands' bindings bound
    /// in the current scope (`&&` short-circuits).
    pub(super) fn condition(&self, file: u32, cond: NodeId, depth: u32) -> EResult<bool> {
        let ast = &self.cx.k.files[file as usize].ast;
        match ast.node(cond).kind {
            Kind::LetCondition { pat, value } => {
                let input = self.matched(file, (cond, value), depth)?;
                self.bind_match(file, (pat, value), input)
            }
            Kind::Group(inner) if has_let(ast, inner) => self.condition(file, inner, depth),
            Kind::Binary {
                op: BinOp::And,
                left,
                right,
            } if has_let(ast, cond) => {
                Ok(self.condition(file, left, depth)? && self.condition(file, right, depth)?)
            }
            _ => match self.expr(file, cond, depth)? {
                Value::Bool(holds) => Ok(holds),
                _ => Err(self.error(file, cond, NOT_CONSTANT)),
            },
        }
    }

    /// `match SCRUTINEE { arms }`: the first arm whose pattern matches
    /// and whose guard holds.
    pub(super) fn match_value(
        &self,
        file: u32,
        node: NodeId,
        scrutinee: NodeId,
        arms: ListId,
        depth: u32,
    ) -> EResult<Value> {
        let input = self.matched(file, (node, scrutinee), depth)?;
        let source = &self.cx.k.files[file as usize];
        let ast = &source.ast;
        for &raw in ast.list(arms) {
            let Some(arm) = walk::active(ast, &source.configured, NodeId::from_index(raw)) else {
                continue;
            };
            let Kind::Arm { pat, guard, body } = ast.node(arm).kind else {
                return Err(self.error(file, arm, NOT_CONSTANT));
            };
            self.step()?;
            let mark = self.scope_mark(file, arm)?;
            if !self.bind_match(file, (pat, scrutinee), input)? {
                continue;
            }
            if let Some(guard) = guard {
                match self.expr(file, guard, depth) {
                    Ok(Value::Bool(true)) => {}
                    Ok(Value::Bool(false)) => {
                        self.end_scope(mark);
                        continue;
                    }
                    Ok(_) => {
                        self.end_scope(mark);
                        return Err(self.error(file, guard, NOT_CONSTANT));
                    }
                    Err(stop) => {
                        self.end_scope(mark);
                        return Err(stop);
                    }
                }
            }
            let result = self.expr(file, body, depth);
            self.end_scope(mark);
            return result;
        }
        Err(self.error(file, node, NOT_CONSTANT))
    }

    /// [`Self::scrutinee`] of `value`, which `node` matches: storage that
    /// holds a value.
    pub(super) fn matched(
        &self,
        file: u32,
        (node, value): (NodeId, NodeId),
        depth: u32,
    ) -> EResult<Value> {
        let ast = &self.cx.k.files[file as usize].ast;
        match self.scrutinee(file, value, depth)? {
            Value::Vacant if matches!(ast.node(node).kind, Kind::Wildcard) => {
                self.vacant(file, value, super::constframe::UNINITIALIZED)
            }
            Value::Vacant => self.vacant_at(file, node, UNINITIALIZED_PATTERN),
            value => Ok(value),
        }
    }

    /// A scrutinee's value: a place is read without moving out of it (its
    /// bindings copy what they bind).
    pub(super) fn scrutinee(&self, file: u32, node: NodeId, depth: u32) -> EResult<Value> {
        let ast = &self.cx.k.files[file as usize].ast;
        match ast.node(node).kind {
            Kind::Group(inner) => self.scrutinee(file, inner, depth),
            Kind::Field { .. }
            | Kind::Index { .. }
            | Kind::Unary {
                op: crate::syntax::UnOp::Deref,
                ..
            } => self.place_expr(file, node, depth),
            Kind::Name | Kind::Path { .. } | Kind::Qualified { .. } => self.path(file, node, depth),
            _ => self.expr(file, node, depth),
        }
    }

    /// Matches syntax pattern `pat` against `value`, expression
    /// `source`'s; on a match its bindings are bound in the current scope.
    pub(super) fn bind_match(
        &self,
        file: u32,
        (pat, source): (NodeId, NodeId),
        value: Value,
    ) -> EResult<bool> {
        let Some(root) = self.cx.out.patterns.root(file, pat.index()) else {
            return Err(self.error(file, pat, NOT_CONSTANT));
        };
        let mut binds = Vec::new();
        if !self.matches(file, root, value, &mut binds, 0)? {
            return Ok(false);
        }
        for bound in &binds {
            let node = NodeId::from_index(bound.node);
            self.bind_local(file, node, bound.def, bound.value)?;
        }
        if binds.iter().any(|b| b.takes) && self.names_local(file, source) {
            for bound in binds.iter().filter(|b| b.takes) {
                self.take_rest(bound.value);
            }
        }
        Ok(true)
    }

    /// Empties the elements a by-value rest binding took: a later read of
    /// one is the evaluation's fault.
    fn take_rest(&self, rest: Value) {
        if let Value::Array(first, len) = rest {
            let cells = first as usize..(first + len) as usize;
            self.arena.borrow_mut().values[cells].fill(Value::Vacant);
        }
    }

    /// Elements `lo..hi` of array or slice storage `value`.
    fn rest(value: Value, lo: u32, hi: u32) -> Option<Value> {
        match value {
            Value::Array(first, len) if lo <= hi && hi <= len => {
                Some(Value::Array(first + lo, hi - lo))
            }
            Value::Str(start, len) if lo <= hi && hi <= len => {
                Some(Value::Str(start + lo, hi - lo))
            }
            Value::Repeat(..) if lo == hi => Some(Value::Array(0, 0)),
            Value::Repeat(at, len) if lo < hi && u64::from(hi) <= len => {
                Some(Value::Repeat(at, u64::from(hi - lo)))
            }
            _ => None,
        }
    }

    /// Matches element edge `sel` of array or slice storage `value`
    /// against pattern `pat`.
    fn matches_element(
        &self,
        file: u32,
        (sel, pat): (FieldSel, u32),
        value: Value,
        binds: &mut Vec<Bound>,
        depth: u32,
    ) -> EResult<bool> {
        let patterns = &self.cx.out.patterns;
        let p = patterns.pats[pat as usize];
        let fail = || Err(self.error(file, NodeId::from_index(p.node), NOT_CONSTANT));
        let Some(len) = sequence_len(value) else {
            return fail();
        };
        let len = len as u32;
        let (lo, hi) = match sel {
            FieldSel::Index(i) if i < len => (i, None),
            FieldSel::FromEnd(k, _) if k <= len => (len - k, None),
            FieldSel::Subarray(lo, hi) => (lo, Some(hi)),
            FieldSel::Subslice(lo, suffix) if suffix <= len => (lo, Some(len - suffix)),
            _ => return fail(),
        };
        let Some(hi) = hi else {
            return self.matches(file, pat, self.sequence_item(value, lo), binds, depth);
        };
        let Some(rest) = Self::rest(value, lo, hi) else {
            return fail();
        };
        let matched = self.matches(file, pat, rest, binds, depth)?;
        if let PatKind::Bind {
            capture: Capture::Value,
            ..
        } = p.kind
            && matched
            && !(self.cx.out.records).is_copy(&self.cx.out.types, p.input)
            && let Some(bound) = binds.last_mut()
        {
            bound.takes = true;
        }
        Ok(matched)
    }

    /// Whether selected pattern `at` matches `value`, collecting its
    /// bindings `(local, pattern node, value)`.
    fn matches(
        &self,
        file: u32,
        at: u32,
        value: Value,
        binds: &mut Vec<Bound>,
        depth: u32,
    ) -> EResult<bool> {
        let patterns = &self.cx.out.patterns;
        let p = patterns.pats[at as usize];
        let fail = || Err(self.error(file, NodeId::from_index(p.node), NOT_CONSTANT));
        if depth > PATTERN_DEPTH {
            return fail();
        }
        if let Some(use_at) = self.unsettled_product(at) {
            return self.matches_constant(use_at, value);
        }
        match p.kind {
            PatKind::Wildcard => Ok(true),
            PatKind::Bind {
                def, capture, sub, ..
            } => {
                if sub != NONE && !self.matches(file, sub, value, binds, depth + 1)? {
                    return Ok(false);
                }
                let bound = match capture {
                    Capture::Value => value,
                    Capture::Ref => Value::Ref(self.push(value)),
                    Capture::RefMut => return fail(),
                };
                binds.push(Bound {
                    def,
                    node: p.node,
                    value: bound,
                    takes: false,
                });
                Ok(true)
            }
            PatKind::Deref { pat, .. } => match value {
                Value::Ref(referent) => {
                    self.matches(file, pat, self.get(referent), binds, depth + 1)
                }
                _ => fail(),
            },
            // An address: only run time compares pointers.
            PatKind::Range(_)
                if matches!(self.cx.out.types.kind(p.input), TyKind::Pointer { .. }) =>
            {
                Err(self.error(file, NodeId::from_index(p.node), POINTER_COMPARE))
            }
            PatKind::Range(index) => {
                let (Some(class), Some(bits)) = (
                    ScalarClass::of(p.input, self.cx.platform()),
                    super::constpat::scalar_bits(value),
                ) else {
                    return fail();
                };
                let Some(rank) = class.rank(bits) else {
                    return fail();
                };
                let range = match self.unsettled_range(index) {
                    Some(deferred) => match self.settle_range(deferred)? {
                        Some(range) => range,
                        None => return fail(),
                    },
                    None => patterns.ranges[index as usize],
                };
                Ok(range.lo <= rank && rank <= range.hi)
            }
            PatKind::Or { first, end } => {
                for &alt in patterns.alts_of(first, end) {
                    let mark = binds.len();
                    if self.matches(file, alt, value, binds, depth + 1)? {
                        return Ok(true);
                    }
                    binds.truncate(mark);
                }
                Ok(false)
            }
            PatKind::Product {
                variant: NONE,
                first,
                end,
            } if matches!(value, Value::Array(..) | Value::Repeat(..) | Value::Str(..)) => {
                self.matches_elements(file, (first, end), value, binds, depth + 1)
            }
            PatKind::Slice {
                minimum,
                exact,
                first,
                end,
            } => match sequence_len(value) {
                Some(len) if u32::try_from(len).is_ok() => {
                    let minimum = u64::from(minimum);
                    let fits = len == minimum || !exact && len > minimum;
                    Ok(fits
                        && self.matches_elements(file, (first, end), value, binds, depth + 1)?)
                }
                _ => fail(),
            },
            PatKind::Product {
                variant,
                first,
                end,
            } => {
                let Some(parts) = self.product_parts(variant, value) else {
                    return fail();
                };
                let Some((parts_first, parts_len, field_base)) = parts else {
                    return Ok(false);
                };
                for f in patterns.fields_of(first, end) {
                    let index = match f.sel {
                        FieldSel::Tuple(i) | FieldSel::Index(i) => i,
                        FieldSel::Nominal(field) if field >= field_base => field - field_base,
                        FieldSel::FromEnd(k, _) if k <= parts_len => parts_len - k,
                        _ => return fail(),
                    };
                    if index >= parts_len {
                        return fail();
                    }
                    let item = match value {
                        Value::Repeat(..) => self.get(parts_first),
                        _ => self.get(parts_first + index),
                    };
                    if !self.matches(file, f.pat, item, binds, depth + 1)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            PatKind::Text(_) => fail(),
        }
    }

    /// Whether array or slice storage `value` matches element edges
    /// `first..end`.
    fn matches_elements(
        &self,
        file: u32,
        (first, end): (u32, u32),
        value: Value,
        binds: &mut Vec<Bound>,
        depth: u32,
    ) -> EResult<bool> {
        for f in self.cx.out.patterns.fields_of(first, end) {
            if !self.matches_element(file, (f.sel, f.pat), value, binds, depth)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Whether `value` equals the constant of product pattern use `at`,
    /// part by part, as the expanded pattern tests it.
    fn matches_constant(&self, at: u32, value: Value) -> EResult<bool> {
        let d = self.cx.pattern_consts[at as usize];
        let node = NodeId::from_index(d.node);
        let constant = match d.def {
            NONE => self.text_literal(d.file, node, crate::syntax::LitId(d.lit))?,
            def => self.constant_value(def)?,
        };
        let mut stack = vec![(value, constant)];
        while let Some((value, constant)) = stack.pop() {
            self.step()?;
            let equal = match (value, constant) {
                (Value::Ref(value), Value::Ref(constant)) => {
                    stack.push((self.get(value), self.get(constant)));
                    true
                }
                (_, Value::Address(_) | Value::Ptr | Value::Mut(_)) => {
                    return Err(self.error(d.file, node, POINTER_COMPARE));
                }
                (Value::Str(..), Value::Str(..)) if !const_text(self.cx.k) => {
                    // A named constant's pattern keeps its own place.
                    self.machine.borrow_mut().placed |= d.def != NONE;
                    return Err(self.error(d.file, node, TEXT_PATTERN));
                }
                (Value::Str(at, len), Value::Str(from, count)) => {
                    let bytes = &self.arena.borrow().bytes;
                    let text = |at: u32, len: u32| &bytes[at as usize..(at + len) as usize];
                    text(at, len) == text(from, count)
                }
                (Value::Float(value, _), Value::Float(constant, _)) => value == constant,
                (Value::Variant(value), Value::Variant(constant)) => value == constant,
                (Value::Variant(_), Value::Adt(..)) | (Value::Adt(..), Value::Variant(_)) => false,
                (Value::Adt(variant, first), Value::Adt(other, from)) => {
                    let count = self.cx.out.records.variants[variant as usize].count;
                    let same = variant == other;
                    if same {
                        let parts = (0..count).rev();
                        stack.extend(parts.map(|i| (self.get(first + i), self.get(from + i))));
                    }
                    same
                }
                _ if let (Some(value), Some(constant)) = (
                    super::constpat::scalar_bits(value),
                    super::constpat::scalar_bits(constant),
                ) =>
                {
                    value == constant
                }
                _ => {
                    let (Some(len), Some(count)) = (sequence_len(value), sequence_len(constant))
                    else {
                        return Err(self.error(d.file, node, NOT_CONSTANT));
                    };
                    // Two repeats have one pair of parts.
                    let pairs = match (value, constant) {
                        (Value::Repeat(..), Value::Repeat(..)) => len.min(1),
                        _ => len,
                    };
                    if len == count {
                        let parts = (0..pairs as u32).rev();
                        stack.extend(parts.map(|i| {
                            (
                                self.sequence_item(value, i),
                                self.sequence_item(constant, i),
                            )
                        }));
                    }
                    len == count
                }
            };
            if !equal {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// A product value's parts for a pattern of `variant`: `None` when
    /// the value is not a product the pattern reads, `Some(None)` for
    /// another variant, else `(first part, parts, the variant's first
    /// field)`.
    #[allow(clippy::type_complexity)]
    fn product_parts(&self, variant: u32, value: Value) -> Option<Option<(u32, u32, u32)>> {
        let adts = &self.cx.out.records;
        if variant != NONE {
            let (v, first) = match value {
                Value::Variant(v) => (v, NONE),
                Value::Adt(v, first) => (v, first),
                _ => return None,
            };
            if v != variant {
                return Some(None);
            }
            let record = adts.variants[v as usize];
            return Some(Some((
                first,
                if first == NONE { 0 } else { record.count },
                record.first,
            )));
        }
        Some(Some(match value {
            Value::Unit => (NONE, 0, 0),
            Value::Tuple(first, len) | Value::Array(first, len) => (first, len, 0),
            Value::Repeat(at, count) => (at, u32::try_from(count).ok()?, 0),
            _ => return None,
        }))
    }

    /// The settled-later sets ([`super::constpat`]): a constant product
    /// pattern's use by its pattern, and a constant-ended range's
    /// deferred entry by its range (high bit), built once per evaluation.
    fn with_unsettled<R>(&self, f: impl FnOnce(&FxMap<u64, u32>) -> R) -> R {
        let cx = self.cx;
        let mut machine = self.machine.borrow_mut();
        let unsettled = machine.unsettled.get_or_insert_with(|| {
            let mut map: FxMap<u64, u32> = FxMap::default();
            let consts = cx.pattern_consts.iter().enumerate();
            map.extend(consts.map(|(i, d)| (u64::from(d.pat), i as u32)));
            map.extend(
                cx.pattern_ranges
                    .iter()
                    .enumerate()
                    .map(|(i, d)| (1 << 32 | u64::from(d.range), i as u32)),
            );
            map
        });
        f(unsettled)
    }

    /// The use of pattern `at` when it is a constant product pattern
    /// typing has not expanded yet.
    fn unsettled_product(&self, at: u32) -> Option<u32> {
        if self.cx.pattern_consts.is_empty() {
            return None;
        }
        self.with_unsettled(|map| map.get(&u64::from(at)).copied())
    }

    /// The deferred entry of range `index` when a constant endpoint is
    /// not settled yet.
    fn unsettled_range(&self, index: u32) -> Option<u32> {
        if self.cx.pattern_ranges.is_empty() {
            return None;
        }
        self.with_unsettled(|map| map.get(&(1 << 32 | u64::from(index))).copied())
    }

    /// Deferred range `at`'s ranks from its constant endpoints' values
    /// (as typing settles them later); `None` for an empty range.
    fn settle_range(&self, at: u32) -> EResult<Option<Range>> {
        let d = self.cx.pattern_ranges[at as usize];
        let mut ends = [0u128; 2];
        for (end, slot) in [d.lo, d.hi].into_iter().zip(ends.iter_mut()) {
            *slot = match end {
                CEnd::Rank(rank) => rank,
                CEnd::Const(def) => {
                    let value = self.constant_value(def)?;
                    match super::constpat::scalar_bits(value).and_then(|bits| d.class.rank(bits)) {
                        Some(rank) => rank,
                        None => return Err(self.error(d.file, d.node, NOT_CONSTANT)),
                    }
                }
            };
        }
        Ok(super::constpat::bounds(
            ends[0],
            ends[1],
            d.exclusive,
            d.open,
        ))
    }
    /// Element `i` of sequence `value` (`Tuple`, `Array`, `Repeat`, `Str`).
    fn sequence_item(&self, value: Value, i: u32) -> Value {
        match value {
            Value::Tuple(first, _) | Value::Array(first, _) => self.get(first + i),
            Value::Repeat(at, _) => self.get(at),
            Value::Str(start, _) => {
                let b = self.arena.borrow().bytes[(start + i) as usize];
                Value::Int(u128::from(b), crate::literal::IntTy::U8)
            }
            _ => Value::Unit,
        }
    }
}

/// The length of tuple, array, repeat or byte-string slice `value`.
fn sequence_len(value: Value) -> Option<u64> {
    match value {
        Value::Unit => Some(0),
        Value::Tuple(_, len) | Value::Array(_, len) | Value::Str(_, len) => Some(u64::from(len)),
        Value::Repeat(_, count) => Some(count),
        _ => None,
    }
}

/// Whether condition `cond` has a `let` operand (in an `&&` chain).
pub(super) fn has_let(ast: &Ast, cond: NodeId) -> bool {
    match ast.node(cond).kind {
        Kind::LetCondition { .. } => true,
        Kind::Group(inner) => has_let(ast, inner),
        Kind::Binary {
            op: BinOp::And,
            left,
            right,
        } => has_let(ast, left) || has_let(ast, right),
        _ => false,
    }
}
