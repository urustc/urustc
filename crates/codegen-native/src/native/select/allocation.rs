use super::analysis_cpp::{resolve_temp, visit_resolved_operands};
use super::backend_error_h::BackendError;
use super::call_abi_cpp::{value_align, value_bytes};
use super::call_abi_h::arg_gpr_slot;
use super::frame_layout_h::FrameObject;
use super::function_selector_h::Selecting;
use super::internal_error_h::InternalError;
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_program_h::{FunctionBody, own_name_slot, own_name_temp};
use super::lowir_types_h::{Opcode, Type, TypeKind, ValueKind};
use super::mir_h::*;
use super::selector_facts_h::*;
use super::selector_state_h::SelectorState;
use crate::compat::byte_string::ByteString;
use crate::compat::indexed::{DenseSlice, IndexSpace, ValidIdx};
use crate::compat::node::Must as _;
use crate::compat::{BadAlloc, vector};

pub use super::codegen_error::{Error, ErrorKind};
impl From<super::call_abi_cpp::Error> for Error {
    fn from(e: super::call_abi_cpp::Error) -> Self {
        match e.into_kind() {
            super::call_abi_cpp::ErrorKind::Allocation(e) => Self::Allocation(e),
            super::call_abi_cpp::ErrorKind::Backend(e) => Self::Backend(e),
        }
    }
}
const kGprOrder: [Reg; 13] = [
    R8, R9, RDI, RSI, RDX, RCX, RAX, RBX, R12, R13, R14, R15, RBP,
];
const kCalleeFirstOrder: [Reg; 13] = [
    RBX, R12, R13, R14, R15, RBP, R8, R9, RDI, RSI, RDX, RCX, RAX,
];
const kCompactGprOrder: [Reg; 13] = [
    RAX, RCX, RDX, RSI, RDI, R8, R9, RBX, R14, R15, R13, R12, RBP,
];
const kCompactCalleeFirstOrder: [Reg; 13] = [
    RBX, R14, R15, R13, R12, RBP, R8, R9, RDI, RSI, RDX, RCX, RAX,
];
const kScratchAreaBytes: u32 = 48;
const kMaxFrameBytes: u64 = 0x7fff0000;
const kAreaFrameAccessCap: u32 = 64;

