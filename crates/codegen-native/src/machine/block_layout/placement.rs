//! Translation of dev/src/machine/block_layout.cpp.

use super::machine_block_layout_h::{Edge, LoopChains, PlacementGraph, PlacementLoops, kNoBlock};
use crate::compat::{BadAlloc, sequence, sort, stable_sort, vector};

pub fn find_placement_loops(
    graph: &PlacementGraph,
    loops: &mut PlacementLoops,
) -> Result<(), BadAlloc> {
    let n = graph.size() as usize;
    let succ_first = &graph.succ_first;
    let succs = &graph.succs;
    vector::assign(&mut loops.back, succs.len(), 0)?;
    loops.post.clear();
    vector::assign(&mut loops.innermost, n, kNoBlock)?;
    loops.header.clear();
    loops.parent.clear();
    vector::assign(&mut loops.first, 1, 0)?;
    loops.members.clear();
    if n == 0 {
        return Ok(());
    }

    let mut state = Vec::new();
    vector::assign(&mut state, n, 0u8)?;
    let mut stack = sequence::copy(&[(0u32, succ_first[0])])?;
    state[0] = 1;
    while let Some(top) = stack.last_mut() {
        if top.1 == succ_first[top.0 as usize + 1] {
            state[top.0 as usize] = 2;
            vector::push(&mut loops.post, top.0)?;
            stack.pop();
            continue;
        }
        let k = top.1 as usize;
        top.1 += 1;
        let t = succs[k] as usize;
        if state[t] == 1 {
            loops.back[k] = 1;
        } else if state[t] == 0 {
            state[t] = 1;
            vector::push(&mut stack, (t as u32, succ_first[t]))?;
        }
    }

    let mut pred_first = Vec::new();
    vector::assign(&mut pred_first, n + 1, 0u32)?;
    let mut preds = Vec::new();
    vector::assign(&mut preds, succs.len(), 0u32)?;
    for &s in succs {
        pred_first[s as usize + 1] += 1;
    }
    for b in 0..n {
        pred_first[b + 1] += pred_first[b];
    }
    let mut fill = sequence::copy(&pred_first[..n])?;
    for b in 0..n {
        for k in succ_first[b]..succ_first[b + 1] {
            let s = succs[k as usize] as usize;
            preds[fill[s] as usize] = b as u32;
            fill[s] += 1;
        }
    }

    let mut loop_of = Vec::new();
    vector::assign(&mut loop_of, n, kNoBlock)?;
    let mut mark = Vec::new();
    vector::assign(&mut mark, n, kNoBlock)?;
    let mut work = Vec::new();
    let mut headers = Vec::new();
    let mut found = Vec::new();
    let mut latches = Vec::new();
    for b in 0..n {
        for k in succ_first[b]..succ_first[b + 1] {
            if loops.back[k as usize] == 0 {
                continue;
            }
            let h = succs[k as usize];
            if loop_of[h as usize] == kNoBlock {
                loop_of[h as usize] = found.len() as u32;
                let initial = sequence::copy(&[h])?;
                vector::push(&mut found, initial)?;
                vector::push(&mut latches, Vec::new())?;
                vector::push(&mut headers, h)?;
            }
            vector::push(&mut latches[loop_of[h as usize] as usize], b as u32)?;
        }
    }
    for l in 0..found.len() {
        mark[headers[l] as usize] = l as u32;
        for &b in &latches[l] {
            if mark[b as usize] != l as u32 {
                mark[b as usize] = l as u32;
                vector::push(&mut found[l], b)?;
                vector::push(&mut work, b)?;
            }
            while let Some(x) = work.pop() {
                for p in pred_first[x as usize]..pred_first[x as usize + 1] {
                    let y = preds[p as usize];
                    if state[y as usize] != 0 && mark[y as usize] != l as u32 {
                        mark[y as usize] = l as u32;
                        vector::push(&mut found[l], y)?;
                        vector::push(&mut work, y)?;
                    }
                }
            }
        }
    }

    let mut kept = Vec::new();
    for (l, found_entry) in found.iter_mut().enumerate() {
        sort::sort(found_entry, |a, b| a < b);
        if found_entry[0] != 0 {
            vector::push(&mut kept, l as u32)?;
        }
    }
    stable_sort::stable_sort(&mut kept, |a, b| {
        found[*a as usize].len() > found[*b as usize].len()
    });
    for l in kept.iter().copied().map(|l| l as usize) {
        let id = loops.header.len() as u32;
        vector::push(&mut loops.header, headers[l])?;
        vector::push(&mut loops.parent, loops.innermost[headers[l] as usize])?;
        for &b in &found[l] {
            vector::push(&mut loops.members, b)?;
            loops.innermost[b as usize] = id;
        }
        let past = loops.members.len() as u32;
        vector::push(&mut loops.first, past)?;
    }
    Ok(())
}

