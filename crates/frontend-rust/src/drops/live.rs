//! Drop liveness (rustc's `compute_drop_live_points_for`): the points
//! where a whole local or temporary may still be destroyed, so the
//! regions its destruction requires ([`super::Dropck`]) are live.
//!
//! The roots are the entities of the maybe-initialized whole `drop`
//! statements (a replacement's included) whose values require regions.
//! Per root, a backward walk starts at each such drop point and stops at
//! the root's definitions (a whole store, its storage start or end, a
//! temporary's evaluation); at a block start it enters only the
//! predecessors whose exit may hold part of the root initialized. A
//! visit covers its point's whole segment (the points between two of the
//! root's definitions in a block) as one run, and each segment is entered
//! once per root, keeping its highest covered point, so the work is the
//! entered segments and the predecessor tests rather than the drop-live
//! points. The loan check unites a root's runs into its required regions
//! next to its use liveness.

use super::{NONE, Planner};
use crate::bodies::{Place, StmtKind};
use crate::lower::LResult;

/// Reusable per-body scratch of the drop liveness.
#[derive(Default)]
pub(super) struct LiveScratch {
    /// Per segment start point (a block start or the point after a
    /// root's definition), the stamp of the root that entered it.
    marks: Vec<u32>,
    /// Per entered segment, the highest point reached.
    tops: Vec<u32>,
    /// `(entity, point)` definitions of the roots, ascending.
    defs: Vec<(u32, u32)>,
    pred_start: Vec<u32>,
    preds: Vec<u32>,
    /// The sorted distinct roots.
    roots: Vec<u32>,
    stack: Vec<(u32, u32)>,
    runs: Vec<(u32, u32)>,
}

impl Planner<'_, '_> {
    /// The drop liveness of a template, for which only the roots whose
    /// destruction may require regions have paths. Most templates destroy
    /// values of their parameters' types alone, which require none, and
    /// need no flow.
    pub(super) fn template_live(&mut self) -> LResult<()> {
        let [locals, _, stmts, blocks, _] = self.ranges();
        self.note_hidden();
        let mut roots = std::mem::take(&mut self.s.live_roots);
        roots.clear();
        self.charge(stmts.len() as u64)?;
        roots.extend(self.b.stmts[stmts].iter().filter_map(|s| match s.kind {
            StmtKind::Drop { place, .. } => match place {
                Place::Local(l) => Some(l),
                Place::Temporary(v) => Some(locals.len() as u32 + v),
                _ => None,
            },
            _ => None,
        }));
        roots.sort_unstable();
        roots.dedup();
        roots.retain(|&root| self.is_tracked(root) && self.may_live(root));
        self.s.live_roots = roots;
        if self.s.live_roots.is_empty() {
            return Ok(());
        }
        self.live_only = true;
        self.collect_paths(locals.len())?;
        self.flow(blocks.len())?;
        self.number_points(blocks.len());
        let words = self.words();
        let cells = 2 * words;
        let mut cur = std::mem::take(&mut self.s.cur);
        for block in 0..blocks.len() {
            if !self.s.reached[block] {
                continue;
            }
            cur.clear();
            cur.extend_from_slice(&self.s.entry[block * cells..(block + 1) * cells]);
            let record = self.b.blocks[blocks.start + block];
            for at in self.effects_of(block) {
                let effect = self.s.effects[at];
                if let super::flow::Act::Drop(place) = effect.act {
                    let point = self.s.first[block] + (effect.stmt - record.first);
                    self.note_drop_point(block as u32, point, place, &cur);
                }
                self.perform(effect, &mut cur)?;
            }
            // The block's exit initialization, as `decide` leaves it.
            let exit = block * cells + words;
            self.s.entry[exit..exit + words].copy_from_slice(&cur[..words]);
        }
        self.s.cur = cur;
        self.drop_live(blocks.len())
    }

    /// Whether destroying root key `root` may require regions.
    fn may_live(&self, root: u32) -> bool {
        self.plan.dropck.may_require(self.typed, self.root_ty(root))
            || self.s.hidden.binary_search(&root).is_ok()
    }

