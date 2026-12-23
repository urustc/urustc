//! Exact slices of scalar literals as coverage classes (PA13): `b"ab"`,
//! `[1, 2]`.
//!
//! When every slice pattern of one type in a query is such a literal, the
//! query decides that type's slices by one rank, as it does strings: a
//! literal's place among the distinct ones, and one more rank for every
//! other slice. A match of `n` literals then costs `log n` decisions an
//! arm, and none for their elements. Any other slice pattern of the type
//! leaves its slices decided by length and element.
//!
//! A missing value is still named by its length and elements: the least
//! slice in that order whose class misses one.

use super::super::select::{FieldSel, PField, PatKind, Patterns, Range};
use super::super::ty::{self, TyKind};
use super::{FALSE, Graph, Search, Step, Witness};
use crate::names::NONE;

/// The distinct literals of one slice type, by length, then elements.
#[derive(Debug, Default)]
pub(super) struct Literals {
    /// Each literal's element patterns: a span of [`Patterns::fields`].
    spans: Vec<(u32, u32)>,
}

/// The one value an element pattern accepts, or `None`.
fn element(pats: &Patterns, mut pat: u32) -> Option<Range> {
    loop {
        match pats.pats[pat as usize].kind {
            PatKind::Range(range) => {
                let range = pats.ranges[range as usize];
                return (range.lo == range.hi).then_some(range);
            }
            PatKind::Bind { sub, .. } if sub != NONE => pat = sub,
            _ => return None,
        }
    }
}

/// Whether the exact slice pattern of elements `fields` is a literal.
pub(super) fn is_literal(pats: &Patterns, fields: &[PField]) -> bool {
    (0u32..)
        .zip(fields)
        .all(|(at, field)| field.sel == FieldSel::Index(at) && element(pats, field.pat).is_some())
}

/// The order of two literals: by length, then elements.
fn compare(pats: &Patterns, a: (u32, u32), b: (u32, u32)) -> std::cmp::Ordering {
    let values = |(first, end): (u32, u32)| {
        let fields = pats.fields_of(first, end).iter();
        fields.map(|field| element(pats, field.pat).map(|range| range.lo))
    };
    (a.1 - a.0)
        .cmp(&(b.1 - b.0))
        .then_with(|| values(a).cmp(values(b)))
}

impl Literals {
    pub fn new(pats: &Patterns, mut spans: Vec<(u32, u32)>) -> Self {
        spans.sort_by(|&a, &b| compare(pats, a, b));
        spans.dedup_by(|a, b| compare(pats, *a, *b).is_eq());
        Self { spans }
    }

    /// The rank of every slice that is no literal.
    pub fn other(&self) -> u128 {
        self.spans.len() as u128
    }

    /// The rank of the literal of elements `span`.
    pub fn rank(&self, pats: &Patterns, span: (u32, u32)) -> u128 {
        self.spans
            .binary_search_by(|&s| compare(pats, s, span))
            .unwrap_or(self.spans.len()) as u128
    }

    fn length(&self, rank: u32) -> u64 {
        let (first, end) = self.spans[rank as usize];
        u64::from(end - first)
    }
}

/// What a class of slices leaves to the places after it: the set there,
/// and whether that set misses a value.
pub(super) type Rest = (u32, bool);

/// The classes of the slices at `place`, for [`Graph::least_slice`].
struct Classes<'a> {
    literals: &'a Literals,
    rests: &'a [Rest],
    /// The rest of a slice that is no literal.
    other: Rest,
    /// The number of ranks an element has.
    ranks: u128,
}

