use super::super::eh_regions_cpp::{EhStacks, collect_eh_stacks, step_eh_stack};
use super::super::function_ir_h::*;
use super::super::lowir_instruction_h::*;
use super::super::lowir_program_h::*;
use super::super::lowir_types_h::*;
use super::super::passes_h::{FunctionContext, PassFunction};
use crate::compat::{BadAlloc, vector};

const kMaxSharedSlots: usize = 1024;
const kBitsetBudget: usize = 1 << 18;
const kMaxDataflowSweeps: usize = 32;
const kMixedRoot: u32 = u32::MAX - 1;
const kMaxByteMaskSize: u64 = 256;

struct EhInfo {
    stacks: EhStacks,
    handler_preds_first: Vec<u32>,
    handler_preds: Vec<u32>,
    block_has_throws: Vec<u8>,
}

#[derive(Clone, Copy)]
struct ThrowEvent {
    event: u32,
    first: u32,
    count: u16,
}

fn collect_eh_info(
    context: &FunctionContext,
    block_to_idx: &[u32],
) -> Result<Option<EhInfo>, BadAlloc> {
    let body = &*context.body;
    let Some(stacks) = collect_eh_stacks(context.program(), body, &context.cfg)? else {
        return Ok(None);
    };
    let num_blocks = body.layout.len();
    let mut block_has_throws = Vec::new();
    vector::assign(&mut block_has_throws, num_blocks, 0u8)?;
    let mut edges: Vec<(u32, u32)> = Vec::new();
    for &(from_b, to_b) in &stacks.handler_edges {
        let fi = block_to_idx[from_b as usize];
        let ti = block_to_idx[to_b as usize];
        if fi == kNoId || ti == kNoId {
            return Ok(None);
        }
        block_has_throws[fi as usize] = 1;
        vector::push(&mut edges, (fi, ti))?;
    }
    edges.sort_unstable_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    edges.dedup();
    let mut handler_preds_first = Vec::new();
    let mut handler_preds = Vec::new();
    vector::assign(&mut handler_preds_first, num_blocks + 1, 0u32)?;
    vector::reserve(&mut handler_preds, edges.len())?;
    for &(_from, to) in &edges {
        handler_preds_first[to as usize + 1] += 1;
    }
    for hi in 0..num_blocks {
        handler_preds_first[hi + 1] += handler_preds_first[hi];
    }
    for &(from, _to) in &edges {
        vector::push(&mut handler_preds, from)?;
    }
    Ok(Some(EhInfo {
        stacks,
        handler_preds_first,
        handler_preds,
        block_has_throws,
    }))
}

fn next_stamp(stamp: &mut u32, touched_stamp: &mut [u32]) {
    *stamp = stamp.wrapping_add(1);
    if *stamp == 0 {
        touched_stamp.fill(0);
        *stamp = 1;
    }
}

impl SlotEvents {
    fn handlers_at(&self, event: u32) -> &[u32] {
        if self.throws.is_empty() {
            return &[];
        }
        let Ok(at) = self.throws.binary_search_by_key(&event, |t| t.event) else {
            return &[];
        };
        let t = self.throws[at];
        &self.throw_handlers[t.first as usize..t.first as usize + t.count as usize]
    }
}

fn add_handler_liveness(live: &mut [u64], live_in: &[u64], handlers: &[u32]) {
    let words = live.len();
    for &hi in handlers {
        let hbase = hi as usize * words;
        for w in 0..words {
            live[w] |= live_in[hbase + w];
        }
    }
}

// Transfer over the normal edge. A call that initializes a result on success
// may throw before writing any of it. Join the handler's live set afterwards.
#[inline]
fn step_slot_liveness(
    cands: &[Candidate],
    need_kill: &[[u64; 4]],
    slice: &[Access],
    live: &mut [u64],
    killed_since_use: &mut [[u64; 4]],
    touched_stamp: &mut [u32],
    stamp: u32,
) {
    for &acc in slice {
        if let AccessKind::Write { off: wo, bytes } = acc.kind {
            let c = acc.cand as usize;
            let also_read = slice
                .iter()
                .any(|a| a.cand == acc.cand && !matches!(a.kind, AccessKind::Write { .. }));
            if also_read {
                continue;
            }
            if touched_stamp[c] != stamp {
                touched_stamp[c] = stamp;
                killed_since_use[c] = [0u64; 4];
            }
            if cands[c].bytes <= kMaxByteMaskSize {
                if wo >= 0 {
                    mask_or(
                        &mut killed_since_use[c],
                        byte_mask(wo as u64, bytes, cands[c].bytes),
                    );
                    let nk = need_kill[c];
                    if mask_nonzero(nk) && mask_covers(killed_since_use[c], nk) {
                        clear_bit(live, c);
                    }
                }
            } else if wo == 0 && bytes >= cands[c].bytes {
                clear_bit(live, c);
            }
        }
    }
    for &acc in slice {
        if matches!(acc.kind, AccessKind::Read | AccessKind::MutCall) {
            let c = acc.cand as usize;
            touched_stamp[c] = stamp;
            killed_since_use[c] = [0u64; 4];
            set_bit(live, c);
        }
    }
}

#[derive(Clone, Copy)]
struct Candidate {
    slot: SlotId,
    bytes: u64,
    align: u32,
    is_object: bool,
}

#[derive(Clone, Copy)]
enum AccessKind {
    Read,
    Write { off: i64, bytes: u64 },
    MutCall,
}

#[derive(Clone, Copy)]
struct Access {
    cand: u16,
    kind: AccessKind,
}

#[inline]
fn byte_mask(off: u64, bytes: u64, slot_bytes: u64) -> [u64; 4] {
    let mut mask = [0u64; 4];
    if bytes == 0 || off >= slot_bytes || off >= kMaxByteMaskSize {
        return mask;
    }
    let end = off
        .saturating_add(bytes)
        .min(slot_bytes)
        .min(kMaxByteMaskSize);
    let mut b = off;
    while b < end {
        let word = (b / 64) as usize;
        let bit = b % 64;
        let run = (end - b).min(64 - bit);
        let bits = if run == 64 {
            u64::MAX
        } else {
            ((1u64 << run) - 1) << bit
        };
        mask[word] |= bits;
        b += run;
    }
    mask
}

#[inline]
fn full_mask(slot_bytes: u64) -> [u64; 4] {
    byte_mask(0, slot_bytes, slot_bytes)
}

