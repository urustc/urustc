//! Pattern coverage (PA13): exhaustiveness, whole-arm usefulness and the
//! refutability of bindings, once every body is typed and the layouts
//! are known.
//!
//! A pattern denotes a set of input values. Sets are reduced binary
//! decision graphs over the rank bits of typed places: a node decides one
//! bit (most significant first) of a place's rank (a scalar, a string, a
//! slice length or an enum's variant), and places follow their structural
//! order (a place before its fields, fields by index), so a place no
//! pattern constrains never appears. Ranks above a place's domain belong
//! with its largest rank, so a set is decided by its domain values alone
//! and equal sets share one node. Nodes are hash-consed; union,
//! intersection and difference are memoized per query, and a pattern is
//! built above its continuation, so each operation costs the bits it
//! decides rather than the intervals a wide place has accumulated. An arm
//! is useful when its set less the earlier unguarded arms' union holds a
//! value, counting values of empty variants unless the valid input's own
//! type is directly empty; a match is exhaustive when the complement of
//! that union (searched, not built) holds no inhabited value. The witness
//! of a missing value is the least such path in rank order, rendered as
//! the partial assignment of its decided places.
//!
//! A query whose patterns all decide the input place alone (scalars,
//! unit variants and their alternatives) takes the interval fast path: a
//! sorted index of covered intervals, one lookup and insertion per arm.
//! Strings and the slices of a type whose patterns are all literals
//! ([`literals`]) are decided by their class.
//!
//! Inhabitedness decides only which values must be covered. It is seen
//! from the matching module (private fields hide empty types) and only
//! for valid places: below a dereference every variant stays possible.
//!
//! Each query charges the work it performs against [`MAX_WORK`] and
//! reports that work. The fast path counts visited pattern nodes,
//! examined covered intervals (at least one per probe) and insertions
//! with the intervals they absorb. The decision graph counts the type and
//! pattern visits of collection and construction, every interval split
//! and non-memoized operation step (each makes at most one node, so the
//! budget also bounds the graph's storage), every decision visited by a
//! value search, and the inhabitedness facts consulted for the ranks a
//! search tries. Memo hits and terminal operands are free.

mod literals;

use std::cmp::Reverse;
use std::collections::BTreeMap;

use self::literals::{Literals, Rest};
use super::select::{FieldSel, PatKind, ScalarClass};
use super::ty::{TyId, TyKind};
use super::{TResult, TypeError, Typed, UNSUPPORTED};
use crate::names::{Crate, FxMap, NONE};
use crate::syntax::{Kind, NodeId, UnOp};

/// The most operations one coverage query may perform.
pub const MAX_WORK: u64 = 1_000_000;

const WORK_LIMIT: &str = "pattern coverage exceeds its work limit";

const TRUE: u32 = 0;
const FALSE: u32 = 1;

/// One step from a place to a part of its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Step {
    /// A tuple element or an aggregate field (absolute index).
    Field(u32),
    Deref,
    /// A dynamic slice's length, decided before its elements.
    Len,
    Index(u64),
    /// A dynamic slice's element counted one-based from its end; nearer
    /// the end orders later.
    FromEnd(Reverse<u32>),
}

#[derive(Clone, Copy, Debug)]
struct Place {
    parent: u32,
    step: Step,
    ty: TyId,
    depth: u32,
    /// No dereference lies between the place and a valid root.
    valid: bool,
}

/// A decision on rank bit `bit` (0 is the most significant) of `place`:
/// `lo` is the set where the bit is clear, `hi` where it is set.
#[derive(Clone, Copy, Debug)]
struct Node {
    place: u32,
    bit: u32,
    lo: u32,
    hi: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Op {
    And,
    Or,
    Diff,
}

/// The two value searches of a query.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Search {
    /// A value of an arm's fresh set: every variant counts, since an arm
    /// that covers only values of an empty field or variant below the
    /// input stays reachable (fixtures `empty-arms/`; rustc's
    /// `empty_arms_are_unreachable` holds only for a directly empty root).
    Fresh,
    /// A value outside the covered set that an arm must match: empty
    /// variants at valid places may be omitted.
    Missing,
}

impl Search {
    /// Whether the search walks the complement of its node's set.
    fn outside(self) -> bool {
        self == Search::Missing
    }
}

/// One query's decision graphs.
struct Graph<'a> {
    k: &'a Crate,
    t: &'a Typed,
    module: u32,
    places: Vec<Place>,
    place_of: FxMap<(u32, Step), u32>,
    nodes: Vec<Node>,
    unique: FxMap<(u32, u32, u32, u32), u32>,
    memo: FxMap<(Op, u32, u32), u32>,
    /// Whether a search finds a value in the set (for [`Search::Missing`],
    /// the complement) of a node that begins its place's decisions.
    nonempty: FxMap<(u32, Search), bool>,
    /// Per canonical slice type, the lengths at which a tested start
    /// position and a tested end position select the same element.
    aliases: FxMap<TyId, Vec<u64>>,
    /// The query's distinct observed strings in byte order; rank
    /// `texts.len()` is every other string.
    texts: Vec<u32>,
    /// The slice types whose patterns are all literals, decided by class.
    literals: FxMap<TyId, Literals>,
    /// Whether the patterns' positions, strings and literals are known.
    collected: bool,
    work: u64,
}

/// The slice patterns of one type.
#[derive(Default)]
struct Slices {
    /// The start and end positions that constrain an element.
    starts: Vec<u32>,
    ends: Vec<u32>,
    /// The spans of the literals' elements and their greatest length.
    literals: Vec<(u32, u32)>,
    longest: u32,
    /// Whether some pattern is no literal.
    general: bool,
}

/// A missing value: the decided places and their ranks.
type Witness = Vec<(u32, u128)>;

impl<'a> Graph<'a> {
    fn new(k: &'a Crate, t: &'a Typed, module: u32, root: TyId, valid: bool) -> Self {
        let mut g = Graph {
            k,
            t,
            module,
            places: Vec::new(),
            place_of: FxMap::default(),
            nodes: vec![
                Node {
                    place: NONE,
                    bit: 0,
                    lo: TRUE,
                    hi: TRUE,
                };
                2
            ],
            unique: FxMap::default(),
            memo: FxMap::default(),
            nonempty: FxMap::default(),
            aliases: FxMap::default(),
            texts: Vec::new(),
            literals: FxMap::default(),
            collected: false,
            work: 0,
        };
        g.places.push(Place {
            parent: NONE,
            step: Step::Deref,
            ty: root,
            depth: 0,
            valid,
        });
        g
    }

    /// Charges `n` operations against the query's budget. Every decision
    /// node is made under a charge, so the budget bounds the graph too.
    fn charge(&mut self, n: u64) -> Result<(), ()> {
        self.work += n;
        if self.work > MAX_WORK {
            Err(())
        } else {
            Ok(())
        }
    }

    fn place(&mut self, parent: u32, step: Step, ty: TyId) -> u32 {
        if let Some(&p) = self.place_of.get(&(parent, step)) {
            return p;
        }
        let up = self.places[parent as usize];
        let id = self.places.len() as u32;
        self.places.push(Place {
            parent,
            step,
            ty,
            depth: up.depth + 1,
            valid: up.valid && step != Step::Deref,
        });
        self.place_of.insert((parent, step), id);
        id
    }

