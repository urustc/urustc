//! The canonical overlap index of one body: places as a root and a chain
//! of projection steps, interned once per `(parent, step)`.
//!
//! A place's ID is its interning order. A body interns its BodyIR
//! projections in arena order, then the places its loans borrow, then the
//! places it accesses while some loan is live. Two places conflict when
//! one is a prefix of the other along steps that may be equal: distinct
//! fields, distinct constant elements and disjoint selections are
//! disjoint; a dynamic index may equal any element. A shallow access
//! (an assignment or a storage end) does not reach behind a dereference
//! of the place it accesses.

use crate::names::{FxMap, NONE};

/// A place's root.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Root {
    Local(u32),
    /// The value `vN` held in an unnamed temporary.
    Temp(u32),
    Static(u32),
}

/// One projection step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Step {
    Deref {
        mutable: bool,
    },
    /// The pointee of alloc's `Box`, which its destruction frees:
    /// another shallow access does not reach it.
    Boxed,
    TupleField(u32),
    /// The field of a nominal type, by its place among the crate's.
    NominalField(u32),
    /// A field of an aggregate with a custom destructor (whose
    /// destruction reaches every field).
    DtorField(u32),
    /// A union field: different fields of one union overlap arbitrarily
    /// (rustc's `Overlap::Arbitrary`); `dtor` as for
    /// [`Step::DtorField`].
    UnionField {
        at: u32,
        dtor: bool,
    },
    /// A constant element.
    Index(u32),
    /// A constant subarray `start..end`.
    Range(u32, u32),
    /// The element a runtime index value selects.
    Dynamic(u32),
    /// A slice element counted (one-based) from the end, selected after
    /// a length test of at least `minimum`.
    FromEnd {
        offset: u32,
        minimum: u32,
    },
    /// A slice without `prefix` leading and `suffix` trailing elements.
    Subslice {
        prefix: u32,
        suffix: u32,
    },
}

/// How much of a place an access touches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth {
    /// The place and everything reachable from it.
    Deep,
    /// The place itself, not the referents behind its references.
    Shallow,
    /// Only a slice place's length (its reference's metadata): no
    /// borrowed part of the place overlaps it.
    Length,
    /// A destruction (rustc's `AccessDepth::Drop`): it reaches a box's
    /// pointee, and nothing behind a reference, except through a field of
    /// an aggregate with a custom destructor.
    Drop,
}

/// How a storage end or destruction of a place's root reaches the place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageReach {
    /// No reference dereference or custom-destructor field seen yet: ending
    /// or dropping the root (including through `Box`) reaches the place.
    Direct,
    /// Passed through a field of a type with a custom destructor before any
    /// reference dereference: dropping the root reaches the place.
    Dtor,
    /// Passed through a reference dereference before any custom-destructor
    /// field: ending the root's storage does not touch what it points to.
    BehindDeref,
}

/// An interned place: 32 bytes.
#[derive(Clone, Copy, Debug)]
pub struct PlaceRec {
    pub root: Root,
    /// The parent place, or [`NONE`] for a root.
    pub parent: u32,
    pub step: Step,
    /// Whether the path dereferences a shared reference.
    pub shared: bool,
    /// Whether the path dereferences a raw pointer: as through a shared
    /// reference, a borrow of it is not tracked (rustc's
    /// `ignore_borrow`).
    pub raw: bool,
    /// Whether ending the root's storage reaches this place.
    pub reach: StorageReach,
    pub depth: u32,
}

#[derive(Default)]
pub struct PlaceIndex {
    pub places: Vec<PlaceRec>,
    roots: FxMap<Root, u32>,
    children: FxMap<(u32, Step), u32>,
    /// Scratch paths of a conflict test.
    left: Vec<Step>,
    right: Vec<Step>,
}

impl PlaceIndex {
    pub fn root(&mut self, root: Root) -> u32 {
        let places = &mut self.places;
        *self.roots.entry(root).or_insert_with(|| {
            places.push(PlaceRec {
                root,
                parent: NONE,
                step: Step::Index(0),
                shared: false,
                raw: false,
                reach: StorageReach::Direct,
                depth: 0,
            });
            places.len() as u32 - 1
        })
    }

    /// Root `root`'s place, when one was interned.
    pub fn known(&self, root: Root) -> Option<u32> {
        self.roots.get(&root).copied()
    }