impl Graph<'_> {
    /// The rests of the classes at `node`'s place, in rank order.
    pub(super) fn class_rests(&mut self, node: u32, search: Search) -> Result<Vec<Rest>, ()> {
        let place = self.nodes[node as usize].place;
        let last = self.domain(place) as u32;
        let top = self.width(place) - 1;
        self.charge(u64::from(last))?;
        let mut rests = Vec::with_capacity(last as usize + 1);
        for rank in 0..=last {
            let mut at = node;
            while self.nodes[at as usize].place == place {
                let decision = self.nodes[at as usize];
                let high = rank >> (top - decision.bit) & 1 != 0;
                at = if high { decision.hi } else { decision.lo };
            }
            rests.push((at, self.has_value(at, search)?));
        }
        Ok(rests)
    }

    /// Adds to `out` the least slice at `place`, by length, then elements,
    /// whose class misses a value, `rests` those of the classes in rank
    /// order: its length and the elements that tell its class apart.
    /// Returns what the class leaves to later places.
    pub(super) fn least_slice(&mut self, place: u32, rests: &[Rest], out: &mut Witness) -> u32 {
        let ty = self.places[place as usize].ty;
        let TyKind::Slice(elem) = self.t.types.kind(ty) else {
            return FALSE;
        };
        let literals = std::mem::take(self.literals.get_mut(&ty).expect("a class place"));
        let first = self.place(place, Step::Index(0), elem);
        let c = Classes {
            literals: &literals,
            rests,
            other: rests[literals.spans.len()],
            ranks: self.domain(first).saturating_add(1),
        };
        // A literal that leaves what other slices do is one of them.
        let told: Vec<u32> = (0..literals.spans.len() as u32)
            .filter(|&rank| rests[rank as usize].0 != c.other.0)
            .collect();
        let (mut length, mut start) = (0, 0);
        let mut group = loop {
            let more = told[start..].partition_point(|&rank| literals.length(rank) == length);
            let group = &told[start..start + more];
            if c.misses(group, length) {
                break group;
            }
            start += more;
            // Only a literal's length can miss a value if others do not.
            length = match c.other.1 {
                true => length + 1,
                false => literals.length(told[start]),
            };
        };
        let len = self.place(place, Step::Len, ty::USIZE);
        out.push((len, u128::from(length)));
        for at in 0..length {
            if group.is_empty() {
                break;
            }
            let place = self.place(place, Step::Index(at), elem);
            let (rank, rest, told_apart) = self.least_element(&c, group, (at, length), place);
            if told_apart {
                out.push((place, rank));
            }
            group = rest;
        }
        let rest = group.first().map_or(c.other, |&rank| rests[rank as usize]);
        self.literals.insert(ty, literals);
        rest.0
    }

    /// The least rank of element `at` (of `length`), at `place`, that a
    /// slice of `group`'s length and earlier elements missing a value has,
    /// the literals of `group` with it, and whether the element tells
    /// classes apart.
    fn least_element<'g>(
        &self,
        c: &Classes<'_>,
        group: &'g [u32],
        (at, length): (u64, u64),
        place: u32,
    ) -> (u128, &'g [u32], bool) {
        let pats = &self.t.patterns;
        let value = |rank: u32, at: u64| {
            let field = pats.fields[(c.literals.spans[rank as usize].0 + at as u32) as usize];
            let range = element(pats, field.pat).expect("a literal's element");
            self.range_ranks(place, range).0
        };
        let first = group.partition_point(|&rank| value(rank, at) == 0);
        // Every value leaves the same literals: the element decides
        // nothing.
        let alike = first != 0
            && first as u128 * c.ranks == group.len() as u128
            && group.iter().enumerate().all(|(i, &rank)| {
                let model = group[i % first];
                value(rank, at) == (i / first) as u128
                    && c.rests[rank as usize].0 == c.rests[model as usize].0
                    && (at + 1..length).all(|at| value(rank, at) == value(model, at))
            });
        if alike {
            return (0, &group[..first], false);
        }
        let mut next = 0;
        let mut rest = group;
        while let Some(&rank) = rest.first() {
            let found = value(rank, at);
            if c.other.1 && next < found {
                break;
            }
            let count = rest.partition_point(|&rank| value(rank, at) == found);
            if c.misses(&rest[..count], length - at - 1) {
                return (found, &rest[..count], true);
            }
            next = found + 1;
            rest = &rest[count..];
        }
        (next, &[], true)
    }
}

impl Classes<'_> {
    /// Whether a slice misses a value, of those with `left` elements still
    /// to choose that the literals `group` are part of.
    fn misses(&self, group: &[u32], left: u64) -> bool {
        group.iter().any(|&rank| self.rests[rank as usize].1) || {
            // At most `group.len()` literals, however long.
            let left = u32::try_from(left).unwrap_or(u32::MAX);
            self.other.1 && (group.len() as u128) < self.ranks.saturating_pow(left)
        }
    }
}
