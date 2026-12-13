//! Translation of dev/src/opt/reader_counts.cpp.
use super::function_ir_h::{Cfg, for_each_operand_const};
use super::lowir_instruction_h::{BlockId, InstId, TempId, Value, kNoId};
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::ValueKind;
use super::reader_counts_h::{ReaderCounts, Reports};
use crate::compat::{BadAlloc, owned::Owned, vector};
use std::io::Write;

const kUnknownReaders: u32 = 0x7fff_ffff;

fn plus(a: u32, b: u32) -> u32 {
    (u64::from(a) + u64::from(b)).min(u64::from(kUnknownReaders)) as u32
}

#[derive(Clone, Copy)]
struct Record {
    ops: [Value; 3],
    extra_at: u32,
    extra_count: u32,
}

// Reverse field order preserves C++ member destruction. The caller supplies
// the same body and replacement owners for each query using short borrows.
// C layout with the storage of the two C++ reference members (body_ and
// replacements_, which Rust callers lend per query instead), so `new Tally`
// is the C++ 232-byte request.
#[repr(C)]
pub(super) struct Tally {
    body_slot_: usize,
    replacements_slot_: usize,
    marker_block: BlockId,
    walk: Vec<BlockId>,
    position: Vec<u32>,
    shared_end: u32,
    extras: Vec<Value>,
    records: Vec<Record>,
    counts: Vec<u32>,
    reports: Reports,
}

impl Tally {
    fn new() -> Self {
        Self {
            body_slot_: 0,
            replacements_slot_: 0,
            marker_block: kNoId,
            walk: Vec::new(),
            position: Vec::new(),
            shared_end: 0,
            extras: Vec::new(),
            records: Vec::new(),
            counts: Vec::new(),
            reports: Reports {
                marker: kNoId,
                edited: Vec::new(),
                removed: Vec::new(),
                replaced: Vec::new(),
            },
        }
    }

    pub(super) fn reports(&mut self) -> &mut Reports {
        &mut self.reports
    }

    fn set_marker(&mut self, visited: InstId, block: BlockId) {
        self.marker_block = block;
        self.reports.marker = visited;
    }

    fn resolved(replacements: &mut [Value], v: Value) -> Value {
        if !v.is(ValueKind::Temp)
            || v.index as usize >= replacements.len()
            || replacements[v.index as usize].is(ValueKind::None)
        {
            return v;
        }
        let r = replacements[v.index as usize];
        if r.is(ValueKind::Temp)
            && (r.index as usize) < replacements.len()
            && !replacements[r.index as usize].is(ValueKind::None)
        {
            Self::resolve_chain(replacements, v)
        } else {
            r
        }
    }

    fn more(&mut self, r: Value) {
        if r.is(ValueKind::Temp)
            && (r.index as usize) < self.counts.len()
            && self.counts[r.index as usize] < kUnknownReaders
        {
            self.counts[r.index as usize] += 1;
        }
    }

    fn fewer(&mut self, r: Value) {
        if r.is(ValueKind::Temp)
            && (r.index as usize) < self.counts.len()
            && self.counts[r.index as usize] != 0
            && self.counts[r.index as usize] != kUnknownReaders
        {
            self.counts[r.index as usize] -= 1;
        }
    }

    fn exchange(&mut self, replacements: &mut [Value], was: Value, now: Value) {
        let from = Self::resolved(replacements, was);
        let to = Self::resolved(replacements, now);
        if from == to {
            return;
        }
        self.more(to);
        self.fewer(from);
    }

    fn resolve_chain(replacements: &mut [Value], mut v: Value) -> Value {
        let mut r = v;
        while r.is(ValueKind::Temp)
            && (r.index as usize) < replacements.len()
            && !replacements[r.index as usize].is(ValueKind::None)
        {
            r = replacements[r.index as usize];
        }
        while v.is(ValueKind::Temp)
            && (v.index as usize) < replacements.len()
            && !replacements[v.index as usize].is(ValueKind::None)
        {
            let next = replacements[v.index as usize];
            replacements[v.index as usize] = r;
            v = next;
        }
        r
    }