    /// The place `step` selects in `parent`, when one was interned.
    pub fn known_child(&self, parent: u32, step: Step) -> Option<u32> {
        self.children.get(&(parent, step)).copied()
    }

    /// Whether place `below` is `at` or a part of it or of what it
    /// refers to.
    pub fn leads_to(&self, at: u32, mut below: u32) -> bool {
        let depth = self.places[at as usize].depth;
        while self.places[below as usize].depth > depth {
            below = self.places[below as usize].parent;
        }
        below == at
    }

    /// Whether place `at` is in the body's own storage: no static's, and
    /// behind no dereference.
    pub fn in_frame(&self, mut at: u32) -> bool {
        loop {
            let place = &self.places[at as usize];
            if place.parent == NONE {
                return !matches!(place.root, Root::Static(_));
            }
            if matches!(place.step, Step::Deref { .. } | Step::Boxed) {
                return false;
            }
            at = place.parent;
        }
    }

    pub fn child(&mut self, parent: u32, step: Step) -> u32 {
        let places = &mut self.places;
        *self.children.entry((parent, step)).or_insert_with(|| {
            let p = places[parent as usize];
            let reach = match p.reach {
                StorageReach::Direct => match step {
                    Step::Deref { .. } => StorageReach::BehindDeref,
                    Step::DtorField(_) | Step::UnionField { dtor: true, .. } => StorageReach::Dtor,
                    _ => StorageReach::Direct,
                },
                other => other,
            };
            places.push(PlaceRec {
                root: p.root,
                parent,
                step,
                shared: p.shared || step == Step::Deref { mutable: false },
                raw: p.raw,
                reach,
                depth: p.depth + 1,
            });
            places.len() as u32 - 1
        })
    }

    fn path(&self, mut at: u32, out: &mut Vec<Step>) {
        out.clear();
        while self.places[at as usize].parent != NONE {
            out.push(self.places[at as usize].step);
            at = self.places[at as usize].parent;
        }
        out.reverse();
    }

    /// Whether an access to `access` at `depth` may touch the borrowed
    /// place `loan`.
    pub fn conflicts(&mut self, loan: u32, access: u32, depth: Depth) -> bool {
        if loan == access {
            return true;
        }
        if self.places[loan as usize].root != self.places[access as usize].root {
            return false;
        }
        let (mut left, mut right) = (
            std::mem::take(&mut self.left),
            std::mem::take(&mut self.right),
        );
        self.path(loan, &mut left);
        self.path(access, &mut right);
        let common = left.len().min(right.len());
        let mut result = true;
        for at in 0..common {
            if let (Step::UnionField { at: x, .. }, Step::UnionField { at: y, .. }) =
                (left[at], right[at])
                && x != y
            {
                // Different fields of one union: the places overlap
                // whatever follows (`u.s.x` and `u.t.y`).
                self.left = left;
                self.right = right;
                return true;
            }
            if disjoint(left[at], right[at]) {
                result = false;
                break;
            }
        }
        // A loan below the access: a shallow access stops at a deref, a
        // length access touches none of the place's elements (rustc's
        // `ArtificialField::ArrayLength`).
        if result && left.len() > right.len() {
            result = match depth {
                Depth::Deep => true,
                Depth::Shallow => !left[right.len()..]
                    .iter()
                    .any(|s| matches!(s, Step::Deref { .. } | Step::Boxed)),
                Depth::Length => false,
                Depth::Drop => left[right.len()..]
                    .iter()
                    .find_map(|s| match s {
                        Step::Deref { .. } => Some(false),
                        Step::DtorField(_) | Step::UnionField { dtor: true, .. } => Some(true),
                        _ => None,
                    })
                    .unwrap_or(true),
            };
        }
        self.left = left;
        self.right = right;
        result
    }
}

