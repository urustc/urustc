//! Constant patterns: named constants used as patterns and range
//! endpoints.
//!
//! Selection types a constant use against its declared type and leaves
//! its range in the arena with placeholder ranks. Once every body and
//! initializer is typed, the shared constant evaluator ([`super::discr`])
//! computes each demanded constant once, in use order, and the ranges
//! receive their ranks before coverage runs.

use super::discr::{Arena, Solved, Value};
use super::select::{FieldSel, PField, Pat, PatKind, Range, ScalarClass};
use super::ty::{TyId, TyKind};
use super::{Cx, TResult, TypeError, UNSUPPORTED};
use crate::literal::FloatTy;
use crate::names::NONE;
use crate::syntax::NodeId;

const NAN: &str = "NaN is not a valid pattern value";
const EMPTY_RANGE: &str = "empty scalar pattern range";
const OPAQUE_POINTER: &str =
    "function pointers and raw pointers not derived from integers cannot be used in patterns";
const EXPANSION_LIMIT: &str = "constant pattern expansion exceeds its work limit";

/// Text patterns need a `const PartialEq` of `str` in constant evaluation.
pub(super) const TEXT_PATTERN: &str = "constant text pattern execution is not implemented";

/// The field edges one constant use may expand into.
const EXPANSION_WORK: u64 = 1_000_000;

/// A product, reference or text constant use: its body's file, its
/// pattern node, the placeholder pattern it fills, the constant and the
/// resolved input type.
#[derive(Clone, Copy, Debug)]
pub struct DeferredConst {
    pub file: u32,
    pub node: u32,
    pub pat: u32,
    /// The constant, or [`NONE`] for a text literal `lit`.
    pub def: u32,
    pub lit: u32,
    pub input: TyId,
    /// Whether the use is in a const context, which cannot compare
    /// pointers.
    pub in_const: bool,
}

/// One use's expansion: generated patterns keep the use's source.
struct Expansion<'s> {
    arena: &'s Arena,
    file: u32,
    node: u32,
    in_const: bool,
    work: u64,
    /// The aggregate types known to match structurally.
    structural: crate::names::FxMap<TyId, ()>,
    /// Whether the use tests text.
    text: bool,
}

/// A range endpoint once its type is final.
#[derive(Clone, Copy, Debug)]
pub enum CEnd {
    Rank(u128),
    /// A named constant's value.
    Const(u32),
}

/// A range with a constant endpoint: its crate range, its body's file and
/// the pattern node its errors are reported at.
#[derive(Clone, Copy, Debug)]
pub struct DeferredRange {
    pub file: u32,
    pub node: NodeId,
    pub range: u32,
    pub class: ScalarClass,
    pub lo: CEnd,
    pub hi: CEnd,
    pub exclusive: bool,
    /// Which bounds the range omits.
    pub open: (bool, bool),
}

/// The inclusive ranks of `lo..hi` (or `lo..=hi`), unless empty; `open`
/// tells which bounds the range omits.
pub fn bounds(lo: u128, hi: u128, exclusive: bool, open: (bool, bool)) -> Option<Range> {
    let hi = if exclusive { hi.checked_sub(1)? } else { hi };
    (lo <= hi).then_some(Range { lo, hi, open })
}

/// Whether constant evaluation may compare text: a source core's
/// `PartialEq` is a `const` trait.
pub(super) fn const_text(k: &crate::names::Crate) -> bool {
    k.no_core || k.imported.has_source_core()
}

/// The first use in syntax pattern `pat` of `file` that tests text, and
/// whether a literal does: rustc's const check rejects matching on `str` in
/// every constant body, taken or not (E0658).
pub(super) fn text_pattern(
    k: &crate::names::Crate,
    patterns: &super::select::Patterns,
    (file, pat): (u32, NodeId),
) -> Option<(NodeId, bool)> {
    if patterns.text_uses.is_empty() || const_text(k) {
        return None;
    }
    let ast = &k.files[file as usize].ast;
    let mut stack = vec![pat];
    let mut children = Vec::new();
    let mut named = None;
    while let Some(node) = stack.pop() {
        let key = crate::names::node_key(file, node.index());
        match patterns.text_uses.get(&key) {
            Some(true) => return Some((node, true)),
            Some(false) => {
                named.get_or_insert(node);
            }
            None => {}
        }
        children.clear();
        crate::names::walk::children(ast, node, &mut children);
        stack.extend(children.iter().rev());
    }
    named.map(|node| (node, false))
}

