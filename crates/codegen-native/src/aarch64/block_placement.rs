#![forbid(unsafe_code)]
//! Translation of dev/src/aarch64/block_placement.cpp.

use super::aarch64_mir_h::BranchEstimate;
use super::aarch64_selector_h::{EdgeQueries, Selector};
use super::function_ir_cpp::phi_incoming;
use super::lowir_instruction_h::{BlockId, Instruction, Value, kNoId};
use super::lowir_program_h::{FunctionBody, Program};
use super::lowir_types_h::{
    BinaryOp, BranchPrediction, ComparePredicate, ConvertOp, IF_VOLATILE, Opcode, ValueKind,
    is_terminator,
};
use super::machine_block_layout_h::{
    LoopChains, PlacementGraph, PlacementLoops, find_placement_loops, kNoBlock,
    placement_frequencies,
};
use crate::compat::indexed::{DenseSlice, IndexSpace};
use crate::compat::{BadAlloc, sequence, vector};

#[repr(C)]
#[derive(Clone, Copy)]
struct LayoutBlock {
    terminator: Opcode,
    position: u32,
    calls: bool,
    cold: bool,
}

fn bit_update_share(body: &FunctionBody, branch: &Instruction, from: BlockId) -> u32 {
    let producer = |value: Value| {
        if !value.is(ValueKind::Temp) {
            return None;
        }
        let def = body.temps.get(value.index as usize)?.def;
        if def == kNoId {
            return None;
        }
        body.instructions.get(def as usize)
    };
    let mut test = producer(branch.ops[0]);
    let mut zero_is_true = false;
    if let Some(cmp) = test
        && cmp.op == Opcode::Compare
        && cmp.ops[1].is(ValueKind::Integer)
        && body
            .literals
            .get(cmp.ops[1].index as usize)
            .is_some_and(|lit| lit.low == 0)
    {
        let predicate = ComparePredicate(cmp.sub);
        if predicate != ComparePredicate::Eq && predicate != ComparePredicate::Ne {
            return 0;
        }
        zero_is_true = predicate == ComparePredicate::Eq;
        test = producer(cmp.ops[0]);
    }
    let Some(test) = test else {
        return 0;
    };
    if test.op != Opcode::Binary
        || test.sub != BinaryOp::And.0
        || !test.ops[1].is(ValueKind::Integer)
    {
        return 0;
    }
    let Some(mask_lit) = body.literals.get(test.ops[1].index as usize) else {
        return 0;
    };
    let mask = mask_lit.low;
    let clear = branch.ops[if zero_is_true { 1 } else { 2 }].index;
    let join = branch.ops[if zero_is_true { 2 } else { 1 }].index;
    let Some(clear_blk) = body.blocks.get(clear as usize) else {
        return 0;
    };
    let Some(jump) = body.instructions.get(clear_blk.last as usize) else {
        return 0;
    };
    if mask == 0
        || mask & (mask - 1) != 0
        || jump.op != Opcode::Jump
        || jump.ops[0] != Value::block(join)
    {
        return 0;
    }
    let mut state = test.ops[0];
    if let Some(extension) = producer(state)
        && extension.op == Opcode::Convert
        && extension.sub == ConvertOp::ZExt.0
    {
        state = extension.ops[0];
    }
    let Some(join_blk) = body.blocks.get(join as usize) else {
        return 0;
    };
    let mut i = join_blk.first;
    while let Some(phi) = body.instructions.get(i as usize) {
        if phi.op != Opcode::Phi {
            break;
        }
        if phi.r#type.is_integer() && phi_incoming(body, phi, from) == state {
            let mut update = phi_incoming(body, phi, clear);
            if let Some(choice) = producer(update)
                && choice.op == Opcode::Select
            {
                if choice.ops[2] == state {
                    update = choice.ops[1];
                } else if choice.ops[1] == state {
                    update = choice.ops[2];
                }
            }
            if let Some(set) = producer(update)
                && set.op == Opcode::Binary
                && set.sub == BinaryOp::Or.0
                && set.ops[0] == state
                && set.ops[1].is(ValueKind::Integer)
                && body
                    .literals
                    .get(set.ops[1].index as usize)
                    .is_some_and(|lit| lit.low == mask)
            {
                return if zero_is_true { 704 } else { 296 };
            }
        }
        i = phi.next;
    }
    0
}

