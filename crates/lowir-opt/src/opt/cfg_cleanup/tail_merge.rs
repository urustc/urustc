use super::super::ir_symbol_model_h::PPM_INDIRECT_RESULT;
use super::super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::super::lowir_program_h::{Program, Slot, SymbolKind};
use super::*;
use std::cell::RefCell;
use std::mem::{self, ManuallyDrop};

const kMaxTailRounds: u32 = 64;
const kMaxBucketCompare: usize = 64;

pub static TAIL_MERGE: PassFunction = PassFunction { run: tail_merge };

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum TermKey {
    ReturnVoid,
    ReturnConst(u64, u64, u64), // (type, low, high)
    ReturnValue(u64, u8, u32),  // (type, kind, index) for non-local value
    ReturnLocal(u64),           // (type) for local temp defined in block
    Unreachable,
    Jump(BlockId),
    Branch(BlockId, BlockId, u8), // (true_b, false_b, sub)
}

/// The most operands of a phi whose inputs are searched for one by one.
const kNarrowJoin: u32 = 16;

/// Where the input from each predecessor stands in the phis of a wide join.
/// Every block of a group leads to the same one or two joins, and is compared
/// with many others: a search for each comparison would look through all arms
/// of a match for every pair of them.
struct JoinInputs {
    joins: [BlockId; 2],
    /// By block. An entry can be of another join or function, so it counts
    /// only where the phi names the block at that place.
    places: [Vec<u32>; 2],
}

impl JoinInputs {
    const fn new() -> Self {
        Self {
            joins: [kNoId; 2],
            places: [Vec::new(), Vec::new()],
        }
    }

    /// The phis are about to change, or have changed.
    fn forget(&mut self) {
        self.joins = [kNoId; 2];
    }

    fn input(&self, side: usize, body: &FunctionBody, phi: &Instruction, pred: BlockId) -> Value {
        if let Some(&place) = self.places[side].get(pred as usize)
            && place < phi.extra_count & !1
        {
            let at = (phi.extra_first + place) as usize;
            if body.operands[at].index == pred {
                return body.operands[at + 1];
            }
        }
        phi_incoming(body, phi, pred)
    }

    /// Whether the phis of `join`, target number `side` of the blocks `a` and
    /// `b`, take the same values from both.
    fn same(
        &mut self,
        side: usize,
        body: &FunctionBody,
        join: BlockId,
        a: BlockId,
        b: BlockId,
    ) -> Result<bool, BadAlloc> {
        let first = body.blocks[join as usize].first;
        let Some(phi) = body.instructions.get(first as usize) else {
            return Ok(true);
        };
        if phi.op != Opcode::Phi || phi.extra_count <= kNarrowJoin {
            return Ok(phi_same_for_succ(body, join, a, b));
        }
        if self.joins[side] != join {
            let places = &mut self.places[side];
            if places.len() < body.blocks.len() {
                vector::resize(places, body.blocks.len(), kNoId)?;
            }
            let start = phi.extra_first as usize;
            let row = &body.operands[start..start + (phi.extra_count & !1) as usize];
            for (k, pair) in row.as_chunks::<2>().0.iter().enumerate().rev() {
                places[pair[0].index as usize] = 2 * k as u32;
            }
            self.joins[side] = join;
        }
        let mut i = first;
        while let Some(phi) = body.instructions.get(i as usize)
            && phi.op == Opcode::Phi
        {
            let from_a = self.input(side, body, phi, a);
            if !values_same_external(body, from_a, self.input(side, body, phi, b)) {
                return Ok(false);
            }
            i = phi.next;
        }
        Ok(true)
    }

    /// The same question about all targets of the terminator that both end in.
    fn same_for_term(
        &mut self,
        body: &FunctionBody,
        term: &Instruction,
        a: BlockId,
        b: BlockId,
    ) -> Result<bool, BadAlloc> {
        match term.op {
            Opcode::Jump => self.same(0, body, term.ops[0].index, a, b),
            Opcode::Branch => {
                let (t, f) = (term.ops[1].index, term.ops[2].index);
                Ok(self.same(0, body, t, a, b)? && (f == t || self.same(1, body, f, a, b)?))
            }
            Opcode::Return | Opcode::Unreachable => Ok(true),
            _ => Ok(false),
        }
    }
}

struct TailMergeScratch {
    initialized: bool,
    quick_keys: Vec<(u8, u32, u32, u64)>,
    in_cycle: Vec<u8>,
    reachable: Vec<u8>,
    scc_index: Vec<u32>,
    scc_lowlink: Vec<u32>,
    scc_on_stack: Vec<u8>,
    scc_stack: Vec<u32>,
    scc_work: Vec<(u32, usize)>,
    def_block: Vec<BlockId>,
    escaped_def: Vec<u8>,
    dead: Vec<u8>,
    touched: Vec<u8>,
    remap: Vec<BlockId>,
    inst_offsets: Vec<u32>,
    inst_ids: Vec<InstId>,
    keyed: Vec<(TermKey, u32)>, // key and position in body.layout
    pending: Vec<(TempId, TempId)>,
    reps: Vec<BlockId>,
    live: Vec<BlockId>,
    split_partners: Vec<BlockId>,
    split_actions: Vec<(BlockId, usize, usize, usize, bool)>,
    inputs: JoinInputs,
}

impl TailMergeScratch {
    const fn new() -> Self {
        Self {
            initialized: false,
            quick_keys: Vec::new(),
            in_cycle: Vec::new(),
            reachable: Vec::new(),
            scc_index: Vec::new(),
            scc_lowlink: Vec::new(),
            scc_on_stack: Vec::new(),
            scc_stack: Vec::new(),
            scc_work: Vec::new(),
            def_block: Vec::new(),
            escaped_def: Vec::new(),
            dead: Vec::new(),
            touched: Vec::new(),
            remap: Vec::new(),
            inst_offsets: Vec::new(),
            inst_ids: Vec::new(),
            keyed: Vec::new(),
            pending: Vec::new(),
            reps: Vec::new(),
            live: Vec::new(),
            split_partners: Vec::new(),
            split_actions: Vec::new(),
            inputs: JoinInputs::new(),
        }
    }
}

thread_local! {
    static SCRATCH: RefCell<ManuallyDrop<TailMergeScratch>> =
        const { RefCell::new(ManuallyDrop::new(TailMergeScratch::new())) };
}

extern "C" fn drop_scratch(_: *mut std::ffi::c_void) {
    SCRATCH.with(|cell| {
        let mut s = cell.borrow_mut();
        drop(mem::take(&mut s.quick_keys));
        drop(mem::take(&mut s.in_cycle));
        drop(mem::take(&mut s.reachable));
        drop(mem::take(&mut s.scc_index));
        drop(mem::take(&mut s.scc_lowlink));
        drop(mem::take(&mut s.scc_on_stack));
        drop(mem::take(&mut s.scc_stack));
        drop(mem::take(&mut s.scc_work));
        drop(mem::take(&mut s.def_block));
        drop(mem::take(&mut s.escaped_def));
        drop(mem::take(&mut s.dead));
        drop(mem::take(&mut s.touched));
        drop(mem::take(&mut s.remap));
        drop(mem::take(&mut s.inst_offsets));
        drop(mem::take(&mut s.inst_ids));
        drop(mem::take(&mut s.keyed));
        drop(mem::take(&mut s.pending));
        drop(mem::take(&mut s.reps));
        drop(mem::take(&mut s.live));
        drop(mem::take(&mut s.split_partners));
        drop(mem::take(&mut s.split_actions));
        s.inputs = JoinInputs::new();
    });
}