    /// The structural order of two places: a place precedes its parts,
    /// and parts follow their steps' order.
    fn cmp_places(&self, mut a: u32, mut b: u32) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        if a == b {
            return Ordering::Equal;
        }
        let (pa, pb) = (self.places[a as usize], self.places[b as usize]);
        let mut da = pa.depth;
        let mut db = pb.depth;
        let mut lifted_a = false;
        let mut lifted_b = false;
        let mut last_a = a;
        let mut last_b = b;
        while da > db {
            last_a = a;
            a = self.places[a as usize].parent;
            da -= 1;
            lifted_a = true;
        }
        while db > da {
            last_b = b;
            b = self.places[b as usize].parent;
            db -= 1;
            lifted_b = true;
        }
        if a == b {
            // One is a part of the other.
            return if lifted_a {
                Ordering::Greater
            } else {
                debug_assert!(lifted_b);
                Ordering::Less
            };
        }
        let _ = (last_a, last_b);
        loop {
            let (na, nb) = (self.places[a as usize], self.places[b as usize]);
            if na.parent == nb.parent {
                return na.step.cmp(&nb.step);
            }
            a = na.parent;
            b = nb.parent;
        }
    }

    /// Collects the query's alias lengths, observed strings and literal
    /// slices from its patterns, one visit per pattern node. Wildcards and
    /// unconstrained captures add no positions.
    fn collect(&mut self, roots: impl Iterator<Item = u32>) -> Result<(), ()> {
        if std::mem::replace(&mut self.collected, true) {
            return Ok(());
        }
        let pats = &self.t.patterns;
        let mut slices: FxMap<TyId, Slices> = FxMap::default();
        let mut stack: Vec<u32> = roots.collect();
        let mut visits = 0u64;
        while let Some(at) = stack.pop() {
            visits += 1;
            let p = pats.pats[at as usize];
            match p.kind {
                PatKind::Wildcard | PatKind::Range(_) => {}
                PatKind::Text(text) => self.texts.push(text),
                PatKind::Bind { sub, .. } => {
                    if sub != NONE {
                        stack.push(sub);
                    }
                }
                PatKind::Deref { pat, .. } => stack.push(pat),
                PatKind::Product { first, end, .. } => {
                    stack.extend(pats.fields_of(first, end).iter().map(|f| f.pat));
                }
                PatKind::Slice {
                    exact, first, end, ..
                } => {
                    let entry = slices.entry(p.input).or_default();
                    let fields = pats.fields_of(first, end);
                    if exact && literals::is_literal(pats, fields) {
                        visits += fields.len() as u64;
                        entry.literals.push((first, end));
                        entry.longest = entry.longest.max(end - first);
                        continue;
                    }
                    entry.general = true;
                    for f in fields {
                        stack.push(f.pat);
                        if !constrains(self.t, f.pat) {
                            continue;
                        }
                        match f.sel {
                            FieldSel::Index(i) => entry.starts.push(i),
                            FieldSel::FromEnd(j, _) => entry.ends.push(j),
                            _ => {}
                        }
                    }
                }
                PatKind::Or { first, end } => stack.extend_from_slice(pats.alts_of(first, end)),
            }
        }
        self.charge(visits)?;
        let texts = &self.t.patterns;
        self.texts
            .sort_by(|&a, &b| texts.text(a).cmp(texts.text(b)));
        self.texts.dedup_by(|a, b| texts.text(*a) == texts.text(*b));
        let mut slices: Vec<_> = slices.into_iter().collect();
        slices.sort_unstable_by_key(|e| e.0);
        for (ty, found) in slices {
            if !found.general {
                let literals = Literals::new(&self.t.patterns, found.literals);
                self.literals.insert(ty, literals);
                continue;
            }
            let (mut starts, mut ends) = (found.starts, found.ends);
            starts.extend(0..found.longest);
            starts.sort_unstable();
            starts.dedup();
            ends.sort_unstable();
            ends.dedup();
            self.charge((starts.len() * ends.len()) as u64)?;
            let mut lengths: Vec<u64> = starts
                .iter()
                .flat_map(|&i| ends.iter().map(move |&j| u64::from(i) + u64::from(j)))
                .collect();
            lengths.sort_unstable();
            lengths.dedup();
            self.aliases.insert(ty, lengths);
        }
        Ok(())
    }

    /// Whether a place's patterns decide it alone: a scalar, an enum, a
    /// string or a slice of a literals' type.
    fn decides(&self, place: u32) -> bool {
        self.decides_ty(self.places[place as usize].ty)
    }

    /// The referent the input's references reach and their count, when
    /// that referent is decided alone; else the input itself.
    fn decided_referent(&mut self) -> (u32, u32) {
        let mut ty = self.places[0].ty;
        let mut chain = Vec::new();
        while let TyKind::Reference { referent, .. } = self.t.types.kind(ty) {
            chain.push(referent);
            ty = referent;
        }
        if chain.is_empty() || !self.decides_ty(ty) {
            return (0, 0);
        }
        let mut place = 0;
        for &referent in &chain {
            place = self.place(place, Step::Deref, referent);
        }
        (place, chain.len() as u32)
    }

    /// Whether values of `ty` are decided by one rank: scalars, raw
    /// pointers, enums, strings and the slices of a literals' type.
    fn decides_ty(&self, ty: TyId) -> bool {
        ScalarClass::of(ty).is_some()
            || self.is_address(ty)
            || ty == super::ty::STR
            || self.literals.contains_key(&ty)
            || self
                .t
                .adts
                .of_ty(&self.t.types, ty)
                .is_some_and(|adt| self.t.adts.adts[adt as usize].is_enum)
    }

    /// Whether `ty` is a raw pointer, whose patterns are opaque: each
    /// address pattern covers a rank of its own, so an equal one after it
    /// is still reachable, and only a wildcard covers the rest.
    fn is_address(&self, ty: TyId) -> bool {
        matches!(self.t.types.kind(ty), TyKind::Pointer { .. })
    }

    /// The coverage ranks of range `r`, pattern `pat`'s, at `place`.
    fn pattern_ranks(&self, place: u32, pat: u32, r: u32) -> (u128, u128) {
        match self.is_address(self.places[place as usize].ty) {
            true => (u128::from(pat) + 1, u128::from(pat) + 1),
            false => self.range_ranks(place, self.t.patterns.ranges[r as usize]),
        }
    }

    /// The rank of a text value among the observed strings.
    fn text_rank(&self, text: u32) -> u128 {
        let pats = &self.t.patterns;
        let bytes = pats.text(text);
        self.texts
            .binary_search_by(|&t| pats.text(t).cmp(bytes))
            .unwrap_or(self.texts.len()) as u128
    }

    /// Whether a decided place is a pointer-sized integer (and signed).
    /// The Reference and rustc give `usize` and `isize` no observable
    /// bounds, so their coverage ranks add a value past each bound that
    /// only a range omitting that bound covers (`0..`, `..=0`); `usize`'s
    /// least value stays observable. A slice length has no such values.
    fn pointer_sized(&self, place: u32) -> Option<bool> {
        let p = self.places[place as usize];
        if p.step == Step::Len {
            return None;
        }
        match super::ty::as_int(p.ty)? {
            crate::literal::IntTy::Usize => Some(false),
            crate::literal::IntTy::Isize => Some(true),
            _ => None,
        }
    }

    /// The coverage ranks of a range at `place`.
    fn range_ranks(&self, place: u32, r: super::select::Range) -> (u128, u128) {
        match self.pointer_sized(place) {
            None => (r.lo, r.hi),
            Some(signed) => {
                let shift = u128::from(signed);
                let lo = if r.open.0 && signed { 0 } else { r.lo + shift };
                let hi = if r.open.1 {
                    self.domain(place)
                } else {
                    r.hi + shift
                };
                (lo, hi)
            }
        }
    }

    /// The largest rank of a decided place.
    fn domain(&self, place: u32) -> u128 {
        let ty = self.places[place as usize].ty;
        if ty == super::ty::STR {
            return self.texts.len() as u128;
        }
        if let Some(literals) = self.literals.get(&ty) {
            return literals.other();
        }
        if let Some(signed) = self.pointer_sized(place) {
            return u128::from(u64::MAX) + 1 + u128::from(signed);
        }
        if let Some(class) = ScalarClass::of(ty) {
            return class.nan_rank().unwrap_or_else(|| class.max_rank());
        }
        if let Some(hidden) = self.hidden_rank(ty) {
            return hidden;
        }
        if self.is_address(ty) {
            return u128::from(u32::MAX) + 1;
        }
        match self.t.adts.of_ty(&self.t.types, ty) {
            Some(adt) => u128::from(self.t.adts.adts[adt as usize].count.max(1) - 1),
            None => 0,
        }
    }

    /// The rank past the variants of another crate's `#[non_exhaustive]`
    /// enum (PA28's atomic `Ordering`, a source graph's), which stands for
    /// the variants that crate may add: only a wildcard covers it, and its
    /// witness is `_`.
    fn hidden_rank(&self, ty: TyId) -> Option<u128> {
        let TyKind::Adt { def, .. } = self.t.types.kind(ty) else {
            return None;
        };
        let adt = &self.t.adts.adts[self.t.adts.of_ty(&self.t.types, ty)? as usize];
        let krate = |module: u32| self.k.modules.get(module as usize).map(|m| m.krate);
        let other = match adt.non_exhaustive {
            true => krate(adt.module) != krate(self.module),
            false => def != NONE && def == self.k.library.atomic_ordering,
        };
        (other && adt.is_enum).then_some(u128::from(adt.count))
    }

    /// The rank bits of a decided place.
    fn width(&self, place: u32) -> u32 {
        128 - self.domain(place).leading_zeros()
    }

    /// The reduced, shared node deciding bit `bit` of `place`.
    fn mk(&mut self, place: u32, bit: u32, lo: u32, hi: u32) -> u32 {
        if lo == hi {
            return lo;
        }
        let key = (place, bit, lo, hi);
        if let Some(&n) = self.unique.get(&key) {
            return n;
        }
        let id = self.nodes.len() as u32;
        self.nodes.push(Node { place, bit, lo, hi });
        self.unique.insert(key, id);
        id
    }

    /// The set of values whose `place` rank lies in `lo..=hi` and whose
    /// other places satisfy `inner`. Ranks above the domain belong with
    /// its largest rank, so every set is decided by its domain values
    /// alone and equal sets share one node. Each split charges 1 (at
    /// most two per rank bit).
    fn interval(&mut self, place: u32, lo: u128, hi: u128, inner: u32) -> Result<u32, BuildError> {
        let w = self.width(place);
        let last = if w == 128 {
            u128::MAX
        } else {
            (1u128 << w) - 1
        };
        let hi = if hi >= self.domain(place) { last } else { hi };
        let set = self.split(place, (0, 0, last), (lo, hi), inner);
        self.charge(0).map_err(|()| BuildError::Work)?;
        Ok(set)
    }

    /// The interval restricted to the ranks `base..=last` below `bit`.
    fn split(
        &mut self,
        place: u32,
        (bit, base, last): (u32, u128, u128),
        (lo, hi): (u128, u128),
        inner: u32,
    ) -> u32 {
        if hi < base || lo > last {
            return FALSE;
        }
        if lo <= base && last <= hi {
            return inner;
        }
        self.work += 1;
        let mid = base + (last - base) / 2 + 1;
        let l = self.split(place, (bit + 1, base, mid - 1), (lo, hi), inner);
        let h = self.split(place, (bit + 1, mid, last), (lo, hi), inner);
        self.mk(place, bit, l, h)
    }

    /// The result of `op` without a decision, if the operands give it.
    fn settled(&self, op: Op, a: u32, b: u32) -> Option<u32> {
        let r = match (op, a, b) {
            (Op::And, FALSE, _) | (Op::And, _, FALSE) => FALSE,
            (Op::And, TRUE, x) | (Op::And, x, TRUE) => x,
            (Op::Or, TRUE, _) | (Op::Or, _, TRUE) => TRUE,
            (Op::Or, FALSE, x) | (Op::Or, x, FALSE) => x,
            (Op::Diff, FALSE, _) | (Op::Diff, _, TRUE) => FALSE,
            (Op::Diff, x, FALSE) => x,
            (Op::Diff, x, y) if x == y => FALSE,
            (_, x, y) if x == y => x,
            _ => return self.memo.get(&(op, a, b)).copied(),
        };
        Some(r)
    }

    /// The first decision of `a` and `b`: the earlier place, then the
    /// more significant bit.
    fn top(&self, a: u32, b: u32) -> (u32, u32) {
        let (na, nb) = (self.nodes[a as usize], self.nodes[b as usize]);
        if a <= FALSE {
            return (nb.place, nb.bit);
        }
        if b <= FALSE {
            return (na.place, na.bit);
        }
        let order = self
            .cmp_places(na.place, nb.place)
            .then(na.bit.cmp(&nb.bit));
        if order.is_le() {
            (na.place, na.bit)
        } else {
            (nb.place, nb.bit)
        }
    }

    /// The branches of `n` at decision `v`.
    fn branches(&self, n: u32, (place, bit): (u32, u32)) -> (u32, u32) {
        let node = self.nodes[n as usize];
        if n > FALSE && node.place == place && node.bit == bit {
            (node.lo, node.hi)
        } else {
            (n, n)
        }
    }

    /// `a op b`, memoized. The recursion over decisions uses an explicit
    /// stack: a path decides every rank bit of its places, which can be
    /// far deeper than the places themselves.
    fn apply(&mut self, op: Op, a: u32, b: u32) -> Result<u32, ()> {
        enum Frame {
            Enter(u32, u32),
            Join(u32, u32, (u32, u32)),
        }
        let mut frames = vec![Frame::Enter(a, b)];
        let mut done: Vec<u32> = Vec::new();
        while let Some(frame) = frames.pop() {
            match frame {
                Frame::Enter(a, b) => {
                    if let Some(r) = self.settled(op, a, b) {
                        done.push(r);
                        continue;
                    }
                    self.charge(1)?;
                    let v = self.top(a, b);
                    let (a0, a1) = self.branches(a, v);
                    let (b0, b1) = self.branches(b, v);
                    frames.push(Frame::Join(a, b, v));
                    frames.push(Frame::Enter(a1, b1));
                    frames.push(Frame::Enter(a0, b0));
                }
                Frame::Join(a, b, (place, bit)) => {
                    let h = done.pop().expect("a high branch result");
                    let l = done.pop().expect("a low branch result");
                    let r = self.mk(place, bit, l, h);
                    self.memo.insert((op, a, b), r);
                    done.push(r);
                }
            }
        }
        Ok(done.pop().expect("an operation result"))
    }

    /// The step and type of a field edge from `place` toward field
    /// pattern `fpat`.
    fn field_step(&self, place: u32, sel: FieldSel, fpat: u32) -> Option<(Step, TyId)> {
        let ty = self.places[place as usize].ty;
        let types = &self.t.types;
        Some(match (sel, types.kind(ty)) {
            (FieldSel::Tuple(at), TyKind::Tuple(list)) => {
                (Step::Field(at), types.list(list)[at as usize])
            }
            // A generic aggregate's field has its instance type (PA18);
            // an aggregate over parameters has no instance record, and its
            // field pattern's input is the substituted field type.
            (FieldSel::Nominal(field), _) => {
                let template = self.t.adts.fields[field as usize].ty;
                let field_ty = match types.has_params(template) {
                    true => self
                        .t
                        .adts
                        .field_in(types, ty, field)
                        .unwrap_or(self.t.patterns.pats[fpat as usize].input),
                    false => template,
                };
                (Step::Field(field), field_ty)
            }
            (FieldSel::Index(at), TyKind::Array { elem, .. }) => (Step::Index(u64::from(at)), elem),
            (FieldSel::Subarray(..), _) => return None,
            _ => return None,
        })
    }

    /// The values that pattern `pat` accepts at `place` and `inner`
    /// accepts at the places after it. Each decision is made once, above
    /// its continuation, so a product costs its fields' decisions rather
    /// than a conjunction of copies.
    fn build(&mut self, pat: u32, place: u32, inner: u32) -> Result<u32, BuildError> {
        self.charge(1).map_err(|()| BuildError::Work)?;
        let p = self.t.patterns.pats[pat as usize];
        Ok(match p.kind {
            PatKind::Wildcard => inner,
            PatKind::Bind { sub, .. } if sub == NONE => inner,
            PatKind::Bind { sub, .. } => self.build(sub, place, inner)?,
            PatKind::Range(r) => {
                let (lo, hi) = self.pattern_ranks(place, pat, r);
                self.interval(place, lo, hi, inner)?
            }
            PatKind::Deref { pat, .. } => {
                let ty = match self.t.types.kind(self.places[place as usize].ty) {
                    TyKind::Reference { referent, .. } => referent,
                    _ => return Err(BuildError::Unsupported(p.node)),
                };
                let below = self.place(place, Step::Deref, ty);
                self.build(pat, below, inner)?
            }
            PatKind::Product {
                variant,
                first,
                end,
            } => {
                let mut fields: Vec<(Step, TyId, u32)> = Vec::new();
                for f in self.t.patterns.fields_of(first, end) {
                    match self.field_step(place, f.sel, f.pat) {
                        Some((step, ty)) => fields.push((step, ty, f.pat)),
                        None if matches!(f.sel, FieldSel::Subarray(..)) => {}
                        None => return Err(BuildError::Unsupported(p.node)),
                    }
                }
                fields.sort_by_key(|f| f.0);
                let mut acc = self.fold(place, &fields, inner)?;
                if variant != NONE {
                    let v = self.t.adts.variants[variant as usize];
                    let a = self.t.adts.adts[v.adt as usize];
                    if a.is_enum {
                        let rank = u128::from(variant - a.first);
                        acc = self.interval(place, rank, rank, acc)?;
                    }
                }
                acc
            }
            PatKind::Or { first, end } => {
                let mut acc = FALSE;
                for at in first..end {
                    let alt = self.t.patterns.alts[at as usize];
                    let a = self.build(alt, place, inner)?;
                    acc = self.apply(Op::Or, acc, a).map_err(|()| BuildError::Work)?;
                }
                acc
            }
            PatKind::Text(text) => {
                let rank = self.text_rank(text);
                self.interval(place, rank, rank, inner)?
            }
            PatKind::Slice {
                minimum,
                exact,
                first,
                end,
            } => self.slice(place, (minimum, exact), (first, end), (p.node, inner))?,
        })
    }

    /// The conjunction of the field patterns `steps` (sorted by step) at
    /// the parts of `place`, above `inner`: the last field is decided
    /// first, each earlier one above it. A repeated step (an end position
    /// that selects a tested start index at an alias length) joins the
    /// conjunction instead.
    fn fold(
        &mut self,
        place: u32,
        steps: &[(Step, TyId, u32)],
        inner: u32,
    ) -> Result<u32, BuildError> {
        let mut acc = inner;
        for (at, &(step, ty, fpat)) in steps.iter().enumerate().rev() {
            let fplace = self.place(place, step, ty);
            if steps.get(at + 1).is_some_and(|next| next.0 == step) {
                let f = self.build(fpat, fplace, TRUE)?;
                acc = self.apply(Op::And, f, acc).map_err(|()| BuildError::Work)?;
            } else {
                acc = self.build(fpat, fplace, acc)?;
            }
        }
        Ok(acc)
    }

    /// The value set of a dynamic slice pattern above `inner`: a decision
    /// on the length whose alias lengths map end positions onto start
    /// indices, while the lengths between them share independent
    /// start/end positions.
    fn slice(
        &mut self,
        place: u32,
        (minimum, exact): (u32, bool),
        (first, end): (u32, u32),
        (node, inner): (u32, u32),
    ) -> Result<u32, BuildError> {
        let ty = self.places[place as usize].ty;
        let TyKind::Slice(elem) = self.t.types.kind(ty) else {
            return Err(BuildError::Unsupported(node));
        };
        if let Some(literals) = self.literals.get(&ty) {
            let rank = literals.rank(&self.t.patterns, (first, end));
            return self.interval(place, rank, rank, inner);
        }
        let len = self.place(place, Step::Len, super::ty::USIZE);
        let lo = u128::from(minimum);
        let hi = if exact { lo } else { u128::from(u64::MAX) };
        // The alias lengths within the pattern's lengths: a sorted range
        // of the type's list, found without scanning it.
        let aliases = self.aliases.get(&ty).map_or(&[][..], Vec::as_slice);
        let start = aliases.partition_point(|&a| u128::from(a) < lo);
        let count = aliases[start..].partition_point(|&a| u128::from(a) <= hi);
        let fields = self.t.patterns.fields_of(first, end).to_vec();
        let independent = self.elements(place, elem, &fields, (None, inner))?;
        // Disjoint length intervals: the gaps share the independent
        // positions, each alias length has its own.
        let mut set = FALSE;
        let mut at = lo;
        for index in start..start + count {
            let a = self.aliases[&ty][index];
            let a128 = u128::from(a);
            if a128 > at {
                let gap = self.interval(len, at, a128 - 1, independent)?;
                set = self
                    .apply(Op::Or, set, gap)
                    .map_err(|()| BuildError::Work)?;
            }
            let aliased = self.elements(place, elem, &fields, (Some(a), inner))?;
            let piece = self.interval(len, a128, a128, aliased)?;
            set = self
                .apply(Op::Or, set, piece)
                .map_err(|()| BuildError::Work)?;
            at = a128 + 1;
        }
        if at <= hi {
            let rest = self.interval(len, at, hi, independent)?;
            set = self
                .apply(Op::Or, set, rest)
                .map_err(|()| BuildError::Work)?;
        }
        Ok(set)
    }

    /// The conjunction of a slice pattern's element patterns above
    /// `inner`: at an alias `length`, an end position selects its start
    /// index.
    fn elements(
        &mut self,
        place: u32,
        elem: TyId,
        fields: &[super::select::PField],
        (length, inner): (Option<u64>, u32),
    ) -> Result<u32, BuildError> {
        let mut steps: Vec<(Step, TyId, u32)> = fields
            .iter()
            .filter_map(|f| {
                let step = match (f.sel, length) {
                    (FieldSel::Index(i), _) => Step::Index(u64::from(i)),
                    (FieldSel::FromEnd(j, _), Some(len)) => Step::Index(len - u64::from(j)),
                    (FieldSel::FromEnd(j, _), None) => Step::FromEnd(Reverse(j)),
                    _ => return None,
                };
                Some((step, elem, f.pat))
            })
            .collect();
        steps.sort_by_key(|s| s.0);
        self.fold(place, &steps, inner)
    }

    /// Whether a value of `ty` may exist at a place of this validity.
    fn inhabited(&self, ty: TyId, valid: bool) -> bool {
        !valid || self.t.inhabited_from(self.k, self.module, ty)
    }

    /// Whether variant `v` (absolute) may hold a value at a place; counts
    /// the field facts consulted in `facts`. `args` are a template
    /// variant's aggregate arguments: a partially generic place has no
    /// instance record (`ControlFlow<B, Infallible>::Continue` is
    /// impossible, core's `from_residual`).
    fn variant_possible(&self, v: u32, valid: bool, args: &[TyId], facts: &mut u64) -> bool {
        if !valid {
            return true;
        }
        if args.is_empty() {
            return self.t.adts.variant_fields(v).iter().all(|f| {
                *facts += 1;
                self.t.inhabited_from(self.k, self.module, f.ty)
            });
        }
        let mut bound = args.to_vec();
        let mut frames = vec![(0, args.len())];
        self.t.adts.variant_fields(v).iter().all(|f| {
            *facts += 1;
            self.generic_inhabited(f.ty, &mut bound, &mut frames, facts)
        })
    }

    /// Whether `ty`, naming the parameters bound by the innermost of
    /// `frames` (spans of `args`, each naming the next outer one's), may
    /// hold a value: rustc's inhabitedness of the substituted type, an
    /// outer parameter being inhabited. Past a depth or work bound the
    /// type is taken to be inhabited (an arm stays required).
    fn generic_inhabited(
        &self,
        ty: TyId,
        args: &mut Vec<TyId>,
        frames: &mut Vec<(usize, usize)>,
        facts: &mut u64,
    ) -> bool {
        let types = &self.t.types;
        if !types.has_params(ty) {
            return self.t.inhabited_from(self.k, self.module, ty);
        }
        *facts += 1;
        if frames.len() > 64 || *facts > 1 << 16 {
            return true;
        }
        match types.kind(ty) {
            TyKind::Param { index, .. } => {
                // Past the outermost frame a parameter is the matching
                // body's own, inhabited; the aggregates holding it are
                // still walked (std's `map_result` matches a `Result<T,
                // PoisonError<T>>` whose `PoisonError` has a `!` field
                // under `panic = "abort"` with its `Ok` arm alone).
                let Some(frame) = frames.pop() else {
                    return true;
                };
                let inhabited = index as usize >= frame.1
                    || self.generic_inhabited(args[frame.0 + index as usize], args, frames, facts);
                frames.push(frame);
                inhabited
            }
            TyKind::Tuple(list) => types
                .list(list)
                .iter()
                .all(|&t| self.generic_inhabited(t, args, frames, facts)),
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => len_lo == 0 && len_hi == 0 || self.generic_inhabited(elem, args, frames, facts),
            TyKind::Adt { def, targs, .. } => {
                let adts = &self.t.adts;
                let Some(&adt) = adts.of_def.get(&def) else {
                    return true;
                };
                let a = adts.adts[adt as usize];
                let start = args.len();
                args.extend_from_slice(types.list(targs));
                frames.push((start, args.len() - start));
                let inhabited = (a.first..a.first + a.count).any(|v| {
                    adts.variant_fields(v).iter().all(|f| {
                        (!a.is_enum && !self.k.accessible(f.access, self.module))
                            || self.generic_inhabited(f.ty, args, frames, facts)
                    })
                });
                frames.pop();
                args.truncate(start);
                inhabited
            }
            _ => true,
        }
    }

    /// The possible rank of `place` in `lo..=hi`, if any; counts the type
    /// facts consulted in `facts`. Only an impossible variant, which has a
    /// field, moves the scan on, so the facts bound it.
    fn possible_rank(&self, place: u32, (lo, hi): (u128, u128), facts: &mut u64) -> Option<u128> {
        let p = self.places[place as usize];
        match self.t.adts.template_of_ty(&self.t.types, p.ty) {
            Some(adt) => {
                let a = self.t.adts.adts[adt as usize];
                if !a.is_enum {
                    return Some(lo);
                }
                let hidden = self.hidden_rank(p.ty);
                // A generic instance's variants have its field types
                // (`G<u8, Void>::Err` is impossible).
                let types = &self.t.types;
                let instance = types
                    .find_erased(p.ty)
                    .and_then(|e| self.t.adts.inst_of.get(&e));
                let (first, args) = match (instance, types.kind(p.ty)) {
                    (Some(&record), _) => (self.t.adts.adts[record as usize].first, &[][..]),
                    (None, TyKind::Adt { targs, .. }) => (a.first, types.list(targs)),
                    (None, _) => (a.first, &[][..]),
                };
                (lo..=hi).find(|&r| {
                    Some(r) == hidden
                        || self.variant_possible(first + r as u32, p.valid, args, facts)
                })
            }
            None => Some(lo),
        }
    }

    /// The exits of the bit decisions of `node`'s place, low branches
    /// first: the decided bits (`value` under `mask`) and the set of the
    /// later places that follows them. Charges each decision visited.
    fn exits(&mut self, node: u32) -> Result<Vec<(u128, u128, u32)>, ()> {
        let mut out = Vec::new();
        self.exits_into(node, &mut out)?;
        Ok(out)
    }

    /// [`Self::exits`], appended to `out`.
    fn exits_into(&mut self, node: u32, out: &mut Vec<(u128, u128, u32)>) -> Result<(), ()> {
        let place = self.nodes[node as usize].place;
        let w = self.width(place);
        let mut stack = vec![(node, 0u128, 0u128)];
        let mut visits = 0;
        while let Some((n, value, mask)) = stack.pop() {
            visits += 1;
            let d = self.nodes[n as usize];
            if n <= FALSE || d.place != place {
                out.push((value, mask, n));
                continue;
            }
            let bit = 1u128 << (w - 1 - d.bit);
            stack.push((d.hi, value | bit, mask | bit));
            stack.push((d.lo, value, mask | bit));
        }
        self.charge(visits)
    }

    /// The least domain rank of `place` whose bits under `mask` equal
    /// `value` and that `search` counts; charges the type facts the scan
    /// consults. A fresh search counts every rank and consults none.
    fn first_rank(
        &mut self,
        place: u32,
        (value, mask): (u128, u128),
        search: Search,
    ) -> Result<Option<u128>, ()> {
        if search == Search::Fresh {
            return Ok((value <= self.domain(place)).then_some(value));
        }
        let mut facts = 0;
        let found = self.scan_ranks(place, value, mask, &mut facts);
        self.charge(facts)?;
        Ok(found)
    }

    /// [`Self::first_rank`]'s scan, counting the facts in `facts`.
    fn scan_ranks(&self, place: u32, value: u128, mask: u128, facts: &mut u64) -> Option<u128> {
        let max = self.domain(place);
        let mut rank = value;
        loop {
            if rank > max {
                return None;
            }
            if self.possible_rank(place, (rank, rank), facts).is_some() {
                return Some(rank);
            }
            // The next rank with the same decided bits.
            rank = ((rank | mask).checked_add(1)? & !mask) | value;
        }
    }

    /// Whether `search` finds a value for `node` without walking it: a
    /// terminal or a memoized node.
    fn known_value(&self, node: u32, search: Search) -> Option<bool> {
        let (full, empty) = if search.outside() {
            (FALSE, TRUE)
        } else {
            (TRUE, FALSE)
        };
        if node == full {
            Some(true)
        } else if node == empty {
            Some(false)
        } else {
            self.nonempty.get(&(node, search)).copied()
        }
    }

    /// Whether `search` finds a value in the set of `node`, which begins
    /// its place's decisions, or for [`Search::Missing`] in its complement
    /// (searched without building it). The search is depth-first over each
    /// node's exits in order, with an explicit stack: a path decides every
    /// constrained place of the input, which can be far more places than
    /// the call stack holds frames (a 50,000-field tuple).
    fn has_value(&mut self, node: u32, search: Search) -> Result<bool, ()> {
        if let Some(known) = self.known_value(node, search) {
            return Ok(known);
        }
        let empty = if search.outside() { TRUE } else { FALSE };
        // Per searched node: the node, where its exits start in `exits`
        // and the next exit to try. The frames' exits share one stack.
        let mut exits = Vec::new();
        self.exits_into(node, &mut exits)?;
        let mut frames = vec![(node, 0usize, 0usize)];
        let mut found = false;
        while let Some(&mut (at, start, ref mut next)) = frames.last_mut() {
            let place = self.nodes[at as usize].place;
            let mut descend = None;
            // A child found nonempty settles its parent; otherwise the
            // parent tries its next exit.
            while !found && let Some(&(value, mask, child)) = exits.get(start + *next) {
                *next += 1;
                if child == empty || self.first_rank(place, (value, mask), search)?.is_none() {
                    continue;
                }
                match self.known_value(child, search) {
                    Some(known) => found = known,
                    None => {
                        descend = Some(child);
                        break;
                    }
                }
            }
            if let Some(child) = descend {
                let start = exits.len();
                self.exits_into(child, &mut exits)?;
                frames.push((child, start, 0));
                continue;
            }
            frames.pop();
            exits.truncate(start);
            self.nonempty.insert((at, search), found);
        }
        Ok(found)
    }

    /// The first value `search` finds for `node` in rank order: at each
    /// decided place, the least rank it counts with a nonempty rest.
    fn witness(&mut self, mut node: u32, search: Search) -> Result<Option<Witness>, ()> {
        if !self.has_value(node, search)? {
            return Ok(None);
        }
        let (full, empty) = if search.outside() {
            (FALSE, TRUE)
        } else {
            (TRUE, FALSE)
        };
        let mut out = Vec::new();
        while node != full {
            let place = self.nodes[node as usize].place;
            if (self.literals).contains_key(&self.places[place as usize].ty) {
                let rests = self.class_rests(node, search)?;
                node = self.least_slice(place, &rests, &mut out);
                continue;
            }
            let mut next: Option<(u128, u32)> = None;
            for (value, mask, child) in self.exits(node)? {
                if child == empty {
                    continue;
                }
                let Some(rank) = self.first_rank(place, (value, mask), search)? else {
                    continue;
                };
                if next.is_some_and(|(best, _)| best <= rank) {
                    continue;
                }
                if self.has_value(child, search)? {
                    next = Some((rank, child));
                }
            }
            let (rank, child) = next.expect("a nonempty node has a nonempty exit");
            out.push((place, rank));
            node = child;
        }
        Ok(Some(out))
    }

    /// `$`, `$.0`, `$.*`, `$[N]`, `$.name` for a place.
    fn place_text(&self, place: u32, out: &mut String) {
        let p = self.places[place as usize];
        if p.parent == NONE {
            out.push('$');
            return;
        }
        self.place_text(p.parent, out);
        match p.step {
            Step::Deref => out.push_str(".*"),
            Step::Len => out.push_str(".len"),
            Step::Index(at) => {
                out.push('[');
                out.push_str(&at.to_string());
                out.push(']');
            }
            Step::FromEnd(Reverse(at)) => {
                out.push_str("[-");
                out.push_str(&at.to_string());
                out.push(']');
            }
            Step::Field(at) => {
                out.push('.');
                let parent_ty = self.places[p.parent as usize].ty;
                match self.t.types.kind(parent_ty) {
                    TyKind::Tuple(_) => out.push_str(&at.to_string()),
                    _ => out.push_str(&self.field_name(at)),
                }
            }
        }
    }

    /// A field's name, or its index within its variant.
    fn field_name(&self, field: u32) -> String {
        let adts = &self.t.adts;
        let Some(v) = (0..adts.variants.len() as u32).find(|&v| {
            let r = adts.variants[v as usize];
            (r.first..r.first + r.count).contains(&field)
        }) else {
            return field.to_string();
        };
        let r = adts.variants[v as usize];
        let index = field - r.first;
        if r.shape != crate::syntax::Shape::Record {
            return index.to_string();
        }
        adts.field_name(field)
            .map_or_else(|| index.to_string(), str::to_owned)
    }

    fn value_text(&self, place: u32, rank: u128) -> String {
        let ty = self.places[place as usize].ty;
        if ty == super::ty::STR {
            let Some(&text) = self.texts.get(rank as usize) else {
                return "other string".to_owned();
            };
            return format!("{:?}", String::from_utf8_lossy(self.t.patterns.text(text)));
        }
        if let Some(signed) = self.pointer_sized(place) {
            let max = self.domain(place);
            let name = if signed { "isize" } else { "usize" };
            return match rank {
                0 if signed => format!("..{name}::MIN"),
                _ if rank == max => format!("{name}::MAX.."),
                _ => scalar_text(
                    ScalarClass::of(ty).expect("an integer"),
                    rank - u128::from(signed),
                ),
            };
        }
        if let Some(class) = ScalarClass::of(ty) {
            return scalar_text(class, rank);
        }
        let Some(adt) = self.t.adts.template_of_ty(&self.t.types, ty) else {
            return "_".to_owned();
        };
        if self.hidden_rank(ty) == Some(rank) {
            return "_".to_owned();
        }
        let a = self.t.adts.adts[adt as usize];
        let v = a.first + rank as u32;
        variant_text(self.k, self.t, v)
    }

    fn render(&self, w: &Witness) -> String {
        if w.is_empty() {
            return "_".to_owned();
        }
        if w.len() == 1 && w[0].0 == 0 && ScalarClass::of(self.places[0].ty).is_some() {
            return self.value_text(0, w[0].1);
        }
        let mut out = String::from("{ ");
        // An uncovered address is not named.
        let named = |&&(place, _): &&(u32, u128)| !self.is_address(self.places[place as usize].ty);
        for (at, &(place, rank)) in w.iter().filter(named).enumerate() {
            if at > 0 {
                out.push_str(", ");
            }
            self.place_text(place, &mut out);
            out.push_str(" = ");
            out.push_str(&self.value_text(place, rank));
        }
        if out.len() == 2 {
            return "_".to_owned();
        }
        out.push_str(" }");
        out
    }
}