fn loop_share(loops: &PlacementLoops, at: u32, yes: u32, no: u32, slot: usize) -> u32 {
    let (back_yes, back_no) = match loops.back.get(slot..).and_then(|s| s.first_chunk::<2>()) {
        Some(&[y, n]) => (y != 0, n != 0),
        None => (false, false),
    };
    if back_yes != back_no {
        let (header, other) = if back_yes { (yes, no) } else { (no, yes) };
        if let Some(&inner_header) = loops.innermost.get(header as usize)
            && !loops.contains(inner_header, other)
        {
            return if back_yes { 880 } else { 120 };
        }
    }
    let inner = loops
        .innermost
        .get(at as usize)
        .copied()
        .unwrap_or(kNoBlock);
    if inner != kNoBlock {
        let yes_exits = !loops.contains(inner, yes);
        let no_exits = !loops.contains(inner, no);
        if yes_exits != no_exits {
            return if yes_exits { 120 } else { 880 };
        }
    }
    let enters = |header, other| {
        if !loops.is_header(header) {
            return false;
        }
        let Some(&r#loop) = loops.innermost.get(header as usize) else {
            return false;
        };
        !loops.contains(r#loop, at) && !loops.contains(r#loop, other)
    };
    let yes_enters = enters(yes, no);
    let no_enters = enters(no, yes);
    if yes_enters != no_enters {
        return if yes_enters { 700 } else { 300 };
    }
    0
}

fn nan_test_share(body: &FunctionBody, branch: &Instruction) -> u32 {
    let condition = branch.ops[0];
    if !condition.is(ValueKind::Temp) {
        return 0;
    }
    let Some(temp) = body.temps.get(condition.index as usize) else {
        return 0;
    };
    let Some(cmp) = body.instructions.get(temp.def as usize) else {
        return 0;
    };
    if cmp.op != Opcode::Compare
        || !cmp.r#type.is_float()
        || !cmp.ops[0].is(ValueKind::Temp)
        || !cmp.ops[1].is(ValueKind::Temp)
        || cmp.ops[0].index != cmp.ops[1].index
    {
        return 0;
    }
    let pred = ComparePredicate(cmp.sub);
    if pred == ComparePredicate::Ne {
        8
    } else if pred == ComparePredicate::Eq {
        992
    } else {
        0
    }
}

fn true_share(
    body: &FunctionBody,
    branch: &Instruction,
    blocks: &[LayoutBlock],
    from: BlockId,
    loops: &PlacementLoops,
    slot: usize,
) -> u32 {
    let prediction = BranchPrediction(branch.sub);
    if prediction != BranchPrediction::None {
        return if prediction == BranchPrediction::Likely {
            992
        } else {
            8
        };
    }
    let (Some(yes), Some(no), Some(from_blk)) = (
        blocks.get(branch.ops[1].index as usize),
        blocks.get(branch.ops[2].index as usize),
        blocks.get(from as usize),
    ) else {
        return 500;
    };
    if yes.cold != no.cold {
        return if yes.cold { 8 } else { 992 };
    }
    let position = from_blk.position;
    let looped = loop_share(loops, position, yes.position, no.position, slot);
    if looped != 0 {
        return looped;
    }
    let share = if !yes.calls && !no.calls {
        bit_update_share(body, branch, from)
    } else {
        0
    };
    if share != 0 {
        return share;
    }
    let nan = nan_test_share(body, branch);
    if nan != 0 {
        return nan;
    }
    let outside_loop = loops
        .innermost
        .get(position as usize)
        .copied()
        .unwrap_or(kNoBlock)
        == kNoBlock;
    if yes.position == position + 1 && outside_loop {
        return if no.calls && !yes.calls && no.terminator == Opcode::Jump {
            768
        } else {
            320
        };
    }
    if yes.calls != no.calls {
        return if yes.calls { 256 } else { 672 };
    }
    let condition = branch.ops[0];
    let definition = if condition.is(ValueKind::Temp) {
        body.temps
            .get(condition.index as usize)
            .map_or(kNoId, |t| t.def)
    } else {
        kNoId
    };
    if let Some(cmp) = body.instructions.get(definition as usize) {
        let pred = ComparePredicate(cmp.sub);
        let equality = pred == ComparePredicate::Eq || pred == ComparePredicate::Ne;
        if cmp.op == Opcode::Compare && cmp.ops[1].is(ValueKind::Integer) {
            let zero = body
                .literals
                .get(cmp.ops[1].index as usize)
                .is_some_and(|lit| lit.low == 0);
            if cmp.r#type.is_pointer() && zero {
                return if pred == ComparePredicate::Eq {
                    128
                } else if pred == ComparePredicate::Ne {
                    872
                } else {
                    500
                };
            }
            if !zero && equality {
                return if pred == ComparePredicate::Eq {
                    320
                } else {
                    680
                };
            }
        }
        if cmp.op == Opcode::Compare
            && equality
            && cmp.ops[0].is(ValueKind::Temp)
            && cmp.ops[1].is(ValueKind::Temp)
            && (cmp.r#type.is_pointer() || cmp.r#type.is_integer())
        {
            return if pred == ComparePredicate::Eq {
                320
            } else {
                680
            };
        }
    }
    if yes.terminator != no.terminator
        && (yes.terminator == Opcode::Branch || no.terminator == Opcode::Branch)
        && outside_loop
    {
        return if yes.terminator == Opcode::Branch {
            600
        } else {
            400
        };
    }
    500
}

fn successor_graph(
    body: &FunctionBody,
    blocks: &[LayoutBlock],
    graph: &mut PlacementGraph,
) -> Result<(), BadAlloc> {
    graph.succ_first.clear();
    graph.succs.clear();
    IndexSpace::with2(
        body.blocks.len(),
        body.instructions.len(),
        |blks, insts| -> Result<(), BadAlloc> {
            let body_blocks = blks.slice(&body.blocks);
            let body_insts = insts.slice(&body.instructions);
            let layout_blocks = blks.slice(blocks);
            for &b_raw in &body.layout {
                let slot = graph.succs.len() as u32;
                vector::push(&mut graph.succ_first, slot)?;
                let Some(b) = blks.get(b_raw) else {
                    continue;
                };
                let Some(last) = insts.next_link(body_blocks[b].last) else {
                    continue;
                };
                let term = &body_insts[last];
                if term.op == Opcode::Jump {
                    if let Some(t) = blks.get(term.ops[0].index) {
                        vector::push(&mut graph.succs, layout_blocks[t].position)?;
                    }
                } else if term.op == Opcode::Branch {
                    if let Some(t) = blks.get(term.ops[1].index) {
                        vector::push(&mut graph.succs, layout_blocks[t].position)?;
                    }
                    if let Some(t) = blks.get(term.ops[2].index) {
                        vector::push(&mut graph.succs, layout_blocks[t].position)?;
                    }
                } else if term.op == Opcode::Switch {
                    if let Some(t) = blks.get(term.ops[1].index) {
                        vector::push(&mut graph.succs, layout_blocks[t].position)?;
                    }
                    let start = term.extra_first as usize;
                    let end = start + term.extra_count as usize;
                    if let Some(extras) = body.operands.get(start..end) {
                        for pair in extras.as_chunks::<2>().0 {
                            if let Some(t) = blks.get(pair[1].index) {
                                vector::push(&mut graph.succs, layout_blocks[t].position)?;
                            }
                        }
                    }
                }
            }
            Ok(())
        },
    )?;
    let end = graph.succs.len() as u32;
    vector::push(&mut graph.succ_first, end)
}

// The original lambdas share a selector; Rust passes its disjoint query
// borrow explicitly so each call can briefly borrow the same phi cache.
fn short_test<Context>(
    body: &FunctionBody,
    b: BlockId,
    empty: &impl Fn(&mut Context, BlockId, BlockId) -> Result<bool, BadAlloc>,
    context: &mut Context,
) -> Result<bool, BadAlloc> {
    let Some(block) = body.blocks.get(b as usize) else {
        return Ok(false);
    };
    let Some(term) = body.instructions.get(block.last as usize) else {
        return Ok(false);
    };
    if term.op != Opcode::Branch
        || term.ops[1].index == term.ops[2].index
        || !empty(context, b, term.ops[1].index)?
        || !empty(context, b, term.ops[2].index)?
    {
        return Ok(false);
    }
    let mut count = 0;
    let mut i = block.first;
    while i != block.last {
        let Some(inst) = body.instructions.get(i as usize) else {
            return Ok(false);
        };
        if inst.op != Opcode::Phi && inst.op != Opcode::Index && inst.op != Opcode::Convert {
            let plain = inst.op == Opcode::Binary
                || inst.op == Opcode::Compare
                || inst.op == Opcode::Copy
                || (inst.op == Opcode::Load
                    && inst.flags & IF_VOLATILE.0 == 0
                    && !inst.r#type.is_object()
                    && !inst.r#type.is_vector());
            if !plain {
                return Ok(false);
            }
            count += 1;
            if count > 4 {
                return Ok(false);
            }
        }
        i = inst.next;
    }
    Ok(true)
}

#[derive(Clone, Copy)]
struct CostViews<'pos, 'edge, 'blk, 'a> {
    pos_sp: IndexSpace<'pos>,
    edge_sp: IndexSpace<'edge>,
    blk_sp: IndexSpace<'blk>,
    layout: DenseSlice<'pos, 'a, BlockId>,
    frequency: DenseSlice<'pos, 'a, u64>,
    succ_first: DenseSlice<'pos, 'a, u32>,
    copyable: DenseSlice<'pos, 'a, u8>,
    succs: DenseSlice<'edge, 'a, u32>,
    shares: DenseSlice<'edge, 'a, u32>,
    back: DenseSlice<'edge, 'a, u8>,
    shared: Option<DenseSlice<'edge, 'a, u8>>,
    blocks: DenseSlice<'blk, 'a, LayoutBlock>,
    deferrable: bool,
}

struct Placement<'a, EmptyEdge, EarlyMoves, SharedMove> {
    shared_: Vec<u8>,
    copyable_: Vec<u8>,
    frequency_: Vec<u64>,
    shares_: Vec<u32>,
    loops_: PlacementLoops,
    graph_: PlacementGraph,
    blocks_: Vec<LayoutBlock>,
    deferrable_: bool,
    n_: u32,
    shared_move_: SharedMove,
    early_: EarlyMoves,
    empty_: EmptyEdge,
    body_: &'a FunctionBody,
    program_: &'a Program,
}

impl<'a, EmptyEdge, EarlyMoves, SharedMove> Placement<'a, EmptyEdge, EarlyMoves, SharedMove> {
    fn new(
        program: &'a Program,
        body: &'a FunctionBody,
        empty: EmptyEdge,
        early: EarlyMoves,
        shared: SharedMove,
        deferrable: bool,
    ) -> Self {
        Self {
            program_: program,
            body_: body,
            empty_: empty,
            early_: early,
            shared_move_: shared,
            n_: body.layout.len() as u32,
            deferrable_: deferrable,
            blocks_: Vec::new(),
            graph_: PlacementGraph::default(),
            loops_: PlacementLoops::default(),
            shares_: Vec::new(),
            frequency_: Vec::new(),
            copyable_: Vec::new(),
            shared_: Vec::new(),
        }
    }

    fn order<Context>(
        &mut self,
        frequency: &mut Vec<u64>,
        branches: &mut Vec<BranchEstimate>,
        context: &mut Context,
    ) -> Result<Vec<BlockId>, BadAlloc>
    where
        EmptyEdge: Fn(&mut Context, BlockId, BlockId) -> Result<bool, BadAlloc>,
        EarlyMoves: Fn(&mut Context, BlockId, BlockId, BlockId) -> Result<bool, BadAlloc>,
        SharedMove: Fn(&mut Context, BlockId, BlockId) -> Result<bool, BadAlloc>,
    {
        if !self.describe(context)? {
            return Ok(Vec::new());
        }
        vector::assign(frequency, self.body_.blocks.len(), 0)?;
        vector::assign(branches, self.body_.blocks.len(), BranchEstimate::default())?;
        IndexSpace::with2(
            self.body_.blocks.len(),
            self.body_.instructions.len(),
            |blks, insts| {
                let body_blocks = blks.slice(&self.body_.blocks);
                let body_insts = insts.slice(&self.body_.instructions);
                let mut freq_out = blks.slice_mut(frequency);
                let mut br_out = blks.slice_mut(branches);
                for ((&b_raw, &freq), &slot) in self
                    .body_
                    .layout
                    .iter()
                    .zip(&self.frequency_)
                    .zip(&self.graph_.succ_first)
                {
                    let Some(b) = blks.get(b_raw) else {
                        continue;
                    };
                    freq_out[b] = freq;
                    let Some(last) = insts.next_link(body_blocks[b].last) else {
                        continue;
                    };
                    let term = &body_insts[last];
                    if term.op != Opcode::Branch || term.ops[1].index == term.ops[2].index {
                        continue;
                    }
                    let share = self.shares_.get(slot as usize).copied().unwrap_or(0);
                    let to_yes = freq * u64::from(share) / 1000;
                    let estimate = &mut br_out[b];
                    estimate.yes = term.ops[1].index;
                    estimate.no = term.ops[2].index;
                    estimate.to_yes = to_yes;
                    estimate.to_no = freq - to_yes;
                }
            },
        );
        vector::assign(&mut self.copyable_, self.n_ as usize, 0)?;
        for (slot, &b) in self.copyable_.iter_mut().zip(&self.body_.layout).skip(1) {
            *slot = if short_test(self.body_, b, &self.empty_, context)? {
                1
            } else {
                2
            };
        }
        let mut weight = Vec::new();
        vector::assign(&mut weight, self.graph_.succs.len(), 0u64)?;
        for ((&b, &freq), &[start, end]) in self
            .body_
            .layout
            .iter()
            .zip(&self.frequency_)
            .zip(self.graph_.succ_first.array_windows::<2>())
        {
            let Some(blk) = self.blocks_.get(b as usize) else {
                continue;
            };
            if blk.terminator == Opcode::Jump || blk.terminator == Opcode::Branch {
                let factor = freq.max(1);
                if let (Some(w_slice), Some(s_slice)) = (
                    weight.get_mut(start as usize..end as usize),
                    self.shares_.get(start as usize..end as usize),
                ) {
                    for (w, &s) in w_slice.iter_mut().zip(s_slice) {
                        *w = factor * u64::from(s);
                    }
                }
            }
        }
        let mut placed = Vec::new();
        IndexSpace::with3(
            self.n_ as usize,
            self.graph_.succs.len(),
            self.body_.blocks.len(),
            |pos_sp, edge_sp, blk_sp| -> Result<(), BadAlloc> {
                let views = CostViews {
                    pos_sp,
                    edge_sp,
                    blk_sp,
                    layout: pos_sp.slice(&self.body_.layout),
                    frequency: pos_sp.slice(&self.frequency_),
                    succ_first: pos_sp.slice(&self.graph_.succ_first),
                    copyable: pos_sp.slice(&self.copyable_),
                    succs: edge_sp.slice(&self.graph_.succs),
                    shares: edge_sp.slice(&self.shares_),
                    back: edge_sp.slice(&self.loops_.back),
                    shared: (!self.shared_.is_empty()).then(|| edge_sp.slice(&self.shared_)),
                    blocks: blk_sp.slice(&self.blocks_),
                    deferrable: self.deferrable_,
                };
                LoopChains::new(&self.graph_, &self.loops_).order(
                    &weight,
                    |pos, next| self.cost_with(&views, pos, next, context),
                    &mut placed,
                )
            },
        )?;
        if placed.len() != self.n_ as usize {
            return Ok(Vec::new());
        }
        let mut order = Vec::new();
        vector::assign(&mut order, self.n_ as usize, 0)?;
        for (out, &p) in order.iter_mut().zip(&placed) {
            if let Some(&b) = self.body_.layout.get(p as usize) {
                *out = b;
            }
        }
        Ok(order)
    }

    fn describe<Context>(&mut self, context: &mut Context) -> Result<bool, BadAlloc>
    where
        SharedMove: Fn(&mut Context, BlockId, BlockId) -> Result<bool, BadAlloc>,
    {
        let zero = LayoutBlock {
            terminator: Opcode(0),
            position: 0,
            calls: false,
            cold: false,
        };
        vector::assign(&mut self.blocks_, self.body_.blocks.len(), zero)?;
        let valid = IndexSpace::with2(
            self.body_.blocks.len(),
            self.body_.instructions.len(),
            |blks, insts| {
                let body_blocks = blks.slice(&self.body_.blocks);
                let body_insts = insts.slice(&self.body_.instructions);
                let mut layout_blocks = blks.slice_mut(&mut self.blocks_);
                for (pos, &b_raw) in self.body_.layout.iter().enumerate() {
                    let Some(b) = blks.get(b_raw) else {
                        return false;
                    };
                    let block = &body_blocks[b];
                    let Some(last) = insts.next_link(block.last) else {
                        return false;
                    };
                    let term_op = body_insts[last].op;
                    if !is_terminator(term_op) {
                        return false;
                    }
                    let facts = &mut layout_blocks[b];
                    facts.position = pos as u32;
                    facts.terminator = term_op;
                    facts.cold = term_op == Opcode::Throw
                        || term_op == Opcode::Resume
                        || term_op == Opcode::Unreachable;
                    let mut i = block.first;
                    while let Some(ii) = insts.next_link(i) {
                        let inst = &body_insts[ii];
                        facts.calls |= inst.op == Opcode::Call;
                        facts.cold |= self.program_.rare_call(inst);
                        i = inst.next;
                    }
                }
                true
            },
        );
        if !valid {
            return Ok(false);
        }
        successor_graph(self.body_, &self.blocks_, &mut self.graph_)?;
        find_placement_loops(&self.graph_, &mut self.loops_)?;
        vector::assign(&mut self.shares_, self.graph_.succs.len(), 1000)?;
        IndexSpace::with2(
            self.body_.blocks.len(),
            self.body_.instructions.len(),
            |blks, insts| -> Result<(), BadAlloc> {
                let body_blocks = blks.slice(&self.body_.blocks);
                let body_insts = insts.slice(&self.body_.instructions);
                for (&b_raw, &[slot_u32, end_u32]) in self
                    .body_
                    .layout
                    .iter()
                    .zip(self.graph_.succ_first.array_windows::<2>())
                {
                    let Some(b) = blks.get(b_raw) else {
                        continue;
                    };
                    let Some(last) = insts.next_link(body_blocks[b].last) else {
                        continue;
                    };
                    let term = &body_insts[last];
                    let slot = slot_u32 as usize;
                    let end = end_u32 as usize;
                    let Some(share_slice) = self.shares_.get_mut(slot..end) else {
                        continue;
                    };
                    if term.op == Opcode::Branch {
                        let share =
                            true_share(self.body_, term, &self.blocks_, b_raw, &self.loops_, slot);
                        if let [yes_share, no_share, ..] = share_slice {
                            *yes_share = share;
                            *no_share = 1000 - share;
                        }
                        if self.deferrable_ && term.ops[1].index != term.ops[2].index {
                            for k in 0..2 {
                                if (self.shared_move_)(context, b_raw, term.ops[1 + k].index)? {
                                    if self.shared_.is_empty() {
                                        vector::assign(
                                            &mut self.shared_,
                                            self.graph_.succs.len(),
                                            0,
                                        )?;
                                    }
                                    if let Some(s) = self.shared_.get_mut(slot + k) {
                                        *s = 1;
                                    }
                                }
                            }
                        }
                    } else if !share_slice.is_empty() {
                        share_slice.fill(1000 / share_slice.len() as u32);
                    }
                }
                Ok(())
            },
        )?;
        placement_frequencies(
            &self.graph_,
            &self.loops_,
            &self.shares_,
            &mut self.frequency_,
        )?;
        Ok(true)
    }

    fn cost_with<Context>(
        &self,
        v: &CostViews<'_, '_, '_, '_>,
        pos: u32,
        next: u32,
        context: &mut Context,
    ) -> Result<u64, BadAlloc>
    where
        EmptyEdge: Fn(&mut Context, BlockId, BlockId) -> Result<bool, BadAlloc>,
        EarlyMoves: Fn(&mut Context, BlockId, BlockId, BlockId) -> Result<bool, BadAlloc>,
    {
        let Some(pos_idx) = v.pos_sp.get(pos) else {
            return Ok(0);
        };
        let b = v.layout[pos_idx];
        let Some(blk_idx) = v.blk_sp.get(b) else {
            return Ok(0);
        };
        let f = v.frequency[pos_idx].min(1u64 << 46);
        let slot = v.succ_first[pos_idx];
        let term = v.blocks[blk_idx].terminator;
        if term == Opcode::Jump {
            let Some(slot0) = v.edge_sp.get(slot) else {
                return Ok(0);
            };
            let to = v.succs[slot0];
            if to == next {
                return Ok(0);
            }
            let Some(to_idx) = v.pos_sp.get(to) else {
                return Ok(2 * f);
            };
            let test = v.succ_first[to_idx];
            if next == kNoBlock || to == pos || v.copyable[to_idx] != 1 {
                return Ok(2 * f);
            }
            let (Some(test0), Some(test1)) = (v.edge_sp.get(test), v.edge_sp.get(test + 1)) else {
                return Ok(2 * f);
            };
            let s0 = v.succs[test0];
            let s1 = v.succs[test1];
            if s0 != next && s1 != next {
                return Ok(2 * f);
            }
            let share = v.shares[if s0 == next { test1 } else { test0 }];
            return Ok(f * u64::from(share) / 1000);
        }
        if term != Opcode::Branch {
            return Ok(0);
        }
        let (Some(slot0), Some(slot1)) = (v.edge_sp.get(slot), v.edge_sp.get(slot + 1)) else {
            return Ok(0);
        };
        let yes = v.succs[slot0];
        let no = v.succs[slot1];
        let (Some(yes_pos), Some(no_pos)) = (v.pos_sp.get(yes), v.pos_sp.get(no)) else {
            return Ok(0);
        };
        let yes_blk = v.layout[yes_pos];
        let no_blk = v.layout[no_pos];
        let to_yes = f * u64::from(v.shares[slot0]) / 1000;
        let to_no = f - to_yes;
        let empty_yes = (self.empty_)(context, b, yes_blk)?;
        let empty_no = (self.empty_)(context, b, no_blk)?;
        let apart = |away, next_edge: u64, moved: u64| {
            if v.deferrable && next_edge >= moved && v.shared.is_some_and(|s| s[away] != 0) {
                return moved;
            }
            if v.deferrable && next_edge > moved {
                3 * moved
            } else {
                f + moved
            }
        };
        if next == yes {
            return Ok(
                if empty_no
                    || (empty_yes
                        && v.back[slot1] != 0
                        && (self.early_)(context, b, no_blk, yes_blk)?)
                {
                    to_no
                } else {
                    apart(slot1, to_yes, to_no)
                },
            );
        }
        if next == no {
            return Ok(
                if empty_yes
                    || (empty_no
                        && v.back[slot0] != 0
                        && (self.early_)(context, b, yes_blk, no_blk)?)
                {
                    to_yes
                } else {
                    apart(slot0, to_no, to_yes)
                },
            );
        }
        if empty_yes && empty_no {
            return Ok(f + to_yes.min(to_no));
        }
        Ok(if empty_no {
            f + to_yes
        } else if empty_yes {
            f + to_no
        } else {
            2 * f
        })
    }
}

fn predicted_order<Context>(
    program: &Program,
    body: &FunctionBody,
    empty: impl Fn(&mut Context, BlockId, BlockId) -> Result<bool, BadAlloc>,
    (early, shared, deferrable): (
        impl Fn(&mut Context, BlockId, BlockId, BlockId) -> Result<bool, BadAlloc>,
        impl Fn(&mut Context, BlockId, BlockId) -> Result<bool, BadAlloc>,
        bool,
    ),
    frequency: &mut Vec<u64>,
    branches: &mut Vec<BranchEstimate>,
    context: &mut Context,
) -> Result<Vec<BlockId>, BadAlloc> {
    Placement::new(program, body, empty, early, shared, deferrable)
        .order(frequency, branches, context)
}

fn can_fall_through(body: &FunctionBody, from: BlockId, to: BlockId) -> bool {
    if from == kNoId || to == kNoId {
        return false;
    }
    let Some(block) = body.blocks.get(from as usize) else {
        return false;
    };
    if block.last == kNoId {
        return true;
    }
    let Some(term) = body.instructions.get(block.last as usize) else {
        return false;
    };
    if term.op == Opcode::Jump {
        return term.ops[0].index == to;
    }
    if term.op == Opcode::Branch {
        return term.ops[1].index == to || term.ops[2].index == to;
    }
    term.op != Opcode::Return && term.op != Opcode::Unreachable
}

impl Selector<'_> {
    pub fn order_blocks(&mut self) -> Result<Vec<BlockId>, BadAlloc> {
        if self.level_ >= 2 && self.body_.layout.len() >= 4 && self.body_.code_labels.is_empty() {
            let early =
                |queries: &mut EdgeQueries<'_>, from: BlockId, to: BlockId, other: BlockId| {
                    if queries.entry_regs_.is_empty()
                        || queries.exceptions.is_some_and(|exceptions| {
                            exceptions
                                .entry_selectors
                                .get(to as usize)
                                .copied()
                                .unwrap_or(0)
                                != 0
                        })
                    {
                        return Ok(false);
                    }
                    let Some(to_blk) = queries.body_.blocks.get(to as usize) else {
                        return Ok(false);
                    };
                    let other_mask = queries
                        .entry_regs_
                        .get(other as usize)
                        .copied()
                        .unwrap_or(0);
                    let mut count = 0;
                    let mut i = to_blk.first;
                    while let Some(phi) = queries.body_.instructions.get(i as usize) {
                        if phi.op != Opcode::Phi {
                            break;
                        }
                        let incoming = queries.phis_.incoming(queries.body_, i, from)?;
                        let dst = queries
                            .registers_
                            .get(phi.result as usize)
                            .copied()
                            .unwrap_or(kNoId);
                        if !queries.same_home(phi.result, incoming) {
                            let too_many = count == 2;
                            count += 1;
                            if too_many
                                || !incoming.is(ValueKind::Temp)
                                || dst == kNoId
                                || queries
                                    .registers_
                                    .get(incoming.index as usize)
                                    .copied()
                                    .unwrap_or(kNoId)
                                    == kNoId
                                || other_mask & (1u32 << dst) != 0
                            {
                                return Ok(false);
                            }
                        }
                        i = phi.next;
                    }
                    Ok(count != 0)
                };
            let out = &*self.out_;
            let exceptions = out.exceptions.get();
            let mut queries = EdgeQueries {
                body_: self.body_,
                exceptions,
                level_: self.level_,
                homes_: &self.homes_,
                registers_: &self.registers_,
                vectors_: &self.vectors_,
                call_result_slots_: &self.call_result_slots_,
                phis_: &mut self.phis_,
                entry_regs_: &self.entry_regs_,
                entry_moves_: &self.entry_moves_,
                exit_moves_: &self.exit_moves_,
                remat_slots_: &self.remat_slots_,
            };
            let order = predicted_order(
                self.program_,
                self.body_,
                |queries, from, to| queries.empty_edge(from, to),
                (
                    early,
                    |queries, from, to| queries.shared_move(from, to),
                    exceptions.is_none(),
                ),
                &mut self.block_frequency_,
                &mut self.branch_estimates_,
                &mut queries,
            )?;
            if !order.is_empty() {
                return Ok(order);
            }
        }
        if self.level_ == 0
            || !self.out_.exceptions.is_null()
            || self.body_.layout.len() < 4
            || !self.body_.code_labels.is_empty()
        {
            return Ok(Vec::new());
        }
        let mut prev = Vec::new();
        let mut next: Vec<BlockId> = Vec::new();
        let mut changed = false;
        let first_block = self.body_.layout[0];
        IndexSpace::with2(
            self.body_.blocks.len(),
            self.body_.instructions.len(),
            |blks, insts| -> Result<(), BadAlloc> {
                let body_blocks = blks.slice(&self.body_.blocks);
                let body_insts = insts.slice(&self.body_.instructions);
                for (k, &block_raw) in self.body_.layout.iter().enumerate() {
                    let Some(block) = blks.get(block_raw) else {
                        continue;
                    };
                    let Some(last) = insts.next_link(body_blocks[block].last) else {
                        continue;
                    };
                    let term = &body_insts[last];
                    if term.op != Opcode::Jump {
                        continue;
                    }
                    let to_raw = term.ops[0].index;
                    let after = if next.is_empty() {
                        self.body_.layout.get(k + 1).copied().unwrap_or(kNoId)
                    } else {
                        next.get(block.usize()).copied().unwrap_or(kNoId)
                    };
                    if to_raw == after || to_raw == block_raw || to_raw == first_block {
                        continue;
                    }
                    if next.is_empty() {
                        vector::assign(&mut prev, blks.len(), kNoId)?;
                        vector::assign(&mut next, blks.len(), kNoId)?;
                        let mut prev_d = blks.slice_mut(&mut prev);
                        let mut next_d = blks.slice_mut(&mut next);
                        for &[a_raw, b_raw] in self.body_.layout.array_windows::<2>() {
                            if let (Some(a), Some(b)) = (blks.get(a_raw), blks.get(b_raw)) {
                                prev_d[b] = a_raw;
                                next_d[a] = b_raw;
                            }
                        }
                    }
                    let mut prev_d = blks.slice_mut(&mut prev);
                    let mut next_d = blks.slice_mut(&mut next);
                    let Some(to) = blks.get(to_raw) else {
                        continue;
                    };
                    let prev_to_raw = prev_d[to];
                    let next_to_raw = next_d[to];
                    if prev_to_raw == kNoId
                        || can_fall_through(self.body_, prev_to_raw, to_raw)
                        || can_fall_through(self.body_, to_raw, next_to_raw)
                    {
                        continue;
                    }
                    if let Some(prev_to) = blks.get(prev_to_raw) {
                        next_d[prev_to] = next_to_raw;
                    }
                    if let Some(next_to) = blks.get(next_to_raw) {
                        prev_d[next_to] = prev_to_raw;
                    }
                    next_d[block] = to_raw;
                    prev_d[to] = block_raw;
                    next_d[to] = after;
                    if let Some(after_idx) = blks.get(after) {
                        prev_d[after_idx] = to_raw;
                    }
                    changed = true;
                }
                Ok(())
            },
        )?;
        let mut order = Vec::new();
        if changed {
            let mut b = first_block;
            while let Some(&n_b) = next.get(b as usize) {
                vector::push(&mut order, b)?;
                b = n_b;
            }
        }
        IndexSpace::with2(
            self.body_.blocks.len(),
            self.body_.instructions.len(),
            |blks, insts| -> Result<(), BadAlloc> {
                let body_blocks = blks.slice(&self.body_.blocks);
                let body_insts = insts.slice(&self.body_.instructions);
                let mut i = 1;
                while i + 2 < self.body_.layout.len() {
                    let placed = if order.is_empty() {
                        &self.body_.layout
                    } else {
                        &order
                    };
                    let Some(&[pre, header, latch, exit]) =
                        placed.get(i - 1..).and_then(|s| s.first_chunk::<4>())
                    else {
                        break;
                    };
                    if let (Some(p_b), Some(h_b), Some(l_b)) =
                        (blks.get(pre), blks.get(header), blks.get(latch))
                        && let (Some(p), Some(h), Some(l)) = (
                            insts.next_link(body_blocks[p_b].last),
                            insts.next_link(body_blocks[h_b].last),
                            insts.next_link(body_blocks[l_b].last),
                        )
                    {
                        let test = &body_insts[h];
                        let jumps_to_header = |id| {
                            let term = &body_insts[id];
                            term.op == Opcode::Jump && term.ops[0].index == header
                        };
                        if test.op == Opcode::Branch
                            && jumps_to_header(l)
                            && jumps_to_header(p)
                            && ((test.ops[1].index == latch && test.ops[2].index == exit)
                                || (test.ops[2].index == latch && test.ops[1].index == exit))
                        {
                            if order.is_empty() {
                                order = sequence::copy(&self.body_.layout)?;
                            }
                            if let Some(pair) =
                                order.get_mut(i..).and_then(|s| s.first_chunk_mut::<2>())
                            {
                                pair.swap(0, 1);
                            }
                            i += 1;
                        }
                    }
                    i += 1;
                }
                Ok(())
            },
        )?;
        Ok(order)
    }
}
