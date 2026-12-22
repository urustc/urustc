use super::dead_code_cpp::remove_dead_code;
use super::function_ir_h::*;
use super::loops_cpp::find_loops;
use super::loops_h::LoopForest;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_program_h::{Block, Temp};
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use super::target_model_h;
use crate::compat::indexed::{DenseSlice, DenseSliceMut, IndexSpace, ValidIdx};
use crate::compat::{BadAlloc, vector};
const kSites: usize = 3;
const kDisplacement: i64 = 1i64 << 30;
#[repr(C)]
#[derive(Clone, Copy)]
struct Site {
    block: BlockId,
    edge: bool,
    copy: TempId,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Info {
    temp: TempId,
    reads: u32,
    held: bool,
    count: u32,
    sites: [Site; kSites],
}
impl Default for Info {
    fn default() -> Self {
        Self {
            temp: kNoId,
            reads: 0,
            held: false,
            count: 0,
            sites: [Site {
                block: kNoId,
                edge: false,
                copy: kNoId,
            }; kSites],
        }
    }
}
#[inline(always)]
fn candidate_in(literals: &[Literal], inst: &Instruction) -> bool {
    if inst.op != Opcode::Index || inst.result == kNoId {
        return false;
    }
    let size = storage_bytes(inst.r#type) as i64;
    let base = inst.ops[0];
    let offset = inst.ops[1];
    if offset.is(ValueKind::Integer) {
        let Some(&k) = literals.get(offset.index as usize) else {
            return false;
        };
        let count = k.low as i64;
        return (base.is(ValueKind::Temp) || base.is(ValueKind::Slot))
            && size != 0
            && count < kDisplacement / size
            && count > -kDisplacement / size;
    }
    base.is(ValueKind::Temp) && offset.is(ValueKind::Temp) && matches!(size, 1 | 2 | 4 | 8)
}

struct AnalyzeCtx<'b, 'i, 't, 'inf, 'a> {
    blks: IndexSpace<'b>,
    insts: IndexSpace<'i>,
    tmps: IndexSpace<'t>,
    infs: IndexSpace<'inf>,
    is_aarch64: bool,
    blocks: DenseSlice<'b, 'a, Block>,
    instructions: DenseSlice<'i, 'a, Instruction>,
    temps: DenseSlice<'t, 'a, Temp>,
    literals: &'a [Literal],
    flags: DenseSlice<'b, 'a, u8>,
    dom_in: DenseSlice<'b, 'a, u32>,
    dom_out: DenseSlice<'b, 'a, u32>,
    dropped: DenseSlice<'b, 'a, u8>,
    innermost: DenseSlice<'b, 'a, u32>,
    forest: &'a LoopForest,
    block_of: DenseSlice<'i, 'a, BlockId>,
    info_of: DenseSlice<'t, 'a, u32>,
    alias: DenseSlice<'t, 'a, TempId>,
    infos: DenseSliceMut<'inf, 'a, Info>,
}

impl<'b, 'i, 't, 'inf, 'a> AnalyzeCtx<'b, 'i, 't, 'inf, 'a> {
    #[inline(always)]
    fn root(&self, v: Value) -> Option<(ValidIdx<'t>, ValidIdx<'inf>)> {
        if !v.is(ValueKind::Temp) {
            return None;
        }
        let op = self.tmps.get(v.index)?;
        let t = self.tmps.next_link(self.alias[op]).unwrap_or(op);
        let idx = self.infs.next_link(self.info_of[t])?;
        Some((t, idx))
    }