enum BuildError {
    Work,
    Unsupported(u32),
}

/// Whether a pattern constrains its place: not a wildcard or an
/// unconstrained capture.
fn constrains(t: &Typed, mut pat: u32) -> bool {
    loop {
        match t.patterns.pats[pat as usize].kind {
            PatKind::Wildcard => return false,
            PatKind::Bind { sub, .. } if sub == NONE => return false,
            PatKind::Bind { sub, .. } => pat = sub,
            _ => return true,
        }
    }
}

/// A scalar rank as a witness value.
fn scalar_text(class: ScalarClass, rank: u128) -> String {
    let bits = class.bits(rank);
    match class {
        ScalarClass::Bool => (if bits == 1 { "true" } else { "false" }).to_owned(),
        ScalarClass::Unsigned(_) => bits.to_string(),
        ScalarClass::Signed(n) => {
            let shift = 128 - n;
            (((bits << shift) as i128) >> shift).to_string()
        }
        ScalarClass::Char => match char::from_u32(bits as u32) {
            Some(c) => format!("{c:?}"),
            None => bits.to_string(),
        },
        ScalarClass::Float(exp, _) => {
            if Some(rank) == class.nan_rank() {
                return "NaN".to_owned();
            }
            match exp {
                8 => format!("{:?}", f32::from_bits(bits as u32)),
                11 => format!("{:?}", f64::from_bits(bits as u64)),
                _ => bits.to_string(),
            }
        }
    }
}