pub fn fixed_stack(f: &Function) -> bool {
    let mut areas = false;
    let mut accesses = 0u32;
    for inst in &f.insts {
        let opcode = inst.opcode();
        if opcode == Op::StackAlloc
            || opcode == Op::StackSave
            || opcode == Op::StackRestore
            || opcode == Op::VaStart
            || opcode == Op::VaArg
            || (opcode == Op::Convert
                && (inst.r#type == TypeKind::I128 || inst.type2 == TypeKind::I128))
        {
            return false;
        }
        let mut frame = false;
        for k in 0..inst.nops as usize {
            let op = &inst.ops[k];
            frame =
                frame || (op.kind == OperandKind::Mem && (op.reg == kFrame || op.index == kFrame));
            if op.kind != OperandKind::Reg || op.reg != RSP {
                continue;
            }
            if k != 0
                || (opcode != Op::Sub && opcode != Op::Add)
                || inst.ops[1].kind != OperandKind::Imm
            {
                return false;
            }
            areas = true;
        }
        accesses = accesses.wrapping_add(u32::from(frame));
    }
    !areas || accesses <= kAreaFrameAccessCap || f.preserve_mask & (1 << RBP) != 0
}
const kSharedSlots: usize = 512;
pub fn slot_bytes(ty: Type) -> Result<u64, Error> {
    let bytes = (value_bytes(ty)? as u64).wrapping_add(7) & !7u64;
    Ok(if bytes == 0 { 8 } else { bytes })
}
pub fn slot_align(ty: Type) -> Result<u32, Error> {
    let align = value_align(ty)?;
    Ok(if ty.is_object() && align < 8 {
        8
    } else {
        align
    })
}
pub fn landing_edges(
    state: &SelectorState,
    body: &FunctionBody,
) -> Result<Vec<(u32, u32)>, BadAlloc> {
    {
        let mut edges = Vec::new();
        let mut landing_block = Vec::new();
        for b in 0..state.eh_.eh_landing_index_.len() {
            let index = state.eh_.eh_landing_index_[b];
            if index == kNoId {
                continue;
            }
            if landing_block.len() <= index as usize {
                vector::resize(&mut landing_block, index as usize + 1, kNoId)?;
            }
            landing_block[index as usize] = b as u32;
        }
        for &at in &state.landing_sites_ {
            let site = state.eh_.eh_sites_[at.1 as usize];
            let op = body.instructions[at.1 as usize].op;
            let mut to = kNoId;
            if matches!(op, Opcode::Call | Opcode::Asm)
                && (site.wrapping_sub(1) as usize) < landing_block.len()
            {
                to = landing_block[site.wrapping_sub(1) as usize];
            } else if (op == Opcode::Resume || op == Opcode::Jump) && site != kResumeTerminal {
                to = site.wrapping_sub(1);
            }
            if to != kNoId && edges.last() != Some(&(at.0, to)) {
                vector::push(&mut edges, (at.0, to))?;
            }
        }
        Ok(edges)
    }
}
pub fn share_frame_slots(
    state: &SelectorState,
    body: &FunctionBody,
    landings: bool,
    owner: &mut Vec<u32>,
    bytes: &mut Vec<u64>,
    align: &mut Vec<u32>,
) -> Result<(), Error> {
    // carry uses indexed word values, including self edges, without aliased
    // mutable references. No element borrow survives vector growth.
    {
        if state.blocks_.len() < 3 {
            return Ok(());
        }
        let mut position = Vec::new();
        vector::assign(&mut position, body.slots.len(), kNoId)?;
        for &named in &state.slot_blocks_ {
            if named.1 == 0 {
                position[named.0 as usize] = 0;
            }
        }
        let mut candidates = Vec::new();
        for (s, slot_position) in position[..body.slots.len()].iter().enumerate() {
            if state.slot_state_[s] == SS_NORMAL
                && *slot_position == kNoId
                && value_align(body.slots[s].r#type)? <= 16
            {
                vector::push(&mut candidates, s as u32)?;
            }
        }
        if candidates.len() < 2 {
            return Ok(());
        }
        // A Result cannot escape the pinned bool comparator. Retain the first
        // exception, suppress further demands, then propagate before any later
        // source operation. The sort's remaining writes affect only local ids;
        // it allocates no further storage after obtaining its initial buffer.
        let failed = std::cell::RefCell::new(None);
        crate::compat::stable_sort::stable_sort(&mut candidates, |x, y| {
            if failed.borrow().is_some() {
                return false;
            }
            let comparison = (|| -> Result<bool, Error> {
                let a = slot_bytes(body.slots[*x as usize].r#type)?;
                let b = slot_bytes(body.slots[*y as usize].r#type)?;
                Ok(a > b)
            })();
            match comparison {
                Ok(less) => less,
                Err(e) => {
                    *failed.borrow_mut() = Some(e);
                    false
                }
            }
        });
        if let Some(e) = failed.into_inner() {
            return Err(e);
        }
        if candidates.len() > kSharedSlots {
            vector::resize(&mut candidates, kSharedSlots, 0)?;
        }
        let count = candidates.len();
        let words = count.div_ceil(64);
        vector::assign(&mut position, body.slots.len(), kNoId)?;
        for c in 0..count {
            position[candidates[c] as usize] = c as u32;
        }
        let blocks = state.blocks_.len();
        let mut named = Vec::new();
        vector::assign(&mut named, blocks * words, 0u64)?;
        let mut pending = Vec::new();
        vector::assign(&mut pending, blocks, 0u8)?;
        for &at in &state.slot_blocks_ {
            let c = position[at.0 as usize];
            if c == kNoId {
                continue;
            }
            named[at.1 as usize * words + c as usize / 64] |= 1u64 << (c % 64);
            pending[at.1 as usize] = 1;
        }
        let mut reach = Vec::new();
        vector::assign_copy(&mut reach, &named)?;
        let mut entered = Vec::new();
        if landings {
            entered = landing_edges(state, body)?;
        }
        let mut again = true;
        let carry = |b: usize,
                     target: usize,
                     reach: &mut Vec<u64>,
                     pending: &mut Vec<u8>,
                     again: &mut bool| {
            let mut grew = false;
            for w in 0..words {
                let from = reach[b * words + w];
                grew = grew || (from & !reach[target * words + w]) != 0;
                reach[target * words + w] |= from;
            }
            if grew {
                pending[target] = 1;
                *again = *again || target <= b;
            }
        };
        while again {
            again = false;
            let mut edge = 0;
            for b in 0..blocks {
                while edge != entered.len() && (entered[edge].0 as usize) < b {
                    edge += 1;
                }
                if pending[b] == 0 {
                    continue;
                }
                pending[b] = 0;
                for k in state.succ_first_[b]..state.succ_first_[b + 1] {
                    carry(
                        b,
                        state.succs_[k as usize] as usize,
                        &mut reach,
                        &mut pending,
                        &mut again,
                    );
                }
                while edge != entered.len() && entered[edge].0 as usize == b {
                    carry(
                        b,
                        entered[edge].1 as usize,
                        &mut reach,
                        &mut pending,
                        &mut again,
                    );
                    edge += 1;
                }
            }
        }
        let mut meets = Vec::new();
        vector::assign(&mut meets, count * words, 0u64)?;
        for b in 0..blocks {
            for w in 0..words {
                let mut left = named[b * words + w];
                while left != 0 {
                    let row = (w * 64 + left.trailing_zeros() as usize) * words;
                    for v in 0..words {
                        meets[row + v] |= reach[b * words + v];
                    }
                    left &= left - 1;
                }
            }
        }
        let mut met = Vec::new();
        vector::assign_copy(&mut met, &meets)?;
        for c in 0..count {
            for w in 0..words {
                let mut left = meets[c * words + w];
                while left != 0 {
                    met[(w * 64 + left.trailing_zeros() as usize) * words + c / 64] |=
                        1u64 << (c % 64);
                    left &= left - 1;
                }
            }
        }
        let mut group = Vec::new();
        let mut joined = Vec::new();
        vector::assign(&mut joined, count, 0u32)?;
        let mut groups = 0;
        let mut shared = false;
        for c in 0..count {
            let mut g = 0;
            while g < groups {
                let mut w = 0;
                while w < words && (group[g * words + w] & met[c * words + w]) == 0 {
                    w += 1;
                }
                if w == words {
                    break;
                }
                g += 1;
            }
            if g == groups {
                groups += 1;
                vector::resize(&mut group, groups * words, 0u64)?;
            } else {
                shared = true;
            }
            group[g * words + c / 64] |= 1u64 << (c % 64);
            joined[c] = g as u32;
        }
        if !shared {
            return Ok(());
        }
        let mut first = Vec::new();
        vector::assign(&mut first, groups, kNoId)?;
        for c in 0..count {
            first[joined[c] as usize] = first[joined[c] as usize].min(candidates[c]);
        }
        vector::resize(owner, body.slots.len(), 0)?;
        for (s, owner_entry) in owner.iter_mut().enumerate() {
            *owner_entry = s as u32;
        }
        vector::assign(bytes, body.slots.len(), 0u64)?;
        vector::assign(align, body.slots.len(), 0u32)?;
        for c in 0..count {
            let lead = first[joined[c] as usize] as usize;
            owner[candidates[c] as usize] = lead as u32;
            bytes[lead] = bytes[lead].max(slot_bytes(body.slots[candidates[c] as usize].r#type)?);
            align[lead] = align[lead].max(slot_align(body.slots[candidates[c] as usize].r#type)?);
        }
        Ok(())
    }
}

impl<'q> Selecting<'q> {
    pub(super) fn retained_uses_dense<'i, 't>(
        &mut self,
        insts: IndexSpace<'i>,
        temps: IndexSpace<'t>,
        block_insts: &[ValidIdx<'i>],
        b: u32,
        first_clobber: &[i32; 32],
        first_early: &[i32; 32],
    ) {
        let program = self.program();
        let body = self.body();
        let params = body.parameter_count;
        if params == 0 {
            return;
        }
        let body_insts = insts.slice(&body.instructions);
        let s = &mut *self.state_;
        let marks_d = insts.slice(&s.marks_);
        let pos_d = insts.slice(&s.pos_);
        let inst_block_d = insts.slice(&s.inst_block_);
        let temp_info = temps.slice(&s.temps_);
        let alias_d = temps.slice(&s.alias_);
        let addrs = &s.addrs_;
        let wide_parts = &s.wide_parts_;
        let entry_args = &s.entry_layout_.args;
        let entry_parts = &s.entry_layout_.parts;
        let last = b as usize * 6;
        let param_last_window: &mut [i32; 6] =
            (&mut s.param_last_[last..last + 6]).try_into().must();
        for &id in block_insts {
            let inst = &body_insts[id];
            if !Self::live_mark(marks_d[id])
                || inst.op == Opcode::Phi
                || temps
                    .next_link(inst.result)
                    .is_some_and(|res| temp_info[res].flags & TF_ALIAS != 0)
            {
                continue;
            }
            let mut cur_id = id;
            let pos = loop {
                let cur_inst = &body_insts[cur_id];
                if let Some(res) = temps.next_link(cur_inst.result) {
                    let t = &temp_info[res];
                    if t.flags & (TF_FOLDED | TF_FUSED | TF_TESTED | TF_ROTATED | TF_RMW) != 0
                        && let Some(user_id) = insts.next_link(t.user)
                        && inst_block_d[user_id] == inst_block_d[cur_id]
                    {
                        cur_id = user_id;
                        continue;
                    }
                }
                break pos_d[cur_id];
            };
            #[inline(never)]
            #[allow(clippy::too_many_arguments)]
            fn record_retained_use<'t>(
                temps: IndexSpace<'t>,
                temp_info: DenseSlice<'t, '_, TempInfo>,
                alias_d: DenseSlice<'t, '_, Value>,
                addrs: &[AddrExpr],
                entry_args: &[super::call_abi_h::ArgLayout],
                entry_parts: &[super::call_abi_h::ArgPart],
                params: u32,
                pos: i32,
                first_clobber: &[i32; 32],
                first_early: &[i32; 32],
                param_last_window: &mut [i32; 6],
                v: Value,
            ) {
                let Some(vi) = resolve_temp(temps, alias_d, v) else {
                    return;
                };
                let mut parts = [Some(vi), None];
                let tv = &temp_info[vi];
                if tv.flags & TF_LAZY != 0 && tv.addr != kNoId {
                    let expr = &addrs[tv.addr as usize];
                    parts[0] = if expr.kind == AddrKind::Temp {
                        temps.next_link(expr.base)
                    } else {
                        None
                    };
                    parts[1] = temps.next_link(expr.index);
                }
                for part in parts {
                    let Some(pi) = part else {
                        continue;
                    };
                    let p = pi.raw();
                    if p >= params {
                        continue;
                    }
                    let tp = &temp_info[pi];
                    if tp.flags & TF_GLOBAL == 0 || tp.greg != kNoReg {
                        continue;
                    }
                    let arg = &entry_args[p as usize];
                    let reg = if arg.part_count == 1 {
                        entry_parts[arg.first_part as usize].reg
                    } else {
                        kNoReg
                    };
                    if reg == kNoReg || is_xmm(reg) {
                        continue;
                    }
                    let slot = arg_gpr_slot(reg) as usize;
                    if pos <= first_clobber[reg as usize]
                        && pos < first_early[reg as usize]
                        && param_last_window[slot] < pos
                    {
                        param_last_window[slot] = pos;
                    }
                }
            }
            let Ok(()) = visit_resolved_operands(
                program,
                body,
                alias_d.as_slice(),
                wide_parts,
                inst,
                |v, _| {
                    if v.kind == ValueKind::Temp {
                        record_retained_use(
                            temps,
                            temp_info,
                            alias_d,
                            addrs,
                            entry_args,
                            entry_parts,
                            params,
                            pos,
                            first_clobber,
                            first_early,
                            param_last_window,
                            v,
                        );
                    }
                    Ok::<_, std::convert::Infallible>(())
                },
            );
        }
    }

    pub fn retained_uses(&mut self, b: u32, first_clobber: &[i32; 32], first_early: &[i32; 32]) {
        let body = self.body();
        if body.parameter_count == 0 {
            return;
        }
        IndexSpace::with2(
            body.instructions.len(),
            self.state_.temps_.len(),
            |insts, temps| {
                let block_insts_buf = std::mem::take(&mut self.state_.block_insts_);
                let block_insts = insts.validate_slice(&block_insts_buf);
                self.retained_uses_dense(insts, temps, block_insts, b, first_clobber, first_early);
                self.state_.block_insts_ = block_insts_buf;
            },
        );
    }
    pub fn frame_alloc(&mut self, bytes: u64, mut align: u32) -> Result<i32, Error> {
        align = align.clamp(1, 16);
        let size = (self.state_.frame_size_ as u64)
            .wrapping_add(bytes)
            .wrapping_add(align as u64)
            .wrapping_sub(1)
            & !(align.wrapping_sub(1) as u64);
        if size > kMaxFrameBytes {
            return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                c"stack frame exceeds the 32-bit displacement range",
            ))
            .into());
        }
        self.state_.frame_size_ = size as u32;
        // Only frame cleanup uses the object table. At level zero the
        // only eligible functions are small enough to split a pair.
        if self.state_.level_ >= 1 || self.small_pair_body() {
            crate::compat::cpp_try!(vector::push(
                &mut self.state_.frame_objects_,
                FrameObject {
                    offset: -(self.state_.frame_size_ as i32),
                    bytes: bytes as u32,
                    align,
                },
            ));
        }
        Ok(-(self.state_.frame_size_ as i32))
    }
    pub fn add_binding(
        &mut self,
        kind: BindingKind,
        name: u32,
        offset: i32,
        r#type: Type,
    ) -> Result<(), BadAlloc> {
        let binding = FrameBinding {
            kind,
            name,
            label: None,
            offset,
            r#type,
        };
        vector::push(&mut self.out().bindings, binding)
    }
    pub fn layout_slots(&mut self) -> Result<(), Error> {
        let body = self.body();
        let mut owner = Vec::new();
        let mut shared_align = Vec::new();
        let mut shared_bytes = Vec::new();
        if self.state_.level_ >= 1
            && (!self.state_.has_eh_ || self.state_.eh_model_ == EhModel::Host)
        {
            share_frame_slots(
                self.state_,
                body,
                self.state_.has_eh_,
                &mut owner,
                &mut shared_bytes,
                &mut shared_align,
            )?;
        }
        if self.state_.level_ >= 1 && !self.state_.has_eh_ {
            let copies =
                super::machine_frame_lifetimes_h::sequential_copy_slots(self.program(), body)?;
            if !copies.is_empty() {
                if owner.is_empty() {
                    vector::resize(&mut owner, body.slots.len(), 0)?;
                    for (s, owner_entry) in owner.iter_mut().enumerate() {
                        *owner_entry = s as u32;
                    }
                }
                let mut members = Vec::new();
                vector::assign(&mut members, body.slots.len(), 0u32)?;
                for s in 0..owner.len() {
                    if owner[s] != kNoId {
                        members[owner[s] as usize] = members[owner[s] as usize].wrapping_add(1);
                    }
                }
                for s in 0..copies.len() {
                    if copies[s] != kNoId
                        && copies[s] != s as u32
                        && self.state_.slot_state_[s] == SS_NORMAL
                        && self.state_.slot_state_[copies[s] as usize] == SS_NORMAL
                        && members[s] == 1
                        && members[copies[s] as usize] == 1
                        && owner[s] == s as u32
                        && owner[copies[s] as usize] == copies[s]
                    {
                        owner[s] = copies[s];
                    }
                }
            }
        }
        let shares = |s: usize| !owner.is_empty() && owner[s] != kNoId && owner[s] != s as u32;
        // The address one past the end of a slot (the end of an iteration
        // over it) names no byte of the slot, and the frame passes would
        // take it for the neighbouring object, so such an address used to
        // pin the whole frame.  A spare word after the slot keeps the
        // address inside the slot's own object.
        let mut spare = Vec::new();
        vector::resize(&mut spare, body.slots.len(), 0u8)?;
        if self.state_.level_ >= 3 {
            for expr in &self.state_.addrs_ {
                let s = expr.base as usize;
                if expr.kind != AddrKind::Frame
                    || s >= body.slots.len()
                    || self.state_.slot_state_[s] != SS_NORMAL
                    || expr.disp as u64 != slot_bytes(body.slots[s].r#type)?
                {
                    continue;
                }
                spare[if shares(s) { owner[s] as usize } else { s }] = 1;
            }
        }
        self.state_.slot_room_.clear();
        vector::resize(&mut self.state_.slot_room_, body.slots.len(), 0u64)?;
        let over_aligned = |this: &Self, s: usize| -> Result<bool, Error> {
            Ok(this.output().aligned_base != 0
                && crate::compat::cpp_try!(value_align(body.slots[s].r#type)) > 16)
        };
        let mut area = 0u64;
        for s in 0..body.slots.len() {
            if self.state_.slot_state_[s] != SS_NORMAL
                || !crate::compat::cpp_try!(over_aligned(self, s))
                || shares(s)
            {
                continue;
            }
            let align = crate::compat::cpp_try!(value_align(body.slots[s].r#type)) as u64;
            area = area.wrapping_add(align).wrapping_sub(1) & !align.wrapping_sub(1);
            self.state_.slot_offset_[s] = area as i32;
            area = area.wrapping_add(
                (crate::compat::cpp_try!(value_bytes(body.slots[s].r#type)) as u64).wrapping_add(7)
                    & !7u64,
            );
        }
        if area == 0 {
            self.out().aligned_base = 0;
        } else {
            let disp = crate::compat::cpp_try!(
                self.frame_alloc(area.wrapping_add(self.output().aligned_base as u64), 16,)
            ) + 16;
            self.out().aligned_disp = disp;
            self.out().aligned_bytes = area as u32;
            self.state_.frame_pinned_ = true;
        }
        for s in 0..body.slots.len() {
            if self.state_.slot_state_[s] != SS_NORMAL {
                continue;
            }
            let ty = body.slots[s].r#type;
            let leads = s < shared_bytes.len() && shared_bytes[s] != 0;
            if shares(s) {
                self.state_.slot_offset_[s] = self.state_.slot_offset_[owner[s] as usize];
            } else if crate::compat::cpp_try!(over_aligned(self, s)) {
                self.state_.slot_offset_[s] += self.output().aligned_disp;
            } else {
                let mut bytes = if leads {
                    shared_bytes[s]
                } else {
                    slot_bytes(ty)?
                };
                if spare[s] != 0 {
                    bytes = super::operands_cpp::spare_word_room(bytes);
                    self.state_.slot_room_[s] = bytes;
                }
                self.state_.slot_offset_[s] = crate::compat::cpp_try!(self.frame_alloc(
                    bytes,
                    if leads {
                        shared_align[s]
                    } else {
                        slot_align(ty)?
                    }
                ));
            }
            crate::compat::cpp_try!(self.add_binding(
                BindingKind::Slot,
                own_name_slot(&body.slots[s]),
                self.state_.slot_offset_[s],
                ty,
            ));
        }
        // The slots that share an object share its spare word.
        for (s, &lead) in owner.iter().enumerate() {
            if lead != kNoId && lead != s as u32 && self.state_.slot_state_[s] == SS_NORMAL {
                self.state_.slot_room_[s] = self.state_.slot_room_[lead as usize];
            }
        }
        let program = self.program();
        if let Some(debug) = program.debug.get()
            && let Some(func) = debug.functions.get(self.output().symbol as usize)
        {
            for local in &func.locals {
                if (local.slot as usize) < self.state_.slot_state_.len()
                    && self.state_.slot_state_[local.slot as usize] == SS_NORMAL
                {
                    let slot = DebugSlot {
                        slot: local.slot,
                        offset: self.state_.slot_offset_[local.slot as usize],
                    };
                    crate::compat::cpp_try!(vector::push(&mut self.out().debug_slots, slot));
                }
            }
        }
        if self.state_.blocks_.is_empty()
            || self.state_.preds_first_[1] != self.state_.preds_first_[0]
        {
            return Ok(());
        }
        for p in 0..body.parameter_count as usize {
            let t = self.state_.temps_[p];
            if t.cls != VClass::Memory || t.uses != 1 || t.user == kNoId || t.home != 0 {
                continue;
            }
            let copy = &body.instructions[t.user as usize];
            let dst = self.resolve(copy.ops[1]);
            if copy.op != Opcode::CopyObject
                || self.resolve(copy.ops[0]) != Value::temp(p as u32)
                || self.state_.inst_block_[t.user as usize] != 0
                || copy.immediate
                    != crate::compat::cpp_try!(value_bytes(body.temps[p].r#type)) as i64
                || dst.kind != ValueKind::Temp
                || self.state_.temps_[dst.index as usize].addr == kNoId
            {
                continue;
            }
            let expr = self.state_.addrs_[self.state_.temps_[dst.index as usize].addr as usize];
            if expr.kind != AddrKind::Frame
                || expr.disp != 0
                || expr.index != kNoId
                || self.state_.slot_state_[expr.base as usize] != SS_NORMAL
                || crate::compat::cpp_try!(value_bytes(body.slots[expr.base as usize].r#type,))
                    as i64
                    != copy.immediate
            {
                continue;
            }
            let slot = expr.base;
            let mut touched = false;
            let mut i = body.blocks[self.state_.blocks_[0].id as usize].first;
            while i != t.user && !touched {
                let inst = &body.instructions[i as usize];
                if inst.op != Opcode::Addr && inst.op != Opcode::Index {
                    let Ok(()) = self.read_operands(inst, |v, _| {
                        let r = self.resolve(v);
                        if r.kind == ValueKind::Slot && r.index == slot {
                            touched = true;
                        } else if r.kind == ValueKind::Temp {
                            let addr = self.state_.temps_[r.index as usize].addr;
                            if addr != kNoId {
                                let expr = &self.state_.addrs_[addr as usize];
                                if expr.kind == AddrKind::Frame && expr.base == slot {
                                    touched = true;
                                }
                            }
                        }
                        Ok::<_, std::convert::Infallible>(())
                    });
                }
                i = inst.next;
            }
            if touched {
                continue;
            }
            self.state_.temps_[p].home = self.state_.slot_offset_[slot as usize];
            crate::compat::cpp_try!(self.add_binding(
                BindingKind::ParamSlot,
                own_name_temp(&body.temps[p]),
                self.state_.temps_[p].home,
                body.temps[p].r#type,
            ));
        }
        Ok(())
    }
    pub fn home_of(&mut self, temp: u32) -> Result<i32, Error> {
        if self.state_.temps_[temp as usize].home != 0 {
            return Ok(self.state_.temps_[temp as usize].home);
        }
        // A value joined to others across phis lives where the first of
        // them does.
        let root = self
            .state_
            .home_root_
            .get(temp as usize)
            .copied()
            .unwrap_or(kNoId);
        if root != kNoId && root != temp {
            let home = crate::compat::cpp_try!(self.home_of(root));
            self.state_.temps_[temp as usize].home = home;
            let body = self.body();
            crate::compat::cpp_try!(self.add_binding(
                BindingKind::Temp,
                own_name_temp(&body.temps[temp as usize]),
                home,
                body.temps[temp as usize].r#type,
            ));
            return Ok(home);
        }
        {
            let body = self.body();
            let ty = body.temps[temp as usize].r#type;
            let word = self.stack_word();
            let mask = u64::from(word - 1);
            let mut bytes =
                (crate::compat::cpp_try!(value_bytes(ty)) as u64).wrapping_add(mask) & !mask;
            if bytes == 0 {
                bytes = u64::from(word);
            }
            let mut align = crate::compat::cpp_try!(value_align(ty));
            if self.i386_pair(ty) {
                align = word;
            }
            if align < word {
                align = word;
            }
            self.state_.temps_[temp as usize].home =
                crate::compat::cpp_try!(self.frame_alloc(bytes, align));
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats().homes = self.stats().homes.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats().homes.pre_increment();
            }
            crate::compat::cpp_try!(self.add_binding(
                if temp < body.parameter_count {
                    BindingKind::ParamSlot
                } else {
                    BindingKind::Temp
                },
                own_name_temp(&body.temps[temp as usize]),
                self.state_.temps_[temp as usize].home,
                ty,
            ));
            Ok(self.state_.temps_[temp as usize].home)
        }
    }
    pub fn allocate(&mut self, temp: u32, exclude: u32, prefer0: Reg, prefer1: Reg) -> Reg {
        let t = self.state_.temps_[temp as usize];
        let pool = if t.cls == VClass::Xmm {
            kAllocatableXmms
        } else if t.cls == VClass::Gpr {
            self.state_.allocatable_gprs_ | if self.state_.rbp_free_ { 1 << RBP } else { 0 }
        } else {
            0
        };
        let allowed = pool
            & !t.forbid
            & !self.state_.occupied_
            & !self.state_.pinned_
            & !exclude
            & !self.state_.excluded_;
        if allowed == 0 {
            self.note_busy(pool);
            return kNoReg;
        }
        let hinted =
            self.state_.level_ >= 1 && t.hint != kNoReg && (t.hint == prefer1 || t.firm_hint);
        let returned = self.state_.level_ >= 1 && t.hint == RAX;
        let prefs = [
            if returned {
                RAX
            } else if hinted {
                t.hint
            } else {
                prefer0
            },
            if returned || hinted { prefer0 } else { prefer1 },
            if returned || (hinted && t.hint != prefer1) {
                prefer1
            } else {
                t.hint
            },
        ];
        for reg in prefs {
            if reg != kNoReg && allowed & (1u32 << reg) != 0 {
                return reg;
            }
        }
        if t.cls == VClass::Xmm {
            for r in XMM0..XMM0 + 14 {
                if allowed & (1u32 << r) != 0 {
                    return r;
                }
            }
            return kNoReg;
        }
        let callee_first = t.forbid & self.state_.caller_saved_gprs_
            == self.state_.caller_saved_gprs_ & self.state_.allocatable_gprs_;
        let order = if self.state_.level_ >= 1 {
            if callee_first {
                &kCompactCalleeFirstOrder
            } else {
                &kCompactGprOrder
            }
        } else if callee_first {
            &kCalleeFirstOrder
        } else {
            &kGprOrder
        };
        for &reg in order {
            if allowed & (1u32 << reg) != 0 {
                return reg;
            }
        }
        kNoReg
    }
    pub fn bind(&mut self, temp: u32, reg: Reg) -> Result<(), Error> {
        if reg >= 32 {
            return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                c"a value bound to no register",
                InternalError::kNoLocation,
            ))
            .into());
        }
        {
            let (stats, state) = self.stats_state();
            // Validate the row before publishing its id. On a source-invalid
            // temp, even a caught panic must not leave an invalid owner cell.
            let row = &mut state.temps_[temp as usize];
            state.owner_[reg as usize] = temp;
            state.occupied_ |= 1u32 << reg;
            #[cfg(not(feature = "telemetry-off"))]
            {
                stats.register_grants = stats.register_grants.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                stats.register_grants.pre_increment();
            }
            row.reg = reg;
            row.flags &= !TF_HOMED;
            if (state.callee_saved_gprs_ | (1 << RBP)) & (1u32 << reg) != 0 {
                state.used_callee_saved_ |= 1u32 << reg;
            }
        }
        if temp >= self.body().parameter_count || self.incoming_reg(temp) != reg {
            self.state_.written_ |= 1u32 << reg;
        }
        Ok(())
    }
    pub fn incoming_reg(&self, param: u32) -> Reg {
        let parameter_count = self.body().parameter_count;
        if param >= parameter_count {
            if param as usize >= self.state_.incoming_origin_.len()
                || self.state_.incoming_origin_[param as usize] == kNoId
            {
                return kNoReg;
            }
            let origin = self.state_.incoming_origin_[param as usize];
            let root = origin / 2;
            if root >= parameter_count {
                return kNoReg;
            }
            let arg = &self.state_.entry_layout_.args[root as usize];
            return if arg.part_count == 2 {
                self.state_.entry_layout_.parts[(arg.first_part + origin % 2) as usize].reg
            } else {
                kNoReg
            };
        }
        let arg = &self.state_.entry_layout_.args[param as usize];
        if arg.part_count == 1 {
            self.state_.entry_layout_.parts[arg.first_part as usize].reg
        } else {
            kNoReg
        }
    }
    pub fn release(&mut self, reg: Reg) {
        let temp = self.state_.owner_[reg as usize];
        if temp != kNoId && self.state_.temps_[temp as usize].reg == reg {
            self.state_.temps_[temp as usize].reg = kNoReg;
        }
        self.state_.owner_[reg as usize] = kNoId;
        self.state_.occupied_ &= !(1u32 << reg);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.stats().register_releases = self.stats().register_releases.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.stats().register_releases.pre_increment();
        }
    }
    pub fn note_busy(&mut self, pool: u32) {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.stats().grant_busy = self.stats().grant_busy.wrapping_add(1);
            let mut held = pool & self.state_.occupied_;
            while held != 0 {
                let temp = self.state_.owner_[held.trailing_zeros() as usize];
                if temp != kNoId && temp < self.body().parameter_count {
                    self.stats().grant_busy_parameters =
                        self.stats().grant_busy_parameters.wrapping_add(1);
                    return;
                }
                held &= held - 1;
            }
            self.stats().grant_busy_values = self.stats().grant_busy_values.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        let _ = pool;
    }
    pub fn dies_here(&self, temp: u32) -> bool {
        let t = &self.state_.temps_[temp as usize];
        if t.greg != kNoReg {
            return if self.state_.precise_globals_ {
                t.block_last <= self.state_.position_
            } else {
                self.hull_ends(temp, self.state_.position_)
            };
        }
        (if t.block == self.state_.block_ {
            t.last
        } else {
            t.block_last
        }) <= self.state_.position_
    }
    pub fn hull_ends(&self, temp: u32, pos: i32) -> bool {
        self.state_.exit_block_
            && self.state_.temps_[temp as usize].greg != kNoReg
            && self.state_.temps_[temp as usize].block_last <= pos
    }
    pub fn note_hull_last_uses(&mut self, b: u32) {
        let body = self.body();
        for k in self.state_.block_globals_first_[b as usize]
            ..self.state_.block_globals_first_[b as usize + 1]
        {
            self.state_.temps_[self.state_.block_globals_[k as usize] as usize].block_last = -1;
        }
        let mut i = body.blocks[self.state_.blocks_[b as usize].id as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if Self::live_mark(self.state_.marks_[i as usize])
                && inst.op != Opcode::Phi
                && !(inst.result != kNoId
                    && self.state_.temps_[inst.result as usize].flags & TF_ALIAS != 0)
            {
                let pos = self.read_pos(i);
                self.record_hull_operand_uses(body, inst, pos);
            }
            i = inst.next;
        }
    }
    pub fn release_dying(&mut self, pos: i32) -> Result<(), BadAlloc> {
        let mut live_regs = self.state_.occupied_;
        if live_regs == 0 {
            return Ok(());
        }
        let (stats, s) = self.stats_state();
        let temps = &s.temps_;
        let block = s.block_;
        let precise_globals = s.precise_globals_;
        let exit_block = s.exit_block_;
        while live_regs != 0 {
            let r = live_regs.trailing_zeros() as Reg;
            live_regs &= live_regs - 1;
            let temp = s.owner_[r as usize];
            if temp == kNoId {
                continue;
            }
            let t = temps[temp as usize];
            if if s.pinned_ & (1u32 << r) != 0 {
                t.greg == r && exit_block && t.block_last <= pos
            } else {
                (if (precise_globals && t.greg == r) || t.block != block {
                    t.block_last
                } else {
                    t.last
                }) <= pos
            } {
                s.owner_[r as usize] = kNoId;
                s.occupied_ &= !(1u32 << r);
                s.pinned_ &= !(1u32 << r);
                s.written_ |= 1u32 << r;
                crate::compat::cpp_try!(vector::push(&mut s.dying_, temp));
                #[cfg(not(feature = "telemetry-off"))]
                {
                    stats.register_releases = stats.register_releases.wrapping_add(1);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    stats.register_releases.pre_increment();
                }
            }
        }
        Ok(())
    }
    pub fn retire_dying(&mut self) {
        let s = &mut *self.state_;
        if s.dying_.is_empty() {
            return;
        }
        let temps = &mut s.temps_;
        let owner = &s.owner_;
        for &temp in &s.dying_ {
            let t = &mut temps[temp as usize];
            if t.reg != kNoReg && owner[t.reg as usize] != temp {
                t.reg = kNoReg;
            }
        }
        s.dying_.clear();
    }
    pub fn i386_frame_saves(&self) -> u32 {
        let mut used = 0u32;
        let out = self.output();
        for inst in &out.insts {
            for op in &inst.ops[..inst.nops as usize] {
                if op.is_reg() && op.reg < 8 {
                    used |= 1u32 << op.reg;
                } else if op.is_mem() {
                    if op.reg < 8 {
                        used |= 1u32 << op.reg;
                    }
                    if op.index < 8 {
                        used |= 1u32 << op.index;
                    }
                }
            }
            match inst.opcode() {
                Op::CopyBytes => used |= (1 << RDI) | (1 << RSI) | (1 << RBX),
                Op::ZeroBytes => used |= 1 << RDI,
                Op::VaArg => used |= (1 << RBX) | (1 << RDI),
                Op::Call | Op::TailJump | Op::IndirectJump => used |= (1 << RBX) | (1 << RDI),
                _ => {}
            }
        }
        used & self.state_.callee_saved_gprs_
    }

    pub fn finish_frame(&mut self) -> Result<(), Error> {
        {
            if self.state_.i386_ {
                self.state_.used_callee_saved_ |= self.i386_frame_saves();
            }
            self.state_.used_callee_saved_ |= reserved_gprs(self.output());
            let count = self.state_.used_callee_saved_.count_ones();
            if self.state_.needs_scratch_area_ {
                self.out().scratch_offset =
                    crate::compat::cpp_try!(self.frame_alloc(kScratchAreaBytes as u64, 16));
                self.out().scratch_bytes = kScratchAreaBytes;
            }
            if count != 0 {
                self.state_.frame_size_ = self
                    .state_
                    .frame_size_
                    .wrapping_add(self.stack_word() * count)
                    .wrapping_add(15)
                    & !15u32;
                self.out().preserve_offset = -(self.state_.frame_size_ as i32);
            }
            self.out().preserve_mask = self.state_.used_callee_saved_;
            self.out().stack_size = self.state_.frame_size_.wrapping_add(15) & !15u32;
            self.out().duplicate_epilogues = self.state_.level_ >= 1 && !self.state_.code16gcc_;
            self.out().omit_frame_pointer = !self.state_.i386_
                && (self.state_.level_ >= 1 || self.out().assembly.is_null())
                && self.state_.eh_model_ == EhModel::Host
                && !self.out().variadic
                && !self.out().eh_records_pushed
                && !self.state_.frame_addressed_
                && self.out().aligned_base == 0
                && fixed_stack(self.output());
            if self.state_.used_callee_saved_ & (1 << RBP) != 0 && !self.output().omit_frame_pointer
            {
                let program = self.program();
                let name =
                    program.spelling_cstr(program.symbols[self.state_.symbol_ as usize].name);
                let mut message = crate::compat::cpp_try!(ByteString::from_bytes(
                    b"RBP allocated in a function that keeps its frame pointer: ",
                ));
                crate::compat::cpp_try!(message.append(name.to_bytes()));
                return Err(crate::compat::cpp_try!(InternalError::from_string(
                    message.as_bytes(),
                    InternalError::kNoLocation,
                ))
                .into());
            }
            Ok(())
        }
    }
}
