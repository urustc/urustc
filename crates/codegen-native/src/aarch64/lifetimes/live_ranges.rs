use super::aarch64_lifetimes_h::{LiveRange, PhiCopy, RangeFacts, loose_values};
use super::aarch64_words::Words;
use super::function_ir_cpp::{build_cfg_light_with_no_eh, complete_cfg};
use super::function_ir_h::{BF_REACHABLE, Cfg, InstructionWindow, for_each_operand_const};
use super::loops_cpp::find_loops;
use super::loops_h::LoopForest;
use super::lowir_instruction_h::{Instruction, Value, convert_source_type, kNoId};
use super::lowir_program_h::{FunctionBody, Program};
use super::lowir_types_h::{
    BinaryOp, ConvertOp, Opcode, Type, TypeKind, ValueKind, VectorOp, integer_bits,
};
use super::machine_block_frequency_h;
use super::machine_exception_layout_h::ExceptionLayout;
use super::machine_exception_predecessors_h::exception_predecessors;
use super::machine_ssa_liveness_h::SsaLiveness;
use super::machine_ssa_segments_h::{BlockSlots, SsaSegments};
use super::phi_inputs_h::{PhiFanout, PhiWebs};
use crate::compat::indexed::{DenseSlice, DenseSliceMut, IndexSpace, ValidIdx};
use crate::compat::{BadAlloc, sort, vector};
use std::convert::Infallible;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct BlockSpan {
    first: u32,
    last: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Reads {
    definition: u32,
    block: u32,
    other: u32,
    position: u32,
    written: u32,
    phi: bool,
    incoming: bool,
}

impl Default for Reads {
    fn default() -> Self {
        Self {
            definition: kNoId,
            block: kNoId,
            other: kNoId,
            position: 0,
            written: 0,
            phi: false,
            incoming: false,
        }
    }
}

impl Reads {
    fn local(&self) -> bool {
        !self.phi
            && !self.incoming
            && (self.block == kNoId || (self.block == self.definition && self.other == kNoId))
    }
}

fn include(value: &mut LiveRange, at: u32) {
    value.first = value.first.min(at);
    value.last = value.last.max(at);
}

#[repr(C)]
struct BlockRead {
    block: u32,
    position: u32,
    previous: u32,
}

struct FunctionLiveness {
    // Drop in the C++ owner's reverse member order.
    other_reads: Vec<BlockRead>,
    reads: Vec<Reads>,
    ranges: Vec<LiveRange>,
    spans: Vec<BlockSpan>,
}

#[inline(always)]
fn read_branded<'a, 't>(
    ranges: &'a mut DenseSliceMut<'t, '_, LiveRange>,
    reads: &mut DenseSliceMut<'t, '_, Reads>,
    other_reads: &mut Vec<BlockRead>,
    id: ValidIdx<'t>,
    block: u32,
    at: u32,
) -> Result<&'a mut LiveRange, BadAlloc> {
    let range = &mut ranges[id];
    include(range, at);
    let used = &mut reads[id];
    if used.block == block {
        used.position = used.position.max(at);
        return Ok(range);
    }
    if used.block != kNoId {
        let prev_len = other_reads.len() as u32;
        crate::compat::cpp_try!(vector::push(
            other_reads,
            BlockRead {
                block: used.block,
                position: used.position,
                previous: used.other,
            }
        ));
        used.other = prev_len;
    }
    used.block = block;
    used.position = at;
    Ok(range)
}

#[cold]
#[inline(never)]
fn collect_exception_predecessors(
    body: &FunctionBody,
    exceptions: &ExceptionLayout,
    extra_first: &mut Vec<u32>,
    extra_preds: &mut Vec<u32>,
) -> Result<bool, BadAlloc> {
    crate::compat::cpp_try!(vector::assign(extra_first, body.blocks.len() + 1, 0));
    let number = |b: u32| body.layout.get(b as usize).copied().unwrap_or(0);
    let has_phi = |b: u32| {
        body.blocks
            .get(number(b) as usize)
            .and_then(|blk| body.instructions.get(blk.first as usize))
            .is_some_and(|inst| inst.op == Opcode::Phi)
    };
    let ok = crate::compat::cpp_try!(exception_predecessors(
        body,
        &exceptions.analysis,
        number,
        |_| true,
        has_phi,
        extra_first,
        extra_preds,
    ));
    Ok(!ok)
}