/// `Enum::Variant` as declared.
pub fn variant_text(k: &Crate, t: &Typed, v: u32) -> String {
    let variant = t.adts.variants[v as usize];
    let a = t.adts.adts[variant.adt as usize];
    let enum_name = match t.types.kind(a.ty) {
        TyKind::Adt { def, .. } => k.names.get(k.defs[def as usize].name),
        _ => "",
    };
    // A library variant has no syntax: the reference names its enum
    // alone (PA28 probes: `{ $ = Option, $.0 = false }`, `{ $ = Ordering
    // }`).
    if a.file == NONE {
        return enum_name.to_owned();
    }
    let source = &k.files[a.file as usize];
    let variant_name = match source.ast.node(NodeId::from_index(variant.node)).kind {
        Kind::Variant(id) => {
            let text = &source.text[source.ast.variant(id).name.range()];
            text.strip_prefix("r#").unwrap_or(text)
        }
        _ => "",
    };
    format!("{enum_name}::{variant_name}")
}

/// An interval-index coverage query: every pattern decides only the root.
struct Flat {
    /// Covered intervals, disjoint and nonadjacent: `lo -> hi`.
    covered: BTreeMap<u128, u128>,
}

impl Flat {
    /// The intervals a pattern covers at the place `depth` dereferences
    /// below the input, or `false` when it decides another place. A
    /// wildcard is the whole domain.
    fn intervals(
        g: &Graph<'_>,
        pat: u32,
        depth: u32,
        (place, max): (u32, u128),
        out: &mut Vec<(u128, u128)>,
    ) -> bool {
        let t = g.t;
        let p = t.patterns.pats[pat as usize];
        match p.kind {
            PatKind::Wildcard => out.push((0, max)),
            PatKind::Bind { sub, .. } if sub == NONE => out.push((0, max)),
            PatKind::Bind { sub, .. } => {
                return Flat::intervals(g, sub, depth, (place, max), out);
            }
            PatKind::Deref { pat, .. } if depth > 0 => {
                return Flat::intervals(g, pat, depth - 1, (place, max), out);
            }
            PatKind::Or { first, end } => {
                for at in first..end {
                    let alt = t.patterns.alts[at as usize];
                    if !Flat::intervals(g, alt, depth, (place, max), out) {
                        return false;
                    }
                }
            }
            _ if depth > 0 => return false,
            PatKind::Range(r) => out.push(g.pattern_ranks(place, pat, r)),
            PatKind::Text(text) => {
                let rank = g.text_rank(text);
                out.push((rank, rank));
            }
            PatKind::Slice { first, end, .. } => match g.literals.get(&p.input) {
                Some(literals) => {
                    let rank = literals.rank(&t.patterns, (first, end));
                    out.push((rank, rank));
                }
                None => return false,
            },
            PatKind::Product {
                variant,
                first,
                end,
            } if variant != NONE && first == end => {
                let v = t.adts.variants[variant as usize];
                let a = t.adts.adts[v.adt as usize];
                let rank = u128::from(variant - a.first);
                out.push(if a.is_enum { (rank, rank) } else { (0, max) });
            }
            _ => return false,
        }
        true
    }