pub fn placement_frequencies(
    graph: &PlacementGraph,
    loops: &PlacementLoops,
    shares: &[u32],
    frequency: &mut Vec<u64>,
) -> Result<(), BadAlloc> {
    let n = graph.size() as usize;
    const kLimit: u64 = 1 << 50;
    let mut inflow = Vec::new();
    vector::assign(&mut inflow, n, 0u64)?;
    vector::assign(frequency, n, 0)?;
    if n == 0 {
        return Ok(());
    }
    inflow[0] = 1 << 20;
    for &b in loops.post.iter().rev() {
        let b = b as usize;
        frequency[b] = (if loops.is_header(b as u32) {
            inflow[b].wrapping_mul(8)
        } else {
            inflow[b]
        })
        .min(kLimit);
        for k in graph.succ_first[b]..graph.succ_first[b + 1] {
            let k = k as usize;
            if loops.back[k] == 0 {
                let t = graph.succs[k] as usize;
                inflow[t] =
                    inflow[t].wrapping_add(frequency[b].wrapping_mul(u64::from(shares[k])) / 1000);
            }
        }
    }
    Ok(())
}

impl LoopChains<'_> {
    pub(super) fn prepare(&mut self, slot_weight: &[u64]) -> Result<(), BadAlloc> {
        let n = self.graph_.size() as usize;
        let count = self.loops_.count();
        vector::assign_copy(&mut self.weight_, slot_weight)?;
        vector::assign(&mut self.next_, n, kNoBlock)?;
        vector::assign(&mut self.prev_, n, kNoBlock)?;
        vector::resize(&mut self.head_, n, 0)?;
        vector::resize(&mut self.tail_, n, 0)?;
        for b in 0..n {
            self.tail_[b] = b as u32;
            self.head_[b] = b as u32;
        }
        vector::assign(&mut self.run_head_, count as usize, kNoBlock)?;
        vector::assign(&mut self.side_head_, count as usize, kNoBlock)?;
        vector::assign(&mut self.entering_, count as usize, kNoBlock)?;
        let mut entering_weight = Vec::new();
        vector::assign(&mut entering_weight, count as usize, 0u64)?;
        self.edges_.clear();
        for b in 0..n {
            for k in self.graph_.succ_first[b]..self.graph_.succ_first[b + 1] {
                let k = k as usize;
                let to = self.graph_.succs[k];
                if slot_weight[k] == 0 || self.loops_.back[k] != 0 || to == b as u32 || to == 0 {
                    continue;
                }
                let mut level = self.loops_.innermost[b];
                while level != kNoBlock && !self.loops_.contains(level, to) {
                    level = self.loops_.parent[level as usize];
                }
                vector::push(
                    &mut self.edges_,
                    Edge {
                        weight: slot_weight[k],
                        from: b as u32,
                        to,
                        level: if level == kNoBlock { count } else { level },
                    },
                )?;
                let mut l = self.loops_.innermost[to as usize];
                while l != level && l != kNoBlock {
                    let index = l as usize;
                    if self.loops_.header[index] == to && slot_weight[k] > entering_weight[index] {
                        entering_weight[index] = slot_weight[k];
                        self.entering_[index] = b as u32;
                    }
                    l = self.loops_.parent[index];
                }
            }
        }
        stable_sort::stable_sort(&mut self.edges_, |a, b| {
            if a.level != b.level {
                return a.level < b.level;
            }
            if a.weight != b.weight {
                return a.weight > b.weight;
            }
            (a.to == a.from + 1) && (b.to != b.from + 1)
        });
        vector::assign(&mut self.level_first_, (count + 2) as usize, 0)?;
        for edge in &self.edges_ {
            self.level_first_[edge.level as usize + 1] += 1;
        }
        for l in 0..=count as usize {
            self.level_first_[l + 1] += self.level_first_[l];
        }
        Ok(())
    }

    pub(super) fn unit(&self, l: u32, b: u32) -> u32 {
        let mut inner = self.loops_.innermost[b as usize];
        if inner == l || inner == kNoBlock {
            return b;
        }
        while self.loops_.parent[inner as usize] != l
            && self.loops_.parent[inner as usize] != kNoBlock
        {
            inner = self.loops_.parent[inner as usize];
        }
        self.graph_.size().wrapping_add(inner)
    }

    pub(super) fn below(&self, l: u32, b: u32) -> u32 {
        let mut best = kNoBlock;
        let mut weight = 0;
        for k in self.graph_.succ_first[b as usize]..self.graph_.succ_first[b as usize + 1] {
            let k = k as usize;
            if !self.loops_.contains(l, self.graph_.succs[k]) && self.weight_[k] > weight {
                weight = self.weight_[k];
                best = self.graph_.succs[k];
            }
        }
        best
    }

    fn link(&mut self, from: u32, to: u32, level: u32) -> bool {
        if self.next_[from as usize] != kNoBlock {
            return false;
        }
        let inner = self.unit(level, to);
        let mut first = to;
        if inner != to {
            let l = inner.wrapping_sub(self.graph_.size()) as usize;
            if self.loops_.header[l] != to || self.run_head_[l] == kNoBlock {
                return false;
            }
            first = self.run_head_[l];
        }
        if self.prev_[first as usize] != kNoBlock || self.head_[from as usize] == first {
            return false;
        }
        self.next_[from as usize] = first;
        self.prev_[first as usize] = from;
        let start = self.head_[from as usize];
        let last = self.tail_[first as usize];
        self.head_[last as usize] = start;
        self.tail_[start as usize] = last;
        true
    }

    pub(super) fn join(&mut self, level: u32) -> Result<(), BadAlloc> {
        let count = self.loops_.count();
        let level_index = level as usize;
        for e in self.level_first_[level_index]..self.level_first_[level_index + 1] {
            let edge = self.edges_[e as usize];
            self.link(edge.from, edge.to, level);
        }
        if level == count {
            return Ok(());
        }
        let header = self.loops_.header[level_index];
        let mut first = header;
        while self.prev_[first as usize] != kNoBlock {
            first = self.prev_[first as usize];
        }
        self.heads_.clear();
        self.sides_.clear();
        for i in self.loops_.first[level_index]..self.loops_.first[level_index + 1] {
            let b = self.loops_.members[i as usize];
            if self.prev_[b as usize] != kNoBlock || b == first {
                continue;
            }
            let mut latch = false;
            let tail = self.tail_[b as usize] as usize;
            for k in self.graph_.succ_first[tail]..self.graph_.succ_first[tail + 1] {
                latch |=
                    self.loops_.back[k as usize] != 0 && self.graph_.succs[k as usize] == header;
            }
            vector::push(
                if latch {
                    &mut self.heads_
                } else {
                    &mut self.sides_
                },
                b,
            )?;
        }
        vector::push(&mut self.heads_, first)?;
        self.side_head_[level_index] = self.sides_.first().copied().unwrap_or(kNoBlock);
        vector::insert_copy(&mut self.heads_, &self.sides_)?;
        for i in 1..self.heads_.len() {
            let last = self.tail_[self.heads_[i - 1] as usize];
            self.next_[last as usize] = self.heads_[i];
            self.prev_[self.heads_[i] as usize] = last;
        }
        let last = self.tail_[*self.heads_.last().unwrap() as usize];
        self.head_[last as usize] = self.heads_[0];
        self.tail_[self.heads_[0] as usize] = last;
        self.run_head_[level_index] = self.heads_[0];
        Ok(())
    }

    pub(super) fn emit(&self, order: &mut Vec<u32>) -> Result<(), BadAlloc> {
        let n = self.graph_.size();
        order.clear();
        vector::reserve(order, n as usize)?;
        for b in 0..n {
            if self.prev_[b as usize] == kNoBlock {
                let mut x = b;
                while x != kNoBlock {
                    vector::push(order, x)?;
                    x = self.next_[x as usize];
                }
            }
        }
        Ok(())
    }
}
