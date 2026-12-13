#![forbid(unsafe_code)]
//! Translation of dev/src/sema/c_initializer_intervals.cpp.

use super::c_initializer_intervals_h::{
    CArrayWrite, CInitializerResets, CUnionSelectionSpan, Node,
};
use crate::compat::{
    BadAlloc,
    algorithm::{lower_bound, unique},
    heap, sequence,
    sort::sort,
    vector,
};

fn AppendSpan(spans: &mut Vec<CArrayWrite>, write: CArrayWrite) -> Result<(), BadAlloc> {
    if let Some(previous) = spans.last_mut()
        && previous.value == write.value
        && previous.rank == write.rank
        && previous.limit == write.first
    {
        previous.limit = write.limit;
        Ok(())
    } else {
        vector::push(spans, write)
    }
}

#[inline(never)]
pub fn WinningInitializerSpans(writes: &mut [CArrayWrite]) -> Result<Vec<CArrayWrite>, BadAlloc> {
    if writes.is_empty() {
        return Ok(Vec::new());
    }
    if writes.len() == 1 {
        return sequence::copy(writes);
    }
    sort(writes, |a, b| a.first < b.first);
    let earlier = |a: CArrayWrite, b: CArrayWrite| a.rank < b.rank;
    let mut active = Vec::<CArrayWrite>::new();
    let mut result = Vec::new();
    let mut next = 0;
    let mut index = 0;
    while next != writes.len() || !active.is_empty() {
        if active.is_empty() {
            index = writes[next].first;
        }
        while next != writes.len() && writes[next].first <= index {
            let write = writes[next];
            next += 1;
            vector::push(&mut active, write)?;
            heap::push_heap(&mut active, earlier);
        }
        while !active.is_empty() && active[0].limit <= index {
            heap::pop_heap(&mut active, earlier);
            active.pop();
        }
        if active.is_empty() {
            continue;
        }
        let winner = active[0];
        let limit = if next == writes.len() {
            winner.limit
        } else {
            winner.limit.min(writes[next].first)
        };
        AppendSpan(
            &mut result,
            CArrayWrite {
                first: index,
                limit,
                value: winner.value,
                rank: winner.rank,
            },
        )?;
        index = limit;
    }
    Ok(result)
}

#[inline(never)]
pub fn WinningUnionSelections(
    writes: &[CArrayWrite],
) -> Result<Vec<CUnionSelectionSpan>, BadAlloc> {
    if writes.len() == 1 {
        return sequence::copy(&[CUnionSelectionSpan {
            selection: writes[0],
            different: 0,
        }]);
    }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Choice {
        member: u32,
        rank: u32,
    }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Choices {
        newest: Choice,
        different: Choice,
    }
    impl Choices {
        fn add(&mut self, choice: Choice) {
            if choice.rank > self.newest.rank {
                if choice.member != self.newest.member {
                    self.different = self.newest;
                }
                self.newest = choice;
            } else if choice.rank > self.different.rank && choice.member != self.newest.member {
                self.different = choice;
            }
        }
    }
    let mut edges = Vec::new();
    vector::reserve(&mut edges, writes.len().wrapping_mul(2))?;
    for write in writes {
        vector::push(&mut edges, write.first)?;
        vector::push(&mut edges, write.limit)?;
    }
    if edges.is_empty() {
        return Ok(Vec::new());
    }
    sort(&mut edges, |a, b| a < b);
    let count = unique(&mut edges);
    edges.truncate(count);
    let leaves = edges.len() - 1;
    let mut tree = Vec::new();
    vector::resize(&mut tree, leaves.wrapping_mul(2), Choices::default())?;
    // Each write is added to a disjoint cover of its intervals. Two
    // distinct members per node suffice when combining any two covers.
    for write in writes {
        let mut first = leaves + lower_bound(&edges, &write.first, &|a, b| a < b);
        let mut limit = leaves + lower_bound(&edges, &write.limit, &|a, b| a < b);
        while first < limit {
            if first & 1 != 0 {
                let node = first;
                first += 1;
                tree[node].add(Choice {
                    member: write.value,
                    rank: write.rank,
                });
            }
            if limit & 1 != 0 {
                limit -= 1;
                tree[limit].add(Choice {
                    member: write.value,
                    rank: write.rank,
                });
            }
            first /= 2;
            limit /= 2;
        }
    }
    for i in 1..leaves {
        let choices = tree[i];
        if choices.newest.rank == 0 {
            continue;
        }
        tree[i * 2].add(choices.newest);
        tree[i * 2].add(choices.different);
        tree[i * 2 + 1].add(choices.newest);
        tree[i * 2 + 1].add(choices.different);
    }
    let mut result: Vec<CUnionSelectionSpan> = Vec::new();
    for i in 0..leaves {
        let choices = tree[leaves + i];
        let winner = choices.newest;
        if winner.rank == 0 {
            continue;
        }
        let different = choices.different.rank;
        if let Some(previous) = result.last_mut()
            && previous.selection.value == winner.member
            && previous.selection.rank == winner.rank
            && previous.selection.limit == edges[i]
            && previous.different == different
        {
            previous.selection.limit = edges[i + 1];
        } else {
            vector::push(
                &mut result,
                CUnionSelectionSpan {
                    selection: CArrayWrite {
                        first: edges[i],
                        limit: edges[i + 1],
                        value: winner.member,
                        rank: winner.rank,
                    },
                    different,
                },
            )?;
        }
    }
    Ok(result)
}