impl FunctionLiveness {
    fn new(body: &FunctionBody) -> Result<Self, BadAlloc> {
        let mut spans = Vec::new();
        crate::compat::cpp_try!(vector::resize(
            &mut spans,
            body.blocks.len(),
            BlockSpan::default()
        ));
        let mut ranges = Vec::new();
        crate::compat::cpp_try!(vector::resize(
            &mut ranges,
            body.temps.len(),
            LiveRange::default()
        ));
        let mut reads = Vec::new();
        crate::compat::cpp_try!(vector::resize(
            &mut reads,
            body.temps.len(),
            Reads::default()
        ));
        for (id, range) in ranges.iter_mut().enumerate() {
            range.id = id as u32;
        }
        Ok(Self {
            spans,
            ranges,
            reads,
            other_reads: Vec::new(),
        })
    }

    /// The parameters and their halves are defined before the first instruction.
    fn enter(&mut self, parameters: u32, words: &Words, entry: u32) {
        for temp in 0..parameters {
            let halves = words.received(temp).into_iter().flatten();
            for temp in [temp].into_iter().chain(halves) {
                if temp != kNoId {
                    self.reads[temp as usize].definition = entry;
                    include(&mut self.ranges[temp as usize], 0);
                }
            }
        }
    }

    /// An unused parameter needs no place, nor does a value whose halves are
    /// all in registers of their own.
    fn leave_out(&mut self, parameter_uses: &[u32], words: &Words) {
        for (&uses, range) in parameter_uses.iter().zip(&mut self.ranges) {
            if uses == 0 {
                range.first = kNoId;
            }
        }
        for temp in words.received_temps() {
            self.ranges[temp as usize].first = kNoId;
        }
    }

    fn extend(
        &mut self,
        program: &Program,
        body: &FunctionBody,
        exceptions: Option<&ExceptionLayout>,
        end: u32,
        (uses, segments): (&[u32], &mut Vec<(u32, u32)>),
        cfg: &mut Cfg,
    ) -> Result<(), BadAlloc> {
        if self.reads.iter().all(Reads::local) {
            return Ok(());
        }
        let mut extra_first = Vec::new();
        let mut extra_preds = Vec::new();
        let mut full_ranges = !body.code_labels.is_empty();
        if let Some(exceptions) = exceptions.filter(|_| !full_ranges) {
            full_ranges = crate::compat::cpp_try!(collect_exception_predecessors(
                body,
                exceptions,
                &mut extra_first,
                &mut extra_preds,
            ));
        }
        if full_ranges {
            // An exceptional or nonlocal transfer can bypass ordinary predecessors.
            for (range, used) in self.ranges.iter_mut().zip(&self.reads) {
                if !used.local() {
                    range.first = 0;
                    range.last = end;
                }
            }
            return Ok(());
        }
        crate::compat::cpp_try!(build_cfg_light_with_no_eh(program, body, cfg, true));
        let mut walk = crate::compat::cpp_try!(SsaLiveness::new(
            cfg.pred.offsets(),
            cfg.pred.targets(),
            (end as usize / 2).wrapping_add(body.layout.len()) as u64,
        ));
        if exceptions.is_some() {
            walk.exception_edges(&extra_first, &extra_preds);
        }
        let mut parts = crate::compat::cpp_try!(SsaSegments::new(body.blocks.len() as u32));
        let mut within_budget = true;
        // Both tables are created in temp order. The ranges are not sorted
        // until after extend, so their original read rows can be paired.
        IndexSpace::with2(
            body.blocks.len(),
            self.other_reads.len(),
            |blks, other_space| -> Result<(), BadAlloc> {
                let succs = cfg.succ.bind(blks, blks);
                let preds = cfg.pred.bind(blks, blks);
                let spans_d = blks.slice(&self.spans);
                let other_reads_d = other_space.slice(&self.other_reads);
                for ((range, used), &use_count) in self.ranges.iter_mut().zip(&self.reads).zip(uses)
                {
                    if used.local() {
                        continue;
                    }
                    if within_budget && let Some(def_idx) = blks.next_link(used.definition) {
                        walk.begin(use_count);
                        parts.begin();
                        let definition = def_idx.raw();
                        crate::compat::cpp_try!(parts.define(definition));
                        let mut read_block = |b, at| -> Result<(), BadAlloc> {
                            crate::compat::cpp_try!(parts.read(b, at as i32));
                            if b != definition {
                                crate::compat::cpp_try!(walk.enter(b));
                            }
                            Ok(())
                        };
                        if used.block != kNoId {
                            crate::compat::cpp_try!(read_block(used.block, used.position));
                        }
                        let mut i = used.other;
                        while let Some(oid) = other_space.next_link(i) {
                            let read = &other_reads_d[oid];
                            crate::compat::cpp_try!(read_block(read.block, read.position));
                            i = read.previous;
                        }
                        if used.phi {
                            walk.mark_entry(definition);
                            for &p in preds.row(def_idx) {
                                crate::compat::cpp_try!(parts.transfer(p.raw()));
                            }
                        }
                        within_budget = crate::compat::cpp_try!(
                            walk.propagate(definition, |b| parts.live_out(b))
                        );
                        if within_budget {
                            range.segments = segments.len() as u32;
                            let bounds = |b: u32| {
                                if let Some(bid) = blks.get(b) {
                                    let span = &spans_d[bid];
                                    BlockSlots {
                                        entry: span.first as i32,
                                        edge_write: span.last as i32,
                                        multiple_successors: succs.row_len(bid) > 1,
                                    }
                                } else {
                                    BlockSlots {
                                        entry: 0,
                                        edge_write: 0,
                                        multiple_successors: false,
                                    }
                                }
                            };
                            crate::compat::cpp_try!(parts.emit(
                                &walk,
                                definition,
                                used.written as i32,
                                used.phi,
                                bounds,
                                |_, first, last| {
                                    let (first, last) = (first as u32, last as u32);
                                    crate::compat::cpp_try!(vector::push(segments, (first, last)));
                                    include(range, first);
                                    include(range, last);
                                    Ok(())
                                },
                            ));
                            range.count =
                                segments.len().wrapping_sub(range.segments as usize) as u32;
                            continue;
                        }
                    }
                    range.first = 0;
                    range.last = end;
                }
                Ok(())
            },
        )
    }
}