impl Cx<'_> {
    /// Gives every constant-backed range its ranks, in selection order.
    pub fn finish_pattern_ranges(&mut self, solved: &mut Solved) -> TResult<()> {
        let deferred = std::mem::take(&mut self.pattern_ranges);
        for d in &deferred {
            let lo = self.end_rank(solved, d, d.lo)?;
            let hi = self.end_rank(solved, d, d.hi)?;
            let Some(range) = bounds(lo, hi, d.exclusive, d.open) else {
                return Err(self.error(d.file, d.node, EMPTY_RANGE));
            };
            self.out.patterns.ranges[d.range as usize] = range;
        }
        Ok(())
    }

    fn end_rank(&mut self, solved: &mut Solved, d: &DeferredRange, end: CEnd) -> TResult<u128> {
        let def = match end {
            CEnd::Rank(rank) => return Ok(rank),
            CEnd::Const(def) => def,
        };
        let bits = match self.constant(solved, def)? {
            Value::Int(bits, _) => bits,
            Value::Bool(b) => u128::from(b),
            Value::Char(c) => u128::from(c),
            Value::Float(x, FloatTy::F32) => u128::from((x as f32).to_bits()),
            Value::Float(x, FloatTy::F64) => u128::from(x.to_bits()),
            _ => return Err(self.error(d.file, d.node, UNSUPPORTED)),
        };
        d.class
            .rank(bits)
            .ok_or_else(|| self.error(d.file, d.node, NAN))
    }
}

/// The bits of a scalar constant value.
pub(super) fn scalar_bits(value: Value) -> Option<u128> {
    Some(match value {
        Value::Int(bits, _) => bits,
        Value::Bool(b) => u128::from(b),
        Value::Char(c) => u128::from(c),
        Value::Float(x, FloatTy::F32) => u128::from((x as f32).to_bits()),
        Value::Float(x, FloatTy::F64) => u128::from(x.to_bits()),
        _ => return None,
    })
}