    /// Numbers the points: each block's statements and its end.
    pub(super) fn number_points(&mut self, count: usize) {
        let blocks = self.ranges()[3].start;
        self.s.drop_points.clear();
        self.s.first.clear();
        let mut point = 0u32;
        for block in &self.b.blocks[blocks..blocks + count] {
            self.s.first.push(point);
            point += block.end - block.first + 1;
        }
        self.s.first.push(point);
    }

    /// Records the destruction of `place` at `point` of `block` when it
    /// destroys a whole root that may be initialized in `state` and
    /// whose value requires regions.
    pub(super) fn note_drop_point(&mut self, block: u32, point: u32, place: Place, state: &[u64]) {
        let [locals, values, _, _, _] = self.ranges();
        let (key, entity) = match place {
            Place::Local(l) => (l as usize, values.len() as u32 + l),
            Place::Temporary(v) => (locals.len() + v as usize, v),
            _ => return,
        };
        let root = self.s.roots[key];
        if root == NONE {
            return;
        }
        let path = self.s.paths[root as usize];
        if !(root..path.end).any(|p| self.bit(state, p, 0)) {
            return;
        }
        if self.live_only || self.may_live(key as u32) {
            self.s.drop_points.push((entity, block, point));
        }
    }

    /// The definitions of the drop-live roots and the predecessor lists.
    fn live_index(&mut self, l: &mut LiveScratch, count: usize) {
        let [locals, values, _, blocks, _] = self.ranges();
        let nv = values.len() as u32;
        l.pred_start.clear();
        l.pred_start.resize(count + 1, 0);
        for b in 0..count {
            for s in Self::successors(self.b.blocks[blocks.start + b].term) {
                if s != NONE {
                    l.pred_start[s as usize + 1] += 1;
                }
            }
        }
        for b in 0..count {
            l.pred_start[b + 1] += l.pred_start[b];
        }
        l.preds.clear();
        l.preds.resize(l.pred_start[count] as usize, 0);
        let mut fill = l.pred_start.clone();
        for b in 0..count {
            for s in Self::successors(self.b.blocks[blocks.start + b].term) {
                if s != NONE {
                    l.preds[fill[s as usize] as usize] = b as u32;
                    fill[s as usize] += 1;
                }
            }
        }
        l.defs.clear();
        let roots = &l.roots;
        let mut def = |entity: u32, point: u32| {
            if roots.binary_search(&entity).is_ok() {
                l.defs.push((entity, point));
            }
        };
        for b in 0..count {
            let record = self.b.blocks[blocks.start + b];
            for at in record.first..record.end {
                let point = self.s.first[b] + (at - record.first);
                match self.b.stmts[at as usize].kind {
                    StmtKind::Store {
                        place: Place::Local(x),
                        ..
                    }
                    | StmtKind::Live(x)
                    | StmtKind::Dead(x) => def(nv + x, point),
                    StmtKind::Value(v) => def(v, point),
                    StmtKind::EndStorage { first, last } => {
                        let mut x = last;
                        loop {
                            def(nv + x, point);
                            if x == first {
                                break;
                            }
                            x = self.b.locals[locals.start + x as usize].parent;
                            if x == NONE {
                                break;
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        l.defs.sort_unstable();
    }

    /// The drop-live point intervals of each root, into the plan.
    pub(super) fn drop_live(&mut self, count: usize) -> LResult<()> {
        if self.s.drop_points.is_empty() {
            return Ok(());
        }
        let [locals, values, _, _, _] = self.ranges();
        let nv = values.len() as u32;
        let cells = 2 * self.words();
        let words = self.words();
        let mut l = std::mem::take(&mut self.s.live);
        let mut points = std::mem::take(&mut self.s.drop_points);
        points.sort_unstable();
        l.roots.clear();
        l.roots.extend(points.iter().map(|&(e, _, _)| e));
        l.roots.dedup();
        self.live_index(&mut l, count);
        l.marks.clear();
        l.marks.resize(self.s.first[count] as usize, NONE);
        l.tops.clear();
        l.tops.resize(self.s.first[count] as usize, 0);
        self.charge(self.s.first[count] as u64 + l.defs.len() as u64)?;
        let mut i = 0;
        while i < points.len() {
            let entity = points[i].0;
            let j = i + points[i..].partition_point(|&(e, _, _)| e == entity);
            let stamp = i as u32;
            let d0 = l.defs.partition_point(|&(e, _)| e < entity);
            let d1 = d0 + l.defs[d0..].partition_point(|&(e, _)| e == entity);
            let key = if entity >= nv {
                (entity - nv) as usize
            } else {
                locals.len() + entity as usize
            };
            let root = self.s.roots[key];
            let end = self.s.paths[root as usize].end;
            l.stack.clear();
            l.runs.clear();
            l.stack.extend(points[i..j].iter().map(|&(_, b, p)| (b, p)));
            while let Some((b, p)) = l.stack.pop() {
                // The segment of `p`: from the root's last definition
                // before it in the block (exclusive) or the block start.
                let start = self.s.first[b as usize];
                let defs = &l.defs[d0..d1];
                let k = defs.partition_point(|&(_, d)| d < p);
                let floor = (k > 0 && defs[k - 1].1 >= start).then(|| defs[k - 1].1);
                let lo = floor.map_or(start, |d| d + 1);
                self.charge(1)?;
                if l.marks[lo as usize] == stamp {
                    // Entered before: only its uncovered top is new, and
                    // its predecessors were already entered.
                    let top = l.tops[lo as usize];
                    if p > top {
                        push_run(&mut l.runs, top + 1, p);
                        l.tops[lo as usize] = p;
                    }
                    continue;
                }
                l.marks[lo as usize] = stamp;
                l.tops[lo as usize] = p;
                push_run(&mut l.runs, lo, p);
                if floor.is_some() {
                    continue;
                }
                let (from, to) = (l.pred_start[b as usize], l.pred_start[b as usize + 1]);
                self.charge(u64::from(to - from) * u64::from(end - root))?;
                for &pred in &l.preds[from as usize..to as usize] {
                    if !self.s.reached[pred as usize] {
                        continue;
                    }
                    // The exit initialization of `pred` (see `decide`).
                    let exit = &self.s.entry[pred as usize * cells + words..][..words];
                    if (root..end).any(|x| exit[x as usize / 64] >> (x % 64) & 1 != 0) {
                        l.stack.push((pred, self.s.first[pred as usize + 1] - 1));
                    }
                }
            }
            normalize(&mut l.runs);
            let lo = self.plan.runs.len() as u32;
            self.plan.runs.extend_from_slice(&l.runs);
            self.plan
                .live
                .push((entity, lo, self.plan.runs.len() as u32));
            i = j;
        }
        points.clear();
        self.s.drop_points = points;
        self.s.live = l;
        Ok(())
    }
}

/// Appends run `lo..=hi`, extending the last one when they touch (the
/// walk mostly enters blocks in descending point order).
#[inline]
fn push_run(runs: &mut Vec<(u32, u32)>, lo: u32, hi: u32) {
    match runs.last_mut() {
        Some(last) if hi.saturating_add(1) == last.0 => last.0 = lo,
        Some(last) if last.1.saturating_add(1) == lo => last.1 = hi,
        _ => runs.push((lo, hi)),
    }
}

/// Sorts `runs` and merges its overlapping or adjacent intervals.
fn normalize(runs: &mut Vec<(u32, u32)>) {
    runs.sort_unstable();
    let mut n = 0;
    for i in 0..runs.len() {
        let (lo, hi) = runs[i];
        if n > 0 && lo <= runs[n - 1].1.saturating_add(1) {
            runs[n - 1].1 = runs[n - 1].1.max(hi);
        } else {
            runs[n] = (lo, hi);
            n += 1;
        }
    }
    runs.truncate(n);
}