pub fn block_frequencies(
    program: &Program,
    body: &FunctionBody,
    cfg: &mut Cfg,
    weights: &mut Vec<u64>,
) -> Result<(), BadAlloc> {
    crate::compat::cpp_try!(complete_cfg(cfg));
    let mut forest = LoopForest::default();
    crate::compat::cpp_try!(find_loops(body, cfg, &mut forest));
    let mut first = Vec::new();
    crate::compat::cpp_try!(vector::resize(&mut first, 1, 0));
    let mut members = Vec::new();
    for lp in &forest.loops {
        crate::compat::cpp_try!(vector::insert_copy(&mut members, &lp.blocks));
        crate::compat::cpp_try!(vector::push(&mut first, members.len() as u32));
    }
    let mut cold = Vec::new();
    crate::compat::cpp_try!(vector::resize(&mut cold, body.blocks.len(), 0));
    IndexSpace::with2(body.blocks.len(), body.instructions.len(), |blks, insts| {
        let blocks_d = blks.slice(&body.blocks);
        let insts_d = insts.slice(&body.instructions);
        let mut cold_d = blks.slice_mut(&mut cold);
        for &b_raw in &body.layout {
            let Some(b) = blks.get(b_raw) else {
                continue;
            };
            let mut i = blocks_d[b].first;
            let flag = &mut cold_d[b];
            while *flag == 0
                && let Some(iid) = insts.next_link(i)
            {
                let inst = &insts_d[iid];
                *flag = u8::from(
                    matches!(
                        inst.op,
                        Opcode::Throw | Opcode::Resume | Opcode::Unreachable
                    ) || program.rare_call(inst),
                );
                i = inst.next;
            }
        }
    });
    machine_block_frequency_h::block_frequencies::<true>(
        body,
        body.layout.first().copied().unwrap_or(0),
        (cfg.succ.offsets(), cfg.succ.targets()),
        (cfg.pred.offsets(), cfg.pred.targets()),
        (&cold, &first, &members, |b| b),
        (
            |b| {
                cfg.flags
                    .get(b as usize)
                    .is_some_and(|&f| f & BF_REACHABLE != 0)
            },
            |_, _, _, _, _, _| false,
        ),
        weights,
    )
}