    /// The first uncovered and possible rank of `lo..=hi`; counts the
    /// covered intervals examined in `examined`.
    fn first_gap(
        &self,
        lo: u128,
        hi: u128,
        possible: &dyn Fn(u128, u128) -> Option<u128>,
        examined: &mut u64,
    ) -> Option<u128> {
        let mut at = lo;
        // The covered interval that may contain `at`, then those after it.
        let before = self.covered.range(..=at).next_back();
        let after = (at < hi).then(|| self.covered.range(at + 1..=hi));
        let mut iter = before.into_iter().chain(after.into_iter().flatten());
        loop {
            match iter.next() {
                Some((&clo, &chi)) => {
                    if chi < at {
                        continue;
                    }
                    *examined += 1;
                    if clo > at
                        && let Some(r) = possible(at, (clo - 1).min(hi))
                    {
                        return Some(r);
                    }
                    if chi >= hi {
                        return None;
                    }
                    at = chi + 1;
                }
                None => return possible(at, hi),
            }
        }
    }

    /// Each rank of `0..=last` as a class's rest: covered, or missing.
    fn rests(&self, last: u32) -> Vec<Rest> {
        let mut rests = vec![(FALSE, true); last as usize + 1];
        for (&lo, &hi) in &self.covered {
            rests[lo as usize..=hi as usize].fill((TRUE, false));
        }
        rests
    }

