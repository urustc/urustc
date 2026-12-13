use super::*;
pub(super) fn allocation_order<'rng, 'tmp>(
    (program, body, cfg): (&Program, &FunctionBody, &mut Cfg),
    (aliases, aliases_raw): (&[u32], Option<DenseSlice<'tmp, '_, u32>>),
    block_weights: &mut Vec<u64>,
    (tmps, rngs): (IndexSpace<'tmp>, IndexSpace<'rng>),
    (temps, ranges_d, segments): (
        DenseSlice<'tmp, '_, Temp>,
        DenseSlice<'rng, '_, LiveRange>,
        &Segments,
    ),
    (calls, webs, slots): (&[u32], &mut PhiWebs, u32),
    (level, general_registers, assignable, weight): (u32, u32, u32, &mut Vec<u64>),
) -> Result<Vec<ValidIdx<'rng>>, BadAlloc> {
    let mut order = Vec::<ValidIdx<'rng>>::new();
    let mut priority = Vec::new();
    let ranges = ranges_d.as_slice();
    let simd_pressure =
        register_pressure(tmps, temps, (ranges, segments), calls, slots, 8, Bank::Simd)?;
    let general_pressure = register_pressure(
        tmps,
        temps,
        (ranges, segments),
        calls,
        slots,
        general_registers as i32,
        Bank::General,
    )?;
    if simd_pressure != RegisterPressure::Fits || general_pressure != RegisterPressure::Fits {
        *weight = spill_weights(program, body, cfg, aliases, block_weights)?;
        let weight_d = tmps.slice(weight.as_slice());
        if let Some(zero) = rngs.get(0) {
            vector::assign(&mut order, rngs.len(), zero)?;
        }
        let mut order_d = rngs.slice_mut(&mut order);
        vector::reserve(&mut priority, ranges.len())?;
        for i in rngs.iter() {
            order_d[i] = i;
            let range = &ranges_d[i];
            let (w, is_simd) = match tmps.get(range.id) {
                Some(id) => (
                    weight_d[id],
                    is_simd_kind(temps[id].r#type.kind(), range.vector_address),
                ),
                None => (0, false),
            };
            let value = if simd_pressure == RegisterPressure::Saturated {
                simd_spill_priority(is_simd, range, segments, w)
            } else {
                w as f64
            };
            vector::push(&mut priority, value)?;
        }
        {
            let priority_d = rngs.slice(&priority);
            sort_order_by_priority(order_d.as_mut_slice(), priority_d);
        }
        if general_pressure == RegisterPressure::Saturated {
            let mut priority_mut = rngs.slice_mut(&mut priority);
            if raise_crowded_short_ranges(
                body,
                aliases_raw,
                (tmps, temps),
                (ranges_d, segments),
                (calls, slots),
                (assignable as i32, general_registers as i32),
                (order_d.as_slice(), &mut priority_mut),
            )? {
                sort_order_by_priority(order_d.as_mut_slice(), priority_mut.as_ref());
            }
        }
        if level >= 2 && !calls.is_empty() && !webs.empty() {
            let priority_d = rngs.slice(&priority);
            prioritize_call_webs(
                rngs,
                tmps,
                temps,
                (ranges_d, segments),
                calls,
                webs,
                (Some(priority_d), order_d.as_mut_slice()),
            )?;
        }
        if level >= 3 && !segments.is_empty() && !webs.empty() {
            let (carried, phis) = find_loop_carried_phis(body, cfg, tmps, aliases_raw)?;
            if !carried.is_empty() {
                partition_loop_webs(
                    tmps,
                    ranges_d,
                    tmps.slice(&carried),
                    phis,
                    weight.as_slice(),
                    order_d.as_mut_slice(),
                );
            }
        }
    } else if level >= 3 && !segments.is_empty() && !webs.empty() {
        let mut order_d = {
            let (carried, phis) = find_loop_carried_phis(body, cfg, tmps, aliases_raw)?;
            if carried.is_empty() {
                None
            } else {
                if let Some(zero) = rngs.get(0) {
                    vector::assign(&mut order, rngs.len(), zero)?;
                }
                let mut d = rngs.slice_mut(&mut order);
                for i in rngs.iter() {
                    d[i] = i;
                }
                partition_loop_webs(
                    tmps,
                    ranges_d,
                    tmps.slice(&carried),
                    phis,
                    weight.as_slice(),
                    d.as_mut_slice(),
                );
                Some(d)
            }
        };
        if let Some(order_d) = order_d.as_mut()
            && level >= 2
            && !order_d.is_empty()
            && !calls.is_empty()
            && !webs.empty()
        {
            prioritize_call_webs(
                rngs,
                tmps,
                temps,
                (ranges_d, segments),
                calls,
                webs,
                (None, order_d.as_mut_slice()),
            )?;
        }
    }
    Ok(order)
}
pub(super) fn find_root<'tmp>(
    roots: &mut DenseSliceMut<'tmp, '_, OptIdx<'tmp>>,
    mut t: ValidIdx<'tmp>,
) -> ValidIdx<'tmp> {
    loop {
        let Some(p) = roots[t].get() else {
            return t;
        };
        if p == t {
            return t;
        }
        let Some(gp) = roots[p].get() else {
            return p;
        };
        roots[t] = gp.opt();
        t = gp;
    }
}
impl<'tmp, 'rng> PhiGroups<'tmp, 'rng> {
    pub(super) fn new(
        body: &FunctionBody,
        (tmps, rngs): (IndexSpace<'tmp>, IndexSpace<'rng>),
        temps: DenseSlice<'tmp, '_, Temp>,
        aliases: Option<DenseSlice<'tmp, '_, u32>>,
        (ranges_d, segments): (DenseSlice<'rng, '_, LiveRange>, &Segments),
        copies: &[PhiCopy],
        calls: &[u32],
    ) -> Result<Self, BadAlloc> {
        let mut this = Self::default();
        if copies.is_empty() || segments.is_empty() {
            return Ok(this);
        }
        let count = tmps.len();
        IndexSpace::with3(
            body.blocks.len(),
            body.instructions.len(),
            copies.len(),
            |blks, insts, cps| -> Result<(), BadAlloc> {
                let copies_d = cps.slice(copies);
                let mut range_of_buf = Vec::new();
                let mut range_of = tmps.assign_opt_table(rngs, &mut range_of_buf)?;
                let mut position_buf = Vec::new();
                vector::resize(&mut position_buf, blks.len(), 0u32)?;
                let mut position = blks.slice_mut(&mut position_buf);
                let mut order_buf = Vec::new();
                let mut order = cps.assign_zero_valid_table(cps, &mut order_buf)?;
                for i in rngs.iter() {
                    let range = &ranges_d[i];
                    if range.first != kNoId
                        && let Some(id) = tmps.get(range.id)
                    {
                        range_of[id] = i.opt();
                    }
                }
                for (k, &b) in body.layout.iter().enumerate() {
                    if let Some(b_idx) = blks.get(b) {
                        position[b_idx] = k as u32;
                    }
                }
                for c in cps.iter() {
                    order[c] = c;
                }
                let range_of = range_of.into_shared();
                let position = position.into_shared();
                stable_partition(order.as_mut_slice(), |&c| {
                    let copy = &copies_d[c];
                    match (blks.get(copy.from), blks.get(copy.to)) {
                        (Some(f), Some(t)) => position[f] < position[t],
                        _ => false,
                    }
                });
                vector::assign(&mut this.root_, count, OptIdx::NONE)?;
                let mut roots = tmps.slice_mut(&mut this.root_);
                let mut spans_list_buf = Vec::new();
                let mut target_buf = Vec::new();
                vector::resize(&mut target_buf, cps.len(), 0)?;
                let mut target = cps.slice_mut(&mut target_buf);
                for c in cps.iter() {
                    target[c] = copies_d[c].phi;
                }
                MonotonicVec::scope(&mut spans_list_buf, |spans_list| -> Result<(), BadAlloc> {
                    let mut spans_index_buf = Vec::new();
                    vector::resize(&mut spans_index_buf, count, OptIdx::NONE)?;
                    let mut spans = Spans {
                        list: spans_list,
                        index: tmps.slice_mut(&mut spans_index_buf),
                        range_of,
                        segments,
                        ranges: ranges_d,
                    };
                    Self::split_inputs(
                        &mut this.split_,
                        body,
                        aliases,
                        (tmps, temps),
                        (blks, insts),
                        (cps, copies_d),
                        (position, &mut spans, &mut target),
                    )?;
                    let target = target.into_shared();
                    for &c in order.as_slice() {
                        let (Some(e0), Some(e1)) =
                            (tmps.get(copies_d[c].source), tmps.get(target[c]))
                        else {
                            continue;
                        };
                        let mut ends = [e0, e1];
                        if range_of[ends[0]].is_none() || range_of[ends[1]].is_none() {
                            continue;
                        }
                        for end in &mut ends {
                            if roots[*end].is_none() {
                                roots[*end] = end.opt();
                                spans.get(*end)?;
                            }
                            *end = find_root(&mut roots, *end);
                        }
                        if ends[0] == ends[1] || spans.overlap(ends[0], ends[1])? {
                            continue;
                        }
                        let keep = ends[0].min(ends[1]);
                        let gone = ends[0].max(ends[1]);
                        let (Some(kept_at), Some(lost_at)) =
                            (spans.index[keep].get(), spans.index[gone].get())
                        else {
                            continue;
                        };
                        let mut kept: &[(u32, u32)] = &spans.list[kept_at];
                        let mut lost: &[(u32, u32)] = &spans.list[lost_at];
                        let mut joined = Vec::new();
                        vector::reserve(&mut joined, kept.len() + lost.len())?;
                        while let ([k_head, k_rest @ ..], [l_head, l_rest @ ..]) = (kept, lost) {
                            if *l_head < *k_head {
                                vector::push(&mut joined, *l_head)?;
                                lost = l_rest;
                            } else {
                                vector::push(&mut joined, *k_head)?;
                                kept = k_rest;
                            }
                        }
                        vector::insert_copy(&mut joined, kept)?;
                        vector::insert_copy(&mut joined, lost)?;
                        spans.list[kept_at] = joined;
                        spans.list[lost_at] = Vec::new();
                        roots[gone] = keep.opt();
                    }
                    Ok(())
                })?;
                vector::assign(&mut this.first_, count + 1, 0)?;
                let total = if let Some((head, tail)) = this.first_.split_first_mut() {
                    {
                        let mut counts = tmps.slice_mut(tail);
                        for t in tmps.iter() {
                            if roots[t].is_some() {
                                let root = find_root(&mut roots, t);
                                roots[t] = root.opt();
                                counts[root] += 1;
                            }
                        }
                    }
                    let mut prefix = *head;
                    for slot in tail.iter_mut() {
                        *slot += prefix;
                        prefix = *slot;
                    }
                    prefix as usize
                } else {
                    0
                };
                if let Some(zero_rng) = rngs.get(0) {
                    vector::resize(&mut this.members_, total, zero_rng)?;
                }
                vector::assign(&mut this.crosses_, count, 0)?;
                let mut fill_buf = Vec::new();
                vector::assign_copy(&mut fill_buf, tmps.slice(&this.first_).as_slice())?;
                let mut fill = tmps.slice_mut(&mut fill_buf);
                let mut crosses = tmps.slice_mut(&mut this.crosses_);
                let roots = roots.into_shared();
                let members = this.members_.as_mut_slice();
                for t in tmps.iter() {
                    if let Some(root) = roots[t].get()
                        && let Some(r_idx) = range_of[t].get()
                    {
                        let pos = fill[root];
                        fill[root] = pos + 1;
                        if let Some(slot) = members.get_mut(pos as usize) {
                            *slot = r_idx;
                        }
                        let mut hit = false;
                        for_each_interval(&ranges_d[r_idx], segments, |a, b| {
                            let call = calls.partition_point(|&call| call < a);
                            hit |= calls.get(call).is_some_and(|&c| c < b);
                        });
                        crosses[root] |= u8::from(hit);
                    }
                }
                Ok(())
            },
        )?;
        Ok(this)
    }
    pub(super) fn empty(&self) -> bool {
        self.root_.is_empty()
    }
    pub(super) fn overlap(mut a: &Segments, mut b: &Segments) -> bool {
        while let ([a_head, a_rest @ ..], [b_head, b_rest @ ..]) = (a, b) {
            if a_head.0 <= b_head.1 && b_head.0 <= a_head.1 {
                return true;
            }
            if a_head.1 < b_head.1 {
                a = a_rest;
            } else {
                b = b_rest;
            }
        }
        false
    }
    pub(super) fn split_inputs<'sp, 'blk, 'inst, 'cp, 'a>(
        split_out: &mut Vec<u8>,
        body: &FunctionBody,
        aliases: Option<DenseSlice<'tmp, '_, u32>>,
        (tmps, temps): (IndexSpace<'tmp>, DenseSlice<'tmp, '_, Temp>),
        (blks, insts): (IndexSpace<'blk>, IndexSpace<'inst>),
        (cps, copies): (IndexSpace<'cp>, DenseSlice<'cp, '_, PhiCopy>),
        (position, spans, target): (
            DenseSlice<'blk, '_, u32>,
            &mut Spans<'sp, 'tmp, 'rng, 'a>,
            &mut DenseSliceMut<'cp, '_, u32>,
        ),
    ) -> Result<(), BadAlloc> {
        let range_of = spans.range_of;
        let blocks = blks.slice(&body.blocks);
        let instructions = insts.slice(&body.instructions);
        let copies_raw = copies.as_slice();
        let mut first_copy = Vec::<OptIdx<'cp>>::new();
        let mut inputs_of = |phi: ValidIdx<'tmp>| -> Result<(usize, usize), BadAlloc> {
            if first_copy.len() != tmps.len() {
                vector::assign(&mut first_copy, tmps.len(), OptIdx::NONE)?;
                let mut fc = tmps.slice_mut(&mut first_copy);
                for c in cps.iter().rev() {
                    if let Some(p) = tmps.get(copies[c].phi) {
                        fc[p] = c.opt();
                    }
                }
            }
            let fc = tmps.slice(&first_copy);
            let Some(start_idx) = fc[phi].get() else {
                return Ok((0, 0));
            };
            let start = start_idx.usize();
            let phi_raw = phi.raw();
            let mut end = start;
            if let Some(tail) = copies_raw.get(start..) {
                for copy in tail {
                    if copy.phi != phi_raw {
                        break;
                    }
                    end += 1;
                }
            }
            Ok((start, end))
        };
        let needs_block = |block: ValidIdx<'blk>| -> u32 {
            let blk = &blocks[block];
            let Some(end) = insts.next_link(blk.last) else {
                return 0;
            };
            if instructions[end].op != Opcode::Jump {
                return 1;
            }
            let mut cur = insts.next_link(blk.first);
            while let Some(idx) = cur {
                if idx == end {
                    return 2;
                }
                let inst = &instructions[idx];
                if inst.op != Opcode::Phi {
                    return 0;
                }
                cur = insts.next_link(inst.next);
            }
            2
        };
        let back = |copy: &PhiCopy| match (blks.get(copy.from), blks.get(copy.to)) {
            (Some(f), Some(t)) => position[f] >= position[t],
            _ => false,
        };
        let others_join = |header: ValidIdx<'blk>,
                           split: ValidIdx<'tmp>,
                           spans: &mut Spans<'sp, 'tmp, 'rng, 'a>|
         -> Result<bool, BadAlloc> {
            let mut cur = insts.next_link(blocks[header].first);
            while let Some(idx) = cur {
                let phi = &instructions[idx];
                if phi.op != Opcode::Phi {
                    break;
                }
                cur = insts.next_link(phi.next);
                let Some(res) = tmps.get(phi.result) else {
                    return Ok(false);
                };
                if res == split {
                    continue;
                }
                if range_of[res].is_none() {
                    return Ok(false);
                }
                let first = phi.extra_first as usize;
                let end = first + phi.extra_count as usize;
                if let Some(ops) = body.operands.get(first..end) {
                    for pair in ops.as_chunks::<2>().0 {
                        let v = pair[1];
                        if !v.is(ValueKind::Temp) {
                            return Ok(false);
                        }
                        let Some(vid) = tmps.get(v.index) else {
                            return Ok(false);
                        };
                        let t = alias_of(tmps, aliases, vid);
                        if t != res && (range_of[t].is_none() || spans.overlap(res, t)?) {
                            return Ok(false);
                        }
                    }
                }
            }
            Ok(true)
        };
        let mut seen_buf = Vec::new();
        let mut seen = tmps.bounded_vec(&mut seen_buf);
        let mut last = 0;
        while let Some(first_copy_item) = copies_raw.get(last) {
            let first = last;
            let phi_raw = first_copy_item.phi;
            let mut group_len = 0usize;
            if let Some(tail) = copies_raw.get(first..) {
                for c in tail {
                    if c.phi != phi_raw {
                        break;
                    }
                    group_len += 1;
                }
            }
            last = first + group_len;
            let Some(group) = copies_raw.get(first..last) else {
                break;
            };
            let Some(phi) = tmps.get(phi_raw) else {
                continue;
            };
            let ty = temps[phi].r#type;
            if range_of[phi].is_none() || ty.is_float() || ty.is_vector() {
                continue;
            }
            let (mut forward, mut valid) = (false, true);
            let mut block = 0u32;
            for copy in group {
                let Some(src) = tmps.get(copy.source) else {
                    valid = false;
                    break;
                };
                valid = range_of[src].is_some() && src != phi;
                let is_back = back(copy);
                forward |= !is_back;
                if is_back && let Some(from_idx) = blks.get(copy.from) {
                    block = block.wrapping_add(needs_block(from_idx));
                }
                if !valid {
                    break;
                }
            }
            if !valid || !forward || block < 2 {
                continue;
            }
            forward = false;
            let mut joined = OptIdx::NONE;
            seen.clear();
            for copy in group {
                if !valid {
                    break;
                }
                let Some(source) = tmps.get(copy.source) else {
                    valid = false;
                    break;
                };
                if seen.as_slice().contains(&source) {
                    continue;
                }
                seen.push(source)?;
                let is_back = back(copy);
                forward |= !is_back;
                if !is_back {
                    continue;
                }
                if joined.is_none() {
                    joined = source.opt();
                }
                if spans.overlap(phi, source)? {
                    continue;
                }
                let (m, end) = inputs_of(source)?;
                valid = m < end;
                if valid && let Some(inputs) = copies_raw.get(m..end) {
                    for input in inputs {
                        let Some(input_src) = tmps.get(input.source) else {
                            valid = false;
                            break;
                        };
                        if input.to != copy.from
                            || input_src == phi
                            || range_of[input_src].is_none()
                            || !spans.overlap(phi, input_src)?
                        {
                            valid = false;
                            break;
                        }
                    }
                }
            }
            if valid {
                let seen_slice = seen.as_slice();
                'pairs: for (a_idx, &va) in seen_slice.iter().enumerate() {
                    if let Some(rest) = seen_slice.get(a_idx + 1..) {
                        for &vb in rest {
                            if spans.overlap(va, vb)? {
                                valid = false;
                                break 'pairs;
                            }
                        }
                    }
                }
            }
            let Some(joined) = joined.get() else {
                continue;
            };
            let Some(header_idx) = blks.get(first_copy_item.to) else {
                continue;
            };
            if !valid || !forward || !others_join(header_idx, phi, spans)? {
                continue;
            }
            if split_out.len() != tmps.len() {
                vector::assign(split_out, tmps.len(), 0)?;
            }
            tmps.slice_mut(split_out)[phi] = 1;
            if let Some(slice) = target.as_mut_slice().get_mut(first..last) {
                slice.fill(joined.raw());
            }
        }
        Ok(())
    }
}
impl<'a> RegisterBank<'a> {
    pub(super) fn new(segments: &'a Segments, slots: u32, caller: u32) -> Self {
        Self {
            segments_: segments,
            slots_: slots,
            caller_: caller,
            until_: [0; 32],
            busy_: 0,
            hint_to_: [0; 32],
            hint_from_: [u32::MAX; 32],
            tree_: PressureTree::default(),
            hints_: PressureTree::default(),
            initialized_: false,
            hinted_: false,
            queried_: std::ptr::null(),
        }
    }
    pub(super) fn live_at(&self, slot: u32) -> u32 {
        if self.initialized_ {
            self.tree_.regs(slot, slot)
        } else {
            0
        }
    }
    pub(super) fn busy(&self, a: u32, b: u32) -> u32 {
        if self.initialized_ {
            self.tree_.regs(a, b)
        } else {
            u32::MAX
        }
    }
    pub(super) fn take(&mut self, a: u32, b: u32, reg: u32) {
        // This bank reads only interference masks. The tree clips the upper
        // endpoint of the update. Start positions beyond the tree cover nothing.
        if (a as usize) < self.tree_.size_ {
            self.tree_.add_regs(a, b, 1u32 << reg);
        }
    }
    #[cold]
    #[inline(never)]
    pub(super) fn init_tree(&mut self) -> Result<(), BadAlloc> {
        let mut base = Vec::new();
        vector::resize(&mut base, self.slots_ as usize, 0)?;
        self.tree_.build(&base)?;
        self.initialized_ = true;
        Ok(())
    }
    #[cold]
    #[inline(never)]
    pub(super) fn init_hints(&mut self) -> Result<(), BadAlloc> {
        self.hints_.build_regs(self.slots_ as usize)?;
        self.hinted_ = true;
        Ok(())
    }
    pub(super) fn hint(&mut self, range: &LiveRange, reg: u32) -> Result<(), BadAlloc> {
        if self.segments_.is_empty() {
            return Ok(());
        }
        if !self.hinted_ {
            self.init_hints()?;
        }
        for_each_interval(range, self.segments_, |a, b| {
            self.hints_.add_regs(a, b, 1u32 << reg);
            let slot = (reg & 31) as usize;
            self.hint_from_[slot] = self.hint_from_[slot].min(a);
            self.hint_to_[slot] = self.hint_to_[slot].max(b);
        });
        Ok(())
    }
    pub(super) fn assign(
        &mut self,
        range: &LiveRange,
        mut allowed: u32,
        preferred: u32,
        alternate: u32,
        partners: u32,
    ) -> Result<u32, BadAlloc> {
        if allowed == 0 {
            return Ok(kNoId);
        }
        if self.segments_.is_empty() {
            let mut regs = allowed;
            while regs != 0 {
                let reg = regs.trailing_zeros();
                if self.until_[(reg & 31) as usize] > range.first {
                    allowed &= !(1u32 << reg);
                }
                regs &= regs - 1;
            }
        } else {
            if !std::ptr::eq(range, self.queried_) {
                if !self.initialized_ {
                    self.init_tree()?;
                }
                self.busy_ = 0;
                for_each_interval(range, self.segments_, |a, b| {
                    self.busy_ |= self.tree_.regs(a, b);
                });
                self.queried_ = std::ptr::from_ref(range);
            }
            allowed &= !self.busy_;
        }
        if allowed == 0 {
            return Ok(kNoId);
        }
        let reg = if preferred != kNoId && allowed & (1u32 << preferred) != 0 {
            preferred
        } else if alternate != kNoId && allowed & (1u32 << alternate) != 0 {
            alternate
        } else if allowed & partners != 0 {
            (allowed & partners).trailing_zeros()
        } else {
            self.unhinted(range, allowed, partners)
        };
        if self.segments_.is_empty() {
            self.until_[(reg & 31) as usize] = range.last.wrapping_add(1);
        } else {
            for_each_interval(range, self.segments_, |a, b| {
                self.take(a, b, reg);
            });
        }
        self.queried_ = std::ptr::null();
        Ok(reg)
    }
    pub(super) fn unhinted(&self, range: &LiveRange, allowed: u32, partners: u32) -> u32 {
        let lowest = allowed.trailing_zeros();
        if !self.hinted_ {
            return lowest;
        }
        let mut open = allowed
            & if (1u32 << lowest) & self.caller_ != 0 {
                self.caller_
            } else {
                !self.caller_
            };
        let (mut from, mut to, mut near) = (u32::MAX, 0, 0);
        for_each_interval(range, self.segments_, |a, b| {
            from = from.min(a);
            to = to.max(b);
        });
        let mut regs = open & !partners;
        while regs != 0 {
            let reg = regs.trailing_zeros();
            let slot = (reg & 31) as usize;
            if self.hint_from_[slot] <= to && self.hint_to_[slot] >= from {
                near |= 1u32 << reg;
            }
            regs &= regs - 1;
        }
        if near != 0 {
            for_each_interval(range, self.segments_, |a, b| {
                open &= !(self.hints_.regs(a, b) & !partners & near);
            });
        }
        if open != 0 {
            open.trailing_zeros()
        } else {
            lowest
        }
    }
}
pub(super) fn loop_entry(cfg: &Cfg, forest: &LoopForest, which: u32) -> BlockId {
    let Some(l) = forest.loops.get(which as usize) else {
        return kNoId;
    };
    if l.preheader != kNoId {
        return l.preheader;
    }
    let mut entry = kNoId;
    for &pred in cfg.pred.row_slice(l.header) {
        let mut inside = forest
            .innermost
            .get(pred as usize)
            .copied()
            .unwrap_or(kNoId);
        while inside != kNoId && inside != which {
            inside = forest
                .loops
                .get(inside as usize)
                .map_or(kNoId, |lp| lp.parent);
        }
        if inside == which {
            continue;
        }
        if entry != kNoId && entry != pred {
            return kNoId;
        }
        entry = pred;
    }
    entry
}
pub(super) fn held_over<'b>(
    blks: IndexSpace<'b>,
    bank: &RegisterBank<'_>,
    l: &Loop,
    entry: ValidIdx<'b>,
    first: DenseSlice<'b, '_, u32>,
    last: DenseSlice<'b, '_, u32>,
) -> u32 {
    let mut regs = bank.busy(first[entry], last[entry]);
    for &member in &l.blocks {
        if let Some(m) = blks.get(member) {
            regs |= bank.busy(first[m], last[m]);
        }
    }
    regs
}
pub(super) fn take_over<'b>(
    blks: IndexSpace<'b>,
    bank: &mut RegisterBank<'_>,
    l: &Loop,
    entry: ValidIdx<'b>,
    reg: u32,
    first: DenseSlice<'b, '_, u32>,
    last: DenseSlice<'b, '_, u32>,
) {
    bank.take(first[entry], last[entry], reg);
    for &member in &l.blocks {
        if let Some(m) = blks.get(member) {
            bank.take(first[m], last[m], reg);
        }
    }
}
pub(super) fn hold_division_constants(
    body: &FunctionBody,
    cfg: &mut Cfg,
    bank: &mut RegisterBank<'_>,
    caller: u32,
    saved: u32,
    held: &mut Vec<HeldConstant>,
    divisions: &mut Vec<(InstId, u32)>,
) -> Result<(), BadAlloc> {
    let mut forest = LoopForest::default();
    let mut first = Vec::new();
    let mut last = Vec::new();
    let mut busy = Vec::new();
    let mut holder = Vec::new();
    let mut entries = Vec::new();
    let instructions = InstructionWindow::new(body);
    IndexSpace::with(body.blocks.len(), |blks| -> Result<(), BadAlloc> {
        let blocks = blks.slice(&body.blocks);
        for &b_raw in &body.layout {
            let Some(b) = blks.get(b_raw) else {
                continue;
            };
            let mut i = blocks[b].first;
            while let Some(inst) = instructions.link(i) {
                let id = i;
                i = inst.next;
                let Some((multiplier, divisor)) = division_constants(inst, body) else {
                    continue;
                };
                let values = [multiplier, divisor];
                if first.is_empty() {
                    if cfg.dom_in.len() != cfg.block_count as usize {
                        complete_cfg(cfg)?;
                    }
                    find_loops(body, cfg, &mut forest)?;
                    block_positions(body, &mut first, &mut last)?;
                    vector::assign(&mut busy, forest.loops.len(), 0)?;
                    vector::assign(&mut entries, forest.loops.len(), kNoId - 1)?;
                }
                let which = forest.innermost.get(b.usize()).copied().unwrap_or(kNoId);
                if which == kNoId {
                    continue;
                }
                let first_d = blks.slice(&first);
                let last_d = blks.slice(&last);
                let which = which as usize;
                let (Some(l), Some(entry_slot), Some(busy_slot)) = (
                    forest.loops.get(which),
                    entries.get_mut(which),
                    busy.get_mut(which),
                ) else {
                    continue;
                };
                if *entry_slot == kNoId - 1 {
                    let entry = loop_entry(cfg, &forest, which as u32);
                    let Some(entry_idx) = blks.get(entry).filter(|&idx| last_d[idx] != 0) else {
                        *entry_slot = kNoId;
                        continue;
                    };
                    *entry_slot = entry;
                    let mut calls = false;
                    let mut calling = |member| {
                        let mut k = blocks[member].first;
                        while let Some(inst) = instructions.link(k) {
                            calls |= inst.op == Opcode::Call;
                            k = inst.next;
                        }
                    };
                    calling(entry_idx);
                    for &member in &l.blocks {
                        if let Some(m) = blks.get(member) {
                            calling(m);
                        }
                    }
                    *busy_slot = !(saved | if calls { 0 } else { caller })
                        | held_over(blks, bank, l, entry_idx, first_d, last_d);
                }
                let entry = *entry_slot;
                let Some(entry_idx) = blks.get(entry) else {
                    continue;
                };
                let mut regs = 0;
                for (k, &value) in values.iter().enumerate() {
                    let mut reg = 255;
                    if value != 0 {
                        for (&h_loop, item) in holder.iter().zip(held.iter()) {
                            if h_loop == which && item.value == value {
                                reg = item.reg;
                                break;
                            }
                        }
                        if reg == 255 {
                            *busy_slot |= held_over(blks, bank, l, entry_idx, first_d, last_d);
                            if !*busy_slot != 0 {
                                reg = (!*busy_slot).trailing_zeros();
                                *busy_slot |= 1u32 << reg;
                                take_over(blks, bank, l, entry_idx, reg, first_d, last_d);
                                vector::push(
                                    held,
                                    HeldConstant {
                                        block: entry,
                                        reg,
                                        value,
                                    },
                                )?;
                                vector::push(&mut holder, which)?;
                            }
                        }
                    }
                    regs |= reg << (8 * k);
                }
                if regs != 0xffff {
                    vector::push(divisions, (id, regs))?;
                }
            }
        }
        Ok(())
    })?;
    sort(divisions, |a, b| a < b);
    Ok(())
}
impl<'tmp, 'rng> ActiveGroups<'tmp, 'rng, '_> {
    #[inline(always)]
    pub(super) fn start(&mut self, index: ValidIdx<'rng>) {
        self.assigned[index] = 1;
    }
    pub(super) fn choose(
        &mut self,
        tmps: IndexSpace<'tmp>,
        bank: &mut RegisterBank<'_>,
        (range, id): (&LiveRange, ValidIdx<'tmp>),
        allowed: u32,
        (first_choice, mut preferred, mut alternate): (
            impl FnOnce(&mut Self, ValidIdx<'tmp>) -> Result<u32, BadAlloc>,
            u32,
            u32,
        ),
        (across_call, parameter): (bool, bool),
    ) -> Result<u32, BadAlloc> {
        let group = self.root[id];
        let group_reg = match group.get() {
            Some(g) => self.regs[g],
            None => kNoId,
        };
        if self.split.is_some_and(|s| s[id] != 0) {
            alternate = kNoId;
            preferred = alternate;
        }
        let mut partners = 0;
        if group_reg != kNoId {
            let apart = preferred != kNoId
                && preferred != group_reg
                && tmps
                    .next_link(range.affinity)
                    .is_some_and(|aff| self.root[aff] == group);
            if apart {
                partners = 1u32 << group_reg;
            } else {
                partners = if preferred < 32 { 1u32 << preferred } else { 0 };
                preferred = group_reg;
            }
        }
        let mut reg = kNoId;
        if let Some(g) = group.get()
            && group_reg == kNoId
            && !across_call
            && !parameter
            && self.crosses[g] != 0
        {
            reg = bank.assign(
                range,
                first_choice(self, g)?,
                preferred,
                alternate,
                partners,
            )?;
        }
        if reg == kNoId {
            reg = bank.assign(range, allowed, preferred, alternate, partners)?;
        }
        if reg != kNoId
            && let Some(g) = group.get()
            && group_reg == kNoId
        {
            self.regs[g] = reg;
            let start = self.first_start[g] as usize;
            let end = self.first_end[g] as usize;
            if let Some(members) = self.members.get(start..end) {
                for &index in members {
                    if self.assigned[index] == 0 {
                        bank.hint(&self.ranges[index], reg)?;
                    }
                }
            }
        }
        Ok(reg)
    }
    pub(super) fn choose_simd(
        &mut self,
        tmps: IndexSpace<'tmp>,
        bank: &mut RegisterBank<'_>,
        range: &LiveRange,
        id: ValidIdx<'tmp>,
        allowed: u32,
        (mut preferred, mut alternate): (u32, u32),
    ) -> Result<u32, BadAlloc> {
        if self.simd_regs.len() != tmps.len() {
            vector::assign(self.simd_regs, tmps.len(), kNoId)?;
        }
        let mut simd_regs = tmps.slice_mut(self.simd_regs);
        let group = self.root[id];
        let group_reg = match group.get() {
            Some(g) => simd_regs[g],
            None => kNoId,
        };
        if self.split.is_some_and(|s| s[id] != 0) {
            alternate = kNoId;
            preferred = alternate;
        }
        let mut partners = 0;
        if group_reg != kNoId {
            let apart = preferred != kNoId
                && preferred != group_reg
                && tmps
                    .next_link(range.affinity)
                    .is_some_and(|aff| self.root[aff] == group);
            if apart {
                partners = 1u32 << group_reg;
            } else {
                partners = if preferred < 32 { 1u32 << preferred } else { 0 };
                preferred = group_reg;
            }
        }
        let reg = bank.assign(range, allowed, preferred, alternate, partners)?;
        if reg != kNoId
            && let Some(g) = group.get()
            && group_reg == kNoId
        {
            simd_regs[g] = reg;
            let start = self.first_start[g] as usize;
            let end = self.first_end[g] as usize;
            if let Some(members) = self.members.get(start..end) {
                for &index in members {
                    if self.assigned[index] == 0 {
                        bank.hint(&self.ranges[index], reg)?;
                    }
                }
            }
        }
        Ok(reg)
    }
    pub(super) fn rare_calls_only(
        &mut self,
        tmps: IndexSpace<'tmp>,
        root: ValidIdx<'tmp>,
        segments: &Segments,
        calls: &[u32],
        mut rare: impl FnMut(&LiveRange) -> bool,
    ) -> Result<bool, BadAlloc> {
        if self.rare.len() != tmps.len() {
            vector::assign(self.rare, tmps.len(), 0)?;
        }
        let mut rare_d = tmps.slice_mut(self.rare);
        if rare_d[root] == 0 {
            let mut only = true;
            let start = self.first_start[root] as usize;
            let end = self.first_end[root] as usize;
            if let Some(members) = self.members.get(start..end) {
                for &index in members {
                    let range = &self.ranges[index];
                    let mut crosses = false;
                    for_each_interval(range, segments, |a, b| {
                        let call = calls.partition_point(|&call| call < a);
                        crosses |= calls.get(call).is_some_and(|&c| c < b);
                    });
                    only = only && (!crosses || rare(range));
                }
            }
            rare_d[root] = if only { 1 } else { 2 };
        }
        Ok(rare_d[root] == 1)
    }
    pub(super) fn member_within(
        &mut self,
        tmps: IndexSpace<'tmp>,
        root: ValidIdx<'tmp>,
        segments: &Segments,
        spans: &[u32],
    ) -> Result<bool, BadAlloc> {
        if spans.is_empty() {
            return Ok(false);
        }
        if self.within.len() != tmps.len() {
            vector::assign(self.within, tmps.len(), 0)?;
        }
        let mut within_d = tmps.slice_mut(self.within);
        if within_d[root] == 0 {
            let mut live = false;
            let start = self.first_start[root] as usize;
            let end = self.first_end[root] as usize;
            if let Some(members) = self.members.get(start..end) {
                for &index in members {
                    live = live || live_within(&self.ranges[index], segments, spans);
                }
            }
            within_d[root] = if live { 1 } else { 2 };
        }
        Ok(within_d[root] == 1)
    }
}
pub(super) fn reserve_frame(
    frame: &mut u32,
    mut size: u64,
    mut alignment: u32,
) -> Result<u32, Error> {
    if size > u64::from(u32::MAX) {
        return Err(AArch64Error::new(&ByteString::from_bytes(
            b"unsupported AArch64 frame alignment or size",
        )?)?
        .into());
    }
    if alignment > 16 {
        size += u64::from(alignment - 16);
        alignment = 16;
    }
    let start = (u64::from(*frame) + u64::from(alignment)).wrapping_sub(1)
        & !u64::from(alignment.wrapping_sub(1));
    if start.wrapping_add(size) > i32::MAX as u64 {
        return Err(AArch64Error::new(&ByteString::from_bytes(
            b"AArch64 stack frame exceeds 2 GiB",
        )?)?
        .into());
    }
    *frame = start.wrapping_add(size) as u32;
    Ok(start as u32)
}
pub(super) fn protect_simd_at_calls(
    simd_call_spills: &mut Vec<u32>,
    call_layouts: &mut [CallLayout],
    frame: &mut u32,
    reg: u32,
    mut calls: u64,
) -> Result<(), Error> {
    if simd_call_spills.is_empty() {
        vector::resize(simd_call_spills, 32, kNoId)?;
    }
    if let Some(slot) = simd_call_spills.get_mut(reg as usize)
        && *slot == kNoId
    {
        *slot = reserve_frame(frame, 8, 8)?;
    }
    while calls != 0 {
        if let Some(layout) = call_layouts.get_mut(calls.trailing_zeros() as usize) {
            layout.saved_simd |= 1u32 << reg;
        }
        calls &= calls - 1;
    }
    Ok(())
}
pub(super) fn cold_crossings(
    call_layouts: &[CallLayout],
    block_weights: &[u64],
    range: &LiveRange,
    segments: &Segments,
    calls: &[u32],
    budget: u64,
) -> u64 {
    let (mut crossed, mut cost) = (0u64, 0u64);
    for_each_interval(range, segments, |a, b| {
        let mut k = calls.partition_point(|&call| call < a);
        if let (Some(call_tail), Some(layout_tail)) = (calls.get(k..), call_layouts.get(k..)) {
            for (&call, layout) in call_tail.iter().zip(layout_tail) {
                if call >= b {
                    break;
                }
                crossed |= 1u64 << k;
                if let Some(&w) = block_weights.get(layout.block as usize) {
                    cost = cost.wrapping_add(w);
                }
                k += 1;
            }
        }
    });
    if cost <= budget { crossed } else { 0 }
}
pub(super) fn mark_spill_home(spill_homes: &mut Vec<u8>, offset: u32) -> Result<u32, BadAlloc> {
    let word = (offset / 8) as usize;
    if spill_homes.len() <= word {
        vector::resize(spill_homes, word + 1, 0)?;
    }
    if let Some(slot) = spill_homes.get_mut(word) {
        *slot = 1;
    }
    Ok(offset)
}
pub(super) fn rematerialize_frame_address<'tmp>(
    body: &FunctionBody,
    tmps: IndexSpace<'tmp>,
    uses: DenseSlice<'tmp, '_, u32>,
    result_slot: u32,
    remat_slots: &mut Vec<u32>,
    temps: DenseSlice<'tmp, '_, Temp>,
    id: ValidIdx<'tmp>,
) -> Result<bool, BadAlloc> {
    if uses[id] > 2 {
        return Ok(false);
    }
    let Some(def) = body.instructions.get(temps[id].def as usize) else {
        return Ok(false);
    };
    if def.op != Opcode::Addr || !def.ops[0].is(ValueKind::Slot) {
        return Ok(false);
    }
    let slot = def.ops[0].index;
    if slot == result_slot
        || body
            .slots
            .get(slot as usize)
            .is_none_or(|s| data_alignment(s.r#type) > 16)
    {
        return Ok(false);
    }
    if remat_slots.len() != tmps.len() {
        vector::resize(remat_slots, tmps.len(), kNoId)?;
    }
    tmps.slice_mut(remat_slots)[id] = slot;
    Ok(true)
}
impl Selector<'_> {
    pub(super) fn call_registers<'tmp>(
        &self,
        tmps: IndexSpace<'tmp>,
        aliases: Option<DenseSlice<'tmp, '_, u32>>,
    ) -> Result<Vec<CallRegisters>, BadAlloc> {
        let mut masks = Vec::new();
        if self.calls_.is_empty() {
            return Ok(masks);
        }
        vector::resize(
            &mut masks,
            tmps.len(),
            CallRegisters {
                allowed: 0xff,
                preferred: 8,
            },
        )?;
        IndexSpace::with(self.calls_.len(), |calls_sp| {
            let mut masks_d = tmps.slice_mut(&mut masks);
            let calls_d = calls_sp.slice(&self.calls_);
            for (&index, inst) in self.call_indices_.iter().zip(&self.body_.instructions) {
                let Some(call_idx) = calls_sp.next_link(index) else {
                    continue;
                };
                let layout = &calls_d[call_idx];
                if inst.ops[0].is(ValueKind::Temp)
                    && let Some(op0) = tmps.get(inst.ops[0].index)
                {
                    masks_d[alias_of(tmps, aliases, op0)].allowed = 0;
                }
                let arg_count = layout.args.len();
                if arg_count == 0 {
                    continue;
                }
                let extra_first = inst.extra_first as usize;
                let Some(srcs) = self
                    .body_
                    .operands
                    .get(extra_first..extra_first + arg_count)
                else {
                    continue;
                };
                for ((&src, arg), &ty) in srcs.iter().zip(&layout.args).zip(&layout.types) {
                    if !src.is(ValueKind::Temp) {
                        continue;
                    }
                    let Some(src_idx) = tmps.get(src.index) else {
                        continue;
                    };
                    let simd = ty.is_float() || ty.kind() == TypeKind::V128;
                    let matches = !arg.indirect
                        && arg.pieces == 1
                        && arg.first < 8
                        && arg.bank == if simd { Bank::Simd } else { Bank::General }
                        && (!memory_value(ty) || ty.kind() == TypeKind::V128);
                    let choice = &mut masks_d[alias_of(tmps, aliases, src_idx)];
                    if !layout.parallel {
                        choice.allowed &= if matches { 1u8 << arg.first } else { 0 };
                    }
                    if matches && choice.preferred == 8 {
                        choice.preferred = arg.first as u8;
                    }
                }
            }
        });
        Ok(masks)
    }
    pub(super) fn parameter_homes(&mut self, cfg: &mut Cfg) -> Result<(), BadAlloc> {
        let Some(&entry) = self.body_.layout.first() else {
            return Ok(());
        };
        if !self.body_.code_labels.is_empty() || self.slots_.is_empty() {
            return Ok(());
        }
        let Some(entry_blk) = self.body_.blocks.get(entry as usize) else {
            return Ok(());
        };
        let mut previous = kNoId;
        let mut i = entry_blk.first;
        while let Some(inst) = self.body_.instructions.get(i as usize) {
            if inst.op != Opcode::Addr {
                let slot = parameter_copy_slot(self.body_, inst, &self.uses_);
                if slot == kNoId {
                    break;
                }
                let id = inst.ops[0].index as usize;
                let Some(temp) = self.body_.temps.get(id) else {
                    break;
                };
                let ty = temp.r#type;
                let Some(&offset) = self.slots_.get(slot as usize) else {
                    break;
                };
                if slot == self.result_slot_
                    || self
                        .body_
                        .slots
                        .get(slot as usize)
                        .is_none_or(|s| s.r#type != ty)
                    || data_alignment(ty) > 16
                    || self.slots_.iter().filter(|&&other| other == offset).count() != 1
                    || self
                        .homes_
                        .iter()
                        .take(self.body_.parameter_count as usize)
                        .any(|&h| h == offset)
                {
                    break;
                }
                if self.entry_elided_.is_empty()
                    && (self.body_.layout.len() != 1
                        || self
                            .body_
                            .instructions
                            .get(entry_blk.last as usize)
                            .is_none_or(|t| t.op != Opcode::Return))
                {
                    if cfg.pred.offsets().is_empty() {
                        build_cfg_light_with_no_eh(self.program_, self.body_, cfg, true)?;
                    }
                    if cfg.pred_count(entry) != 0 {
                        break;
                    }
                }
                if let Some(h) = self.homes_.get_mut(id) {
                    *h = offset;
                }
                let dst = inst.ops[1];
                if self
                    .body_
                    .instructions
                    .get(previous as usize)
                    .is_some_and(|p| p.op == Opcode::Addr)
                    && dst.is(ValueKind::Temp)
                    && self
                        .body_
                        .temps
                        .get(dst.index as usize)
                        .is_some_and(|t| t.def == previous)
                    && self.uses_.get(dst.index as usize) == Some(&1)
                {
                    vector::push(&mut self.entry_elided_, previous)?;
                }
                vector::push(&mut self.entry_elided_, i)?;
            }
            previous = i;
            i = inst.next;
        }
        Ok(())
    }
    pub(super) fn call_result_homes(&mut self) -> Result<(), Error> {
        if self.calls_.is_empty() || self.body_.slots.is_empty() {
            return Ok(());
        }
        let mut escaped = Vec::new();
        let instructions = InstructionWindow::new(self.body_);
        for &block in &self.body_.layout {
            let Some(blk) = self.body_.blocks.get(block as usize) else {
                continue;
            };
            let mut i = blk.first;
            while let Some(call) = instructions.link(i) {
                i = call.next;
                let slot = call_result_copy_slot(self.body_, call, &self.uses_);
                if slot != kNoId
                    && self.out_.exceptions.get().is_some()
                    && self.site(call) != 0
                    && may_unwind(self.program_, call)
                {
                    continue;
                }
                if slot == kNoId
                    || self
                        .body_
                        .slots
                        .get(slot as usize)
                        .is_none_or(|s| s.r#type != call.r#type)
                {
                    continue;
                }
                let Some(boundary) = self.program_.call_signature(call) else {
                    continue;
                };
                let shape = boundary.boundary.result_shape;
                let returned = classify(call.r#type, shape)?;
                let simd = self.level_ != 0
                    && returned.bank == Bank::Simd
                    && storage_bytes(call.r#type)
                        == u64::from(returned.pieces * returned.piece_bytes);
                if !returned.indirect && !simd {
                    continue;
                }
                if !simd
                    || instructions
                        .link(call.next)
                        .is_none_or(|next| next.op != Opcode::CopyObject)
                {
                    if escaped.is_empty() {
                        escaped = escaped_slots(self.body_, true)?;
                    }
                    if escaped.get(slot as usize).copied().unwrap_or(0) != 0 {
                        continue;
                    }
                }
                if self.call_result_slots_.is_empty() {
                    vector::resize(&mut self.call_result_slots_, self.body_.temps.len(), kNoId)?;
                }
                if let Some(res_slot) = self.call_result_slots_.get_mut(call.result as usize) {
                    *res_slot = slot;
                }
            }
        }
        Ok(())
    }
}