    #[inline(always)]
    fn home(&self, address: ValidIdx<'t>) -> Option<ValidIdx<'b>> {
        let def_idx = self.insts.next_link(self.temps[address].def)?;
        self.blks.get(self.block_of[def_idx])
    }

    #[inline(always)]
    fn dominates(&self, a: ValidIdx<'b>, b: ValidIdx<'b>) -> bool {
        self.dom_in[a] <= self.dom_in[b] && self.dom_out[b] <= self.dom_out[a]
    }

    fn outside(&mut self, index: ValidIdx<'inf>, at: ValidIdx<'b>, edge: bool, home: ValidIdx<'b>) {
        let placeable = if self.infos[index].held
            || self.flags[at] & (BF_REACHABLE | BF_HANDLER) != BF_REACHABLE
            || self.dropped[at] != 0
        {
            false
        } else {
            let lp = self.innermost[at];
            lp == kNoId || self.forest.innermost.contains(lp, home.raw())
        };
        if !placeable {
            self.infos[index].held = true;
            return;
        }
        let count = (self.infos[index].count as usize).min(kSites);
        let mut kept = 0usize;
        for k in 0..count {
            let site = self.infos[index].sites[k];
            if if edge {
                site.edge && site.block == at.raw()
            } else {
                !site.edge
                    && self
                        .blks
                        .get(site.block)
                        .is_some_and(|sb| self.dominates(sb, at))
            } {
                return;
            }
            if edge
                || site.edge
                || !self
                    .blks
                    .get(site.block)
                    .is_some_and(|sb| self.dominates(at, sb))
            {
                self.infos[index].sites[kept] = site;
                kept += 1;
            }
        }
        if kept == kSites {
            self.infos[index].held = true;
            return;
        }
        self.infos[index].sites[kept] = Site {
            block: at.raw(),
            edge,
            copy: kNoId,
        };
        self.infos[index].count = (kept + 1) as u32;
    }

    fn note(
        &mut self,
        address: ValidIdx<'t>,
        index: ValidIdx<'inf>,
        user: &Instruction,
        user_idx: ValidIdx<'i>,
        slot: u32,
        at_raw: BlockId,
    ) {
        let Some(home) = self.home(address) else {
            return;
        };
        if user.op == Opcode::Phi {
            if at_raw != home.raw() {
                if let Some(at_b) = self.blks.get(at_raw) {
                    self.outside(index, at_b, false, home);
                }
                return;
            }
            let Some(last_idx) = self.insts.next_link(self.blocks[home].last) else {
                return;
            };
            let term = &self.instructions[last_idx];
            let Some(to) = self.blks.get(self.block_of[user_idx]) else {
                return;
            };
            if term.op != Opcode::Branch
                || term.ops[1].index == term.ops[2].index
                || self.dominates(to, home)
            {
                self.infos[index].held = true;
            } else {
                self.outside(index, to, true, home);
            }
            return;
        }
        if at_raw != home.raw() {
            if let Some(at_b) = self.blks.get(at_raw) {
                self.outside(index, at_b, false, home);
            }
            return;
        }
        if (user.op == Opcode::Load && slot == 0) || (user.op == Opcode::Store && slot == 1) {
            if user.flags & IF_VOLATILE.0 == 0 && !user.r#type.is_object() {
                self.infos[index].reads = self.infos[index].reads.wrapping_add(1);
            } else {
                self.infos[index].held = true;
            }
            return;
        }
        if user.op == Opcode::Copy
            && slot == 0
            && let Some(res) = self.tmps.get(user.result)
            && self.alias[res] == address.raw()
        {
            return;
        }
        if user.op == Opcode::Index
            && slot == 0
            && user.ops[1].is(ValueKind::Integer)
            && candidate_in(self.literals, user)
        {
            let Some(def_idx) = self.insts.next_link(self.temps[address].def) else {
                return;
            };
            let base = &self.instructions[def_idx];
            if self.is_aarch64
                && !base.ops[1].is(ValueKind::Integer)
                && self
                    .literals
                    .get(user.ops[1].index as usize)
                    .is_some_and(|l| l.low != 0)
            {
                self.infos[index].held = true;
            } else {
                self.infos[index].reads = self.infos[index].reads.wrapping_add(1);
            }
        } else {
            self.infos[index].held = true;
        }
    }
}

struct AddressSinking<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    forest: LoopForest,
    block_of: Vec<BlockId>,
    info_of: Vec<u32>,
    alias: Vec<TempId>,
    infos: Vec<Info>,
    tail: Vec<InstId>,
}
impl<'a, 'ctx> AddressSinking<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: context,
            forest: LoopForest::default(),
            block_of: Vec::new(),
            info_of: Vec::new(),
            alias: Vec::new(),
            infos: Vec::new(),
            tail: Vec::new(),
        }
    }
    #[inline(always)]
    fn root(&self, v: Value) -> Option<(TempId, usize)> {
        if !v.is(ValueKind::Temp) {
            return None;
        }
        let &alias = self.alias.get(v.index as usize)?;
        let t = if alias != kNoId { alias } else { v.index };
        let &info = self.info_of.get(t as usize)?;
        if info != kNoId && (info as usize) < self.infos.len() {
            Some((t, info as usize))
        } else {
            None
        }
    }
    #[inline(always)]
    fn home(&self, address: TempId) -> BlockId {
        self.c
            .body
            .temps
            .get(address as usize)
            .and_then(|t| self.block_of.get(t.def as usize))
            .copied()
            .unwrap_or(kNoId)
    }
    #[inline(always)]
    fn dominates(&self, a: BlockId, b: BlockId) -> bool {
        let cfg = &self.c.cfg;
        let (Some(&a_in), Some(&b_in), Some(&a_out), Some(&b_out)) = (
            cfg.dom_in.get(a as usize),
            cfg.dom_in.get(b as usize),
            cfg.dom_out.get(a as usize),
            cfg.dom_out.get(b as usize),
        ) else {
            return false;
        };
        a_in <= b_in && b_out <= a_out
    }
    fn chosen(info: &Info) -> bool {
        !info.held && info.reads != 0 && info.count != 0
    }
    fn make_copy(
        &mut self,
        address: TempId,
        at: BlockId,
        edge: bool,
    ) -> Result<(InstId, TempId), BadAlloc> {
        let def = self
            .c
            .body
            .temps
            .get(address as usize)
            .map_or(kNoId, |t| t.def);
        let Some(&orig) = self.c.body.instructions.get(def as usize) else {
            return Ok((kNoId, kNoId));
        };
        let mut copy = orig;
        copy.next = kNoId;
        if let Some((base, base_idx)) = self.root(copy.ops[0])
            && self.infos.get(base_idx).is_some_and(Self::chosen)
            && self.home(base) == self.home(address)
        {
            copy.ops[0] = self.copy_for(base, base_idx, at, edge)?;
        }
        let id = append_instruction(&mut self.c.body, copy)?;
        let r#type = self
            .c
            .body
            .temps
            .get(address as usize)
            .map_or(Type::scalar(TypeKind::Void), |t| t.r#type);
        let result = append_temp(&mut self.c.body, r#type, id)?;
        if let Some(inst) = self.c.body.instructions.get_mut(id as usize) {
            inst.result = result;
        }
        Ok((id, result))
    }
    fn copy_for(
        &mut self,
        address: TempId,
        info_idx: usize,
        at: BlockId,
        edge: bool,
    ) -> Result<Value, BadAlloc> {
        let Some(&info_snap) = self.infos.get(info_idx) else {
            return Ok(Value::temp(address));
        };
        let count = (info_snap.count as usize).min(kSites);
        for k in 0..count {
            let site = info_snap.sites[k];
            if if edge {
                !(site.edge && site.block == at)
            } else {
                site.edge || !self.dominates(site.block, at)
            } {
                continue;
            }
            if site.copy != kNoId || edge {
                return Ok(Value::temp(if site.copy == kNoId {
                    address
                } else {
                    site.copy
                }));
            }
            let (id, result) = self.make_copy(address, site.block, false)?;
            let mut after = self.tail.get(site.block as usize).copied().unwrap_or(kNoId);
            if after == kNoId {
                let body = &*self.c.body;
                let mut i = body
                    .blocks
                    .get(site.block as usize)
                    .map_or(kNoId, |b| b.first);
                while let Some(inst) = body.instructions.get(i as usize) {
                    if inst.op != Opcode::Phi {
                        break;
                    }
                    after = i;
                    i = inst.next;
                }
            }
            insert_after(&mut self.c.body, site.block, after, id);
            if let Some(slot) = self.tail.get_mut(site.block as usize) {
                *slot = id;
            }
            if let Some(info) = self.infos.get_mut(info_idx) {
                info.sites[k].copy = result;
            }
            return Ok(Value::temp(result));
        }
        Ok(Value::temp(address))
    }
    fn run(&mut self) -> Result<bool, BadAlloc> {
        // Only copied records/IDs cross edits; detached note/replaced closures
        // never hold references into vectors that recursive emissions may
        // grow, and the body is borrowed anew after each call that edits it.
        // CFG and forest retain the source snapshot until the original
        // invalidations.
        if self.c.body.layout.len() == 1 {
            return Ok(false);
        }
        self.c.ensure_cfg()?;
        find_loops(&self.c.body, &self.c.cfg, &mut self.forest)?;
        if self.forest.partial {
            return Ok(false);
        }
        map_instruction_blocks(&self.c.body, &mut self.block_of)?;
        let num_blocks = self.c.cfg.block_count as usize;
        let num_insts = self.c.body.instructions.len();
        let num_temps = self.c.body.temps.len();
        vector::assign(&mut self.info_of, num_temps, kNoId)?;
        self.infos.clear();
        // This walk reads the body and graph only.
        IndexSpace::with3(
            num_blocks,
            num_insts,
            num_temps,
            |blks, insts, tmps| -> Result<(), BadAlloc> {
                let mut alias_d = tmps.assign_opt_table(tmps, &mut self.alias)?;
                let mut info_of_d = tmps.slice_mut(&mut self.info_of);
                let body = &*self.c.body;
                let cfg = &self.c.cfg;
                let blocks_d = blks.slice(&body.blocks);
                let insts_d = insts.slice(&body.instructions);
                let temps_d = tmps.slice(&body.temps);
                let block_of_d = insts.slice(&self.block_of);
                let literals = &body.literals;
                for &block in cfg.rpo.bind(blks) {
                    let mut i = blocks_d[block].first;
                    while let Some(idx) = insts.next_link(i) {
                        let inst = &insts_d[idx];
                        if candidate_in(literals, inst) {
                            if let Some(res) = tmps.get(inst.result) {
                                info_of_d[res] = self.infos.len() as u32;
                                let defaults = Info::default();
                                let info = Info {
                                    temp: inst.result,
                                    ..defaults
                                };
                                vector::push(&mut self.infos, info)?;
                            }
                        } else if inst.op == Opcode::Copy
                            && inst.result != kNoId
                            && inst.r#type.is_pointer()
                            && inst.ops[0].is(ValueKind::Temp)
                            && let Some(op0) = tmps.get(inst.ops[0].index)
                        {
                            let t = alias_d[op0].get().unwrap_or(op0);
                            if info_of_d[t] != kNoId
                                && let Some(def_idx) = insts.next_link(temps_d[t].def)
                                && block_of_d[def_idx] == block.raw()
                                && let Some(res) = tmps.get(inst.result)
                            {
                                alias_d[res] = t.opt();
                            }
                        }
                        i = inst.next;
                    }
                }
                Ok(())
            },
        )?;
        if self.infos.is_empty() {
            return Ok(false);
        }
        let is_aarch64 = target_model_h::is_aarch64(self.c.program().target);
        let any = IndexSpace::with4(
            num_blocks,
            num_insts,
            num_temps,
            self.infos.len(),
            |blks, insts, tmps, infs| -> bool {
                let body = &*self.c.body;
                let cfg = &self.c.cfg;
                let operands = &body.operands;
                let mut ctx = AnalyzeCtx {
                    blks,
                    insts,
                    tmps,
                    infs,
                    is_aarch64,
                    blocks: blks.slice(&body.blocks),
                    instructions: insts.slice(&body.instructions),
                    temps: tmps.slice(&body.temps),
                    literals: &body.literals,
                    flags: blks.slice(&cfg.flags),
                    dom_in: blks.slice(&cfg.dom_in),
                    dom_out: blks.slice(&cfg.dom_out),
                    dropped: blks.slice(&self.forest.innermost.dropped),
                    innermost: blks.slice(&self.forest.innermost),
                    forest: &self.forest,
                    block_of: insts.slice(&self.block_of),
                    info_of: tmps.slice(&self.info_of),
                    alias: tmps.slice(&self.alias),
                    infos: infs.slice_mut(&mut self.infos),
                };
                for &raw_block in &body.layout {
                    let Some(block) = blks.get(raw_block) else {
                        continue;
                    };
                    let reachable = ctx.flags[block] & BF_REACHABLE != 0;
                    let mut i = ctx.blocks[block].first;
                    while let Some(idx) = insts.next_link(i) {
                        let inst = ctx.instructions.get_ref(idx);
                        for (k, &v) in inst.ops.iter().enumerate() {
                            if let Some((address, info_idx)) = ctx.root(v) {
                                if !reachable {
                                    ctx.infos[info_idx].held = true;
                                } else {
                                    ctx.note(address, info_idx, inst, idx, k as u32, raw_block);
                                }
                            }
                        }
                        if inst.extra_count != 0 {
                            let first = inst.extra_first as usize;
                            let end = first.wrapping_add(inst.extra_count as usize);
                            if let Some(extra) = operands.get(first..end) {
                                if inst.op != Opcode::Phi {
                                    for (k, &v) in extra.iter().enumerate() {
                                        if let Some((address, info_idx)) = ctx.root(v) {
                                            if !reachable {
                                                ctx.infos[info_idx].held = true;
                                            } else {
                                                ctx.note(
                                                    address,
                                                    info_idx,
                                                    inst,
                                                    idx,
                                                    3u32.wrapping_add(k as u32),
                                                    raw_block,
                                                );
                                            }
                                        }
                                    }
                                } else {
                                    for (p, pair) in extra.as_chunks::<2>().0.iter().enumerate() {
                                        let v = pair[1];
                                        if let Some((address, info_idx)) = ctx.root(v) {
                                            if !reachable {
                                                ctx.infos[info_idx].held = true;
                                            } else {
                                                let at = pair[0].index;
                                                ctx.note(
                                                    address,
                                                    info_idx,
                                                    inst,
                                                    idx,
                                                    3u32.wrapping_add((p as u32) * 2 + 1),
                                                    at,
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        i = inst.next;
                    }
                }
                let mut any = false;
                for k in infs.iter().rev() {
                    if !Self::chosen(&ctx.infos[k]) {
                        continue;
                    }
                    any = true;
                    let Some(temp_idx) = tmps.get(ctx.infos[k].temp) else {
                        continue;
                    };
                    let Some(def) = insts.next_link(ctx.temps[temp_idx].def) else {
                        continue;
                    };
                    let Some((base_t, base_idx)) = ctx.root(ctx.instructions[def].ops[0]) else {
                        continue;
                    };
                    let Some(def_block) = blks.get(ctx.block_of[def]) else {
                        continue;
                    };
                    if ctx.home(base_t) != Some(def_block) {
                        continue;
                    }
                    let sites = ctx.infos[k].sites;
                    let count = (ctx.infos[k].count as usize).min(kSites);
                    for &site in &sites[..count] {
                        if let Some(sb) = blks.get(site.block) {
                            ctx.outside(base_idx, sb, site.edge, def_block);
                        }
                    }
                }
                any
            },
        );
        if !any {
            return Ok(false);
        }
        self.rewrite_blocks()
    }

    fn rewrite_blocks(&mut self) -> Result<bool, BadAlloc> {
        vector::assign(&mut self.tail, self.c.body.blocks.len(), kNoId)?;
        #[repr(C)]
        #[derive(Clone, Copy)]
        struct Edge {
            from: BlockId,
            to: BlockId,
            block: BlockId,
            tail: InstId,
        }
        let mut edges: Vec<Edge> = Vec::new();
        for ri in 0..self.c.cfg.rpo.len() {
            let Some(&block) = self.c.cfg.rpo.get(ri) else {
                break;
            };
            let mut i = self
                .c
                .body
                .blocks
                .get(block as usize)
                .map_or(kNoId, |b| b.first);
            while let Some(&inst) = self.c.body.instructions.get(i as usize) {
                let t = inst.result;
                if let Some(&info_raw) = self.info_of.get(t as usize)
                    && info_raw != kNoId
                    && let Some(&info_snap) = self.infos.get(info_raw as usize)
                    && Self::chosen(&info_snap)
                {
                    let index = info_raw as usize;
                    let count = (info_snap.count as usize).min(kSites);
                    for k in 0..count {
                        let site = info_snap.sites[k];
                        if !site.edge {
                            continue;
                        }
                        let e = edges
                            .iter()
                            .position(|ed| ed.from == block && ed.to == site.block)
                            .unwrap_or(edges.len());
                        if e == edges.len() {
                            vector::push(
                                &mut edges,
                                Edge {
                                    from: block,
                                    to: site.block,
                                    block: kNoId,
                                    tail: kNoId,
                                },
                            )?;
                        }
                        let (id, result) = self.make_copy(t, site.block, true)?;
                        if let Some(edge) = edges.get_mut(e) {
                            if edge.block == kNoId {
                                edge.block = append_block(&mut self.c.body, BlockKind::Split)?;
                            }
                            insert_after(&mut self.c.body, edge.block, edge.tail, id);
                            edge.tail = id;
                        }
                        if let Some(info) = self.infos.get_mut(index) {
                            info.sites[k].copy = result;
                        }
                    }
                }
                i = self
                    .c
                    .body
                    .instructions
                    .get(i as usize)
                    .map_or(kNoId, |x| x.next);
            }
        }
        let orig_insts = self.block_of.len();
        for ri in 0..self.c.cfg.rpo.len() {
            let Some(&block) = self.c.cfg.rpo.get(ri) else {
                break;
            };
            let mut i = self
                .c
                .body
                .blocks
                .get(block as usize)
                .map_or(kNoId, |b| b.first);
            while let Some(&inst) = self.c.body.instructions.get(i as usize) {
                if (i as usize) < orig_insts {
                    let replaced = {
                        #[inline(always)]
                        |this: &mut Self,
                         v: Value,
                         at: BlockId,
                         phi: bool|
                         -> Result<Option<Value>, BadAlloc> {
                            let Some((address, info_idx)) = this.root(v) else {
                                return Ok(None);
                            };
                            if !this.infos.get(info_idx).is_some_and(Self::chosen) {
                                return Ok(None);
                            }
                            let home = this.home(address);
                            if phi && at == home {
                                return Ok(Some(this.copy_for(address, info_idx, block, true)?));
                            }
                            if at != home {
                                Ok(Some(this.copy_for(address, info_idx, at, false)?))
                            } else {
                                Ok(None)
                            }
                        }
                    };
                    let mut edited = false;
                    for k in 0..3 {
                        if let Some(v) = replaced(self, inst.ops[k], block, false)? {
                            if let Some(slot) = self.c.body.instructions.get_mut(i as usize) {
                                slot.ops[k] = v;
                            }
                            edited = true;
                        }
                    }
                    if inst.extra_count != 0 {
                        let phi = inst.op == Opcode::Phi;
                        let first = inst.extra_first;
                        let count = inst.extra_count;
                        let mut k = if phi { 1 } else { 0 };
                        while k < count {
                            let offset = first.wrapping_add(k) as usize;
                            let Some(&v) = self.c.body.operands.get(offset) else {
                                break;
                            };
                            let at = if phi {
                                self.c
                                    .body
                                    .operands
                                    .get(first.wrapping_add(k).wrapping_sub(1) as usize)
                                    .map_or(kNoId, |x| x.index)
                            } else {
                                block
                            };
                            if let Some(new_v) = replaced(self, v, at, phi)? {
                                if let Some(slot) = self.c.body.operands.get_mut(offset) {
                                    *slot = new_v;
                                }
                                edited = true;
                            }
                            k += if phi { 2 } else { 1 };
                        }
                    }
                    i = if edited {
                        self.c
                            .body
                            .instructions
                            .get(i as usize)
                            .map_or(kNoId, |x| x.next)
                    } else {
                        inst.next
                    };
                } else {
                    i = inst.next;
                }
            }
        }
        for edge in &edges {
            let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
            jump.ops[0] = Value::block(edge.to);
            let body = &mut *self.c.body;
            let term = body
                .blocks
                .get(edge.from as usize)
                .map_or(kNoId, |b| b.last);
            jump.location = body
                .instructions
                .get(term as usize)
                .map_or(0, |x| x.location);
            let id = append_instruction(&mut *body, jump)?;
            insert_after(body, edge.block, edge.tail, id);
            if let Some(term_inst) = body.instructions.get_mut(term as usize) {
                for op in &mut term_inst.ops[1..3] {
                    if op.index == edge.to {
                        *op = Value::block(edge.block);
                    }
                }
            }
            rename_phi_incoming(body, edge.to, edge.from, edge.block);
            let at = body
                .layout
                .iter()
                .position(|&b| b == edge.from)
                .map_or(body.layout.len(), |pos| pos + 1);
            vector::insert_fill(&mut body.layout, at, 1, edge.block)?;
        }
        if !edges.is_empty() {
            self.c.invalidate_cfg();
        }
        self.c.invalidate_block_of();
        self.c.invalidate_uses();
        Ok(true)
    }
}
impl Drop for AddressSinking<'_, '_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.tail));
        drop(std::mem::take(&mut self.infos));
        drop(std::mem::take(&mut self.alias));
        drop(std::mem::take(&mut self.info_of));
        drop(std::mem::take(&mut self.block_of));
        drop(std::mem::take(&mut self.forest));
    }
}

fn fold_index_scales(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut changed = false;
    // The body borrow ends before dead-code removal demands the context again.
    {
        let body = &mut *context.body;
        IndexSpace::with4(
            body.blocks.len(),
            body.instructions.len(),
            body.temps.len(),
            body.literals.len(),
            |blks, insts, tmps, lits| {
                let blocks_d = blks.slice(&body.blocks);
                let mut insts_d = insts.slice_mut(&mut body.instructions);
                let temps_d = tmps.slice(&body.temps);
                let lits_d = lits.slice(&body.literals);
                for &raw_b in &body.layout {
                    let Some(b) = blks.get(raw_b) else {
                        continue;
                    };
                    let mut i = blocks_d[b].first;
                    while let Some(idx) = insts.next_link(i) {
                        let inst = &insts_d[idx];
                        let next = inst.next;
                        i = next;
                        if inst.op != Opcode::Index
                            || storage_bytes(inst.r#type) != 1
                            || !inst.ops[1].is(ValueKind::Temp)
                        {
                            continue;
                        }
                        let Some(op1_t) = tmps.get(inst.ops[1].index) else {
                            continue;
                        };
                        let Some(def_idx) = insts.next_link(temps_d[op1_t].def) else {
                            continue;
                        };
                        let inst_result = inst.result;
                        let product = &insts_d[def_idx];
                        if product.op != Opcode::Binary || integer_bits(product.r#type.kind()) != 64
                        {
                            continue;
                        }
                        let (mut element, mut factor) = (product.ops[0], product.ops[1]);
                        let op = product.sub;
                        if op == BinaryOp::Mul.0 && element.is(ValueKind::Integer) {
                            std::mem::swap(&mut element, &mut factor);
                        }
                        if !element.is(ValueKind::Temp)
                            || !factor.is(ValueKind::Integer)
                            || (op != BinaryOp::Mul.0 && op != BinaryOp::Shl.0)
                        {
                            continue;
                        }
                        let Some(elem_t) = tmps.get(element.index) else {
                            continue;
                        };
                        if temps_d[elem_t].r#type != product.r#type {
                            continue;
                        }
                        let Some(lit_idx) = lits.get(factor.index) else {
                            continue;
                        };
                        let literal = lits_d[lit_idx].low;
                        let scale = if op == BinaryOp::Mul.0 {
                            literal
                        } else if literal < 31 {
                            1u64 << literal
                        } else {
                            0
                        };
                        if !(2..=1u64 << 30).contains(&scale) || scale & (scale - 1) != 0 {
                            continue;
                        }
                        if scale != 16
                            && let Some(next_idx) = insts.next_link(next)
                        {
                            let usage = &insts_d[next_idx];
                            let store = usage.op == Opcode::Store;
                            if (store || usage.op == Opcode::Load)
                                && usage.r#type.kind() == TypeKind::V128
                                && usage.ops[usize::from(store)] == Value::temp(inst_result)
                            {
                                continue;
                            }
                        }
                        let index = &mut insts_d[idx];
                        index.r#type = Type::object(scale, 0);
                        index.ops[1] = element;
                        index.set_index_bounds(IndexBounds::None);
                        changed = true;
                    }
                }
            },
        );
    }
    if changed {
        context.invalidate_uses();
        remove_dead_code(context)?;
    }
    Ok(changed)
}

#[inline(always)]
fn encodable_access(
    temps: &[Temp],
    literals: &[Literal],
    field: &Instruction,
    usage: &Instruction,
) -> bool {
    let store = usage.op == Opcode::Store;
    if (!store && usage.op != Opcode::Load)
        || usage.ops[usize::from(store)] != Value::temp(field.result)
    {
        return false;
    }
    let bytes = storage_bytes(usage.r#type);
    let scale = storage_bytes(field.r#type);
    if bytes == 0
        || usage.r#type.is_object()
        || (bytes > 8 && usage.r#type.kind() != TypeKind::V128)
    {
        return false;
    }
    if field.ops[1].is(ValueKind::Integer) {
        let Some(&lit) = literals.get(field.ops[1].index as usize) else {
            return false;
        };
        let offset = lit.low.wrapping_mul(scale);
        return (offset % bytes == 0 && offset / bytes < 4096) || offset.wrapping_add(256) < 512;
    }
    field.ops[1].is(ValueKind::Temp)
        && (scale == 1 || scale == bytes)
        && (bytes <= 8
            || temps
                .get(field.ops[1].index as usize)
                .is_some_and(|t| integer_bits(t.r#type.kind()) == 64))
}

fn place_memory_addresses(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    // The use counts belong to the separate context cache. The exclusive body
    // borrow starts after counting. Records are copied before any append, and
    // unlinking retains the definition records and their IDs.
    {
        context.entry_uses(Some(&SINK_ADDRESSES), true)?;
        let uses = &context.uses;
        let body = &mut *context.body;
        let mut encodable = Vec::new();
        IndexSpace::with3(
            body.blocks.len(),
            body.instructions.len(),
            body.temps.len(),
            |blks, insts, tmps| -> Result<(), BadAlloc> {
                let blocks_d = blks.slice(&body.blocks);
                let insts_d = insts.slice(&body.instructions);
                let temps_d = tmps.slice(&body.temps);
                let uses_d = tmps.slice(uses);
                let literals = &body.literals;
                let param_count = body.parameter_count;
                for &raw_block in &body.layout {
                    let Some(block) = blks.get(raw_block) else {
                        continue;
                    };
                    let mut i = blocks_d[block].first;
                    while let Some(idx) = insts.next_link(i) {
                        let usage = &insts_d[idx];
                        let id = idx.raw();
                        i = usage.next;
                        if usage.op != Opcode::Load && usage.op != Opcode::Store {
                            continue;
                        }
                        let v = usage.ops[usize::from(usage.op == Opcode::Store)];
                        if !v.is(ValueKind::Temp) || v.index < param_count {
                            continue;
                        }
                        let Some(vt) = tmps.get(v.index) else {
                            continue;
                        };
                        let Some(def_idx) = insts.next_link(temps_d[vt].def) else {
                            continue;
                        };
                        let index = &insts_d[def_idx];
                        if index.op != Opcode::Index
                            || !index.ops[0].is(ValueKind::Temp)
                            || (index.next == id && uses_d[vt] == 1)
                            || !encodable_access(temps_d.as_slice(), literals, index, usage)
                        {
                            continue;
                        }
                        if encodable.is_empty() {
                            vector::resize(&mut encodable, tmps.len(), 0u32)?;
                        }
                        if let Some(count) = encodable.get_mut(vt.usize()) {
                            *count = count.wrapping_add(1);
                        }
                    }
                }
                Ok(())
            },
        )?;
        if encodable.is_empty() {
            return Ok(false);
        }
        let changed = IndexSpace::with2(
            body.blocks.len(),
            encodable.len(),
            |blks, orig_tmps| -> Result<bool, BadAlloc> {
                let encodable_d = orig_tmps.slice(&encodable);
                let uses_d = orig_tmps.slice(uses);
                let chosen = |t: TempId| -> bool {
                    orig_tmps
                        .get(t)
                        .is_some_and(|ti| encodable_d[ti] != 0 && encodable_d[ti] == uses_d[ti])
                };
                let mut changed = false;
                for at in 0..body.layout.len() {
                    let Some(&block) = body.layout.get(at) else {
                        break;
                    };
                    let Some(b_idx) = blks.get(block) else {
                        continue;
                    };
                    let mut prev = kNoId;
                    let mut i = blks.slice(&body.blocks)[b_idx].first;
                    while let Some(&inst) = body.instructions.get(i as usize) {
                        let next = inst.next;
                        if inst.op == Opcode::Index && chosen(inst.result) {
                            unlink_after(body, block, prev, i);
                            changed = true;
                        } else {
                            let store = inst.op == Opcode::Store;
                            if store || inst.op == Opcode::Load {
                                let slot = usize::from(store);
                                let v = inst.ops[slot];
                                if v.is(ValueKind::Temp) && chosen(v.index) {
                                    let def =
                                        body.temps.get(v.index as usize).map_or(kNoId, |t| t.def);
                                    if let Some(&copied) = body.instructions.get(def as usize) {
                                        let id = append_instruction(&mut *body, copied)?;
                                        let tmp = append_temp(body, body.pointer_type(), id)?;
                                        if let Some(ni) = body.instructions.get_mut(id as usize) {
                                            ni.result = tmp;
                                        }
                                        insert_after(body, block, prev, id);
                                        if let Some(ui) = body.instructions.get_mut(i as usize) {
                                            ui.ops[slot] = Value::temp(tmp);
                                        }
                                    }
                                }
                            }
                            prev = i;
                        }
                        i = next;
                    }
                }
                Ok(changed)
            },
        )?;
        if changed {
            context.invalidate_uses();
            context.invalidate_block_of();
        }
        Ok(changed)
    }
}

fn share_index_bases(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    const K_GROUPS: usize = 8;
    const K_OFFSETS: usize = 4;
    const K_DISTANCE: u32 = 32;
    #[derive(Clone, Copy)]
    struct Group {
        base: Value,
        counter: Value,
        r#type: Type,
        anchor: InstId,
        first: u32,
        fields: [InstId; K_OFFSETS],
        offsets: [u64; K_OFFSETS],
        count: usize,
    }
    let empty_group = Group {
        base: Value::none(),
        counter: Value::none(),
        r#type: Type(0),
        anchor: kNoId,
        first: 0,
        fields: [0; K_OFFSETS],
        offsets: [0; K_OFFSETS],
        count: 0,
    };
    // The body and use cache are disjoint. Groups retain only copied values
    // and IDs, so literal growth cannot invalidate them. Both borrows end
    // before the next pass is called.
    let mut changed = false;
    {
        context.entry_uses(Some(&SINK_ADDRESSES), true)?;
        let uses = &context.uses;
        let body = &mut *context.body;
        let mut at = 0usize;
        let mut groups = [empty_group; K_GROUPS];
        while at < body.layout.len() {
            let mut pending_count = 0usize;
            IndexSpace::with3(
                body.blocks.len(),
                body.instructions.len(),
                body.temps.len(),
                |blks, insts, tmps| {
                    let blocks_d = blks.slice(&body.blocks);
                    let insts_d = insts.slice(&body.instructions);
                    let temps_d = tmps.slice(&body.temps);
                    let uses_d = tmps.slice(uses);
                    let literals = &body.literals;
                    let layout = &body.layout;
                    while let Some(&raw_block) = layout.get(at) {
                        at += 1;
                        let Some(block) = blks.get(raw_block) else {
                            continue;
                        };
                        let mut group_count = 0usize;
                        let mut position = 0u32;
                        let mut id = blocks_d[block].first;
                        while let Some(idx) = insts.next_link(id) {
                            let index = &insts_d[idx];
                            let field = idx.raw();
                            let here = position;
                            id = index.next;
                            position = position.wrapping_add(1);
                            if index.op != Opcode::Index
                                || !index.ops[0].is(ValueKind::Temp)
                                || !index.ops[1].is(ValueKind::Temp)
                            {
                                continue;
                            }
                            let Some(next_idx) = insts.next_link(index.next) else {
                                continue;
                            };
                            let Some(res_t) = tmps.get(index.result) else {
                                continue;
                            };
                            if uses_d[res_t] != 1 {
                                continue;
                            }
                            let scale = storage_bytes(index.r#type);
                            if !matches!(scale, 1 | 2 | 4 | 8)
                                || !encodable_access(
                                    temps_d.as_slice(),
                                    literals,
                                    index,
                                    &insts_d[next_idx],
                                )
                            {
                                continue;
                            }
                            let mut counter = index.ops[1];
                            let Some(ctr_t) = tmps.get(counter.index) else {
                                continue;
                            };
                            if integer_bits(temps_d[ctr_t].r#type.kind()) != 64 {
                                continue;
                            }
                            let mut offset = 0;
                            if let Some(def_idx) = insts.next_link(temps_d[ctr_t].def) {
                                let add = &insts_d[def_idx];
                                if add.op == Opcode::Binary
                                    && add.sub == BinaryOp::Add.0
                                    && add.ops[0].is(ValueKind::Temp)
                                    && add.ops[1].is(ValueKind::Integer)
                                    && uses_d[ctr_t] == 1
                                    && let Some(&lit) = literals.get(add.ops[1].index as usize)
                                {
                                    offset = lit.low;
                                    counter = add.ops[0];
                                }
                            }
                            let mut found = false;
                            for g in groups.iter_mut().take(group_count) {
                                if g.base == index.ops[0]
                                    && g.counter == counter
                                    && g.r#type == index.r#type
                                    && here.wrapping_sub(g.first) <= K_DISTANCE
                                    && offset.wrapping_mul(scale).wrapping_add(256) < 512
                                {
                                    if offset != 0
                                        && let (Some(f_slot), Some(o_slot)) =
                                            (g.fields.get_mut(g.count), g.offsets.get_mut(g.count))
                                    {
                                        *f_slot = field;
                                        *o_slot = offset;
                                        g.count += 1;
                                    }
                                    found = true;
                                    break;
                                }
                            }
                            if !found
                                && offset == 0
                                && let Some(slot) = groups.get_mut(group_count)
                            {
                                *slot = Group {
                                    base: index.ops[0],
                                    counter,
                                    r#type: index.r#type,
                                    anchor: field,
                                    first: here,
                                    fields: [0; K_OFFSETS],
                                    offsets: [0; K_OFFSETS],
                                    count: 0,
                                };
                                group_count += 1;
                            }
                        }
                        if groups.iter().take(group_count).any(|g| g.count >= 2) {
                            pending_count = group_count;
                            break;
                        }
                    }
                },
            );
            if pending_count != 0 {
                for g in groups.iter().take(pending_count) {
                    if g.count < 2 {
                        continue;
                    }
                    let count = g.count.min(K_OFFSETS);
                    for j in 0..count {
                        let bytes = g.offsets[j].wrapping_mul(storage_bytes(g.r#type)) as i64;
                        let displacement = integer_value(body, integer_literal(bytes))?;
                        let Some(result) =
                            body.instructions.get(g.anchor as usize).map(|x| x.result)
                        else {
                            continue;
                        };
                        if let Some(index) = body.instructions.get_mut(g.fields[j] as usize) {
                            index.r#type = Type::scalar(TypeKind::I8);
                            index.ops[0] = Value::temp(result);
                            index.ops[1] = displacement;
                            index.set_index_bounds(IndexBounds::None);
                        }
                    }
                    changed = true;
                }
            }
        }
    }
    if changed {
        context.invalidate_uses();
        remove_dead_code(context)?;
    }
    Ok(changed)
}

pub static SINK_ADDRESSES: PassFunction = PassFunction {
    run: sink_addresses,
};
pub fn sink_addresses(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if !context.costs.scaled_memory_operands {
        return Ok(false);
    }
    let mut changed = AddressSinking::new(context).run()?;
    if changed {
        AddressSinking::new(context).run()?;
    }
    if target_model_h::is_aarch64(context.program().target) {
        let scaled = fold_index_scales(context)?;
        let placed = place_memory_addresses(context)?;
        changed = share_index_bases(context)? || placed || scaled || changed;
    }
    if changed {
        // A new copy can dominate a use in a block that precedes its
        // definition in layout order. Non-phi uses require both orders.
        super::cfg_cleanup_cpp::restore_definition_order(context)?;
    }
    Ok(changed)
}