/// Whether two steps from one base select disjoint places.
fn disjoint(a: Step, b: Step) -> bool {
    use Step::*;
    match (a, b) {
        (TupleField(x), TupleField(y))
        | (NominalField(x), NominalField(y))
        | (DtorField(x), DtorField(y)) => x != y,
        (Index(x), Index(y)) => x != y,
        (Index(i), Range(lo, hi)) | (Range(lo, hi), Index(i)) => i < lo || i >= hi,
        (Range(a0, a1), Range(b0, b1)) => a1 <= b0 || b1 <= a0,
        // Slice pattern selections (rustc's `place_projection_conflict`):
        // the length is at least the larger minimum, so an element from
        // the end lies at or after `minimum - offset`.
        (FromEnd { offset: x, .. }, FromEnd { offset: y, .. }) => x != y,
        (Index(i), FromEnd { offset, minimum }) | (FromEnd { offset, minimum }, Index(i)) => {
            i < minimum.saturating_sub(offset)
        }
        (Index(i), Subslice { prefix, .. }) | (Subslice { prefix, .. }, Index(i)) => i < prefix,
        (FromEnd { offset, .. }, Subslice { suffix, .. })
        | (Subslice { suffix, .. }, FromEnd { offset, .. }) => offset <= suffix,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::{Depth, PlaceIndex, PlaceRec, Root, Step, StorageReach};

    #[test]
    fn storage_reach_tracks_derefs_and_destructors() {
        assert!(std::mem::size_of::<PlaceRec>() <= 32);
        let mut ix = PlaceIndex::default();
        let t = ix.root(Root::Temp(0));
        assert_eq!(ix.places[t as usize].reach, StorageReach::Direct);
        let deref = ix.child(t, Step::Deref { mutable: true });
        let field_under_deref = ix.child(deref, Step::NominalField(0));
        assert_eq!(ix.places[deref as usize].reach, StorageReach::BehindDeref);
        assert_eq!(
            ix.places[field_under_deref as usize].reach,
            StorageReach::BehindDeref
        );
        let boxed = ix.child(t, Step::Boxed);
        assert_eq!(ix.places[boxed as usize].reach, StorageReach::Direct);
        let deref_in_box = ix.child(boxed, Step::Deref { mutable: true });
        assert_eq!(
            ix.places[deref_in_box as usize].reach,
            StorageReach::BehindDeref
        );
        let dtor_field = ix.child(t, Step::DtorField(0));
        let deref_in_dtor = ix.child(dtor_field, Step::Deref { mutable: true });
        assert_eq!(ix.places[dtor_field as usize].reach, StorageReach::Dtor);
        assert_eq!(ix.places[deref_in_dtor as usize].reach, StorageReach::Dtor);
    }

    #[test]
    fn fields_are_disjoint_and_shallow_access_stops_at_a_deref() {
        let mut ix = PlaceIndex::default();
        let x = ix.root(Root::Local(0));
        let a = ix.child(x, Step::TupleField(0));
        let b = ix.child(x, Step::TupleField(1));
        assert!(!ix.conflicts(a, b, Depth::Deep));
        assert!(ix.conflicts(a, x, Depth::Deep));
        assert!(ix.conflicts(x, a, Depth::Shallow));
        let d = ix.child(x, Step::Deref { mutable: true });
        let owned = ix.child(x, Step::Boxed);
        assert!(!ix.conflicts(owned, x, Depth::Shallow));
        assert!(ix.conflicts(owned, x, Depth::Drop));
        assert!(!ix.conflicts(d, x, Depth::Drop));
        assert!(ix.conflicts(d, x, Depth::Deep));
        assert!(!ix.conflicts(d, x, Depth::Shallow));
        let i = ix.child(x, Step::Dynamic(3));
        let k = ix.child(x, Step::Index(1));
        assert!(ix.conflicts(i, k, Depth::Deep));
        assert_eq!(ix.places.len(), 7);
    }

    #[test]
    fn slice_selections_follow_their_minimum_lengths() {
        let mut ix = PlaceIndex::default();
        let s = ix.root(Root::Local(0));
        let first = ix.child(s, Step::Index(0));
        let second = ix.child(s, Step::Index(1));
        let last = ix.child(
            s,
            Step::FromEnd {
                offset: 1,
                minimum: 2,
            },
        );
        let rest = ix.child(
            s,
            Step::Subslice {
                prefix: 1,
                suffix: 1,
            },
        );
        // `[a, .., b]`: the last element is at index 1 or later.
        assert!(!ix.conflicts(first, last, Depth::Deep));
        assert!(ix.conflicts(second, last, Depth::Deep));
        assert!(!ix.conflicts(first, rest, Depth::Deep));
        assert!(ix.conflicts(second, rest, Depth::Deep));
        assert!(!ix.conflicts(last, rest, Depth::Deep));
        // A length read overlaps no element loan, but a loan of the
        // whole slice.
        assert!(!ix.conflicts(first, s, Depth::Length));
        assert!(ix.conflicts(s, s, Depth::Length));
    }
}