#[cold]
#[inline(never)]
fn init_scratch_cold(scratch: &mut TailMergeScratch) {
    scratch.initialized = true;
    crate::compat::static_destructors::register(drop_scratch, 0);
}

// Clean iterative Tarjan SCC returning in_cycle[b] = 1 for every block on any cycle.
fn compute_cycle_blocks(
    cfg: &Cfg,
    block_count: usize,
    scratch: &mut TailMergeScratch,
) -> Result<(), BadAlloc> {
    vector::assign(&mut scratch.in_cycle, block_count, 0u8)?;
    let n = block_count;
    let offsets = cfg.succ.offsets();
    let targets = cfg.succ.targets();
    let succ_nodes = offsets.len().saturating_sub(1);
    let limit = n.min(succ_nodes);
    vector::assign(&mut scratch.scc_index, n, u32::MAX)?;
    vector::assign(&mut scratch.scc_lowlink, n, 0u32)?;
    vector::assign(&mut scratch.scc_on_stack, n, 0u8)?;
    scratch.scc_stack.clear();
    scratch.scc_work.clear();
    let in_cycle = &mut scratch.in_cycle;
    let index = &mut scratch.scc_index;
    let lowlink = &mut scratch.scc_lowlink;
    let on_stack = &mut scratch.scc_on_stack;
    let stack = &mut scratch.scc_stack;
    let work = &mut scratch.scc_work;
    let mut next_index = 0u32;

    for root in 0..limit {
        if index[root] != u32::MAX {
            continue;
        }
        let root_id = root as u32;
        index[root] = next_index;
        lowlink[root] = next_index;
        next_index = next_index.wrapping_add(1);
        vector::push(stack, root_id)?;
        on_stack[root] = 1;
        vector::push(work, (root_id, offsets[root] as usize))?;

        while let Some((v, pos)) = work.pop() {
            let vi = v as usize;
            let end = offsets[vi + 1] as usize;
            if pos < end {
                let w = targets[pos];
                let wi = w as usize;
                vector::push(work, (v, pos + 1))?;
                if w == v {
                    in_cycle[vi] = 1;
                }
                if wi >= limit {
                    continue;
                }
                if index[wi] == u32::MAX {
                    index[wi] = next_index;
                    lowlink[wi] = next_index;
                    next_index = next_index.wrapping_add(1);
                    vector::push(stack, w)?;
                    on_stack[wi] = 1;
                    vector::push(work, (w, offsets[wi] as usize))?;
                } else if on_stack[wi] != 0 && index[wi] < lowlink[vi] {
                    lowlink[vi] = index[wi];
                }
            } else {
                if let Some(&(parent, _)) = work.last() {
                    let pi = parent as usize;
                    if lowlink[vi] < lowlink[pi] {
                        lowlink[pi] = lowlink[vi];
                    }
                }
                if lowlink[vi] == index[vi] {
                    let mut top = stack.len();
                    while top > 0 {
                        top -= 1;
                        if stack[top] == v {
                            break;
                        }
                    }
                    let multi = stack.len() - top > 1;
                    for &w in &stack[top..] {
                        on_stack[w as usize] = 0;
                        if multi {
                            in_cycle[w as usize] = 1;
                        }
                    }
                    stack.truncate(top);
                }
            }
        }
    }
    Ok(())
}

fn values_same_external(body: &FunctionBody, a: Value, b: Value) -> bool {
    if a == b {
        return true;
    }
    if a.is_literal() && b.is_literal() && a.kind == b.kind && a.float_kind == b.float_kind {
        let la = body.literals[a.index as usize];
        let lb = body.literals[b.index as usize];
        return la.low == lb.low && la.high == lb.high;
    }
    false
}

fn arg_facts_same(body: &FunctionBody, ia: InstId, ib: InstId) -> bool {
    if body.argument_facts.is_empty() {
        return true;
    }
    let mut a_iter = body.argument_facts.iter().filter(|f| f.call == ia);
    let mut b_iter = body.argument_facts.iter().filter(|f| f.call == ib);
    loop {
        match (a_iter.next(), b_iter.next()) {
            (None, None) => return true,
            (Some(a), Some(b))
                if a.argument == b.argument
                    && a.classes == b.classes
                    && a.kind == b.kind
                    && a.count == b.count => {}
            _ => return false,
        }
    }
}

/// Whether the phis of `succ` take the same values from `a` and from `b`.
pub(crate) fn phi_same_for_succ(
    body: &FunctionBody,
    succ: BlockId,
    a: BlockId,
    b: BlockId,
) -> bool {
    let mut i = body.blocks[succ as usize].first;
    while i != kNoId {
        let inst = &body.instructions[i as usize];
        if inst.op != Opcode::Phi {
            break;
        }
        let va = phi_incoming(body, inst, a);
        let vb = phi_incoming(body, inst, b);
        if !values_same_external(body, va, vb) {
            return false;
        }
        i = inst.next;
    }
    true
}

fn remove_phi_pred_in_succ(body: &mut FunctionBody, succ: BlockId, pred: BlockId) {
    let mut i = body.blocks[succ as usize].first;
    while i != kNoId {
        let inst = &mut body.instructions[i as usize];
        if inst.op != Opcode::Phi {
            break;
        }
        let first = inst.extra_first as usize;
        let count = (inst.extra_count & !1) as usize;
        let mut write = first;
        let mut read = first;
        while read < first + count {
            if body.operands[read].index != pred {
                if write != read {
                    body.operands[write] = body.operands[read];
                    body.operands[write + 1] = body.operands[read + 1];
                }
                write += 2;
            }
            read += 2;
        }
        inst.extra_count = (write - first) as u32;
        i = inst.next;
    }
}

fn rename_phi_pred_in_succ(body: &mut FunctionBody, succ: BlockId, from: BlockId, to: BlockId) {
    let mut i = body.blocks[succ as usize].first;
    while i != kNoId {
        let inst = &mut body.instructions[i as usize];
        if inst.op != Opcode::Phi {
            break;
        }
        let first = inst.extra_first as usize;
        let count = (inst.extra_count & !1) as usize;
        let mut at = first;
        while at < first + count {
            if body.operands[at].index == from {
                body.operands[at] = Value::block(to);
            }
            at += 2;
        }
        i = inst.next;
    }
}