#[inline]
fn mask_or(dst: &mut [u64; 4], src: [u64; 4]) {
    dst[0] |= src[0];
    dst[1] |= src[1];
    dst[2] |= src[2];
    dst[3] |= src[3];
}

#[inline]
fn mask_nonzero(m: [u64; 4]) -> bool {
    (m[0] | m[1] | m[2] | m[3]) != 0
}

#[inline]
fn mask_covers(have: [u64; 4], need: [u64; 4]) -> bool {
    (have[0] & need[0]) == need[0]
        && (have[1] & need[1]) == need[1]
        && (have[2] & need[2]) == need[2]
        && (have[3] & need[3]) == need[3]
}

#[inline]
fn set_bit(bits: &mut [u64], idx: usize) {
    bits[idx / 64] |= 1u64 << (idx % 64);
}

#[inline]
fn clear_bit(bits: &mut [u64], idx: usize) {
    bits[idx / 64] &= !(1u64 << (idx % 64));
}

#[inline]
fn has_bit(bits: &[u64], idx: usize) -> bool {
    (bits[idx / 64] & (1u64 << (idx % 64))) != 0
}

#[inline]
fn or_and_slice(dst: &mut [u64], a: &[u64], b: &[u64]) {
    for ((d, &x), &y) in dst.iter_mut().zip(a.iter()).zip(b.iter()) {
        *d |= x & y;
    }
}

#[inline]
fn disjoint_slice(a: &[u64], b: &[u64]) -> bool {
    for (&x, &y) in a.iter().zip(b.iter()) {
        if (x & y) != 0 {
            return false;
        }
    }
    true
}

fn merge_root(
    temp: TempId,
    slot: SlotId,
    offset: i64,
    root: &mut [u32],
    off: &mut [i64],
    escaped: &mut [u8],
) -> bool {
    let idx = temp as usize;
    let cur = root[idx];
    if cur == kNoId {
        root[idx] = slot;
        off[idx] = offset;
        true
    } else if cur == slot {
        if off[idx] != offset && off[idx] != -1 {
            off[idx] = -1;
            true
        } else {
            false
        }
    } else {
        escaped[slot as usize] = 1;
        if cur != kMixedRoot {
            escaped[cur as usize] = 1;
        }
        root[idx] = kMixedRoot;
        off[idx] = -1;
        cur != kMixedRoot
    }
}

#[inline]
fn slot_of_val(v: Value, root: &[u32], off: &[i64]) -> Option<(SlotId, i64, bool)> {
    if v.is(ValueKind::Slot) {
        Some((v.index, 0, true))
    } else if v.is(ValueKind::Temp) {
        let r = root[v.index as usize];
        if r != kNoId && r != kMixedRoot {
            Some((r, off[v.index as usize], false))
        } else {
            None
        }
    } else {
        None
    }
}

fn classify_call_access(
    program: &Program,
    body: &FunctionBody,
    inst: &Instruction,
    k: u32,
    off: i64,
) -> AccessKind {
    if let Some(kind) = alias_arg0_builtin(program, inst) {
        return match kind {
            AliasArg0Builtin::Search => AccessKind::Read,
            AliasArg0Builtin::Copy if k == 1 => AccessKind::Read,
            AliasArg0Builtin::Copy | AliasArg0Builtin::Set if k == 0 => {
                if inst.extra_count >= 3 {
                    let len_v = body.operands[inst.extra_first.wrapping_add(2) as usize];
                    if len_v.is(ValueKind::Integer) {
                        let lit = body.literals[len_v.index as usize];
                        if lit.high == 0 {
                            return AccessKind::Write {
                                off,
                                bytes: lit.low,
                            };
                        }
                    }
                }
                AccessKind::MutCall
            }
            _ => AccessKind::MutCall,
        };
    }
    if !matching_direct_call(program, inst) {
        return AccessKind::MutCall;
    }
    let sym_id = inst.ops[0].index;
    if ((sym_id as usize) < program.read_only_functions.len()
        && program.read_only_functions[sym_id as usize] != 0)
        || is_readonly_builtin(program, sym_id)
    {
        return AccessKind::Read;
    }
    if k == 0 && off >= 0 {
        let sret_bytes = exclusive_result_bytes(program, sym_id);
        if sret_bytes > 0 {
            return AccessKind::Write {
                off,
                bytes: sret_bytes,
            };
        }
    }
    if let Some(writes) = bounded_call_writes(program, inst)
        && writes.parameter == k
        && writes.initializes_result
        && off >= 0
    {
        return AccessKind::Write {
            off,
            bytes: writes.bytes,
        };
    }
    AccessKind::MutCall
}

pub static SHARE_NONESCAPING_SLOTS: PassFunction = PassFunction {
    run: share_nonescaping_slots,
};