impl CInitializerResets {
    #[inline(never)]
    pub fn new(writes: &[CArrayWrite], extent: u64) -> Result<Self, BadAlloc> {
        let mut resets = Self {
            nodes_: sequence::copy(&[Node::default()])?,
            edges_: Vec::new(),
        };
        vector::reserve(
            &mut resets.edges_,
            writes
                .len()
                .wrapping_mul(2)
                .wrapping_add(if extent == 0 { 0 } else { 2 }),
        )?;
        if extent != 0 {
            vector::push(&mut resets.edges_, 0)?;
            vector::push(&mut resets.edges_, extent)?;
        }
        for write in writes {
            vector::push(&mut resets.edges_, write.first)?;
            vector::push(&mut resets.edges_, write.limit)?;
        }
        sort(&mut resets.edges_, |a, b| a < b);
        let count = unique(&mut resets.edges_);
        resets.edges_.truncate(count);
        Ok(resets)
    }

    pub fn root(&mut self, spans: &[CArrayWrite]) -> Result<u32, BadAlloc> {
        let mut next = 0;
        if spans.is_empty() {
            Ok(0)
        } else {
            self.root_range(spans, &mut next, 0, self.edges_.len() - 1)
        }
    }

    fn root_range(
        &mut self,
        spans: &[CArrayWrite],
        next: &mut usize,
        lo: usize,
        hi: usize,
    ) -> Result<u32, BadAlloc> {
        while *next != spans.len() && spans[*next].limit <= self.edges_[lo] {
            *next += 1;
        }
        if *next == spans.len() || self.edges_[hi] <= spans[*next].first {
            return Ok(0);
        }
        if spans[*next].first <= self.edges_[lo] && self.edges_[hi] <= spans[*next].limit {
            let rank = spans[*next].rank;
            return self.save(Node {
                left: 0,
                right: 0,
                floor: rank,
                min: rank,
                max: rank,
            });
        }
        let mid = lo + (hi - lo) / 2;
        let left = self.root_range(spans, next, lo, mid)?;
        let right = self.root_range(spans, next, mid, hi)?;
        self.save(Node {
            left,
            right,
            floor: 0,
            min: self.nodes_[left as usize]
                .min
                .min(self.nodes_[right as usize].min),
            max: self.nodes_[left as usize]
                .max
                .max(self.nodes_[right as usize].max),
        })
    }

    pub fn add(&mut self, root: u32, write: CArrayWrite) -> Result<u32, BadAlloc> {
        self.add_range(root, 0, self.edges_.len() - 1, write)
    }