fn term_key(body: &FunctionBody, b: BlockId, def_block: &[BlockId]) -> Option<TermKey> {
    let last = body.blocks[b as usize].last;
    if last == kNoId {
        return None;
    }
    let inst = &body.instructions[last as usize];
    match inst.op {
        Opcode::Return => {
            let v = inst.ops[0];
            if v.is(ValueKind::None) {
                Some(TermKey::ReturnVoid)
            } else if v.is_literal() {
                let lit = body.literals[v.index as usize];
                Some(TermKey::ReturnConst(inst.r#type.0, lit.low, lit.high))
            } else if v.is(ValueKind::Temp) && def_block[v.index as usize] == b {
                Some(TermKey::ReturnLocal(inst.r#type.0))
            } else {
                Some(TermKey::ReturnValue(inst.r#type.0, v.kind.0, v.index))
            }
        }
        Opcode::Unreachable => Some(TermKey::Unreachable),
        Opcode::Jump => {
            let target = inst.ops[0].index;
            if target == b {
                None
            } else {
                Some(TermKey::Jump(target))
            }
        }
        Opcode::Branch => {
            let t = inst.ops[1].index;
            let f = inst.ops[2].index;
            if t == b || f == b {
                None
            } else {
                Some(TermKey::Branch(t, f, inst.sub))
            }
        }
        _ => None,
    }
}

fn mergeable_instruction(inst: &Instruction) -> bool {
    inst.op != Opcode::Phi
        && inst.op != Opcode::Asm
        && !is_stack_instruction(inst.op)
        && !is_eh_instruction(inst.op)
}

#[derive(Clone, Copy)]
struct SuffixMatch {
    len: usize,
    has_call: bool,
}

#[allow(clippy::too_many_arguments)]
fn match_suffix(
    body: &FunctionBody,
    a: BlockId,
    ia_list: &[InstId],
    b: BlockId,
    ib_list: &[InstId],
    def_block: &[BlockId],
    escaped_def: &[u8],
    pending: &mut Vec<(TempId, TempId)>,
) -> SuffixMatch {
    pending.clear();
    let max_len = ia_list.len().min(ib_list.len());
    let mut best = SuffixMatch {
        len: 0,
        has_call: false,
    };
    let mut has_call = false;

    for step in 0..max_len {
        let id_a = ia_list[ia_list.len() - 1 - step];
        let id_b = ib_list[ib_list.len() - 1 - step];
        let ia = &body.instructions[id_a as usize];
        let ib = &body.instructions[id_b as usize];

        if !mergeable_instruction(ia) || !mergeable_instruction(ib) {
            break;
        }
        if ia.op != ib.op
            || ia.sub != ib.sub
            || ia.r#type != ib.r#type
            || ia.flags != ib.flags
            || ia.immediate != ib.immediate
            || ia.extra_count != ib.extra_count
        {
            break;
        }
        if ia.op == Opcode::Call && !arg_facts_same(body, id_a, id_b) {
            break;
        }
        if (ia.result == kNoId) != (ib.result == kNoId) {
            break;
        }
        if ia.result != kNoId {
            if escaped_def[ia.result as usize] != 0
                || escaped_def[ib.result as usize] != 0
                || body.temps[ia.result as usize].r#type != body.temps[ib.result as usize].r#type
            {
                break;
            }
            let mut bad = false;
            let mut matched_idx = None;
            for (idx, &(pa, pb)) in pending.iter().enumerate() {
                if pa == ia.result || pb == ib.result {
                    if pa == ia.result && pb == ib.result {
                        matched_idx = Some(idx);
                    } else {
                        bad = true;
                        break;
                    }
                }
            }
            if bad {
                break;
            }
            if let Some(idx) = matched_idx {
                pending.swap_remove(idx);
            }
        }

        let mut operands_ok = true;
        let mut check_pair = |va: Value, vb: Value| -> bool {
            if values_same_external(body, va, vb) {
                return true;
            }
            if va.is(ValueKind::Temp)
                && vb.is(ValueKind::Temp)
                && def_block[va.index as usize] == a
                && def_block[vb.index as usize] == b
                && escaped_def[va.index as usize] == 0
                && escaped_def[vb.index as usize] == 0
                && body.temps[va.index as usize].r#type == body.temps[vb.index as usize].r#type
            {
                for &(pa, pb) in pending.iter() {
                    if pa == va.index || pb == vb.index {
                        return pa == va.index && pb == vb.index;
                    }
                }
                pending.push((va.index, vb.index));
                return true;
            }
            false
        };

        for k in 0..3 {
            if !check_pair(ia.ops[k], ib.ops[k]) {
                operands_ok = false;
                break;
            }
        }
        if operands_ok && ia.extra_count != 0 {
            let ea = ia.extra_first as usize;
            let eb = ib.extra_first as usize;
            for k in 0..ia.extra_count as usize {
                if !check_pair(body.operands[ea + k], body.operands[eb + k]) {
                    operands_ok = false;
                    break;
                }
            }
        }
        if !operands_ok {
            break;
        }
        if ia.op == Opcode::Call {
            has_call = true;
        }
        if pending.is_empty() {
            best = SuffixMatch {
                len: step + 1,
                has_call,
            };
        }
    }
    best
}

fn block_has_phi(body: &FunctionBody, b: BlockId) -> bool {
    let first = body.blocks[b as usize].first;
    first != kNoId && body.instructions[first as usize].op == Opcode::Phi
}

fn replace_suffix_with_jump(
    body: &mut FunctionBody,
    b: BlockId,
    keep_last: InstId,
    target: BlockId,
    location: u32,
) -> Result<(), BadAlloc> {
    let drop_first = if keep_last == kNoId {
        body.blocks[b as usize].first
    } else {
        body.instructions[keep_last as usize].next
    };
    let mut cur = drop_first;
    while cur != kNoId {
        let next = body.instructions[cur as usize].next;
        body.instructions[cur as usize].next = kNoId;
        cur = next;
    }
    if keep_last == kNoId {
        body.blocks[b as usize].first = kNoId;
        body.blocks[b as usize].last = kNoId;
    } else {
        body.instructions[keep_last as usize].next = kNoId;
        body.blocks[b as usize].last = keep_last;
    }
    let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
    jump.ops[0] = Value::block(target);
    jump.location = location;
    let jump_id = append_instruction(body, jump)?;
    insert_after(body, b, keep_last, jump_id);
    Ok(())
}

fn remove_phi_edges_for_term(body: &mut FunctionBody, term: &Instruction, pred: BlockId) {
    match term.op {
        Opcode::Jump => remove_phi_pred_in_succ(body, term.ops[0].index, pred),
        Opcode::Branch => {
            let t = term.ops[1].index;
            let f = term.ops[2].index;
            remove_phi_pred_in_succ(body, t, pred);
            if f != t {
                remove_phi_pred_in_succ(body, f, pred);
            }
        }
        _ => {}
    }
}

fn rename_phi_edges_for_term(
    body: &mut FunctionBody,
    term: &Instruction,
    from: BlockId,
    to: BlockId,
) {
    match term.op {
        Opcode::Jump => rename_phi_pred_in_succ(body, term.ops[0].index, from, to),
        Opcode::Branch => {
            let t = term.ops[1].index;
            let f = term.ops[2].index;
            rename_phi_pred_in_succ(body, t, from, to);
            if f != t {
                rename_phi_pred_in_succ(body, f, from, to);
            }
        }
        _ => {}
    }
}

fn calls_allowed_in_merge(body: &FunctionBody, term_op: Opcode) -> bool {
    !body.slots.is_empty() || term_op == Opcode::Unreachable
}

fn profitable_split(m: SuffixMatch, term_op: Opcode) -> bool {
    if m.len < 2 {
        return false;
    }
    m.len >= 3 || m.has_call || matches!(term_op, Opcode::Return | Opcode::Unreachable)
}

pub fn tail_merge(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if !context.body.code_labels.is_empty()
        || !context.program().debug.is_null()
        || context.body.layout.len() < 3
    {
        return Ok(false);
    }
    SCRATCH.with(|cell| {
        let mut guard = cell.borrow_mut();
        let scratch = &mut **guard;
        if !scratch.initialized {
            init_scratch_cold(scratch);
        }
        // Single fast pre-pass: reject EH functions and bail out immediately
        // if no two non-entry blocks share a mergeable terminator signature
        // and the kind of the instruction before it.  Two blocks merge as
        // wholes of one instruction each, or over a suffix that takes in the
        // instruction before the terminator, and match_suffix compares
        // those two by exactly the fields the key is made of.
        scratch.quick_keys.clear();
        let mut unsure = false;
        {
            let body = &*context.body;
            let entry = body.layout[0];
            for &b in &body.layout {
                let mut i = body.blocks[b as usize].first;
                let mut at = kNoId;
                let mut before = kNoId;
                while i != kNoId {
                    if is_eh_instruction(body.instructions[i as usize].op) {
                        return Ok(false);
                    }
                    before = at;
                    at = i;
                    i = body.instructions[i as usize].next;
                }
                if b == entry {
                    continue;
                }
                let last = body.blocks[b as usize].last;
                if last == kNoId {
                    continue;
                }
                let lead = if at != last {
                    // Not the list the terminator ends: no claim is made.
                    unsure = true;
                    Some(0u64)
                } else if before == kNoId {
                    Some(1u64)
                } else {
                    let inst = &body.instructions[before as usize];
                    mergeable_instruction(inst).then(|| {
                        let fields = u64::from(inst.op.0)
                            | (u64::from(inst.sub) << 8)
                            | (u64::from(inst.flags) << 16)
                            | (u64::from(inst.extra_count) << 32);
                        (fields
                            ^ inst.r#type.0.wrapping_mul(0x9e37_79b9_7f4a_7c15)
                            ^ (inst.immediate as u64)
                                .wrapping_mul(0xc2b2_ae3d_27d4_eb4f)
                                .rotate_left(31))
                            | 2
                    })
                };
                let Some(lead) = lead else {
                    continue;
                };
                let term = &body.instructions[last as usize];
                let qk = match term.op {
                    Opcode::Return => Some((0u8, 0u32, 0u32, lead)),
                    Opcode::Unreachable => Some((1u8, 0u32, 0u32, lead)),
                    Opcode::Jump => Some((2u8, term.ops[0].index, 0u32, lead)),
                    Opcode::Branch => Some((
                        3u8.wrapping_add(term.sub),
                        term.ops[1].index,
                        term.ops[2].index,
                        lead,
                    )),
                    _ => None,
                };
                if let Some(k) = qk {
                    vector::push(&mut scratch.quick_keys, k)?;
                }
            }
        }
        if scratch.quick_keys.len() < 2 {
            return Ok(false);
        }
        scratch.quick_keys.sort_unstable();
        let has_dup = scratch.quick_keys.windows(2).any(|w| w[0] == w[1]);
        if !has_dup && !unsure {
            return Ok(false);
        }

        context.ensure_cfg()?;
        let initial_blocks = context.body.blocks.len();
        vector::assign(&mut scratch.reachable, initial_blocks, 0u8)?;
        for &b in &context.cfg.rpo {
            if (b as usize) < scratch.reachable.len() {
                scratch.reachable[b as usize] = 1;
            }
        }
        compute_cycle_blocks(&context.cfg, initial_blocks, scratch)?;

        let mut any_changed = false;

        for _round in 0..kMaxTailRounds {
            let block_count = context.body.blocks.len();
            let temp_count = context.body.temps.len();
            if scratch.in_cycle.len() < block_count {
                vector::resize(&mut scratch.in_cycle, block_count, 0u8)?;
            }
            if scratch.reachable.len() < block_count {
                vector::resize(&mut scratch.reachable, block_count, 1u8)?;
            }
            vector::assign(&mut scratch.def_block, temp_count, kNoId)?;
            vector::assign(&mut scratch.escaped_def, temp_count, 0u8)?;
            vector::assign(&mut scratch.dead, block_count, 0u8)?;
            vector::assign(&mut scratch.touched, block_count, 0u8)?;
            vector::assign(&mut scratch.remap, block_count, kNoId)?;
            vector::assign(&mut scratch.inst_offsets, block_count * 2, 0u32)?;
            scratch.inst_ids.clear();
            scratch.inputs.forget();

            let entry = context.body.layout[0];
            {
                let body = &*context.body;
                for &b in &body.layout {
                    let start = scratch.inst_ids.len() as u32;
                    let mut i = body.blocks[b as usize].first;
                    while i != kNoId {
                        let inst = &body.instructions[i as usize];
                        vector::push(&mut scratch.inst_ids, i)?;
                        if inst.result != kNoId {
                            scratch.def_block[inst.result as usize] = b;
                        }
                        i = inst.next;
                    }
                    let end = scratch.inst_ids.len() as u32;
                    scratch.inst_offsets[b as usize * 2] = start;
                    scratch.inst_offsets[b as usize * 2 + 1] = end;
                }
                for &b in &body.layout {
                    let s = scratch.inst_offsets[b as usize * 2] as usize;
                    let e = scratch.inst_offsets[b as usize * 2 + 1] as usize;
                    for &id in &scratch.inst_ids[s..e] {
                        let inst = &body.instructions[id as usize];
                        let Ok(()) = for_each_operand_const(body, inst, |v| {
                            if v.is(ValueKind::Temp) && v.index >= body.parameter_count {
                                let db = scratch.def_block[v.index as usize];
                                if db != kNoId && db != b {
                                    scratch.escaped_def[v.index as usize] = 1;
                                }
                            }
                            Ok::<(), std::convert::Infallible>(())
                        });
                    }
                }
            }

            // Group eligible acyclic non-entry blocks by sorted terminator key.
            scratch.keyed.clear();
            {
                let body = &*context.body;
                for (position, &b) in body.layout.iter().enumerate() {
                    let s = scratch.inst_offsets[b as usize * 2];
                    let e = scratch.inst_offsets[b as usize * 2 + 1];
                    if b == entry
                        || scratch.reachable[b as usize] == 0
                        || scratch.in_cycle[b as usize] != 0
                        || s == e
                    {
                        continue;
                    }
                    let Some(key) = term_key(body, b, &scratch.def_block) else {
                        continue;
                    };
                    // Forward references can change block IDs when LowIR is read
                    // back. Keep the first matching tail in layout order so its
                    // debug locations survive both compilation paths.
                    vector::push(&mut scratch.keyed, (key, position as u32))?;
                }
            }
            if scratch.keyed.len() < 2 {
                break;
            }
            scratch.keyed.sort_unstable();

            if merge_whole_blocks(context, scratch)? {
                any_changed = true;
                continue;
            }

            if !plan_suffix_splits(context, scratch)? {
                break;
            }

            // Apply Phase B suffix splits.
            if !scratch.split_actions.is_empty() {
                let body = &mut *context.body;
                for idx in 0..scratch.split_actions.len() {
                    let (anchor, p_start, p_end, len, anchor_whole) = scratch.split_actions[idx];
                    let anc_s = scratch.inst_offsets[anchor as usize * 2] as usize;
                    let anc_e = scratch.inst_offsets[anchor as usize * 2 + 1] as usize;
                    let term_id = scratch.inst_ids[anc_e - 1];
                    let term = body.instructions[term_id as usize];
                    let loc = term.location;
                    let tail_block = if anchor_whole {
                        anchor
                    } else {
                        let tail = append_block(body, BlockKind::Split)?;
                        vector::push(&mut body.layout, tail)?;
                        vector::push(&mut scratch.in_cycle, 0u8)?;
                        vector::push(&mut scratch.reachable, 1u8)?;
                        let split_start = scratch.inst_ids[anc_e - len];
                        let keep_last = scratch.inst_ids[anc_e - len - 1];
                        let tail_last = body.blocks[anchor as usize].last;
                        body.blocks[tail as usize].first = split_start;
                        body.blocks[tail as usize].last = tail_last;
                        body.instructions[keep_last as usize].next = kNoId;
                        body.blocks[anchor as usize].last = keep_last;
                        let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
                        jump.ops[0] = Value::block(tail);
                        jump.location = loc;
                        let jump_id = append_instruction(body, jump)?;
                        insert_after(body, anchor, keep_last, jump_id);
                        rename_phi_edges_for_term(body, &term, anchor, tail);
                        tail
                    };
                    let _ = anc_s;
                    for pi in p_start..p_end {
                        let p = scratch.split_partners[pi];
                        let ps = scratch.inst_offsets[p as usize * 2] as usize;
                        let pe = scratch.inst_offsets[p as usize * 2 + 1] as usize;
                        let p_len = pe - ps;
                        let p_term = body.instructions[scratch.inst_ids[pe - 1] as usize];
                        let keep_last = if p_len > len {
                            scratch.inst_ids[pe - len - 1]
                        } else {
                            kNoId
                        };
                        remove_phi_edges_for_term(body, &p_term, p);
                        replace_suffix_with_jump(body, p, keep_last, tail_block, p_term.location)?;
                    }
                }
            }

            any_changed = true;
        }

        if any_changed {
            context.invalidate_cfg();
        }
        Ok(any_changed)
    })
}
fn merge_whole_blocks(
    context: &mut FunctionContext,
    scratch: &mut TailMergeScratch,
) -> Result<bool, BadAlloc> {
    let mut any_remap = false;
    scratch.split_partners.clear();
    scratch.split_actions.clear();

    // Phase A: whole-block deduplication (phi-free blocks only).
    {
        let body = &*context.body;
        let mut g_start = 0usize;
        while g_start < scratch.keyed.len() {
            let key = scratch.keyed[g_start].0;
            let mut g_end = g_start + 1;
            while g_end < scratch.keyed.len() && scratch.keyed[g_end].0 == key {
                g_end += 1;
            }
            if g_end - g_start >= 2 {
                scratch.reps.clear();
                for idx in g_start..g_end {
                    let b = body.layout[scratch.keyed[idx].1 as usize];
                    if scratch.dead[b as usize] != 0 || scratch.touched[b as usize] != 0 {
                        continue;
                    }
                    let b_has_phi = block_has_phi(body, b);
                    let mut merged_into = None;
                    if !b_has_phi {
                        let b_term = &body.instructions[body.blocks[b as usize].last as usize];
                        let bs = scratch.inst_offsets[b as usize * 2] as usize;
                        let be = scratch.inst_offsets[b as usize * 2 + 1] as usize;
                        let b_slice = &scratch.inst_ids[bs..be];
                        for &a in &scratch.reps {
                            let as_ = scratch.inst_offsets[a as usize * 2] as usize;
                            let ae = scratch.inst_offsets[a as usize * 2 + 1] as usize;
                            if ae - as_ != be - bs {
                                continue;
                            }
                            if !scratch.inputs.same_for_term(body, b_term, a, b)? {
                                continue;
                            }
                            let m = match_suffix(
                                body,
                                a,
                                &scratch.inst_ids[as_..ae],
                                b,
                                b_slice,
                                &scratch.def_block,
                                &scratch.escaped_def,
                                &mut scratch.pending,
                            );
                            if m.len == ae - as_
                                && (!m.has_call || calls_allowed_in_merge(body, b_term.op))
                            {
                                merged_into = Some(a);
                                break;
                            }
                        }
                    }
                    if let Some(a) = merged_into {
                        scratch.remap[b as usize] = a;
                        scratch.dead[b as usize] = 1;
                        any_remap = true;
                    } else if !b_has_phi && scratch.reps.len() < kMaxBucketCompare {
                        vector::push(&mut scratch.reps, b)?;
                    }
                }
            }
            g_start = g_end;
        }
    }

    // Apply Phase A redirects and start a clean next round before splitting.
    if any_remap {
        let body = &mut *context.body;
        for at in 0..body.layout.len() {
            let b = body.layout[at];
            if scratch.dead[b as usize] != 0 {
                continue;
            }
            let last = body.blocks[b as usize].last;
            if last == kNoId {
                continue;
            }
            let term = &mut body.instructions[last as usize];
            let operands = &mut body.operands;
            for_each_successor_mut(operands, term, |target| {
                let mapped = scratch.remap[*target as usize];
                if mapped != kNoId && mapped != *target {
                    *target = mapped;
                }
                Ok::<(), BadAlloc>(())
            })?;
        }
        for (b, &is_dead) in scratch.dead.iter().enumerate() {
            if is_dead != 0 {
                let last = body.blocks[b].last;
                if last != kNoId {
                    let term = body.instructions[last as usize];
                    remove_phi_edges_for_term(body, &term, b as BlockId);
                }
            }
        }
        body.layout.retain(|&b| scratch.dead[b as usize] == 0);
    }

    Ok(any_remap)
}
fn plan_suffix_splits(
    context: &mut FunctionContext,
    scratch: &mut TailMergeScratch,
) -> Result<bool, BadAlloc> {
    // Phase B: partial suffix splitting among live blocks in each bucket.
    {
        let body = &*context.body;
        let mut g_start = 0usize;
        while g_start < scratch.keyed.len() {
            let key = scratch.keyed[g_start].0;
            let mut g_end = g_start + 1;
            while g_end < scratch.keyed.len() && scratch.keyed[g_end].0 == key {
                g_end += 1;
            }
            if g_end - g_start >= 2 {
                scratch.live.clear();
                for idx in g_start..g_end {
                    let b = body.layout[scratch.keyed[idx].1 as usize];
                    if scratch.dead[b as usize] == 0 && scratch.touched[b as usize] == 0 {
                        vector::push(&mut scratch.live, b)?;
                    }
                }
                let live_len = scratch.live.len();
                for i in 0..live_len {
                    let a = scratch.live[i];
                    if scratch.touched[a as usize] != 0 || scratch.dead[a as usize] != 0 {
                        continue;
                    }
                    let a_term = &body.instructions[body.blocks[a as usize].last as usize];
                    let term_op = a_term.op;
                    let as_ = scratch.inst_offsets[a as usize * 2] as usize;
                    let ae = scratch.inst_offsets[a as usize * 2 + 1] as usize;
                    let a_len = ae - as_;
                    let a_has_phi = block_has_phi(body, a);

                    let mut best_len = 0usize;
                    let mut best_j = None;
                    let scan_end = (i + 1 + kMaxBucketCompare).min(live_len);
                    for j in (i + 1)..scan_end {
                        let b = scratch.live[j];
                        if scratch.touched[b as usize] != 0 || scratch.dead[b as usize] != 0 {
                            continue;
                        }
                        if !scratch.inputs.same_for_term(body, a_term, a, b)? {
                            continue;
                        }
                        let bs = scratch.inst_offsets[b as usize * 2] as usize;
                        let be = scratch.inst_offsets[b as usize * 2 + 1] as usize;
                        let b_len = be - bs;
                        let m = match_suffix(
                            body,
                            a,
                            &scratch.inst_ids[as_..ae],
                            b,
                            &scratch.inst_ids[bs..be],
                            &scratch.def_block,
                            &scratch.escaped_def,
                            &mut scratch.pending,
                        );
                        let b_has_phi = block_has_phi(body, b);
                        if (m.len == a_len && a_has_phi) || (m.len == b_len && b_has_phi) {
                            continue;
                        }
                        if m.len == a_len && m.len == b_len {
                            continue;
                        }
                        if m.has_call && !calls_allowed_in_merge(body, term_op) {
                            continue;
                        }
                        let ok = if m.len == a_len || m.len == b_len {
                            m.len >= 2
                        } else {
                            profitable_split(m, term_op)
                        };
                        if ok && m.len > best_len {
                            best_len = m.len;
                            best_j = Some(j);
                        }
                    }
                    let Some(first_j) = best_j else {
                        continue;
                    };

                    let first_b = scratch.live[first_j];
                    let first_b_len = (scratch.inst_offsets[first_b as usize * 2 + 1]
                        - scratch.inst_offsets[first_b as usize * 2])
                        as usize;
                    let (anchor, initial_partner) =
                        if first_b_len == best_len && !block_has_phi(body, first_b) {
                            (first_b, a)
                        } else {
                            (a, first_b)
                        };
                    let anc_s = scratch.inst_offsets[anchor as usize * 2] as usize;
                    let anc_e = scratch.inst_offsets[anchor as usize * 2 + 1] as usize;
                    let anchor_whole = (anc_e - anc_s) == best_len && !block_has_phi(body, anchor);
                    let anchor_term =
                        &body.instructions[body.blocks[anchor as usize].last as usize];

                    let p_start = scratch.split_partners.len();
                    vector::push(&mut scratch.split_partners, initial_partner)?;
                    scratch.touched[anchor as usize] = 1;
                    scratch.touched[initial_partner as usize] = 1;

                    for k in (i + 1)..live_len {
                        let c = scratch.live[k];
                        if scratch.touched[c as usize] != 0 || scratch.dead[c as usize] != 0 {
                            continue;
                        }
                        let cs = scratch.inst_offsets[c as usize * 2] as usize;
                        let ce = scratch.inst_offsets[c as usize * 2 + 1] as usize;
                        let c_len = ce - cs;
                        if c_len < best_len {
                            continue;
                        }
                        if c_len == best_len && block_has_phi(body, c) {
                            continue;
                        }
                        if !scratch.inputs.same_for_term(body, anchor_term, anchor, c)? {
                            continue;
                        }
                        let m = match_suffix(
                            body,
                            anchor,
                            &scratch.inst_ids[anc_s..anc_e],
                            c,
                            &scratch.inst_ids[cs..ce],
                            &scratch.def_block,
                            &scratch.escaped_def,
                            &mut scratch.pending,
                        );
                        if m.len >= best_len && !(c_len == best_len && !anchor_whole) {
                            let a_tail = &scratch.inst_ids[anc_e - best_len..anc_e];
                            let c_tail = &scratch.inst_ids[ce - best_len..ce];
                            let exact = match_suffix(
                                body,
                                anchor,
                                a_tail,
                                c,
                                c_tail,
                                &scratch.def_block,
                                &scratch.escaped_def,
                                &mut scratch.pending,
                            );
                            if exact.len == best_len {
                                if c_len == best_len && anchor_whole {
                                    continue;
                                }
                                vector::push(&mut scratch.split_partners, c)?;
                                scratch.touched[c as usize] = 1;
                            }
                        }
                    }
                    let p_end = scratch.split_partners.len();
                    vector::push(
                        &mut scratch.split_actions,
                        (anchor, p_start, p_end, best_len, anchor_whole),
                    )?;
                }
            }
            g_start = g_end;
        }
    }

    Ok(!scratch.split_actions.is_empty())
}

fn callee_param_does_not_escape(program: &Program, callee: SymbolId, arg_idx: usize) -> bool {
    let sym = &program.symbols[callee as usize];
    if sym.kind != SymbolKind::FunctionDefinition {
        return false;
    }
    let Some(body) = program.functions[sym.detail as usize].body.get() else {
        return false;
    };
    if arg_idx >= body.parameter_count as usize || body.instructions.len() > 256 {
        return false;
    }
    let mut tracked = vec![0u8; body.temps.len()];
    tracked[arg_idx] = 1;
    let is_tracked = |v: Value, tracked: &[u8]| -> bool {
        v.is(ValueKind::Temp)
            && (v.index as usize) < tracked.len()
            && tracked[v.index as usize] != 0
    };
    let mut changed = true;
    while changed {
        changed = false;
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                let mut uses = false;
                for k in 0..3 {
                    if is_tracked(inst.ops[k], &tracked) {
                        uses = true;
                    }
                }
                if !uses && inst.extra_count != 0 {
                    let s = inst.extra_first as usize;
                    for &v in &body.operands[s..s + inst.extra_count as usize] {
                        if is_tracked(v, &tracked) {
                            uses = true;
                            break;
                        }
                    }
                }
                if uses {
                    match inst.op {
                        Opcode::Load | Opcode::ZeroInit => {
                            if is_tracked(inst.ops[1], &tracked)
                                || is_tracked(inst.ops[2], &tracked)
                            {
                                return false;
                            }
                        }
                        Opcode::Store => {
                            if is_tracked(inst.ops[0], &tracked)
                                || is_tracked(inst.ops[2], &tracked)
                            {
                                return false;
                            }
                        }
                        Opcode::CopyObject => {
                            if is_tracked(inst.ops[2], &tracked) {
                                return false;
                            }
                        }
                        Opcode::Compare => {}
                        Opcode::Index => {
                            if is_tracked(inst.ops[1], &tracked)
                                || is_tracked(inst.ops[2], &tracked)
                            {
                                return false;
                            }
                            if inst.result != kNoId && tracked[inst.result as usize] == 0 {
                                tracked[inst.result as usize] = 1;
                                changed = true;
                            }
                        }
                        Opcode::Copy => {
                            if inst.result != kNoId && tracked[inst.result as usize] == 0 {
                                tracked[inst.result as usize] = 1;
                                changed = true;
                            }
                        }
                        _ => return false,
                    }
                }
                i = inst.next;
            }
        }
    }
    true
}

fn find_exclusive_indirect_result(context: &FunctionContext) -> TempId {
    let program = context.program();
    let body = &*context.body;
    let function = &program.functions[program.symbols[context.symbol as usize].detail as usize];
    let sig = &program.signatures[function.signature as usize];
    let first = sig.first_parameter as usize;
    let mut ret = kNoId;
    let mut p = 0u32;
    while p < sig.parameter_count && p < body.parameter_count {
        if program.parameters[first + p as usize].metadata.pass == PPM_INDIRECT_RESULT {
            ret = p;
        }
        p = p.wrapping_add(1);
    }
    if ret == kNoId {
        return kNoId;
    }
    let ret_val = Value::temp(ret);
    for &b in &body.layout {
        let last = body.blocks[b as usize].last;
        let is_ret_block = last != kNoId && body.instructions[last as usize].op == Opcode::Return;
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            let mut uses = false;
            let Ok(()) = for_each_operand_const(body, inst, |v| {
                if *v == ret_val {
                    uses = true;
                }
                Ok::<(), std::convert::Infallible>(())
            });
            if uses {
                let ok = is_ret_block
                    && inst.op == Opcode::CopyObject
                    && inst.ops[1] == ret_val
                    && inst.ops[0] != ret_val
                    && inst.next == last;
                if !ok {
                    return kNoId;
                }
            }
            i = inst.next;
        }
    }
    ret
}

fn final_call(
    body: &FunctionBody,
    b: BlockId,
    b_insts: &mut Vec<InstId>,
) -> Result<Option<usize>, BadAlloc> {
    b_insts.clear();
    let mut cur = body.blocks[b as usize].first;
    let mut last_call_pos = None;
    while cur != kNoId {
        if body.instructions[cur as usize].op == Opcode::Call {
            last_call_pos = Some(b_insts.len());
        }
        vector::push(b_insts, cur)?;
        cur = body.instructions[cur as usize].next;
    }
    Ok(last_call_pos)
}
fn hoist_return_reads(
    context: &mut FunctionContext,
    ret_param: TempId,
    slots: &ReturnSlots,
) -> Result<(), BadAlloc> {
    let ReturnSlots {
        slot_owner,
        temp_slot,
        temp_block,
    } = slots;
    let mut b_insts = Vec::new();
    let layout_len = context.body.layout.len();
    let entry = context.body.layout[0];
    for li in 0..layout_len {
        let b = context.body.layout[li];
        if b == entry {
            continue;
        }
        let last = context.body.blocks[b as usize].last;
        if last == kNoId || context.body.instructions[last as usize].op != Opcode::Return {
            continue;
        }
        let last_call_pos = final_call(&context.body, b, &mut b_insts)?;
        let Some(last_call_pos) = last_call_pos else {
            continue;
        };
        let post_start = last_call_pos + 1;
        let post_end = b_insts.len() - 1; // index of Return
        if post_start >= post_end {
            continue;
        }

        let splice_anchor = {
            let program = context.program();
            let body = &*context.body;
            let ret_inst = &body.instructions[b_insts[post_end] as usize];
            let slot_of = |v: Value| -> SlotId {
                if v.is(ValueKind::Slot) {
                    v.index
                } else if v.is(ValueKind::Temp) && (v.index as usize) < temp_slot.len() {
                    temp_slot[v.index as usize]
                } else {
                    kNoId
                }
            };
            let mut target_slot = kNoId;
            let mut post_ok = true;
            let mut post_defs = Vec::new();
            if ret_inst.r#type.is_void() {
                if ret_param == kNoId {
                    post_ok = false;
                } else {
                    let copy_inst = &body.instructions[b_insts[post_end - 1] as usize];
                    if copy_inst.op != Opcode::CopyObject
                        || copy_inst.ops[1] != Value::temp(ret_param)
                    {
                        post_ok = false;
                    } else {
                        target_slot = slot_of(copy_inst.ops[0]);
                        if target_slot == kNoId {
                            post_ok = false;
                        }
                    }
                    if post_ok {
                        for &id in &b_insts[post_start..post_end - 1] {
                            let inst = &body.instructions[id as usize];
                            if !matches!(inst.op, Opcode::Addr | Opcode::Index | Opcode::Copy)
                                || slot_of(inst.ops[0]) != target_slot
                            {
                                post_ok = false;
                                break;
                            }
                            if inst.result != kNoId {
                                vector::push(&mut post_defs, inst.result)?;
                            }
                        }
                    }
                }
            } else if !ret_inst.r#type.is_object() {
                for &id in &b_insts[post_start..post_end] {
                    let inst = &body.instructions[id as usize];
                    let ok_op = match inst.op {
                        Opcode::Addr => {
                            if inst.ops[0].is(ValueKind::Slot) {
                                let s = inst.ops[0].index;
                                if target_slot == kNoId {
                                    target_slot = s;
                                }
                                s == target_slot
                            } else {
                                false
                            }
                        }
                        Opcode::Load => {
                            if inst.flags & IF_VOLATILE.0 != 0 {
                                false
                            } else {
                                let s = slot_of(inst.ops[0]);
                                if s == kNoId {
                                    false
                                } else {
                                    if target_slot == kNoId {
                                        target_slot = s;
                                    }
                                    s == target_slot
                                }
                            }
                        }
                        Opcode::Index | Opcode::Convert | Opcode::Binary | Opcode::Copy => true,
                        _ => false,
                    };
                    if !ok_op {
                        post_ok = false;
                        break;
                    }
                    if inst.result != kNoId {
                        vector::push(&mut post_defs, inst.result)?;
                    }
                }
                if target_slot == kNoId {
                    post_ok = false;
                }
            } else {
                post_ok = false;
            }

            if post_ok && slot_owner[target_slot as usize] == b {
                let mut last_s_pos = None;
                for (pos, &id) in b_insts[..post_start].iter().enumerate() {
                    let inst = &body.instructions[id as usize];
                    let mut touches = false;
                    let Ok(()) = for_each_operand_const(body, inst, |v| {
                        if slot_of(*v) == target_slot {
                            touches = true;
                        }
                        Ok::<(), std::convert::Infallible>(())
                    });
                    if touches {
                        last_s_pos = Some(pos);
                    }
                }
                if let Some(anchor_pos) = last_s_pos
                    && anchor_pos < last_call_pos
                {
                    // Verify target_slot did not escape in 0..=anchor_pos, and post
                    // does not depend on any temp defined in (anchor_pos+1)..post_start.
                    let mut safe = true;
                    for &id in &b_insts[..=anchor_pos] {
                        let inst = &body.instructions[id as usize];
                        let mut touches = false;
                        let Ok(()) = for_each_operand_const(body, inst, |v| {
                            if slot_of(*v) == target_slot {
                                touches = true;
                            }
                            Ok::<(), std::convert::Infallible>(())
                        });
                        if !touches {
                            continue;
                        }
                        let ok_use = match inst.op {
                            Opcode::Addr
                            | Opcode::Index
                            | Opcode::Copy
                            | Opcode::Load
                            | Opcode::CopyObject
                            | Opcode::ZeroInit => true,
                            Opcode::Store => slot_of(inst.ops[0]) != target_slot,
                            Opcode::Call => {
                                if !inst.ops[0].is(ValueKind::Symbol) {
                                    false
                                } else {
                                    let callee = inst.ops[0].index;
                                    let s = inst.extra_first as usize;
                                    let mut args_ok = true;
                                    for k in 0..inst.extra_count as usize {
                                        if slot_of(body.operands[s + k]) == target_slot
                                            && !callee_param_does_not_escape(program, callee, k)
                                        {
                                            args_ok = false;
                                            break;
                                        }
                                    }
                                    args_ok
                                }
                            }
                            _ => false,
                        };
                        if !ok_use {
                            safe = false;
                            break;
                        }
                    }
                    if safe {
                        for &id in &b_insts[post_start..post_end] {
                            let inst = &body.instructions[id as usize];
                            let Ok(()) = for_each_operand_const(body, inst, |v| {
                                if v.is(ValueKind::Temp)
                                    && (v.index as usize) < temp_block.len()
                                    && temp_block[v.index as usize] == b
                                    && !post_defs.contains(&v.index)
                                {
                                    let def_id = body.temps[v.index as usize].def;
                                    let ok_pos = b_insts[..=anchor_pos].contains(&def_id);
                                    if !ok_pos {
                                        safe = false;
                                    }
                                }
                                Ok::<(), std::convert::Infallible>(())
                            });
                            if !safe {
                                break;
                            }
                        }
                    }
                    if safe { Some(anchor_pos) } else { None }
                } else {
                    None
                }
            } else {
                None
            }
        };

        if let Some(anchor_pos) = splice_anchor {
            let anchor_id = b_insts[anchor_pos];
            let first_p = b_insts[post_start];
            let last_p = b_insts[post_end - 1];
            let prev_of_post = b_insts[post_start - 1];
            let ret_id = b_insts[post_end];
            let body = &mut *context.body;
            let after_anchor = body.instructions[anchor_id as usize].next;
            body.instructions[prev_of_post as usize].next = ret_id;
            body.instructions[anchor_id as usize].next = first_p;
            body.instructions[last_p as usize].next = after_anchor;
        }
    }

    Ok(())
}
fn return_slot_owners(context: &FunctionContext) -> Result<ReturnSlots, BadAlloc> {
    let slot_count = context.body.slots.len();
    let temp_count = context.body.temps.len();
    let mut slot_owner = Vec::new();
    vector::assign(&mut slot_owner, slot_count, kNoId)?;
    let mut temp_slot = Vec::new();
    vector::assign(&mut temp_slot, temp_count, kNoId)?;
    let mut temp_block = Vec::new();
    vector::assign(&mut temp_block, temp_count, kNoId)?;
    let mark_slot = |slot_owner: &mut [u32], s: SlotId, b: BlockId| {
        let cur = slot_owner[s as usize];
        if cur == kNoId {
            slot_owner[s as usize] = b;
        } else if cur != b {
            slot_owner[s as usize] = u32::MAX;
        }
    };
    {
        let body = &*context.body;
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                if inst.result != kNoId {
                    temp_block[inst.result as usize] = b;
                    if inst.op == Opcode::Addr && inst.ops[0].is(ValueKind::Slot) {
                        temp_slot[inst.result as usize] = inst.ops[0].index;
                    } else if matches!(inst.op, Opcode::Index | Opcode::Copy)
                        && inst.ops[0].is(ValueKind::Temp)
                        && (inst.ops[0].index as usize) < temp_slot.len()
                    {
                        let s = temp_slot[inst.ops[0].index as usize];
                        if s != kNoId {
                            temp_slot[inst.result as usize] = s;
                        }
                    }
                }
                let Ok(()) = for_each_operand_const(body, inst, |v| {
                    if v.is(ValueKind::Slot) {
                        mark_slot(&mut slot_owner, v.index, b);
                    } else if v.is(ValueKind::Temp) && (v.index as usize) < temp_slot.len() {
                        let s = temp_slot[v.index as usize];
                        if s != kNoId {
                            mark_slot(&mut slot_owner, s, b);
                        }
                    }
                    Ok::<(), std::convert::Infallible>(())
                });
                i = inst.next;
            }
        }
    }

    Ok(ReturnSlots {
        slot_owner,
        temp_slot,
        temp_block,
    })
}
struct ReturnSlots {
    slot_owner: Vec<BlockId>,
    temp_slot: Vec<SlotId>,
    temp_block: Vec<BlockId>,
}
/// Pre-inlining O3 tail-merge wrapper: hoists local return-slot reads/copies
/// above trailing destructor calls and unifies differing scalar return values
/// through one temporary slot so `tail_merge` collapses O(N^2) early-exit drop
/// ladders into O(N) before inlining expands leaf destructors.
/// Returns `(tail_merged, created_shared_slot)`.
pub fn tail_merge_pre_inline(context: &mut FunctionContext) -> Result<(bool, bool), BadAlloc> {
    if !context.body.code_labels.is_empty()
        || !context.program().debug.is_null()
        || context.body.layout.len() < 4
    {
        return Ok((false, false));
    }
    let mut has_eh_or_stack = false;
    let mut call_returns = 0u32;
    {
        let body = &*context.body;
        let entry = body.layout[0];
        for &b in &body.layout {
            let mut block_has_call = false;
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let op = body.instructions[i as usize].op;
                if is_eh_instruction(op) || is_stack_instruction(op) {
                    has_eh_or_stack = true;
                    break;
                }
                if op == Opcode::Call {
                    block_has_call = true;
                }
                i = body.instructions[i as usize].next;
            }
            if has_eh_or_stack {
                break;
            }
            if b != entry && block_has_call {
                let last = body.blocks[b as usize].last;
                if last != kNoId && body.instructions[last as usize].op == Opcode::Return {
                    call_returns = call_returns.wrapping_add(1);
                }
            }
        }
    }
    if has_eh_or_stack {
        return Ok((false, false));
    }
    if call_returns < 2 || context.body.slots.is_empty() {
        let merged = tail_merge(context)?;
        return Ok((merged, false));
    }

    let ret_param = find_exclusive_indirect_result(context);

    // Step 1: Hoist post-call local return-slot reads or indirect-result copies
    // above trailing destructor calls in return blocks.
    {
        let slots = return_slot_owners(context)?;

        hoist_return_reads(context, ret_param, &slots)?;
    }

    // Step 2: Unify differing scalar return values across non-entry blocks that
    // have trailing calls before Return so tail_merge can merge across Ok/Err.
    let mut created_shared_slot = false;
    {
        let body = &*context.body;
        let entry = body.layout[0];
        let mut ret_ty = Type::scalar(TypeKind::Void);
        let mut eligible: Vec<(BlockId, InstId, Value, InstId)> = Vec::new();
        for &b in &body.layout {
            if b == entry {
                continue;
            }
            let last = body.blocks[b as usize].last;
            if last == kNoId {
                continue;
            }
            let ret_inst = &body.instructions[last as usize];
            if ret_inst.op != Opcode::Return
                || ret_inst.r#type.is_void()
                || ret_inst.r#type.is_object()
                || ret_inst.r#type.is_vector()
                || ret_inst.r#type.kind() == TypeKind::F80
                || ret_inst.ops[0].is(ValueKind::None)
            {
                continue;
            }
            if ret_ty.is_void() {
                ret_ty = ret_inst.r#type;
            } else if ret_ty != ret_inst.r#type {
                continue;
            }
            let val = ret_inst.ops[0];
            let mut anchor = kNoId;
            let mut cur = body.blocks[b as usize].first;
            let mut saw_val_def = false;
            let mut local_def = false;
            if val.is(ValueKind::Temp) && val.index >= body.parameter_count {
                let def_id = body.temps[val.index as usize].def;
                if def_id != kNoId {
                    let mut scan = cur;
                    while scan != kNoId {
                        if scan == def_id {
                            local_def = true;
                            break;
                        }
                        scan = body.instructions[scan as usize].next;
                    }
                }
            }
            if local_def {
                anchor = body.temps[val.index as usize].def;
                saw_val_def = true;
            } else {
                while cur != kNoId && body.instructions[cur as usize].op == Opcode::Phi {
                    anchor = cur;
                    cur = body.instructions[cur as usize].next;
                }
            }
            let mut check = if anchor == kNoId {
                body.blocks[b as usize].first
            } else {
                body.instructions[anchor as usize].next
            };
            let mut has_trailing_call = false;
            while check != kNoId && check != last {
                if body.instructions[check as usize].op == Opcode::Call {
                    has_trailing_call = true;
                    break;
                }
                check = body.instructions[check as usize].next;
            }
            let _ = saw_val_def;
            if has_trailing_call {
                vector::push(&mut eligible, (b, anchor, val, last))?;
            }
        }
        let differs = eligible.len() >= 2
            && !eligible
                .windows(2)
                .all(|w| values_same_external(body, w[0].2, w[1].2));
        if differs {
            let body = &mut *context.body;
            let shared_slot = body.slots.len() as u32;
            vector::push(
                &mut body.slots,
                Slot {
                    name: 0,
                    kind: SlotKind::Demote,
                    index: 0,
                    reserved: 0,
                    r#type: ret_ty,
                },
            )?;
            for &(b, anchor, val, ret_id) in &eligible {
                let loc = body.instructions[ret_id as usize].location;
                let mut st = make_instruction(Opcode::Store, ret_ty);
                st.ops[0] = val;
                st.ops[1] = Value::slot(shared_slot);
                st.location = loc;
                let st_id = append_instruction(body, st)?;
                insert_after(body, b, anchor, st_id);

                let before_ret = previous_in_block(body, b, ret_id);
                let mut ld = make_instruction(Opcode::Load, ret_ty);
                ld.ops[0] = Value::slot(shared_slot);
                ld.location = loc;
                let ld_id = append_instruction(body, ld)?;
                let loaded = append_temp(body, ret_ty, ld_id)?;
                body.instructions[ld_id as usize].result = loaded;
                insert_after(body, b, before_ret, ld_id);
                body.instructions[ret_id as usize].ops[0] = Value::temp(loaded);
            }
            created_shared_slot = true;
        }
    }

    let merged = tail_merge(context)?;
    Ok((merged, created_shared_slot))
}