fn collect_slot_events(
    context: &FunctionContext,
    cands: &[Candidate],
    slot_to_cand: &[u16],
    roots: &SlotRoots,
    block_to_idx: &[u32],
    eh: Option<&EhInfo>,
    words: usize,
) -> Result<SlotEvents, BadAlloc> {
    let SlotRoots { root, off, .. } = roots;
    let cand_count = cands.len();
    let num_blocks = context.body.layout.len();
    // 4. Build compact per-block instruction access events and ever_written/has_mut_call.
    let mut accesses: Vec<Access> = Vec::new();
    let mut moves: Vec<Move> = Vec::new();
    let mut throws: Vec<ThrowEvent> = Vec::new();
    let mut throw_handlers: Vec<u32> = Vec::new();
    let mut event_spans: Vec<(u32, u16)> = Vec::new();
    let mut block_events: Vec<(u32, u32)> = Vec::new();
    vector::reserve(&mut block_events, num_blocks)?;
    let mut ever_written = Vec::new();
    let mut has_mut_call = Vec::new();
    vector::assign(&mut ever_written, cand_count, [0u64; 4])?;
    vector::assign(&mut has_mut_call, cand_count, 0u8)?;
    let mut gen_init = Vec::new();
    vector::assign(&mut gen_init, num_blocks * words, 0u64)?;

    {
        let program = context.program();
        let body = &*context.body;
        for (bi, &b) in body.layout.iter().enumerate() {
            let ev_start = event_spans.len() as u32;
            let gen_slice = &mut gen_init[bi * words..(bi + 1) * words];
            let mut eh_stack = eh.map_or(kNoId, |info| {
                if info.stacks.entry.is_empty() {
                    kNoId
                } else {
                    info.stacks.entry[b as usize]
                }
            });
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                if let Some(info) = eh
                    && eh_stack != kNoId
                {
                    eh_stack = step_eh_stack(&info.stacks.nodes, eh_stack, inst);
                }
                let acc_start = accesses.len() as u32;
                let mut record = |v: Value, kind: AccessKind| -> Result<(), BadAlloc> {
                    let Some((s, _o, _direct)) = slot_of_val(v, root, off) else {
                        return Ok(());
                    };
                    let ci = slot_to_cand[s as usize];
                    if ci == u16::MAX {
                        return Ok(());
                    }
                    let c = ci as usize;
                    set_bit(gen_slice, c);
                    match kind {
                        AccessKind::Read => {}
                        AccessKind::Write { off: wo, bytes } => {
                            if wo < 0 {
                                has_mut_call[c] = 1;
                            } else if cands[c].bytes <= kMaxByteMaskSize {
                                mask_or(
                                    &mut ever_written[c],
                                    byte_mask(wo as u64, bytes, cands[c].bytes),
                                );
                            }
                        }
                        AccessKind::MutCall => {
                            has_mut_call[c] = 1;
                        }
                    }
                    vector::push(&mut accesses, Access { cand: ci, kind })
                };
                match inst.op {
                    Opcode::Load => {
                        record(inst.ops[0], AccessKind::Read)?;
                    }
                    Opcode::Store => {
                        if let Some((_s, o, _d)) = slot_of_val(inst.ops[1], root, off) {
                            record(
                                inst.ops[1],
                                AccessKind::Write {
                                    off: o,
                                    bytes: storage_bytes(inst.r#type),
                                },
                            )?;
                        }
                    }
                    Opcode::CopyObject => {
                        record(inst.ops[0], AccessKind::Read)?;
                        if let Some((_s, o, _d)) = slot_of_val(inst.ops[1], root, off) {
                            record(
                                inst.ops[1],
                                AccessKind::Write {
                                    off: o,
                                    bytes: inst.immediate as u64,
                                },
                            )?;
                        }
                        // A copy from the start of one slot to the start of
                        // another is a move when the source is never read
                        // again: the two can then be one slot.
                        if let Some((from, 0, _)) = slot_of_val(inst.ops[0], root, off)
                            && let Some((to, 0, _)) = slot_of_val(inst.ops[1], root, off)
                            && from != to
                            && slot_to_cand[from as usize] != u16::MAX
                            && slot_to_cand[to as usize] != u16::MAX
                            && accesses.len() as u32 - acc_start == 2
                        {
                            vector::push(
                                &mut moves,
                                Move {
                                    event: event_spans.len() as u32,
                                    copy: i,
                                    from: slot_to_cand[from as usize],
                                    to: slot_to_cand[to as usize],
                                    bytes: inst.immediate as u64,
                                },
                            )?;
                        }
                    }
                    Opcode::ZeroInit => {
                        if let Some((_s, o, _d)) = slot_of_val(inst.ops[0], root, off) {
                            record(
                                inst.ops[0],
                                AccessKind::Write {
                                    off: o,
                                    bytes: inst.immediate as u64,
                                },
                            )?;
                        }
                    }
                    Opcode::Call => {
                        for k in 0..inst.extra_count {
                            let arg = body.operands[inst.extra_first.wrapping_add(k) as usize];
                            if let Some((s, o, false)) = slot_of_val(arg, root, off)
                                && slot_to_cand[s as usize] != u16::MAX
                            {
                                let kind = classify_call_access(program, body, inst, k, o);
                                record(arg, kind)?;
                            }
                        }
                    }
                    _ => {}
                }
                let mut has_throw = false;
                if let Some(info) = eh
                    && eh_stack != kNoId
                    && eh_stack != 0
                    && !is_eh_instruction(inst.op)
                    && may_unwind(program, inst)
                {
                    let h_first = throw_handlers.len() as u32;
                    let mut k = eh_stack;
                    while k != 0 {
                        let node = info.stacks.nodes[k as usize];
                        if !node.inside {
                            let hi = block_to_idx[node.handler as usize];
                            if hi != kNoId {
                                vector::push(&mut throw_handlers, hi)?;
                            }
                        }
                        k = node.parent;
                    }
                    let h_count = (throw_handlers.len() as u32) - h_first;
                    if h_count > 0 {
                        vector::push(
                            &mut throws,
                            ThrowEvent {
                                event: event_spans.len() as u32,
                                first: h_first,
                                count: h_count as u16,
                            },
                        )?;
                        has_throw = true;
                    }
                }
                let acc_len = (accesses.len() as u32) - acc_start;
                if acc_len > 0 || has_throw {
                    vector::push(&mut event_spans, (acc_start, acc_len as u16))?;
                }
                i = inst.next;
            }
            vector::push(&mut block_events, (ev_start, event_spans.len() as u32))?;
        }
    }

    let mut need_kill = Vec::new();
    vector::assign(&mut need_kill, cand_count, [0u64; 4])?;
    for c in 0..cand_count {
        if cands[c].bytes <= kMaxByteMaskSize {
            need_kill[c] = if has_mut_call[c] != 0 {
                full_mask(cands[c].bytes)
            } else {
                ever_written[c]
            };
        }
    }

    Ok(SlotEvents {
        accesses,
        moves,
        throws,
        throw_handlers,
        event_spans,
        block_events,
        need_kill,
        gen_init,
    })
}
fn live_slots(
    context: &FunctionContext,
    cands: &[Candidate],
    events: &SlotEvents,
    block_to_idx: &[u32],
    eh: Option<&EhInfo>,
    words: usize,
) -> Result<LiveSlots, BadAlloc> {
    let SlotEvents {
        accesses,
        event_spans,
        block_events,
        need_kill,
        ..
    } = events;
    let cand_count = cands.len();
    let num_blocks = context.body.layout.len();
    // 7. Precompute per-block (use_b, kill_b) summaries for backward liveness.
    let mut use_b = Vec::new();
    let mut kill_b = Vec::new();
    vector::assign(&mut use_b, num_blocks * words, 0u64)?;
    vector::assign(&mut kill_b, num_blocks * words, 0u64)?;
    let mut killed_any = Vec::new();
    let mut killed_since_use = Vec::new();
    let mut touched_stamp = Vec::new();
    vector::assign(&mut killed_any, cand_count, [0u64; 4])?;
    vector::assign(&mut killed_since_use, cand_count, [0u64; 4])?;
    vector::assign(&mut touched_stamp, cand_count, 0u32)?;
    let mut stamp = 0u32;

    for (bi, &(ev_start, ev_end)) in block_events.iter().enumerate() {
        if ev_start == ev_end || eh.is_some_and(|info| info.block_has_throws[bi] != 0) {
            continue;
        }
        next_stamp(&mut stamp, &mut touched_stamp);
        let u_slice = &mut use_b[bi * words..(bi + 1) * words];
        let k_slice = &mut kill_b[bi * words..(bi + 1) * words];
        for ev_idx in (ev_start..ev_end).rev() {
            let (as_start, as_len) = event_spans[ev_idx as usize];
            let slice = &accesses[as_start as usize..(as_start as usize + as_len as usize)];
            // First apply pure writes (not also read/mut-called in the same instruction).
            for &acc in slice {
                if let AccessKind::Write { off: wo, bytes } = acc.kind {
                    let c = acc.cand as usize;
                    let also_read = slice
                        .iter()
                        .any(|a| a.cand == acc.cand && !matches!(a.kind, AccessKind::Write { .. }));
                    if also_read {
                        continue;
                    }
                    if touched_stamp[c] != stamp {
                        touched_stamp[c] = stamp;
                        killed_any[c] = [0u64; 4];
                        killed_since_use[c] = [0u64; 4];
                    }
                    if cands[c].bytes <= kMaxByteMaskSize {
                        if wo >= 0 {
                            let m = byte_mask(wo as u64, bytes, cands[c].bytes);
                            mask_or(&mut killed_any[c], m);
                            let nk = need_kill[c];
                            if mask_nonzero(nk) && mask_covers(killed_any[c], nk) {
                                set_bit(k_slice, c);
                            }
                            if has_bit(u_slice, c) {
                                mask_or(&mut killed_since_use[c], m);
                                if mask_nonzero(nk) && mask_covers(killed_since_use[c], nk) {
                                    clear_bit(u_slice, c);
                                }
                            }
                        }
                    } else if wo == 0 && bytes >= cands[c].bytes {
                        set_bit(k_slice, c);
                        clear_bit(u_slice, c);
                    }
                }
            }
            // Then apply reads and mutating calls.
            for &acc in slice {
                if matches!(acc.kind, AccessKind::Read | AccessKind::MutCall) {
                    let c = acc.cand as usize;
                    if touched_stamp[c] != stamp {
                        touched_stamp[c] = stamp;
                        killed_any[c] = [0u64; 4];
                    }
                    killed_since_use[c] = [0u64; 4];
                    set_bit(u_slice, c);
                }
            }
        }
    }

    // 8. Backward liveness fixed point.
    let mut live_in = Vec::new();
    let mut live_out = Vec::new();
    vector::assign_copy(&mut live_in, &use_b)?;
    vector::assign(&mut live_out, num_blocks * words, 0u64)?;
    let mut scratch_live = Vec::new();
    if eh.is_some() {
        vector::assign(&mut scratch_live, words, 0u64)?;
    }
    {
        let cfg = &context.cfg;
        let succ_first = cfg.succ.offsets();
        let succ_targets = cfg.succ.targets();
        let layout = &context.body.layout;
        let mut converged = false;
        for _sweep in 0..kMaxDataflowSweeps {
            let mut any_change = false;
            for bi in (0..num_blocks).rev() {
                let b = layout[bi] as usize;
                let base = bi * words;
                let range = succ_first[b] as usize..succ_first[b + 1] as usize;
                for &s in &succ_targets[range] {
                    let si = block_to_idx[s as usize];
                    if si == kNoId {
                        continue;
                    }
                    let sbase = si as usize * words;
                    for w in 0..words {
                        let before = live_out[base + w];
                        let after = before | live_in[sbase + w];
                        if after != before {
                            live_out[base + w] = after;
                            any_change = true;
                        }
                    }
                }
                if eh.is_some_and(|info| info.block_has_throws[bi] != 0) {
                    let (ev_start, ev_end) = block_events[bi];
                    scratch_live.copy_from_slice(&live_out[base..base + words]);
                    next_stamp(&mut stamp, &mut touched_stamp);
                    for ev_idx in (ev_start..ev_end).rev() {
                        let (start, len) = event_spans[ev_idx as usize];
                        let slice = &accesses[start as usize..start as usize + len as usize];
                        step_slot_liveness(
                            cands,
                            need_kill,
                            slice,
                            &mut scratch_live,
                            &mut killed_since_use,
                            &mut touched_stamp,
                            stamp,
                        );
                        let handlers = events.handlers_at(ev_idx);
                        if !handlers.is_empty() {
                            add_handler_liveness(&mut scratch_live, &live_in, handlers);
                            next_stamp(&mut stamp, &mut touched_stamp);
                        }
                    }
                    for w in 0..words {
                        if scratch_live[w] != live_in[base + w] {
                            live_in[base + w] = scratch_live[w];
                            any_change = true;
                        }
                    }
                } else {
                    for w in 0..words {
                        let next_in = use_b[base + w] | (live_out[base + w] & !kill_b[base + w]);
                        if next_in != live_in[base + w] {
                            live_in[base + w] = next_in;
                            any_change = true;
                        }
                    }
                }
            }
            if !any_change {
                converged = true;
                break;
            }
        }
        if !converged {
            live_in.fill(u64::MAX);
            live_out.fill(u64::MAX);
        }
    }

    Ok(LiveSlots {
        live_in,
        live_out,
        killed_since_use,
        touched_stamp,
        stamp,
    })
}
fn share_compatible_slots(
    context: &mut FunctionContext,
    cands: &[Candidate],
    meets: &mut [u64],
    joins: &[Move],
    words: usize,
    require_move: bool,
) -> Result<bool, BadAlloc> {
    let slot_count = context.body.slots.len();
    let cand_count = cands.len();
    // Slots a move joins become one class when nothing else keeps them
    // apart, the widest move first. A class is placed as one candidate: its
    // first member is its largest and no less aligned than the others, and
    // holds the row of everything any member meets.
    let mut class: Vec<u16> = Vec::new();
    let mut members: Vec<u64> = Vec::new();
    if !joins.is_empty() {
        vector::reserve(&mut class, cand_count)?;
        for ci in 0..cand_count {
            vector::push(&mut class, ci as u16)?;
        }
        vector::assign(&mut members, cand_count * words, 0u64)?;
        for ci in 0..cand_count {
            set_bit(&mut members[ci * words..(ci + 1) * words], ci);
        }
        let mut order: Vec<u32> = Vec::new();
        vector::reserve(&mut order, joins.len())?;
        for k in 0..joins.len() {
            vector::push(&mut order, k as u32)?;
        }
        order.sort_unstable_by(|&a, &b| {
            joins[b as usize]
                .bytes
                .cmp(&joins[a as usize].bytes)
                .then_with(|| a.cmp(&b))
        });
        for &k in &order {
            let mv = joins[k as usize];
            let (x, y) = (class[mv.from as usize], class[mv.to as usize]);
            if x == y {
                continue;
            }
            let (keep, gone) = if x < y {
                (x as usize, y as usize)
            } else {
                (y as usize, x as usize)
            };
            if cands[keep].align < cands[gone].align
                || !disjoint_slice(
                    &members[keep * words..(keep + 1) * words],
                    &meets[gone * words..(gone + 1) * words],
                )
            {
                continue;
            }
            for w in 0..words {
                members[keep * words + w] |= members[gone * words + w];
                meets[keep * words + w] |= meets[gone * words + w];
            }
            for c in class.iter_mut() {
                if *c as usize == gone {
                    *c = keep as u16;
                }
            }
        }
    }
    // 10. Greedy largest-first, tightest-fit coloring.
    #[derive(Clone, Copy)]
    struct Group {
        leader: usize,
        bytes: u64,
        align: u32,
    }
    let mut groups: Vec<Group> = Vec::new();
    let mut held_bits: Vec<u64> = Vec::new();
    let mut remap = Vec::new();
    vector::assign(&mut remap, slot_count, kNoId)?;
    let mut merged = 0usize;

    for (ci, cand) in cands.iter().enumerate() {
        if !class.is_empty() && class[ci] as usize != ci {
            continue;
        }
        let my_meets = &meets[ci * words..(ci + 1) * words];
        let mut best: Option<usize> = None;
        let mut best_bytes = u64::MAX;
        for (gi, g) in groups.iter().enumerate() {
            if g.bytes >= cand.bytes
                && g.align >= cand.align
                && g.bytes < best_bytes
                && disjoint_slice(&held_bits[gi * words..(gi + 1) * words], my_meets)
            {
                best = Some(gi);
                best_bytes = g.bytes;
            }
        }
        let gi = if let Some(gi) = best {
            remap[cand.slot as usize] = cands[groups[gi].leader].slot;
            merged += 1;
            gi
        } else {
            let gi = groups.len();
            vector::push(
                &mut groups,
                Group {
                    leader: ci,
                    bytes: cand.bytes,
                    align: cand.align,
                },
            )?;
            vector::resize(&mut held_bits, (gi + 1) * words, 0u64)?;
            gi
        };
        set_bit(&mut held_bits[gi * words..(gi + 1) * words], ci);
        if !class.is_empty() {
            let leader = cands[groups[gi].leader].slot;
            for other in ci + 1..cand_count {
                if class[other] as usize == ci {
                    remap[cands[other].slot as usize] = leader;
                    set_bit(&mut held_bits[gi * words..(gi + 1) * words], other);
                    merged += 1;
                }
            }
        }
    }

    if merged == 0 {
        return Ok(false);
    }

    // A move between two slots that are now one copies nothing.
    let mut dead: Vec<u8> = Vec::new();
    for mv in joins {
        let place = |c: u16| {
            let slot = cands[c as usize].slot;
            let mapped = remap[slot as usize];
            if mapped != kNoId { mapped } else { slot }
        };
        if place(mv.from) == place(mv.to) {
            if dead.is_empty() {
                vector::assign(&mut dead, context.body.instructions.len(), 0u8)?;
            }
            dead[mv.copy as usize] = 1;
        }
    }

    // Recoloring unrelated temporaries in cleanup-heavy functions can
    // make stack accesses more expensive. Outside result forwarding,
    // require a copy to disappear.
    if require_move && dead.is_empty() {
        return Ok(false);
    }

    // 11. Rewrite slot operands to their group leaders, without the moves
    // that copy nothing.
    let body = &mut *context.body;
    for at in 0..body.layout.len() {
        let b = body.layout[at];
        let mut prev = kNoId;
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let next = body.instructions[i as usize].next;
            if !dead.is_empty() && dead[i as usize] != 0 {
                unlink_after(body, b, prev, i);
                i = next;
                continue;
            }
            let inst = &mut body.instructions[i as usize];
            let operands = &mut body.operands;
            for_each_operand_mut(operands, inst, |v| {
                if v.is(ValueKind::Slot) {
                    let mapped = remap[v.index as usize];
                    if mapped != kNoId {
                        *v = Value::slot(mapped);
                    }
                }
                Ok::<(), BadAlloc>(())
            })?;
            prev = i;
            i = next;
        }
    }

    canonicalize_slot_addresses(context, &remap)?;
    Ok(true)
}