    fn settle(&mut self, replacements: &mut [Value], temp: TempId) {
        let t = temp as usize;
        if t >= self.counts.len() || self.counts[t] == 0 {
            return;
        }
        let target = Self::resolved(replacements, Value::temp(temp));
        if target.is(ValueKind::Temp) && target.index == temp {
            return;
        }
        if target.is(ValueKind::Temp) && (target.index as usize) < self.counts.len() {
            let to = target.index as usize;
            self.counts[to] = plus(self.counts[to], self.counts[t]);
        }
        self.counts[t] = 0;
    }

    fn record(&mut self, body: &FunctionBody, id: InstId) {
        let inst = &body.instructions[id as usize];
        self.records[id as usize] = Record {
            ops: inst.ops,
            extra_at: inst.extra_first,
            extra_count: inst.extra_count,
        };
    }

    fn record_apart(&mut self, body: &FunctionBody, id: InstId) -> Result<(), BadAlloc> {
        let inst = &body.instructions[id as usize];
        self.record(body, id);
        self.records[id as usize].extra_at = self.extras.len() as u32;
        for k in 0..inst.extra_count {
            vector::push(
                &mut self.extras,
                body.operands[inst.extra_first.wrapping_add(k) as usize],
            )?;
        }
        Ok(())
    }

