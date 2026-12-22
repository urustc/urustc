use super::*;
impl<'a> HomeForwarding<'a> {
    pub(super) fn forward_narrow(
        &mut self,
        i: u32,
        end: u32,
        holds: &[i64; 16],
    ) -> Result<bool, BadAlloc> {
        let (bytes, at) = {
            let inst = &self.f_.insts[i as usize];
            (register_bytes(inst.r#type), inst.ops[1].disp)
        };
        let mut holder = kNoReg;
        let mut shift = 0;
        for (r, &h) in holds.iter().enumerate() {
            if h == kHoldsNothing || r as Reg == RSP {
                continue;
            }
            let delta = at as i64 - held_home(h) as i64;
            if delta >= 0 && delta + bytes as i64 <= held_bytes(h) as i64 {
                holder = r as Reg;
                shift = delta as u32 * 8;
                break;
            }
        }
        if holder == kNoReg {
            return Ok(false);
        }
        if shift == 0 {
            return extract_integer_carrier(
                &mut self.f_.insts[i as usize],
                i,
                holder,
                shift,
                &mut self.extractions_,
            );
        }
        if !frame_storage_elision_allowed(self.f_)
            || !flags_dead_after(&self.f_.insts, i, i + (end - i).min(64))
        {
            return Ok(false);
        }
        let original = self.f_.insts[i as usize];
        if !crate::compat::cpp_try!(extract_integer_carrier(
            &mut self.f_.insts[i as usize],
            i,
            holder,
            shift,
            &mut self.extractions_
        )) {
            return Ok(false);
        }
        crate::compat::cpp_try!(vector::push(&mut self.field_reads_, (i, original)));
        Ok(true)
    }
    #[inline(always)]
    pub(super) fn forget_home(lo: i32, hi: i32, holds: &mut [i64; 16]) {
        for h in holds.iter_mut() {
            let v = *h;
            if v != kHoldsNothing
                && held_home(v) < hi
                && lo < held_home(v).wrapping_add(held_bytes(v) as i32)
            {
                *h = kHoldsNothing;
            }
        }
    }
    #[inline(always)]
    pub(super) fn drop_caller_saved(holds: &mut [i64; 16]) {
        for (r, h) in holds.iter_mut().enumerate() {
            if kCallerSavedGprs & (1u32 << r) != 0 {
                *h = kHoldsNothing;
            }
        }
    }
    #[inline(always)]
    pub(super) fn drop_slots(homes: &[i32], holds: &mut [i64; 16]) {
        for h in holds.iter_mut() {
            let v = *h;
            if v != kHoldsNothing && !crate::compat::algorithm::binary_search(homes, &held_home(v))
            {
                *h = kHoldsNothing;
            }
        }
    }
    #[inline(always)]
    pub(super) fn frame_slot(op: &Operand, offset: &mut i32) -> bool {
        if op.kind != OperandKind::Mem
            || op.reg != kFrame
            || op.index != kNoReg
            || op.symbol != kNoId
        {
            return false;
        }
        *offset = op.disp;
        true
    }
    #[inline(always)]
    pub(super) fn leave(exits: &mut [i64; 16], holds: &[i64; 16]) {
        for r in 0..16 {
            exits[r] = if exits[r] == kHoldsAny || exits[r] == holds[r] {
                holds[r]
            } else {
                kHoldsNothing
            };
        }
    }
    #[inline(always)]
    pub(super) fn holder_of(at: i32, need: u32, holds: &[i64; 16]) -> Reg {
        for (r, &h) in holds.iter().enumerate() {
            if h != kHoldsNothing && held_home(h) == at && held_bytes(h) >= need {
                return r as Reg;
            }
        }
        kNoReg
    }
    #[inline(always)]
    fn preserve_non_simple(inst: &Inst, homes: &[i32], holds: &mut [i64; 16]) -> bool {
        if inst.flags & MF_VOLATILE.0 != 0 {
            return false;
        }
        let op = opcode(inst);
        match op {
            Op::FMov => {
                if inst.ops[0].kind == OperandKind::Mem {
                    let mut offset = 0;
                    if Self::frame_slot(&inst.ops[0], &mut offset) {
                        let bytes = match inst.r#type {
                            TypeKind::F32 | TypeKind::I32 | TypeKind::U32 => 4,
                            TypeKind::F64 | TypeKind::I64 | TypeKind::Ptr => 8,
                            _ => 16,
                        };
                        Self::forget_home(offset, offset.wrapping_add(bytes), holds);
                    } else {
                        Self::drop_slots(homes, holds);
                    }
                }
                let w = written_reg(inst);
                if w != kNoReg && w < 16 {
                    holds[w as usize] = kHoldsNothing;
                }
                true
            }
            Op::Vector
            | Op::FAdd
            | Op::FSub
            | Op::FMul
            | Op::FDiv
            | Op::FNeg
            | Op::FAbs
            | Op::FCmp
            | Op::Bsf
            | Op::Bsr
            | Op::Popcnt
            | Op::Bswap => {
                if inst.r#type == TypeKind::F80 {
                    return false;
                }
                let w = written_reg(inst);
                if w != kNoReg && w < 16 {
                    holds[w as usize] = kHoldsNothing;
                }
                true
            }
            Op::Mov
            | Op::Load
            | Op::Lea
            | Op::Add
            | Op::Sub
            | Op::And
            | Op::Or
            | Op::Xor
            | Op::Imul
            | Op::Neg
            | Op::Not
            | Op::Shl
            | Op::Shr
            | Op::Sar
            | Op::Rol
            | Op::Ror
            | Op::Setcc
            | Op::Cmov
            | Op::Movzx
            | Op::Sext
            | Op::Zext
            | Op::Cmp
            | Op::Test
            | Op::Bt
            | Op::Store => {
                for operand in &inst.ops[..inst.nops as usize] {
                    if (operand.kind == OperandKind::Reg && operand.reg >= 16)
                        || (operand.kind == OperandKind::Mem
                            && operand.index != kNoReg
                            && operand.index >= 16)
                        || (operand.kind == OperandKind::Symbol
                            && !matches!(operand.access, SymbolAccess::Direct | SymbolAccess::Got))
                    {
                        return false;
                    }
                }
                let rmw = op != Op::Store
                    && op != Op::Cmp
                    && op != Op::Test
                    && op != Op::Bt
                    && inst.nops > 0
                    && inst.ops[0].kind == OperandKind::Mem;
                if op == Op::Store || rmw {
                    let mut offset = 0;
                    if Self::frame_slot(&inst.ops[0], &mut offset) {
                        let wide = inst.r#type == TypeKind::I64 || inst.r#type == TypeKind::Ptr;
                        let bytes = if wide { 8 } else { register_bytes(inst.r#type) };
                        Self::forget_home(offset, offset.wrapping_add(bytes as i32), holds);
                    } else {
                        Self::drop_slots(homes, holds);
                    }
                }
                let w = written_reg(inst);
                if w != kNoReg && w < 16 {
                    holds[w as usize] = kHoldsNothing;
                }
                true
            }
            _ => false,
        }
    }
    pub(super) fn transfer_analyze(&self, block: &Block, holds: &mut [i64; 16]) {
        let end = block.first + block.count;
        let insts = &self.f_.insts[block.first as usize..end as usize];
        let allow_unaligned = self.f_.o3_layout && self.f_.word_bytes == 8;
        let mut exits = [kHoldsAny; 16];
        for inst in insts {
            let op = opcode(inst);
            if op == Op::Jcc {
                Self::leave(&mut exits, holds);
                continue;
            }
            if op == Op::Jmp || op == Op::IndirectJump {
                continue;
            }
            if op == Op::JumpTable {
                if plain_gpr(&inst.ops[0]) {
                    holds[inst.ops[0].reg as usize] = kHoldsNothing;
                }
                holds[R10 as usize] = kHoldsNothing;
                holds[R11 as usize] = kHoldsNothing;
                Self::leave(&mut exits, holds);
                continue;
            }
            if op == Op::Call {
                Self::drop_caller_saved(holds);
                Self::drop_slots(&self.homes_, holds);
                continue;
            }
            let xmm_zero = op == Op::ZeroBytes
                && (inst.aux == 16 || (self.f_.wide_bulk && inst.aux > 16 && inst.aux <= 256));
            if xmm_zero || (op == Op::CopyBytes && inst.flags & MF_COPY_DYNAMIC.0 == 0) {
                if op == Op::CopyBytes {
                    if super::super::bulk_policy_h::direct_copy(
                        inst.aux as u64,
                        inst.aux2 as u64,
                        self.f_.wide_bulk,
                    ) {
                        holds[R10 as usize] = kHoldsNothing;
                        holds[R11 as usize] = kHoldsNothing;
                    } else {
                        Self::drop_caller_saved(holds);
                    }
                }
                if inst.ops[0].kind == OperandKind::Mem && inst.ops[0].reg == kFrame {
                    Self::forget_home(
                        inst.ops[0].disp,
                        inst.ops[0].disp.wrapping_add(inst.aux as i32),
                        holds,
                    );
                } else {
                    Self::drop_slots(&self.homes_, holds);
                }
                continue;
            }
            if !simple_inst(inst) {
                if !Self::preserve_non_simple(inst, &self.homes_, holds) {
                    holds.fill(kHoldsNothing);
                }
                continue;
            }
            let mut offset = 0;
            let wide = inst.r#type == TypeKind::I64 || inst.r#type == TypeKind::Ptr;
            if inst.flags & MF_VOLATILE.0 != 0 {
                for operand in &inst.ops[..inst.nops as usize] {
                    if Self::frame_slot(operand, &mut offset) {
                        Self::forget_home(offset, offset.wrapping_add(8), holds);
                    }
                }
                let w = written_reg(inst);
                if w != kNoReg && w < 16 {
                    holds[w as usize] = kHoldsNothing;
                }
                continue;
            }
            if op == Op::Load
                && !wide
                && plain_gpr(&inst.ops[0])
                && Self::frame_slot(&inst.ops[1], &mut offset)
                && register_bytes(inst.r#type) < 8
            {
                let bytes = register_bytes(inst.r#type);
                let dst = inst.ops[0].reg;
                holds[dst as usize] = if dst == R11 || (!allow_unaligned && offset & 7 != 0) {
                    kHoldsNothing
                } else {
                    held(offset, bytes)
                };
                continue;
            }
            if op == Op::Load
                && wide
                && plain_gpr(&inst.ops[0])
                && Self::frame_slot(&inst.ops[1], &mut offset)
            {
                let dst = inst.ops[0].reg;
                holds[dst as usize] = if dst == R11 || (!allow_unaligned && offset & 7 != 0) {
                    kHoldsNothing
                } else {
                    held(offset, 8)
                };
                continue;
            }
            if op == Op::Store && Self::frame_slot(&inst.ops[0], &mut offset) {
                let bytes = if wide { 8 } else { register_bytes(inst.r#type) };
                Self::forget_home(offset, offset.wrapping_add(bytes as i32), holds);
                if plain_gpr(&inst.ops[1])
                    && inst.ops[1].reg != R11
                    && (allow_unaligned || offset & 7 == 0)
                    && (bytes == 8 || bytes == 4 || bytes == 2 || bytes == 1)
                {
                    holds[inst.ops[1].reg as usize] = held(offset, bytes);
                }
                continue;
            }
            let rmw = op != Op::Store
                && op != Op::Cmp
                && op != Op::Test
                && op != Op::Bt
                && inst.nops > 0
                && inst.ops[0].kind == OperandKind::Mem;
            if rmw && Self::frame_slot(&inst.ops[0], &mut offset) {
                let bytes = if wide { 8 } else { register_bytes(inst.r#type) };
                Self::forget_home(offset, offset.wrapping_add(bytes as i32), holds);
                continue;
            }
            if op == Op::Store || rmw {
                Self::drop_slots(&self.homes_, holds);
            }
            let w = written_reg(inst);
            if w != kNoReg && w < 16 {
                holds[w as usize] = kHoldsNothing;
            }
        }
        Self::leave(&mut exits, holds);
        *holds = exits;
        holds[R10 as usize] = kHoldsNothing;
        holds[R11 as usize] = kHoldsNothing;
    }
    pub(super) fn transfer_rewrite(
        &mut self,
        b: u32,
        holds: &mut [i64; 16],
    ) -> Result<(), BadAlloc> {
        let block = self.f_.blocks[b as usize];
        let end = block.first + block.count;
        let len = block.count as usize;
        let allow_unaligned = self.f_.o3_layout && self.f_.word_bytes == 8;
        let mut exits = [kHoldsAny; 16];
        let mut rel = 0usize;
        enum RewriteSlow {
            Done,
            ForwardNarrow {
                at: usize,
                dst: Reg,
                offset: i32,
                bytes: u32,
            },
            ForwardScratch {
                at: usize,
                dst: Reg,
                holder: Reg,
            },
        }
        while rel < len {
            let slow = {
                let insts = &mut self.f_.insts[block.first as usize..end as usize];
                let homes = &self.homes_;
                let wide_bulk = self.f_.wide_bulk;
                let removed = &mut self.removed_;
                let mut action = RewriteSlow::Done;
                for inst in &mut insts[rel..] {
                    let at = rel;
                    rel += 1;
                    let op = opcode(inst);
                    if op == Op::Jcc {
                        Self::leave(&mut exits, holds);
                        continue;
                    }
                    if op == Op::Jmp || op == Op::IndirectJump {
                        continue;
                    }
                    if op == Op::JumpTable {
                        if plain_gpr(&inst.ops[0]) {
                            holds[inst.ops[0].reg as usize] = kHoldsNothing;
                        }
                        holds[R10 as usize] = kHoldsNothing;
                        holds[R11 as usize] = kHoldsNothing;
                        Self::leave(&mut exits, holds);
                        continue;
                    }
                    if op == Op::Call {
                        Self::drop_caller_saved(holds);
                        Self::drop_slots(homes, holds);
                        continue;
                    }
                    let xmm_zero = op == Op::ZeroBytes
                        && (inst.aux == 16 || (wide_bulk && inst.aux > 16 && inst.aux <= 256));
                    if xmm_zero || (op == Op::CopyBytes && inst.flags & MF_COPY_DYNAMIC.0 == 0) {
                        Self::invalidate_bulk_homes(inst, op, wide_bulk, homes, holds);
                        continue;
                    }
                    if !simple_inst(inst) {
                        if !Self::preserve_non_simple(inst, homes, holds) {
                            holds.fill(kHoldsNothing);
                        }
                        continue;
                    }
                    let mut offset = 0;
                    let wide = inst.r#type == TypeKind::I64 || inst.r#type == TypeKind::Ptr;
                    if inst.flags & MF_VOLATILE.0 != 0 {
                        for operand in &inst.ops[..inst.nops as usize] {
                            if Self::frame_slot(operand, &mut offset) {
                                Self::forget_home(offset, offset.wrapping_add(8), holds);
                            }
                        }
                        let w = written_reg(inst);
                        if w != kNoReg && w < 16 {
                            holds[w as usize] = kHoldsNothing;
                        }
                        continue;
                    }
                    if op == Op::Load
                        && !wide
                        && plain_gpr(&inst.ops[0])
                        && Self::frame_slot(&inst.ops[1], &mut offset)
                        && register_bytes(inst.r#type) < 8
                    {
                        action = RewriteSlow::ForwardNarrow {
                            at,
                            dst: inst.ops[0].reg,
                            offset,
                            bytes: register_bytes(inst.r#type),
                        };
                        break;
                    }
                    if op == Op::Cmp || op == Op::Test {
                        for k in 0..2 {
                            if Self::frame_slot(&inst.ops[k], &mut offset)
                                && (allow_unaligned || offset & 7 == 0)
                                && inst.r#type != TypeKind::Void
                            {
                                let holder =
                                    Self::holder_of(offset, register_bytes(inst.r#type), holds);
                                if holder != kNoReg && holder != RSP && !inst.ops[1 - k].is_mem() {
                                    inst.ops[k] = Operand::make_reg(holder);
                                    *removed = removed.wrapping_add(1);
                                }
                            }
                        }
                    }
                    if op == Op::Load
                        && wide
                        && plain_gpr(&inst.ops[0])
                        && Self::frame_slot(&inst.ops[1], &mut offset)
                    {
                        let dst = inst.ops[0].reg;
                        let holder = Self::holder_of(offset, 8, holds);
                        holds[dst as usize] = if dst == R11 || (!allow_unaligned && offset & 7 != 0)
                        {
                            kHoldsNothing
                        } else {
                            held(offset, 8)
                        };
                        if holder == kNoReg {
                            continue;
                        }
                        if holder == dst {
                            inst.op = Op::Nop;
                            inst.nops = 0;
                            inst.ops[0] = Operand::default();
                            inst.ops[1] = Operand::default();
                            *removed = removed.wrapping_add(1);
                            continue;
                        }
                        inst.op = Op::Mov;
                        inst.r#type = TypeKind::Void;
                        inst.ops[1] = Operand::make_reg(holder);
                        if (dst == R10 || dst == R11) && holder != RSP {
                            action = RewriteSlow::ForwardScratch { at, dst, holder };
                            break;
                        }
                        continue;
                    }
                    if op == Op::Store && Self::frame_slot(&inst.ops[0], &mut offset) {
                        let bytes = if wide { 8 } else { register_bytes(inst.r#type) };
                        let source = if plain_gpr(&inst.ops[1]) {
                            holds[inst.ops[1].reg as usize]
                        } else {
                            kHoldsNothing
                        };
                        if source != kHoldsNothing
                            && held_home(source) == offset
                            && held_bytes(source) >= bytes
                        {
                            inst.op = Op::Nop;
                            inst.nops = 0;
                            inst.ops[1] = Operand::default();
                            inst.ops[0] = inst.ops[1];
                            *removed = removed.wrapping_add(1);
                            continue;
                        }
                        Self::forget_home(offset, offset.wrapping_add(bytes as i32), holds);
                        if plain_gpr(&inst.ops[1])
                            && inst.ops[1].reg != R11
                            && (allow_unaligned || offset & 7 == 0)
                            && (bytes == 8 || bytes == 4 || bytes == 2 || bytes == 1)
                        {
                            holds[inst.ops[1].reg as usize] = held(offset, bytes);
                        }
                        continue;
                    }
                    let rmw = op != Op::Store
                        && op != Op::Cmp
                        && op != Op::Test
                        && op != Op::Bt
                        && inst.nops > 0
                        && inst.ops[0].kind == OperandKind::Mem;
                    if rmw && Self::frame_slot(&inst.ops[0], &mut offset) {
                        let bytes = if wide { 8 } else { register_bytes(inst.r#type) };
                        Self::forget_home(offset, offset.wrapping_add(bytes as i32), holds);
                        continue;
                    }
                    if op == Op::Store || rmw {
                        Self::drop_slots(homes, holds);
                    }
                    let w = written_reg(inst);
                    if w != kNoReg && w < 16 {
                        holds[w as usize] = kHoldsNothing;
                    }
                }
                action
            };
            match slow {
                RewriteSlow::Done => break,
                RewriteSlow::ForwardNarrow {
                    at,
                    dst,
                    offset,
                    bytes,
                } => {
                    if crate::compat::cpp_try!(self.forward_narrow(
                        block.first + at as u32,
                        end,
                        holds
                    )) {
                        self.removed_ = self.removed_.wrapping_add(1);
                    }
                    holds[dst as usize] = if dst == R11 || (!allow_unaligned && offset & 7 != 0) {
                        kHoldsNothing
                    } else {
                        held(offset, bytes)
                    };
                }
                RewriteSlow::ForwardScratch { at, dst, holder } => {
                    if self.forward_scratch(block.first + at as u32, end, holder) != 0 {
                        holds[dst as usize] = kHoldsNothing;
                        self.removed_ = self.removed_.wrapping_add(1);
                    }
                }
            }
        }
        Self::leave(&mut exits, holds);
        *holds = exits;
        holds[R10 as usize] = kHoldsNothing;
        holds[R11 as usize] = kHoldsNothing;
        Ok(())
    }

    fn invalidate_bulk_homes(
        inst: &Inst,
        op: Op,
        wide_bulk: bool,
        homes: &[i32],
        holds: &mut [i64; 16],
    ) {
        if op == Op::CopyBytes {
            if super::super::bulk_policy_h::direct_copy(
                inst.aux as u64,
                inst.aux2 as u64,
                wide_bulk,
            ) {
                holds[R10 as usize] = kHoldsNothing;
                holds[R11 as usize] = kHoldsNothing;
            } else {
                Self::drop_caller_saved(holds);
            }
        }
        if inst.ops[0].kind == OperandKind::Mem && inst.ops[0].reg == kFrame {
            Self::forget_home(
                inst.ops[0].disp,
                inst.ops[0].disp.wrapping_add(inst.aux as i32),
                holds,
            );
        } else {
            Self::drop_slots(homes, holds);
        }
    }

    pub(super) fn run(&mut self) -> Result<u32, BadAlloc> {
        if self.n_ == 0 || self.f_.stack_size == 0 || !has_direct_frame_read(self.f_) {
            return Ok(0);
        }
        for binding in &self.f_.bindings {
            if binding.kind != BindingKind::Slot
                && !binding.r#type.is_object()
                && binding.r#type.kind() != TypeKind::F80
                && binding.r#type.kind() != TypeKind::I128
            {
                crate::compat::cpp_try!(vector::push(&mut self.homes_, binding.offset));
            }
        }
        crate::compat::sort::sort(&mut self.homes_, |a, b| a < b);
        // The entry block always starts without known register contents,
        // even if a back edge targets it. Only successors need a dataflow pass.
        if self.n_ == 1 {
            self.transfer_rewrite(0, &mut [kHoldsNothing; 16])?;
        } else {
            self.forward_across_blocks()?;
        }
        if !self.field_reads_.is_empty() && !removable_frame_storage(self.f_, true) {
            for read in &self.field_reads_ {
                self.f_.insts[read.0 as usize] = read.1;
            }
            self.removed_ = self.removed_.wrapping_sub(self.field_reads_.len() as u32);
            self.extractions_.clear();
        }
        crate::compat::cpp_try!(insert_frame_extractions(self.f_, &mut self.extractions_));
        Ok(self.removed_)
    }

    fn forward_across_blocks(&mut self) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(self.edges());
        let n = self.n_ as usize;
        let mut out_buf = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut out_buf, n, [kHoldsAny; 16]));
        let mut input_buf = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut input_buf, n, [kHoldsNothing; 16]));
        let mut evaluated_buf = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut evaluated_buf, n, 0u8));
        IndexSpace::with(n, |blks| {
            let blocks = blks.slice(&self.f_.blocks);
            let succ = self.succ_.bind(blks, blks);
            let pred = self.pred_.bind(blks, blks);
            let cut = blks.slice(&self.cut_);
            let order = blks.validate_slice(&self.order_);
            let mut out = blks.slice_mut(&mut out_buf);
            let mut input = blks.slice_mut(&mut input_buf);
            let mut evaluated = blks.slice_mut(&mut evaluated_buf);
            let mut changed = true;
            while changed {
                changed = false;
                for &b in order {
                    let state = evaluated[b];
                    if state == 1 {
                        continue;
                    }
                    evaluated[b] = 1;
                    let mut holds;
                    let row = pred.row(b);
                    if cut[b] != 0 || row.is_empty() {
                        holds = [kHoldsNothing; 16];
                    } else {
                        holds = out[row[0]];
                        for &p in &row[1..] {
                            let o = &out[p];
                            for r in 0..16 {
                                let h = holds[r];
                                let ov = o[r];
                                holds[r] = if h == kHoldsAny {
                                    ov
                                } else if ov == kHoldsAny || ov == h {
                                    h
                                } else {
                                    kHoldsNothing
                                };
                            }
                        }
                        for h in &mut holds {
                            if *h == kHoldsAny {
                                *h = kHoldsNothing;
                            }
                        }
                    }
                    let block_in = &mut input[b];
                    if state != 0 && holds == *block_in {
                        continue;
                    }
                    *block_in = holds;
                    self.transfer_analyze(&blocks[b], &mut holds);
                    if holds != out[b] {
                        out[b] = holds;
                        changed = true;
                        for &s in succ.row(b) {
                            if evaluated[s] != 0 {
                                evaluated[s] = 2;
                            }
                        }
                    }
                }
            }
        });
        for b in 0..n {
            if evaluated_buf[b] != 0 {
                crate::compat::cpp_try!(self.transfer_rewrite(b as u32, &mut input_buf[b]));
            }
        }
        Ok(())
    }
}
pub fn forward_frame_copies(f: &mut Function, objects: &Vec<FrameObject>) -> Result<u32, BadAlloc> {
    if objects.is_empty()
        || f.stack_size == 0
        || f.variadic
        || f.eh_records_pushed
        || !f.eh.landings.is_empty()
    {
        return Ok(0);
    }
    let index = crate::compat::cpp_try!(FrameObjectIndex::new(objects));
    let tracked = crate::compat::cpp_try!(tracked_frame_objects(f, &index));
    #[derive(Clone, Copy)]
    #[repr(C)]
    struct Copied {
        object: u32,
        lo: i32,
        hi: i32,
        src: Operand,
        regs: u32,
    }
    const CLOBBERS: u32 =
        (1u32 << R10) | (1u32 << R11) | (1u32 << RDI) | (1u32 << RSI) | (1u32 << RCX);
    let direct_object = |op: &Operand| {
        if op.kind != OperandKind::Mem
            || op.reg != kFrame
            || op.index != kNoReg
            || op.symbol != kNoId
        {
            return kNoId;
        }
        index.find(op.disp)
    };
    let registers_of = |op: &Operand| {
        let mut m = 0u32;
        if op.reg < 16 {
            m |= 1u32 << op.reg;
        }
        if op.index != kNoReg && op.index < 16 {
            m |= 1u32 << op.index;
        }
        m
    };
    let mut copied: Vec<Copied> = Vec::new();
    let mut rewritten = 0u32;
    for block in &f.blocks {
        copied.clear();
        for i in block.first..block.first + block.count {
            let inst = &mut f.insts[i as usize];
            if opcode(inst) == Op::Nop || opcode(inst) == Op::Jcc || opcode(inst) == Op::Jmp {
                continue;
            }
            let forward_read = |inst: &mut Inst, operand: usize, rewritten: &mut u32| {
                let o = direct_object(&inst.ops[operand]);
                if o == kNoId || inst.flags & MF_VOLATILE.0 != 0 {
                    return;
                }
                let at = inst.ops[operand].disp;
                let past = at as i64 + register_bytes(inst.r#type) as i64;
                for c in &copied {
                    if c.object == o && c.lo <= at && past <= c.hi as i64 {
                        let displacement = c.src.disp as i64 + at as i64 - c.lo as i64;
                        if displacement < i32::MIN as i64 || displacement > i32::MAX as i64 {
                            continue;
                        }
                        inst.ops[operand] = c.src.displaced(at - c.lo);
                        *rewritten = rewritten.wrapping_add(1);
                        break;
                    }
                }
            };
            if inst.nops == 2 {
                if opcode(inst) == Op::Load && plain_gpr(&inst.ops[0]) {
                    forward_read(inst, 1, &mut rewritten);
                } else if opcode(inst) == Op::Cmp || opcode(inst) == Op::Test {
                    if !inst.ops[1].is_mem() {
                        forward_read(inst, 0, &mut rewritten);
                    } else if plain_gpr(&inst.ops[0]) {
                        forward_read(inst, 1, &mut rewritten);
                    }
                } else if matches!(
                    opcode(inst),
                    Op::Add | Op::Sub | Op::And | Op::Or | Op::Xor | Op::Imul
                ) && plain_gpr(&inst.ops[0])
                {
                    forward_read(inst, 1, &mut rewritten);
                }
            }
            let bulk = (opcode(inst) == Op::CopyBytes || opcode(inst) == Op::ZeroBytes)
                && inst.flags & MF_COPY_DYNAMIC.0 == 0;
            let writes_memory = bulk
                || (inst.nops > 0
                    && inst.ops[0].kind == OperandKind::Mem
                    && opcode(inst) != Op::Cmp
                    && opcode(inst) != Op::Test
                    && opcode(inst) != Op::Bt);
            if !simple_inst(inst) && !bulk {
                copied.clear();
                continue;
            }
            if writes_memory {
                let o = direct_object(&inst.ops[0]);
                if o == kNoId {
                    copied.clear();
                } else {
                    let lo = inst.ops[0].disp;
                    let hi = lo.wrapping_add(if bulk {
                        inst.aux
                    } else {
                        register_bytes(inst.r#type)
                    } as i32);
                    let mut keep = 0;
                    for k in 0..copied.len() {
                        let c = copied[k];
                        let src_object = direct_object(&c.src);
                        let src_lo = c.src.disp;
                        let src_hi = c.src.disp.wrapping_add(c.hi - c.lo);
                        let hit = (c.object == o && c.lo < hi && lo < c.hi)
                            || (src_object == o && src_lo < hi && lo < src_hi)
                            || (src_object == kNoId && tracked[o as usize] == 0);
                        if !hit {
                            copied[keep] = c;
                            keep += 1;
                        }
                    }
                    copied.truncate(keep);
                }
            }
            let direct_clobbers = (1u32 << R10) | (1u32 << R11);
            let direct = bulk
                && if opcode(inst) == Op::CopyBytes {
                    super::super::bulk_policy_h::direct_copy(
                        inst.aux as u64,
                        inst.aux2 as u64,
                        f.wide_bulk,
                    )
                } else {
                    super::super::bulk_policy_h::always_direct_zero(inst.aux as u64, f.wide_bulk)
                };
            let bulk_clobbers = if direct {
                if opcode(inst) == Op::CopyBytes {
                    direct_clobbers
                } else {
                    0
                }
            } else {
                CLOBBERS
            };
            let mut clobbered = if bulk { bulk_clobbers } else { 0 };
            let w = if bulk { kNoReg } else { written_reg(inst) };
            if w != kNoReg && w < 16 {
                clobbered |= 1u32 << w;
            }
            if clobbered != 0 {
                let mut keep = 0;
                for k in 0..copied.len() {
                    if copied[k].regs & clobbered == 0 {
                        copied[keep] = copied[k];
                        keep += 1;
                    }
                }
                copied.truncate(keep);
            }
            let mut source = if inst.nops >= 2 {
                inst.ops[1]
            } else {
                Operand::default()
            };
            if source.kind == OperandKind::Reg && source.reg < 16 {
                source = Operand::make_mem(source.reg, 0, kNoReg, 1);
            }
            if opcode(inst) == Op::CopyBytes
                && bulk
                && inst.aux <= 16
                && inst.nops == 2
                && source.kind == OperandKind::Mem
                && source.symbol == kNoId
                && registers_of(&source) & bulk_clobbers == 0
            {
                let o = direct_object(&inst.ops[0]);
                if o != kNoId {
                    crate::compat::cpp_try!(vector::push(
                        &mut copied,
                        Copied {
                            object: o,
                            lo: inst.ops[0].disp,
                            hi: inst.ops[0].disp.wrapping_add(inst.aux as i32),
                            src: source,
                            regs: registers_of(&source),
                        },
                    ));
                }
            }
            if opcode(inst) == Op::Store
                && inst.nops == 2
                && plain_gpr(&inst.ops[1])
                && inst.ops[1].reg == R11
                && i > block.first
            {
                let inst = *inst;
                let load = &f.insts[i as usize - 1];
                let o = direct_object(&inst.ops[0]);
                if o != kNoId
                    && opcode(load) == Op::Load
                    && load.nops == 2
                    && plain_gpr(&load.ops[0])
                    && load.ops[0].reg == R11
                    && load.r#type == inst.r#type
                    && load.ops[1].kind == OperandKind::Mem
                    && load.ops[1].symbol == kNoId
                    && registers_of(&load.ops[1]) & (1u32 << R11) == 0
                {
                    crate::compat::cpp_try!(vector::push(
                        &mut copied,
                        Copied {
                            object: o,
                            lo: inst.ops[0].disp,
                            hi: inst.ops[0]
                                .disp
                                .wrapping_add(register_bytes(inst.r#type) as i32),
                            src: load.ops[1],
                            regs: registers_of(&load.ops[1]),
                        },
                    ));
                }
            }
        }
    }
    Ok(rewritten)
}
pub fn forward_home_reloads(function: &mut Function) -> Result<u32, BadAlloc> {
    let mut forwarding = HomeForwarding::new(function);
    forwarding.run()
}
pub fn forward_float_homes(function: &mut Function) -> Result<u32, BadAlloc> {
    let mut homes = Vec::new();
    for binding in &function.bindings {
        if binding.kind != BindingKind::Slot
            && !binding.r#type.is_object()
            && (binding.r#type.kind() == TypeKind::F32 || binding.r#type.kind() == TypeKind::F64)
        {
            crate::compat::cpp_try!(vector::push(&mut homes, binding.offset));
        }
    }
    if homes.is_empty() {
        return Ok(0);
    }
    crate::compat::sort::sort(&mut homes, |a, b| a < b);
    const kHoldsNothing: i32 = i32::MIN;
    let mut held = [kHoldsNothing; 16];
    let mut types = [TypeKind::Void; 16];
    let forget_all = |held: &mut [i32; 16]| held.fill(kHoldsNothing);
    let forget_home = |at: i32, held: &mut [i32; 16]| {
        for held_value in held[..16].iter_mut() {
            if *held_value != kHoldsNothing
                && *held_value < at.wrapping_add(8)
                && at < held_value.wrapping_add(8)
            {
                *held_value = kHoldsNothing;
            }
        }
    };
    let home_of = |op: &Operand| {
        op.kind == OperandKind::Mem
            && op.reg == kFrame
            && op.index == kNoReg
            && op.symbol == kNoId
            && crate::compat::algorithm::binary_search(&homes, &op.disp)
    };
    let holder_of = |at: i32, kind: TypeKind, held: &[i32; 16], types: &[TypeKind; 16]| {
        for r in 0..16 {
            if held[r] == at && types[r] == kind {
                return XMM0 + r as Reg;
            }
        }
        kNoReg
    };
    let mut forwarded = 0u32;
    for block in &function.blocks {
        forget_all(&mut held);
        let end = block.first + block.count;
        for i in block.first..end {
            let inst = &mut function.insts[i as usize];
            let scalar = inst.r#type == TypeKind::F32 || inst.r#type == TypeKind::F64;
            let volatile_access = inst.flags & MF_VOLATILE.0 != 0;
            if scalar
                && !volatile_access
                && (opcode(inst) == Op::FAdd
                    || opcode(inst) == Op::FSub
                    || opcode(inst) == Op::FMul
                    || opcode(inst) == Op::FDiv)
            {
                let d = if inst.ops[0].kind == OperandKind::Reg {
                    inst.ops[0].reg
                } else {
                    kNoReg
                };
                let mut k = 1;
                while k < 3 && d != kNoReg {
                    if !home_of(&inst.ops[k]) {
                        k += 1;
                        continue;
                    }
                    let r = holder_of(inst.ops[k].disp, inst.r#type, &held, &types);
                    if r != kNoReg && (k == 1 || r != d) {
                        inst.ops[k] = Operand::make_reg(r);
                        forwarded = forwarded.wrapping_add(1);
                    }
                    k += 1;
                }
                if d != kNoReg && is_xmm(d) {
                    held[(d - XMM0) as usize] = kHoldsNothing;
                }
                held[15] = kHoldsNothing;
                continue;
            }
            if scalar
                && !volatile_access
                && opcode(inst) == Op::FMov
                && inst.ops[0].kind == OperandKind::Reg
                && is_xmm(inst.ops[0].reg)
                && home_of(&inst.ops[1])
            {
                let d = inst.ops[0].reg;
                let r = holder_of(inst.ops[1].disp, inst.r#type, &held, &types);
                let at = inst.ops[1].disp;
                if r != kNoReg {
                    inst.ops[1] = Operand::make_reg(r);
                    forwarded = forwarded.wrapping_add(1);
                }
                held[(d - XMM0) as usize] = if d < XMM0 + 14 { at } else { kHoldsNothing };
                types[(d - XMM0) as usize] = inst.r#type;
                continue;
            }
            if (opcode(inst) == Op::Store || (scalar && opcode(inst) == Op::FMov))
                && inst.ops[0].kind == OperandKind::Mem
            {
                let frame = inst.ops[0].reg == kFrame && inst.ops[0].index == kNoReg;
                if frame {
                    forget_home(inst.ops[0].disp, &mut held);
                }
                if scalar
                    && !volatile_access
                    && home_of(&inst.ops[0])
                    && inst.ops[1].kind == OperandKind::Reg
                    && is_xmm(inst.ops[1].reg)
                {
                    held[(inst.ops[1].reg - XMM0) as usize] = inst.ops[0].disp;
                    types[(inst.ops[1].reg - XMM0) as usize] = inst.r#type;
                }
                continue;
            }
            if scalar
                && opcode(inst) == Op::FMov
                && inst.ops[0].kind == OperandKind::Reg
                && is_xmm(inst.ops[0].reg)
            {
                held[(inst.ops[0].reg - XMM0) as usize] = kHoldsNothing;
                continue;
            }
            if simple_inst(inst) {
                if inst.nops > 0
                    && inst.ops[0].kind == OperandKind::Mem
                    && inst.ops[0].reg == kFrame
                {
                    forget_home(inst.ops[0].disp, &mut held);
                }
                continue;
            }
            forget_all(&mut held);
        }
    }
    Ok(forwarded)
}