impl Cx<'_> {
    /// Expands every product, reference and text constant use in place, in
    /// selection order, into ordinary selected patterns: references become
    /// explicit dereferences, tuples, arrays and aggregates products (a
    /// repeat's elements share one pattern), unsized arrays exact slices
    /// and scalars singleton ranges.
    pub fn expand_pattern_constants(&mut self, solved: &mut Solved) -> TResult<()> {
        let deferred = std::mem::take(&mut self.pattern_consts);
        for d in &deferred {
            let value = if d.def == NONE {
                self.text_value(&mut solved.arena.borrow_mut(), d.file, d.lit)
            } else {
                self.constant(solved, d.def)?
            };
            let arena = solved.arena.borrow();
            let mut e = Expansion {
                arena: &arena,
                file: d.file,
                node: d.node,
                in_const: d.in_const,
                work: 0,
                structural: crate::names::FxMap::default(),
                text: false,
            };
            let kind = self.expand(&mut e, value, d.input)?;
            if e.text {
                let key = crate::names::node_key(d.file, d.node);
                self.out.patterns.text_uses.insert(key, d.def == NONE);
            }
            self.out.patterns.pats[d.pat as usize].kind = kind;
        }
        Ok(())
    }

    /// A text literal's value: a reference to its string or to its
    /// array of bytes.
    fn text_value(&self, arena: &mut Arena, file: u32, lit: u32) -> Value {
        let source = &self.k.files[file as usize];
        let (text, bytes) = match *source.ast.literal(crate::syntax::LitId(lit)) {
            crate::syntax::LitValue::Str(text) => (text, false),
            crate::syntax::LitValue::ByteStr(text) => (text, true),
            _ => unreachable!("a text literal pattern"),
        };
        let data = source.ast.text(&source.text, text);
        let value = if bytes {
            let first = arena.values.len() as u32;
            arena.values.extend(
                data.iter()
                    .map(|&b| Value::Int(u128::from(b), crate::literal::IntTy::U8)),
            );
            Value::Array(first, data.len() as u32)
        } else {
            let start = arena.bytes.len() as u32;
            arena.bytes.extend_from_slice(data);
            Value::Str(start, data.len() as u32)
        };
        arena.values.push(value);
        Value::Ref(arena.values.len() as u32 - 1)
    }

    fn expand_error(&self, e: &Expansion<'_>, message: &'static str) -> TypeError {
        self.error(e.file, NodeId::from_index(e.node), message)
    }

    /// Allocates `count` patterns of type `ty`.
    fn alloc(&mut self, e: &Expansion<'_>, count: usize, ty: TyId) -> u32 {
        let pats = &mut self.out.patterns.pats;
        let first = pats.len() as u32;
        pats.resize(
            pats.len() + count,
            Pat {
                node: e.node,
                input: ty,
                kind: PatKind::Wildcard,
            },
        );
        first
    }

    /// A product's field edges, charged before allocation, then each
    /// child's expansion in order.
    fn expand_fields(
        &mut self,
        e: &mut Expansion<'_>,
        children: &[(FieldSel, Value, TyId)],
        shared: bool,
    ) -> TResult<(u32, u32)> {
        e.work += children.len() as u64;
        if e.work > EXPANSION_WORK {
            return Err(self.expand_error(e, EXPANSION_LIMIT));
        }
        let count = if shared {
            children.len().min(1)
        } else {
            children.len()
        };
        let first_pat = match children.first() {
            Some(&(_, _, ty)) => self.alloc(e, count, ty),
            None => 0,
        };
        let fields = &mut self.out.patterns.fields;
        let first = fields.len() as u32;
        for (at, &(sel, _, _)) in children.iter().enumerate() {
            let pat = if shared {
                first_pat
            } else {
                first_pat + at as u32
            };
            fields.push(PField { sel, pat });
        }
        let end = fields.len() as u32;
        for (at, &(_, value, ty)) in children.iter().take(count).enumerate() {
            let kind = self.expand(e, value, ty)?;
            let pat = first_pat + at as u32;
            self.out.patterns.pats[pat as usize].input = ty;
            self.out.patterns.pats[pat as usize].kind = kind;
        }
        Ok((first, end))
    }

    /// The pattern of one rank (an address is its own).
    fn single_rank(&mut self, rank: u128) -> PatKind {
        let ranges = &mut self.out.patterns.ranges;
        ranges.push(Range {
            lo: rank,
            hi: rank,
            open: (false, false),
        });
        PatKind::Range(ranges.len() as u32 - 1)
    }

    /// The pattern of `value` matched against `ty`.
    fn expand(&mut self, e: &mut Expansion<'_>, value: Value, ty: TyId) -> TResult<PatKind> {
        let values = &e.arena.values;
        let kind = self.out.types.kind(ty);
        if matches!(kind, TyKind::Adt { .. }) {
            let site = (e.file, NodeId::from_index(e.node));
            self.value_structural(site, ty, &mut e.structural)?;
        }
        let at = self.out.patterns.fields.len() as u32;
        let product = |variant: u32, (first, end): (u32, u32)| PatKind::Product {
            variant,
            first,
            end,
        };
        Ok(match (kind, value) {
            (
                TyKind::Reference {
                    mutable, referent, ..
                },
                Value::Ref(at),
            ) => {
                let child = self.alloc(e, 1, referent);
                let kind = self.expand(e, values[at as usize], referent)?;
                self.out.patterns.pats[child as usize].kind = kind;
                PatKind::Deref {
                    mutable,
                    implicit: false,
                    pat: child,
                }
            }
            (TyKind::Tuple(_), Value::Unit) => product(NONE, (at, at)),
            (TyKind::Tuple(list), Value::Tuple(first, len)) => {
                let types: Vec<TyId> = self.out.types.list(list).to_vec();
                let children: Vec<_> = (0..len)
                    .map(|i| {
                        let v = values[(first + i) as usize];
                        (FieldSel::Tuple(i), v, types[i as usize])
                    })
                    .collect();
                product(NONE, self.expand_fields(e, &children, false)?)
            }
            (TyKind::Array { elem, .. } | TyKind::Slice(elem), Value::Array(first, len)) => {
                let children: Vec<_> = (0..len)
                    .map(|i| (FieldSel::Index(i), values[(first + i) as usize], elem))
                    .collect();
                let fields = self.expand_fields(e, &children, false)?;
                self.sequence(kind, len, fields)
            }
            (TyKind::Array { elem, .. } | TyKind::Slice(elem), Value::Repeat(at, count)) => {
                if count > EXPANSION_WORK {
                    return Err(self.expand_error(e, EXPANSION_LIMIT));
                }
                let element = values[at as usize];
                let children: Vec<_> = (0..count as u32)
                    .map(|i| (FieldSel::Index(i), element, elem))
                    .collect();
                let fields = self.expand_fields(e, &children, true)?;
                self.sequence(kind, count as u32, fields)
            }
            (TyKind::Array { elem, .. } | TyKind::Slice(elem), Value::Str(start, len))
                if elem == super::ty::U8 =>
            {
                if u64::from(len) > EXPANSION_WORK {
                    return Err(self.expand_error(e, EXPANSION_LIMIT));
                }
                let children: Vec<_> = e.arena.bytes[start as usize..(start + len) as usize]
                    .iter()
                    .enumerate()
                    .map(|(i, &b)| {
                        (
                            FieldSel::Index(i as u32),
                            Value::Int(u128::from(b), crate::literal::IntTy::U8),
                            elem,
                        )
                    })
                    .collect();
                let fields = self.expand_fields(e, &children, false)?;
                self.sequence(kind, len, fields)
            }
            (_, Value::Str(start, len)) if ty == super::ty::STR => {
                e.text = true;
                let bytes = &e.arena.bytes[start as usize..(start + len) as usize];
                PatKind::Text(self.out.patterns.push_text(bytes))
            }
            (TyKind::Adt { .. }, Value::Variant(v)) => product(v, (at, at)),
            (TyKind::Adt { args, targs, .. }, Value::Adt(variant, first)) => {
                let v = self.out.records.variants[variant as usize];
                // A generic aggregate's field types under the constant's
                // arguments (`K<u8>`'s `T` field is a `u8`).
                let regions: Vec<super::ty::Region> = self
                    .out
                    .types
                    .list(args)
                    .iter()
                    .map(|&raw| super::ty::Region::from_raw(raw))
                    .collect();
                let types: Vec<TyId> = self.out.types.list(targs).to_vec();
                let mut children = Vec::with_capacity(v.count as usize);
                for i in 0..v.count {
                    let field = v.first + i;
                    let mut fty = self.out.records.fields[field as usize].ty;
                    if !types.is_empty() || !regions.is_empty() {
                        let s = super::ty::Subst {
                            regions: Some(&regions),
                            types: &types,
                        };
                        fty = self.out.types.subst(fty, s);
                    }
                    // Its normal form (`NonZero<T>` stores a projection), and
                    // the base of a type restricted to a range.
                    if self.out.types.has_projections(fty) {
                        fty = self.normalize_in(fty, None);
                    }
                    while let TyKind::Pattern { base, .. } = self.out.types.kind(fty) {
                        fty = base;
                    }
                    children.push((FieldSel::Nominal(field), values[(first + i) as usize], fty));
                }
                product(variant, self.expand_fields(e, &children, false)?)
            }
            // A thin pointer made from an integer matches by its address,
            // which only run time compares.
            (TyKind::Pointer { pointee, .. }, Value::Address(at))
                if self.out.types.is_sized(pointee) =>
            {
                if e.in_const {
                    return Err(self.expand_error(e, super::constdrop::POINTER_COMPARE));
                }
                self.single_rank(u128::from(at))
            }
            (TyKind::Pointer { .. } | TyKind::Function { .. }, _) => {
                return Err(self.expand_error(e, OPAQUE_POINTER));
            }
            _ => {
                let (Some(class), Some(bits)) =
                    (ScalarClass::of(ty, self.platform()), scalar_bits(value))
                else {
                    return Err(self.expand_error(e, UNSUPPORTED));
                };
                let Some(rank) = class.rank(bits) else {
                    return Err(self.expand_error(e, NAN));
                };
                self.single_rank(rank)
            }
        })
    }

    /// An array constant's product, or an unsized one's exact slice.
    fn sequence(&self, kind: TyKind, len: u32, (first, end): (u32, u32)) -> PatKind {
        match kind {
            TyKind::Slice(_) => PatKind::Slice {
                minimum: len,
                exact: true,
                first,
                end,
            },
            _ => PatKind::Product {
                variant: NONE,
                first,
                end,
            },
        }
    }
}