    fn count_linked(
        &mut self,
        body: &FunctionBody,
        replacements: &mut [Value],
        cfg: &Cfg,
    ) -> Result<(), BadAlloc> {
        vector::assign(&mut self.position, body.blocks.len(), kNoId)?;
        vector::assign(&mut self.walk, 2 * body.blocks.len() + 1, kNoId)?;
        for b in 0..body.blocks.len().min(cfg.dom_in.len()) {
            if cfg.reachable(b as BlockId) && (cfg.dom_in[b] as usize) < self.walk.len() {
                self.position[b] = cfg.dom_in[b];
                self.walk[cfg.dom_in[b] as usize] = b as BlockId;
            }
        }
        self.reports.edited.clear();
        self.reports.removed.clear();
        self.reports.replaced.clear();
        vector::assign(&mut self.counts, body.temps.len(), 0)?;
        vector::assign(
            &mut self.records,
            body.instructions.len(),
            Record {
                ops: [Value::none(); 3],
                extra_at: 0,
                extra_count: 0,
            },
        )?;
        vector::assign_copy(&mut self.extras, &body.operands)?;
        self.shared_end = self.extras.len() as u32;
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                self.record(body, i);
                let inst = &body.instructions[i as usize];
                for_each_operand_const(body, inst, |v| {
                    if v.is(ValueKind::Temp) && (v.index as usize) < self.counts.len() {
                        self.counts[v.index as usize] =
                            self.counts[v.index as usize].wrapping_add(1);
                    }
                    Ok::<(), BadAlloc>(())
                })?;
                i = inst.next;
            }
        }
        for t in 0..self.counts.len().min(replacements.len()) {
            if self.counts[t] != 0 && !replacements[t].is(ValueKind::None) {
                self.settle(replacements, t as TempId);
            }
        }
        Ok(())
    }

    fn recount(
        &mut self,
        body: &FunctionBody,
        replacements: &mut [Value],
        id: InstId,
    ) -> Result<(), BadAlloc> {
        let inst = &body.instructions[id as usize];
        let r = self.records[id as usize];
        for k in 0..3 {
            if inst.ops[k] != r.ops[k] {
                self.exchange(replacements, r.ops[k], inst.ops[k]);
                self.records[id as usize].ops[k] = inst.ops[k];
            }
        }
        if inst.extra_count == 0 && r.extra_count == 0 {
            return Ok(());
        }
        let mut same = inst.extra_count == r.extra_count;
        let mut k = 0;
        while same && k < inst.extra_count {
            same = body.operands[inst.extra_first.wrapping_add(k) as usize]
                == self.extras[r.extra_at.wrapping_add(k) as usize];
            k += 1;
        }
        if !same {
            self.recount_extras(body, replacements, id)?;
        }
        Ok(())
    }

    fn recount_extras(
        &mut self,
        body: &FunctionBody,
        replacements: &mut [Value],
        id: InstId,
    ) -> Result<(), BadAlloc> {
        let inst = &body.instructions[id as usize];
        let r = self.records[id as usize];
        let count = inst.extra_count;
        let common = count.min(r.extra_count);
        for k in 0..common {
            let was = self.extras[r.extra_at.wrapping_add(k) as usize];
            let now = body.operands[inst.extra_first.wrapping_add(k) as usize];
            if was != now {
                self.exchange(replacements, was, now);
            }
        }
        for k in common..count {
            self.more(Self::resolved(
                replacements,
                body.operands[inst.extra_first.wrapping_add(k) as usize],
            ));
        }
        for k in common..r.extra_count {
            self.fewer(Self::resolved(
                replacements,
                self.extras[r.extra_at.wrapping_add(k) as usize],
            ));
        }
        if r.extra_at < self.shared_end || count > r.extra_count {
            self.records[id as usize].extra_at = self.extras.len() as u32;
        }
        let extra_at = self.records[id as usize].extra_at;
        for k in 0..count {
            let at = extra_at.wrapping_add(k) as usize;
            let v = body.operands[inst.extra_first.wrapping_add(k) as usize];
            if at < self.extras.len() {
                self.extras[at] = v;
            } else {
                vector::push(&mut self.extras, v)?;
            }
        }
        self.records[id as usize].extra_count = count;
        Ok(())
    }

    fn uncount(&mut self, replacements: &mut [Value], id: InstId) {
        let r = self.records[id as usize];
        for k in 0..3 {
            if r.ops[k].is(ValueKind::Temp) {
                self.fewer(Self::resolved(replacements, r.ops[k]));
            }
            self.records[id as usize].ops[k] = Value::none();
        }
        for k in 0..r.extra_count {
            let v = self.extras[r.extra_at.wrapping_add(k) as usize];
            if v.is(ValueKind::Temp) {
                self.fewer(Self::resolved(replacements, v));
            }
        }
        self.records[id as usize].extra_count = 0;
    }

    fn recount_block(
        &mut self,
        body: &FunctionBody,
        replacements: &mut [Value],
        block: BlockId,
        from: InstId,
        until: InstId,
    ) -> Result<bool, BadAlloc> {
        let mut i = if from == kNoId {
            body.blocks[block as usize].first
        } else {
            from
        };
        while i != kNoId {
            self.recount(body, replacements, i)?;
            if i == until {
                return Ok(true);
            }
            i = body.instructions[i as usize].next;
        }
        Ok(until == kNoId)
    }

    fn recount_walked(
        &mut self,
        body: &FunctionBody,
        replacements: &mut [Value],
        visited: InstId,
        block: BlockId,
    ) -> Result<bool, BadAlloc> {
        let from = self
            .position
            .get(self.marker_block as usize)
            .copied()
            .unwrap_or(kNoId);
        let to = self.position.get(block as usize).copied().unwrap_or(kNoId);
        if from == kNoId || to == kNoId || to < from {
            return Ok(false);
        }
        if to == from {
            return self.recount_block(body, replacements, block, self.reports.marker, visited);
        }
        for k in from..to {
            let b = self.walk[k as usize];
            if b != kNoId {
                self.recount_block(body, replacements, b, kNoId, kNoId)?;
            }
        }
        self.recount_block(body, replacements, block, kNoId, visited)
    }

    fn readers(
        &mut self,
        body: &FunctionBody,
        replacements: &mut [Value],
        temp: TempId,
        visited: InstId,
        (block, cfg): (BlockId, &Cfg),
        (verify, before_fatal_exit): (bool, &mut dyn FnMut()),
    ) -> Result<u32, BadAlloc> {
        if self.counts.len() < body.temps.len() {
            vector::resize(&mut self.counts, body.temps.len(), 0)?;
        }
        let through = self.records.len();
        vector::resize(
            &mut self.records,
            body.instructions.len(),
            Record {
                ops: [Value::none(); 3],
                extra_at: 0,
                extra_count: 0,
            },
        )?;
        for i in through..self.records.len() {
            for_each_operand_const(body, &body.instructions[i], |v| {
                self.more(Self::resolved(replacements, *v));
                Ok::<(), BadAlloc>(())
            })?;
            self.record_apart(body, i as InstId)?;
        }
        for k in 0..self.reports.replaced.len() {
            self.settle(replacements, self.reports.replaced[k]);
        }
        for k in 0..self.reports.edited.len() {
            self.recount(body, replacements, self.reports.edited[k])?;
        }
        for k in 0..self.reports.removed.len() {
            self.uncount(replacements, self.reports.removed[k]);
        }
        self.reports.edited.clear();
        self.reports.removed.clear();
        self.reports.replaced.clear();
        if !self.recount_walked(body, replacements, visited, block)? {
            self.count_linked(body, replacements, cfg)?;
        }
        self.set_marker(visited, block);
        self.readers_now(body, replacements, temp, verify, before_fatal_exit)
    }

    fn readers_now(
        &self,
        body: &FunctionBody,
        replacements: &mut [Value],
        temp: TempId,
        verify: bool,
        before_fatal_exit: &mut dyn FnMut(),
    ) -> Result<u32, BadAlloc> {
        if verify {
            let mut fresh = Vec::new();
            vector::resize(&mut fresh, body.temps.len(), 0u32)?;
            for &b in &body.layout {
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let inst = &body.instructions[i as usize];
                    for_each_operand_const(body, inst, |v| {
                        let r = Self::resolved(replacements, *v);
                        if r.is(ValueKind::Temp) && (r.index as usize) < fresh.len() {
                            fresh[r.index as usize] = fresh[r.index as usize].wrapping_add(1);
                        }
                        Ok::<(), BadAlloc>(())
                    })?;
                    i = inst.next;
                }
            }
            for (t, fresh) in fresh.into_iter().enumerate() {
                let counted = self.counts.get(t).copied().unwrap_or(0);
                if fresh > counted {
                    let _ = writeln!(
                        std::io::stderr(),
                        "lowiropt verify: temporary {t} has {fresh} readers, counted {counted}"
                    );
                    before_fatal_exit();
                    crate::compat::process::exit(3);
                }
            }
        }
        Ok(self.counts.get(temp as usize).copied().unwrap_or(0))
    }
}

impl ReaderCounts {
    pub(super) fn release(&mut self) {
        drop(self.tally.take());
    }

    pub(super) fn readers(
        &mut self,
        body: &FunctionBody,
        replacements: &mut [Value],
        temp: TempId,
        visited: InstId,
        (block, cfg): (BlockId, &Cfg),
        (verify, before_fatal_exit): (bool, &mut dyn FnMut()),
    ) -> Result<u32, BadAlloc> {
        if let Some(tally) = &mut self.tally {
            return tally.get_mut().readers(
                body,
                replacements,
                temp,
                visited,
                (block, cfg),
                (verify, before_fatal_exit),
            );
        }
        self.tally = Some(Owned::try_new_with(|| Ok::<_, BadAlloc>(Tally::new()))?);
        let tally = self.tally.as_mut().unwrap().get_mut();
        tally.count_linked(body, replacements, cfg)?;
        tally.set_marker(visited, block);
        tally.readers_now(body, replacements, temp, verify, before_fatal_exit)
    }
}
