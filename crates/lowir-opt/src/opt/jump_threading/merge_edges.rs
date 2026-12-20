use super::*;
#[repr(C)]
#[derive(Clone, Copy)]
struct PhiUse {
    inst: InstId,
    block: BlockId,
    position: u32,
    phi: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ThreadUse {
    inst: InstId,
    block: BlockId,
    position: u32,
    phi: bool,
    def: InstId,
}

impl<'a, 'ctx> JumpThreading<'a, 'ctx> {
    pub(super) fn apply_moves(
        &mut self,
        m: BlockId,
        preds: &[BlockId],
        phis: u32,
        moves: &mut Vec<(u32, BlockId)>,
        touched: &mut [u8],
    ) -> Result<bool, BadAlloc> {
        // Every phi is copied before operand-vector relocation.
        let body = &mut *self.c.body;
        let cfg = &self.c.cfg;
        if self.mark.len() < cfg.block_count as usize {
            crate::compat::cpp_try!(vector::resize(&mut self.mark, cfg.block_count as usize, 0,));
        }
        let mut targets = Vec::new();
        for &(_, to) in moves.iter() {
            if !targets.contains(&to) {
                crate::compat::cpp_try!(vector::push(&mut targets, to));
            }
        }
        let mut keep = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut keep, moves.len(), 1u8));
        for &to in &targets {
            let first = body.blocks[to as usize].first;
            let has_phi = first != kNoId && body.instructions[first as usize].op == Opcode::Phi;
            self.epoch = self.epoch.wrapping_add(1);
            let epoch = self.epoch;
            for k in cfg.pred.offsets()[to as usize]..cfg.pred.offsets()[(to + 1) as usize] {
                self.mark[cfg.pred.targets()[k as usize] as usize] = epoch;
            }
            for i in 0..moves.len() {
                let p = preds[moves[i].0 as usize];
                if moves[i].1 == to && has_phi && self.mark[p as usize] == epoch {
                    keep[i] = 0;
                }
                if targets.contains(&p) {
                    keep[i] = 0;
                }
            }
        }
        let mut kept = 0;
        for i in 0..moves.len() {
            if keep[i] != 0 {
                moves[kept] = moves[i];
                kept += 1;
            }
        }
        moves.truncate(kept);
        if moves.is_empty() {
            return Ok(false);
        }
        if self.phi_pos.len() < body.instructions.len() {
            crate::compat::cpp_try!(vector::resize(
                &mut self.phi_pos,
                body.instructions.len(),
                kNoId,
            ));
        }
        let mut j = 0;
        let mut i = body.blocks[m as usize].first;
        while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
            self.phi_pos[i as usize] = j;
            j += 1;
            i = body.instructions[i as usize].next;
        }
        for &to in &targets {
            i = body.blocks[to as usize].first;
            while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
                let phi = body.instructions[i as usize];
                let input = phi_incoming(body, &phi, m);
                let def = if input.is(ValueKind::Temp) && input.index >= body.parameter_count {
                    body.temps[input.index as usize].def
                } else {
                    kNoId
                };
                let through = def != kNoId
                    && body.instructions[def as usize].op == Opcode::Phi
                    && self.c.block_of[def as usize] == m;
                let mut pairs = crate::compat::cpp_try!(sequence::copy(
                    &body.operands
                        [phi.extra_first as usize..(phi.extra_first + phi.extra_count) as usize],
                ));
                for &(slot, target) in moves.iter() {
                    if target == to {
                        crate::compat::cpp_try!(vector::push(
                            &mut pairs,
                            Value::block(preds[slot as usize]),
                        ));
                        crate::compat::cpp_try!(vector::push(
                            &mut pairs,
                            if through {
                                self.inputs[slot as usize * phis as usize
                                    + self.phi_pos[def as usize] as usize]
                            } else {
                                input
                            },
                        ));
                    }
                }
                let first = {
                    let hoisted = append_operands(body, &pairs, pairs.len() as u32);
                    crate::compat::cpp_try!(hoisted)
                };
                body.instructions[i as usize].extra_first = first;
                body.instructions[i as usize].extra_count = pairs.len() as u32;
                i = body.instructions[i as usize].next;
            }
        }
        self.epoch = self.epoch.wrapping_add(1);
        let epoch = self.epoch;
        for &(slot, to) in moves.iter() {
            let p = preds[slot as usize];
            let id = body.blocks[p as usize].last;
            if body.instructions[id as usize].op == Opcode::Jump {
                body.instructions[id as usize].ops[0] = Value::block(to);
            } else if body.instructions[id as usize].op == Opcode::Switch {
                if body.instructions[id as usize].ops[1].index == m {
                    body.instructions[id as usize].ops[1] = Value::block(to);
                }
                for k in (1..body.instructions[id as usize].extra_count).step_by(2) {
                    let at = body.instructions[id as usize].extra_first + k;
                    if body.operands[at as usize].index == m {
                        body.operands[at as usize] = Value::block(to);
                    }
                }
            } else {
                let n = if body.instructions[id as usize].ops[1].index == m {
                    1
                } else {
                    2
                };
                body.instructions[id as usize].ops[n] = Value::block(to);
            }
            self.mark[p as usize] = epoch;
            touched[p as usize] = 1;
            touched[to as usize] = 1;
            increment(&mut self.c.stats.branches_folded);
        }
        i = body.blocks[m as usize].first;
        while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
            let phi = body.instructions[i as usize];
            let mut out = 0;
            let mut k = 0;
            while k < phi.extra_count {
                if self.mark[body.operands[(phi.extra_first + k) as usize].index as usize] != epoch
                {
                    body.operands[(phi.extra_first + out) as usize] =
                        body.operands[(phi.extra_first + k) as usize];
                    body.operands[(phi.extra_first + out + 1) as usize] =
                        body.operands[(phi.extra_first + k + 1) as usize];
                    out += 2;
                }
                k += 2;
            }
            body.instructions[i as usize].extra_count = out;
            i = body.instructions[i as usize].next;
        }
        Ok(true)
    }
    pub(super) fn known_compares(&mut self) -> Result<bool, BadAlloc> {
        crate::compat::cpp_try!(self.c.entry_uses(Some(&THREAD_JUMPS), !self.touched));
        let mut changed = false;
        self.edits = self.edits.wrapping_add(1);
        self.counted = true;
        let mut mapped = false;
        let layout = crate::compat::cpp_try!(sequence::copy(&self.body().layout));
        for &s in &layout {
            self.loop_header = kNoId;
            if self.literal_only && !self.joins_a_literal(s) {
                // The pass over constant inputs has nothing to decide in a
                // block that no edge enters with one.
                continue;
            }
            let cand = crate::compat::cpp_try!(self.compare_candidate(s));

            let Some(CompareCandidate {
                switching,
                arms,
                tail,
                copied,
                phis,
                cresult,
                x,
                qbits,
                query,
                pair_rhs,
                pair_phi,
                pair_ty,
                pair_pred,
                on_true,
                on_false,
                x_phi,
                preds_begin,
                preds_end,
            }) = cand
            else {
                continue;
            };
            let is_pair = !pair_rhs.is(ValueKind::None);
            let decide = {
                #[inline(always)]
                |g: ValueSet| -> BlockId {
                    if !switching {
                        let r = decided_by(g, query);
                        return if r < 0 {
                            kNoId
                        } else if r != 0 {
                            on_true
                        } else {
                            on_false
                        };
                    }
                    for &(target, set) in &arms {
                        if decided_by(g, set) == 1 {
                            return target;
                        }
                    }
                    kNoId
                }
            };

            if self.literal_only {
                // A loop header's first test belongs to rotation, which
                // keeps the shape the loop passes read.
                let cfg = &self.c.cfg;
                if cfg
                    .pred
                    .row_slice(s)
                    .iter()
                    .any(|&p| p == s || (cfg.reachable(p) && cfg.dominates(s, p)))
                {
                    continue;
                }
            }
            let mut redirects = Vec::new();
            let mut merges = Vec::new();
            let mut merge_targets = Vec::new();
            let mut cases = false;
            for pi in preds_begin..preds_end {
                let body = self.body();
                let p = self.c.cfg.pred.targets()[pi as usize];
                if p == s {
                    continue;
                }
                let v = if x_phi == kNoId {
                    x
                } else {
                    phi_incoming(body, &body.instructions[x_phi as usize], p)
                };
                if self.literal_only {
                    // Only a constant input is decided here, and without
                    // the edge facts the first pass has already tried.
                    let mut vc = EMPTY;
                    if x_phi != kNoId
                        && !is_pair
                        && literal_constant(body, v, &mut vc)
                        && vc.kind == ValueKind::Integer
                    {
                        let mut one = ValueSet::default();
                        one.add(vc.bits.low & ones(qbits), vc.bits.low & ones(qbits));
                        let outcome = decide(one);
                        if outcome != kNoId && outcome != s {
                            crate::compat::cpp_try!(vector::push(&mut redirects, (p, outcome),));
                        }
                    }
                    continue;
                }
                if is_pair {
                    let vy = if pair_phi == kNoId {
                        pair_rhs
                    } else {
                        phi_incoming(body, &body.instructions[pair_phi as usize], p)
                    };
                    let outcome = self.pair_path_outcome(
                        p,
                        s,
                        (v, vy, pair_ty, pair_pred),
                        (on_true, on_false),
                    );
                    if outcome != kNoId {
                        crate::compat::cpp_try!(vector::push(&mut redirects, (p, outcome),));
                    }
                    continue;
                }
                let outcome =
                    crate::compat::cpp_try!(self.compare_path_outcome(p, s, v, qbits, &decide));
                if outcome != kNoId {
                    crate::compat::cpp_try!(vector::push(&mut redirects, (p, outcome),));
                    continue;
                }
                if !switching
                    && phis == 0
                    && copied == 0
                    && self.c.level >= 2
                    && crate::compat::cpp_try!(self.split_switch_cases(
                        p,
                        s,
                        x,
                        qbits,
                        query,
                        (on_true, on_false, cresult),
                    ))
                {
                    cases = true;
                }
                if x_phi == kNoId {
                    continue;
                }
                if !mapped {
                    crate::compat::cpp_try!(
                        self.c
                            .entry_block_of(Some(&THREAD_JUMPS), !self.touched && !changed)
                    );
                    mapped = true;
                }
                if !crate::compat::cpp_try!(self.mergeable(p, s, v)) {
                    continue;
                }
                let body = self.body();
                let cfg = &self.c.cfg;
                let vphi = body.instructions[body.temps[v.index as usize].def as usize];
                let q_begin = cfg.pred.offsets()[p as usize];
                let q_end = cfg.pred.offsets()[(p + 1) as usize];
                for qi in q_begin..q_end {
                    let q = self.c.cfg.pred.targets()[qi as usize];
                    if q == p || q == s || self.c.cfg.flags[q as usize] & BF_HANDLER != 0 {
                        continue;
                    }
                    let qv = phi_incoming(self.body(), &vphi, q);
                    let mut qc = EMPTY;
                    let mut o = crate::compat::cpp_try!(
                        self.compare_path_outcome(q, p, qv, qbits, &decide)
                    );
                    if o == kNoId
                        && literal_constant(self.body(), qv, &mut qc)
                        && qc.kind == ValueKind::Integer
                    {
                        let mut one = ValueSet::default();
                        one.add(qc.bits.low & ones(qbits), qc.bits.low & ones(qbits));
                        o = decide(one);
                    }
                    if o != kNoId {
                        crate::compat::cpp_try!(vector::push(&mut merges, (p, q)));
                        crate::compat::cpp_try!(vector::push(&mut merge_targets, o));
                    }
                }
            }
            crate::compat::cpp_try!(self.keep_loop_entries(
                s,
                &mut redirects,
                |this, p, to| Ok(this.bypassable(p, s, to, cresult)),
                Some((&mut merges, &mut merge_targets))
            ));
            if !merges.is_empty() {
                for m in 0..merges.len() {
                    let copy =
                        crate::compat::cpp_try!(self.copy_merge(merges[m].0, merges[m].1, s));
                    if copy != kNoId {
                        crate::compat::cpp_try!(vector::push(
                            &mut redirects,
                            (copy, merge_targets[m]),
                        ));
                    }
                }
                self.c.invalidate_cfg();
                crate::compat::cpp_try!(self.c.ensure_cfg());
                changed = true;
            }
            if cases {
                self.c.invalidate_cfg();
                crate::compat::cpp_try!(self.c.ensure_cfg());
                changed = true;
            }
            if redirects.is_empty() {
                continue;
            }
            if copied != 0 {
                mapped = false;
                if crate::compat::cpp_try!(self.copy_thread(s, tail, &mut redirects)) {
                    changed = true;
                }
                continue;
            }
            mapped = mapped && phis == 0;
            if phis != 0 && !crate::compat::cpp_try!(self.demote_phis(s, &mut redirects, false)) {
                continue;
            }
            for &(p, target) in &redirects {
                if crate::compat::cpp_try!(self.bypass(p, s, target, cresult)) {
                    changed = true;
                }
            }
            if changed {
                self.c.invalidate_cfg();
            }
            // Demotion can split an edge even if no bypass succeeds.
            crate::compat::cpp_try!(self.c.ensure_cfg());
        }
        self.counted = false;
        Ok(changed)
    }

    // Whether some edge into the block brings an integer constant to one of
    // its phis.
    fn joins_a_literal(&self, s: BlockId) -> bool {
        let body = self.body();
        let Some(block) = body.blocks.get(s as usize) else {
            return false;
        };
        let mut i = block.first;
        while let Some(inst) = body.instructions.get(i as usize) {
            if inst.op != Opcode::Phi {
                break;
            }
            let first = inst.extra_first as usize;
            let count = (inst.extra_count & !1) as usize;
            if let Some(row) = body.operands.get(first..first + count)
                && row
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .any(|pair| pair[1].is_literal() && pair[1].kind == ValueKind::Integer)
            {
                return true;
            }
            i = inst.next;
        }
        false
    }

    fn edge_condition(body: &FunctionBody, from: BlockId, to: BlockId) -> Option<(Value, bool)> {
        let br = body
            .instructions
            .get(body.blocks[from as usize].last as usize)?;
        if br.op != Opcode::Branch
            || br.ops[1].index == br.ops[2].index
            || !br.ops[0].is(ValueKind::Temp)
            || (br.ops[1].index != to && br.ops[2].index != to)
        {
            return None;
        }
        Some((br.ops[0], br.ops[1].index == to))
    }

    fn edge_comparison(
        body: &FunctionBody,
        condition: Value,
        taken: bool,
        ty: Type,
    ) -> Option<(Value, Value, ComparePredicate)> {
        if condition.index < body.parameter_count {
            return None;
        }
        let def = body.temps[condition.index as usize].def;
        let cmp = body.instructions.get(def as usize)?;
        if cmp.op != Opcode::Compare || cmp.r#type != ty {
            return None;
        }
        let pred = ComparePredicate(cmp.sub);
        Some((
            cmp.ops[0],
            cmp.ops[1],
            if taken { pred } else { inverted(pred) },
        ))
    }

    // A loop can start at zero under a nonzero length guard and check
    // the next index before each back edge. The merged index is in range
    // only if every incoming edge proves it against the same bound.
    fn checked_index(&self, block: BlockId, index: Value, bound: Value, ty: Type) -> bool {
        let body = self.body();
        if !index.is(ValueKind::Temp)
            || index.index < body.parameter_count
            || !bound.is(ValueKind::Temp)
        {
            return false;
        }
        let def = body.temps[index.index as usize].def;
        let Some(phi) = body.instructions.get(def as usize) else {
            return false;
        };
        if phi.op != Opcode::Phi
            || phi.r#type != ty
            || !(2..=kPhiComparePreds).contains(&(phi.extra_count / 2))
            || self.c.cfg.flags[block as usize] & (BF_HANDLER | BF_ADDRESS) != 0
            || self.c.cfg.rpo.first() == Some(&block)
        {
            return false;
        }
        // A different phi in this block may change the bound on entry.
        let first = body.blocks[block as usize].first;
        if Self::compared_phis(&body.instructions, first, index, bound) != Some((def, kNoId)) {
            return false;
        }

        let start = phi.extra_first as usize;
        let inputs = &body.operands[start..start + phi.extra_count as usize];
        inputs.as_chunks::<2>().0.iter().all(|&[pred, input]| {
            let Some((condition, taken)) = Self::edge_condition(body, pred.index, block) else {
                return false;
            };
            if condition == bound && taken && input.is(ValueKind::Integer) {
                return body.temps[bound.index as usize].r#type == ty
                    && normalize_integer(ty, body.literals[input.index as usize]).low == 0;
            }
            let Some((a, b, fact)) = Self::edge_comparison(body, condition, taken, ty) else {
                return false;
            };
            (fact == ComparePredicate::Ult && a == input && b == bound)
                || (fact == ComparePredicate::Ugt && b == input && a == bound)
        })
    }

    fn pair_path_outcome(
        &self,
        p: BlockId,
        into: BlockId,
        query: (Value, Value, Type, ComparePredicate),
        targets: (BlockId, BlockId),
    ) -> BlockId {
        let (vx, vy, ty, qpred) = query;
        let (on_true, on_false) = targets;
        if vx.is(ValueKind::None) || vy.is(ValueKind::None) {
            return kNoId;
        }
        let body = &*self.c.body;
        let cfg = &self.c.cfg;
        if same_compare_value(&body.literals, ty, vx, vy) {
            let dec = pair_decided_by(ComparePredicate::Eq, qpred);
            if dec >= 0 {
                return if dec != 0 { on_true } else { on_false };
            }
        }
        let is_dec_of = |cand: Value, base: Value| -> bool {
            if !cand.is(ValueKind::Temp) || cand.index < body.parameter_count {
                return false;
            }
            let def = body.temps[cand.index as usize].def;
            let Some(inst) = body.instructions.get(def as usize) else {
                return false;
            };
            if inst.op != Opcode::Binary
                || inst.r#type != ty
                || !same_compare_value(&body.literals, ty, inst.ops[0], base)
                || !inst.ops[1].is(ValueKind::Integer)
            {
                return false;
            }
            let lit = normalize_integer(ty, body.literals[inst.ops[1].index as usize]);
            let neg1 = normalize_integer(
                ty,
                Literal {
                    low: u64::MAX,
                    high: u64::MAX,
                },
            );
            (BinaryOp(inst.sub) == BinaryOp::Sub && lit.low == 1 && lit.high == 0)
                || (BinaryOp(inst.sub) == BinaryOp::Add
                    && lit.low == neg1.low
                    && lit.high == neg1.high)
        };
        let mut reverse_idx = None;
        let mut mask_nonzero = None;
        if self.c.level >= 3 && ty.is_integer() && ty.kind() != TypeKind::I128 {
            // Check (n - 1) - i <u n (from i <u n) and (any & (n - 1)) <u n (from n != 0).
            for (cand, bound, flip) in [(vx, vy, false), (vy, vx, true)] {
                if !cand.is(ValueKind::Temp) || cand.index < body.parameter_count {
                    continue;
                }
                let def = body.temps[cand.index as usize].def;
                let Some(inst) = body.instructions.get(def as usize) else {
                    continue;
                };
                if inst.op != Opcode::Binary || inst.r#type != ty {
                    continue;
                }
                if BinaryOp(inst.sub) == BinaryOp::Sub && is_dec_of(inst.ops[0], bound) {
                    let mut idx = inst.ops[1];
                    if idx.is(ValueKind::Temp) && idx.index >= body.parameter_count {
                        let def = body.temps[idx.index as usize].def;
                        let mut pi = body.blocks[into as usize].first;
                        while pi != kNoId && body.instructions[pi as usize].op == Opcode::Phi {
                            if pi == def {
                                idx = phi_incoming(body, &body.instructions[pi as usize], p);
                                break;
                            }
                            pi = body.instructions[pi as usize].next;
                        }
                    }
                    if idx.is(ValueKind::Integer)
                        && normalize_integer(ty, body.literals[idx.index as usize]).low == 0
                    {
                        mask_nonzero = Some((bound, flip));
                    } else if !idx.is(ValueKind::None) {
                        reverse_idx = Some((idx, bound, flip));
                    }
                    break;
                }
                if BinaryOp(inst.sub) == BinaryOp::And
                    && (is_dec_of(inst.ops[0], bound) || is_dec_of(inst.ops[1], bound))
                {
                    mask_nonzero = Some((bound, flip));
                    break;
                }
            }
        }
        let check_edge = |cur: BlockId, to: BlockId| -> i32 {
            let Some((condition, taken)) = Self::edge_condition(body, cur, to) else {
                return -1;
            };
            let Some((fa, fb, fpred)) = Self::edge_comparison(body, condition, taken, ty) else {
                return -1;
            };
            if same_compare_value(&body.literals, ty, fa, vx)
                && same_compare_value(&body.literals, ty, fb, vy)
            {
                return pair_decided_by(fpred, qpred);
            }
            if same_compare_value(&body.literals, ty, fa, vy)
                && same_compare_value(&body.literals, ty, fb, vx)
            {
                return pair_decided_by(swapped(fpred), qpred);
            }
            if let Some((idx, bound, flip)) = reverse_idx {
                let idx_lt_bound = (same_compare_value(&body.literals, ty, fa, idx)
                    && same_compare_value(&body.literals, ty, fb, bound)
                    && fpred == ComparePredicate::Ult)
                    || (same_compare_value(&body.literals, ty, fa, bound)
                        && same_compare_value(&body.literals, ty, fb, idx)
                        && fpred == ComparePredicate::Ugt);
                if idx_lt_bound {
                    let fact = if flip {
                        ComparePredicate::Ugt
                    } else {
                        ComparePredicate::Ult
                    };
                    return pair_decided_by(fact, qpred);
                }
            }
            if let Some((bound, flip)) = mask_nonzero {
                let proves_nonzero = |lhs: Value, rhs: Value, p: ComparePredicate| -> bool {
                    if !same_compare_value(&body.literals, ty, lhs, bound)
                        || !rhs.is(ValueKind::Integer)
                    {
                        return false;
                    }
                    let v = normalize_integer(ty, body.literals[rhs.index as usize]).low;
                    (v == 0 && matches!(p, ComparePredicate::Ne | ComparePredicate::Ugt))
                        || (v != 0
                            && matches!(
                                p,
                                ComparePredicate::Eq
                                    | ComparePredicate::Uge
                                    | ComparePredicate::Ugt
                            ))
                };
                if proves_nonzero(fa, fb, fpred) || proves_nonzero(fb, fa, swapped(fpred)) {
                    let fact = if flip {
                        ComparePredicate::Ugt
                    } else {
                        ComparePredicate::Ult
                    };
                    return pair_decided_by(fact, qpred);
                }
            }
            -1
        };
        let (mut cur, mut to) = (p, into);
        for _ in 0..kFactDepth {
            let dec = check_edge(cur, to);
            if dec >= 0 {
                return if dec != 0 { on_true } else { on_false };
            }
            let cur_preds = cfg.pred.row_slice(cur);
            if cur_preds.len() != 1 {
                break;
            }
            to = cur;
            cur = cur_preds[0];
        }
        let mut d = p;
        for _ in 0..kDominatorFactDepth {
            if d == kNoId || (d as usize) >= cfg.block_count as usize {
                break;
            }
            let d_preds = cfg.pred.row_slice(d);
            if d_preds.len() == 1 {
                let dec = check_edge(d_preds[0], d);
                if dec >= 0 {
                    return if dec != 0 { on_true } else { on_false };
                }
            }
            let next = cfg.idom[d as usize];
            if next == d {
                break;
            }
            d = next;
        }
        if ty.is_integer() && ty.kind() != TypeKind::I128 && unsigned_mask(qpred) != 0 {
            for (index, bound, fact) in [
                (vx, vy, ComparePredicate::Ult),
                (vy, vx, ComparePredicate::Ugt),
            ] {
                if self.checked_index(p, index, bound, ty) {
                    let decision = pair_decided_by(fact, qpred);
                    if decision >= 0 {
                        return if decision != 0 { on_true } else { on_false };
                    }
                }
            }
        }
        kNoId
    }

    fn compare_path_outcome(
        &mut self,
        p: BlockId,
        into: BlockId,
        v: Value,
        qbits: u32,
        decide: &impl Fn(ValueSet) -> BlockId,
    ) -> Result<BlockId, BadAlloc> {
        if !v.is(ValueKind::Temp) {
            return Ok(kNoId);
        }
        let mut outcome = crate::compat::cpp_try!(IndexSpace::with3(
            self.c.cfg.block_count as usize,
            self.c.body.instructions.len(),
            self.c.body.temps.len(),
            |blks, insts, tmps| -> Result<BlockId, BadAlloc> {
                let cfg = &self.c.cfg;
                let body = &*self.c.body;
                let (Some(p_idx), Some(into_idx)) = (blks.get(p), blks.get(into)) else {
                    return Ok(kNoId);
                };
                let preds = cfg.pred.bind(blks, blks);
                let idom = cfg.idom.bind_dense(blks, blks);
                let tables = EdgeTables {
                    values: ValueTables {
                        parameter_count: body.parameter_count,
                        tmps,
                        temps: tmps.slice(&body.temps),
                        insts,
                        instructions: insts.slice(&body.instructions),
                        literals: body.literals.as_slice(),
                        puns: self.c.level >= 3,
                    },
                    blocks: blks.slice(&body.blocks),
                    operands: body.operands.as_slice(),
                    switch_values: &self.switch_values,
                    counted: self.counted,
                    edits: self.edits,
                };
                let mut outcome = kNoId;
                let (mut cur, mut to) = (p_idx, into_idx);
                let mut depth = 0;
                while depth < kFactDepth && outcome == kNoId {
                    if let Some(g) =
                        crate::compat::cpp_try!(edge_related_dense(&tables, cur, to, v, qbits,))
                    {
                        outcome = decide(g);
                    }
                    let cur_preds = preds.row(cur);
                    if cur_preds.len() != 1 {
                        break;
                    }
                    to = cur;
                    cur = cur_preds[0];
                    depth += 1;
                }
                let mut d_opt = p_idx.opt();
                depth = 0;
                while depth < kDominatorFactDepth
                    && outcome == kNoId
                    && let Some(d) = d_opt.get()
                {
                    let d_preds = preds.row(d);
                    if d_preds.len() == 1
                        && let Some(g) = crate::compat::cpp_try!(edge_related_dense(
                            &tables, d_preds[0], d, v, qbits,
                        ))
                    {
                        outcome = decide(g);
                    }
                    depth += 1;
                    d_opt = idom[d];
                }
                Ok(outcome)
            },
        ));
        if outcome == kNoId
            && qbits == 64
            && self
                .body()
                .temps
                .get(v.index as usize)
                .is_some_and(|t| t.r#type.is_pointer())
            && crate::compat::cpp_try!(self.accessed_entering(p, v))
        {
            outcome = decide(admitted(ComparePredicate::Ne, 0, 64));
        }
        Ok(outcome)
    }

    // The candidate reads one block: each link is tested once where it
    // is followed and the record it names is kept by reference, so the
    // walk needs no index space of its own.
    fn compared_phis(
        instructions: &[Instruction],
        first: InstId,
        x: Value,
        pair_rhs: Value,
    ) -> Option<(InstId, InstId)> {
        let mut x_phi = kNoId;
        let mut pair_phi = kNoId;
        let mut redefined = false;
        let mut i = first;
        while !redefined && let Some(inst) = instructions.get(i as usize) {
            if inst.result == x.index {
                if inst.op == Opcode::Phi {
                    x_phi = i;
                } else {
                    redefined = true;
                }
            }
            if pair_rhs.is(ValueKind::Temp) && inst.result == pair_rhs.index {
                if inst.op == Opcode::Phi {
                    pair_phi = i;
                } else {
                    redefined = true;
                }
            }
            i = inst.next;
        }
        if redefined {
            return None;
        }

        Some((x_phi, pair_phi))
    }
    fn tested_copy(&self, mut x: Value, first: InstId, tail: InstId) -> Value {
        let body = &*self.c.body;
        let instructions = &body.instructions;
        let temps = &body.temps;
        if x.is(ValueKind::Temp)
            && x.index >= body.parameter_count
            && let Some(tested) = temps.get(x.index as usize)
            && let Some(copy) = instructions.get(tested.def as usize)
            && copy.op == Opcode::Copy
            && copy.ops[0].is(ValueKind::Temp)
            && let Some(source) = temps.get(copy.ops[0].index as usize)
            && value_bits(copy.r#type) != 0
            && value_bits(source.r#type) == value_bits(copy.r#type)
        {
            // The test reads this block's copy of a value under another
            // type (an integer field read as the pointer it holds). The
            // value copied decides each edge, and the copy is made again
            // on the edges that pass the test by.
            let mut here = false;
            let mut i = first;
            while i != tail
                && !here
                && let Some(inst) = instructions.get(i as usize)
            {
                here = i == tested.def;
                i = inst.next;
            }
            if here {
                x = copy.ops[0];
            }
        }

        x
    }
    fn compare_candidate(&mut self, s: BlockId) -> Result<Option<CompareCandidate>, BadAlloc> {
        let body = &*self.c.body;
        let cfg = &self.c.cfg;
        if s >= cfg.block_count {
            return Ok(None);
        }
        let sf = *cfg.flags.get(s as usize).must();
        if sf & BF_REACHABLE == 0 || sf & BF_HANDLER != 0 || cfg.rpo.first() == Some(&s) {
            return Ok(None);
        }
        let block = body.blocks.get(s as usize).must();
        let instructions = body.instructions.as_slice();
        let temps = body.temps.as_slice();
        let (mut first, last) = (block.first, block.last);
        let (Some(_), Some(term)) = (
            instructions.get(first as usize),
            instructions.get(last as usize),
        ) else {
            return Ok(None);
        };
        let mut phis = 0;
        while first != last
            && let Some(inst) = instructions.get(first as usize)
        {
            if inst.op != Opcode::Phi {
                break;
            }
            first = inst.next;
            phis += 1;
        }
        let switching = term.op == Opcode::Switch
            && first == last
            && self.c.level >= 2
            && term.ops[0].is(ValueKind::Temp)
            && temps
                .get(term.ops[0].index as usize)
                .is_some_and(|t| value_bits(t.r#type) != 0);
        let mut arms = Vec::new();
        let mut tail = last;
        let mut copied = 0;
        let cresult;
        let mut x;
        let qbits;
        let query;
        let mut pair_rhs = Value::none();
        let mut pair_ty = Type::scalar(TypeKind::Void);
        let mut pair_pred = ComparePredicate::Eq;
        if switching {
            x = term.ops[0];
            qbits = temps
                .get(x.index as usize)
                .map_or(0, |t| value_bits(t.r#type));
            cresult = kNoId;
            query = ValueSet::default();
            let mut targets = Vec::new();
            crate::compat::cpp_try!(for_each_successor_const(body, term, |b| {
                vector::push(&mut targets, b)
            }));
            crate::compat::sort::sort(&mut targets, |a, b| a < b);
            targets.dedup();
            let values = crate::compat::cpp_try!(switch_values_in(
                &self.switch_values,
                self.counted,
                self.edits,
                term,
                last,
                qbits,
                &body.operands,
                &body.literals,
            ));
            for target in targets {
                crate::compat::cpp_try!(vector::push(&mut arms, (target, values.to(target)),));
            }
        } else {
            if term.op != Opcode::Branch
                || term.ops[1].index == term.ops[2].index
                || !term.ops[0].is(ValueKind::Temp)
            {
                return Ok(None);
            }
            let Some(cond) = temps.get(term.ops[0].index as usize) else {
                return Ok(None);
            };
            let def = cond.def;
            let Some(cmp) = instructions.get(def as usize) else {
                return Ok(None);
            };
            let mut def_here = false;
            let mut examined = 0u32;
            let mut i = first;
            while i != last
                && !def_here
                && let Some(inst) = instructions.get(i as usize)
            {
                let within_budget = examined <= kThreadCopy;
                examined = examined.wrapping_add(1);
                if !within_budget {
                    break;
                }
                def_here = i == def;
                i = inst.next;
            }
            if def_here {
                if cmp.next != last {
                    return Ok(None);
                }
                tail = def;
            }
            let mut copyable = true;
            i = first;
            while i != tail
                && copyable
                && let Some(inst) = instructions.get(i as usize)
            {
                copied += 1;
                copyable = copied <= kThreadCopy
                    && inst.op != Opcode::Call
                    && inst.op != Opcode::Phi
                    && !is_eh_instruction(inst.op)
                    && !is_stack_instruction(inst.op)
                    && inst.op != Opcode::VaStart
                    && inst.op != Opcode::VaArg
                    && inst.op != Opcode::AtomicLoad
                    && inst.op != Opcode::AtomicStore
                    && inst.op != Opcode::AtomicAddFetch
                    && inst.op != Opcode::AtomicExchange
                    && inst.op != Opcode::AtomicCompareExchange
                    && inst.flags & IF_VOLATILE.0 == 0
                    && i != def;
                i = inst.next;
            }
            if !copyable {
                return Ok(None);
            }
            if copied != 0 {
                first = tail;
            }
            let alone = first == last && def != last;
            let paired = first == def
                && cmp.next == last
                && self.c.uses.get(cmp.result as usize).copied() == Some(1);
            let tested_type = cond.r#type;
            let bare = alone
                && cmp.op != Opcode::Compare
                && (tested_type.is_integer() || tested_type.is_pointer());
            if !bare && (cmp.op != Opcode::Compare || !(alone || paired)) {
                return Ok(None);
            }
            let mut pred = if bare {
                ComparePredicate::Ne
            } else {
                ComparePredicate(cmp.sub)
            };
            let ctype = if bare { tested_type } else { cmp.r#type };
            cresult = if bare { kNoId } else { cmp.result };
            x = if bare { term.ops[0] } else { cmp.ops[0] };
            let mut k = if bare { Value::none() } else { cmp.ops[1] };
            if !x.is(ValueKind::Temp) {
                mem::swap(&mut x, &mut k);
                pred = swapped(pred);
            }
            let mut kc = Constant {
                kind: ValueKind::Integer,
                ..EMPTY
            };
            // A one-bit value holds zero or one, so a test of it for
            // equality (or of the value itself) reads as the same test of
            // a byte. The ordered tests of one bit are left alone.
            qbits = if self.c.level >= 3
                && ctype.kind() == TypeKind::I1
                && (bare || pred == ComparePredicate::Eq || pred == ComparePredicate::Ne)
            {
                8
            } else {
                value_bits(ctype)
            };
            if qbits == 0 || !x.is(ValueKind::Temp) {
                return Ok(None);
            }
            if !bare
                && (!literal_constant_in(&body.literals, k, &mut kc)
                    || kc.kind != ValueKind::Integer)
            {
                if self.c.level >= 2
                    && !ctype.is_float()
                    && ctype.kind() != TypeKind::I128
                    && k.is(ValueKind::Temp)
                    && x != k
                {
                    pair_rhs = k;
                    pair_ty = ctype;
                    pair_pred = pred;
                    query = ValueSet::default();
                } else {
                    return Ok(None);
                }
            } else {
                query = admitted(pred, kc.bits.low, qbits);
            }
        }
        if !switching && self.c.level >= 3 && copied != 0 {
            x = self.tested_copy(x, block.first, tail);
        }
        let on_true = if switching { kNoId } else { term.ops[1].index };
        let on_false = if switching { kNoId } else { term.ops[2].index };
        let Some((x_phi, pair_phi)) = Self::compared_phis(instructions, block.first, x, pair_rhs)
        else {
            return Ok(None);
        };
        let pred_offsets = cfg.pred.offsets();
        let preds_begin = *pred_offsets.get(s as usize).must();
        let preds_end = *pred_offsets.get(s as usize + 1).must();
        Ok(Some(CompareCandidate {
            switching,
            arms,
            tail,
            copied,
            phis,
            cresult,
            x,
            qbits,
            query,
            pair_rhs,
            pair_phi,
            pair_ty,
            pair_pred,
            on_true,
            on_false,
            x_phi,
            preds_begin,
            preds_end,
        }))
    }

    pub(super) fn related(
        &self,
        cx: Value,
        f: ValueSet,
        bits: u32,
        v: Value,
        vbits: u32,
    ) -> Result<ValueSet, BadAlloc> {
        let body = self.body();
        IndexSpace::with2(body.instructions.len(), body.temps.len(), |insts, tmps| {
            related_dense(
                &ValueTables {
                    parameter_count: body.parameter_count,
                    tmps,
                    temps: tmps.slice(&body.temps),
                    insts,
                    instructions: insts.slice(&body.instructions),
                    literals: &body.literals,
                    puns: self.c.level >= 3,
                },
                cx,
                f,
                bits,
                v,
                vbits,
            )
        })
    }
    pub(super) fn mergeable(&self, p: BlockId, s: BlockId, v: Value) -> Result<bool, BadAlloc> {
        let body = self.body();
        let cfg = &self.c.cfg;
        let block_of = &self.c.block_of;
        let params = body.parameter_count;
        if !v.is(ValueKind::Temp) || v.index < params || p == s {
            return Ok(false);
        }
        Ok(IndexSpace::with3(
            cfg.block_count as usize,
            body.instructions.len(),
            body.temps.len(),
            |blks, insts, tmps| {
                let (Some(p_idx), Some(s_idx), Some(vt)) =
                    (blks.get(p), blks.get(s), tmps.get(v.index))
                else {
                    return false;
                };
                let flags = blks.slice(&cfg.flags);
                let preds = cfg.pred.bind(blks, blks);
                if flags[p_idx] & BF_HANDLER != 0
                    || preds.row_len(p_idx) < 2
                    || preds.row_len(s_idx) < 2
                {
                    return false;
                }
                let blocks = blks.slice(&body.blocks);
                let instructions = insts.slice(&body.instructions);
                let temps = tmps.slice(&body.temps);
                let block_of_d = insts.slice(block_of);
                let Some(vd) = insts.next_link(temps[vt].def) else {
                    return false;
                };
                if instructions[vd].op != Opcode::Phi || block_of_d[vd] != p {
                    return false;
                }
                let Some(last_idx) = insts.next_link(blocks[p_idx].last) else {
                    return false;
                };
                let last_inst = &instructions[last_idx];
                if last_inst.op != Opcode::Jump || last_inst.ops[0].index != s {
                    return false;
                }
                let last = last_idx.raw();
                let mut plain = 0;
                let mut i = blocks[p_idx].first;
                while i != last
                    && let Some(idx) = insts.next_link(i)
                {
                    let inst = &instructions[idx];
                    if inst.op == Opcode::Phi {
                        i = inst.next;
                        continue;
                    }
                    plain += 1;
                    if plain > kMergeCopy
                        || inst.op == Opcode::Call
                        || is_eh_instruction(inst.op)
                        || is_stack_instruction(inst.op)
                        || inst.op == Opcode::VaStart
                        || inst.op == Opcode::VaArg
                        || inst.op == Opcode::AtomicLoad
                        || inst.op == Opcode::AtomicStore
                        || inst.op == Opcode::AtomicAddFetch
                        || inst.op == Opcode::AtomicExchange
                        || inst.op == Opcode::AtomicCompareExchange
                        || inst.flags & IF_VOLATILE.0 != 0
                    {
                        return false;
                    }
                    i = inst.next;
                }
                let operands = body.operands.as_slice();
                for &b_raw in &body.layout {
                    if b_raw == p {
                        continue;
                    }
                    let Some(b_idx) = blks.get(b_raw) else {
                        continue;
                    };
                    i = blocks[b_idx].first;
                    while let Some(idx) = insts.next_link(i) {
                        let inst = &instructions[idx];
                        for &u in &inst.ops {
                            if u.is(ValueKind::Temp)
                                && u.index >= params
                                && let Some(ut) = tmps.get(u.index)
                                && let Some(def) = insts.next_link(temps[ut].def)
                                && block_of_d[def] == p
                            {
                                return false;
                            }
                        }
                        if inst.extra_count != 0 {
                            let start = inst.extra_first as usize;
                            let end = start + inst.extra_count as usize;
                            if let Some(extra) = operands.get(start..end) {
                                if inst.op == Opcode::Phi && b_raw == s {
                                    for pair in extra.as_chunks::<2>().0 {
                                        if pair[0].index == p {
                                            continue;
                                        }
                                        let u = pair[1];
                                        if u.is(ValueKind::Temp)
                                            && u.index >= params
                                            && let Some(ut) = tmps.get(u.index)
                                            && let Some(def) = insts.next_link(temps[ut].def)
                                            && block_of_d[def] == p
                                        {
                                            return false;
                                        }
                                    }
                                } else {
                                    for &u in extra {
                                        if u.is(ValueKind::Temp)
                                            && u.index >= params
                                            && let Some(ut) = tmps.get(u.index)
                                            && let Some(def) = insts.next_link(temps[ut].def)
                                            && block_of_d[def] == p
                                        {
                                            return false;
                                        }
                                    }
                                }
                            }
                        }
                        i = inst.next;
                    }
                }
                true
            },
        ))
    }
    pub(super) fn copy_merge(
        &mut self,
        p: BlockId,
        q: BlockId,
        s: BlockId,
    ) -> Result<BlockId, BadAlloc> {
        // Every instruction is copied before an append; renamed and layout
        // are independent locals. Successor callbacks edit only their slot.
        self.edits = self.edits.wrapping_add(1);
        let body = &mut *self.c.body;
        let copy = crate::compat::cpp_try!(append_block(body, BlockKind::Thread));
        let mut layout = Vec::new();
        for &b in &body.layout {
            crate::compat::cpp_try!(vector::push(&mut layout, b));
            if b == q {
                crate::compat::cpp_try!(vector::push(&mut layout, copy));
            }
        }
        mem::swap(&mut body.layout, &mut layout);
        let mut renamed = Vec::<(TempId, Value)>::new();
        let mapped = |v: Value, renamed: &[(TempId, Value)]| {
            for &(t, n) in renamed {
                if v.is(ValueKind::Temp) && v.index == t {
                    return n;
                }
            }
            v
        };
        let mut at = kNoId;
        let mut i = body.blocks[p as usize].first;
        while i != kNoId {
            let mut inst = body.instructions[i as usize];
            if inst.op == Opcode::Phi {
                crate::compat::cpp_try!(vector::push(
                    &mut renamed,
                    (inst.result, phi_incoming(body, &inst, q)),
                ));
                i = body.instructions[i as usize].next;
                continue;
            }
            if inst.op == Opcode::Jump {
                break;
            }
            for v in &mut inst.ops {
                *v = mapped(*v, &renamed);
            }
            let mut extra = Vec::new();
            for k in 0..inst.extra_count {
                crate::compat::cpp_try!(vector::push(
                    &mut extra,
                    mapped(body.operands[(inst.extra_first + k) as usize], &renamed),
                ));
            }
            inst.extra_first = if extra.is_empty() {
                0
            } else {
                {
                    let hoisted = append_operands(body, &extra, inst.extra_count);
                    crate::compat::cpp_try!(hoisted)
                }
            };
            inst.next = kNoId;
            let old = inst.result;
            let id =
                crate::compat::cpp_try!(append_copy(body, ArgumentFactsSource::SameBody, i, &inst));
            if old != kNoId {
                let t = body.temps[old as usize].r#type;
                let fresh = crate::compat::cpp_try!(append_temp(body, t, id));
                body.instructions[id as usize].result = fresh;
                crate::compat::cpp_try!(vector::push(&mut renamed, (old, Value::temp(fresh)),));
            }
            insert_after(body, copy, at, id);
            at = id;
            i = body.instructions[i as usize].next;
        }
        let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
        jump.ops[0] = Value::block(s);
        let id = crate::compat::cpp_try!(append_instruction(&mut *body, jump));
        insert_after(body, copy, at, id);
        i = body.blocks[s as usize].first;
        while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
            let phi = body.instructions[i as usize];
            let mut pairs = crate::compat::cpp_try!(sequence::copy(
                &body.operands
                    [phi.extra_first as usize..(phi.extra_first + phi.extra_count) as usize],
            ));
            crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(copy)));
            crate::compat::cpp_try!(vector::push(
                &mut pairs,
                mapped(phi_incoming(body, &phi, p), &renamed),
            ));
            let first = {
                let hoisted = append_operands(body, &pairs, pairs.len() as u32);
                crate::compat::cpp_try!(hoisted)
            };
            body.instructions[i as usize].extra_first = first;
            body.instructions[i as usize].extra_count = pairs.len() as u32;
            i = body.instructions[i as usize].next;
        }
        let last = body.blocks[q as usize].last;
        redirect_successors(body, last, p, copy);
        remove_phi_incoming(body, p, q);
        crate::compat::cpp_try!(map_instruction_blocks(body, &mut self.c.block_of));
        self.c.invalidate_block_of();
        increment(&mut self.c.stats.branches_folded);
        Ok(copy)
    }
    pub(super) fn copy_thread(
        &mut self,
        s: BlockId,
        tail: InstId,
        redirects: &mut [(BlockId, BlockId)],
    ) -> Result<bool, BadAlloc> {
        self.edits = self.edits.wrapping_add(1);
        if self.demoted == kDemotedBlocks {
            return Ok(false);
        }
        let body = &mut *self.c.body;
        let cfg = &self.c.cfg;
        for &p in cfg.pred.row_slice(s) {
            if p == s
                || cfg.flags[p as usize] & BF_HANDLER != 0
                || (cfg.reachable(p) && cfg.dominates(s, p))
            {
                return Ok(false);
            }
        }
        let entry = cfg.rpo[0];
        let mut i = body.blocks[s as usize].first;
        let mut prev = kNoId;
        while i != kNoId && i != tail {
            let next = body.instructions[i as usize].next;
            let inst = body.instructions[i as usize];
            if inst.op == Opcode::Addr
                && (inst.ops[0].is(ValueKind::Slot) || inst.ops[0].is(ValueKind::Symbol))
            {
                unlink_after(body, s, prev, i);
                // An exception can reach a handler before the entry terminator.
                // A noreturn call can even make that entire suffix disappear.
                let at = if cfg.flags[entry as usize] & BF_EH != 0 {
                    kNoId
                } else {
                    previous_in_block(body, entry, body.blocks[entry as usize].last)
                };
                insert_after(body, entry, at, i);
            } else {
                prev = i;
            }
            i = next;
        }
        crate::compat::cpp_try!(map_instruction_blocks(body, &mut self.c.block_of));
        self.c.invalidate_block_of();
        let body = &mut *self.c.body;
        let cfg = &self.c.cfg;
        let mut defined = Vec::new();
        i = body.blocks[s as usize].first;
        while i != kNoId && i != tail {
            if body.instructions[i as usize].result != kNoId {
                crate::compat::cpp_try!(vector::push(&mut defined, i));
            }
            i = body.instructions[i as usize].next;
        }
        let mut uses = Vec::new();
        let scan_ok =
            crate::compat::cpp_try!(Self::scan_thread_uses(body, cfg, s, &defined, &mut uses));
        if !scan_ok {
            return Ok(false);
        }
        self.demoted += 1;
        let (edge, _) =
            crate::compat::cpp_try!(Self::split_incoming_edges(body, cfg, s, redirects));
        crate::compat::cpp_try!(Self::demote_thread_definitions(
            body, s, &defined, &uses, &edge
        ));
        let skip = if body.instructions[tail as usize].op == Opcode::Compare {
            tail
        } else {
            kNoId
        };
        for &(p, target) in redirects.iter() {
            let copy = crate::compat::cpp_try!(append_block(body, BlockKind::Thread));
            let mut layout = Vec::new();
            for &b in &body.layout {
                crate::compat::cpp_try!(vector::push(&mut layout, b));
                if b == p {
                    crate::compat::cpp_try!(vector::push(&mut layout, copy));
                }
            }
            mem::swap(&mut body.layout, &mut layout);
            let mut renamed = Vec::<(TempId, TempId)>::new();
            let mapped = |v: Value, renamed: &[(TempId, TempId)]| {
                for &(t, n) in renamed {
                    if v.is(ValueKind::Temp) && v.index == t {
                        return Value::temp(n);
                    }
                }
                v
            };
            let mut at = kNoId;
            i = body.blocks[s as usize].first;
            while i != kNoId {
                let mut inst = body.instructions[i as usize];
                if inst.op == Opcode::Branch || inst.op == Opcode::Jump {
                    break;
                }
                if i == skip {
                    i = body.instructions[i as usize].next;
                    continue;
                }
                for v in &mut inst.ops {
                    *v = mapped(*v, &renamed);
                }
                let mut extra = Vec::new();
                for k in 0..inst.extra_count {
                    crate::compat::cpp_try!(vector::push(
                        &mut extra,
                        mapped(body.operands[(inst.extra_first + k) as usize], &renamed),
                    ));
                }
                inst.extra_first = if extra.is_empty() {
                    0
                } else {
                    {
                        let hoisted = append_operands(body, &extra, inst.extra_count);
                        crate::compat::cpp_try!(hoisted)
                    }
                };
                inst.next = kNoId;
                let old = inst.result;
                let id = crate::compat::cpp_try!(append_copy(
                    body,
                    ArgumentFactsSource::SameBody,
                    i,
                    &inst
                ));
                if old != kNoId {
                    let t = body.temps[old as usize].r#type;
                    let fresh = crate::compat::cpp_try!(append_temp(body, t, id));
                    body.instructions[id as usize].result = fresh;
                    crate::compat::cpp_try!(vector::push(&mut renamed, (old, fresh)));
                }
                insert_after(body, copy, at, id);
                at = id;
                i = body.instructions[i as usize].next;
            }
            let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
            jump.ops[0] = Value::block(target);
            let id = crate::compat::cpp_try!(append_instruction(&mut *body, jump));
            insert_after(body, copy, at, id);
            i = body.blocks[target as usize].first;
            while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
                let phi = body.instructions[i as usize];
                let mut pairs = crate::compat::cpp_try!(sequence::copy(
                    &body.operands
                        [phi.extra_first as usize..(phi.extra_first + phi.extra_count) as usize],
                ));
                crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(copy)));
                crate::compat::cpp_try!(vector::push(
                    &mut pairs,
                    mapped(phi_incoming(body, &phi, s), &renamed),
                ));
                let first = {
                    let hoisted = append_operands(body, &pairs, pairs.len() as u32);
                    crate::compat::cpp_try!(hoisted)
                };
                body.instructions[i as usize].extra_first = first;
                body.instructions[i as usize].extra_count = pairs.len() as u32;
                i = body.instructions[i as usize].next;
            }
            let last = body.blocks[p as usize].last;
            redirect_successors(body, last, s, copy);
            increment(&mut self.c.stats.branches_folded);
        }
        self.c.invalidate_cfg();
        crate::compat::cpp_try!(self.c.ensure_cfg());
        Ok(true)
    }

    fn demote_thread_definitions(
        body: &mut FunctionBody,
        s: BlockId,
        defined: &[InstId],
        uses: &[ThreadUse],
        edge: &[(BlockId, BlockId)],
    ) -> Result<(), BadAlloc> {
        for &d in defined {
            let value = body.instructions[d as usize];
            let t = body.temps[value.result as usize].r#type;
            let slot = body.slots.len() as SlotId;
            crate::compat::cpp_try!(vector::push(
                &mut body.slots,
                Slot {
                    name: 0,
                    kind: SlotKind::Demote,
                    reserved: 0,
                    index: 0,
                    r#type: t,
                },
            ));
            if value.op == Opcode::Phi {
                let mut k = 0;
                while k + 1 < value.extra_count {
                    let from = body.operands[(value.extra_first + k) as usize].index;
                    let mut at = from;
                    for e in edge {
                        if e.0 == from {
                            at = e.1;
                        }
                    }
                    let mut store = make_instruction(Opcode::Store, t);
                    store.ops[0] = body.operands[(value.extra_first + k + 1) as usize];
                    store.ops[1] = Value::slot(slot);
                    store.location = value.location;
                    let before = previous_in_block(body, at, body.blocks[at as usize].last);
                    let id = crate::compat::cpp_try!(append_instruction(&mut *body, store));
                    insert_after(body, at, before, id);
                    k += 2;
                }
            } else {
                let mut store = make_instruction(Opcode::Store, t);
                store.ops[0] = Value::temp(value.result);
                store.ops[1] = Value::slot(slot);
                store.location = value.location;
                let id = crate::compat::cpp_try!(append_instruction(&mut *body, store));
                insert_after(body, s, d, id);
            }
            for u in uses {
                if u.def != d {
                    continue;
                }
                let mut load = make_instruction(Opcode::Load, t);
                load.ops[0] = Value::slot(slot);
                load.location = value.location;
                let id = crate::compat::cpp_try!(append_instruction(&mut *body, load));
                let result = crate::compat::cpp_try!(append_temp(body, t, id));
                body.instructions[id as usize].result = result;
                let before = if u.phi {
                    body.blocks[u.block as usize].last
                } else {
                    u.inst
                };
                let at = previous_in_block(body, u.block, before);
                insert_after(body, u.block, at, id);
                if u.position < 3 {
                    body.instructions[u.inst as usize].ops[u.position as usize] =
                        Value::temp(body.instructions[id as usize].result);
                } else {
                    let first = body.instructions[u.inst as usize].extra_first;
                    body.operands[(first + u.position - 3) as usize] =
                        Value::temp(body.instructions[id as usize].result);
                }
            }
            if value.op == Opcode::Phi {
                let at = previous_in_block(body, s, d);
                unlink_after(body, s, at, d);
            }
        }

        Ok(())
    }

    fn split_incoming_edges(
        body: &mut FunctionBody,
        cfg: &Cfg,
        s: BlockId,
        redirects: &mut [(BlockId, BlockId)],
    ) -> Result<(Vec<(BlockId, BlockId)>, bool), BadAlloc> {
        let mut edge = Vec::<(BlockId, BlockId)>::new();
        let mut split = false;
        for k in cfg.pred.offsets()[s as usize]..cfg.pred.offsets()[(s + 1) as usize] {
            let p = cfg.pred.targets()[k as usize];
            let mut seen = false;
            for e in &edge {
                seen = seen || e.0 == p;
            }
            if seen {
                continue;
            }
            let mut at = p;
            if cfg.succ_count(p) != 1 {
                split = true;
                at = crate::compat::cpp_try!(append_block(body, BlockKind::Split,));
                let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
                jump.ops[0] = Value::block(s);
                let id = crate::compat::cpp_try!(append_instruction(&mut *body, jump));
                insert_after(body, at, kNoId, id);
                let mut layout = Vec::new();
                for &b in &body.layout {
                    crate::compat::cpp_try!(vector::push(&mut layout, b));
                    if b == p {
                        crate::compat::cpp_try!(vector::push(&mut layout, at));
                    }
                }
                mem::swap(&mut body.layout, &mut layout);
                let last = body.blocks[p as usize].last;
                redirect_successors(body, last, s, at);
                for r in redirects.iter_mut() {
                    if r.0 == p {
                        r.0 = at;
                    }
                }
            }
            crate::compat::cpp_try!(vector::push(&mut edge, (p, at)));
        }

        Ok((edge, split))
    }

    fn scan_thread_uses(
        body: &FunctionBody,
        cfg: &Cfg,
        s: BlockId,
        defined: &[InstId],
        uses: &mut Vec<ThreadUse>,
    ) -> Result<bool, BadAlloc> {
        let scan_ok = crate::compat::cpp_try!(IndexSpace::with3(
            cfg.block_count as usize,
            body.instructions.len(),
            body.temps.len(),
            |blks, insts, tmps| -> Result<bool, BadAlloc> {
                let blocks = blks.slice(&body.blocks);
                let instructions = insts.slice(&body.instructions);
                let temps = tmps.slice(&body.temps);
                let flags = blks.slice(&cfg.flags);
                let operands = body.operands.as_slice();
                let of_s = |v: Value| -> InstId {
                    if !v.is(ValueKind::Temp) {
                        return kNoId;
                    }
                    let Some(vt) = tmps.get(v.index) else {
                        return kNoId;
                    };
                    let def = temps[vt].def;
                    if def != kNoId && defined.contains(&def) {
                        def
                    } else {
                        kNoId
                    }
                };
                if let Some(s_idx) = blks.get(s) {
                    let mut i = blocks[s_idx].first;
                    while let Some(idx) = insts.next_link(i) {
                        let phi = &instructions[idx];
                        if phi.op != Opcode::Phi {
                            break;
                        }
                        let start = phi.extra_first as usize;
                        let end = start + (phi.extra_count & !1) as usize;
                        if let Some(extra) = operands.get(start..end) {
                            for pair in extra.as_chunks::<2>().0 {
                                if of_s(pair[1]) != kNoId {
                                    return Ok(false);
                                }
                            }
                        }
                        i = phi.next;
                    }
                }
                let mut ok = true;
                if !defined.is_empty() {
                    for &b_raw in &body.layout {
                        let Some(b_idx) = blks.get(b_raw) else {
                            continue;
                        };
                        let b_handler = flags[b_idx] & BF_HANDLER != 0;
                        let mut i = blocks[b_idx].first;
                        while ok && let Some(idx) = insts.next_link(i) {
                            let inst = &instructions[idx];
                            for (at, &v) in inst.ops.iter().enumerate() {
                                let def = of_s(v);
                                if def != kNoId {
                                    if b_handler {
                                        ok = false;
                                    }
                                    crate::compat::cpp_try!(vector::push(
                                        uses,
                                        ThreadUse {
                                            inst: idx.raw(),
                                            block: b_raw,
                                            position: at as u32,
                                            phi: false,
                                            def,
                                        },
                                    ));
                                }
                            }
                            if inst.extra_count != 0 {
                                let start = inst.extra_first as usize;
                                let end = start + inst.extra_count as usize;
                                if let Some(extra) = operands.get(start..end) {
                                    if inst.op == Opcode::Phi {
                                        for (pair_idx, pair) in
                                            extra.as_chunks::<2>().0.iter().enumerate()
                                        {
                                            let def = of_s(pair[1]);
                                            if def != kNoId {
                                                let from = pair[0].index;
                                                if b_raw == s
                                                    || blks.get(from).is_some_and(|fi| {
                                                        flags[fi] & BF_HANDLER != 0
                                                    })
                                                {
                                                    ok = false;
                                                }
                                                crate::compat::cpp_try!(vector::push(
                                                    uses,
                                                    ThreadUse {
                                                        inst: idx.raw(),
                                                        block: from,
                                                        position: 4u32
                                                            .wrapping_add((pair_idx * 2) as u32),
                                                        phi: true,
                                                        def,
                                                    },
                                                ));
                                            }
                                        }
                                    } else {
                                        for (k, &v) in extra.iter().enumerate() {
                                            let def = of_s(v);
                                            if def != kNoId {
                                                if b_handler {
                                                    ok = false;
                                                }
                                                crate::compat::cpp_try!(vector::push(
                                                    uses,
                                                    ThreadUse {
                                                        inst: idx.raw(),
                                                        block: b_raw,
                                                        position: 3u32.wrapping_add(k as u32),
                                                        phi: false,
                                                        def,
                                                    },
                                                ));
                                            }
                                        }
                                    }
                                }
                            }
                            i = inst.next;
                        }
                    }
                }
                Ok(ok)
            },
        ));

        Ok(scan_ok)
    }

    pub(super) fn demote_phis(
        &mut self,
        s: BlockId,
        redirects: &mut [(BlockId, BlockId)],
        private_arm: bool,
    ) -> Result<bool, BadAlloc> {
        self.edits = self.edits.wrapping_add(1);
        if self.demoted == kDemotedBlocks {
            return Ok(false);
        }
        // At -O3 a phi of the block may be what a successor's phi takes
        // from it: bypass() reloads the slot for the edge it adds.
        let join_inputs = private_arm || self.c.level >= 3;
        let body = &mut *self.c.body;
        let cfg = &self.c.cfg;
        for &p in cfg.pred.row_slice(s) {
            if p == s || cfg.flags[p as usize] & BF_HANDLER != 0 {
                return Ok(false);
            }
        }
        let mut phi_count = 0u32;
        let mut pi = body.blocks[s as usize].first;
        while pi != kNoId && body.instructions[pi as usize].op == Opcode::Phi {
            phi_count += 1;
            pi = body.instructions[pi as usize].next;
        }
        let mut computing = cfg.pred_count(s) == 2 && phi_count <= 2;
        let head = cfg.idom[s as usize];
        if computing {
            for &p in cfg.pred.row_slice(s) {
                if cfg.succ_count(p) == 2 {
                    computing = p == head;
                    if !computing {
                        break;
                    }
                    continue;
                }
                let p_preds = cfg.pred.row_slice(p);
                computing = p_preds.len() == 1 && p_preds[0] == head;
                let mut count = 0;
                let mut i = body.blocks[p as usize].first;
                while i != body.blocks[p as usize].last && computing {
                    let inst = body.instructions[i as usize];
                    let divides = inst.op == Opcode::Binary
                        && (inst.sub == BinaryOp::Div.0
                            || inst.sub == BinaryOp::Mod.0
                            || inst.sub == BinaryOp::UDiv.0
                            || inst.sub == BinaryOp::UMod.0);
                    count += 1;
                    computing = count <= 2
                        && !divides
                        && (inst.op == Opcode::Copy
                            || inst.op == Opcode::Index
                            || inst.op == Opcode::Addr
                            || inst.op == Opcode::Unary
                            || inst.op == Opcode::Compare
                            || inst.op == Opcode::Select
                            || inst.op == Opcode::Binary
                            || inst.op == Opcode::Convert);
                    i = inst.next;
                }
                if !computing {
                    break;
                }
            }
        }
        if computing {
            return Ok(false);
        }
        let mut phis = Vec::new();
        let mut i = body.blocks[s as usize].first;
        while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
            // A direct input to a successor phi is still read on the join
            // edge. Only values read beyond that edge need SSA repair when
            // redirecting to a private arm without phis.
            if !private_arm || self.read_past[body.instructions[i as usize].result as usize] != 0 {
                vector::push(&mut phis, i)?;
            }
            i = body.instructions[i as usize].next;
        }
        let mut uses = Vec::new();
        let scan_ok = crate::compat::cpp_try!(Self::scan_phi_uses(
            body,
            cfg,
            s,
            &phis,
            &mut uses,
            join_inputs
        ));
        if !scan_ok {
            return Ok(false);
        }
        self.demoted += 1;
        let (edge, split) =
            crate::compat::cpp_try!(Self::split_incoming_edges(body, cfg, s, redirects));
        for &i in &phis {
            let phi = body.instructions[i as usize];
            let slot = body.slots.len() as SlotId;
            crate::compat::cpp_try!(vector::push(
                &mut body.slots,
                Slot {
                    name: 0,
                    kind: SlotKind::Phi,
                    reserved: 0,
                    index: 0,
                    r#type: phi.r#type,
                },
            ));
            let mut k = 0;
            while k + 1 < phi.extra_count {
                let from = body.operands[(phi.extra_first + k) as usize].index;
                let mut at = from;
                for e in &edge {
                    if e.0 == from {
                        at = e.1;
                    }
                }
                let mut store = make_instruction(Opcode::Store, phi.r#type);
                store.ops[0] = body.operands[(phi.extra_first + k + 1) as usize];
                store.ops[1] = Value::slot(slot);
                store.location = phi.location;
                let id = crate::compat::cpp_try!(append_instruction(&mut *body, store));
                let before = previous_in_block(body, at, body.blocks[at as usize].last);
                insert_after(body, at, before, id);
                k += 2;
            }
            for u in &uses {
                let user = body.instructions[u.inst as usize];
                let operand = if u.position < 3 {
                    user.ops[u.position as usize]
                } else {
                    body.operands[(user.extra_first + u.position - 3) as usize]
                };
                if operand != Value::temp(phi.result) {
                    continue;
                }
                let mut load = make_instruction(Opcode::Load, phi.r#type);
                load.ops[0] = Value::slot(slot);
                load.location = phi.location;
                let id = crate::compat::cpp_try!(append_instruction(&mut *body, load));
                let result = crate::compat::cpp_try!(append_temp(body, phi.r#type, id));
                body.instructions[id as usize].result = result;
                let before = if u.phi {
                    body.blocks[u.block as usize].last
                } else {
                    u.inst
                };
                let at = previous_in_block(body, u.block, before);
                insert_after(body, u.block, at, id);
                if u.position < 3 {
                    body.instructions[u.inst as usize].ops[u.position as usize] =
                        Value::temp(body.instructions[id as usize].result);
                } else {
                    let first = body.instructions[u.inst as usize].extra_first;
                    body.operands[(first + u.position - 3) as usize] =
                        Value::temp(body.instructions[id as usize].result);
                }
            }
            let prev = if private_arm {
                previous_in_block(body, s, i)
            } else {
                kNoId
            };
            unlink_after(body, s, prev, i);
        }
        if split {
            self.c.invalidate_cfg();
        }
        Ok(true)
    }

    fn scan_phi_uses(
        body: &FunctionBody,
        cfg: &Cfg,
        s: BlockId,
        phis: &[InstId],
        uses: &mut Vec<PhiUse>,
        join_inputs: bool,
    ) -> Result<bool, BadAlloc> {
        let scan_ok = crate::compat::cpp_try!(IndexSpace::with3(
            cfg.block_count as usize,
            body.instructions.len(),
            body.temps.len(),
            |blks, insts, tmps| -> Result<bool, BadAlloc> {
                let blocks = blks.slice(&body.blocks);
                let instructions = insts.slice(&body.instructions);
                let temps = tmps.slice(&body.temps);
                let flags = blks.slice(&cfg.flags);
                let operands = body.operands.as_slice();
                let of_s = |v: Value| -> bool {
                    if !v.is(ValueKind::Temp) {
                        return false;
                    }
                    let Some(vt) = tmps.get(v.index) else {
                        return false;
                    };
                    let def = temps[vt].def;
                    def != kNoId && phis.contains(&def)
                };
                for &phi_id in phis {
                    if let Some(idx) = insts.next_link(phi_id) {
                        let phi = &instructions[idx];
                        let start = phi.extra_first as usize;
                        let end = start + (phi.extra_count & !1) as usize;
                        if let Some(extra) = operands.get(start..end) {
                            for pair in extra.as_chunks::<2>().0 {
                                if of_s(pair[1]) {
                                    return Ok(false);
                                }
                            }
                        }
                    }
                }
                if !phis.is_empty() {
                    for &b_raw in &body.layout {
                        let Some(b_idx) = blks.get(b_raw) else {
                            continue;
                        };
                        let b_handler = flags[b_idx] & BF_HANDLER != 0;
                        let mut i = blocks[b_idx].first;
                        while let Some(idx) = insts.next_link(i) {
                            let inst = &instructions[idx];
                            let mut ok = true;
                            for (at, &v) in inst.ops.iter().enumerate() {
                                if of_s(v) {
                                    if (b_raw == s && inst.op == Opcode::Phi) || b_handler {
                                        ok = false;
                                    }
                                    crate::compat::cpp_try!(vector::push(
                                        uses,
                                        PhiUse {
                                            inst: idx.raw(),
                                            block: b_raw,
                                            position: at as u32,
                                            phi: false,
                                        },
                                    ));
                                }
                            }
                            if inst.extra_count != 0 {
                                let start = inst.extra_first as usize;
                                let end = start + inst.extra_count as usize;
                                if let Some(extra) = operands.get(start..end) {
                                    if inst.op == Opcode::Phi {
                                        for (pair_idx, pair) in
                                            extra.as_chunks::<2>().0.iter().enumerate()
                                        {
                                            if of_s(pair[1]) {
                                                let from = pair[0].index;
                                                // When bypassing to a phi-free arm, this
                                                // edge still leaves the original join;
                                                // otherwise the bypass reloads the slot.
                                                if (from == s && !join_inputs)
                                                    || b_raw == s
                                                    || blks.get(from).is_some_and(|fi| {
                                                        flags[fi] & BF_HANDLER != 0
                                                    })
                                                {
                                                    ok = false;
                                                }
                                                crate::compat::cpp_try!(vector::push(
                                                    uses,
                                                    PhiUse {
                                                        inst: idx.raw(),
                                                        block: from,
                                                        position: 4u32
                                                            .wrapping_add((pair_idx * 2) as u32),
                                                        phi: true,
                                                    },
                                                ));
                                            }
                                        }
                                    } else {
                                        for (k, &v) in extra.iter().enumerate() {
                                            if of_s(v) {
                                                if b_handler {
                                                    ok = false;
                                                }
                                                crate::compat::cpp_try!(vector::push(
                                                    uses,
                                                    PhiUse {
                                                        inst: idx.raw(),
                                                        block: b_raw,
                                                        position: 3u32.wrapping_add(k as u32),
                                                        phi: false,
                                                    },
                                                ));
                                            }
                                        }
                                    }
                                }
                            }
                            if !ok {
                                return Ok(false);
                            }
                            i = inst.next;
                        }
                    }
                }
                Ok(true)
            },
        ));

        Ok(scan_ok)
    }
}