    /// Covers `lo..=hi`; returns how many other intervals it absorbs
    /// (none when one already contains it).
    fn insert(&mut self, mut lo: u128, mut hi: u128) -> u64 {
        if let Some((&plo, &phi)) = self.covered.range(..=lo).next_back()
            && phi.saturating_add(1) >= lo
        {
            if phi >= hi {
                return 0;
            }
            lo = plo;
            hi = hi.max(phi);
        }
        let mut absorbed = 0;
        loop {
            let next = self
                .covered
                .range(lo..)
                .next()
                .map(|(&l, &h)| (l, h))
                .filter(|&(l, _)| l <= hi.saturating_add(1));
            let Some((l, h)) = next else { break };
            self.covered.remove(&l);
            if l != lo {
                absorbed += 1;
            }
            hi = hi.max(h);
        }
        self.covered.insert(lo, hi);
        absorbed
    }
}

/// Checks every match and binding root of the crate, in checking order.
pub fn check_crate(k: &Crate, typed: &mut Typed) -> TResult<()> {
    let checks = std::mem::take(&mut typed.patterns.checks);
    let mut result = Ok(());
    for &check in &checks {
        let outcome = match check {
            super::select::Check::Match(m) => check_match(k, typed, m),
            super::select::Check::Binding {
                file,
                node,
                pat,
                module,
                refutable,
                init,
            } => check_binding(k, typed, (file, node, init), pat, module, refutable).map(|alone| {
                if refutable && alone {
                    typed.patterns.irrefutable_else.push(pat);
                }
            }),
        };
        if let Err(e) = outcome {
            result = Err(e);
            break;
        }
    }
    typed.patterns.checks = checks;
    result
}

