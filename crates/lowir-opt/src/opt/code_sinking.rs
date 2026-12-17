use super::function_ir_cpp::{DominanceColumns, MarkedInstructions};
use super::function_ir_h::*;
use super::loops_cpp::find_loops;
use super::loops_h::LoopForest;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_local_model_h::BlockKind;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, HeldBody, HeldFunction, PassFunction};
use super::scalar_fold_h::same_literal;
use crate::compat::{BadAlloc, stable_sort, vector};

const kWalk: u32 = 128;

#[repr(C)]
#[derive(Clone, Copy)]
struct Move {
    inst: InstId,
    to: BlockId,
    position: u32,
}

// The pass reaches the body and cfg_ through c: an interior reference cannot
// span a whole-context demand/invalidation in Rust.
struct CodeSinking<'a, 'ctx> {
    c: HeldFunction<'a, 'ctx>,
    forest: LoopForest,
    loop_depth: Vec<u32>,
    lowest: Vec<BlockId>,
    moves: Vec<Move>,
    moved: Vec<u8>,
    first_read: Vec<u32>,
    order: Vec<InstId>,
    reached: Vec<u8>,
    handler_reader: Vec<BlockId>,
}

impl<'a, 'ctx> CodeSinking<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: HeldFunction::new(context),
            forest: LoopForest::default(),
            loop_depth: Vec::new(),
            lowest: Vec::new(),
            moves: Vec::new(),
            moved: Vec::new(),
            first_read: Vec::new(),
            order: Vec::new(),
            reached: Vec::new(),
            handler_reader: Vec::new(),
        }
    }

    // The source inlines this walk and read into their callers.
    #[inline(always)]
    fn common(dominance: &DominanceColumns<'_>, mut a: BlockId, mut b: BlockId) -> BlockId {
        for _step in 0..kWalk {
            let (left, right) = dominance.pair(a, b);
            let (a_in, b_in) = (left.start(), right.start());
            let (a_out, b_out) = (left.end(), right.end());
            if a_in <= b_in && b_out <= a_out {
                return a;
            }
            if b_in <= a_in && a_out <= b_out {
                return b;
            }
            if left.rpo() > right.rpo() {
                a = left.parent();
            } else {
                b = right.parent();
            }
        }
        kNoId
    }

    #[inline(always)]
    fn read(
        cfg: &Cfg,
        dominance: &DominanceColumns<'_>,
        reached: &[u8],
        handler_reader: &mut [BlockId],
        lowest: &mut [BlockId],
        v: Value,
        b: BlockId,
    ) {
        if v.kind != ValueKind::Temp {
            return;
        }
        if !reached.is_empty() && reached[b as usize] != 0 {
            let reader = &mut handler_reader[v.index as usize];
            *reader = if *reader == kNoId || *reader == b {
                b
            } else {
                kSeveralBlocks
            };
        }
        // Publish the same row twice on the no-common-ancestor path. The
        // slot borrow gives all accesses the proof from that one index.
        let row = &mut lowest[v.index as usize];
        *row = if *row == kNoId {
            b
        } else {
            Self::common(dominance, *row, b)
        };
        if *row == kNoId {
            *row = cfg.rpo[0];
        }
    }

    fn depth(forest: &LoopForest, loop_depth: &[u32], b: BlockId) -> u32 {
        if forest.innermost[b as usize] == kNoId {
            0
        } else {
            loop_depth[forest.innermost[b as usize] as usize]
        }
    }

    fn place(
        cfg: &Cfg,
        forest: &LoopForest,
        loop_depth: &[u32],
        from: BlockId,
        lowest: BlockId,
        path: &[u8],
    ) -> BlockId {
        if !cfg.dominates(from, lowest) {
            return from;
        }
        let from_depth = Self::depth(forest, loop_depth, from);
        let mut best = from;
        let mut best_depth = from_depth;
        let mut found = false;
        let mut step = 0u32;
        let mut x = lowest;
        while x != from {
            step = step.wrapping_add(1);
            if step > kWalk {
                return from;
            }
            // A load can follow a chain of private branch arms. Every
            // intervening block strictly between `from` and a chosen target
            // must be single-predecessor and transparent to memory. If `x`
            // breaks that chain, invalidate any deeper candidate and keep
            // walking up: `x` itself can still receive the load on entry
            // (before its first non-phi) if it has a single predecessor.
            if !path.is_empty() && found && (cfg.pred_count(x) != 1 || path[x as usize] == 0) {
                best = from;
                best_depth = from_depth;
                found = false;
            }
            if (path.is_empty() || cfg.pred_count(x) == 1)
                && cfg.flags[x as usize] & BF_HANDLER == 0
                && forest.innermost.dropped[x as usize] == 0
                && (if found {
                    Self::depth(forest, loop_depth, x) < best_depth
                } else {
                    Self::depth(forest, loop_depth, x) <= best_depth
                })
            {
                best = x;
                best_depth = Self::depth(forest, loop_depth, x);
                found = true;
            }
            x = cfg.idom[x as usize];
        }
        best
    }

    fn settle(
        body: &FunctionBody,
        (cfg, dominance, forest, loop_depth): (&Cfg, &DominanceColumns<'_>, &LoopForest, &[u32]),
        reached: &[u8],
        handler_reader: &mut [BlockId],
        lowest: &mut [BlockId],
        (moves, moved): (&mut Vec<Move>, &mut [u8]),
        (order, b, path): (&mut Vec<InstId>, BlockId, &mut [u8]),
    ) -> Result<(), BadAlloc> {
        let traversal = crate::compat::cpp_try!(
            InstructionWindow::new(body).collect_order(body.blocks[b as usize].first, order)
        );
        // Reverse postorder visited backwards gives us the memory
        // barriers in each dominated arm before we inspect its parent.
        // The suffix following a load must also be free of writes.
        let end = &body.instructions[body.blocks[b as usize].last as usize];
        let mut clear = !path.is_empty()
            && matches!(end.op, Opcode::Branch | Opcode::Jump | Opcode::Switch);
        for (id, inst) in traversal.items().rev() {
            if inst.op == Opcode::Phi {
                continue;
            }
            let mut at = b;
            let pure = is_pure(inst);
            if clear
                && !pure
                && !matches!(inst.op, Opcode::Branch | Opcode::Jump | Opcode::Switch)
            {
                clear = inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 == 0;
            }
            if (pure || clear && inst.op == Opcode::Load)
                && inst.result != kNoId
                && lowest[inst.result as usize] != kNoId
                && lowest[inst.result as usize] != b
            {
                let user = lowest[inst.result as usize];
                if pure {
                    at = Self::place(cfg, forest, loop_depth, b, user, &[]);
                } else if inst.r#type.is_integer()
                    || inst.r#type.is_vector()
                    || inst.r#type.is_pointer()
                    || inst.r#type.is_float()
                {
                    // Joining adjacent payload fields into a vector must
                    // still let a branch skip the entire load.
                    let addr = super::loops_cpp::locate(body, inst.ops[0]);
                    let local = if addr.root.is(ValueKind::Slot) && addr.offset >= 0 {
                        let slot = body.slots[addr.root.index as usize].r#type;
                        slot.is_object()
                            && addr.offset as u64 + storage_bytes(inst.r#type)
                                <= storage_bytes(slot)
                    } else {
                        false
                    };
                    let parameter =
                        addr.root.is(ValueKind::Temp) && addr.root.index < body.parameter_count;
                    if addr.known && addr.offset >= 0 && (local || parameter) {
                        at = Self::place(cfg, forest, loop_depth, b, user, path);
                    }
                }
            }
            if at != b {
                crate::compat::cpp_try!(vector::push(
                    moves,
                    Move {
                        inst: id,
                        to: at,
                        position: 0,
                    },
                ));
                moved[id as usize] = 1;
            }
            {
                let tried = for_each_operand_const(body, inst, |v| {
                    Self::read(cfg, dominance, reached, handler_reader, lowest, *v, at);
                    Ok::<_, BadAlloc>(())
                });
                crate::compat::cpp_try!(tried)
            };
        }
        if clear {
            path[b as usize] = 1;
        }
        Ok(())
    }

    fn unlink_moved(&mut self) {
        let (body, cfg) = self.c.body_with_cfg();
        let mut marked = MarkedInstructions::new(body, &self.moved);
        for &b in &cfg.rpo {
            let mut block = marked.block(b);
            while let Some(link) = block.link() {
                if link.marked() {
                    link.unlink();
                } else {
                    link.keep();
                }
            }
        }
    }

    fn insert(&mut self, first: usize, last: usize) -> Result<(), BadAlloc> {
        let to = self.moves[first].to;
        let body = self.c.lent_body();
        let exit = if self.reached.is_empty() {
            kNoId
        } else {
            first_handler_exit(self.c.context().program(), body, &self.c.context().cfg, to)
        };
        let mut exit_at = kNoId;
        self.order.clear();
        let mut i = body.blocks[to as usize].first;
        while i != kNoId {
            if i == exit {
                exit_at = self.order.len() as u32;
            }
            crate::compat::cpp_try!(vector::push(&mut self.order, i));
            i = body.instructions[i as usize].next;
        }
        let end = self.order.len().wrapping_sub(1) as u32;
        for m in first..last {
            self.first_read[body.instructions[self.moves[m].inst as usize].result as usize] = end;
        }
        let mut after_phis = 0;
        for k in (0..end.wrapping_add(1)).rev() {
            let inst = &body.instructions[self.order[k as usize] as usize];
            if inst.op == Opcode::Phi {
                after_phis = k + 1;
                break;
            }
            crate::compat::cpp_try!(for_each_operand_const(body, inst, |v| {
                if v.kind == ValueKind::Temp && self.first_read[v.index as usize] != kNoId {
                    self.first_read[v.index as usize] = k;
                }
                Ok::<_, BadAlloc>(())
            }));
        }
        for m in first..last {
            let inst = &body.instructions[self.moves[m].inst as usize];
            // A store or call in the successor can change the source
            // memory. Read on entry, before its first non-phi instruction.
            let mut position = if inst.op == Opcode::Load {
                after_phis
            } else {
                self.first_read[inst.result as usize]
            };
            let reader = if exit_at == kNoId {
                kNoId
            } else {
                self.handler_reader[inst.result as usize]
            };
            if reader != kNoId && reader != to {
                position = position.min(exit_at);
            }
            self.moves[m].position = position;
            crate::compat::cpp_try!(for_each_operand_const(body, inst, |v| {
                if v.kind == ValueKind::Temp && self.first_read[v.index as usize] != kNoId {
                    self.first_read[v.index as usize] =
                        self.first_read[v.index as usize].min(position);
                }
                Ok::<_, BadAlloc>(())
            }));
        }
        for m in first..last {
            let position = self.moves[m].position;
            let body = self.c.lent_body_mut();
            insert_after(
                body,
                to,
                if position == 0 {
                    kNoId
                } else {
                    self.order[position as usize - 1]
                },
                self.moves[m].inst,
            );
            self.first_read[body.instructions[self.moves[m].inst as usize].result as usize] = kNoId;
        }
        Ok(())
    }

    fn run(&mut self, defer: bool) -> Result<bool, BadAlloc> {
        if self.c.body().layout.len() == 1 {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.c.ensure_cfg());
        if self.c.context().cfg.rpo.len() != self.c.body().layout.len() {
            return Ok(false);
        }
        let cfg = &self.c.context().cfg;
        let dominance = cfg.dominance_columns();
        crate::compat::cpp_try!(find_loops(
            self.c.lent_body(),
            &self.c.context().cfg,
            &mut self.forest,
        ));
        if self.forest.partial {
            return Ok(false);
        }
        crate::compat::cpp_try!(vector::assign(
            &mut self.loop_depth,
            self.forest.loops.len(),
            1,
        ));
        for l in 0..self.forest.loops.len() {
            if self.forest.loops[l].parent != kNoId {
                self.loop_depth[l] =
                    self.loop_depth[self.forest.loops[l].parent as usize].wrapping_add(1);
            }
        }
        crate::compat::cpp_try!(vector::assign(
            &mut self.lowest,
            self.c.lent_body().temps.len(),
            kNoId,
        ));
        self.reached.clear();
        if !self.c.context().cfg.handler.targets().is_empty() {
            crate::compat::cpp_try!(find_handler_reached(
                &self.c.context().cfg,
                &mut self.reached
            ));
            crate::compat::cpp_try!(vector::assign(
                &mut self.handler_reader,
                self.c.lent_body().temps.len(),
                kNoId,
            ));
        }
        // The instruction and block marks have the same lifetime.
        let instructions = self.c.lent_body().instructions.len();
        let blocks = if defer && self.reached.is_empty() {
            self.c.lent_body().blocks.len()
        } else {
            0
        };
        crate::compat::cpp_try!(vector::assign(&mut self.moved, instructions + blocks, 0,));
        self.moves.clear();
        if let Some(dominance) = dominance {
            for bi in 0..cfg.rpo.len() {
                let b = cfg.rpo[bi];
                let mut i = self.c.body().blocks[b as usize].first;
                while i != kNoId {
                    let inst = &self.c.body().instructions[i as usize];
                    if inst.op != Opcode::Phi {
                        break;
                    }
                    // read() changes pass scratch only, so the phi's operand
                    // range stays as read here.
                    let (extra_first, extra_count) = (inst.extra_first, inst.extra_count);
                    let mut k = 0u32;
                    while k.wrapping_add(1) < extra_count {
                        let body = self.c.body();
                        let v = body.operands[extra_first.wrapping_add(k).wrapping_add(1) as usize];
                        let from = body.operands[extra_first.wrapping_add(k) as usize].index;
                        Self::read(
                            cfg,
                            &dominance,
                            &self.reached,
                            &mut self.handler_reader,
                            &mut self.lowest,
                            v,
                            from,
                        );
                        k = k.wrapping_add(2);
                    }
                    i = self.c.body().instructions[i as usize].next;
                }
            }
            let (moved, path) = self.moved.split_at_mut(instructions);
            for &block in cfg.rpo.iter().rev() {
                let settled = Self::settle(
                    self.c.lent_body(),
                    (cfg, &dominance, &self.forest, &self.loop_depth),
                    &self.reached,
                    &mut self.handler_reader,
                    &mut self.lowest,
                    (&mut self.moves, moved),
                    (&mut self.order, block, path),
                );
                crate::compat::cpp_try!(settled);
            }
        }
        self.moved.truncate(instructions);
        if self.moves.is_empty() {
            return Ok(false);
        }
        self.unlink_moved();
        crate::compat::cpp_try!(vector::assign(
            &mut self.first_read,
            self.c.lent_body().temps.len(),
            kNoId
        ));
        stable_sort::stable_sort(&mut self.moves, |a, b| a.to < b.to);
        let mut first = 0;
        while first < self.moves.len() {
            let mut last = first + 1;
            while last < self.moves.len() && self.moves[last].to == self.moves[first].to {
                last += 1;
            }
            crate::compat::cpp_try!(self.insert(first, last));
            first = last;
        }
        for move_ in &self.moves {
            // A copy goes to the rewrite, which may append literals; it is
            // stored back even when that allocation fails.
            let mut inst = self.c.body().instructions[move_.inst as usize];
            let result = self.c.unsign_tested_division(move_.to, &mut inst);
            self.c.lent_body_mut().instructions[move_.inst as usize] = inst;
            result?;
        }
        self.c.invalidate_block_of();
        crate::compat::cpp_try!(self.c.restore_definition_order());
        Ok(true)
    }
}

impl Drop for CodeSinking<'_, '_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.handler_reader));
        drop(std::mem::take(&mut self.reached));
        drop(std::mem::take(&mut self.order));
        drop(std::mem::take(&mut self.first_read));
        drop(std::mem::take(&mut self.moved));
        drop(std::mem::take(&mut self.moves));
        drop(std::mem::take(&mut self.lowest));
        drop(std::mem::take(&mut self.loop_depth));
        drop(std::mem::take(&mut self.forest));
    }
}