pub fn spill_weights(
    program: &Program,
    body: &FunctionBody,
    cfg: &mut Cfg,
    (aliases, words): (&[u32], &Words),
    weights: &mut Vec<u64>,
) -> Result<Vec<u64>, BadAlloc> {
    let mut cost = Vec::<u64>::new();
    crate::compat::cpp_try!(vector::resize(&mut cost, body.temps.len(), 0));
    crate::compat::cpp_try!(block_frequencies(program, body, cfg, weights));
    IndexSpace::with3(
        body.blocks.len(),
        body.instructions.len(),
        body.temps.len(),
        |blks, insts, tmps| {
            let blocks_d = blks.slice(&body.blocks);
            let insts_d = insts.slice(&body.instructions);
            let weights_d = blks.slice(weights);
            let mut cost_d = tmps.slice_mut(&mut cost);
            let aliases_d = (!aliases.is_empty()).then(|| tmps.slice(tmps.validate_slice(aliases)));
            for &b_raw in &body.layout {
                let Some(b) = blks.get(b_raw) else {
                    continue;
                };
                let wb = weights_d[b];
                let mut i = blocks_d[b].first;
                while let Some(iid) = insts.next_link(i) {
                    let inst = &insts_d[iid];
                    i = inst.next;
                    if words.elided(iid.usize()) {
                        continue;
                    }
                    if let Some(res) = tmps.next_link(inst.result) {
                        if aliases_d.is_some_and(|a| a[res] != res) {
                            continue;
                        }
                        let c = &mut cost_d[res];
                        *c = c.wrapping_add(wb);
                    }
                    if inst.op == Opcode::Phi {
                        let extra_start = inst.extra_first as usize;
                        let extra_end = extra_start + inst.extra_count as usize;
                        if let Some(ops) = body.operands.get(extra_start..extra_end) {
                            for pair in ops.as_chunks::<2>().0 {
                                let v = pair[1];
                                if v.kind == ValueKind::Temp
                                    && let Some(vid) = tmps.get(v.index)
                                    && let Some(pred) = blks.get(pair[0].index)
                                {
                                    let rep = match aliases_d {
                                        Some(a) => a[vid],
                                        None => vid,
                                    };
                                    let c = &mut cost_d[rep];
                                    *c = c.wrapping_add(weights_d[pred]);
                                }
                            }
                        }
                    } else {
                        let Ok(()) = for_each_operand_const(body, inst, |v| {
                            for v in words.read(*v) {
                                if v.kind == ValueKind::Temp
                                    && let Some(vid) = tmps.get(v.index)
                                {
                                    let rep = match aliases_d {
                                        Some(a) => a[vid],
                                        None => vid,
                                    };
                                    let c = &mut cost_d[rep];
                                    *c = c.wrapping_add(wb);
                                }
                            }
                            Ok::<(), Infallible>(())
                        });
                    }
                }
            }
        },
    );
    Ok(cost)
}