/// Whether a scrutinee is a place below a dereference: explicit, a field
/// or index expression's automatic one (fixture
/// `references/root-enum-field`), or an overloaded one. An overloaded
/// index is `*Index::index(&base, i)` and an overloaded field step
/// `(*Deref::deref(&base)).f`, so their `Method` and `DerefStep` facts
/// dereference too (rustc's `is_known_valid_scrutinee`;
/// `student.tests/pa13/overloaded-index-validity.rs`).
fn deref_place(k: &Crate, t: &Typed, file: u32, mut node: NodeId) -> bool {
    let ast = &k.files[file as usize].ast;
    loop {
        match ast.node(node).kind {
            Kind::Group(inner) => node = inner,
            Kind::Unary {
                op: UnOp::Deref, ..
            } => return true,
            Kind::Field { value, .. } | Kind::Index { value, .. } => {
                let key = crate::names::node_key(file, node.index());
                let first = t.facts.partition_point(|&(at, _)| at < key);
                let derefs = t.facts[first..]
                    .iter()
                    .take_while(|&&(at, _)| at == key)
                    .any(|(_, fact)| {
                        matches!(
                            fact,
                            super::Fact::AutoDeref(_)
                                | super::Fact::Method { .. }
                                | super::Fact::DerefStep { .. }
                        )
                    });
                if derefs {
                    return true;
                }
                node = value;
            }
            _ => return false,
        }
    }
}

fn error_at(k: &Crate, file: u32, node: u32, message: String) -> TypeError {
    let offset = k.files[file as usize]
        .ast
        .node(NodeId::from_index(node))
        .span
        .lo;
    // The terminal diagnostic of the compilation owns its text.
    TypeError::new(file, offset, Box::leak(message.into_boxed_str()))
}

fn build_error(k: &Crate, file: u32, node: u32, e: BuildError) -> TypeError {
    match e {
        BuildError::Work => error_at(k, file, node, WORK_LIMIT.to_owned()),
        BuildError::Unsupported(at) => {
            let offset = k.files[file as usize]
                .ast
                .node(NodeId::from_index(at))
                .span
                .lo;
            TypeError::new(file, offset, UNSUPPORTED)
        }
    }
}

/// Whether the root type has no constructors, `!` or an enum without
/// variants, which an empty match covers even through a reference
/// (rustc's top-level exception: std's `match p._never {}` for a
/// `ref p` of a `PoisonError` under `panic = "abort"`).
fn is_empty_enum(t: &Typed, ty: TyId) -> bool {
    ty == super::ty::NEVER
        || t.adts.of_ty(&t.types, ty).is_some_and(|adt| {
            t.adts.adts[adt as usize].is_enum && t.adts.adts[adt as usize].count == 0
        })
}

fn check_match(k: &Crate, typed: &mut Typed, m: u32) -> TResult<()> {
    let rec = typed.patterns.matches[m as usize];
    let root_ty = typed.node_types[rec.file as usize][rec.scrutinee as usize];
    let valid = !deref_place(k, typed, rec.file, NodeId::from_index(rec.scrutinee));
    let arms: Vec<(u32, bool)> = (rec.first..rec.end)
        .map(|a| {
            let arm = typed.patterns.arms[a as usize];
            (arm.pat, arm.guard != NONE)
        })
        .collect();
    let empty_enum = is_empty_enum(typed, root_ty);
    let (useful, missing, work, inhabited) = {
        let t: &Typed = typed;
        let mut g = Graph::new(k, t, rec.module, root_ty, valid);
        // Only a valid, directly empty input makes its arms unreachable
        // (rustc's top-level exception). Below a dereference it needs no
        // arm, while its arms stay useful (fixture
        // `references/root-empty-wildcard`); any other empty input keeps
        // its arms useful too (fixtures `empty-arms/`).
        let reachable = !(valid && empty_enum);
        let inhabited = !empty_enum && g.inhabited(root_ty, valid);
        let (useful, missing, work) = match flat_match(&mut g, &arms, (reachable, inhabited)) {
            Some(result) => result,
            None => graph_match(g, &arms, (reachable, inhabited))
                .map_err(|e| build_error(k, rec.file, rec.node, e))?,
        };
        // The fast path's count meets the decisions' limit after the fact:
        // its index work is linear in the arms.
        if work > MAX_WORK {
            return Err(build_error(k, rec.file, rec.node, BuildError::Work));
        }
        (useful, missing, work, inhabited)
    };
    for (at, (u, alone)) in useful.into_iter().enumerate() {
        let arm = &mut typed.patterns.arms[rec.first as usize + at];
        arm.useful = u;
        arm.irrefutable = alone;
    }
    let r = &mut typed.patterns.matches[m as usize];
    r.work = work;
    r.uninhabited = !inhabited;
    if let Some(text) = missing {
        return Err(error_at(
            k,
            rec.file,
            rec.node,
            format!("non-exhaustive match; missing {text}"),
        ));
    }
    Ok(())
}