fn canonicalize_slot_addresses(
    context: &mut FunctionContext,
    remap: &[u32],
) -> Result<(), BadAlloc> {
    // 12. Canonicalize `Addr $leader` for shared slots into the entry block so
    // downstream `TAIL_MERGE` sees matching pointer operands across match arms
    // even when earlier passes sunk `Addr` into each arm.
    let body = &mut *context.body;
    let slot_count = remap.len();
    let mut is_leader = Vec::new();
    vector::assign(&mut is_leader, slot_count, 0u8)?;
    for &mapped in remap {
        if mapped != kNoId {
            is_leader[mapped as usize] = 1;
        }
    }
    let entry = body.layout[0];
    let mut entry_addr = Vec::new();
    vector::assign(&mut entry_addr, slot_count, kNoId)?;
    let mut temp_remap = Vec::new();
    let mut any_addr_dedup = false;
    let mut moved_to_entry = false;
    {
        let mut prev = kNoId;
        let mut i = body.blocks[entry as usize].first;
        while i != kNoId {
            let inst = body.instructions[i as usize];
            let next = inst.next;
            if inst.op == Opcode::Addr
                && inst.flags == 0
                && inst.ops[0].is(ValueKind::Slot)
                && inst.result != kNoId
            {
                let s = inst.ops[0].index as usize;
                let first = entry_addr[s];
                if first == kNoId {
                    entry_addr[s] = inst.result;
                } else if body.temps[first as usize].r#type
                    == body.temps[inst.result as usize].r#type
                {
                    if temp_remap.is_empty() {
                        vector::assign(&mut temp_remap, body.temps.len(), kNoId)?;
                    }
                    temp_remap[inst.result as usize] = first;
                    any_addr_dedup = true;
                    unlink_after(body, entry, prev, i);
                    i = next;
                    continue;
                }
            }
            prev = i;
            i = next;
        }
    }
    for at in 1..body.layout.len() {
        let b = body.layout[at];
        let mut prev = kNoId;
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = body.instructions[i as usize];
            let next = inst.next;
            if inst.op == Opcode::Addr
                && inst.flags == 0
                && inst.ops[0].is(ValueKind::Slot)
                && inst.result != kNoId
            {
                let s = inst.ops[0].index as usize;
                if is_leader[s] != 0 {
                    let first = entry_addr[s];
                    if first == kNoId {
                        unlink_after(body, b, prev, i);
                        insert_after(body, entry, kNoId, i);
                        entry_addr[s] = inst.result;
                        moved_to_entry = true;
                        i = next;
                        continue;
                    } else if body.temps[first as usize].r#type
                        == body.temps[inst.result as usize].r#type
                    {
                        if temp_remap.is_empty() {
                            vector::assign(&mut temp_remap, body.temps.len(), kNoId)?;
                        }
                        temp_remap[inst.result as usize] = first;
                        any_addr_dedup = true;
                        unlink_after(body, b, prev, i);
                        i = next;
                        continue;
                    }
                }
            }
            prev = i;
            i = next;
        }
    }
    if any_addr_dedup {
        for at in 0..body.layout.len() {
            let b = body.layout[at];
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let inst = &mut body.instructions[i as usize];
                let next = inst.next;
                let operands = &mut body.operands;
                for_each_operand_mut(operands, inst, |v| {
                    if v.is(ValueKind::Temp) {
                        let mapped = temp_remap[v.index as usize];
                        if mapped != kNoId {
                            *v = Value::temp(mapped);
                        }
                    }
                    Ok::<(), BadAlloc>(())
                })?;
                i = next;
            }
        }
    }
    context.invalidate_uses();
    if moved_to_entry {
        context.invalidate_block_of();
    }
    Ok(())
}

