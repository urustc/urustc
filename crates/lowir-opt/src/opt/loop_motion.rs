use super::function_ir_h::*;
use super::ir_symbol_model_h::GSM_THREAD_LOCAL;
use super::loops_cpp::{find_loops, make_loop_preheader};
use super::loops_h::LoopForest;
use super::lowir_instruction_h::*;
use super::lowir_program_h::{FunctionBody, Temp};
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, HeldBody, HeldFunction, PassFunction};
use super::scalar_fold_cpp::normalize_integer;
use super::target_model_h;
use crate::compat::indexed::{DenseSlice, IndexSpace, LoopFilter, OptIdx};
use crate::compat::{BadAlloc, vector};
use std::convert::Infallible;

#[repr(C)]
#[derive(Clone, Copy)]
struct Term {
    value: Value,
    negative: bool,
}

// The body and cfg are the context's, reached through it at each use.
struct LoopMotion<'a, 'ctx> {
    c: HeldFunction<'a, 'ctx>,
    forest: LoopForest,
    in_register: Vec<u8>,
    feeds: Vec<u8>,
    fed: Vec<TempId>,
    uses: Vec<u32>,
    read: Vec<u32>,
    walk: u32,
    terms: Vec<Term>,
    invariants: Vec<Term>,
    variants: Vec<Term>,
    links: Vec<InstId>,
    order: Vec<InstId>,
    block_insts: Vec<InstId>,
    chains: Vec<(usize, usize)>,
    chain: Vec<u32>,
}

fn chain_family(inst: &Instruction, family: &mut BinaryOp) -> bool {
    if inst.op != Opcode::Binary
        || inst.result == kNoId
        || !inst.r#type.is_integer()
        || inst.r#type.kind() == TypeKind::I128
    {
        return false;
    }
    let op = BinaryOp(inst.sub);
    *family = if op == BinaryOp::Sub {
        BinaryOp::Add
    } else {
        op
    };
    matches!(
        op,
        BinaryOp::Add
            | BinaryOp::Sub
            | BinaryOp::Mul
            | BinaryOp::And
            | BinaryOp::Or
            | BinaryOp::Xor
    )
}
impl<'a, 'ctx> LoopMotion<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: HeldFunction::new(context),
            forest: LoopForest::default(),
            in_register: Vec::new(),
            feeds: Vec::new(),
            fed: Vec::new(),
            uses: Vec::new(),
            read: Vec::new(),
            walk: 0,
            terms: Vec::new(),
            invariants: Vec::new(),
            variants: Vec::new(),
            links: Vec::new(),
            order: Vec::new(),
            block_insts: Vec::new(),
            chains: Vec::new(),
            chain: Vec::new(),
        }
    }
}

impl LoopMotion<'_, '_> {
    #[inline(always)]
    fn body(&self) -> &FunctionBody {
        self.c.body()
    }

    #[inline(always)]
    fn body_mut(&mut self) -> &mut FunctionBody {
        self.c.body_mut()
    }