fn integer_step(inst: &Instruction) -> bool {
    if (!inst.r#type.is_integer() && !inst.r#type.is_pointer()) || storage_bytes(inst.r#type) > 8 {
        return false;
    }
    if inst.op == Opcode::Binary {
        return inst.sub != BinaryOp::Div.0
            && inst.sub != BinaryOp::Mod.0
            && inst.sub != BinaryOp::UDiv.0
            && inst.sub != BinaryOp::UMod.0;
    }
    if inst.op == Opcode::Unary {
        return true;
    }
    if inst.op != Opcode::Convert {
        return false;
    }
    let from = convert_source_type(inst);
    (from.is_integer() || from.is_pointer()) && storage_bytes(from) <= 8
}

// The schedule borrows the body and the two caches it reads from the
// context for its whole life: it makes no other demand of the context.
struct IntegerSchedule<'a> {
    body: &'a mut FunctionBody,
    uses: &'a Vec<u32>,
    block: &'a Vec<BlockId>,
    anchor: Vec<u32>,
    first: Vec<u32>,
    last: Vec<u32>,
    next: Vec<u32>,
    loaded: Vec<u8>,
    seq: Vec<InstId>,
    out: Vec<InstId>,
}

impl<'a> IntegerSchedule<'a> {
    fn new(context: &'a mut FunctionContext) -> Result<Self, BadAlloc> {
        crate::compat::cpp_try!(context.entry_uses(Some(&SCHEDULE_INTEGER_VALUES), true));
        crate::compat::cpp_try!(context.entry_block_of(Some(&SCHEDULE_INTEGER_VALUES), true));
        let mut anchor = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut anchor,
            context.body.instructions.len(),
            0,
        ));
        let mut loaded = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut loaded, context.body.temps.len(), 0));
        Ok(Self {
            body: &mut context.body,
            uses: &context.uses,
            block: &context.block_of,
            anchor,
            first: Vec::new(),
            last: Vec::new(),
            next: Vec::new(),
            loaded,
            seq: Vec::new(),
            out: Vec::new(),
        })
    }

    fn load_source(inst: &Instruction) -> bool {
        inst.op == Opcode::Load
            && inst.flags & IF_VOLATILE.0 == 0
            && (inst.r#type.is_integer() || inst.r#type.is_pointer())
            && storage_bytes(inst.r#type) <= 8
    }

    // A step can only move if it consumes a value derived from a load.
    // With no intervening instruction the step is already at its anchor.
    fn can_reschedule(body: &FunctionBody, b: BlockId) -> bool {
        let mut distance = 0;
        let mut id = body.blocks[b as usize].first;
        while let Some(inst) = body.instructions.get(id as usize) {
            if distance == 0 {
                distance = u32::from(Self::load_source(inst));
            } else if distance == 1 {
                distance = 2;
            } else if integer_step(inst) {
                return true;
            }
            id = inst.next;
        }
        false
    }

    fn loaded(body: &FunctionBody, block: &[BlockId], loaded: &[u8], v: Value, b: BlockId) -> bool {
        if !v.is(ValueKind::Temp) || loaded[v.index as usize] == 0 {
            return false;
        }
        let def = body.temps[v.index as usize].def;
        def != kNoId && block[def as usize] == b
    }

    fn dying(
        body: &FunctionBody,
        block: &[BlockId],
        loaded: &[u8],
        uses: &[u32],
        inst: &Instruction,
        b: BlockId,
    ) -> bool {
        for v in inst.ops {
            if Self::loaded(body, block, loaded, v, b) {
                let mut here = 0u32;
                for w in inst.ops {
                    here = here.wrapping_add(u32::from(v == w));
                }
                if uses[v.index as usize] == here {
                    return true;
                }
            }
        }
        false
    }

    fn order(&mut self, b: BlockId) -> Result<bool, BadAlloc> {
        let body = &*self.body;
        let traversal = crate::compat::cpp_try!(
            InstructionWindow::new(body)
                .collect_order(body.blocks[b as usize].first, &mut self.seq)
        );
        let length = traversal.len();
        if length < 3 {
            return Ok(false);
        }
        crate::compat::cpp_try!(vector::assign(&mut self.first, length, kNoId,));
        crate::compat::cpp_try!(vector::assign(&mut self.last, length, kNoId));
        crate::compat::cpp_try!(vector::assign(&mut self.next, length, kNoId));
        let mut barrier = 0u32;
        // Narrow the count just as the original u32 loop did.
        for (p, (i, inst)) in (0..length as u32).zip(traversal.items()) {
            let integer = integer_step(inst);
            if inst.result != kNoId {
                let mut from_load = Self::load_source(inst);
                for v in inst.ops {
                    from_load = from_load
                        || (integer && Self::loaded(body, self.block, &self.loaded, v, b));
                }
                self.loaded[inst.result as usize] = u8::from(from_load);
            }
            if inst.op == Opcode::Phi
                || (!(inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 == 0)
                    && (!is_pure(inst)
                        || (inst.op == Opcode::Binary && inst.r#type.is_integer() && !integer)))
            {
                barrier = p;
            }
            let mut at = p;
            if integer && Self::dying(body, self.block, &self.loaded, self.uses, inst, b) {
                at = barrier;
                crate::compat::cpp_try!(for_each_operand_const(body, inst, |v| {
                    if !v.is(ValueKind::Temp) {
                        return Ok::<_, BadAlloc>(());
                    }
                    let def = body.temps[v.index as usize].def;
                    if def != kNoId && self.block[def as usize] == b {
                        at = at.max(self.anchor[def as usize]);
                    }
                    Ok(())
                }));
            }
            self.anchor[i as usize] = at;
            // The anchor precedes admission of the bucket. Keep the last
            // row unread if this is the first entry for the bucket.
            let head = &mut self.first[at as usize];
            let tail = &mut self.last[at as usize];
            if *head == kNoId {
                *head = p;
            } else {
                self.next[*tail as usize] = p;
            }
            *tail = p;
        }
        self.out.clear();
        for &first in &self.first {
            let mut p = first;
            while p != kNoId {
                let (at, after) = (self.seq[p as usize], self.next[p as usize]);
                crate::compat::cpp_try!(vector::push(&mut self.out, at));
                p = after;
            }
        }
        if self.out == self.seq {
            return Ok(false);
        }
        for k in 0..self.out.len() {
            self.body.instructions[self.out[k] as usize].next = if k + 1 == self.out.len() {
                kNoId
            } else {
                self.out[k + 1]
            };
        }
        self.body.blocks[b as usize].first = self.out[0];
        self.body.blocks[b as usize].last = *self.out.last().unwrap();
        Ok(true)
    }

    fn run(&mut self) -> Result<bool, BadAlloc> {
        let mut changed = false;
        for k in 0..self.body.layout.len() {
            let b = self.body.layout[k];
            changed = crate::compat::cpp_try!(self.order(b)) || changed;
        }
        Ok(changed)
    }
}

impl Drop for IntegerSchedule<'_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.out));
        drop(std::mem::take(&mut self.seq));
        drop(std::mem::take(&mut self.loaded));
        drop(std::mem::take(&mut self.next));
        drop(std::mem::take(&mut self.last));
        drop(std::mem::take(&mut self.first));
        drop(std::mem::take(&mut self.anchor));
    }
}

pub static SINK_VALUES: PassFunction = PassFunction { run: sink_values };
pub static SCHEDULE_INTEGER_VALUES: PassFunction = PassFunction {
    run: schedule_integer_values,
};

pub fn sink_values(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = CodeSinking::new(context);
    pass.run(false)
}
pub static SINK_BRANCH_VALUES: PassFunction = PassFunction {
    run: sink_branch_values,
};
fn sink_branch_values(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    CodeSinking::new(context).run(true)
}

pub fn schedule_integer_values(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if context.body.temps.len() < 3 {
        return Ok(false);
    }
    if let &[b] = context.body.layout.as_slice()
        && !IntegerSchedule::can_reschedule(&context.body, b)
    {
        return Ok(false);
    }
    let mut pass = crate::compat::cpp_try!(IntegerSchedule::new(context));
    pass.run()
}

const kStepWalk: u32 = 32;
const kStepScan: u32 = 256;
const kStepPhiReads: usize = 1 << 16;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Reads {
    count: u32,
    parts: u32,
    root: u32,
    last: u32,
    first: u32,
    steps: u32,
}

struct StepPlacement<'a, 'ctx> {
    c: HeldFunction<'a, 'ctx>,
    // Nullness of the source cache pointers. Project the same context fields
    // when read, so no interior reference spans a whole-context demand.
    uses: bool,
    block: bool,
    at: Vec<Reads>,
    touched: Vec<TempId>,
    seq: Vec<InstId>,
    out: Vec<InstId>,
    moves: Vec<(u32, u32)>,
    moved: Vec<u8>,
    phi_reads: Vec<(TempId, BlockId)>,
    phi_reads_built: bool,
    phi_reads_whole: bool,
    seen: Vec<u32>,
    stamp: u32,
    work: Vec<BlockId>,
    handler_reader: Vec<BlockId>,
}
impl<'a, 'ctx> StepPlacement<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: HeldFunction::new(context),
            uses: false,
            block: false,
            at: Vec::new(),
            touched: Vec::new(),
            seq: Vec::new(),
            out: Vec::new(),
            moves: Vec::new(),
            moved: Vec::new(),
            phi_reads: Vec::new(),
            phi_reads_built: false,
            phi_reads_whole: false,
            seen: Vec::new(),
            stamp: 0,
            work: Vec::new(),
            handler_reader: Vec::new(),
        }
    }
    fn formed_from(inst: &Instruction) -> Value {
        if inst.op == Opcode::Binary {
            return Self::stepped(inst);
        }
        if inst.op == Opcode::Copy && inst.r#type.is_pointer() && inst.ops[0].is(ValueKind::Temp) {
            return inst.ops[0];
        }
        if inst.op != Opcode::Index {
            return Value::none();
        }
        if inst.ops[1].is(ValueKind::Temp) {
            return inst.ops[1];
        }
        if inst.ops[0].is(ValueKind::Temp) && inst.ops[1].is(ValueKind::Integer) {
            inst.ops[0]
        } else {
            Value::none()
        }
    }
    fn stepped(inst: &Instruction) -> Value {
        if inst.op == Opcode::Index
            && inst.ops[0].is(ValueKind::Temp)
            && inst.ops[1].is(ValueKind::Integer)
        {
            return inst.ops[0];
        }
        if inst.op == Opcode::Binary
            && inst.r#type.is_integer()
            && storage_bytes(inst.r#type) <= 8
            && matches!(BinaryOp(inst.sub), BinaryOp::Add | BinaryOp::Sub)
            && inst.ops[0].is(ValueKind::Temp)
            && inst.ops[1].is(ValueKind::Integer)
        {
            inst.ops[0]
        } else {
            Value::none()
        }
    }
    fn folded(&self, inst: &Instruction) -> bool {
        let r = self.at[inst.result as usize];
        r.count == self.c.context().uses[inst.result as usize]
            && (matches!(inst.op, Opcode::Index | Opcode::Copy) || r.parts == r.count)
    }
    // The two members it reads and grows are passed apart, so a caller
    // walking the body's operands can touch them.
    fn touch(at: &[Reads], touched: &mut Vec<TempId>, t: TempId) -> Result<(), BadAlloc> {
        if at[t as usize].count == 0 && at[t as usize].root == 0 && at[t as usize].last == 0 {
            vector::push(touched, t)?;
        }
        Ok(())
    }
    fn dies_in(&mut self, x: TempId, b: BlockId) -> Result<bool, BadAlloc> {
        if self.c.context().uses[x as usize] == self.at[x as usize].count {
            return Ok(true);
        }
        if !self.phi_reads_built {
            self.phi_reads_built = true;
            let body = self.c.lent_body();
            for q in 0..body.layout.len() {
                let block = body.layout[q];
                let mut i = body.blocks[block as usize].first;
                while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
                    let phi = body.instructions[i as usize];
                    let mut k = 0u32;
                    while k.wrapping_add(1) < phi.extra_count
                        && self.phi_reads.len() < kStepPhiReads
                    {
                        let v =
                            body.operands[phi.extra_first.wrapping_add(k).wrapping_add(1) as usize];
                        if v.is(ValueKind::Temp) {
                            vector::push(
                                &mut self.phi_reads,
                                (
                                    v.index,
                                    body.operands[phi.extra_first.wrapping_add(k) as usize].index,
                                ),
                            )?;
                        }
                        k = k.wrapping_add(2);
                    }
                    i = body.instructions[i as usize].next;
                }
            }
            self.phi_reads_whole = self.phi_reads.len() < kStepPhiReads;
            crate::compat::sort::sort(&mut self.phi_reads, |a, b| a < b);
        }
        let def = if x < self.c.body().parameter_count {
            kNoId
        } else {
            self.c.body().temps[x as usize].def
        };
        if !self.phi_reads_whole || def == kNoId {
            return Ok(false);
        }
        if !self.block {
            self.c.entry_block_of(Some(&PLACE_STEPS), true)?;
            self.block = true;
        }
        self.c.ensure_cfg_light()?;
        let cfg = &self.c.context().cfg;
        let body = self.c.lent_body();
        let home = self.c.context().block_of[def as usize];
        if self.seen.len() < body.blocks.len() {
            vector::assign(&mut self.seen, body.blocks.len(), 0)?;
        }
        self.stamp = self.stamp.wrapping_add(1);
        self.work.clear();
        let stamp = self.stamp;
        let enter =
            |from: BlockId, seen: &mut Vec<u32>, work: &mut Vec<BlockId>| -> Result<(), BadAlloc> {
                for s in cfg.succ.offsets()[from as usize]..cfg.succ.offsets()[from as usize + 1] {
                    let next = cfg.succ.targets()[s as usize];
                    if next != home && seen[next as usize] != stamp {
                        seen[next as usize] = stamp;
                        vector::push(work, next)?;
                    }
                }
                Ok(())
            };
        enter(b, &mut self.seen, &mut self.work)?;
        let mut walked = 0u32;
        let mut scanned = 0u32;
        while let Some(next) = self.work.pop() {
            walked = walked.wrapping_add(1);
            if walked > kStepWalk {
                return Ok(false);
            }
            let mut i = body.blocks[next as usize].first;
            while i != kNoId {
                let inst = body.instructions[i as usize];
                if inst.op != Opcode::Phi {
                    scanned = scanned.wrapping_add(1);
                    let mut reads = scanned > kStepScan;
                    for_each_operand_const(body, &inst, |v| {
                        reads = reads || (v.is(ValueKind::Temp) && v.index == x);
                        Ok::<_, BadAlloc>(())
                    })?;
                    if reads {
                        return Ok(false);
                    }
                }
                i = body.instructions[i as usize].next;
            }
            enter(next, &mut self.seen, &mut self.work)?;
        }
        let mut e = self.phi_reads.partition_point(|p| *p < (x, 0));
        while e < self.phi_reads.len() && self.phi_reads[e].0 == x {
            if self.phi_reads[e].1 == b || self.seen[self.phi_reads[e].1 as usize] == self.stamp {
                return Ok(false);
            }
            e += 1;
        }
        Ok(true)
    }
    fn place(&mut self, b: BlockId) -> Result<bool, BadAlloc> {
        if !self.uses {
            self.c.entry_uses(Some(&PLACE_STEPS), true)?;
            self.uses = true;
            vector::resize(
                &mut self.at,
                self.c.lent_body().temps.len(),
                Reads::default(),
            )?;
        }
        for &t in &self.touched {
            self.at[t as usize] = Reads::default();
        }
        self.touched.clear();
        let body = self.c.lent_body();
        for p in 0..self.seq.len() {
            let inst = body.instructions[self.seq[p] as usize];
            let from = Self::formed_from(&inst);
            for_each_operand_const(body, &inst, |v| {
                if !v.is(ValueKind::Temp) {
                    return Ok(());
                }
                Self::touch(&self.at, &mut self.touched, v.index)?;
                let r = &mut self.at[v.index as usize];
                r.count = r.count.wrapping_add(1);
                if r.first == 0 {
                    r.first = (p as u32).wrapping_add(1);
                }
                if *v == from {
                    r.parts = r.parts.wrapping_add(1);
                }
                Ok::<_, BadAlloc>(())
            })?;
        }
        for p in 0..self.seq.len() {
            let inst = body.instructions[self.seq[p] as usize];
            let from = Self::formed_from(&inst);
            let holds = !from.is(ValueKind::None) && inst.result != kNoId && self.folded(&inst);
            for_each_operand_const(body, &inst, |v| {
                if !v.is(ValueKind::Temp) || (holds && *v == from) {
                    return Ok(());
                }
                let root = self.at[v.index as usize].root;
                self.at[if root != 0 { root - 1 } else { v.index } as usize].last =
                    (p as u32).wrapping_add(1);
                Ok::<_, BadAlloc>(())
            })?;
            if holds {
                Self::touch(&self.at, &mut self.touched, inst.result)?;
                self.at[inst.result as usize].root = if self.at[from.index as usize].root != 0 {
                    self.at[from.index as usize].root
                } else {
                    from.index.wrapping_add(1)
                };
            } else if !Self::stepped(&inst).is(ValueKind::None) {
                self.at[from.index as usize].steps =
                    self.at[from.index as usize].steps.wrapping_add(1);
            }
        }
        let mut end = self.seq.len() as u32 - 1;
        let term = body.instructions[self.seq[end as usize] as usize];
        if term.op == Opcode::Branch
            && term.ops[0].is(ValueKind::Temp)
            && body.instructions[self.seq[end as usize - 1] as usize].result == term.ops[0].index
            && body.instructions[self.seq[end as usize - 1] as usize].op == Opcode::Compare
        {
            end -= 1;
        }
        self.c.ensure_cfg_light()?;
        let cfg = &self.c.context().cfg;
        let body = self.c.lent_body();
        let exit = first_handler_exit(self.c.context().program(), body, cfg, b);
        let mut exit_at = kNoId;
        let mut p = 0u32;
        while exit != kNoId && (p as usize) < self.seq.len() && exit_at == kNoId {
            if self.seq[p as usize] == exit {
                exit_at = p;
            }
            p = p.wrapping_add(1);
        }
        if exit_at != kNoId && self.handler_reader.is_empty() {
            let mut reached = Vec::new();
            find_handler_reached(cfg, &mut reached)?;
            find_handler_readers(body, cfg, &reached, &mut self.handler_reader)?;
        }
        self.moves.clear();
        let mut p = 0u32;
        while p.wrapping_add(1) < end {
            let inst = self.c.body().instructions[self.seq[p as usize] as usize];
            if inst.result != kNoId
                && !Self::stepped(&inst).is(ValueKind::None)
                && !self.folded(&inst)
            {
                let x = self.at[inst.ops[0].index as usize];
                let mut to = if self.at[inst.result as usize].first != 0 {
                    self.at[inst.result as usize].first - 1
                } else {
                    end
                };
                if exit_at != kNoId
                    && p < exit_at
                    && self.handler_reader[inst.result as usize] != kNoId
                    && self.handler_reader[inst.result as usize] != b
                {
                    to = to.min(exit_at);
                }
                if x.root == 0
                    && x.steps == 1
                    && x.last > p + 1
                    && x.last <= to
                    && to <= end
                    && self.dies_in(inst.ops[0].index, b)?
                {
                    vector::push(&mut self.moves, (to, p))?;
                }
            }
            p = p.wrapping_add(1);
        }
        if self.moves.is_empty() {
            return Ok(false);
        }
        crate::compat::sort::sort(&mut self.moves, |a, b| a < b);
        vector::assign(&mut self.moved, self.seq.len(), 0)?;
        for &(_, p) in &self.moves {
            self.moved[p as usize] = 1;
        }
        self.out.clear();
        let mut m = 0;
        for p in 0..self.seq.len() {
            while m < self.moves.len() && self.moves[m].0 == p as u32 {
                vector::push(&mut self.out, self.seq[self.moves[m].1 as usize])?;
                m += 1;
            }
            if self.moved[p] == 0 {
                vector::push(&mut self.out, self.seq[p])?;
            }
        }
        let body = self.c.lent_body_mut();
        let mut prev = kNoId;
        let mut i = body.blocks[b as usize].first;
        while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
            prev = i;
            i = body.instructions[i as usize].next;
        }
        for &i in &self.out {
            if prev == kNoId {
                body.blocks[b as usize].first = i;
            } else {
                body.instructions[prev as usize].next = i;
            }
            prev = i;
        }
        body.instructions[prev as usize].next = kNoId;
        body.blocks[b as usize].last = prev;
        Ok(true)
    }
    fn run(&mut self) -> Result<bool, BadAlloc> {
        let mut changed = false;
        for q in 0..self.c.body().layout.len() {
            let body = self.c.lent_body();
            let b = body.layout[q];
            self.seq.clear();
            let mut any = false;
            let mut i = body.blocks[b as usize].first;
            {
                // Read in place, as the source does: nothing is appended
                // or relinked until place() runs after this walk.
                let instructions =
                    &body.instructions[..body.instructions.len().min(kNoId as usize)];
                loop {
                    // The link test doubles as the bound test.
                    let Some(inst) = instructions.get(i as usize) else {
                        assert!(i == kNoId, "invalid instruction link");
                        break;
                    };
                    if inst.op != Opcode::Phi {
                        any = any || !Self::stepped(inst).is(ValueKind::None);
                        vector::push(&mut self.seq, i)?;
                    }
                    i = inst.next;
                }
            }
            if any && self.seq.len() >= 3 {
                changed = self.place(b)? || changed;
            }
        }
        Ok(changed)
    }
}
impl Drop for StepPlacement<'_, '_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.handler_reader));
        drop(std::mem::take(&mut self.work));
        drop(std::mem::take(&mut self.seen));
        drop(std::mem::take(&mut self.phi_reads));
        drop(std::mem::take(&mut self.moved));
        drop(std::mem::take(&mut self.moves));
        drop(std::mem::take(&mut self.out));
        drop(std::mem::take(&mut self.seq));
        drop(std::mem::take(&mut self.touched));
        drop(std::mem::take(&mut self.at));
    }
}

