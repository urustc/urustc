//! Array move paths: an array's children are runs of its elements, a
//! pattern's element or the run its rest binding moves out (`let [a,
//! rest @ .., z] = array`). A move out of a run may overlap other moves
//! (an element's, another run's on another path), so the runs are split
//! where any child begins or ends and each piece is a path of its own;
//! no element of a run is enumerated.

use super::{LResult, Op, Part, Path, Planner, Sel, Want};
use crate::bodies::Place;
use crate::names::{FxMap, NONE};
use crate::types::ty::{TyId, TyKind};

/// The first element, whose type and identity every element has.
pub(super) const ELEMENT: Sel = Sel::Elements(0, 1);

/// A body's path keys: root and selections.
pub(super) type Key = (u32, Vec<Sel>);

/// Splits the runs of several elements in `keys` where another child of
/// the same array begins or ends, and returns whether there were any.
pub(super) fn split_runs(keys: &mut Vec<Key>) -> bool {
    let run = |key: &Key| match key.1.last() {
        Some(&Sel::Elements(lo, hi)) => Some((lo, hi)),
        _ => None,
    };
    let is_run = |key: &Key| run(key).is_some_and(|(lo, hi)| hi - lo > 1);
    if !keys.iter().any(is_run) {
        return false;
    }
    let mut runs: FxMap<Key, Vec<(u32, u32)>> = FxMap::default();
    let parent = |key: &Key| (key.0, key.1[..key.1.len() - 1].to_vec());
    for key in keys.iter().filter(|key| is_run(key)) {
        runs.entry(parent(key)).or_default();
    }
    for key in keys.iter() {
        if let Some(run) = run(key)
            && let Some(children) = runs.get_mut(&parent(key))
        {
            children.push(run);
        }
    }
    keys.retain(|key| !is_run(key));
    for (array, children) in runs {
        let mut cuts: Vec<u32> = children.iter().flat_map(|&(lo, hi)| [lo, hi]).collect();
        cuts.sort_unstable();
        cuts.dedup();
        for piece in cuts.windows(2) {
            let (lo, hi) = (piece[0], piece[1]);
            let covered = |&(a, b): &(u32, u32)| a <= lo && hi <= b;
            // An element that is a child of its own is kept above.
            if children.iter().any(covered) && !children.contains(&(lo, lo + 1)) {
                let mut sels = array.1.clone();
                sels.push(Sel::Elements(lo, hi));
                keys.push((array.0, sels));
            }
        }
    }
    true
}

impl Planner<'_, '_> {
    /// How many elements a constant selection of type `ty` from an array
    /// of type `array` takes: one, or a rest binding's subarray's length.
    pub(super) fn run_length(&self, array: TyId, ty: TyId) -> u32 {
        let types = &self.typed.types;
        if array == NONE || ty == NONE {
            return 1;
        }
        match (types.kind(array), types.kind(ty)) {
            (
                TyKind::Array { elem, .. },
                TyKind::Array {
                    elem: e, len_lo, ..
                },
            ) if ty != elem && e == elem => len_lo,
            _ => 1,
        }
    }

    /// The interval of the paths at or below the place `place` names
    /// exactly: its subtree, or the pieces of the run it selects.
    pub(super) fn subtree_of(&mut self, place: Place) -> Option<(u32, u32)> {
        let (root, exact) = self.place_key(place)?;
        if self.s.roots[root as usize] == NONE {
            return None;
        }
        if let Some(path) = self.path_at(root, &self.s.sels) {
            return exact.then(|| (path, self.s.paths[path as usize].end));
        }
        let Some((&Sel::Elements(lo, hi), array)) = self.s.sels.split_last() else {
            return None;
        };
        let array = self.path_at(root, array)?;
        let end = self.s.paths[array as usize].end;
        let (mut first, mut last) = (NONE, NONE);
        let mut next = array + 1;
        while next < end {
            let child = self.s.paths[next as usize];
            if matches!(child.sel, Sel::Elements(a, b) if lo <= a && b <= hi) {
                first = first.min(next);
                last = child.end;
            }
            next = child.end;
        }
        (first != NONE).then_some((first, last))
    }

    /// An array's open destruction: its tracked elements by their own
    /// paths and the untracked runs between them as intervals by the
    /// array's own state, in index order.
    pub(super) fn elaborate_array(
        &mut self,
        path: u32,
        elem: TyId,
        len: u64,
        state: &[u64],
    ) -> LResult<Option<Op>> {
        let stride = self.typed.layouts.get(elem).size;
        let end = self.s.paths[path as usize].end;
        let mut parts = Vec::new();
        let mut next = 0u64;
        let mut q = path + 1;
        while q < end {
            let child = q;
            let Path {
                sel, end: after, ..
            } = self.s.paths[q as usize];
            q = after;
            let Sel::Elements(lo, hi) = sel else {
                continue;
            };
            let (lo, hi) = (u64::from(lo), u64::from(hi));
            self.run(
                (path, Want::Part(path, ELEMENT)),
                (next, lo),
                elem,
                state,
                &mut parts,
            );
            if hi - lo > 1 {
                self.run(
                    (child, Want::Path(child)),
                    (lo, hi),
                    elem,
                    state,
                    &mut parts,
                );
            } else {
                let op = self.elaborate(child, state)?;
                parts.push(Part {
                    offset: lo * stride,
                    op: op.unwrap_or(Op::Nothing),
                });
            }
            next = hi;
        }
        self.run(
            (path, Want::Part(path, ELEMENT)),
            (next, len),
            elem,
            state,
            &mut parts,
        );
        if parts.iter().all(|p| matches!(p.op, Op::Nothing)) {
            return Ok(None);
        }
        let first = self.s.parts.len() as u32;
        self.s.parts.extend_from_slice(&parts);
        self.check_storage()?;
        Ok(Some(Op::Elements {
            first,
            end: self.s.parts.len() as u32,
        }))
    }

    /// The destruction of elements `lo..hi` of type `elem` by the state of
    /// `path`, the array's own for an untracked run, else the run's; their
    /// identity is `want`'s.
    fn run(
        &mut self,
        (path, want): (u32, Want),
        (lo, hi): (u64, u64),
        elem: TyId,
        state: &[u64],
        parts: &mut Vec<Part>,
    ) {
        if lo >= hi || !self.bit(state, path, 0) {
            return;
        }
        let flag = match self.bit(state, path, 1) {
            true => self.flag_of(path),
            false => NONE,
        };
        let recipe = self.want(elem, want);
        parts.push(Part {
            offset: 0,
            op: Op::Interval {
                lo,
                hi,
                recipe,
                flag,
            },
        });
    }
}