    #[inline(always)]
    fn invariant_filter(
        body: &FunctionBody,
        block_of: &[BlockId],
        filter: LoopFilter<'_>,
        v: Value,
    ) -> bool {
        if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
            return true;
        }
        let def = body.temps[v.index as usize].def;
        if def == kNoId {
            return false;
        }
        let def_block = block_of[def as usize];
        def_block != kNoId && !filter.contains(def_block)
    }

    #[inline(always)]
    fn invariant_dense<'i, 't>(
        insts: IndexSpace<'i>,
        tmps: IndexSpace<'t>,
        temps: DenseSlice<'t, '_, Temp>,
        block_of: DenseSlice<'i, '_, BlockId>,
        parameter_count: u32,
        filter: LoopFilter<'_>,
        v: Value,
    ) -> bool {
        if !v.is(ValueKind::Temp) || v.index < parameter_count {
            return true;
        }
        let Some(def) = insts.next_link(temps[tmps.expect(v.index)].def) else {
            return false;
        };
        let def_block = block_of[def];
        def_block != kNoId && !filter.contains(def_block)
    }

    fn literal_index(inst: &Instruction) -> bool {
        inst.op == Opcode::Index && inst.ops[1].is(ValueKind::Integer)
    }

    fn note_register_uses(&mut self) -> Result<(), BadAlloc> {
        // The body is read-only through both walks; the operand callback
        // writes only the separately owned in_register vector.
        let body = self.c.lent_body();
        crate::compat::cpp_try!(vector::assign(&mut self.in_register, body.temps.len(), 0));
        let inst_n = body.instructions.len().min(self.c.context().block_of.len());
        IndexSpace::with3(
            body.blocks.len(),
            inst_n,
            body.temps.len(),
            |blks, insts, tmps| {
                let blocks_d = blks.slice(&body.blocks);
                let insts_d = insts.slice(&body.instructions);
                let layout_d = blks.validate_slice(&body.layout);
                let mut in_reg = tmps.slice_mut(&mut self.in_register);
                for &b in layout_d {
                    let mut i = blocks_d[b].first;
                    while let Some(iid) = insts.next_link(i) {
                        let inst = &insts_d[iid];
                        let mut position = 0u32;
                        let Ok(()) = for_each_operand_const(
                            body,
                            inst,
                            #[inline(always)]
                            |v| -> Result<(), Infallible> {
                                let at = position;
                                position = position.wrapping_add(1);
                                let address = (inst.op == Opcode::Load && at == 0)
                                    || (inst.op == Opcode::Store && at == 1)
                                    || (Self::literal_index(inst) && at == 0);
                                if v.is(ValueKind::Temp) && !address {
                                    in_reg[tmps.expect(v.index)] = 1;
                                }
                                Ok(())
                            },
                        );
                        i = inst.next;
                    }
                }
                for _walk in 0..2 {
                    for &b in layout_d.iter().rev() {
                        let mut i = blocks_d[b].first;
                        while let Some(iid) = insts.next_link(i) {
                            let inst = &insts_d[iid];
                            if Self::literal_index(inst)
                                && in_reg[tmps.expect(inst.result)] != 0
                                && inst.ops[0].is(ValueKind::Temp)
                            {
                                in_reg[tmps.expect(inst.ops[0].index)] = 1;
                            }
                            i = inst.next;
                        }
                    }
                }
            },
        );
        Ok(())
    }

    #[inline(always)]
    /// Whether `inst` may run where the program would not have reached it:
    /// it cannot trap, and every processor of `target` has it. (A program
    /// reaches another instruction by testing the processor's features.)
    fn speculable_in(
        target: target_model_h::Target,
        body: &FunctionBody,
        inst: &Instruction,
    ) -> bool {
        if target_model_h::is_x86_64(target)
            && (inst.op == Opcode::FusedMultiplyAdd
                || inst.op == Opcode::Vector && !vector_is_baseline(VectorOp(inst.sub)))
        {
            return false;
        }
        if inst.op != Opcode::Binary || !inst.r#type.is_integer() {
            return true;
        }
        let op = BinaryOp(inst.sub);
        if op != BinaryOp::Div
            && op != BinaryOp::Mod
            && op != BinaryOp::UDiv
            && op != BinaryOp::UMod
        {
            return true;
        }
        if !inst.ops[1].is(ValueKind::Integer) {
            return false;
        }
        let divisor = normalize_integer(inst.r#type, body.literals[inst.ops[1].index as usize]);
        let is_signed = op == BinaryOp::Div || op == BinaryOp::Mod;
        (divisor.low != 0 || divisor.high != 0) && !(is_signed && divisor.low as i64 == -1)
    }

    fn costly(inst: &Instruction) -> bool {
        if inst.op != Opcode::Binary {
            return false;
        }
        let op = BinaryOp(inst.sub);
        op == BinaryOp::Mul
            || op == BinaryOp::Div
            || op == BinaryOp::Mod
            || op == BinaryOp::UDiv
            || op == BinaryOp::UMod
    }
    // The reader count is pass scratch beside the body it counts, so a
    // caller may hold a body reference across the demand.
    fn one_reader(body: &FunctionBody, uses: &mut Vec<u32>, t: TempId) -> Result<bool, BadAlloc> {
        if uses.len() != body.temps.len() {
            crate::compat::cpp_try!(count_uses(body, uses));
        }
        Ok(uses[t as usize] == 1)
    }

    // The members it reads are passed apart from the reader count it fills,
    // so inst may be an element of the context's body.
    fn worth_moving(
        c: &FunctionContext<'_>,
        in_register: &[u8],
        uses: &mut Vec<u32>,
        inst: &Instruction,
        calls: bool,
    ) -> Result<bool, BadAlloc> {
        if inst.r#type.kind() == TypeKind::I128
            || (inst.op == Opcode::Convert && convert_source_type(inst).kind() == TypeKind::I128)
        {
            return Ok(false);
        }
        {
            let costs = c.costs;
            let calls = calls && !costs.locals_survive_calls;
            Ok(match inst.op {
                Opcode::Addr => {
                    if calls
                        && target_model_h::is_aarch64(c.program().target)
                        && inst.ops[0].is(ValueKind::Symbol)
                        && c.program().symbols[inst.ops[0].index as usize]
                            .metadata
                            .facts
                            .storage
                            != GSM_THREAD_LOCAL
                        && !in_register.is_empty()
                        && in_register[inst.result as usize] != 0
                    {
                        return Ok(true);
                    }
                    !calls
                        && (!costs.scaled_memory_operands || in_register[inst.result as usize] != 0)
                }
                Opcode::Index => {
                    !calls
                        && (!costs.scaled_memory_operands
                            || !Self::literal_index(inst)
                            || in_register[inst.result as usize] != 0)
                }
                Opcode::Binary => !calls || Self::costly(inst),
                Opcode::Compare
                | Opcode::Copy
                | Opcode::Unary
                | Opcode::Select
                | Opcode::Convert => !calls,
                Opcode::Vector => {
                    // Keep a one-reader lane splat beside its multiply on Arm.
                    if !calls
                        && inst.sub == VectorOp::Pshufd.0
                        && inst.next != kNoId
                        && inst.ops[2].is(ValueKind::Integer)
                        && target_model_h::is_aarch64(c.program().target)
                        && crate::compat::cpp_try!(Self::one_reader(&c.body, uses, inst.result))
                    {
                        let next = &c.body.instructions[inst.next as usize];
                        let mask = c.body.literals[inst.ops[2].index as usize].low;
                        let shuffled = Value::temp(inst.result);
                        if mask <= 255
                            && mask.is_multiple_of(0x55)
                            && next.op == Opcode::Vector
                            && next.sub == VectorOp::Pmulld.0
                            && ((next.ops[0] == shuffled) != (next.ops[1] == shuffled))
                        {
                            return Ok(false);
                        }
                    }
                    !calls
                }
                _ => false,
            })
        }
    }
    fn find_feeders(&mut self, r#loop: u32) -> Result<(), BadAlloc> {
        for &t in &self.fed {
            self.feeds[t as usize] = 0;
        }
        self.fed.clear();
        // The body is read-only throughout this analysis; feeds and fed are
        // disjoint scratch owners.
        let target = self.c.context().program().target;
        let body = self.c.lent_body();
        if self.feeds.len() < body.temps.len() {
            crate::compat::cpp_try!(vector::resize(&mut self.feeds, body.temps.len(), 0));
        }
        let plain = |inst: &Instruction| {
            let kind = inst.op == Opcode::Binary
                || inst.op == Opcode::Compare
                || inst.op == Opcode::Copy
                || inst.op == Opcode::Unary
                || inst.op == Opcode::Select
                || inst.op == Opcode::Convert;
            kind && inst.result != kNoId
                && !inst.r#type.is_object()
                && inst.r#type.kind() != TypeKind::F80
                && inst.r#type.kind() != TypeKind::I128
                && !(inst.op == Opcode::Convert
                    && convert_source_type(inst).kind() == TypeKind::I128)
                && Self::speculable_in(target, body, inst)
        };
        let inst_n = body.instructions.len().min(self.c.context().block_of.len());
        IndexSpace::with3(
            body.blocks.len(),
            inst_n,
            body.temps.len(),
            |blks, insts, tmps| -> Result<(), BadAlloc> {
                let blocks_d = blks.slice(&body.blocks);
                let insts_d = insts.slice(&body.instructions);
                let temps_d = tmps.slice(&body.temps);
                let block_of_d = insts.slice(&self.c.context().block_of);
                let loop_blocks = blks.validate_slice(&self.forest.loops[r#loop as usize].blocks);
                let filter = self.forest.innermost.filter(r#loop);
                let param_count = body.parameter_count;
                let mut feeds_d = tmps.slice_mut(&mut self.feeds);
                let mut fed_v = tmps.bounded_vec(&mut self.fed);
                let mut changed = true;
                while changed {
                    changed = false;
                    for &b in loop_blocks {
                        let mut i = blocks_d[b].first;
                        while let Some(iid) = insts.next_link(i) {
                            let inst = &insts_d[iid];
                            if plain(inst)
                                && let Some(res) = tmps.next_link(inst.result)
                                && feeds_d[res] == 0
                            {
                                let mut leaves = true;
                                let Ok(()) = for_each_operand_const(
                                    body,
                                    inst,
                                    #[inline(always)]
                                    |v| -> Result<(), Infallible> {
                                        if leaves
                                            && !Self::invariant_dense(
                                                insts,
                                                tmps,
                                                temps_d,
                                                block_of_d,
                                                param_count,
                                                filter,
                                                *v,
                                            )
                                            && !tmps
                                                .get(v.index)
                                                .is_some_and(|tid| feeds_d[tid] != 0)
                                        {
                                            leaves = false;
                                        }
                                        Ok(())
                                    },
                                );
                                if leaves {
                                    feeds_d[res] = 1;
                                    crate::compat::cpp_try!(fed_v.push(res));
                                    changed = true;
                                }
                            }
                            i = inst.next;
                        }
                    }
                }
                for &t in fed_v.as_slice().iter().rev() {
                    let inst = &insts_d[insts.expect(temps_d[t].def)];
                    if !Self::costly(inst) && feeds_d[t] & 2 == 0 {
                        continue;
                    }
                    let Ok(()) = for_each_operand_const(
                        body,
                        inst,
                        #[inline(always)]
                        |v| -> Result<(), Infallible> {
                            if v.is(ValueKind::Temp)
                                && let Some(tid) = tmps.get(v.index)
                                && feeds_d[tid] != 0
                            {
                                feeds_d[tid] |= 2;
                            }
                            Ok(())
                        },
                    );
                }
                Ok(())
            },
        )
    }

    // The context is read only; the lazy reader count mutates only the
    // pass's uses vector, passed apart so callers keep their body views.
    fn chain_link(
        c: &FunctionContext<'_>,
        uses: &mut Vec<u32>,
        v: Value,
        family: BinaryOp,
        r#type: Type,
        block: BlockId,
    ) -> Result<bool, BadAlloc> {
        {
            let body = &*c.body;
            if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
                return Ok(false);
            }
            let def = body.temps[v.index as usize].def;
            let mut op = BinaryOp::Add;
            if def == kNoId
                || c.block_of[def as usize] != block
                || !chain_family(&body.instructions[def as usize], &mut op)
                || op != family
                || body.instructions[def as usize].r#type != r#type
            {
                return Ok(false);
            }
        }
        Self::one_reader(&c.body, uses, v.index)
    }

    fn widened(&self, r#loop: u32, root: InstId) -> bool {
        let body = self.body();
        let value = Value::temp(body.instructions[root as usize].result);
        let step = self.variants.len() == 1 && self.variants[0].value.is(ValueKind::Temp);
        for &b in &self.forest.loops[r#loop as usize].blocks {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                let op = ConvertOp(inst.sub);
                if (inst.op == Opcode::Index && inst.ops[1] == value)
                    || (inst.op == Opcode::Convert
                        && inst.ops[0] == value
                        && (op == ConvertOp::SExt || op == ConvertOp::ZExt))
                {
                    return true;
                }
                if inst.op == Opcode::Phi && step && inst.result == self.variants[0].value.index {
                    for k in (1..inst.extra_count).step_by(2) {
                        if body.operands[inst.extra_first.wrapping_add(k) as usize] == value {
                            return true;
                        }
                    }
                }
                i = inst.next;
            }
        }
        false
    }

    fn read_chain(&mut self, r#loop: u32, root: InstId, block: BlockId) -> Result<bool, BadAlloc> {
        const kChainTerms: usize = 16;
        // The body stays read-only through this traversal. All allocations
        // and writes are to scratch disjoint from it.
        let body = self.c.lent_body();
        let last = &body.instructions[root as usize];
        let mut family = BinaryOp::Add;
        chain_family(last, &mut family);
        self.terms.clear();
        self.links.clear();
        let mut stack = [(kNoId, false); kChainTerms];
        stack[0] = (root, false);
        let mut depth = 1;
        let mut fits = true;
        while depth > 0 {
            depth -= 1;
            let (id, subtracted) = stack[depth];
            let inst = &body.instructions[id as usize];
            self.read[id as usize] = self.walk;
            crate::compat::cpp_try!(vector::push(&mut self.links, id));
            let subtract = BinaryOp(inst.sub) == BinaryOp::Sub;
            for side in (0..2).rev() {
                let negative = subtracted != (side == 1 && subtract);
                let v = inst.ops[side];
                if fits
                    && crate::compat::cpp_try!(Self::chain_link(
                        self.c.context(),
                        &mut self.uses,
                        v,
                        family,
                        last.r#type,
                        block
                    ))
                    && depth < kChainTerms
                {
                    stack[depth] = (body.temps[v.index as usize].def, negative);
                    depth += 1;
                } else {
                    crate::compat::cpp_try!(vector::push(
                        &mut self.terms,
                        Term { value: v, negative }
                    ));
                }
                fits = fits && self.terms.len() + depth <= kChainTerms;
            }
        }
        if !fits {
            return Ok(false);
        }
        self.terms.reverse();
        self.invariants.clear();
        self.variants.clear();
        let mut named = false;
        let filter = self.forest.innermost.filter(r#loop);
        let block_of = &self.c.context().block_of;
        for &term in &self.terms {
            let fixed = Self::invariant_filter(body, block_of, filter, term.value);
            let terms = if fixed {
                &mut self.invariants
            } else {
                &mut self.variants
            };
            crate::compat::cpp_try!(vector::push(terms, term));
            named = named || (fixed && !term.value.is_literal());
        }
        if self.invariants.len() < 2 || self.variants.is_empty() || !named || self.links.len() < 2 {
            return Ok(false);
        }
        let mut no_wrap = false;
        for &link in &self.links {
            no_wrap = no_wrap || body.instructions[link as usize].flags & IF_NO_WRAP.0 != 0;
        }
        Ok(!no_wrap || last.r#type.kind() == TypeKind::I64 || !self.widened(r#loop, root))
    }

    // Borrow the term sequence separately from the instructions and order it updates.
    fn combine(
        terms: &[Term],
        family: BinaryOp,
        next: &mut usize,
        negative: &mut bool,
        links: &[InstId],
        instructions: &mut [Instruction],
        order: &mut Vec<InstId>,
    ) -> Result<Value, BadAlloc> {
        let mut first = 0;
        while first < terms.len() && terms[first].negative {
            first += 1;
        }
        *negative = first == terms.len();
        if *negative {
            first = 0;
        }
        let mut sum = terms[first].value;
        for (k, term) in terms.iter().enumerate() {
            if k == first {
                continue;
            }
            let id = links[*next];
            *next += 1;
            let step = &mut instructions[id as usize];
            step.sub = if term.negative && !*negative {
                BinaryOp::Sub.0
            } else {
                family.0
            };
            step.ops[0] = sum;
            step.ops[1] = term.value;
            step.flags &= !(IF_NO_WRAP.0 | IF_EXACT.0);
            crate::compat::cpp_try!(vector::push(order, id));
            sum = Value::temp(step.result);
        }
        Ok(sum)
    }

    fn reassociate(&mut self, r#loop: u32, calls: bool, apply: bool) -> Result<bool, BadAlloc> {
        let mut any = false;
        // Keep IDs across body edits. Read-only instruction borrows end before
        // the combine calls and relinking, and no operation grows body vectors.
        // All fallible growth here is on separately owned scratch vectors.
        {
            for at in 0..self.forest.loops[r#loop as usize].blocks.len() {
                let b = self.forest.loops[r#loop as usize].blocks[at];
                self.walk = self.walk.wrapping_add(1);
                {
                    let body = self.c.lent_body();
                    let ctx = self.c.context();
                    let inst_n = body.instructions.len().min(self.read.len());
                    crate::compat::cpp_try!(IndexSpace::with3(
                        body.blocks.len(),
                        inst_n,
                        body.temps.len(),
                        |blks, insts, tmps| -> Result<(), BadAlloc> {
                            let blocks_d = blks.slice(&body.blocks);
                            let insts_d = insts.slice(&body.instructions);
                            let temps_d = tmps.slice(&body.temps);
                            let mut read_d = insts.slice_mut(&mut self.read);
                            let mut block_insts = insts.bounded_vec(&mut self.block_insts);
                            let mut i = blocks_d[blks.expect(b)].first;
                            while let Some(iid) = insts.next_link(i) {
                                let inst = &insts_d[iid];
                                let mut family = BinaryOp::Add;
                                if chain_family(inst, &mut family) {
                                    let mut linked = false;
                                    for side in 0..2 {
                                        if crate::compat::cpp_try!(Self::chain_link(
                                            ctx,
                                            &mut self.uses,
                                            inst.ops[side],
                                            family,
                                            inst.r#type,
                                            b,
                                        )) {
                                            let def =
                                                temps_d[tmps.expect(inst.ops[side].index)].def;
                                            read_d[insts.expect(def)] = self.walk;
                                            linked = true;
                                        }
                                    }
                                    if linked {
                                        crate::compat::cpp_try!(block_insts.push(iid));
                                    }
                                }
                                i = inst.next;
                            }
                            Ok(())
                        },
                    ));
                }
                self.order.clear();
                self.chains.clear();
                for k in (0..self.block_insts.len()).rev() {
                    let i = self.block_insts[k];
                    let mut family = BinaryOp::Add;
                    if self.read[i as usize] == self.walk
                        || !crate::compat::cpp_try!(Self::worth_moving(
                            self.c.context(),
                            &self.in_register,
                            &mut self.uses,
                            &self.c.lent_body().instructions[i as usize],
                            calls,
                        ))
                        || !crate::compat::cpp_try!(self.read_chain(r#loop, i, b))
                    {
                        continue;
                    }
                    chain_family(&self.body().instructions[i as usize], &mut family);
                    if !apply {
                        return Ok(true);
                    }
                    self.links.rotate_left(1); // Keep the root's result for its readers.
                    let start = self.order.len();
                    let mut next = 0;
                    let mut negative = false;
                    let fixed = crate::compat::cpp_try!(Self::combine(
                        &self.invariants,
                        family,
                        &mut next,
                        &mut negative,
                        &self.links,
                        &mut self.c.lent_body_mut().instructions,
                        &mut self.order,
                    ));
                    crate::compat::cpp_try!(vector::reserve_one(&mut self.variants));
                    self.variants.insert(
                        1,
                        Term {
                            value: fixed,
                            negative,
                        },
                    );
                    crate::compat::cpp_try!(Self::combine(
                        &self.variants,
                        family,
                        &mut next,
                        &mut negative,
                        &self.links,
                        &mut self.c.lent_body_mut().instructions,
                        &mut self.order,
                    ));
                    crate::compat::cpp_try!(vector::push(
                        &mut self.chains,
                        (start, self.order.len()),
                    ));
                    for at in start..self.order.len() {
                        self.chain[self.order[at] as usize] = self.chains.len() as u32;
                    }
                }
                if self.chains.is_empty() {
                    continue;
                }
                any = true;
                let body = self.c.lent_body_mut();
                let mut prev = kNoId;
                let mut append = |body: &mut FunctionBody, i| {
                    if prev == kNoId {
                        body.blocks[b as usize].first = i;
                    } else {
                        body.instructions[prev as usize].next = i;
                    }
                    prev = i;
                };
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let after = body.instructions[i as usize].next;
                    let chain = self.chain[i as usize];
                    if chain == 0 {
                        append(body, i);
                    } else {
                        let (start, end) = self.chains[chain as usize - 1];
                        if self.order[end - 1] == i {
                            for at in start..end {
                                append(body, self.order[at]);
                            }
                        }
                    }
                    i = after;
                }
                body.instructions[prev as usize].next = kNoId;
                body.blocks[b as usize].last = prev;
                for &i in &self.order {
                    self.chain[i as usize] = 0;
                }
            }
        }
        Ok(any)
    }

    fn sweep(&mut self, r#loop: u32, apply: bool) -> Result<bool, BadAlloc> {
        if apply && self.forest.loops[r#loop as usize].preheader == kNoId {
            return Ok(false);
        }
        // The forest is read-only during a sweep. Instruction reads finish
        // before unlink/insert; those operations only relink existing
        // instructions.
        {
            let mut calls = false;
            {
                let body = self.body();
                IndexSpace::with2(body.blocks.len(), body.instructions.len(), |blks, insts| {
                    let blocks_d = blks.slice(&body.blocks);
                    let insts_d = insts.slice(&body.instructions);
                    for &b in &self.forest.loops[r#loop as usize].blocks {
                        let mut i = blocks_d[blks.expect(b)].first;
                        while !calls && let Some(iid) = insts.next_link(i) {
                            let inst = &insts_d[iid];
                            calls = inst.op == Opcode::Call || inst.op == Opcode::Asm;
                            i = inst.next;
                        }
                        if calls {
                            break;
                        }
                    }
                });
            }
            let feeders = calls && !self.c.context().costs.locals_survive_calls;
            if feeders {
                crate::compat::cpp_try!(self.find_feeders(r#loop));
            }
            let pre = self.forest.loops[r#loop as usize].preheader;
            let mut tail = if apply {
                let body = self.body();
                previous_in_block(body, pre, body.blocks[pre as usize].last)
            } else {
                kNoId
            };
            if !apply && crate::compat::cpp_try!(self.reassociate(r#loop, calls, false)) {
                return Ok(true);
            }
            let mut any = false;
            let mut moved = true;
            while moved {
                moved = false;
                any = (apply && crate::compat::cpp_try!(self.reassociate(r#loop, calls, true)))
                    || any;
                let (num_blocks, num_insts, num_temps) = {
                    let body = self.body();
                    let block_of_len = self.c.context().block_of.len();
                    (
                        body.blocks.len(),
                        body.instructions.len().min(block_of_len),
                        body.temps.len(),
                    )
                };
                let probe_hit = crate::compat::cpp_try!(IndexSpace::with3(
                    num_blocks,
                    num_insts,
                    num_temps,
                    |blks, insts, tmps| -> Result<bool, BadAlloc> {
                        let loop_len = self.forest.loops[r#loop as usize].blocks.len();
                        let header = self.forest.loops[r#loop as usize].header;
                        for at in 0..loop_len {
                            let b = self.forest.loops[r#loop as usize].blocks[at];
                            let b_idx = blks.expect(b);
                            let dom_latches = b == header
                                || self.forest.loops[r#loop as usize]
                                    .latches
                                    .iter()
                                    .all(|&latch| self.c.context().cfg.dominates(b, latch));
                            let mut certain = b == header;
                            let mut prev = OptIdx::NONE;
                            let mut i = self.body().blocks[b_idx.usize()].first;
                            while let Some(first_iid) = insts.next_link(i) {
                                let mut hoist = None;
                                {
                                    let body = self.c.lent_body();
                                    let ctx = self.c.context();
                                    let insts_d = insts.slice(&body.instructions);
                                    let temps_d = tmps.slice(&body.temps);
                                    let block_of_d = insts.slice(&ctx.block_of);
                                    let feeds_d = feeders.then(|| tmps.slice(&self.feeds));
                                    let filter = self.forest.innermost.filter(r#loop);
                                    let param_count = body.parameter_count;
                                    let mut cur = first_iid;
                                    loop {
                                        let inst = &insts_d[cur];
                                        let next = inst.next;
                                        let cheap_conditional_extract = !dom_latches
                                            && ctx.level >= 2
                                            && !Self::costly(inst)
                                            && match inst.op {
                                                Opcode::Binary => {
                                                    matches!(
                                                        BinaryOp(inst.sub),
                                                        BinaryOp::UShr
                                                            | BinaryOp::Shr
                                                            | BinaryOp::And
                                                    ) && inst.ops[0].is(ValueKind::Temp)
                                                        && inst.ops[1].is(ValueKind::Integer)
                                                }
                                                Opcode::Convert => {
                                                    matches!(
                                                        ConvertOp(inst.sub),
                                                        ConvertOp::Trunc
                                                            | ConvertOp::ZExt
                                                            | ConvertOp::SExt
                                                    ) && inst.ops[0].is(ValueKind::Temp)
                                                }
                                                Opcode::Copy => inst.ops[0].is(ValueKind::Temp),
                                                _ => false,
                                            }
                                            && !crate::compat::cpp_try!(Self::one_reader(
                                                body,
                                                &mut self.uses,
                                                inst.ops[0].index
                                            ));
                                        let mut r#move = is_pure(inst)
                                            && inst.op != Opcode::Phi
                                            && !inst.r#type.is_object()
                                            && inst.r#type.kind() != TypeKind::F80
                                            && !cheap_conditional_extract
                                            && (crate::compat::cpp_try!(Self::worth_moving(
                                                ctx,
                                                &self.in_register,
                                                &mut self.uses,
                                                inst,
                                                calls
                                            )) || feeds_d.is_some_and(|f| {
                                                f[tmps.expect(inst.result)] & 2 != 0
                                            }))
                                            && (certain
                                                || Self::speculable_in(
                                                    ctx.program().target,
                                                    body,
                                                    inst,
                                                ));
                                        if r#move {
                                            let Ok(()) = for_each_operand_const(
                                                body,
                                                inst,
                                                #[inline(always)]
                                                |v| -> Result<(), Infallible> {
                                                    if r#move
                                                        && !Self::invariant_dense(
                                                            insts,
                                                            tmps,
                                                            temps_d,
                                                            block_of_d,
                                                            param_count,
                                                            filter,
                                                            *v,
                                                        )
                                                    {
                                                        r#move = false;
                                                    }
                                                    Ok(())
                                                },
                                            );
                                        }
                                        if r#move {
                                            hoist = Some((cur, next));
                                            break;
                                        }
                                        certain = certain
                                            && (is_pure(inst)
                                                || inst.op == Opcode::Load
                                                || inst.op == Opcode::Store);
                                        prev = cur.opt();
                                        match insts.next_link(next) {
                                            Some(nid) => cur = nid,
                                            None => break,
                                        }
                                    }
                                }
                                let Some((iid, next)) = hoist else {
                                    break;
                                };
                                if !apply {
                                    return Ok(true);
                                }
                                let iid_raw = iid.raw();
                                let body = self.body_mut();
                                unlink_after(body, b, prev.raw(), iid_raw);
                                insert_after(body, pre, tail, iid_raw);
                                if !certain {
                                    let moved_inst = &mut body.instructions[iid.usize()];
                                    moved_inst.flags &= !(IF_NO_WRAP.0 | IF_EXACT.0 | IF_NONNULL.0);
                                    if moved_inst.op == Opcode::Index {
                                        moved_inst.set_index_bounds(IndexBounds::None);
                                    }
                                }
                                tail = iid_raw;
                                self.c.block_map_mut()[iid.usize()] = pre;
                                #[cfg(not(feature = "telemetry-off"))]
                                {
                                    let stats = self.c.stats_mut();
                                    stats.invariants_hoisted =
                                        stats.invariants_hoisted.wrapping_add(1);
                                }
                                #[cfg(feature = "telemetry-off")]
                                {
                                    self.c.stats_mut().invariants_hoisted.pre_increment();
                                }
                                moved = true;
                                any = true;
                                i = next;
                            }
                        }
                        Ok(false)
                    },
                ));
                if probe_hit {
                    return Ok(true);
                }
            }
            Ok(any)
        }
    }

    fn run(&mut self) -> Result<bool, BadAlloc> {
        // Every whole-context demand ends before the CFG is read again; no CFG
        // reference crosses ensure_cfg.
        {
            crate::compat::cpp_try!(self.c.ensure_cfg());
            crate::compat::cpp_try!(find_loops(
                self.c.lent_body(),
                &self.c.context().cfg,
                &mut self.forest
            ));
            if self.forest.loops.is_empty() {
                return Ok(false);
            }
            crate::compat::cpp_try!(self.c.entry_block_of(Some(&HOIST_LOOP_INVARIANTS), true));
            crate::compat::cpp_try!(self.note_register_uses());
            self.uses.clear();
            let size = self.body().instructions.len();
            crate::compat::cpp_try!(vector::assign(&mut self.read, size, 0));
            crate::compat::cpp_try!(vector::assign(&mut self.chain, size, 0));
            let mut changed = false;
            for _round in 0..16 {
                let mut one = false;
                for r#loop in 0..self.forest.loops.len() as u32 {
                    one = (self.forest.loops[r#loop as usize].preheader == kNoId
                        && crate::compat::cpp_try!(self.sweep(r#loop, false))
                        && {
                            let (body, cfg) = self.c.body_with_cfg();
                            crate::compat::cpp_try!(make_loop_preheader(
                                body,
                                cfg,
                                &self.forest,
                                r#loop
                            ))
                        })
                        || one;
                }
                if !one {
                    break;
                }
                changed = true;
                self.c.invalidate_cfg();
                crate::compat::cpp_try!(self.c.ensure_cfg());
                crate::compat::cpp_try!(find_loops(
                    self.c.lent_body(),
                    &self.c.context().cfg,
                    &mut self.forest
                ));
                {
                    let (body, blocks) = self.c.body_with_block_map_mut();
                    crate::compat::cpp_try!(map_instruction_blocks(body, blocks));
                }
                self.c.invalidate_block_of();
                self.uses.clear();
                let size = self.body().instructions.len();
                crate::compat::cpp_try!(vector::resize(&mut self.read, size, 0));
                crate::compat::cpp_try!(vector::resize(&mut self.chain, size, 0));
            }
            let mut r#loop = self.forest.loops.len() as u32;
            while r#loop != 0 {
                r#loop = r#loop.wrapping_sub(1);
                changed = crate::compat::cpp_try!(self.sweep(r#loop, true)) || changed;
            }
            Ok(changed)
        }
    }
}
impl Drop for LoopMotion<'_, '_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.chain));
        drop(std::mem::take(&mut self.chains));
        drop(std::mem::take(&mut self.block_insts));
        drop(std::mem::take(&mut self.order));
        drop(std::mem::take(&mut self.links));
        drop(std::mem::take(&mut self.variants));
        drop(std::mem::take(&mut self.invariants));
        drop(std::mem::take(&mut self.terms));
        drop(std::mem::take(&mut self.read));
        drop(std::mem::take(&mut self.uses));
        drop(std::mem::take(&mut self.fed));
        drop(std::mem::take(&mut self.feeds));
        drop(std::mem::take(&mut self.in_register));
        drop(std::mem::take(&mut self.forest));
    }
}

pub static HOIST_LOOP_INVARIANTS: PassFunction = PassFunction {
    run: hoist_loop_invariants,
};

pub fn hoist_loop_invariants(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = LoopMotion::new(context);
    pass.run()
}
