use super::block_placement_h::{
    PlacingFrequency, block_frequencies_scoped, place_blocks, place_cold_blocks,
};
use super::function_selector_h::Selecting;
use super::lowir_instruction_h::kNoId;
use super::mir_cleanup_h::*;
use super::mir_h::*;
use super::shrink_wrap_h::shrink_wrap;
use crate::compat::{BadAlloc, vector};

const kUnresolved: u32 = 0xffffffff;
const kWalking: u32 = 0xfffffffe;
const kNoChainEnd: u32 = 0xfffffffd;

// Private accessor: all callers are dominated by layout_branches' initialized
// MIR contract; the only new instruction values are copies of initialized ones.
fn opcode(inst: &Inst) -> Op {
    inst.opcode()
}

fn branch_to(inst: &Inst, op: Op, block: u32) -> bool {
    opcode(inst) == op && inst.ops[0].kind == OperandKind::Label && inst.ops[0].symbol == block
}

const kShortTail: u32 = 16;
const kHotTailShare: u64 = 4;
fn shared_tail(f: &Function, b: u32) -> bool {
    let block = &f.blocks[b as usize];
    if b == 0 || block.landing || block.count < 2 {
        return false;
    }
    let mut count = 0;
    let mut last = Op::Nop;
    for i in block.first..block.first + block.count {
        let op = opcode(&f.insts[i as usize]);
        if op == Op::Nop {
            continue;
        }
        count += 1;
        if count > 64 {
            return false;
        }
        last = op;
        match op {
            Op::Mov
            | Op::Load
            | Op::Store
            | Op::Lea
            | Op::Add
            | Op::Sub
            | Op::And
            | Op::Or
            | Op::Xor
            | Op::Shl
            | Op::Shr
            | Op::Sar
            | Op::Cmp
            | Op::Test
            | Op::Setcc
            | Op::Movzx
            | Op::Sext
            | Op::Zext
            | Op::Jcc
            | Op::Jmp
            | Op::Ret
            | Op::Call
            | Op::Imul
            | Op::Neg
            | Op::Not
            | Op::Cqo
            | Op::Idiv
            | Op::Div
            | Op::Bsf
            | Op::Bsr
            | Op::Popcnt
            | Op::Rol
            | Op::Ror
            | Op::Cmov => {}
            _ => return false,
        }
    }
    count >= 2 && matches!(last, Op::Jmp | Op::Ret)
}
fn shared_operand(mut op: Operand, target: &[u32]) -> Operand {
    if op.kind == OperandKind::Label {
        op.symbol = target[op.symbol as usize];
    }
    op
}
fn tail_hash(f: &Function, block: &Block, target: &[u32]) -> u64 {
    let mut hash = 0u64;
    let mut add = |value: u64| {
        hash = (hash ^ value).wrapping_mul(1099511628211);
    };
    for i in block.first..block.first + block.count {
        let inst = &f.insts[i as usize];
        if opcode(inst) == Op::Nop {
            continue;
        }
        add(opcode(inst).0 as u64);
        add(inst.r#type.0 as u64);
        add(inst.type2.0 as u64);
        add(inst.sub as u64);
        add(inst.flags as u64);
        add(inst.aux as u64);
        add(inst.aux2 as u64);
        add(inst.eh as u64);
        add(inst.nops as u64);
        for k in 0..inst.nops as usize {
            let op = shared_operand(inst.ops[k], target);
            add(op.kind.0 as u64);
            add(op.access.0 as u64);
            match op.kind {
                OperandKind::None => {}
                OperandKind::Reg => add(op.reg as u64),
                OperandKind::Imm | OperandKind::FImm => {
                    add(op.r#type.0 as u64);
                    add(op.imm as u64);
                    add(op.imm_high as u64);
                }
                OperandKind::Mem => {
                    add(op.reg as u64);
                    add(op.index as u64);
                    add(op.scale as u64);
                    add(op.disp as u32 as u64);
                    add(op.symbol as u64);
                }
                OperandKind::Symbol => {
                    add(op.disp as u32 as u64);
                    add(op.symbol as u64);
                }
                OperandKind::Label => add(op.symbol as u64),
                _ => unreachable!(),
            }
        }
    }
    hash
}
fn same_tail(f: &Function, a: &Block, b: &Block, target: &[u32]) -> bool {
    let (mut i, mut j) = (a.first, b.first);
    loop {
        while i < a.first + a.count && opcode(&f.insts[i as usize]) == Op::Nop {
            i += 1;
        }
        while j < b.first + b.count && opcode(&f.insts[j as usize]) == Op::Nop {
            j += 1;
        }
        if i == a.first + a.count || j == b.first + b.count {
            return i == a.first + a.count && j == b.first + b.count;
        }
        let x = &f.insts[i as usize];
        i += 1;
        let y = &f.insts[j as usize];
        j += 1;
        if opcode(x) != opcode(y)
            || x.r#type != y.r#type
            || x.type2 != y.type2
            || x.sub != y.sub
            || x.flags != y.flags
            || x.aux != y.aux
            || x.aux2 != y.aux2
            || x.eh != y.eh
            || x.nops != y.nops
        {
            return false;
        }
        for n in 0..x.nops as usize {
            if x.ops[n].access != y.ops[n].access
                || shared_operand(x.ops[n], target) != shared_operand(y.ops[n], target)
            {
                return false;
            }
        }
    }
}
fn share_small_tails(
    f: &mut Function,
    end: &mut [u32],
    live: &[u8],
    frequency: &[u64],
) -> Result<(), BadAlloc> {
    if f.blocks.len() < 8
        || !f.eh.landings.is_empty()
        || f.eh_records_pushed
        || !f.code_labels.is_empty()
        || !f.assembly.is_null()
    {
        return Ok(());
    }
    let n = f.blocks.len() as u32;
    let mut target = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut target, n as usize, 0u32));
    for b in 0..n {
        target[b as usize] = if end[b as usize] == kNoChainEnd {
            b
        } else {
            end[b as usize]
        };
    }
    let mut tails =
        super::flat_map_h::FlatMap::<u64, u32, super::selector_state_h::WordKeyHash>::new();
    crate::compat::cpp_try!(tails.clear_expected(n as usize));
    let mut changed = false;
    let short_and_entered = |b: u32, target: &[u32]| {
        let block = &f.blocks[b as usize];
        if frequency.is_empty() || frequency[b as usize].wrapping_mul(kHotTailShare) < frequency[0]
        {
            return false;
        }
        let mut count = 0u32;
        for i in block.first..block.first + block.count {
            count += u32::from(opcode(&f.insts[i as usize]) != Op::Nop);
        }
        if count > kShortTail {
            return false;
        }
        let mut p = b;
        loop {
            let previous = p;
            p = p.wrapping_sub(1);
            if previous == 0 || (live[p as usize] != 0 && target[p as usize] == p) {
                break;
            }
        }
        if p >= b || f.blocks[p as usize].count == 0 {
            return false;
        }
        let before = &f.blocks[p as usize];
        let mut i = before.first + before.count;
        loop {
            let previous = i;
            i = i.wrapping_sub(1);
            if previous <= before.first || i.wrapping_add(2) < before.first + before.count {
                break;
            }
            let inst = &f.insts[i as usize];
            if matches!(opcode(inst), Op::Jmp | Op::Jcc)
                && inst.ops[0].kind == OperandKind::Label
                && target[inst.ops[0].symbol as usize] == b
            {
                return true;
            }
            if opcode(inst) != Op::Jmp {
                break;
            }
        }
        false
    };
    for b in (1..n).rev() {
        if live[b as usize] == 0 || target[b as usize] != b || !shared_tail(f, b) {
            continue;
        }
        let hash = tail_hash(f, &f.blocks[b as usize], &target);
        let previous = tails.find_mut(&hash).copied();
        if let Some(previous) = previous
            && same_tail(
                f,
                &f.blocks[b as usize],
                &f.blocks[previous as usize],
                &target,
            )
        {
            if short_and_entered(b, &target) {
                continue;
            }
            target[b as usize] = previous;
            changed = true;
        } else if previous.is_none() {
            crate::compat::cpp_try!(tails.insert(&hash, &b));
        }
    }
    if !changed {
        return Ok(());
    }
    for b in 0..n {
        target[b as usize] = target[target[b as usize] as usize];
    }
    for b in 0..n {
        let block = f.blocks[b as usize];
        if target[b as usize] != b {
            let defaults = Inst::default();
            let mut jump = Inst {
                op: Op::Jmp,
                nops: 1,
                ..defaults
            };
            jump.ops[0] = Operand::make_label(target[b as usize]);
            f.insts[block.first as usize] = jump;
            f.blocks[b as usize].count = 1;
        } else {
            for i in block.first..block.first + block.count {
                let inst = &mut f.insts[i as usize];
                for k in 0..inst.nops as usize {
                    inst.ops[k] = shared_operand(inst.ops[k], &target);
                }
                if opcode(inst) == Op::WideCmpBranch {
                    inst.aux = target[inst.aux as usize];
                }
            }
        }
    }
    for b in &mut f.jump_targets {
        *b = target[*b as usize];
    }
    for b in 0..n {
        if end[b as usize] != kNoChainEnd {
            end[b as usize] = target[b as usize];
        }
    }
    Ok(())
}
fn closes_range(f: &Function, block: &Block, index: u32, kept: u32, addressed: bool) -> bool {
    if addressed || block.count < 2 {
        return false;
    }
    let jcc = &f.insts[(block.first + block.count - 2) as usize];
    let jump = &f.insts[(block.first + block.count - 1) as usize];
    if opcode(jcc) != Op::Jcc
        || opcode(jump) != Op::Jmp
        || jcc.ops[0].kind != OperandKind::Label
        || jump.ops[0].kind != OperandKind::Label
    {
        return false;
    }
    let (a, b) = (jcc.ops[0].symbol, jump.ops[0].symbol);
    a < kept && b <= index && (a < b || a > index)
}