// The budget is shared across both arms of a select and cyclic phis.
fn fits_unsigned(body: &FunctionBody, value: Value, bits: u32, budget: &mut u32) -> bool {
    if value.kind == ValueKind::Integer {
        return body
            .literals
            .get(value.index as usize)
            .is_some_and(|lit| lit.low >> bits == 0);
    }
    if value.kind != ValueKind::Temp || *budget == 0 {
        return false;
    }
    *budget -= 1;
    let Some(temp) = body.temps.get(value.index as usize) else {
        return false;
    };
    if !temp.r#type.is_integer() || integer_bits(temp.r#type.kind()) > 64 {
        return false;
    }
    if integer_bits(temp.r#type.kind()) <= bits {
        return true;
    }
    let Some(def) = body.instructions.get(temp.def as usize) else {
        return false;
    };
    let mut fits = |v| fits_unsigned(body, v, bits, budget);
    if def.op == Opcode::Compare {
        return true;
    }
    if def.op == Opcode::Binary {
        let op = BinaryOp(def.sub);
        if op == BinaryOp::And {
            return fits(def.ops[1]) || fits(def.ops[0]);
        }
        if op == BinaryOp::Or || op == BinaryOp::Xor {
            return fits(def.ops[0]) && fits(def.ops[1]);
        }
        if op != BinaryOp::UShr || def.ops[1].kind != ValueKind::Integer {
            return false;
        }
        let Some(lit) = body.literals.get(def.ops[1].index as usize) else {
            return false;
        };
        let shift = lit.low;
        let width = u64::from(integer_bits(def.r#type.kind()));
        return shift < width && width - shift <= u64::from(bits);
    }
    if def.op == Opcode::Select {
        return fits(def.ops[1]) && fits(def.ops[2]);
    }
    if def.op == Opcode::Copy
        || (def.op == Opcode::Convert
            && matches!(ConvertOp(def.sub), ConvertOp::ZExt | ConvertOp::Trunc))
    {
        return fits(def.ops[0]);
    }
    if def.op != Opcode::Phi || def.extra_count == 0 || def.extra_count > 16 {
        return false;
    }
    let extra_start = def.extra_first as usize;
    let extra_end = extra_start + def.extra_count as usize;
    if let Some(ops) = body.operands.get(extra_start..extra_end) {
        for pair in ops.as_chunks::<2>().0 {
            if !fits(pair[1]) {
                return false;
            }
        }
    }
    true
}

#[inline(always)]
fn lane_bound_shape<'i, 't>(
    insts: IndexSpace<'i>,
    tmps: IndexSpace<'t>,
    insts_d: DenseSlice<'i, '_, Instruction>,
    merge: &Instruction,
    reads: DenseSlice<'t, '_, u32>,
) -> bool {
    let op = VectorOp(merge.sub);
    let wide = op == VectorOp::Minpd || op == VectorOp::Maxpd;
    if merge.op != Opcode::Vector || (!wide && op != VectorOp::Minps && op != VectorOp::Maxps) {
        return false;
    }
    let Some(next_id) = insts.next_link(merge.next) else {
        return false;
    };
    let Some(res_id) = tmps.next_link(merge.result) else {
        return false;
    };
    if reads[res_id] != 1 {
        return false;
    }
    let extract = &insts_d[next_id];
    extract.op == Opcode::Vector
        && VectorOp(extract.sub)
            == if wide {
                VectorOp::Tof64
            } else {
                VectorOp::Tof32
            }
        && extract.ops[0] == Value::temp(merge.result)
}

fn lane_reads(
    body: &FunctionBody,
    reads: &mut Vec<u32>,
    bounds: &mut Vec<u32>,
) -> Result<(), BadAlloc> {
    crate::compat::cpp_try!(vector::assign(reads, body.temps.len(), 0));
    crate::compat::cpp_try!(vector::assign(bounds, body.temps.len(), 0));
    IndexSpace::with3(
        body.blocks.len(),
        body.instructions.len(),
        body.temps.len(),
        |blks, insts, tmps| {
            let blocks_d = blks.slice(&body.blocks);
            let insts_d = insts.slice(&body.instructions);
            let layout_d = blks.validate_slice(&body.layout);
            let mut reads_d = tmps.slice_mut(reads);
            for &b in layout_d {
                let mut i = blocks_d[b].first;
                while let Some(iid) = insts.next_link(i) {
                    let inst = &insts_d[iid];
                    let Ok(()) = for_each_operand_const(body, inst, |v| {
                        if v.kind == ValueKind::Temp
                            && let Some(vid) = tmps.get(v.index)
                        {
                            let count = &mut reads_d[vid];
                            *count = count.wrapping_add(1);
                        }
                        Ok::<(), Infallible>(())
                    });
                    i = inst.next;
                }
            }
            let reads_s = reads_d.into_shared();
            let mut bounds_d = tmps.slice_mut(bounds);
            for &b in layout_d {
                let mut i = blocks_d[b].first;
                while let Some(iid) = insts.next_link(i) {
                    let inst = &insts_d[iid];
                    if lane_bound_shape(insts, tmps, insts_d, inst, reads_s) {
                        for v in &inst.ops[..2] {
                            if v.kind == ValueKind::Temp
                                && let Some(vid) = tmps.get(v.index)
                            {
                                let count = &mut bounds_d[vid];
                                *count = count.wrapping_add(1);
                            }
                        }
                    }
                    i = inst.next;
                }
            }
        },
    );
    Ok(())
}

pub fn scalar_aliases(body: &FunctionBody) -> Result<Vec<u32>, BadAlloc> {
    let mut parent = Vec::new();
    let mut reads = Vec::new();
    let mut bounds = Vec::new();
    let mut loose = Vec::new();
    let instructions = InstructionWindow::new(body);
    crate::compat::cpp_try!(IndexSpace::with(
        body.temps.len(),
        |tmps| -> Result<(), BadAlloc> {
            let temps = tmps.slice(&body.temps);
            let start = body.parameter_count.min(tmps.len_u32());
            for id in tmps.range(start, tmps.len_u32()) {
                let temp = &temps[id];
                let Some(inst) = instructions.link(temp.def) else {
                    continue;
                };
                let view = inst.op == Opcode::Vector
                    && matches!(VectorOp(inst.sub), VectorOp::Fromf64 | VectorOp::Fromf32);
                if inst.ops[0].kind != ValueKind::Temp
                    || inst.result != id.raw()
                    || (inst.op != Opcode::Copy && inst.op != Opcode::Convert && !view)
                {
                    continue;
                }
                let Some(src) = tmps.get(inst.ops[0].index) else {
                    continue;
                };
                let from = temps[src].r#type;
                if view {
                    let kind = if inst.sub == VectorOp::Fromf64.0 {
                        TypeKind::F64
                    } else {
                        TypeKind::F32
                    };
                    if src >= id || from != Type::scalar(kind) {
                        continue;
                    }
                    if reads.len() != tmps.len() {
                        crate::compat::cpp_try!(lane_reads(body, &mut reads, &mut bounds));
                    }
                    let reads_d = tmps.slice(&reads);
                    let bounds_d = tmps.slice(&bounds);
                    if reads_d[id] == 0
                        || bounds_d[id] != reads_d[id]
                        || reads_d[id].wrapping_add(reads_d[src]) < 3
                    {
                        continue;
                    }
                } else if inst.op == Opcode::Copy {
                    if src >= id
                        || from != inst.r#type
                        || !(from.is_integer() || from.is_pointer())
                        || integer_bits(from.kind()) > 64
                    {
                        continue;
                    }
                } else if inst.sub == ConvertOp::Trunc.0 {
                    let bits = integer_bits(inst.r#type.kind());
                    let mut budget = 16;
                    if bits == 0
                        || bits >= 64
                        || !from.is_integer()
                        || integer_bits(from.kind()) > 64
                        || from != convert_source_type(inst)
                    {
                        continue;
                    }
                    if !fits_unsigned(body, inst.ops[0], bits, &mut budget) {
                        if src >= id {
                            continue;
                        }
                        if loose.is_empty() {
                            loose = crate::compat::cpp_try!(loose_values(body, &[], true));
                        }
                        if loose.get(id.usize()).copied().unwrap_or(0) == 0 {
                            continue;
                        }
                    }
                } else if inst.sub != ConvertOp::ZExt.0
                    || from != convert_source_type(inst)
                    || !from.is_integer()
                    || !inst.r#type.is_integer()
                    || integer_bits(inst.r#type.kind()) > 64
                    || integer_bits(from.kind()) >= integer_bits(inst.r#type.kind())
                {
                    continue;
                }
                if parent.len() != tmps.len() {
                    crate::compat::cpp_try!(vector::resize(&mut parent, tmps.len(), 0));
                    for (t, self_parent) in parent.iter_mut().enumerate() {
                        *self_parent = t as u32;
                    }
                }
                tmps.slice_mut(&mut parent)[id] = src.raw();
            }
            if parent.len() == tmps.len() {
                let mut parent_d = tmps.slice_mut(&mut parent);
                for id in tmps.iter() {
                    let mut p = parent_d[id];
                    while let Some(pi) = tmps.get(p) {
                        let gp = parent_d[pi];
                        if gp == p {
                            break;
                        }
                        parent_d[id] = gp;
                        p = gp;
                    }
                }
            }
            Ok(())
        }
    ));
    Ok(parent)
}

pub fn live_ranges(
    (program, body): (&Program, &FunctionBody),
    exceptions: Option<&ExceptionLayout>,
    (uses, calls, segments): (&mut Vec<u32>, &mut Vec<u32>, &mut Vec<(u32, u32)>),
    cfg: &mut Cfg,
    (webs, entries, facts): (&mut PhiWebs, &mut Vec<u32>, &mut RangeFacts),
    (aliases, words): (&[u32], &Words),
    separate_shared_inputs: bool,
) -> Result<Vec<LiveRange>, BadAlloc> {
    let mut plan = crate::compat::cpp_try!(FunctionLiveness::new(body));
    crate::compat::cpp_try!(vector::assign(uses, body.temps.len(), 0));
    let entry = body.layout.first().copied().unwrap_or(0);
    plan.enter(body.parameter_count, words, entry);
    // Reads precede writes at an instruction. The block end includes phi transfers.
    let mut at = 2u32;
    crate::compat::cpp_try!(IndexSpace::with3(
        body.blocks.len(),
        body.instructions.len(),
        body.temps.len(),
        |blks, insts, tmps| -> Result<(), BadAlloc> {
            let blocks_d = blks.slice(&body.blocks);
            let insts_d = insts.slice(&body.instructions);
            let layout_d = blks.validate_slice(&body.layout);
            let aliases_d = (!aliases.is_empty()).then(|| tmps.slice(tmps.validate_slice(aliases)));
            let mut spans_d = blks.slice_mut(&mut plan.spans);
            let mut reads_d = tmps.slice_mut(&mut plan.reads);
            let mut ranges_d = tmps.slice_mut(&mut plan.ranges);
            let mut uses_d = tmps.slice_mut(uses.as_mut_slice());
            let other_reads = &mut plan.other_reads;
            for &b in layout_d {
                let b_raw = b.raw();
                let block_first = if b_raw == entry { 0 } else { at };
                spans_d[b].first = block_first;
                let mut i = blocks_d[b].first;
                while let Some(iid) = insts.next_link(i) {
                    let inst = &insts_d[iid];
                    let res_idx = tmps.next_link(inst.result);
                    let keep = !words.elided(iid.usize())
                        && match res_idx {
                            None => true,
                            Some(r) => match aliases_d {
                                Some(a) => a[r] == r,
                                None => true,
                            },
                        };
                    if keep {
                        if inst.op == Opcode::Call {
                            crate::compat::cpp_try!(vector::push(calls, at));
                        }
                        if let Some(r) = res_idx {
                            let def = &mut reads_d[r];
                            def.definition = b_raw;
                            def.phi = inst.op == Opcode::Phi;
                            def.written = if def.phi {
                                block_first
                            } else {
                                at.wrapping_add(1)
                            };
                            include(&mut ranges_d[r], def.written);
                            for word in words.received(r.raw()).into_iter().flatten() {
                                if let Some(word) = tmps.next_link(word) {
                                    let def = &mut reads_d[word];
                                    def.definition = b_raw;
                                    def.written = at.wrapping_add(1);
                                    include(&mut ranges_d[word], def.written);
                                }
                            }
                        }
                        if inst.op != Opcode::Phi {
                            let is_vec_addr = !matches!(
                                inst.op,
                                Opcode::Vector
                                    | Opcode::Call
                                    | Opcode::Return
                                    | Opcode::Store
                                    | Opcode::Copy
                            );
                            crate::compat::cpp_try!(for_each_operand_const(
                                body,
                                inst,
                                #[inline(always)]
                                |v| {
                                    for v in words.read(*v) {
                                        if v.kind == ValueKind::Temp
                                            && let Some(vid) = tmps.get(v.index)
                                        {
                                            let id = match aliases_d {
                                                Some(a) => a[vid],
                                                None => vid,
                                            };
                                            let count = &mut uses_d[vid];
                                            *count = count.wrapping_add(1);
                                            if id != vid {
                                                let rcount = &mut uses_d[id];
                                                *rcount = rcount.wrapping_add(1);
                                            }
                                            let range = crate::compat::cpp_try!(read_branded(
                                                &mut ranges_d,
                                                &mut reads_d,
                                                other_reads,
                                                id,
                                                b_raw,
                                                at,
                                            ));
                                            range.vector_address |= is_vec_addr;
                                        }
                                    }
                                    Ok(())
                                }
                            ));
                        }
                    }
                    i = inst.next;
                    at = at.wrapping_add(2);
                }
                spans_d[b].last = at.wrapping_add(1);
                at = at.wrapping_add(2);
            }
            // The layout can put a phi before its backedge.
            let mut fanout = PhiFanout::default();
            for &b in layout_d {
                let b_raw = b.raw();
                let mut indexed = false;
                let first = blocks_d[b].first;
                let mut i = first;
                while let Some(iid) = insts.next_link(i) {
                    let phi = &insts_d[iid];
                    if phi.op != Opcode::Phi {
                        break;
                    }
                    let check_fanout = separate_shared_inputs
                        && (phi.r#type.is_pointer() || phi.r#type.kind() == TypeKind::F64)
                        && (i != first
                            || insts
                                .next_link(phi.next)
                                .is_some_and(|nid| insts_d[nid].op == Opcode::Phi));
                    if check_fanout && !indexed {
                        crate::compat::cpp_try!(fanout.read(body, b_raw, |v| {
                            if v.kind == ValueKind::Temp {
                                let id = match aliases_d {
                                    Some(a) => {
                                        tmps.get(v.index).map_or(v.index, |vid| a[vid].raw())
                                    }
                                    None => v.index,
                                };
                                Value::temp(id)
                            } else {
                                v
                            }
                        }));
                        indexed = true;
                    }
                    let Some(phi_res) = tmps.get(phi.result) else {
                        i = phi.next;
                        continue;
                    };
                    let extra_start = phi.extra_first as usize;
                    let extra_end = extra_start + phi.extra_count as usize;
                    if let Some(ops) = body.operands.get(extra_start..extra_end) {
                        for pair in ops.as_chunks::<2>().0 {
                            let pred = pair[0].index;
                            let v = pair[1];
                            if v.kind == ValueKind::Temp
                                && let Some(vid) = tmps.get(v.index)
                                && let Some(pred_idx) = blks.get(pred)
                            {
                                let id = match aliases_d {
                                    Some(a) => a[vid],
                                    None => vid,
                                };
                                let id_raw = id.raw();
                                let count = &mut uses_d[vid];
                                *count = count.wrapping_add(1);
                                if id != vid {
                                    let rcount = &mut uses_d[id];
                                    *rcount = rcount.wrapping_add(1);
                                }
                                let pred_last = spans_d[pred_idx].last.wrapping_sub(1);
                                crate::compat::cpp_try!(read_branded(
                                    &mut ranges_d,
                                    &mut reads_d,
                                    other_reads,
                                    id,
                                    pred,
                                    pred_last,
                                ));
                                if !check_fanout || !fanout.contains(pred, id_raw) {
                                    if webs.empty() {
                                        crate::compat::cpp_try!(
                                            webs.reset(body.temps.len() as u32)
                                        );
                                    }
                                    webs.join(id_raw, phi.result);
                                    ranges_d[id].affinity = phi.result;
                                    ranges_d[phi_res].affinity = id_raw;
                                    crate::compat::cpp_try!(vector::push(
                                        &mut facts.copies,
                                        PhiCopy {
                                            source: id_raw,
                                            phi: phi.result,
                                            from: pred,
                                            to: b_raw,
                                        }
                                    ));
                                }
                                reads_d[id].incoming = true;
                            }
                        }
                    }
                    i = phi.next;
                }
            }
            Ok(())
        }
    ));
    if body.layout.len() > 1
        || body
            .blocks
            .get(entry as usize)
            .and_then(|blk| body.instructions.get(blk.first as usize))
            .is_some_and(|inst| inst.op == Opcode::Phi)
    {
        crate::compat::cpp_try!(plan.extend(program, body, exceptions, at, (uses, segments), cfg));
    }
    plan.leave_out(&uses[..body.parameter_count as usize], words);
    if !webs.empty() && !segments.is_empty() && exceptions.is_none() && body.code_labels.is_empty()
    {
        crate::compat::cpp_try!(record_entry_positions(body, &plan, entries));
    }
    crate::compat::cpp_try!(record_landing_positions(exceptions, facts, &plan));
    Ok(plan.ranges)
}

fn record_landing_positions(
    exceptions: Option<&ExceptionLayout>,
    facts: &mut RangeFacts,
    plan: &FunctionLiveness,
) -> Result<(), BadAlloc> {
    if let Some(exceptions) = exceptions {
        for &block in &exceptions.landing_blocks {
            if let Some(span) = plan.spans.get(block as usize) {
                crate::compat::cpp_try!(vector::push(&mut facts.landings, span.first));
            }
        }
        sort::sort(&mut facts.landings, |a, b| a < b);
    }

    Ok(())
}

fn record_entry_positions(
    body: &FunctionBody,
    plan: &FunctionLiveness,
    entries: &mut Vec<u32>,
) -> Result<(), BadAlloc> {
    crate::compat::cpp_try!(vector::resize(entries, body.blocks.len(), 0));
    IndexSpace::with(body.blocks.len(), |blks| {
        let spans_d = blks.slice(&plan.spans);
        let mut entries_d = blks.slice_mut(entries);
        for &block in &body.layout {
            if let Some(b) = blks.get(block) {
                entries_d[b] = spans_d[b].first;
            }
        }
    });

    Ok(())
}
