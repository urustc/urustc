//! Translation of dev/src/native/select/global_allocation.cpp.
use super::allocation_cpp::Error;
use super::function_selector_h::{FunctionSelector, Selecting};
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_types_h::{BinaryOp, Opcode, ValueKind};
use super::machine_ssa_liveness_h::SsaLiveness;
use super::mir_h::*;
use super::selector_facts_h::*;
use crate::compat::{BadAlloc, sort, vector};

const kCalleeOrder: [Reg; 5] = [RBX, R12, R13, R14, R15];
const kCallerOrder: [Reg; 7] = [R8, R9, RDI, RSI, RDX, RCX, RAX];
const kMaxGlobalGprs: u32 = 7;
const kMaxDisplacedParameters: u32 = 4;
const kClobberChunk: u32 = 32;

#[derive(Clone, Copy)]
struct Interval {
    temp: u32,
    start: i32,
    end: i32,
}
impl Interval {
    fn less(self, other: Self) -> bool {
        if self.start != other.start {
            self.start < other.start
        } else if self.end != other.end {
            self.end < other.end
        } else {
            self.temp < other.temp
        }
    }
}
impl<'q> Selecting<'q> {
    pub fn range_clobbers(&self, first: i32, last: i32) -> u32 {
        if first > last || self.state_.clobber_at_.is_empty() {
            return 0;
        }
        let cf = first as u32 / kClobberChunk;
        let cl = last as u32 / kClobberChunk;
        if cf == cl {
            let mut mask = 0;
            for i in first..=last {
                mask |= self.state_.clobber_at_[i as usize];
            }
            return mask;
        }
        let mut mask = self.state_.clobber_suffix_[first as usize]
            | self.state_.clobber_prefix_[last as usize];
        if cl - cf > 1 {
            let length = cl - cf - 1;
            let level = 31 - length.leading_zeros();
            let row = level as usize * self.state_.chunk_count_ as usize;
            mask |= self.state_.chunk_or_[row + cf as usize + 1]
                | self.state_.chunk_or_[row + (cl - (1u32 << level)) as usize];
        }
        mask
    }
    pub fn global_hulls(&mut self, candidates: &mut Vec<u32>) -> Result<(), BadAlloc> {
        let body = self.body();
        let mut index = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut index, self.state_.temps_.len(), -1i32,));
        for c in 0..candidates.len() {
            index[candidates[c] as usize] = c as i32;
        }
        let mut count = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut count, candidates.len() + 1, 0u32,));
        let mut uses = Vec::new();
        let mut owner = Vec::new();
        let record = |s: &Self,
                      uses: &mut Vec<(u32, i32)>,
                      owner: &mut Vec<u32>,
                      v: Value,
                      b: u32,
                      lin: i32|
         -> Result<(), BadAlloc> {
            let v = s.resolve(v);
            if v.kind != ValueKind::Temp {
                return Ok(());
            }
            let t = s.state_.temps_[v.index as usize];
            let mut parts = [v.index, kNoId, kNoId];
            if t.flags & TF_LAZY != 0 && t.addr != kNoId {
                let expr = s.state_.addrs_[t.addr as usize];
                parts[0] = kNoId;
                parts[1] = if expr.kind == AddrKind::Temp {
                    expr.base
                } else {
                    kNoId
                };
                parts[2] = expr.index;
            }
            for k in 0..3 {
                if parts[k] == kNoId || index[parts[k] as usize] < 0 {
                    continue;
                }
                crate::compat::cpp_try!(vector::push(uses, (b, lin)));
                crate::compat::cpp_try!(vector::push(owner, index[parts[k] as usize] as u32,));
            }
            Ok(())
        };
        crate::compat::cpp_try!(self.for_each_inst(|s, id, b| -> Result<(), BadAlloc> {
            let inst = &body.instructions[id as usize];
            if s.state_.marks_[id as usize] & IM_DEAD != 0
                || (inst.result != kNoId
                    && s.state_.temps_[inst.result as usize].flags & TF_ALIAS != 0)
            {
                return Ok(());
            }
            if inst.op == Opcode::Phi {
                let mut k = 0;
                while k + 1 < inst.extra_count {
                    let pred = s.state_.layout_of_
                        [body.operands[(inst.extra_first + k) as usize].index as usize];
                    if pred != kNoId && s.state_.blocks_[pred as usize].reachable {
                        crate::compat::cpp_try!(record(
                            s,
                            &mut uses,
                            &mut owner,
                            body.operands[(inst.extra_first + k + 1) as usize],
                            pred,
                            s.state_.block_base_[pred as usize]
                                + s.state_.blocks_[pred as usize].count as i32
                                + 1,
                        ));
                    }
                    k += 2;
                }
                return Ok(());
            }
            let lin = s.state_.block_base_[b as usize] + 1 + s.read_pos(id);
            s.read_operands(inst, |v, _| record(s, &mut uses, &mut owner, v, b, lin))
        },));
        for u in 0..owner.len() {
            count[owner[u] as usize + 1] = count[owner[u] as usize + 1].wrapping_add(1);
        }
        for c in 0..candidates.len() {
            count[c + 1] = count[c + 1].wrapping_add(count[c]);
        }
        let mut sorted = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut sorted, uses.len(), (0u32, 0i32)));
        let mut fill = Vec::new();
        crate::compat::cpp_try!(vector::insert_copy(&mut fill, &count[..count.len() - 1],));
        for u in 0..owner.len() {
            let f = &mut fill[owner[u] as usize];
            sorted[*f as usize] = uses[u];
            *f = f.wrapping_add(1);
        }
        let mut items = 0u64;
        for b in 0..self.state_.blocks_.len() {
            if self.state_.blocks_[b].reachable {
                items = items.wrapping_add(self.state_.blocks_[b].count.wrapping_add(1) as u64);
            }
        }
        let (stats, state) = self.stats_state();
        let mut walk =
            crate::compat::cpp_try!(SsaLiveness::new(&state.preds_first_, &state.preds_, items,));
        let mut c = 0;
        while c < candidates.len() {
            let temp = candidates[c];
            let t = state.temps_[temp as usize];
            let def_block = t.block;
            walk.begin(count[c + 1] - count[c]);
            let mut start = state.block_base_[def_block as usize] + 1 + t.def;
            let mut end = start;
            let live_in = |b: u32, walk: &mut SsaLiveness<'_>, start: &mut i32, end: &mut i32| {
                *start = (*start).min(state.block_base_[b as usize]);
                *end = (*end).max(
                    state.block_base_[b as usize] + state.blocks_[b as usize].count as i32 + 1,
                );
                walk.enter(b)
            };
            for u in count[c]..count[c + 1] {
                let (b, lin) = sorted[u as usize];
                end = end.max(lin);
                start = start.min(lin);
                if b != def_block || lin < state.block_base_[def_block as usize] + 1 + t.def {
                    crate::compat::cpp_try!(live_in(b, &mut walk, &mut start, &mut end));
                }
            }
            let def = if t.def < 0 && temp >= body.parameter_count {
                Some(&body.instructions[body.temps[temp as usize].def as usize])
            } else {
                None
            };
            if let Some(def) = def
                && def.op == Opcode::Phi
            {
                for k in state.preds_first_[def_block as usize]
                    ..state.preds_first_[def_block as usize + 1]
                {
                    let pred = state.preds_[k as usize];
                    let pred_end = state.block_base_[pred as usize]
                        + state.blocks_[pred as usize].count as i32
                        + 1;
                    start = start.min(pred_end);
                    end = end.max(pred_end);
                }
            }
            if !crate::compat::cpp_try!(walk.propagate(def_block, |q| {
                end = end.max(
                    state.block_base_[q as usize] + state.blocks_[q as usize].count as i32 + 1,
                );
                if q != def_block {
                    start = start.min(state.block_base_[q as usize]);
                }
                Ok(())
            })) {
                #[cfg(not(feature = "telemetry-off"))]
                {
                    stats.hull_fallbacks = stats
                        .hull_fallbacks
                        .wrapping_add((candidates.len() - c) as u64);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    stats
                        .hull_fallbacks
                        .add_value((candidates.len() - c) as u64);
                }
                candidates.truncate(c);
                break;
            }
            state.hull_start_[temp as usize] = start;
            state.hull_end_[temp as usize] = end;
            c += 1;
        }
        let steps = walk.steps();
        #[cfg(not(feature = "telemetry-off"))]
        {
            stats.liveness_steps = stats.liveness_steps.wrapping_add(steps);
        }
        #[cfg(feature = "telemetry-off")]
        {
            stats.liveness_steps.add_value(steps);
        }
        Ok(())
    }
    pub fn allocate_globals(&mut self) -> Result<(), Error> {
        crate::compat::cpp_try!(vector::assign(
            &mut self.state_.reserved_,
            self.state_.blocks_.len(),
            0,
        ));
        crate::compat::cpp_try!(vector::assign(
            &mut self.state_.hull_start_,
            self.state_.temps_.len(),
            -1,
        ));
        crate::compat::cpp_try!(vector::assign(
            &mut self.state_.hull_end_,
            self.state_.temps_.len(),
            -1,
        ));
        self.state_.global_temps_.clear();
        crate::compat::cpp_try!(vector::assign(
            &mut self.state_.block_globals_first_,
            self.state_.blocks_.len() + 1,
            0,
        ));
        self.state_.block_globals_.clear();
        self.state_.split_moves_.clear();
        self.state_.split_homes_.temps.clear();
        self.state_.precise_globals_ = false;
        {
            let body = self.body();
            if self.state_.level_ >= 1 {
                crate::compat::cpp_try!(self.allocate_globals_precise());
                return Ok(());
            }
            if self.state_.has_eh_ {
                return Ok(());
            }
            let mut candidates = Vec::new();
            for t in 0..self.state_.temps_.len() {
                let info = self.state_.temps_[t];
                if info.flags & TF_GLOBAL != 0
                    && info.flags & TF_DEFINED != 0
                    && info.flags & (TF_ALIAS | TF_DEAD | TF_LAZY) == 0
                    && (info.cls == VClass::Gpr || info.cls == VClass::Xmm)
                    && info.block != kNoId
                    && info.uses != 0
                    && !(t < body.parameter_count as usize && info.cls == VClass::Xmm)
                {
                    crate::compat::cpp_try!(vector::push(&mut candidates, t as u32));
                }
            }
            if candidates.is_empty() {
                return Ok(());
            }
            crate::compat::cpp_try!(vector::assign(
                &mut self.state_.block_base_,
                self.state_.blocks_.len(),
                0,
            ));
            let mut total = 0i32;
            for b in 0..self.state_.blocks_.len() {
                self.state_.block_base_[b] = total;
                if self.state_.blocks_[b].reachable {
                    total += self.state_.blocks_[b].count as i32 + 2;
                }
            }
            let positions = total as usize + 1;
            let mut early_at = Vec::new();
            crate::compat::cpp_try!(vector::resize(&mut early_at, positions, 0u32));
            crate::compat::cpp_try!(vector::assign(&mut self.state_.clobber_at_, positions, 0,));
            {
                let tried = self.for_each_inst(|s, id, b| -> Result<(), BadAlloc> {
                    if !Self::live_mark(s.state_.marks_[id as usize]) {
                        return Ok(());
                    }
                    let lin = s.state_.block_base_[b as usize] + 1 + s.state_.pos_[id as usize];
                    s.state_.clobber_at_[lin as usize] =
                        s.state_.clobber_[id as usize] | s.state_.early_[id as usize];
                    early_at[lin as usize] = s.state_.early_[id as usize];
                    Ok(())
                });
                crate::compat::cpp_try!(tried)
            };
            crate::compat::cpp_try!(vector::resize(
                &mut self.state_.clobber_prefix_,
                positions,
                0,
            ));
            crate::compat::cpp_try!(vector::resize(
                &mut self.state_.clobber_suffix_,
                positions,
                0,
            ));
            self.state_.chunk_count_ = positions.div_ceil(kClobberChunk as usize) as u32;
            let mut levels = 1;
            while (1u32 << levels) <= self.state_.chunk_count_ {
                levels += 1;
            }
            crate::compat::cpp_try!(vector::assign(
                &mut self.state_.chunk_or_,
                levels as usize * self.state_.chunk_count_ as usize,
                0,
            ));
            for c in 0..self.state_.chunk_count_ as usize {
                let begin = c * kClobberChunk as usize;
                let end = (begin + kClobberChunk as usize).min(positions);
                let mut mask = 0;
                for i in begin..end {
                    mask |= self.state_.clobber_at_[i];
                    self.state_.clobber_prefix_[i] = mask;
                }
                self.state_.chunk_or_[c] = mask;
                mask = 0;
                for i in (begin..end).rev() {
                    mask |= self.state_.clobber_at_[i];
                    self.state_.clobber_suffix_[i] = mask;
                }
            }
            for level in 1..levels {
                let row = level as usize * self.state_.chunk_count_ as usize;
                let below = row - self.state_.chunk_count_ as usize;
                let half = 1u32 << (level - 1);
                let mut c = 0;
                while c + 2 * half <= self.state_.chunk_count_ {
                    self.state_.chunk_or_[row + c as usize] = self.state_.chunk_or_
                        [below + c as usize]
                        | self.state_.chunk_or_[below + (c + half) as usize];
                    c += 1;
                }
            }
            crate::compat::cpp_try!(self.global_hulls(&mut candidates));
            let bindings =
                crate::compat::cpp_try!(self.assign_global_intervals(body, &candidates, &early_at));
            crate::compat::cpp_try!(vector::assign(
                &mut self.state_.block_globals_first_,
                self.state_.blocks_.len() + 1,
                0,
            ));
            for binding_entry in bindings.iter() {
                let at = binding_entry.0 as usize + 1;
                self.state_.block_globals_first_[at] =
                    self.state_.block_globals_first_[at].wrapping_add(1);
            }
            for k in 0..self.state_.blocks_.len() {
                self.state_.block_globals_first_[k + 1] = self.state_.block_globals_first_[k + 1]
                    .wrapping_add(self.state_.block_globals_first_[k]);
            }
            crate::compat::cpp_try!(vector::assign(
                &mut self.state_.block_globals_,
                bindings.len(),
                0,
            ));
            let mut fill = Vec::new();
            crate::compat::cpp_try!(vector::insert_copy(
                &mut fill,
                &self.state_.block_globals_first_[..self.state_.block_globals_first_.len() - 1],
            ));
            for k in 0..bindings.len() {
                let f = &mut fill[bindings[k].0 as usize];
                self.state_.block_globals_[*f as usize] = bindings[k].1;
                *f = f.wrapping_add(1);
            }
            Ok(())
        }
    }

    fn assign_global_intervals(
        &mut self,
        body: &super::lowir_program_h::FunctionBody,
        candidates: &[u32],
        early_at: &[u32],
    ) -> Result<Vec<(u32, u32)>, Error> {
        let mut intervals = Vec::new();
        for candidate_entry in candidates.iter() {
            crate::compat::cpp_try!(vector::push(
                &mut intervals,
                Interval {
                    temp: *candidate_entry,
                    start: self.state_.hull_start_[*candidate_entry as usize],
                    end: self.state_.hull_end_[*candidate_entry as usize],
                },
            ));
        }
        sort::sort(&mut intervals, Interval::less);
        let mut displaced = 0u32;
        for i in 0..intervals.len() {
            if intervals[i].temp >= body.parameter_count {
                continue;
            }
            let incoming = self.incoming_reg(intervals[i].temp);
            let forbid = self.range_clobbers(intervals[i].start + 1, intervals[i].end - 1)
                | early_at[intervals[i].end as usize];
            if incoming == kNoReg || forbid & (1u32 << incoming) != 0 {
                displaced = displaced.wrapping_add(1);
            }
        }
        let displaced_fit = displaced <= kMaxDisplacedParameters;
        let mut active: Vec<Interval> = Vec::new();
        let mut bindings = Vec::new();
        let mut active_mask = 0u32;
        let mut active_gprs = 0u32;
        for interval_entry in intervals.iter() {
            let interval = *interval_entry;
            let mut a = 0;
            while a < active.len() {
                if active[a].end < interval.start {
                    let r = self.state_.temps_[active[a].temp as usize].greg;
                    active_mask &= !(1u32 << r);
                    if !is_xmm(r) {
                        active_gprs = active_gprs.wrapping_sub(1);
                    }
                    active[a] = *active.last().unwrap();
                    active.pop();
                } else {
                    a += 1;
                }
            }
            let t = self.state_.temps_[interval.temp as usize];
            let mut forbid = self.range_clobbers(interval.start + 1, interval.end - 1)
                | early_at[interval.end as usize];
            if interval.temp >= body.parameter_count && t.def >= 0 {
                let def = body.temps[interval.temp as usize].def;
                let inst = &body.instructions[def as usize];
                let op = BinaryOp(inst.sub);
                if inst.op == Opcode::Binary
                    && (op == BinaryOp::Shl || op == BinaryOp::Shr || op == BinaryOp::UShr)
                {
                    forbid |= self.state_.early_[def as usize];
                }
            }
            let gpr = t.cls == VClass::Gpr;
            if gpr && active_gprs >= kMaxGlobalGprs {
                continue;
            }
            let allowed = (if gpr {
                self.state_.allocatable_gprs_ & !reserved_gprs(self.output())
            } else {
                kAllocatableXmms
            }) & !forbid
                & !active_mask;
            if allowed == 0 {
                continue;
            }
            let mut chosen = kNoReg;
            if interval.temp < body.parameter_count {
                let incoming = self.incoming_reg(interval.temp);
                if incoming != kNoReg && allowed & (1u32 << incoming) != 0 {
                    chosen = incoming;
                } else if !displaced_fit {
                    continue;
                }
            }
            if chosen == kNoReg && !gpr {
                chosen = allowed.trailing_zeros() as Reg;
            }
            let crosses_call =
                forbid & self.state_.caller_saved_gprs_ & self.state_.allocatable_gprs_ != 0;
            let mut k = 0;
            while k < 5 && chosen == kNoReg && crosses_call {
                if allowed & (1u32 << kCalleeOrder[k]) != 0 {
                    chosen = kCalleeOrder[k];
                }
                k += 1;
            }
            let mut k = 0;
            while k < 7 && chosen == kNoReg {
                if allowed & (1u32 << kCallerOrder[k]) != 0 {
                    chosen = kCallerOrder[k];
                }
                k += 1;
            }
            let mut k = 0;
            while k < 5 && chosen == kNoReg {
                if allowed & (1u32 << kCalleeOrder[k]) != 0 {
                    chosen = kCalleeOrder[k];
                }
                k += 1;
            }
            if chosen == kNoReg {
                continue;
            }
            self.state_.temps_[interval.temp as usize].greg = chosen;
            crate::compat::cpp_try!(vector::push(&mut self.state_.global_temps_, interval.temp,));
            crate::compat::cpp_try!(vector::push(&mut active, interval));
            active_mask |= 1u32 << chosen;
            if gpr {
                active_gprs = active_gprs.wrapping_add(1);
            }
            if self.state_.callee_saved_gprs_ & (1u32 << chosen) != 0 {
                self.state_.used_callee_saved_ |= 1u32 << chosen;
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats().global_registers = self.stats().global_registers.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats().global_registers.pre_increment();
            }
            // std::upper_bound's same midpoint comparisons over block bases.
            let mut first = 0usize;
            let mut count = self.state_.block_base_.len();
            while count > 0 {
                let step = count / 2;
                let mid = first + step;
                if interval.start < self.state_.block_base_[mid] {
                    count = step;
                } else {
                    first = mid + 1;
                    count -= step + 1;
                }
            }
            let mut b = if first == 0 { 0 } else { first as u32 - 1 };
            while (b as usize) < self.state_.blocks_.len()
                && self.state_.block_base_[b as usize] <= interval.end
            {
                if !self.state_.blocks_[b as usize].reachable {
                    b = b.wrapping_add(1);
                    continue;
                }
                let hi = self.state_.block_base_[b as usize]
                    + self.state_.blocks_[b as usize].count as i32
                    + 1;
                if hi < interval.start {
                    b = b.wrapping_add(1);
                    continue;
                }
                self.state_.reserved_[b as usize] |= 1u32 << chosen;
                crate::compat::cpp_try!(vector::push(&mut bindings, (b, interval.temp),));
                b = b.wrapping_add(1);
            }
        }

        Ok(bindings)
    }
}