    fn add_range(
        &mut self,
        node: u32,
        lo: usize,
        hi: usize,
        write: CArrayWrite,
    ) -> Result<u32, BadAlloc> {
        let mut next = self.nodes_[node as usize];
        if next.min >= write.rank
            || self.edges_[hi] <= write.first
            || write.limit <= self.edges_[lo]
        {
            return Ok(node);
        }
        if write.first <= self.edges_[lo] && self.edges_[hi] <= write.limit {
            // Applying the same rank everywhere needs no visit to the
            // descendants. A uniform replacement also drops their links.
            if next.max <= write.rank {
                next = Node {
                    left: 0,
                    right: 0,
                    floor: write.rank,
                    min: write.rank,
                    max: write.rank,
                };
            } else {
                next.min = write.rank;
                next.floor = next.min;
            }
        } else {
            let middle = lo + (hi - lo) / 2;
            next.left = self.add_range(next.left, lo, middle, write)?;
            next.right = self.add_range(next.right, middle, hi, write)?;
            let left = self.nodes_[next.left as usize];
            let right = self.nodes_[next.right as usize];
            next.min = next.floor.max(left.min.min(right.min));
            next.max = next.floor.max(left.max.max(right.max));
        }
        self.save(next)
    }

    fn save(&mut self, node: Node) -> Result<u32, BadAlloc> {
        let result = self.nodes_.len() as u32;
        vector::push(&mut self.nodes_, node)?;
        Ok(result)
    }

    pub fn restrict_to(&mut self, root: u32, spans: &[CArrayWrite]) -> Result<u32, BadAlloc> {
        let blocked = self.save(Node {
            left: 0,
            right: 0,
            floor: u32::MAX,
            min: u32::MAX,
            max: u32::MAX,
        })?;
        let mut next = 0;
        if spans.is_empty() {
            Ok(blocked)
        } else {
            self.restrict_range(root, 0, self.edges_.len() - 1, spans, &mut next, blocked)
        }
    }

    fn restrict_range(
        &mut self,
        node: u32,
        lo: usize,
        hi: usize,
        spans: &[CArrayWrite],
        next: &mut usize,
        blocked: u32,
    ) -> Result<u32, BadAlloc> {
        while *next != spans.len() && spans[*next].limit <= self.edges_[lo] {
            *next += 1;
        }
        if *next == spans.len() || self.edges_[hi] <= spans[*next].first {
            return Ok(blocked);
        }
        let allowed = spans[*next];
        if allowed.first <= self.edges_[lo] && self.edges_[hi] <= allowed.limit {
            return self.add_range(node, lo, hi, allowed);
        }
        let mut result = self.nodes_[node as usize];
        let mid = lo + (hi - lo) / 2;
        result.left = self.restrict_range(result.left, lo, mid, spans, next, blocked)?;
        result.right = self.restrict_range(result.right, mid, hi, spans, next, blocked)?;
        let left = self.nodes_[result.left as usize];
        let right = self.nodes_[result.right as usize];
        result.min = result.floor.max(left.min.min(right.min));
        result.max = result.floor.max(left.max.max(right.max));
        self.save(result)
    }

    pub fn clip(
        &self,
        root: u32,
        write: CArrayWrite,
        retained: &mut Vec<CArrayWrite>,
    ) -> Result<(), BadAlloc> {
        if root == 0 {
            AppendSpan(retained, write)
        } else {
            self.clip_range(root, 0, self.edges_.len() - 1, write, 0, retained)
        }
    }

    fn clip_range(
        &self,
        node: u32,
        lo: usize,
        hi: usize,
        write: CArrayWrite,
        mut floor: u32,
        retained: &mut Vec<CArrayWrite>,
    ) -> Result<(), BadAlloc> {
        let active = self.nodes_[node as usize];
        if floor.max(active.min) > write.rank {
            return Ok(());
        }
        let first = write.first.max(self.edges_[lo]);
        let limit = write.limit.min(self.edges_[hi]);
        if first >= limit {
            return Ok(());
        }
        if floor.max(active.max) <= write.rank {
            return AppendSpan(
                retained,
                CArrayWrite {
                    first,
                    limit,
                    value: write.value,
                    rank: write.rank,
                },
            );
        }
        let middle = lo + (hi - lo) / 2;
        floor = floor.max(active.floor);
        self.clip_range(active.left, lo, middle, write, floor, retained)?;
        self.clip_range(active.right, middle, hi, write, floor, retained)
    }
}