/// Each arm's usefulness and whether its pattern alone covers the input,
/// the missing witness and the work.
type MatchResult = (Vec<(bool, bool)>, Option<String>, u64);

/// The interval fast path of a match whose patterns decide only its root.
/// An arm is useful when its intervals leave a rank uncovered, and the
/// missing value is the least uncovered possible rank.
fn flat_match(
    g: &mut Graph<'_>,
    arms: &[(u32, bool)],
    (reachable, inhabited): (bool, bool),
) -> Option<MatchResult> {
    let mut ty = g.places[0].ty;
    while let TyKind::Reference { referent, .. } = g.t.types.kind(ty) {
        ty = referent;
    }
    if ty == super::ty::STR || matches!(g.t.types.kind(ty), TyKind::Slice(_)) {
        g.collect(arms.iter().map(|a| a.0)).ok()?;
    }
    let (place, depth) = g.decided_referent();
    let max = g.domain(place);
    let decides = g.decides(place);
    let mut lists = Vec::with_capacity(arms.len());
    for &(pat, _) in arms {
        let mut out = Vec::new();
        if !Flat::intervals(g, pat, depth, (place, max), &mut out) {
            return None;
        }
        if !decides && out.iter().any(|&(lo, hi)| (lo, hi) != (0, max)) {
            return None;
        }
        lists.push(out);
    }
    // The missing value's possible-rank scan counts the variant facts it
    // consults (none for scalars and strings).
    let facts = std::cell::Cell::new(0u64);
    let missing_possible = |lo: u128, hi: u128| {
        let mut n = 0;
        let rank = inhabited.then(|| g.possible_rank(place, (lo, hi), &mut n));
        facts.set(facts.get() + n);
        rank.flatten()
    };
    let arm_possible = |lo: u128, _: u128| reachable.then_some(lo);
    let mut flat = Flat {
        covered: BTreeMap::new(),
    };
    // The collection of a string query's texts, then per arm its pattern
    // nodes, the covered intervals each probe examines (at least one) and
    // each insertion with the intervals it absorbs (fixtures
    // `pattern-policies/unreachable-default`, `references/accept-deref`).
    let mut work = g.work;
    let mut useful = Vec::with_capacity(arms.len());
    for (list, &(pat, guarded)) in lists.iter().zip(arms) {
        let mut u = false;
        work += pattern_nodes(g.t, pat);
        for &(lo, hi) in list {
            let mut examined = 0;
            u |= flat
                .first_gap(lo, hi, &arm_possible, &mut examined)
                .is_some();
            work += examined.max(1);
        }
        useful.push((u, covers_domain(list, max)));
        if !guarded {
            for &(lo, hi) in list {
                work += 1 + flat.insert(lo, hi);
            }
        }
    }
    // An input no unguarded arm decides stays unconstrained, unless it is
    // itself a scalar (fixture `coverage/reject-reference-empty`).
    let scalar = depth == 0 && ScalarClass::of(ty).is_some();
    if !scalar && flat.covered.is_empty() {
        return Some((
            useful,
            inhabited.then(|| "_".to_owned()),
            work + facts.get(),
        ));
    }
    let gap = flat.first_gap(0, max, &missing_possible, &mut 0);
    let missing = gap.map(|rank| {
        if g.literals.contains_key(&g.places[place as usize].ty) {
            let rests = flat.rests(max as u32);
            let mut slice = Vec::new();
            g.least_slice(place, &rests, &mut slice);
            g.render(&slice)
        } else if decides {
            g.render(&vec![(place, rank)])
        } else {
            "_".to_owned()
        }
    });
    Some((useful, missing, work + facts.get()))
}

/// The number of pattern nodes of `pat`.
fn pattern_nodes(t: &Typed, pat: u32) -> u64 {
    let mut count = 0;
    let mut stack = vec![pat];
    while let Some(at) = stack.pop() {
        count += 1;
        match t.patterns.pats[at as usize].kind {
            PatKind::Bind { sub, .. } if sub != NONE => stack.push(sub),
            PatKind::Or { first, end } => stack.extend_from_slice(t.patterns.alts_of(first, end)),
            _ => {}
        }
    }
    count
}

/// Whether intervals cover every rank `0..=max`.
fn covers_domain(list: &[(u128, u128)], max: u128) -> bool {
    let mut sorted = list.to_vec();
    sorted.sort_unstable();
    let mut next = 0u128;
    for (lo, hi) in sorted {
        if lo > next {
            return false;
        }
        if hi >= max {
            return true;
        }
        next = next.max(hi + 1);
    }
    false
}

fn graph_match(
    mut g: Graph<'_>,
    arms: &[(u32, bool)],
    (reachable, inhabited): (bool, bool),
) -> Result<MatchResult, BuildError> {
    g.collect(arms.iter().map(|a| a.0))
        .map_err(|()| BuildError::Work)?;
    let mut covered = FALSE;
    let mut useful = Vec::with_capacity(arms.len());
    for &(pat, guarded) in arms {
        let set = g.build(pat, 0, TRUE)?;
        let fresh = g
            .apply(Op::Diff, set, covered)
            .map_err(|()| BuildError::Work)?;
        let u = reachable
            && g.has_value(fresh, Search::Fresh)
                .map_err(|()| BuildError::Work)?;
        useful.push((u, set == TRUE));
        if !guarded {
            covered = g
                .apply(Op::Or, covered, set)
                .map_err(|()| BuildError::Work)?;
        }
    }
    let missing = if inhabited {
        g.witness(covered, Search::Missing)
            .map_err(|()| BuildError::Work)?
            .map(|w| g.render(&w))
    } else {
        None
    };
    Ok((useful, missing, g.work))
}

/// A `let` or parameter pattern must cover its whole input; a
/// `let`-`else` pattern may not. Returns whether the pattern alone
/// covers the input.
fn check_binding(
    k: &Crate,
    typed: &Typed,
    (file, node, init): (u32, u32, u32),
    pat: u32,
    module: u32,
    refutable: bool,
) -> TResult<bool> {
    let input = typed.patterns.pats[pat as usize].input;
    // An initializer below a dereference keeps every variant possible
    // (fixture `references/root-binding`).
    let valid = init == NONE || !deref_place(k, typed, file, NodeId::from_index(init));
    let mut g = Graph::new(k, typed, module, input, valid);
    g.collect(std::iter::once(pat))
        .map_err(|()| build_error(k, file, node, BuildError::Work))?;
    let set = match g.build(pat, 0, TRUE) {
        Ok(set) => set,
        // A `let`-`else` outside the coverage profile is simply refutable.
        Err(_) if refutable => return Ok(false),
        Err(e) => return Err(build_error(k, file, node, e)),
    };
    if refutable {
        return Ok(set == TRUE);
    }
    if !g.inhabited(input, valid) {
        return Ok(true);
    }
    let w = g
        .witness(set, Search::Missing)
        .map_err(|()| build_error(k, file, node, BuildError::Work))?;
    if let Some(w) = w {
        let text = g.render(&w);
        // Parentheses are no pattern of their own (rustc's HIR drops
        // them; PA28 `atomic-methods/known-only-let`).
        let ast = &k.files[file as usize].ast;
        let mut at = NodeId::from_index(node);
        while let Kind::Group(inner) = ast.node(at).kind {
            at = inner;
        }
        return Err(error_at(
            k,
            file,
            at.index(),
            format!("refutable binding; missing {text}"),
        ));
    }
    Ok(true)
}