fn form_tail_jumps(f: &mut Function) -> u32 {
    if f.variadic || f.eh_records_pushed || (f.preserve_mask & kCallerSavedGprs) != 0 {
        return 0;
    }
    for inst in &f.insts {
        if matches!(
            opcode(inst),
            Op::StackAlloc | Op::StackSave | Op::StackRestore
        ) {
            return 0;
        }
        let mut k = 0;
        while k < inst.nops as usize && opcode(inst) != Op::Nop {
            let op = &inst.ops[k];
            let argument_area = (opcode(inst) == Op::Sub || opcode(inst) == Op::Add)
                && k == 0
                && inst.nops == 2
                && inst.ops[1].kind == OperandKind::Imm;
            if (opcode(inst) == Op::Lea
                && op.kind == OperandKind::Mem
                && (op.reg == kFrame || op.index == kFrame || op.reg == RSP || op.index == RSP))
                || (opcode(inst) != Op::Ret
                    && !argument_area
                    && op.kind == OperandKind::Reg
                    && op.reg == RSP)
            {
                return 0;
            }
            k += 1;
        }
    }
    let mut formed = 0u32;
    let mut b = 0u32;
    while (b as usize) < f.blocks.len() {
        let block = &mut f.blocks[b as usize];
        if block.count == 0 {
            b += 1;
            continue;
        }
        let last = block.first.wrapping_add(block.count).wrapping_sub(1);
        let (mut call, mut ret) = (kNoId, kNoId);
        if block.count >= 2
            && opcode(&f.insts[last as usize]) == Op::Ret
            && opcode(&f.insts[(last - 1) as usize]) == Op::Call
        {
            call = last - 1;
            ret = last;
        } else if block.count >= 2
            && opcode(&f.insts[last as usize]) == Op::Jmp
            && f.insts[last as usize].ops[0].kind == OperandKind::Label
            && opcode(&f.insts[(last - 1) as usize]) == Op::Call
        {
            let dest = f.insts[last as usize].ops[0].symbol as usize;
            if dest < f.blocks.len()
                && f.blocks[dest].count != 0
                && opcode(&f.insts[f.blocks[dest].first as usize]) == Op::Ret
            {
                call = last - 1;
                ret = f.blocks[dest].first;
            }
        } else if opcode(&f.insts[last as usize]) == Op::Call
            && ((b + 1) as usize) < f.blocks.len()
            && f.blocks[(b + 1) as usize].count != 0
            && opcode(&f.insts[f.blocks[(b + 1) as usize].first as usize]) == Op::Ret
        {
            call = last;
            ret = f.blocks[(b + 1) as usize].first;
        }
        if call == kNoId {
            b += 1;
            continue;
        }
        let r = f.insts[ret as usize];
        let c = &mut f.insts[call as usize];
        if r.flags & MF_FRAMELESS.0 != 0
            || (r.nops != 0
                && !(r.nops == 1
                    && r.ops[0].kind == OperandKind::Reg
                    && (r.ops[0].reg == RAX || r.ops[0].reg == XMM0)))
            || c.eh != 0
            || c.aux2 != 0
            || c.flags & (MF_STRLEN_PREFIX.0 | MF_NORETURN.0) != 0
        {
            b += 1;
            continue;
        }
        c.op = Op::TailJump;
        if call + 1 == last {
            f.blocks[b as usize].count -= 1;
        }
        formed = formed.wrapping_add(1);
        b += 1;
    }
    formed
}

