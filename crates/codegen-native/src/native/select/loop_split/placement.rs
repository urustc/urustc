//! Translation of dev/src/native/select/loop_split.cpp.
use super::loop_split_h::LoopSplitter;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::Opcode;
use super::mir_h::kNoReg;
use super::selector_facts_h::{SplitMove, VClass, kWeightScale};
use super::selector_state_h::{AllocationRange, SelectorState};
use crate::compat::{BadAlloc, sort, stable_sort, vector};

#[repr(C)]
#[derive(Clone, Copy)]
struct BlockRange {
    block: u32,
    first: i32,
    last: i32,
}

fn block_weight(weights: &[u64], b: u32) -> u64 {
    weights[b as usize]
}

impl LoopSplitter {
    // The source's this is always the state's own splitter: the state is
    // borrowed whole and the splitter is one of its fields.
    pub fn reset(s: &mut SelectorState) -> Result<(), BadAlloc> {
        {
            let this = &mut s.loop_splitter_;
            let n = s.blocks_.len() as u32;
            let mut eh = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut eh, n as usize, 0u8));
            for b in 0..n {
                if (&s.ra_exc_first_)[b as usize] != (&s.ra_exc_first_)[b as usize + 1]
                    || (&s.blocks_)[b as usize].handler
                {
                    eh[b as usize] = 1;
                }
            }
            for &q in &s.ra_exc_preds_ {
                eh[q as usize] = 1;
            }
            crate::compat::cpp_try!(vector::assign(&mut this.exc_succ_first_, n as usize + 1, 0,));
            crate::compat::cpp_try!(vector::resize(
                &mut this.exc_succs_,
                s.ra_exc_preds_.len(),
                0,
            ));
            for &q in &s.ra_exc_preds_ {
                this.exc_succ_first_[q as usize + 1] += 1;
            }
            for b in 0..n {
                let previous = this.exc_succ_first_[b as usize];
                this.exc_succ_first_[b as usize + 1] += previous;
            }
            {
                let mut fill = Vec::new();
                crate::compat::cpp_try!(vector::assign_copy(
                    &mut fill,
                    &this.exc_succ_first_[..this.exc_succ_first_.len() - 1],
                ));
                for l in 0..n {
                    for k in (&s.ra_exc_first_)[l as usize]..(&s.ra_exc_first_)[l as usize + 1] {
                        let q = (&s.ra_exc_preds_)[k as usize] as usize;
                        this.exc_succs_[fill[q] as usize] = l;
                        fill[q] += 1;
                    }
                }
            }
            this.order_.clear();
            let mut l = 0u32;
            while (l as usize + 1) < this.loop_first.len() {
                let mut ok = true;
                let mut k = this.loop_first[l as usize];
                while k < this.loop_first[l as usize + 1] && ok {
                    ok = this.loop_blocks[k as usize] != 0
                        && eh[this.loop_blocks[k as usize] as usize] == 0;
                    k += 1;
                }
                if ok {
                    crate::compat::cpp_try!(vector::push(&mut this.order_, l));
                }
                l += 1;
            }
            sort::sort(&mut this.order_, |a, b| {
                let sa = this.loop_first[a as usize + 1] - this.loop_first[a as usize];
                let sb = this.loop_first[b as usize + 1] - this.loop_first[b as usize];
                if sa != sb { sa > sb } else { a < b }
            });
            if this.range_at_.len() < n as usize {
                crate::compat::cpp_try!(vector::assign(&mut this.range_at_, n as usize, 0,));
                crate::compat::cpp_try!(vector::assign(&mut this.used_at_, n as usize, 0,));
                crate::compat::cpp_try!(vector::assign(&mut this.inside_at_, n as usize, 0,));
                crate::compat::cpp_try!(vector::assign(&mut this.reload_at_, n as usize, 0,));
                crate::compat::cpp_try!(vector::assign(&mut this.loop_at_, n as usize, 0,));
                crate::compat::cpp_try!(vector::assign(&mut this.split_at_, n as usize, 0,));
                this.epoch_ = 0;
                this.split_epoch_ = 0;
            }
            Ok(())
        }
    }
    pub fn candidates(
        s: &mut SelectorState,
        body: &FunctionBody,
        c: u32,
    ) -> Result<bool, BadAlloc> {
        let this = &mut s.loop_splitter_;
        let temp = s.ra_candidates_[c as usize];
        let t = s.temps_[temp as usize];
        this.chosen_.clear();
        if this.order_.is_empty() || t.cls != VClass::Gpr {
            return Ok(false);
        }
        this.epoch_ = this.epoch_.wrapping_add(1);
        let e = this.epoch_;
        let first = &s.ra_range_first_;
        for r in first[c as usize]..first[c as usize + 1] {
            let blocks = &s.ra_range_block_;
            if s.ra_ranges_[r as usize].first() == s.ra_base_[blocks[r as usize] as usize] {
                this.range_at_[blocks[r as usize] as usize] = e;
            }
        }
        let first = &s.ra_use_first_;
        for u in first[c as usize]..first[c as usize + 1] {
            this.used_at_[s.ra_uses_[u as usize].0 as usize] = e;
        }
        if temp >= body.parameter_count {
            this.used_at_[t.block as usize] = e;
        }
        let mut any = false;
        for &l in &this.order_ {
            let first = this.loop_first[l as usize];
            let past = this.loop_first[l as usize + 1];
            let header = this.loop_blocks[first as usize];
            if this.range_at_[header as usize] != e || this.inside_at_[header as usize] == e {
                continue;
            }
            let mut clean = true;
            let mut k = first;
            while k < past && clean {
                clean = this.used_at_[this.loop_blocks[k as usize] as usize] != e;
                k += 1;
            }
            if !clean {
                continue;
            }
            for k in first..past {
                this.inside_at_[this.loop_blocks[k as usize] as usize] = e;
                this.loop_at_[this.loop_blocks[k as usize] as usize] = l;
            }
            crate::compat::cpp_try!(vector::push(&mut this.chosen_, l));
            any = true;
        }
        Ok(any)
    }

    pub fn plan(
        s: &mut SelectorState,
        c: u32,
        conflicts: Option<&[u32]>,
    ) -> Result<bool, BadAlloc> {
        let this = &mut s.loop_splitter_;
        let temp = s.ra_candidates_[c as usize];
        this.split_epoch_ = this.split_epoch_.wrapping_add(1);
        let e = this.split_epoch_;
        let mut any = false;
        for j in 0..this.chosen_.len() {
            let l = this.chosen_[j];
            let mut keep = conflicts.is_none();
            let mut k = 0;
            while let Some(conflicts) = conflicts
                && k < conflicts.len()
                && !keep
            {
                let b = conflicts[k];
                keep = this.inside(b) && this.loop_at_[b as usize] == l;
                k += 1;
            }
            if keep {
                for k in this.loop_first[l as usize]..this.loop_first[l as usize + 1] {
                    this.split_at_[this.loop_blocks[k as usize] as usize] = e;
                }
            }
            any = any || keep;
        }
        if !any {
            return Ok(false);
        }
        let split_at = &this.split_at_;
        let kept = move |b: u32| split_at[b as usize] == e;
        this.moves.clear();
        this.cost = 0;
        for r in s.ra_range_first_[c as usize]..s.ra_range_first_[c as usize + 1] {
            let x = s.ra_range_block_[r as usize];
            if s.ra_ranges_[r as usize].first() != s.ra_base_[x as usize] {
                continue;
            }
            for k in s.preds_first_[x as usize]..s.preds_first_[x as usize + 1] {
                let q = s.preds_[k as usize];
                let from_inside = kept(q);
                let to_inside = kept(x);
                if from_inside == to_inside {
                    continue;
                }
                let mv = SplitMove {
                    from: q,
                    to: x,
                    temp,
                    store: to_inside,
                    reg: kNoReg,
                };
                crate::compat::cpp_try!(vector::push(&mut this.moves, mv));
                this.cost = this
                    .cost
                    .wrapping_add(block_weight(&this.weights, if to_inside { q } else { x }));
            }
        }
        if this.cost >= s.ra_freq_[c as usize] {
            return Ok(false);
        }
        sort::sort(&mut this.moves, |a, b| {
            if a.from != b.from {
                a.from < b.from
            } else {
                a.to < b.to
            }
        });
        this.moves.dedup_by(|a, b| a.from == b.from && a.to == b.to);
        this.ranges.clear();
        this.blocks.clear();
        let mut split = Vec::new();
        for r in s.ra_range_first_[c as usize]..s.ra_range_first_[c as usize + 1] {
            if !kept(s.ra_range_block_[r as usize]) {
                crate::compat::cpp_try!(vector::push(
                    &mut split,
                    BlockRange {
                        block: s.ra_range_block_[r as usize],
                        first: s.ra_ranges_[r as usize].first(),
                        last: s.ra_ranges_[r as usize].last(),
                    },
                ));
            }
        }
        for j in 0..this.moves.len() {
            let mv = this.moves[j];
            let from = mv.from;
            let store = mv.store;
            if store
                || this.reload_at_[from as usize] == e
                || s.succ_first_[from as usize + 1] - s.succ_first_[from as usize] > 1
            {
                continue;
            }
            this.reload_at_[from as usize] = e;
            let written = s.ra_base_[from as usize] + 3 + 2 * s.blocks_[from as usize].count as i32;
            crate::compat::cpp_try!(vector::push(
                &mut split,
                BlockRange {
                    block: from,
                    first: written,
                    last: written,
                },
            ));
        }
        stable_sort::stable_sort(&mut split, |a, b| a.block < b.block);
        for range in &split {
            crate::compat::cpp_try!(vector::push(&mut this.blocks, range.block));
            crate::compat::cpp_try!(vector::push(
                &mut this.ranges,
                AllocationRange::new(range.first, range.last),
            ));
        }
        Ok(true)
    }

    // The worklist is indexed rather than held as an iterator because an
    // exception neighbor can append to it. A failed append leaves its stamp,
    // just as in the source.
    fn append_homed(&mut self, b: u32, e: u32) -> Result<(), BadAlloc> {
        let mark = &mut self.split_at_[b as usize];
        if *mark != e {
            *mark = e;
            crate::compat::cpp_try!(vector::push(&mut self.homed, b));
        }
        Ok(())
    }

    pub fn plan_homes(
        s: &mut SelectorState,
        body: &FunctionBody,
        c: u32,
        conflicts: &[u32],
        bound: u64,
    ) -> Result<bool, BadAlloc> {
        let this = &mut s.loop_splitter_;
        let temp = s.ra_candidates_[c as usize];
        let t = s.temps_[temp as usize];
        this.split_epoch_ = this.split_epoch_.wrapping_add(1);
        let e = this.split_epoch_;
        for r in s.ra_range_first_[c as usize]..s.ra_range_first_[c as usize + 1] {
            this.reload_at_[s.ra_range_block_[r as usize] as usize] = e;
        }
        this.homed.clear();
        for &b in conflicts {
            crate::compat::cpp_try!(this.append_homed(b, e));
        }
        let mut k = 0;
        while k < this.homed.len() {
            let b = this.homed[k];
            for i in this.exc_succ_first_[b as usize]..this.exc_succ_first_[b as usize + 1] {
                if this.reload_at_[this.exc_succs_[i as usize] as usize] == e {
                    crate::compat::cpp_try!(this.append_homed(this.exc_succs_[i as usize], e));
                }
            }
            for i in s.ra_exc_first_[b as usize]..s.ra_exc_first_[b as usize + 1] {
                if this.reload_at_[s.ra_exc_preds_[i as usize] as usize] == e {
                    crate::compat::cpp_try!(this.append_homed(s.ra_exc_preds_[i as usize], e));
                }
            }
            k += 1;
        }
        if this.homed.is_empty() {
            return Ok(false);
        }
        let split_at = &this.split_at_;
        let kept = move |b: u32| split_at[b as usize] == e;
        let def_block = if temp < body.parameter_count {
            0
        } else {
            t.block
        };
        let defined_inside = kept(def_block);
        if temp >= body.parameter_count
            && body.instructions[body.temps[temp as usize].def as usize].op == Opcode::Phi
        {
            if defined_inside {
                return Ok(false);
            }
            for k in s.preds_first_[def_block as usize]..s.preds_first_[def_block as usize + 1] {
                if kept(s.preds_[k as usize]) {
                    return Ok(false);
                }
            }
        }
        this.cost = if defined_inside {
            if temp < body.parameter_count {
                kWeightScale
            } else {
                block_weight(&this.weights, def_block)
            }
        } else {
            0
        };
        let limit = bound.min(s.ra_freq_[c as usize]);
        if this.cost >= limit {
            return Ok(false);
        }
        this.moves.clear();
        for r in s.ra_range_first_[c as usize]..s.ra_range_first_[c as usize + 1] {
            let x = s.ra_range_block_[r as usize];
            if s.ra_ranges_[r as usize].first() != s.ra_base_[x as usize] {
                continue;
            }
            for k in s.preds_first_[x as usize]..s.preds_first_[x as usize + 1] {
                let q = s.preds_[k as usize];
                let from_inside = kept(q);
                let to_inside = kept(x);
                if from_inside == to_inside || (to_inside && defined_inside) {
                    continue;
                }
                let mv = SplitMove {
                    from: q,
                    to: x,
                    temp,
                    store: to_inside,
                    reg: kNoReg,
                };
                crate::compat::cpp_try!(vector::push(&mut this.moves, mv));
                this.cost = this.cost.wrapping_add(
                    block_weight(&this.weights, q).min(block_weight(&this.weights, x)),
                );
                if this.cost >= limit {
                    return Ok(false);
                }
            }
        }
        for u in s.ra_use_first_[c as usize]..s.ra_use_first_[c as usize + 1] {
            if kept(s.ra_uses_[u as usize].0) {
                this.cost = this
                    .cost
                    .wrapping_add(block_weight(&this.weights, s.ra_uses_[u as usize].0));
                if this.cost >= limit {
                    return Ok(false);
                }
            }
        }
        sort::sort(&mut this.moves, |a, b| {
            if a.from != b.from {
                a.from < b.from
            } else {
                a.to < b.to
            }
        });
        this.moves.dedup_by(|a, b| a.from == b.from && a.to == b.to);
        this.ranges.clear();
        this.blocks.clear();
        for r in s.ra_range_first_[c as usize]..s.ra_range_first_[c as usize + 1] {
            if !kept(s.ra_range_block_[r as usize]) {
                crate::compat::cpp_try!(vector::push(
                    &mut this.blocks,
                    s.ra_range_block_[r as usize],
                ));
                crate::compat::cpp_try!(vector::push(&mut this.ranges, s.ra_ranges_[r as usize],));
            }
        }
        Ok(true)
    }
}