// The rows of slots that meet, and the moves that do not make their two slots
// meet.
fn slot_interference(
    cands: &[Candidate],
    events: &SlotEvents,
    init_in: &[u64],
    live: LiveSlots,
    words: usize,
) -> Result<(Vec<u64>, Vec<Move>), BadAlloc> {
    let SlotEvents {
        accesses,
        moves,
        event_spans,
        block_events,
        need_kill,
        ..
    } = events;
    let mut joins: Vec<Move> = Vec::new();
    let cand_count = cands.len();
    let LiveSlots {
        live_in,
        live_out,
        mut killed_since_use,
        mut touched_stamp,
        mut stamp,
    } = live;
    // 9. Build interference matrix using exact (live & cur_init) at every instruction event.
    let mut meets = Vec::new();
    vector::assign(&mut meets, cand_count * words, 0u64)?;
    let mut cur_init = Vec::new();
    let mut cur_live = Vec::new();
    vector::assign(&mut cur_init, words, 0u64)?;
    vector::assign(&mut cur_live, words, 0u64)?;
    let mut clears_init: Vec<(u32, u16)> = Vec::new();

    for (bi, &(ev_start, ev_end)) in block_events.iter().enumerate() {
        if ev_start == ev_end {
            continue;
        }
        let base = bi * words;
        cur_init.copy_from_slice(&init_in[base..base + words]);
        clears_init.clear();
        for ev_idx in ev_start..ev_end {
            let (as_start, as_len) = event_spans[ev_idx as usize];
            let slice = &accesses[as_start as usize..(as_start as usize + as_len as usize)];
            for &acc in slice {
                let c = acc.cand as usize;
                if !has_bit(&cur_init, c) {
                    set_bit(&mut cur_init, c);
                    vector::push(&mut clears_init, (ev_idx, acc.cand))?;
                }
            }
        }
        cur_live.copy_from_slice(&live_out[base..base + words]);
        next_stamp(&mut stamp, &mut touched_stamp);
        for ev_idx in (ev_start..ev_end).rev() {
            let handlers = events.handlers_at(ev_idx);
            // A write can take place before the unwind, so the destination
            // must also interfere with every slot live in a handler.
            if !handlers.is_empty() {
                add_handler_liveness(&mut cur_live, &live_in, handlers);
            }
            let (as_start, as_len) = event_spans[ev_idx as usize];
            let slice = &accesses[as_start as usize..(as_start as usize + as_len as usize)];
            // A move whose source is not read afterwards does not keep its
            // two slots apart: in one slot the copy is no copy at all. Each
            // still meets everything else that is active after it, and the
            // source meets the destination where that held something before.
            let mut moved: Option<Move> = None;
            if !moves.is_empty()
                && let Ok(at) = moves.binary_search_by_key(&ev_idx, |m| m.event)
                && !has_bit(&cur_live, moves[at].from as usize)
            {
                moved = Some(moves[at]);
                vector::push(&mut joins, moves[at])?;
            }
            // Every slot touched by this instruction interferes with active_after and peers.
            for &acc in slice {
                let m = &mut meets[acc.cand as usize * words..(acc.cand as usize + 1) * words];
                if let Some(mv) = moved {
                    let other = if acc.cand == mv.from { mv.to } else { mv.from };
                    let met = has_bit(m, other as usize);
                    or_and_slice(m, &cur_live, &cur_init);
                    if !met {
                        clear_bit(m, other as usize);
                    }
                    continue;
                }
                or_and_slice(m, &cur_live, &cur_init);
                for &peer in slice {
                    set_bit(m, peer.cand as usize);
                }
            }
            step_slot_liveness(
                cands,
                need_kill,
                slice,
                &mut cur_live,
                &mut killed_since_use,
                &mut touched_stamp,
                stamp,
            );
            if !handlers.is_empty() {
                add_handler_liveness(&mut cur_live, &live_in, handlers);
                next_stamp(&mut stamp, &mut touched_stamp);
            }
            // Step cur_init backward from init_after(ev_idx) to init_before(ev_idx).
            while let Some(&(ev, c)) = clears_init.last() {
                if ev != ev_idx {
                    break;
                }
                clears_init.pop();
                clear_bit(&mut cur_init, c as usize);
            }
            for &acc in slice {
                if matches!(acc.kind, AccessKind::Read | AccessKind::MutCall) {
                    let m = &mut meets[acc.cand as usize * words..(acc.cand as usize + 1) * words];
                    or_and_slice(m, &cur_live, &cur_init);
                }
            }
        }
    }

    // Symmetrize meets and mark self-interference.
    for i in 0..cand_count {
        set_bit(&mut meets[i * words..(i + 1) * words], i);
        for w in 0..words {
            let mut bits = meets[i * words + w];
            while bits != 0 {
                let tz = bits.trailing_zeros() as usize;
                let j = w * 64 + tz;
                if j < cand_count && j != i {
                    set_bit(&mut meets[j * words..(j + 1) * words], i);
                }
                bits &= bits - 1;
            }
        }
    }

    Ok((meets, joins))
}
fn trace_slot_roots(context: &FunctionContext) -> Result<Option<SlotRoots>, BadAlloc> {
    let slot_count = context.body.slots.len();
    let mut root = Vec::new();
    let mut off = Vec::new();
    let mut escaped = Vec::new();
    let mut touched = Vec::new();
    vector::assign(&mut root, context.body.temps.len(), kNoId)?;
    vector::assign(&mut off, context.body.temps.len(), -1i64)?;
    vector::assign(&mut escaped, slot_count, 0u8)?;
    vector::assign(&mut touched, slot_count, 0u8)?;
    for (s, slot) in context.body.slots.iter().enumerate() {
        if storage_bytes(slot.r#type) == 0 {
            escaped[s] = 1;
        }
    }

    // 1. Propagate slot pointer roots and constant byte offsets through Addr/Copy/Index/memcpy-like.
    {
        let program = context.program();
        let body = &*context.body;
        let mut grew = true;
        let mut rounds = 0u32;
        while grew {
            if rounds >= 8 {
                return Ok(None);
            }
            rounds += 1;
            grew = false;
            for &b in &body.layout {
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let inst = &body.instructions[i as usize];
                    if inst.result != kNoId {
                        match inst.op {
                            Opcode::Addr if inst.ops[0].is(ValueKind::Slot) => {
                                grew |= merge_root(
                                    inst.result,
                                    inst.ops[0].index,
                                    0,
                                    &mut root,
                                    &mut off,
                                    &mut escaped,
                                );
                            }
                            Opcode::Copy if inst.r#type.is_pointer() => {
                                if let Some((s, o, false)) = slot_of_val(inst.ops[0], &root, &off) {
                                    grew |= merge_root(
                                        inst.result,
                                        s,
                                        o,
                                        &mut root,
                                        &mut off,
                                        &mut escaped,
                                    );
                                }
                            }
                            Opcode::Index => {
                                if let Some((s, o, false)) = slot_of_val(inst.ops[0], &root, &off) {
                                    let mut next_o = -1i64;
                                    if o >= 0 && inst.ops[1].is(ValueKind::Integer) {
                                        let lit = body.literals[inst.ops[1].index as usize];
                                        if lit.high == 0 {
                                            let elem = storage_bytes(inst.r#type) as i128;
                                            let idx = lit.low as i64 as i128;
                                            if let Some(delta) = idx.checked_mul(elem)
                                                && let Some(sum) = (o as i128).checked_add(delta)
                                                && (0..=(i64::MAX as i128)).contains(&sum)
                                            {
                                                next_o = sum as i64;
                                            }
                                        }
                                    }
                                    grew |= merge_root(
                                        inst.result,
                                        s,
                                        next_o,
                                        &mut root,
                                        &mut off,
                                        &mut escaped,
                                    );
                                }
                            }
                            Opcode::Call => {
                                if let Some(kind) = alias_arg0_builtin(program, inst) {
                                    let arg0 = body.operands[inst.extra_first as usize];
                                    if let Some((s, o, false)) = slot_of_val(arg0, &root, &off) {
                                        let next_o = if kind == AliasArg0Builtin::Search {
                                            -1
                                        } else {
                                            o
                                        };
                                        grew |= merge_root(
                                            inst.result,
                                            s,
                                            next_o,
                                            &mut root,
                                            &mut off,
                                            &mut escaped,
                                        );
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    i = inst.next;
                }
            }
        }

        // 2. Mark escaping uses and track which slots have actual memory accesses.
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                let volatile = inst.flags & IF_VOLATILE.0 != 0;
                let mut pos = 0u32;
                for_each_operand_const(body, inst, |v| {
                    let at = pos;
                    pos = pos.wrapping_add(1);
                    let Some((s, _o, direct)) = slot_of_val(*v, &root, &off) else {
                        return Ok::<(), BadAlloc>(());
                    };
                    if volatile {
                        escaped[s as usize] = 1;
                        return Ok(());
                    }
                    match inst.op {
                        Opcode::Addr if at == 0 && direct => {}
                        Opcode::Copy if at == 0 && !direct && inst.r#type.is_pointer() => {}
                        Opcode::Index if at == 0 && !direct => {}
                        Opcode::Load if at == 0 => {
                            touched[s as usize] = 1;
                        }
                        Opcode::Store if at == 1 => {
                            touched[s as usize] = 1;
                        }
                        Opcode::CopyObject if at == 0 || at == 1 => {
                            touched[s as usize] = 1;
                        }
                        Opcode::ZeroInit if at == 0 => {
                            touched[s as usize] = 1;
                        }
                        Opcode::Call if at >= 3 && !direct => {
                            let k = at - 3;
                            let safe = if let Some(kind) = alias_arg0_builtin(program, inst) {
                                k == 0 || (k == 1 && kind == AliasArg0Builtin::Copy)
                            } else {
                                unkept_argument(program, inst, k)
                            };
                            if safe {
                                touched[s as usize] = 1;
                            } else {
                                escaped[s as usize] = 1;
                            }
                        }
                        _ => {
                            escaped[s as usize] = 1;
                        }
                    }
                    Ok(())
                })?;
                i = inst.next;
            }
        }
    }

    Ok(Some(SlotRoots {
        root,
        off,
        escaped,
        touched,
    }))
}
struct SlotRoots {
    root: Vec<SlotId>,
    off: Vec<i64>,
    escaped: Vec<u8>,
    touched: Vec<u8>,
}
// A block copy from the start of slot `from` to the start of slot `to`, in
// the order of the events.
#[derive(Clone, Copy)]
struct Move {
    event: u32,
    copy: InstId,
    from: u16,
    to: u16,
    bytes: u64,
}
struct SlotEvents {
    accesses: Vec<Access>,
    moves: Vec<Move>,
    throws: Vec<ThrowEvent>,
    throw_handlers: Vec<u32>,
    event_spans: Vec<(u32, u16)>,
    block_events: Vec<(u32, u32)>,
    need_kill: Vec<[u64; 4]>,
    gen_init: Vec<u64>,
}
struct LiveSlots {
    live_in: Vec<u64>,
    live_out: Vec<u64>,
    killed_since_use: Vec<[u64; 4]>,
    touched_stamp: Vec<u32>,
    stamp: u32,
}
pub fn share_nonescaping_slots(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let slot_count = context.body.slots.len();
    if slot_count < 2
        || !context.body.code_labels.is_empty()
        || !context.program().debug.is_null()
        || context.body.layout.is_empty()
    {
        return Ok(false);
    }
    let mut has_eh = false;
    let mut has_copy = false;
    let mut copies_result = false;
    {
        let body = &*context.body;
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                if inst.op == Opcode::CopyObject {
                    has_copy = true;
                    if inst.ops[1] == Value::temp(0)
                        && inst.immediate > 0
                        && exclusive_result_bytes(context.program(), context.symbol)
                            == inst.immediate as u64
                    {
                        copies_result = true;
                    }
                }
                // An empty pointer barrier cannot name another slot through
                // the frame. trace_slot_roots still marks any address passed
                // to the barrier as escaping, including a derived address.
                if inst.op == Opcode::Asm
                    && !super::super::lowir_assembly_h::empty_pointer_barrier(
                        context.program(),
                        inst,
                    )
                {
                    return Ok(false);
                }
                if is_eh_instruction(inst.op) {
                    has_eh = true;
                } else if matches!(
                    inst.op,
                    Opcode::FrameAddress | Opcode::VaStart | Opcode::VaArg | Opcode::StackAlloc
                ) {
                    return Ok(false);
                }
                i = inst.next;
            }
        }
    }

    if has_eh && !has_copy {
        return Ok(false);
    }
    // A whole copy to an exclusive result can disappear in the following
    // return-slot pass, after sharing has combined the source slots.
    let require_move = has_eh && !copies_result;
    let Some(roots) = trace_slot_roots(context)? else {
        return Ok(false);
    };
    let SlotRoots {
        escaped, touched, ..
    } = &roots;

    // 3. Select and sort candidates largest-first.
    let mut cands = Vec::new();
    for s in 0..slot_count as SlotId {
        if escaped[s as usize] == 0 && touched[s as usize] != 0 {
            let ty = context.body.slots[s as usize].r#type;
            vector::push(
                &mut cands,
                Candidate {
                    slot: s,
                    bytes: storage_bytes(ty),
                    align: data_alignment(ty),
                    is_object: ty.is_object(),
                },
            )?;
        }
    }
    if cands.len() < 2 {
        return Ok(false);
    }
    cands.sort_unstable_by(|a, b| {
        b.bytes
            .cmp(&a.bytes)
            .then_with(|| b.align.cmp(&a.align))
            .then_with(|| b.is_object.cmp(&a.is_object))
            .then_with(|| a.slot.cmp(&b.slot))
    });
    let num_blocks = context.body.layout.len();
    let max_words = (kBitsetBudget / num_blocks.max(1)).max(1);
    let max_cands = kMaxSharedSlots.min(max_words.saturating_mul(64));
    if cands.len() > max_cands {
        cands.truncate(max_cands);
    }
    if cands.len() < 2 {
        return Ok(false);
    }
    let cand_count = cands.len();
    let words = cand_count.div_ceil(64);
    let mut slot_to_cand = Vec::new();
    vector::assign(&mut slot_to_cand, slot_count, u16::MAX)?;
    for (ci, c) in cands.iter().enumerate() {
        slot_to_cand[c.slot as usize] = ci as u16;
    }

    // 5. Build CFG and map BlockId -> layout index.
    context.ensure_cfg_light()?;
    let mut block_to_idx = Vec::new();
    vector::assign(&mut block_to_idx, context.body.blocks.len(), kNoId)?;
    for (bi, &b) in context.body.layout.iter().enumerate() {
        block_to_idx[b as usize] = bi as u32;
    }
    let eh = if has_eh {
        let Some(info) = collect_eh_info(context, &block_to_idx)? else {
            return Ok(false);
        };
        Some(info)
    } else {
        None
    };

    let events = collect_slot_events(
        context,
        &cands,
        &slot_to_cand,
        &roots,
        &block_to_idx,
        eh.as_ref(),
        words,
    )?;
    if require_move && events.moves.is_empty() {
        return Ok(false);
    }
    let gen_init = &events.gen_init;

    // 6. Forward may-be-initialized dataflow.
    let mut init_in = Vec::new();
    let mut init_out = Vec::new();
    vector::assign(&mut init_in, num_blocks * words, 0u64)?;
    vector::assign_copy(&mut init_out, gen_init)?;
    {
        let cfg = &context.cfg;
        let pred_first = cfg.pred.offsets();
        let pred_targets = cfg.pred.targets();
        let layout = &context.body.layout;
        let mut converged = false;
        for _sweep in 0..kMaxDataflowSweeps {
            let mut any_change = false;
            for (bi, &blk) in layout.iter().enumerate().skip(1) {
                let b = blk as usize;
                let base = bi * words;
                let range = pred_first[b] as usize..pred_first[b + 1] as usize;
                for &p in &pred_targets[range] {
                    let pi = block_to_idx[p as usize];
                    if pi == kNoId {
                        continue;
                    }
                    let pbase = pi as usize * words;
                    for w in 0..words {
                        let before = init_in[base + w];
                        let after = before | init_out[pbase + w];
                        if after != before {
                            init_in[base + w] = after;
                            any_change = true;
                        }
                    }
                }
                if let Some(info) = eh.as_ref() {
                    let hrange = info.handler_preds_first[bi] as usize
                        ..info.handler_preds_first[bi + 1] as usize;
                    for &pi in &info.handler_preds[hrange] {
                        let pbase = pi as usize * words;
                        for w in 0..words {
                            let before = init_in[base + w];
                            let after = before | init_out[pbase + w];
                            if after != before {
                                init_in[base + w] = after;
                                any_change = true;
                            }
                        }
                    }
                }
                for w in 0..words {
                    let out = init_in[base + w] | gen_init[base + w];
                    if out != init_out[base + w] {
                        init_out[base + w] = out;
                        any_change = true;
                    }
                }
            }
            if !any_change {
                converged = true;
                break;
            }
        }
        if !converged {
            init_in.fill(u64::MAX);
            init_out.fill(u64::MAX);
        }
    }

    let live = live_slots(context, &cands, &events, &block_to_idx, eh.as_ref(), words)?;
    let (mut meets, joins) = slot_interference(&cands, &events, &init_in, live, words)?;

    if require_move && joins.is_empty() {
        return Ok(false);
    }
    share_compatible_slots(context, &cands, &mut meets, &joins, words, require_move)
}