// The block identity replaces the C++ reference into f.blocks so mutable
// instruction access never overlaps a mutable reference to the whole Function.
// Every caller supplies the same block whose tail is being laid out.
fn coalesce_return(f: &mut Function, b: u32, object_in_rax: bool) {
    let block = f.blocks[b as usize];
    let mut at = block.first.wrapping_add(block.count).wrapping_sub(1);
    let mut result = f.insts[at as usize];
    if object_in_rax && opcode(&result) == Op::Ret && result.nops == 0 {
        result.nops = 1;
        result.r#type = super::lowir_types_h::TypeKind::I64;
        result.ops[0] = Operand::make_reg(RAX);
    }
    let gpr = |op: &Operand| op.kind == OperandKind::Reg && op.reg < 16;
    let wide = |k| {
        k == super::lowir_types_h::TypeKind::Void
            || k == super::lowir_types_h::TypeKind::Ptr
            || k == super::lowir_types_h::TypeKind::I64
    };
    if opcode(&result) != Op::Ret
        || result.nops != 1
        || !gpr(&result.ops[0])
        || !wide(result.r#type)
    {
        return;
    }
    let mut work = 0;
    while at > block.first && work < 8 {
        at -= 1;
        let prior = &mut f.insts[at as usize];
        if opcode(prior) == Op::Nop {
            work += 1;
            continue;
        }
        let dst = result.ops[0].reg;
        if prior.nops != 2
            || !gpr(&prior.ops[0])
            || prior.ops[0].reg != dst
            || kCallerSavedGprs & (1u32 << dst) == 0
        {
            break;
        }
        if opcode(prior) == Op::Mov && wide(prior.r#type) && gpr(&prior.ops[1]) {
            result.ops[0] = prior.ops[1];
            prior.op = Op::Nop;
            prior.nops = 0;
            prior.ops[1] = Operand::default();
            prior.ops[0] = prior.ops[1];
            work += 1;
            continue;
        }
        let independent = opcode(prior) == Op::Lea
            || opcode(prior) == Op::Load
            || opcode(prior) == Op::Sext
            || opcode(prior) == Op::Zext
            || (opcode(prior) == Op::Mov
                && wide(prior.r#type)
                && prior.ops[1].kind == OperandKind::Imm);
        if dst != RAX && independent {
            result.ops[0] = Operand::make_reg(RAX);
            prior.ops[0] = result.ops[0];
        }
        break;
    }
    let mut end = block.first.wrapping_add(block.count).wrapping_sub(1);
    while end > block.first && opcode(&f.insts[(end - 1) as usize]) == Op::Nop {
        end -= 1;
    }
    f.insts[end as usize] = result;
    f.blocks[b as usize].count = end.wrapping_add(1).wrapping_sub(block.first);
}

impl<'q> Selecting<'q> {
    pub fn layout_branches(&mut self) -> Result<u32, BadAlloc> {
        let addressed = !self.output().code_labels.is_empty();
        let signature = self.signature();
        let object_in_rax = signature.result.is_object()
            && self.state_.entry_layout_.result == super::call_abi_h::ArgClass::Mixed
            && self.state_.entry_layout_.result_parts() == 1
            && self.state_.entry_layout_.result_parts_slice()[0].reg == RAX;
        // A single returning block has no edges to place, thread or
        // retarget. Keep the local simplifications and tail call checks.
        let f = self.output();
        if !addressed
            && let [block] = f.blocks.as_slice()
            && block.count != 0
            && !block.landing
            && f.eh.landings.is_empty()
            && f.jump_targets.is_empty()
            && f.assembly.is_null()
            && opcode(&f.insts[(block.first + block.count - 1) as usize]) == Op::Ret
        {
            let host = self.state_.eh_model_ == EhModel::Host;
            let f = self.out();
            drop_redundant_tests(f, true);
            let mut comparisons = 0;
            let mut extensions = false;
            for inst in &f.insts {
                match opcode(inst) {
                    Op::Cmp | Op::Test => comparisons += 1,
                    Op::Sext | Op::Zext => extensions = true,
                    _ => {}
                }
            }
            if extensions {
                drop_guarded_integer_extensions(f)?;
            }
            if comparisons >= 2 {
                drop_repeated_compares(f)?;
            }
            coalesce_return(f, 0, object_in_rax);
            f.branches_laid_out = true;
            let block = f.blocks[0];
            if host
                && block.count > 1
                && opcode(&f.insts[(block.first + block.count - 2) as usize]) == Op::Call
            {
                form_tail_jumps(f);
            }
            return Ok(f.blocks[0].count);
        }
        let copies = if self.output().cold {
            TailCopies::default()
        } else {
            let forward_tests = self.state_.level_ >= 3 && !self.state_.i386_;
            crate::compat::cpp_try!(duplicate_short_tails(self.out(), addressed, forward_tests))
        };
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.stats().rotated_loops = self
                .stats()
                .rotated_loops
                .wrapping_add(copies.rotations as u64);
            self.stats().dispatch_tails = self
                .stats()
                .dispatch_tails
                .wrapping_add(copies.dispatches as u64);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.stats()
                .rotated_loops
                .add_value(copies.rotations as u64);
            self.stats()
                .dispatch_tails
                .add_value(copies.dispatches as u64);
        }
        let copied = copies.rotations != 0 || copies.dispatches != 0;
        if !addressed {
            let program = self.program();
            crate::compat::cpp_try!(thread_decided_tests(self.out(), program));
            crate::compat::cpp_try!(hoist_edge_moves(self.out()));
            crate::compat::cpp_try!(place_blocks(self.out()));
            if self.state_.level_ >= 2 && self.state_.eh_model_ == EhModel::Host {
                form_tail_jumps(self.out());
            }
        } else {
            crate::compat::cpp_try!(place_cold_blocks(self.out()));
        }
        if (!addressed && crate::compat::cpp_try!(shrink_wrap(self.out()))) || copied {
            crate::compat::cpp_try!(forward_home_reloads(self.out()));
        }
        drop_redundant_tests(self.out(), true);
        if !addressed {
            crate::compat::cpp_try!(drop_guarded_integer_extensions(self.out()));
            crate::compat::cpp_try!(drop_repeated_compares(self.out()));
        }
        let (f, _, state) = self.out_stats_state();
        let blocks = f.blocks.len() as u32;
        let mut entries = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut entries,
            if addressed { blocks as usize } else { 0 },
            0u8
        ));
        for label in &f.code_labels {
            entries[label.block as usize] = 1;
        }
        let jump_only = |f: &Function, b: u32| {
            let block = &f.blocks[b as usize];
            b != 0
                && (!addressed || entries[b as usize] == 0)
                && block.count == 1
                && opcode(&f.insts[block.first as usize]) == Op::Jmp
        };
        let bare_returns = f.preserve_mask == 0 && f.stack_size == 0;
        let saves_past_one = f.preserve_mask & f.preserve_mask.wrapping_sub(1);
        let short_returns = f.omit_frame_pointer
            && !f.cold
            && f.preserve_mask & kCallerSavedGprs == 0
            && saves_past_one & saves_past_one.wrapping_sub(1) == 0;
        for b in 0..blocks {
            let block = f.blocks[b as usize];
            if block.count == 0 {
                continue;
            }
            let at = block.first.wrapping_add(block.count).wrapping_sub(1) as usize;
            if opcode(&f.insts[at]) == Op::Ret {
                coalesce_return(f, b, object_in_rax);
                continue;
            }
            if opcode(&f.insts[at]) != Op::Jmp || f.insts[at].ops[0].kind != OperandKind::Label {
                continue;
            }
            let mut t = f.insts[at].ops[0].symbol;
            let mut step = 0;
            while step < 4 && t < blocks && jump_only(f, t) {
                t = f.insts[f.blocks[t as usize].first as usize].ops[0].symbol;
                step += 1;
            }
            if t >= blocks
                || t == b
                || f.blocks[t as usize].count != 1
                || opcode(&f.insts[f.blocks[t as usize].first as usize]) != Op::Ret
            {
                continue;
            }
            let jcc = if block.count >= 2 {
                Some(f.insts[at - 1])
            } else {
                None
            };
            if jcc.is_some_and(|j| {
                opcode(&j) == Op::Jcc
                    && j.ops[0].kind == OperandKind::Label
                    && j.ops[0].symbol == b + 1
                    && !jump_only(f, b + 1)
            }) {
                f.insts[at].ops[0].symbol = t;
            } else if bare_returns
                || short_returns
                || f.insts[f.blocks[t as usize].first as usize].flags & MF_FRAMELESS.0 != 0
            {
                f.insts[at] = f.insts[f.blocks[t as usize].first as usize];
                coalesce_return(f, b, object_in_rax);
            }
        }
        let live = &mut state.layout_live_;
        crate::compat::cpp_try!(vector::assign(
            live,
            blocks as usize,
            if state.eh_model_ == EhModel::Host {
                0
            } else {
                1
            },
        ));
        if state.eh_model_ == EhModel::Host {
            crate::compat::cpp_try!(Self::mark_live_blocks(
                f,
                blocks,
                live,
                &mut state.layout_chain_
            ));
        }
        let end = &mut state.layout_map_;
        crate::compat::cpp_try!(vector::assign(end, blocks as usize, kUnresolved));
        for b in 0..blocks {
            let mut t = b;
            state.layout_chain_.clear();
            while end[t as usize] == kUnresolved && jump_only(f, t) {
                end[t as usize] = kWalking;
                crate::compat::cpp_try!(vector::push(&mut state.layout_chain_, t,));
                t = f.insts[f.blocks[t as usize].first as usize].ops[0].symbol;
            }
            let e = if end[t as usize] == kUnresolved {
                t
            } else if end[t as usize] == kWalking {
                kNoChainEnd
            } else {
                end[t as usize]
            };
            if end[t as usize] == kUnresolved {
                end[t as usize] = t;
            }
            for &c in &state.layout_chain_ {
                end[c as usize] = e;
            }
        }
        self.compact_branch_layout(blocks, addressed)
    }

    fn mark_live_blocks(
        f: &Function,
        blocks: u32,
        live: &mut Vec<u8>,
        work: &mut Vec<u32>,
    ) -> Result<(), BadAlloc> {
        work.clear();
        let reach = |live: &mut Vec<u8>, work: &mut Vec<u32>, b: u32| -> Result<(), BadAlloc> {
            if b < blocks && live[b as usize] == 0 {
                live[b as usize] = 1;
                crate::compat::cpp_try!(vector::push(work, b));
            }
            Ok(())
        };
        crate::compat::cpp_try!(reach(live, work, 0));
        for label in &f.code_labels {
            crate::compat::cpp_try!(reach(live, work, label.block));
        }
        for b in 0..blocks {
            if f.blocks[b as usize].landing {
                crate::compat::cpp_try!(reach(live, work, b));
            }
        }
        for landing in &f.eh.landings {
            if landing.pad != kNoId {
                crate::compat::cpp_try!(reach(live, work, landing.pad));
            }
            if landing.select != kNoId {
                crate::compat::cpp_try!(reach(live, work, landing.select));
            }
        }
        while !work.is_empty() {
            let b = *work.last().unwrap();
            work.pop();
            let block = &f.blocks[b as usize];
            let mut last = Op::Nop;
            let mut i = block.first;
            while i < block.first.wrapping_add(block.count) {
                let inst = &f.insts[i as usize];
                match opcode(inst) {
                    Op::Nop => {
                        i = i.wrapping_add(1);
                        continue;
                    }
                    Op::JumpTable | Op::IndirectJump => {
                        let mut k = inst.aux;
                        while k < inst.aux.wrapping_add(inst.aux2) {
                            crate::compat::cpp_try!(reach(live, work, f.jump_targets[k as usize],));
                            k = k.wrapping_add(1);
                        }
                    }
                    Op::WideCmpBranch | Op::Jcc | Op::Jmp | Op::EhPush => {
                        if opcode(inst) == Op::WideCmpBranch {
                            crate::compat::cpp_try!(reach(live, work, inst.aux));
                        }
                        for k in 0..inst.nops as usize {
                            if inst.ops[k].kind == OperandKind::Label {
                                crate::compat::cpp_try!(reach(live, work, inst.ops[k].symbol,));
                            }
                        }
                    }
                    _ => {}
                }
                last = opcode(inst);
                i = i.wrapping_add(1);
            }
            if !(last == Op::Jmp
                || last == Op::Ret
                || last == Op::TailJump
                || last == Op::JumpTable
                || last == Op::IndirectJump
                || last == Op::Trap
                || last == Op::Resume
                || last == Op::Throw)
            {
                crate::compat::cpp_try!(reach(live, work, b.wrapping_add(1)));
            }
        }

        Ok(())
    }

    fn compact_branch_layout(&mut self, blocks: u32, addressed: bool) -> Result<u32, BadAlloc> {
        let (f, stats, state) = self.out_stats_state();
        let live = &mut state.layout_live_;
        let end = &mut state.layout_map_;

        let frequency = &mut state.layout_frequency_;
        let mut placing = Vec::new();
        frequency.clear();
        let taken_odds = &mut state.layout_odds_;
        taken_odds.clear();
        if !addressed {
            crate::compat::cpp_try!(block_frequencies_scoped(
                f,
                frequency,
                Some(PlacingFrequency::Separate(&mut placing)),
                Some(taken_odds)
            ));
        }
        crate::compat::cpp_try!(share_small_tails(f, end, live, frequency));
        let ordered = if placing.is_empty() {
            &*frequency
        } else {
            &placing
        };
        let mut kept = 0u32;
        for b in 0..blocks {
            if end[b as usize] == kNoChainEnd {
                end[b as usize] = b;
            }
            if end[b as usize] == b && live[b as usize] != 0 {
                end[b as usize] = kept | 0x80000000;
                kept = kept.wrapping_add(1);
            }
        }
        let target = |b: u32| {
            let e = end[b as usize];
            if e & 0x80000000 != 0 {
                e & 0x7fffffff
            } else {
                end[e as usize] & 0x7fffffff
            }
        };
        for label in &mut f.code_labels {
            label.block = target(label.block);
        }
        for landing in &mut f.eh.landings {
            if landing.pad != kNoId {
                landing.pad = target(landing.pad);
            }
            if landing.select != kNoId {
                landing.select = target(landing.select);
            }
        }
        let mut index = 0u32;
        let mut laid_out = 0u32;
        for b in 0..blocks {
            if end[b as usize] & 0x80000000 == 0 {
                continue;
            }
            let mut block = f.blocks[b as usize];
            let mut colder_jcc = false;
            if block.count >= 2
                && opcode(&f.insts[block.first.wrapping_add(block.count).wrapping_sub(1) as usize])
                    == Op::Jmp
                && opcode(&f.insts[block.first.wrapping_add(block.count).wrapping_sub(2) as usize])
                    == Op::Jcc
                && (!frequency.is_empty() || addressed)
            {
                let a =
                    &f.insts[block.first.wrapping_add(block.count).wrapping_sub(2) as usize].ops[0];
                let j =
                    &f.insts[block.first.wrapping_add(block.count).wrapping_sub(1) as usize].ops[0];
                if a.kind == OperandKind::Label
                    && j.kind == OperandKind::Label
                    && a.symbol < blocks
                    && j.symbol < blocks
                {
                    let probability = f.insts[(block.first + block.count - 2) as usize].aux;
                    let odds = taken_odds.get(b as usize).copied().unwrap_or(0);
                    colder_jcc = if addressed {
                        probability > 0 && probability < 500
                    } else if odds != 0 && odds != 500 {
                        odds < 500
                    } else {
                        ordered[a.symbol as usize] < ordered[j.symbol as usize]
                    };
                }
            }
            let mut i = block.first;
            while i < block.first.wrapping_add(block.count) {
                let inst = &mut f.insts[i as usize];
                if opcode(inst) == Op::JumpTable || opcode(inst) == Op::IndirectJump {
                    let mut k = inst.aux;
                    while k < inst.aux.wrapping_add(inst.aux2) {
                        f.jump_targets[k as usize] = target(f.jump_targets[k as usize]);
                        k = k.wrapping_add(1);
                    }
                    i = i.wrapping_add(1);
                    continue;
                }
                if opcode(inst) != Op::Jmp
                    && opcode(inst) != Op::Jcc
                    && opcode(inst) != Op::WideCmpBranch
                    && opcode(inst) != Op::EhPush
                {
                    i = i.wrapping_add(1);
                    continue;
                }
                for k in 0..inst.nops as usize {
                    if inst.ops[k].kind == OperandKind::Label {
                        inst.ops[k].symbol = target(inst.ops[k].symbol);
                    }
                }
                if opcode(inst) == Op::WideCmpBranch {
                    inst.aux = target(inst.aux);
                }
                i = i.wrapping_add(1);
            }
            let next = if index.wrapping_add(1) < kept {
                index.wrapping_add(1)
            } else {
                kNoId
            };
            let mut count = block.count;
            if count != 0 {
                let at = block.first.wrapping_add(count).wrapping_sub(1) as usize;
                if branch_to(&f.insts[at], Op::Jmp, next) {
                    count -= 1;
                } else if opcode(&f.insts[at]) == Op::Jmp
                    && count >= 2
                    && branch_to(&f.insts[at - 1], Op::Jcc, next)
                {
                    f.insts[at - 1].sub = invert(Cond(f.insts[at - 1].sub)).0;
                    if f.insts[at - 1].aux > 0 && f.insts[at - 1].aux < 1000 {
                        f.insts[at - 1].aux = 1000 - f.insts[at - 1].aux;
                    }
                    f.insts[at - 1].ops[0] = f.insts[at].ops[0];
                    count -= 1;
                } else if (colder_jcc || closes_range(f, &block, index, kept, addressed))
                    && opcode(&f.insts[at]) == Op::Jmp
                    && count >= 2
                    && opcode(&f.insts[at - 1]) == Op::Jcc
                {
                    f.insts[at - 1].sub = invert(Cond(f.insts[at - 1].sub)).0;
                    if f.insts[at - 1].aux > 0 && f.insts[at - 1].aux < 1000 {
                        f.insts[at - 1].aux = 1000 - f.insts[at - 1].aux;
                    }
                    let saved = f.insts[at - 1].ops[0];
                    f.insts[at - 1].ops[0] = f.insts[at].ops[0];
                    f.insts[at].ops[0] = saved;
                }
                while count != 0
                    && branch_to(
                        &f.insts[block.first.wrapping_add(count).wrapping_sub(1) as usize],
                        Op::Jcc,
                        next,
                    )
                {
                    count -= 1;
                }
                #[cfg(not(feature = "telemetry-off"))]
                {
                    stats.layout_branches = stats
                        .layout_branches
                        .wrapping_add(block.count.wrapping_sub(count) as u64);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    stats
                        .layout_branches
                        .add_value(block.count.wrapping_sub(count) as u64);
                }
            }
            block.count = count;
            laid_out = laid_out.wrapping_add(count);
            f.blocks[index as usize] = block;
            index = index.wrapping_add(1);
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            stats.threaded_blocks = stats
                .threaded_blocks
                .wrapping_add(blocks.wrapping_sub(kept) as u64);
        }
        #[cfg(feature = "telemetry-off")]
        {
            stats
                .threaded_blocks
                .add_value(blocks.wrapping_sub(kept) as u64);
        }
        f.blocks.truncate(kept as usize);
        f.branches_laid_out = true;
        if state.level_ >= 1 && state.eh_model_ == EhModel::Host && !addressed {
            laid_out = laid_out.wrapping_sub(form_tail_jumps(f));
        }
        Ok(laid_out)
    }
}
