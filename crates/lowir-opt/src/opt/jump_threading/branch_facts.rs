use super::*;
pub(super) fn find_use_dominators_in(
    body: &FunctionBody,
    block_of: &[BlockId],
    cfg: &Cfg,
    use_dom_buf: &mut Vec<BlockId>,
    read_past_buf: &mut Vec<u8>,
) -> Result<(), BadAlloc> {
    IndexSpace::with3(
        cfg.block_count as usize,
        body.instructions.len(),
        body.temps.len(),
        |blks, insts, tmps| -> Result<(), BadAlloc> {
            let mut use_dom = crate::compat::cpp_try!(tmps.assign_opt_table(blks, use_dom_buf));
            crate::compat::cpp_try!(vector::assign(read_past_buf, tmps.len(), 0u8));
            let mut read_past = tmps.slice_mut(read_past_buf);
            let blocks = blks.slice(&body.blocks);
            let instructions = insts.slice(&body.instructions);
            let temps = tmps.slice(&body.temps);
            let block_of_d = insts.slice(block_of);
            let flags = blks.slice(&cfg.flags);
            let rpo = blks.slice(&cfg.rpo_index);
            let dom_in = blks.slice(&cfg.dom_in);
            let dom_out = blks.slice(&cfg.dom_out);
            let idom = cfg.idom.bind_dense(blks, blks);
            let operands = body.operands.as_slice();
            for &b_raw in &body.layout {
                let Some(b) = blks.get(b_raw) else {
                    continue;
                };
                if flags[b] & BF_REACHABLE == 0 {
                    continue;
                }
                let mut i = blocks[b].first;
                while let Some(idx) = insts.next_link(i) {
                    let inst = &instructions[idx];
                    if inst.op == Opcode::Phi {
                        let start = inst.extra_first as usize;
                        let end = start + (inst.extra_count & !1) as usize;
                        if let Some(extra) = operands.get(start..end) {
                            for pair in extra.as_chunks::<2>().0 {
                                let Some(from) = blks.get(pair[0].index) else {
                                    continue;
                                };
                                if flags[from] & BF_REACHABLE == 0 {
                                    continue;
                                }
                                let v = pair[1];
                                if v.is(ValueKind::Temp)
                                    && let Some(vt) = tmps.get(v.index)
                                {
                                    let def = insts.next_link(temps[vt].def);
                                    let passed = from != b
                                        && def.is_some_and(|d| block_of_d[d] == from.raw());
                                    if !passed
                                        || def.is_none_or(|d| instructions[d].op != Opcode::Phi)
                                    {
                                        note_use_dom(
                                            vt,
                                            from,
                                            dom_in,
                                            dom_out,
                                            rpo,
                                            idom,
                                            &mut use_dom,
                                        );
                                    }
                                    if !passed {
                                        read_past[vt] = 1;
                                    }
                                }
                            }
                        }
                        i = inst.next;
                        continue;
                    }
                    for &v in &inst.ops {
                        if v.is(ValueKind::Temp)
                            && let Some(vt) = tmps.get(v.index)
                        {
                            let def_blk = insts
                                .next_link(temps[vt].def)
                                .map_or(kNoId, |d| block_of_d[d]);
                            if def_blk != b_raw {
                                note_use_dom(vt, b, dom_in, dom_out, rpo, idom, &mut use_dom);
                                read_past[vt] = 1;
                            }
                        }
                    }
                    if inst.extra_count != 0 {
                        let start = inst.extra_first as usize;
                        let end = start + inst.extra_count as usize;
                        if let Some(extra) = operands.get(start..end) {
                            for &v in extra {
                                if v.is(ValueKind::Temp)
                                    && let Some(vt) = tmps.get(v.index)
                                {
                                    let def_blk = insts
                                        .next_link(temps[vt].def)
                                        .map_or(kNoId, |d| block_of_d[d]);
                                    if def_blk != b_raw {
                                        note_use_dom(
                                            vt,
                                            b,
                                            dom_in,
                                            dom_out,
                                            rpo,
                                            idom,
                                            &mut use_dom,
                                        );
                                        read_past[vt] = 1;
                                    }
                                }
                            }
                        }
                    }
                    i = inst.next;
                }
            }
            Ok(())
        },
    )
}
#[allow(clippy::too_many_arguments)]
pub(super) fn successor_holding_dense<'b>(
    m: ValidIdx<'b>,
    t: TempId,
    use_dom: &[BlockId],
    blks: IndexSpace<'b>,
    dom_in: DenseSlice<'b, '_, u32>,
    dom_out: DenseSlice<'b, '_, u32>,
    idom: DenseSlice<'b, '_, OptIdx<'b>>,
    preds: BoundCsr<'b, 'b, '_>,
) -> Option<ValidIdx<'b>> {
    let x_raw = use_dom.get(t as usize).copied().unwrap_or(kNoId);
    if x_raw == kNoId || x_raw == m.raw() {
        return None;
    }
    let mut x = blks.get(x_raw)?;
    let m_in = dom_in[m];
    let m_out = dom_out[m];
    if !(m_in <= dom_in[x] && dom_out[x] <= m_out) {
        return None;
    }
    loop {
        let parent = idom[x].get()?;
        if parent == m {
            break;
        }
        x = parent;
    }
    let x_in = dom_in[x];
    let x_out = dom_out[x];
    for &pred in preds.row(x) {
        if pred != m && !(x_in <= dom_in[pred] && dom_out[pred] <= x_out) {
            return None;
        }
    }
    Some(x)
}
#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub(super) fn entered_nonzero_dense<'b, 'i, 't>(
    blocks: DenseSlice<'b, '_, Block>,
    insts: IndexSpace<'i>,
    instructions: DenseSlice<'i, '_, Instruction>,
    tmps: IndexSpace<'t>,
    temps: DenseSlice<'t, '_, Temp>,
    literals: &[Literal],
    v: Value,
    p: ValidIdx<'b>,
    to: ValidIdx<'b>,
) -> bool {
    let Some(t) = insts.next_link(blocks[p].last) else {
        return false;
    };
    let br = &instructions[t];
    if br.op != Opcode::Branch
        || br.ops[1].index == br.ops[2].index
        || !br.ops[0].is(ValueKind::Temp)
    {
        return false;
    }
    let taken = br.ops[1].index == to.raw();
    if br.ops[0] == v {
        return taken;
    }
    let Some(bt) = tmps.get(br.ops[0].index) else {
        return false;
    };
    let Some(def) = insts.next_link(temps[bt].def) else {
        return false;
    };
    let cmp = &instructions[def];
    if cmp.op != Opcode::Compare {
        return false;
    }
    let pred = ComparePredicate(cmp.sub);
    if pred != ComparePredicate::Eq && pred != ComparePredicate::Ne {
        return false;
    }
    let mut zero = EMPTY;
    cmp.ops[0] == v
        && literal_constant_in(literals, cmp.ops[1], &mut zero)
        && zero.kind == ValueKind::Integer
        && zero.bits.low == 0
        && zero.bits.high == 0
        && (pred == ComparePredicate::Ne) == taken
}
#[inline(always)]
pub(super) fn tested_dense<'i, 't>(
    tmps: IndexSpace<'t>,
    temps: DenseSlice<'t, '_, Temp>,
    insts: IndexSpace<'i>,
    instructions: DenseSlice<'i, '_, Instruction>,
    br: &Instruction,
) -> Value {
    let mut v = br.ops[0];
    if !v.is(ValueKind::Temp) {
        return Value::none();
    }
    if let Some(vt) = tmps.get(v.index)
        && let Some(def) = insts.next_link(temps[vt].def)
    {
        let inst = &instructions[def];
        if inst.op == Opcode::Compare {
            v = inst.ops[0];
        }
    }
    v
}
#[inline(always)]
pub(super) fn add_nonzero_phi<'i, 't>(
    tmps: IndexSpace<'t>,
    temps: DenseSlice<'t, '_, Temp>,
    insts: IndexSpace<'i>,
    instructions: DenseSlice<'i, '_, Instruction>,
    v: Value,
    nonzero: &mut DenseSliceMut<'t, '_, u8>,
    phis: &mut BoundedVec<'t, '_>,
) -> Result<(), BadAlloc> {
    if !v.is(ValueKind::Temp) {
        return Ok(());
    }
    let Some(vt) = tmps.get(v.index) else {
        return Ok(());
    };
    if nonzero[vt] != 0 {
        return Ok(());
    }
    let Some(def) = insts.next_link(temps[vt].def) else {
        return Ok(());
    };
    if instructions[def].op != Opcode::Phi {
        return Ok(());
    }
    let t = temps[vt].r#type;
    if (t.is_integer() || t.is_pointer()) && t.kind() != TypeKind::I128 {
        nonzero[vt] = 1;
        crate::compat::cpp_try!(phis.push(vt));
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
pub(super) fn input_holds_nonzero<'b, 'i, 't>(
    program: &Program,
    blocks: DenseSlice<'b, '_, Block>,
    insts: IndexSpace<'i>,
    instructions: DenseSlice<'i, '_, Instruction>,
    tmps: IndexSpace<'t>,
    temps: DenseSlice<'t, '_, Temp>,
    literals: &[Literal],
    preds: BoundCsr<'b, 'b, '_>,
    idom: DenseSlice<'b, '_, OptIdx<'b>>,
    nonzero: DenseSlice<'t, '_, u8>,
    v: Value,
    p: ValidIdx<'b>,
    to: ValidIdx<'b>,
) -> bool {
    let defined = |u: Value| {
        u.is(ValueKind::Slot)
            || (u.is(ValueKind::Symbol)
                && matches!(
                    program.symbols[u.index as usize].kind,
                    SymbolKind::GlobalDefinition | SymbolKind::FunctionDefinition
                ))
    };
    let mut c = EMPTY;
    if literal_constant_in(literals, v, &mut c) {
        return c.kind == ValueKind::Integer && (c.bits.low != 0 || c.bits.high != 0);
    }
    if v.is(ValueKind::Symbol) {
        return defined(v);
    }
    if !v.is(ValueKind::Temp) {
        return false;
    }
    let Some(vt) = tmps.get(v.index) else {
        return false;
    };
    if nonzero[vt] != 0
        || entered_nonzero_dense(blocks, insts, instructions, tmps, temps, literals, v, p, to)
    {
        return true;
    }
    if let Some(def) = insts.next_link(temps[vt].def) {
        let def_inst = &instructions[def];
        if def_inst.op == Opcode::Copy && def_inst.flags & IF_NONNULL.0 != 0 {
            return true;
        }
        if def_inst.op == Opcode::Addr && defined(def_inst.ops[0]) {
            return true;
        }
    }
    let mut d_opt = p.opt();
    let mut depth = 0;
    while depth < kDominatorFactDepth
        && let Some(d) = d_opt.get()
    {
        let d_preds = preds.row(d);
        if d_preds.len() == 1
            && entered_nonzero_dense(
                blocks,
                insts,
                instructions,
                tmps,
                temps,
                literals,
                v,
                d_preds[0],
                d,
            )
        {
            return true;
        }
        d_opt = idom[d];
        depth += 1;
    }
    false
}

struct PhiCandidate {
    m: BlockId,
    work: u32,
    short_test: bool,
    copyable: bool,
    repair_phis: bool,
    private_values: bool,
    kept: [BlockId; 2],
    phis: u32,
    term_op1: BlockId,
    term_op2: BlockId,
    preds: Vec<BlockId>,
}

// On a particular incoming edge the high bits may carry a variable
// payload while the low bits already determine the entire tag.
fn truncated_mask(
    inst: &Instruction,
    input: Value,
    temps: &[Temp],
    instructions: &[Instruction],
    literals: &[Literal],
    packed: Option<&[Value]>,
) -> Option<Constant> {
    let ty = inst.r#type;
    if ConvertOp(inst.sub) != ConvertOp::Trunc || !ty.is_integer() {
        return None;
    }
    let source = convert_source_type(inst);
    let producer = |v: Value| {
        if !v.is(ValueKind::Temp) {
            return None;
        }
        let def = instructions.get(temps.get(v.index as usize)?.def as usize)?;
        (def.result == v.index && def.r#type == source).then_some(def)
    };
    let def = producer(input)?;
    let shifted_out = |d: &Instruction| {
        let width = value_bits(ty);
        width != 0
            && d.op == Opcode::Binary
            && BinaryOp(d.sub) == BinaryOp::Shl
            && d.ops[1].is(ValueKind::Integer)
            && literals.get(d.ops[1].index as usize).is_some_and(|n| {
                n.high == 0 && n.low >= u64::from(width) && n.low < u64::from(value_bits(source))
            })
    };
    if let Some(operands) = packed {
        // Both inputs of an inner join can place their payload above
        // the tag. Inspect one level only, including for loop phis.
        if shifted_out(def)
            || (def.op == Opcode::Phi && def.extra_count == 4 && {
                let i = def.extra_first as usize;
                [operands[i + 1], operands[i + 3]]
                    .into_iter()
                    .all(|v| producer(v).is_some_and(shifted_out))
            })
        {
            return Some(integer_constant(ty, Literal { low: 0, high: 0 }));
        }
    }
    if def.op != Opcode::Binary {
        return None;
    }
    let mut mask = EMPTY;
    if !literal_constant_in(literals, def.ops[1], &mut mask) {
        return None;
    }
    match BinaryOp(def.sub) {
        BinaryOp::Or
            if is_all_ones(ty, &mask)
                || (packed.is_some() && producer(def.ops[0]).is_some_and(shifted_out)) =>
        {
            Some(integer_constant(ty, mask.bits))
        }
        BinaryOp::And if is_integer(ty, &mask, 0) => Some(integer_constant(ty, mask.bits)),
        _ => None,
    }
}

impl<'a, 'ctx> JumpThreading<'a, 'ctx> {
    pub(super) fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        let buffers = BUFFERS.with(RefCell::take);
        Self {
            c: context,
            switch_values: RefCell::new(IntegerMap::new()),
            edits: 1,
            counted: false,
            scratch: buffers.scratch,
            local: buffers.local,
            local_stamp: buffers.local_stamp,
            slot_of: buffers.slot_of,
            inputs: buffers.inputs,
            mark: buffers.mark,
            phi_pos: buffers.phi_pos,
            use_dom: buffers.use_dom,
            read_past: buffers.read_past,
            accessed: buffers.accessed,
            accessed_built: false,
            loop_mark: buffers.loop_mark,
            loop_work: buffers.loop_work,
            loop_header: kNoId,
            heads_loop: false,
            loop_epoch: 0,
            loop_entries: 0,
            epoch: 0,
            demoted: 0,
            touched: false,
            moved: false,
            literal_only: false,
        }
    }
    pub(super) fn demoted(&self) -> u32 {
        self.demoted
    }
    pub(super) fn moved(&self) -> bool {
        self.moved
    }
    pub(super) fn find_loop(&mut self, s: BlockId) -> Result<bool, BadAlloc> {
        if self.loop_header == s {
            return Ok(self.heads_loop);
        }
        self.loop_header = s;
        self.heads_loop = false;
        self.loop_entries = 0;
        let cfg = &self.c.cfg;
        let n = cfg.block_count as usize;
        if self.loop_mark.len() < n {
            crate::compat::cpp_try!(vector::resize(&mut self.loop_mark, n, 0));
        }
        self.loop_epoch = self.loop_epoch.wrapping_add(1);
        let epoch = self.loop_epoch;
        crate::compat::cpp_try!(IndexSpace::with(n, |blks| -> Result<(), BadAlloc> {
            let Some(s_idx) = blks.get(s) else {
                return Ok(());
            };
            let flags = blks.slice(&cfg.flags);
            let dom_in = blks.slice(&cfg.dom_in);
            let dom_out = blks.slice(&cfg.dom_out);
            let pred = cfg.pred.bind(blks, blks);
            let mut loop_mark = blks.slice_mut(&mut self.loop_mark);
            let mut loop_work = blks.bounded_vec(&mut self.loop_work);
            let s_in = dom_in[s_idx];
            let s_out = dom_out[s_idx];
            loop_mark[s_idx] = epoch;
            for &u in pred.row(s_idx) {
                if flags[u] & BF_REACHABLE == 0 || u == s_idx {
                    continue;
                }
                if !(s_in <= dom_in[u] && dom_out[u] <= s_out) {
                    self.loop_entries = self.loop_entries.wrapping_add(1);
                } else if loop_mark[u] != epoch {
                    self.heads_loop = true;
                    loop_mark[u] = epoch;
                    crate::compat::cpp_try!(loop_work.push(u));
                }
            }
            while let Some(x) = loop_work.pop() {
                for &y in pred.row(x) {
                    if flags[y] & BF_REACHABLE != 0
                        && loop_mark[y] != epoch
                        && s_in <= dom_in[y]
                        && dom_out[y] <= s_out
                    {
                        loop_mark[y] = epoch;
                        crate::compat::cpp_try!(loop_work.push(y));
                    }
                }
            }
            Ok(())
        }));
        Ok(self.heads_loop)
    }
    pub(super) fn in_found_loop(&self, b: BlockId) -> bool {
        b != kNoId
            && (b as usize) < self.loop_mark.len()
            && self.loop_mark[b as usize] == self.loop_epoch
    }
    pub(super) fn rotates_to(&self, into: BlockId) -> bool {
        let cfg = &self.c.cfg;
        for &u in cfg.pred.row_slice(self.loop_header) {
            if u != self.loop_header
                && cfg.reachable(u)
                && self.in_found_loop(u)
                && !cfg.dominates(into, u)
            {
                return false;
            }
        }
        true
    }
    pub(super) fn keeps_loop_entry(
        &mut self,
        s: BlockId,
        p: BlockId,
        to: BlockId,
        also: BlockId,
        all_edges: bool,
    ) -> Result<bool, BadAlloc> {
        if !crate::compat::cpp_try!(self.find_loop(s)) {
            return Ok(true);
        }
        let to_inside = to != s && self.in_found_loop(to);
        let also_inside = also != s && self.in_found_loop(also);
        let cfg = &self.c.cfg;
        if self.in_found_loop(p) {
            return Ok(
                (!to_inside || cfg.dominates(to, p)) && (!also_inside || cfg.dominates(also, p))
            );
        }
        Ok(!(to_inside && also_inside)
            && (!(to_inside || also_inside)
                || (all_edges
                    && self.loop_entries == 1
                    && self.rotates_to(if to_inside { to } else { also }))))
    }
    pub(super) fn keep_loop_entries<F>(
        &mut self,
        s: BlockId,
        redirects: &mut Vec<(BlockId, BlockId)>,
        mut applies: F,
        merges: Option<MergeTargets<'_, '_>>,
    ) -> Result<(), BadAlloc>
    where
        F: FnMut(&Self, BlockId, BlockId) -> Result<bool, BadAlloc>,
    {
        let merged = merges.as_ref().map_or(0, |m| m.0.len());
        if (redirects.is_empty() && merged == 0) || !crate::compat::cpp_try!(self.find_loop(s)) {
            return Ok(());
        }
        let mut into = kNoId;
        let mut entering = 0u32;
        let mut rotates = true;
        let mut enters = |this: &Self,
                          from: BlockId,
                          to: BlockId,
                          outside: Option<BlockId>|
         -> Result<(), BadAlloc> {
            if let Some(q) = outside {
                rotates = rotates && !this.in_found_loop(q);
            }
            rotates = rotates && crate::compat::cpp_try!(applies(this, from, to));
            if to != s && this.in_found_loop(to) {
                rotates = rotates && (into == kNoId || into == to);
                into = to;
            }
            Ok(())
        };
        let cfg = &self.c.cfg;
        for &(from, to) in redirects.iter() {
            if cfg.reachable(from) && !self.in_found_loop(from) {
                entering = entering.wrapping_add(1);
                crate::compat::cpp_try!(enters(self, from, to, None));
            }
        }
        if let Some((pairs, targets)) = merges.as_ref() {
            for m in 0..pairs.len() {
                let (p, q) = pairs[m];
                if m == 0 || pairs[m - 1].0 != p {
                    let mut left = cfg.reachable(p) && !self.in_found_loop(p);
                    if left {
                        for &pred_p in cfg.pred.row_slice(p) {
                            let mut copied = !cfg.reachable(pred_p);
                            let mut n = m;
                            while n < pairs.len() && pairs[n].0 == p && !copied {
                                copied = pairs[n].1 == pred_p;
                                n += 1;
                            }
                            left = copied;
                            if !left {
                                break;
                            }
                        }
                    }
                    entering = entering.wrapping_add(u32::from(left));
                }
                if cfg.reachable(q) {
                    crate::compat::cpp_try!(enters(self, kNoId, targets[m], Some(q)));
                }
            }
        }
        rotates =
            rotates && entering == self.loop_entries && (into == kNoId || self.rotates_to(into));
        let mut kept = 0;
        for k in 0..redirects.len() {
            let r = redirects[k];
            if (rotates && !self.in_found_loop(r.0))
                || crate::compat::cpp_try!(self.keeps_loop_entry(s, r.0, r.1, kNoId, false))
            {
                redirects[kept] = r;
                kept += 1;
            }
        }
        redirects.truncate(kept);
        if let Some((pairs, targets)) = merges {
            let mut kept = 0;
            for m in 0..pairs.len() {
                if rotates
                    || crate::compat::cpp_try!(
                        self.keeps_loop_entry(s, pairs[m].1, targets[m], kNoId, false)
                    )
                {
                    pairs[kept] = pairs[m];
                    targets[kept] = targets[m];
                    kept += 1;
                }
            }
            pairs.truncate(kept);
            targets.truncate(kept);
        }
        Ok(())
    }
    pub(super) fn bypassable(
        &self,
        p: BlockId,
        s: BlockId,
        target: BlockId,
        cresult: TempId,
    ) -> bool {
        let body = self.body();
        let mut i = body.blocks[target as usize].first;
        while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
            let from_s = phi_incoming(body, &body.instructions[i as usize], s);
            let from_p = phi_incoming(body, &body.instructions[i as usize], p);
            if from_s.is(ValueKind::None)
                || (cresult != kNoId && from_s == Value::temp(cresult))
                || !(from_p.is(ValueKind::None) || from_p == from_s)
            {
                return false;
            }
            i = body.instructions[i as usize].next;
        }
        true
    }
    pub(super) fn bypass(
        &mut self,
        p: BlockId,
        s: BlockId,
        target: BlockId,
        cresult: TempId,
    ) -> Result<bool, BadAlloc> {
        self.edits = self.edits.wrapping_add(1);
        if !self.bypassable(p, s, target, cresult) {
            return Ok(false);
        }
        let body = self.body_mut();
        let mut had_edge = false;
        let term = &body.instructions[body.blocks[p as usize].last as usize];
        crate::compat::cpp_try!(for_each_successor_ref(body, term, |b| {
            had_edge = had_edge || *b == target;
            Ok::<(), BadAlloc>(())
        }));
        let mut i = body.blocks[target as usize].first;
        while i != kNoId && body.instructions[i as usize].op == Opcode::Phi && !had_edge {
            let phi = body.instructions[i as usize];
            let mut pairs = crate::compat::cpp_try!(sequence::copy(
                &body.operands
                    [phi.extra_first as usize..(phi.extra_first + phi.extra_count) as usize]
            ));
            crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(p)));
            let mut carried = phi_incoming(body, &phi, s);
            // A demoted phi of the bypassed block reaches this phi as a
            // reload at the end of that block. The edge added here does not
            // pass it, so the slot is read again at the end of the new
            // predecessor, where it already holds what this edge carries.
            if carried.is(ValueKind::Temp) && carried.index >= body.parameter_count {
                let def = body.temps[carried.index as usize].def;
                let reload = body.instructions.get(def as usize).copied().filter(|inst| {
                    inst.op == Opcode::Load
                        && inst.ops[0].is(ValueKind::Slot)
                        && body.slots[inst.ops[0].index as usize].kind == SlotKind::Phi
                });
                if let Some(mut load) = reload {
                    let mut here = false;
                    let mut j = body.blocks[s as usize].first;
                    while j != kNoId && !here {
                        here = j == def;
                        j = body.instructions[j as usize].next;
                    }
                    if here {
                        load.next = kNoId;
                        let ty = load.r#type;
                        let id = crate::compat::cpp_try!(append_instruction(&mut *body, load));
                        let result = crate::compat::cpp_try!(append_temp(body, ty, id));
                        body.instructions[id as usize].result = result;
                        let before = previous_in_block(body, p, body.blocks[p as usize].last);
                        insert_after(body, p, before, id);
                        carried = Value::temp(result);
                    }
                }
            }
            crate::compat::cpp_try!(vector::push(&mut pairs, carried));
            let first = {
                let hoisted = append_operands(body, &pairs, pairs.len() as u32);
                crate::compat::cpp_try!(hoisted)
            };
            body.instructions[i as usize].extra_first = first;
            body.instructions[i as usize].extra_count = pairs.len() as u32;
            i = body.instructions[i as usize].next;
        }
        let last = body.blocks[p as usize].last;
        redirect_successors(body, last, s, target);
        increment(&mut self.c.stats.branches_folded);
        Ok(true)
    }
    pub(super) fn split_switch_cases(
        &mut self,
        p: BlockId,
        s: BlockId,
        x: Value,
        qbits: u32,
        query: ValueSet,
        (on_true, on_false, cresult): (BlockId, BlockId, TempId),
    ) -> Result<bool, BadAlloc> {
        self.edits = self.edits.wrapping_add(1);
        let body = self.body();
        let t = body.blocks[p as usize].last;
        if t == kNoId
            || body.instructions[t as usize].op != Opcode::Switch
            || !body.instructions[t as usize].ops[0].is(ValueKind::Temp)
            || self.c.cfg.flags[p as usize] & BF_HANDLER != 0
        {
            return Ok(false);
        }
        let cx = body.instructions[t as usize].ops[0];
        let bits = value_bits(body.temps[cx.index as usize].r#type);
        let mut changed = false;
        let mut k = 0;
        while bits != 0 && k + 1 < self.body().instructions[t as usize].extra_count {
            let body = self.body();
            let at = body.instructions[t as usize].extra_first + k;
            let key = body.operands[at as usize];
            macro_rules! next_case {
                () => {{
                    k += 2;
                    continue;
                }};
            }
            if body.operands[(at + 1) as usize].index != s || !key.is(ValueKind::Integer) {
                next_case!();
            }
            let mut one = ValueSet::default();
            one.add(
                body.literals[key.index as usize].low & ones(bits),
                body.literals[key.index as usize].low & ones(bits),
            );
            let facts = crate::compat::cpp_try!(self.related(cx, one, bits, x, qbits));
            let holds = decided_by(facts, query);
            let target = if holds < 0 {
                kNoId
            } else if holds != 0 {
                on_true
            } else {
                on_false
            };
            if target == kNoId
                || target == s
                || target == p
                || self.c.cfg.flags[target as usize] & BF_HANDLER != 0
                || !crate::compat::cpp_try!(self.keeps_loop_entry(s, p, target, kNoId, false))
            {
                next_case!();
            }
            let body = self.body_mut();
            let mut had_edge = false;
            let mut ok = true;
            let term = &body.instructions[t as usize];
            crate::compat::cpp_try!(for_each_successor_ref(body, term, |b| {
                had_edge = had_edge || *b == target;
                Ok::<(), BadAlloc>(())
            }));
            let mut i = body.blocks[target as usize].first;
            while i != kNoId && body.instructions[i as usize].op == Opcode::Phi && ok {
                let phi = body.instructions[i as usize];
                let from_s = phi_incoming(body, &phi, s);
                ok = !from_s.is(ValueKind::None)
                    && !(cresult != kNoId && from_s == Value::temp(cresult))
                    && (!had_edge || phi_incoming(body, &phi, p) == from_s);
                i = body.instructions[i as usize].next;
            }
            if !ok {
                next_case!();
            }
            i = body.blocks[target as usize].first;
            while i != kNoId && body.instructions[i as usize].op == Opcode::Phi && !had_edge {
                let phi = body.instructions[i as usize];
                let mut pairs = crate::compat::cpp_try!(sequence::copy(
                    &body.operands
                        [phi.extra_first as usize..(phi.extra_first + phi.extra_count) as usize]
                ));
                crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(p)));
                crate::compat::cpp_try!(vector::push(&mut pairs, phi_incoming(body, &phi, s)));
                let first = {
                    let hoisted = append_operands(body, &pairs, pairs.len() as u32);
                    crate::compat::cpp_try!(hoisted)
                };
                body.instructions[i as usize].extra_first = first;
                body.instructions[i as usize].extra_count = pairs.len() as u32;
                i = body.instructions[i as usize].next;
            }
            let at = body.instructions[t as usize].extra_first + k + 1;
            body.operands[at as usize] = Value::block(target);
            increment(&mut self.c.stats.branches_folded);
            changed = true;
            k += 2;
        }
        Ok(changed)
    }
    pub(super) fn accessed_entering(&mut self, p: BlockId, v: Value) -> Result<bool, BadAlloc> {
        let body = &*self.c.body;
        let cfg = &self.c.cfg;
        if !self.accessed_built {
            self.accessed_built = true;
            crate::compat::cpp_try!(IndexSpace::with2(
                cfg.block_count as usize,
                body.instructions.len(),
                |blks, insts| -> Result<(), BadAlloc> {
                    let flags = blks.slice(&cfg.flags);
                    let blocks = blks.slice(&body.blocks);
                    let instructions = insts.slice(&body.instructions);
                    for &b_raw in &body.layout {
                        let Some(b) = blks.get(b_raw) else {
                            continue;
                        };
                        let bf = flags[b];
                        if bf & BF_REACHABLE == 0 || bf & BF_HANDLER != 0 {
                            continue;
                        }
                        let mut i = blocks[b].first;
                        while let Some(idx) = insts.next_link(i) {
                            let inst = &instructions[idx];
                            if inst.op == Opcode::Load || inst.op == Opcode::Store {
                                let pointer = accessed_pointer(
                                    body,
                                    inst.ops[if inst.op == Opcode::Load { 0 } else { 1 }],
                                );
                                if pointer.is(ValueKind::Temp) {
                                    crate::compat::cpp_try!(vector::push(
                                        &mut self.accessed,
                                        (b_raw, pointer.index)
                                    ));
                                }
                            }
                            i = inst.next;
                        }
                    }
                    Ok(())
                },
            ));
            crate::compat::sort::sort(&mut self.accessed, |a, b| a < b);
            self.accessed.dedup();
        }
        let mut cur = p;
        for _ in 0..kFactDepth {
            if crate::compat::algorithm::binary_search(&self.accessed, &(cur, v.index)) {
                return Ok(true);
            }
            if cur >= cfg.block_count {
                break;
            }
            let preds = cfg.pred.row_slice(cur);
            if preds.len() != 1 {
                break;
            }
            cur = preds[0];
        }
        Ok(false)
    }
    pub(super) fn known_edges(&mut self) -> Result<bool, BadAlloc> {
        let cfg = &self.c.cfg;
        let body = &mut self.c.body.0;
        let stats = &mut *self.c.stats;
        let mut changed = false;
        IndexSpace::with2(
            cfg.block_count as usize,
            body.instructions.len(),
            |blks, insts| {
                let flags = blks.slice(&cfg.flags);
                let pred = cfg.pred.bind(blks, blks);
                let rpo = cfg.rpo.bind(blks);
                let rpo0 = rpo.first().copied();
                let layout_len = body.layout.len();
                let mut k = 0usize;
                while k < layout_len {
                    let mut found = None;
                    {
                        let blocks = blks.slice(&body.blocks);
                        let instructions = insts.slice(&body.instructions);
                        for (offset, &b_raw) in body.layout[k..layout_len].iter().enumerate() {
                            let Some(b) = blks.get(b_raw) else {
                                continue;
                            };
                            let bf = flags[b];
                            if bf & BF_REACHABLE == 0 || bf & BF_HANDLER != 0 {
                                continue;
                            }
                            let preds = pred.row(b);
                            if preds.len() != 1 || Some(b) == rpo0 {
                                continue;
                            }
                            let p = preds[0];
                            if p == b {
                                continue;
                            }
                            let (Some(pt), Some(bt)) = (
                                insts.next_link(blocks[p].last),
                                insts.next_link(blocks[b].last),
                            ) else {
                                continue;
                            };
                            let pred_term = &instructions[pt];
                            let term = &instructions[bt];
                            if pred_term.op != Opcode::Branch
                                || term.op != Opcode::Branch
                                || pred_term.ops[1].index == pred_term.ops[2].index
                                || pred_term.ops[0] != term.ops[0]
                                || !term.ops[0].is(ValueKind::Temp)
                            {
                                continue;
                            }
                            let truth = pred_term.ops[1].index == b_raw;
                            let keep = term.ops[if truth { 1 } else { 2 }].index;
                            let drop = term.ops[if truth { 2 } else { 1 }].index;
                            found = Some((offset + 1, b_raw, bt, keep, drop));
                            break;
                        }
                    }
                    let Some((step, b_raw, bt, keep, drop)) = found else {
                        break;
                    };
                    k += step;
                    if keep != drop {
                        remove_phi_incoming(body, drop, b_raw);
                    }
                    let term = &mut insts.slice_mut(&mut body.instructions)[bt];
                    term.op = Opcode::Jump;
                    term.sub = 0;
                    term.ops[0] = Value::block(keep);
                    term.ops[1] = Value::none();
                    term.ops[2] = Value::none();
                    increment(&mut stats.branches_folded);
                    changed = true;
                }
            },
        );
        Ok(changed)
    }
    pub(super) fn evaluate(
        &mut self,
        block: BlockId,
        first_input: usize,
        target: &mut BlockId,
    ) -> Result<bool, BadAlloc> {
        let body = &mut self.c.body.0;
        let inputs = &self.inputs[first_input..];
        let mut input_idx = 0usize;
        IndexSpace::with3(
            body.blocks.len(),
            body.instructions.len(),
            self.scratch.len(),
            |blks, insts, tmps| -> Result<bool, BadAlloc> {
                let mut touched_buf = Vec::new();
                let mut touched = tmps.bounded_vec(&mut touched_buf);
                let mut scratch = tmps.slice_mut(&mut self.scratch);
                let blocks = blks.slice(&body.blocks);
                let instructions = insts.slice(&body.instructions);
                let operands = body.operands.as_slice();
                let literals = &mut body.literals;
                let mut ok = true;
                let Some(blk) = blks.get(block) else {
                    return Ok(false);
                };
                let mut i = blocks[blk].first;
                while ok && let Some(idx) = insts.next_link(i) {
                    let inst = &instructions[idx];
                    if inst.op == Opcode::Phi {
                        let input = inputs.get(input_idx).copied().must();
                        input_idx += 1;
                        if !input.is(ValueKind::None)
                            && let Some(res) = tmps.get(inst.result)
                        {
                            scratch[res] = input;
                            crate::compat::cpp_try!(touched.push(res));
                        }
                        i = inst.next;
                        continue;
                    }
                    if is_terminator(inst.op) {
                        let mut c = EMPTY;
                        let cond = eval_value(inst.ops[0], tmps, &scratch);
                        if (inst.op != Opcode::Branch && inst.op != Opcode::Switch)
                            || !literal_constant_in(literals, cond, &mut c)
                            || c.kind != ValueKind::Integer
                        {
                            ok = false;
                            break;
                        }
                        if inst.op == Opcode::Branch {
                            *target =
                                inst.ops[if c.bits.low | c.bits.high != 0 { 1 } else { 2 }].index;
                        } else {
                            let ty = if inst.r#type.is_void() {
                                Type::scalar(TypeKind::I64)
                            } else {
                                inst.r#type
                            };
                            *target = inst.ops[1].index;
                            let start = inst.extra_first as usize;
                            let end = start + (inst.extra_count & !1) as usize;
                            if let Some(extra) = operands.get(start..end) {
                                for pair in extra.as_chunks::<2>().0 {
                                    let mut label = EMPTY;
                                    if literal_constant_in(literals, pair[0], &mut label)
                                        && same_constant(ty, &label, &c)
                                    {
                                        *target = pair[1].index;
                                        break;
                                    }
                                }
                            }
                        }
                        break;
                    }
                    let (mut a, mut b, mut result) = (EMPTY, EMPTY, EMPTY);
                    let t = if inst.op == Opcode::Convert {
                        convert_source_type(inst)
                    } else {
                        inst.r#type
                    };
                    let op0 = eval_value(inst.ops[0], tmps, &scratch);
                    let op1 = eval_value(inst.ops[1], tmps, &scratch);
                    let la = literal_constant_in(literals, op0, &mut a);
                    let lb = literal_constant_in(literals, op1, &mut b);
                    ok = match inst.op {
                        Opcode::Compare => {
                            // An input that names a value this block defines
                            // is what the last pass through the block left
                            // (the edge comes around a loop). The block's own
                            // reference is the value of this pass, and the
                            // two are not known to agree.
                            let carried = op0 == op1
                                && op0.is(ValueKind::Temp)
                                && (inst.ops[0] == op0) != (inst.ops[1] == op1)
                                && {
                                    let mut here = false;
                                    let mut d = blocks[blk].first;
                                    while !here && let Some(at) = insts.next_link(d) {
                                        here = instructions[at].result == op0.index;
                                        d = instructions[at].next;
                                    }
                                    here
                                };
                            if !inst.r#type.is_float()
                                && op0 == op1
                                && !op0.is(ValueKind::None)
                                && !carried
                            {
                                let pred = ComparePredicate(inst.sub);
                                result = truth_constant(
                                    pred == ComparePredicate::Eq
                                        || pred == ComparePredicate::Le
                                        || pred == ComparePredicate::Ge
                                        || pred == ComparePredicate::Ule
                                        || pred == ComparePredicate::Uge,
                                );
                                true
                            } else {
                                la && lb
                                    && crate::compat::cpp_try!(fold_compare(
                                        ComparePredicate(inst.sub),
                                        inst.r#type,
                                        &a,
                                        &b,
                                        &mut result,
                                    ))
                            }
                        }
                        Opcode::Binary => {
                            la && lb
                                && crate::compat::cpp_try!(fold_binary(
                                    BinaryOp(inst.sub),
                                    inst.r#type,
                                    &a,
                                    &b,
                                    &mut result
                                ))
                        }
                        Opcode::Unary => {
                            la && fold_unary(UnaryOp(inst.sub), inst.r#type, &a, &mut result)
                        }
                        Opcode::Convert if !la => {
                            if let Some(c) = truncated_mask(
                                inst,
                                op0,
                                &body.temps,
                                &body.instructions,
                                literals,
                                (self.c.level >= 3).then_some(body.operands.as_slice()),
                            ) {
                                result = c;
                                true
                            } else {
                                false
                            }
                        }
                        Opcode::Convert => {
                            crate::compat::cpp_try!(fold_convert(
                                ConvertOp(inst.sub),
                                inst.r#type,
                                t,
                                &a,
                                &mut result
                            ))
                        }
                        Opcode::Copy => la && fold_copy(inst.r#type, &a, &mut result),
                        _ => false,
                    };
                    if ok {
                        let lit = crate::compat::cpp_try!(
                            super::super::function_ir_cpp::literal_value_in(
                                literals,
                                result.kind,
                                result.float_kind,
                                result.bits,
                            )
                        );
                        if let Some(res) = tmps.get(inst.result) {
                            scratch[res] = lit;
                            crate::compat::cpp_try!(touched.push(res));
                        }
                        i = inst.next;
                    } else {
                        ok = is_pure(inst)
                            || (inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 == 0);
                        i = inst.next;
                    }
                }
                for &t in touched.as_slice() {
                    scratch[t] = Value::none();
                }
                Ok(ok)
            },
        )
    }

    // When the incoming edges pick opposite arms of a diamond, each
    // arm can take its payload directly from its one new predecessor.
    // At O3 the arms may continue separately. The use dominators below
    // still have to put every payload in just one of the two arms.
    fn separate_arms(
        &mut self,
        join: BlockId,
        preds: &[BlockId],
        phis: u32,
    ) -> Result<bool, BadAlloc> {
        let mut arms = [kNoId; 2];
        for (k, &p) in preds.iter().enumerate() {
            let cfg = &self.c.cfg;
            let body = self.body();
            if cfg.rpo_index[p as usize] >= cfg.rpo_index[join as usize]
                || cfg.flags[p as usize] & BF_HANDLER != 0
                || !matches!(
                    body.instructions[body.blocks[p as usize].last as usize].op,
                    Opcode::Jump | Opcode::Branch
                )
                || !self.evaluate(join, k * phis as usize, &mut arms[k])?
            {
                return Ok(false);
            }
        }
        if arms[0] == arms[1] {
            return Ok(false);
        }
        let cfg = &self.c.cfg;
        let body = &mut *self.c.body;
        for &arm in &arms {
            if arm == join
                || preds.contains(&arm)
                || cfg.pred.row_slice(arm) != [join]
                || cfg.flags[arm as usize] & BF_HANDLER != 0
                || body.instructions[body.blocks[arm as usize].first as usize].op == Opcode::Phi
            {
                return Ok(false);
            }
        }
        let [left, right] =
            arms.map(|arm| body.instructions[body.blocks[arm as usize].last as usize]);
        // When both arms return through memory, inlining can still
        // eliminate their stores together with the caller's projections.
        // Keep the common definitions available for that simplification.
        let returns_to_memory = left.op == Opcode::Return
            && right.op == Opcode::Return
            && left.ops[0].is(ValueKind::None)
            && right.ops[0].is(ValueKind::None);
        if returns_to_memory
            || (self.c.level < 3
                && (left.op != Opcode::Jump
                    || right.op != Opcode::Jump
                    || left.ops[0] != right.ops[0]))
        {
            return Ok(false);
        }

        // A phi may escape the join only into its own arm. Uses in a
        // subsequent phi are attributed to the incoming edge by use_dom.
        let block = body.blocks[join as usize];
        let mut id = block.first;
        while id != block.last {
            let inst = &body.instructions[id as usize];
            if inst.result == kNoId {
                return Ok(false);
            }
            let use_block = self.use_dom[inst.result as usize];
            let test = inst.op == Opcode::Compare
                || (inst.op == Opcode::Convert && ConvertOp(inst.sub) == ConvertOp::Trunc);
            if inst.op != Opcode::Phi && (!test || use_block != kNoId) {
                return Ok(false);
            }
            if use_block != kNoId && !arms.contains(&use_block) {
                return Ok(false);
            }
            id = inst.next;
        }

        // Reuse the phi's definition so users need no rewriting.
        id = block.first;
        let mut prev = kNoId;
        while id != block.last {
            let phi = body.instructions[id as usize];
            let use_block = self.use_dom[phi.result as usize];
            if use_block == kNoId {
                prev = id;
            } else {
                let k = usize::from(arms[1] == use_block);
                let mut copy = make_instruction(Opcode::Copy, phi.r#type);
                copy.result = phi.result;
                copy.location = phi.location;
                copy.ops[0] = phi_incoming(body, &phi, preds[k]);
                unlink_after(body, join, prev, id);
                body.instructions[id as usize] = copy;
                insert_after(body, arms[k], kNoId, id);
            }
            id = phi.next;
        }
        for (k, &pred) in preds.iter().enumerate() {
            let last = body.blocks[pred as usize].last;
            redirect_successors(body, last, join, arms[k]);
        }
        self.c.invalidate_block_of();
        increment(&mut self.c.stats.branches_folded);
        Ok(true)
    }

    // A payload such as a cursor can survive on both paths. Bypass the
    // tag test on one proven edge. The other input still goes through the
    // join and may take either arm, so keep its test and outgoing phis.
    fn thread_payload_arm(
        &mut self,
        join: BlockId,
        preds: &[BlockId],
        arms: [BlockId; 2],
    ) -> Result<bool, BadAlloc> {
        let cfg = &self.c.cfg;
        let body = &*self.c.body;
        // No critical edges: splitting either input would also require
        // relabeling the phis left at the join.
        if preds.iter().any(|&p| {
            cfg.succ_count(p) != 1
                || body.instructions[body.blocks[p as usize].last as usize].op != Opcode::Jump
        }) || cfg
            .succ
            .row_slice(join)
            .iter()
            .any(|&b| b == join || preds.contains(&b) || cfg.flags[b as usize] & BF_HANDLER != 0)
        {
            return Ok(false);
        }
        let block = body.blocks[join as usize];
        let mut id = block.first;
        let mut escaping = false;
        while id != block.last {
            let inst = &body.instructions[id as usize];
            if inst.op == Opcode::Phi {
                if self.read_past[inst.result as usize] != 0 {
                    let ty = inst.r#type;
                    if !(ty.is_pointer() || (ty.is_integer() && ty.kind() != TypeKind::I128)) {
                        return Ok(false);
                    }
                    escaping = true;
                }
            } else if inst.op != Opcode::Compare || self.use_dom[inst.result as usize] != kNoId {
                return Ok(false);
            }
            id = inst.next;
        }
        if !escaping {
            return Ok(false);
        }
        for (&pred, arm) in preds.iter().zip(arms) {
            if arm == kNoId
                || cfg.pred.row_slice(arm) != [join]
                || body.instructions[body.blocks[arm as usize].first as usize].op == Opcode::Phi
            {
                continue;
            }
            if !self.demote_phis(join, &mut [(pred, arm)], true)? {
                return Ok(false);
            }
            let body = &mut *self.c.body;
            let last = body.blocks[pred as usize].last;
            redirect_successors(body, last, join, arm);
            remove_phi_incoming(body, join, pred);
            increment(&mut self.c.stats.branches_folded);
            return Ok(true);
        }
        Ok(false)
    }

    // A packed word can hold parts of both payloads. It cannot be moved to
    // either arm, but its incoming value can replace arm-local uses if that
    // value is already available before the join. Leave later uses alone.
    fn specialize_payloads(
        &mut self,
        join: BlockId,
        preds: &[BlockId],
        phis: u32,
    ) -> Result<bool, BadAlloc> {
        let mut arms = [kNoId; 2];
        let thread = self.c.level >= 3 && (2..=kThreadWork).contains(&phis);
        for (k, &pred) in preds.iter().enumerate() {
            let cfg = &self.c.cfg;
            if !cfg.reachable(pred) || cfg.rpo_index[pred as usize] >= cfg.rpo_index[join as usize]
            {
                return Ok(false);
            }
            if !self.evaluate(join, k * phis as usize, &mut arms[k])? {
                if !thread {
                    return Ok(false);
                }
                arms[k] = kNoId;
            }
        }
        if arms[0] == arms[1] {
            return Ok(false);
        }
        if thread && self.thread_payload_arm(join, preds, arms)? {
            return Ok(true);
        }
        if arms.contains(&kNoId) {
            return Ok(false);
        }
        let cfg = &self.c.cfg;
        let body = &mut *self.c.body;
        let mut changed = false;
        for (k, arm) in arms.into_iter().enumerate() {
            if arm == join || cfg.pred.row_slice(arm) != [join] || !cfg.dominates(join, arm) {
                continue;
            }
            let mut visit = |b: BlockId| {
                let mut id = body.blocks[b as usize].first;
                while id != kNoId {
                    let inst = body.instructions[id as usize];
                    if inst.op != Opcode::Phi {
                        for (j, operand) in inst.ops.iter().enumerate() {
                            if !operand.is(ValueKind::Temp) || operand.index < body.parameter_count
                            {
                                continue;
                            }
                            let def = body.temps[operand.index as usize].def;
                            if def == kNoId || self.c.block_of[def as usize] != join {
                                continue;
                            }
                            let phi = &body.instructions[def as usize];
                            if phi.op != Opcode::Phi {
                                continue;
                            }
                            let input = phi_incoming(body, phi, preds[k]);
                            if input.is(ValueKind::Temp) && input.index >= body.parameter_count {
                                let origin = body.temps[input.index as usize].def;
                                if origin == kNoId {
                                    continue;
                                }
                                let source = self.c.block_of[origin as usize];
                                if source == kNoId || source == join || !cfg.dominates(source, join)
                                {
                                    continue;
                                }
                            }
                            if !input.is(ValueKind::None) {
                                body.instructions[id as usize].ops[j] = input;
                                changed = true;
                            }
                        }
                    }
                    id = inst.next;
                }
            };
            visit(arm);
            for &child in cfg.succ.row_slice(arm) {
                if cfg.pred.row_slice(child) == [arm] && cfg.dominates(arm, child) {
                    visit(child);
                }
            }
        }
        Ok(changed)
    }

    // A single payload can be read on both sides of a tag test. If each
    // incoming edge decides the test, partition that phi between the two
    // arms. No stack slot or subsequent promotion is needed.
    fn route_payloads(
        &mut self,
        join: BlockId,
        preds: &[BlockId],
        phis: u32,
        own: &[u32],
    ) -> Result<bool, BadAlloc> {
        let cfg = &self.c.cfg;
        let body = self.body();
        let block = body.blocks[join as usize];
        let branch = body.instructions[block.last as usize];
        let arms = [branch.ops[1].index, branch.ops[2].index];
        for &arm in &arms {
            if arm == join
                || preds.contains(&arm)
                || cfg.flags[arm as usize] & BF_HANDLER != 0
                || cfg.pred.row_slice(arm) != [join]
                || body.instructions[body.blocks[arm as usize].first as usize].op == Opcode::Phi
            {
                return Ok(false);
            }
        }
        let mut payload = None;
        let mut id = block.first;
        let mut index = 0;
        while id != block.last {
            let inst = &body.instructions[id as usize];
            if inst.op == Opcode::Phi {
                if self.read_past[inst.result as usize] != 0 {
                    if payload.is_some() {
                        return Ok(false);
                    }
                    payload = Some((index, *inst));
                }
                index += 1;
            } else if !(inst.op == Opcode::Compare
                || (inst.op == Opcode::Convert && ConvertOp(inst.sub) == ConvertOp::Trunc))
                || self.use_dom[inst.result as usize] != kNoId
            {
                return Ok(false);
            }
            id = inst.next;
        }
        let Some((index, phi)) = payload else {
            return Ok(false);
        };
        let value = Value::temp(phi.result);
        // Count exactly the operands that disappear or get rewritten.
        // A use further downstream would need another merge.
        let uses = if own.is_empty() {
            &self.c.uses[..]
        } else {
            own
        };
        let mut seen = 0;
        for b in [join, arms[0], arms[1]] {
            let mut id = body.blocks[b as usize].first;
            while id != kNoId {
                let inst = &body.instructions[id as usize];
                for &v in &inst.ops {
                    seen += u32::from(v == value);
                }
                id = inst.next;
            }
        }
        if seen != uses[phi.result as usize] {
            return Ok(false);
        }
        // Forward edges only. Unresolved tags stay on the original path.
        let mut pairs = [Vec::new(), Vec::new()];
        for (k, &pred) in preds.iter().enumerate() {
            let cfg = &self.c.cfg;
            let body = self.body();
            let term = &body.instructions[body.blocks[pred as usize].last as usize];
            let mut arm = kNoId;
            let first = k * phis as usize;
            let input = self.inputs[first + index];
            if input.is(ValueKind::None)
                || !cfg.reachable(pred)
                || cfg.rpo_index[pred as usize] >= cfg.rpo_index[join as usize]
                || cfg.flags[pred as usize] & BF_HANDLER != 0
                || !(term.op == Opcode::Jump
                    || (term.op == Opcode::Branch && term.ops[1] != term.ops[2]))
                || !self.evaluate(join, first, &mut arm)?
            {
                return Ok(false);
            }
            let row = &mut pairs[usize::from(arm == arms[1])];
            vector::push(row, Value::block(pred))?;
            vector::push(row, input)?;
        }
        if pairs[0].is_empty() || pairs[1].is_empty() {
            return Ok(false);
        }
        let body = &mut *self.c.body;
        for (arm, row) in arms.into_iter().zip(&pairs) {
            let mut merged = make_instruction(Opcode::Phi, phi.r#type);
            merged.location = phi.location;
            merged.extra_count = row.len() as u32;
            merged.extra_first = append_operands(body, row, merged.extra_count)?;
            let add = append_instruction(body, merged)?;
            let temp = append_temp(body, phi.r#type, add)?;
            body.instructions[add as usize].result = temp;
            let mut id = body.blocks[arm as usize].first;
            while id != kNoId {
                let inst = &mut body.instructions[id as usize];
                for v in &mut inst.ops {
                    if *v == value {
                        *v = Value::temp(temp);
                    }
                }
                id = inst.next;
            }
            insert_after(body, arm, kNoId, add);
            for pair in row.as_chunks::<2>().0 {
                let last = body.blocks[pair[0].index as usize].last;
                redirect_successors(body, last, join, arm);
            }
        }
        self.c.invalidate_block_of();
        increment(&mut self.c.stats.branches_folded);
        Ok(true)
    }

    pub(super) fn constant_phis(&mut self, counted: bool) -> Result<bool, BadAlloc> {
        let mut own = Vec::new();
        if !counted {
            crate::compat::cpp_try!(count_uses(self.body(), &mut own));
        }
        crate::compat::cpp_try!(self.c.entry_block_of(Some(&THREAD_JUMPS), !self.touched));
        crate::compat::cpp_try!(vector::assign(
            &mut self.scratch,
            self.c.body.temps.len(),
            Value::none(),
        ));
        self.use_dom.clear();
        crate::compat::cpp_try!(vector::assign(&mut self.local, self.c.body.temps.len(), 0,));
        crate::compat::cpp_try!(vector::assign(
            &mut self.local_stamp,
            self.c.body.temps.len(),
            kNoId,
        ));
        let block_count = self.c.cfg.block_count as usize;
        crate::compat::cpp_try!(vector::assign(&mut self.slot_of, block_count, kNoId));
        let mut changed = false;
        let mut touched = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut touched, block_count, 0u8));
        let layout_len = self.body().layout.len();
        let layout0 = self.body().layout.first().copied().unwrap_or(kNoId);
        for l in 0..layout_len {
            self.loop_header = kNoId;
            let cand = crate::compat::cpp_try!(self.constant_phi_candidate(
                l,
                layout0,
                block_count,
                &touched,
                counted,
                &own
            ));
            let Some(PhiCandidate {
                m,
                work,
                short_test,
                copyable,
                repair_phis,
                private_values,
                kept,
                phis,
                term_op1,
                term_op2,
                preds,
            }) = cand
            else {
                continue;
            };
            if !private_values {
                if !changed
                    && self.c.level >= 3
                    && !self.use_dom.is_empty()
                    && self.route_payloads(m, &preds, phis, &own)?
                {
                    return Ok(true);
                }
                if !changed && preds.len() == 2 && self.specialize_payloads(m, &preds, phis)? {
                    return Ok(true);
                }
                continue;
            }
            if !changed
                && kept[0] != kNoId
                && preds.len() == 2
                && short_test
                && term_op1 != kNoId
                && !repair_phis
                && self.separate_arms(m, &preds, phis)?
            {
                return Ok(true);
            }
            let count = preds.len() as u32;
            let mut moves = Vec::new();
            let mut copies = Vec::new();
            for k in 0..count {
                let body = self.body();
                let p = preds[k as usize];
                if touched[p as usize] != 0 || p == m {
                    continue;
                }
                let Some(p_blk) = body.blocks.get(p as usize) else {
                    continue;
                };
                let Some(pred_term) = body.instructions.get(p_blk.last as usize) else {
                    continue;
                };
                let jumps = pred_term.op == Opcode::Jump;
                if !jumps
                    && (pred_term.op != Opcode::Branch
                        || pred_term.ops[1].index == pred_term.ops[2].index)
                    && (pred_term.op != Opcode::Switch || self.c.level < 2)
                {
                    continue;
                }
                let mut target = kNoId;
                if crate::compat::cpp_try!(self.evaluate(
                    m,
                    k as usize * phis as usize,
                    &mut target,
                )) {
                    if target != m
                        && target != kept[0]
                        && target != kept[1]
                        && self
                            .c
                            .cfg
                            .flags
                            .get(target as usize)
                            .is_some_and(|&f| f & BF_HANDLER == 0)
                    {
                        crate::compat::cpp_try!(vector::push(&mut moves, (k, target)));
                    }
                } else if jumps
                    && copyable
                    && crate::compat::cpp_try!(
                        self.keeps_loop_entry(m, p, term_op1, term_op2, true)
                    )
                {
                    crate::compat::cpp_try!(vector::push(&mut copies, k));
                }
            }
            if !moves.is_empty() && crate::compat::cpp_try!(self.find_loop(m)) {
                let mut edges = Vec::new();
                for &(k, to) in &moves {
                    crate::compat::cpp_try!(vector::push(&mut edges, (preds[k as usize], to)));
                }
                {
                    let tried = self.keep_loop_entries(
                        m,
                        &mut edges,
                        |this, p, to| {
                            let body = this.body();
                            let cfg = &this.c.cfg;
                            let mut applies = !repair_phis;
                            for mv in &moves {
                                applies = applies && mv.1 != p;
                            }
                            if applies
                                && let Some(blk) = body.blocks.get(to as usize)
                                && let Some(inst) = body.instructions.get(blk.first as usize)
                                && inst.op == Opcode::Phi
                            {
                                for &pred in cfg.pred.row_slice(to) {
                                    if pred == p {
                                        applies = false;
                                        break;
                                    }
                                }
                            }
                            Ok(applies)
                        },
                        None,
                    );
                    crate::compat::cpp_try!(tried)
                };
                let mut kept_moves = 0;
                let mut e = 0;
                for k in 0..moves.len() {
                    let mv = moves[k];
                    if e < edges.len() && edges[e] == (preds[mv.0 as usize], mv.1) {
                        moves[kept_moves] = mv;
                        kept_moves += 1;
                        e += 1;
                    }
                }
                moves.truncate(kept_moves);
            }
            if repair_phis {
                if changed {
                    return Ok(true);
                }
                for &(k, target) in &moves {
                    let body = self.body();
                    let predecessor = preds[k as usize];
                    let skip = target == predecessor
                        || body
                            .blocks
                            .get(predecessor as usize)
                            .and_then(|blk| body.instructions.get(blk.last as usize))
                            .is_none_or(|inst| inst.op != Opcode::Jump)
                        || body
                            .blocks
                            .get(target as usize)
                            .and_then(|blk| body.instructions.get(blk.first as usize))
                            .is_some_and(|inst| inst.op == Opcode::Phi);
                    if skip {
                        continue;
                    }
                    let mut redirects =
                        crate::compat::cpp_try!(sequence::copy(&[(predecessor, target)]));
                    if !crate::compat::cpp_try!(self.demote_phis(m, &mut redirects, false)) {
                        continue;
                    }
                    let body = self.body_mut();
                    let t = body.blocks[redirects[0].0 as usize].last;
                    body.instructions[t as usize].ops[0] = Value::block(target);
                    increment(&mut self.c.stats.branches_folded);
                    return Ok(true);
                }
                continue;
            }
            if !moves.is_empty()
                && crate::compat::cpp_try!(self.apply_moves(
                    m,
                    &preds,
                    phis,
                    &mut moves,
                    &mut touched,
                ))
            {
                changed = true;
                for holder in kept {
                    if holder != kNoId {
                        touched[holder as usize] = 1;
                    }
                }
            }
            let mut budget = kCloneBudget;
            for k in copies {
                if touched[preds[k as usize] as usize] != 0 || budget < work {
                    continue;
                }
                if crate::compat::cpp_try!(self.copy_branch(
                    m,
                    preds[k as usize],
                    k as usize * phis as usize,
                    &mut touched,
                )) {
                    budget -= work;
                    changed = true;
                }
            }
        }
        Ok(changed)
    }

    fn collect_phi_inputs<'b, 'i>(
        (blks, blocks, m_idx, m_preds): (
            IndexSpace<'b>,
            crate::compat::indexed::DenseSlice<'b, '_, Block>,
            crate::compat::indexed::ValidIdx<'b>,
            &[crate::compat::indexed::ValidIdx<'b>],
        ),
        (insts, instructions): (
            IndexSpace<'i>,
            crate::compat::indexed::DenseSlice<'i, '_, Instruction>,
        ),
        term: InstId,
        operands: &[Value],
        slot_of: &mut [u32],
        inputs: &mut Vec<Value>,
    ) -> Result<u32, BadAlloc> {
        let count = m_preds.len() as u32;
        let mut phis = 0u32;
        let mut i = blocks[m_idx].first;
        while i != term
            && let Some(idx) = insts.next_link(i)
        {
            let inst = &instructions[idx];
            if inst.op != Opcode::Phi {
                break;
            }
            phis += 1;
            i = inst.next;
        }
        let mut slot_of_d = blks.slice_mut(slot_of);
        for (k, &p_idx) in m_preds.iter().enumerate() {
            slot_of_d[p_idx] = k as u32;
        }
        crate::compat::cpp_try!(vector::assign(
            inputs,
            count as usize * phis as usize,
            Value::none(),
        ));
        let mut j = 0usize;
        i = blocks[m_idx].first;
        while i != term
            && let Some(idx) = insts.next_link(i)
        {
            let phi = &instructions[idx];
            if phi.op != Opcode::Phi {
                break;
            }
            let start = phi.extra_first as usize;
            let end = start + (phi.extra_count & !1) as usize;
            if let Some(extra) = operands.get(start..end) {
                for pair in extra.as_chunks::<2>().0.iter().rev() {
                    if let Some(p_idx) = blks.get(pair[0].index) {
                        let slot = slot_of_d[p_idx];
                        if (slot as usize) < m_preds.len() && m_preds[slot as usize] == p_idx {
                            inputs[slot as usize * phis as usize + j] = pair[1];
                        }
                    }
                }
            }
            i = phi.next;
            j += 1;
        }
        Ok(phis)
    }
    fn narrowed_phi_test(work: u32, narrowed_test: bool, inst: &Instruction) -> bool {
        match work {
            0 => inst.op == Opcode::Convert && ConvertOp(inst.sub) == ConvertOp::Trunc,
            1 => narrowed_test && inst.op == Opcode::Compare,
            _ => false,
        }
    }
    fn phi_test(&self, term_instruction: &Instruction) -> Option<(BlockId, BlockId)> {
        let term_op = term_instruction.op;
        if term_op != Opcode::Branch
            && (self.c.level < 2
                || term_op != Opcode::Switch
                || term_instruction.extra_count / 2 > kThreadCases)
        {
            return None;
        }
        Some(if term_op == Opcode::Branch {
            (term_instruction.ops[1].index, term_instruction.ops[2].index)
        } else {
            (kNoId, kNoId)
        })
    }
    fn constant_phi_candidate(
        &mut self,
        l: usize,
        layout0: BlockId,
        block_count: usize,
        touched: &[u8],
        counted: bool,
        own: &[u32],
    ) -> Result<Option<PhiCandidate>, BadAlloc> {
        IndexSpace::with3(
            block_count,
            self.c.body.instructions.len(),
            self.local.len(),
            |blks, insts, tmps| -> Result<Option<_>, BadAlloc> {
                let body = &*self.c.body;
                let cfg = &self.c.cfg;
                let m = body.layout[l];
                let Some(m_idx) = blks.get(m) else {
                    return Ok(None);
                };
                let flags = blks.slice(&cfg.flags);
                let pred = cfg.pred.bind(blks, blks);
                let touched_d = blks.slice(touched);
                let mf = flags[m_idx];
                let m_preds = pred.row(m_idx);
                if mf & BF_REACHABLE == 0
                    || m_preds.is_empty()
                    || mf & BF_HANDLER != 0
                    || touched_d[m_idx] != 0
                    || m == layout0
                {
                    return Ok(None);
                }
                let blocks = blks.slice(&body.blocks);
                let instructions = insts.slice(&body.instructions);
                let Some(term_idx) = insts.next_link(blocks[m_idx].last) else {
                    return Ok(None);
                };
                let term = term_idx.raw();
                let term_instruction = &instructions[term_idx];
                let Some((term_op1, term_op2)) = self.phi_test(term_instruction) else {
                    return Ok(None);
                };
                let term_op = term_instruction.op;
                let mut work = 0;
                let mut narrowed_test = false;
                let (mut has_phi, mut copyable) = (false, true);
                let mut i = blocks[m_idx].first;
                while i != term
                    && work <= kThreadWork
                    && let Some(idx) = insts.next_link(i)
                {
                    let inst = &instructions[idx];
                    let phi = inst.op == Opcode::Phi;
                    has_phi |= phi;
                    if !phi {
                        narrowed_test = Self::narrowed_phi_test(work, narrowed_test, inst);
                        work += 1;
                    }
                    copyable = copyable
                        && (is_pure(inst)
                            || (inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 == 0));
                    i = inst.next;
                }
                if !has_phi || work > kThreadWork {
                    return Ok(None);
                }
                copyable = copyable && work <= kCopyWork && term_op == Opcode::Branch;
                let mut private_values = true;
                let mut repair_phis = false;
                let mut passed_on = false;
                let mut kept = [kNoId; 2];
                let operands = body.operands.as_slice();
                let mut local_d = tmps.slice_mut(&mut self.local);
                let mut local_stamp_d = tmps.slice_mut(&mut self.local_stamp);
                i = blocks[m_idx].first;
                while let Some(idx) = insts.next_link(i) {
                    let inst = &instructions[idx];
                    for &v in &inst.ops {
                        if v.is(ValueKind::Temp)
                            && let Some(vt) = tmps.get(v.index)
                        {
                            if local_stamp_d[vt] != m {
                                local_stamp_d[vt] = m;
                                local_d[vt] = 0;
                            }
                            local_d[vt] = local_d[vt].wrapping_add(1);
                        }
                    }
                    if inst.extra_count != 0 {
                        let start = inst.extra_first as usize;
                        let end = start + inst.extra_count as usize;
                        if let Some(extra) = operands.get(start..end) {
                            for &v in extra {
                                if v.is(ValueKind::Temp)
                                    && let Some(vt) = tmps.get(v.index)
                                {
                                    if local_stamp_d[vt] != m {
                                        local_stamp_d[vt] = m;
                                        local_d[vt] = 0;
                                    }
                                    local_d[vt] = local_d[vt].wrapping_add(1);
                                }
                            }
                        }
                    }
                    i = inst.next;
                }
                let uses_d = tmps.slice(if counted { &self.c.uses } else { own });
                let dom_in = blks.slice(&cfg.dom_in);
                let dom_out = blks.slice(&cfg.dom_out);
                let idom = cfg.idom.bind_dense(blks, blks);
                let block_of = &self.c.block_of;
                let use_dom = &mut self.use_dom;
                let read_past = &mut self.read_past;
                i = blocks[m_idx].first;
                while i != term
                    && private_values
                    && let Some(idx) = insts.next_link(i)
                {
                    let inst = &instructions[idx];
                    for &v in &inst.ops {
                        if v.is(ValueKind::Temp)
                            && let Some(vt) = tmps.get(v.index)
                        {
                            local_d[vt] = local_d[vt].wrapping_sub(1);
                        }
                    }
                    if inst.extra_count != 0 {
                        let start = inst.extra_first as usize;
                        let end = start + inst.extra_count as usize;
                        if let Some(extra) = operands.get(start..end) {
                            for &v in extra {
                                if v.is(ValueKind::Temp)
                                    && let Some(vt) = tmps.get(v.index)
                                {
                                    local_d[vt] = local_d[vt].wrapping_sub(1);
                                }
                            }
                        }
                    }
                    let Some(res) = tmps.get(inst.result) else {
                        private_values = false;
                        break;
                    };
                    if local_stamp_d[res] == m && local_d[res] == uses_d[res] {
                        i = inst.next;
                        continue;
                    }
                    if use_dom.is_empty() {
                        crate::compat::cpp_try!(find_use_dominators_in(
                            body, block_of, cfg, use_dom, read_past,
                        ));
                    }
                    if inst.op == Opcode::Phi
                        && read_past.get(res.usize()).copied().unwrap_or(0) == 0
                    {
                        passed_on = true;
                        i = inst.next;
                        continue;
                    }
                    let holder_idx = successor_holding_dense(
                        m_idx,
                        res.raw(),
                        use_dom,
                        blks,
                        dom_in,
                        dom_out,
                        idom,
                        pred,
                    );
                    let holder = holder_idx.map_or(kNoId, ValidIdx::raw);
                    let repairs = holder == kNoId
                        && inst.op == Opcode::Phi
                        && (inst.r#type.is_pointer()
                            || (inst.r#type.is_integer() && inst.r#type.kind() != TypeKind::I128))
                        && work == 1
                        && blocks[m_idx].first == idx.raw()
                        && inst.next != term
                        && insts.next_link(inst.next).is_some_and(|next_idx| {
                            let next_inst = &instructions[next_idx];
                            next_inst.op == Opcode::Compare
                                && (ComparePredicate(next_inst.sub) == ComparePredicate::Eq
                                    || ComparePredicate(next_inst.sub) == ComparePredicate::Ne)
                        });
                    if repairs {
                        repair_phis = true;
                    } else if holder_idx.is_none_or(|h| touched_d[h] != 0)
                        || (kept[0] != kNoId && kept[0] != holder && kept[1] != kNoId)
                    {
                        private_values = false;
                    } else if kept[0] == kNoId || kept[0] == holder {
                        kept[0] = holder;
                    } else {
                        kept[1] = holder;
                    }
                    i = inst.next;
                }
                let short_test = work <= 1 || narrowed_test;
                if !private_values
                    && (!short_test
                        || term_op != Opcode::Branch
                        || (m_preds.len() != 2 && (self.c.level < 3 || m_preds.len() < 2)))
                {
                    return Ok(None);
                }
                copyable = copyable && kept[0] == kNoId && !repair_phis && !passed_on;
                let (first_pred, end_pred) = pred.row_bounds(m_idx);
                let phis = crate::compat::cpp_try!(Self::collect_phi_inputs(
                    (blks, blocks, m_idx, m_preds),
                    (insts, instructions),
                    term,
                    operands,
                    &mut self.slot_of,
                    &mut self.inputs
                ));
                let preds = crate::compat::cpp_try!(sequence::copy(
                    &cfg.pred.targets()[first_pred as usize..end_pred as usize],
                ));
                Ok(Some(PhiCandidate {
                    m,
                    work,
                    short_test,
                    copyable,
                    repair_phis,
                    private_values,
                    kept,
                    phis,
                    term_op1,
                    term_op2,
                    preds,
                }))
            },
        )
    }

    pub(super) fn copy_branch(
        &mut self,
        m: BlockId,
        p: BlockId,
        first_input: usize,
        touched: &mut [u8],
    ) -> Result<bool, BadAlloc> {
        // The source's inputs pointer is inputs_.data() + first_input; the
        // inputs vector is unchanged in this method. All body records are
        // read again by id after vector growth.
        let body = &mut *self.c.body;
        let cfg = &self.c.cfg;
        let term = body.blocks[m as usize].last;
        let on_true = body.instructions[term as usize].ops[1].index;
        let on_false = body.instructions[term as usize].ops[2].index;
        if on_true == on_false
            || on_true == m
            || on_false == m
            || on_true == p
            || on_false == p
            || (cfg.flags[on_true as usize] | cfg.flags[on_false as usize]) & BF_HANDLER != 0
        {
            return Ok(false);
        }
        let value = |v: Value, scratch: &[Value]| {
            if v.is(ValueKind::Temp)
                && (v.index as usize) < scratch.len()
                && !scratch[v.index as usize].is(ValueKind::None)
            {
                scratch[v.index as usize]
            } else {
                v
            }
        };
        let mut input = first_input;
        let mut i = body.blocks[m as usize].first;
        while i != term && body.instructions[i as usize].op == Opcode::Phi {
            let v = self.inputs[input];
            input += 1;
            if v.is(ValueKind::None) {
                return Ok(false);
            }
            i = body.instructions[i as usize].next;
        }
        if self.scratch.len() < body.temps.len() {
            crate::compat::cpp_try!(vector::resize(
                &mut self.scratch,
                body.temps.len(),
                Value::none(),
            ));
        }
        let mut mapped = Vec::new();
        let pt = body.blocks[p as usize].last;
        let mut at = previous_in_block(body, p, pt);
        input = first_input;
        i = body.blocks[m as usize].first;
        while i != term {
            let inst = body.instructions[i as usize];
            if inst.op == Opcode::Phi {
                self.scratch[inst.result as usize] = self.inputs[input];
                input += 1;
                crate::compat::cpp_try!(vector::push(&mut mapped, inst.result));
                i = body.instructions[i as usize].next;
                continue;
            }
            let mut copy = inst;
            for v in &mut copy.ops {
                *v = value(*v, &self.scratch);
            }
            let id =
                crate::compat::cpp_try!(append_copy(body, ArgumentFactsSource::SameBody, i, &copy));
            let t = body.temps[inst.result as usize].r#type;
            let result = crate::compat::cpp_try!(append_temp(body, t, id));
            body.instructions[id as usize].result = result;
            insert_after(body, p, at, id);
            if self.c.block_of.len() <= id as usize {
                crate::compat::cpp_try!(vector::resize(
                    &mut self.c.block_of,
                    id as usize + 1,
                    kNoId,
                ));
            }
            self.c.block_of[id as usize] = p;
            at = id;
            self.scratch[inst.result as usize] = Value::temp(result);
            crate::compat::cpp_try!(vector::push(&mut mapped, inst.result));
            i = body.instructions[i as usize].next;
        }
        body.instructions[pt as usize].op = Opcode::Branch;
        body.instructions[pt as usize].sub = body.instructions[term as usize].sub;
        body.instructions[pt as usize].ops[0] =
            value(body.instructions[term as usize].ops[0], &self.scratch);
        body.instructions[pt as usize].ops[1] = Value::block(on_true);
        body.instructions[pt as usize].ops[2] = Value::block(on_false);
        for &t in &mapped {
            self.scratch[t as usize] = Value::none();
        }
        for to in [on_true, on_false] {
            i = body.blocks[to as usize].first;
            while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
                let phi = body.instructions[i as usize];
                let mut pairs = crate::compat::cpp_try!(sequence::copy(
                    &body.operands
                        [phi.extra_first as usize..(phi.extra_first + phi.extra_count) as usize],
                ));
                crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(p)));
                crate::compat::cpp_try!(vector::push(&mut pairs, phi_incoming(body, &phi, m)));
                let first = {
                    let hoisted = append_operands(body, &pairs, pairs.len() as u32);
                    crate::compat::cpp_try!(hoisted)
                };
                body.instructions[i as usize].extra_first = first;
                body.instructions[i as usize].extra_count = pairs.len() as u32;
                i = body.instructions[i as usize].next;
            }
        }
        remove_phi_incoming(body, m, p);
        touched[p as usize] = 1;
        touched[on_true as usize] = 1;
        touched[on_false as usize] = 1;
        increment(&mut self.c.stats.branches_folded);
        Ok(true)
    }
}

type MergeTargets<'a, 'b> = (&'a mut Vec<(BlockId, BlockId)>, &'b mut Vec<BlockId>);