const kLatchScan: u32 = 256;
const kLatchInputs: u32 = 32;
const kLatchStep: i64 = 1 << 20;
struct LatchSteps<'a, 'ctx> {
    c: HeldFunction<'a, 'ctx>,
    uses: bool,
    block: bool,
    carriers: Vec<BlockId>,
    scaled: Vec<(TempId, u32)>,
    pairs: Vec<Value>,
    phis: Vec<(BlockId, InstId)>,
}
impl<'a, 'ctx> LatchSteps<'a, 'ctx> {
    fn new(context: HeldFunction<'a, 'ctx>) -> Self {
        Self {
            c: context,
            uses: false,
            block: false,
            carriers: Vec::new(),
            scaled: Vec::new(),
            pairs: Vec::new(),
            phis: Vec::new(),
        }
    }
    fn scales(&self, inst: &Instruction, y: TempId) -> bool {
        if inst.op != Opcode::Binary || inst.r#type.kind() != TypeKind::I64 || inst.result == kNoId
        {
            return false;
        }
        let op = BinaryOp(inst.sub);
        let swapped = op == BinaryOp::Mul && inst.ops[0].is(ValueKind::Integer);
        let k = inst.ops[if swapped { 0 } else { 1 }];
        if !matches!(op, BinaryOp::Mul | BinaryOp::Shl)
            || inst.ops[if swapped { 1 } else { 0 }] != Value::temp(y)
            || !k.is(ValueKind::Integer)
            || self.c.body().literals[k.index as usize].high != 0
        {
            return false;
        }
        let low = self.c.body().literals[k.index as usize].low;
        if op == BinaryOp::Mul {
            matches!(low, 2 | 4 | 8)
        } else {
            (1..=3).contains(&low)
        }
    }
    fn indexed_ahead(&mut self, x: TempId, y: TempId, carried: u32) -> Result<bool, BadAlloc> {
        let mut readers = 0u32;
        let mut scanned = 0u32;
        let mut later = false;
        self.scaled.clear();
        let body = self.c.lent_body();
        let mut i = body.instructions[body.temps[y as usize].def as usize].next;
        while i != kNoId {
            let inst = body.instructions[i as usize];
            scanned = scanned.wrapping_add(1);
            if scanned > kLatchScan {
                return Ok(false);
            }
            let mut read = 0u32;
            let mut multiple = self.scaled.len();
            for_each_operand_const(body, &inst, |v| {
                if !v.is(ValueKind::Temp) {
                    return Ok(());
                }
                later = later || v.index == x;
                read = read.wrapping_add(u32::from(v.index == y));
                for k in 0..self.scaled.len() {
                    if self.scaled[k].0 == v.index {
                        read = read.wrapping_add(1);
                        multiple = k;
                    }
                }
                Ok::<_, BadAlloc>(())
            })?;
            if read != 0 {
                if read == 1 && multiple == self.scaled.len() && self.scales(&inst, y) {
                    vector::push(&mut self.scaled, (inst.result, 0))?;
                    readers = readers.wrapping_add(1);
                } else {
                    let offset = if multiple == self.scaled.len() {
                        y
                    } else {
                        self.scaled[multiple].0
                    };
                    let bytes = if inst.op == Opcode::Index {
                        storage_bytes(inst.r#type)
                    } else {
                        0
                    };
                    if read != 1
                        || !(bytes == 1 || (offset == y && matches!(bytes, 2 | 4 | 8)))
                        || !matches!(inst.ops[0].kind, ValueKind::Temp | ValueKind::Slot)
                        || inst.ops[1] != Value::temp(offset)
                    {
                        return Ok(false);
                    }
                    if offset == y {
                        readers = readers.wrapping_add(1);
                    } else {
                        self.scaled[multiple].1 = self.scaled[multiple].1.wrapping_add(1);
                    }
                }
            }
            i = body.instructions[i as usize].next;
        }
        for &(offset, count) in &self.scaled {
            if count == 0 || self.c.context().uses[offset as usize] != count {
                return Ok(false);
            }
        }
        Ok(later
            && readers != 0
            && self.c.context().uses[y as usize] == readers.wrapping_add(carried))
    }
    fn step_again(&mut self, merge: BlockId, phi_id: InstId) -> Result<bool, BadAlloc> {
        let body = self.c.lent_body();
        let phi = body.instructions[phi_id as usize];
        if phi.r#type.kind() != TypeKind::I64 || phi.extra_count > 2 * kLatchInputs {
            return Ok(false);
        }
        let x = phi.result;
        let mut y = kNoId;
        self.carriers.clear();
        let mut k = 0u32;
        while k.wrapping_add(1) < phi.extra_count {
            let v = body.operands[phi.extra_first.wrapping_add(k).wrapping_add(1) as usize];
            if v.is(ValueKind::Temp)
                && v.index >= body.parameter_count
                && (v.index as usize) < self.c.context().uses.len()
            {
                let step = body.instructions[body.temps[v.index as usize].def as usize];
                if step.op == Opcode::Binary
                    && step.r#type == phi.r#type
                    && matches!(BinaryOp(step.sub), BinaryOp::Add | BinaryOp::Sub)
                    && step.ops[0] == Value::temp(x)
                    && step.ops[1].is(ValueKind::Integer)
                {
                    if y != kNoId && y != v.index {
                        return Ok(false);
                    }
                    y = v.index;
                    vector::push(
                        &mut self.carriers,
                        body.operands[phi.extra_first.wrapping_add(k) as usize].index,
                    )?;
                }
            }
            k = k.wrapping_add(2);
        }
        if y == kNoId {
            return Ok(false);
        }
        let step = body.instructions[body.temps[y as usize].def as usize];
        let literal = body.literals[step.ops[1].index as usize].low as i64;
        if !(-kLatchStep..=kLatchStep).contains(&literal)
            || self.c.context().block_of[body.temps[y as usize].def as usize] == merge
            || !self.indexed_ahead(x, y, self.carriers.len() as u32)?
        {
            return Ok(false);
        }
        let body = self.c.lent_body_mut();
        let mut i = body.blocks[merge as usize].first;
        while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
            let other = body.instructions[i as usize];
            let first = phi_incoming(body, &other, self.carriers[0]);
            for k in 1..self.carriers.len() {
                let next = phi_incoming(body, &other, self.carriers[k]);
                if next != first && !same_literal(body, other.r#type, first, next) {
                    return Ok(false);
                }
            }
            i = body.instructions[i as usize].next;
        }
        let mut again = step;
        again.result = kNoId;
        again.next = kNoId;
        let id = append_instruction(body, again)?;
        let stepped = Value::temp(append_temp(body, step.r#type, id)?);
        body.instructions[id as usize].result = stepped.index;
        let only = body.instructions[body.blocks[self.carriers[0] as usize].last as usize];
        let mut from = self.carriers[0];
        if self.carriers.len() == 1 && only.op == Opcode::Jump {
            let previous = previous_in_block(body, from, body.blocks[from as usize].last);
            insert_after(body, from, previous, id);
        } else {
            from = append_block(body, BlockKind::Split)?;
            insert_after(body, from, kNoId, id);
            let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
            jump.ops[0] = Value::block(merge);
            jump.location = step.location;
            let added = append_instruction(body, jump)?;
            insert_after(body, from, id, added);
            let mut i = body.blocks[merge as usize].first;
            while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
                let other = body.instructions[i as usize];
                self.pairs.clear();
                let mut taken = false;
                let mut k = 0u32;
                while k.wrapping_add(1) < other.extra_count {
                    let pred = body.operands[other.extra_first.wrapping_add(k) as usize].index;
                    let carrier = self.carriers.contains(&pred);
                    if !(carrier && taken) {
                        taken = taken || carrier;
                        vector::push(
                            &mut self.pairs,
                            Value::block(if carrier { from } else { pred }),
                        )?;
                        vector::push(
                            &mut self.pairs,
                            body.operands
                                [other.extra_first.wrapping_add(k).wrapping_add(1) as usize],
                        )?;
                    }
                    k = k.wrapping_add(2);
                }
                let first = append_operands(body, &self.pairs, self.pairs.len() as u32)?;
                body.instructions[i as usize].extra_first = first;
                body.instructions[i as usize].extra_count = self.pairs.len() as u32;
                i = body.instructions[i as usize].next;
            }
            let mut last = 0;
            for at in 0..body.layout.len() {
                if self.carriers.contains(&body.layout[at]) {
                    last = at;
                }
            }
            for &carrier in &self.carriers {
                let term_id = body.blocks[carrier as usize].last;
                let mut term = body.instructions[term_id as usize];
                for k in 0..3 {
                    if term.ops[k].is(ValueKind::Block) && term.ops[k].index == merge {
                        term.ops[k] = Value::block(from);
                    }
                }
                body.instructions[term_id as usize] = term;
                for k in 0..term.extra_count {
                    let at = term.extra_first.wrapping_add(k) as usize;
                    if body.operands[at].is(ValueKind::Block) && body.operands[at].index == merge {
                        body.operands[at] = Value::block(from);
                    }
                }
            }
            vector::insert_fill(&mut body.layout, last + 1, 1, from)?;
            self.c.invalidate_cfg();
        }
        let body = self.c.body_mut();
        let placed = body.instructions[phi_id as usize];
        let mut k = 0u32;
        while k.wrapping_add(1) < placed.extra_count {
            if body.operands[placed.extra_first.wrapping_add(k) as usize].index == from {
                body.operands[placed.extra_first.wrapping_add(k).wrapping_add(1) as usize] =
                    stepped;
            }
            k = k.wrapping_add(2);
        }
        Ok(true)
    }
    fn run(&mut self) -> Result<bool, BadAlloc> {
        self.phis.clear();
        let body = self.c.lent_body();
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
                if body.instructions[i as usize].r#type.kind() == TypeKind::I64 {
                    vector::push(&mut self.phis, (b, i))?;
                }
                i = body.instructions[i as usize].next;
            }
        }
        if self.phis.is_empty() {
            return Ok(false);
        }
        self.c.entry_uses(Some(&PLACE_STEPS), false)?;
        self.uses = true;
        self.c.entry_block_of(Some(&PLACE_STEPS), false)?;
        self.block = true;
        let mut changed = false;
        for k in 0..self.phis.len() {
            changed = self.step_again(self.phis[k].0, self.phis[k].1)? || changed;
        }
        if changed {
            self.c.invalidate_uses();
            self.c.invalidate_block_of();
        }
        Ok(changed)
    }
}
impl Drop for LatchSteps<'_, '_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.phis));
        drop(std::mem::take(&mut self.pairs));
        drop(std::mem::take(&mut self.scaled));
        drop(std::mem::take(&mut self.carriers));
    }
}

pub fn place_steps(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if context.body.temps.len() < 3 {
        return Ok(false);
    }
    let mut pass = StepPlacement::new(context);
    let placed = pass.run()?;
    // pass remains alive through latches.run(), preserving source destruction
    // order. Its context reborrow is suspended; it owns only disjoint scratch.
    let mut latches = LatchSteps::new(pass.c.reborrow());
    Ok(latches.run()? || placed)
}
pub static PLACE_STEPS: PassFunction = PassFunction { run: place_steps };
