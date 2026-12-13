//! Translation of dev/src/aarch64/object_copy.cpp.
use super::aarch64_abi_h::{Arguments, Bank};
use super::aarch64_mir_h::{Fixup, Op};
use super::aarch64_selector_h::Selector;
use super::allocation_cpp::Error;
use super::ir_symbol_model_h::PPM_INDIRECT_RESULT;
use super::loops_cpp::locate;
use super::lowir_instruction_h::{InstId, Instruction, SlotId, kNoId};
use super::lowir_types_h::{IF_VOLATILE, Opcode, ValueKind, storage_bytes};
use crate::compat::vector;

impl Selector<'_> {
    fn copy_piece(&mut self, dst: u32, src: u32, offset: u32, bytes: u32) -> Result<(), Error> {
        if bytes == 0 {
            return Ok(());
        }
        if !self.general_regs_only_ && self.level_ != 0 && bytes == 32 && offset.is_multiple_of(16)
        {
            let pair = (offset / 16) << 15;
            if src != 31 {
                self.out_.emit(Op::LdpQ, 16, src, 0, pair | (17 << 10))?;
            }
            self.out_.emit(
                Op::StpQ,
                16,
                dst,
                0,
                pair | (if src == 31 { 16 } else { 17 } << 10),
            )?;
            return Ok(());
        }
        let index = (if self.general_regs_only_ { 3 } else { 4 }).min(31 - bytes.leading_zeros());
        let step = 1 << index;
        let loads = [Op::LdurB, Op::LdurH, Op::LdurW, Op::LdurX, Op::LdurQ];
        let stores = [Op::SturB, Op::SturH, Op::SturW, Op::SturX, Op::SturQ];
        let (first, second) = if index == 4 { (16, 17) } else { (9, 15) };
        let end = offset.wrapping_add(bytes).wrapping_sub(step);
        if src != 31 {
            self.out_
                .emit(loads[index as usize], first, src, 0, offset << 12)?;
            if end != offset {
                self.out_
                    .emit(loads[index as usize], second, src, 0, end << 12)?;
            }
        }
        let zero = if index == 4 { 16 } else { 31 };
        self.out_.emit(
            stores[index as usize],
            if src == 31 { zero } else { first },
            dst,
            0,
            offset << 12,
        )?;
        if end != offset {
            self.out_.emit(
                stores[index as usize],
                if src == 31 { zero } else { second },
                dst,
                0,
                end << 12,
            )?;
        }
        Ok(())
    }

    fn copy_integer_run(
        &mut self,
        dst: u32,
        src: u32,
        bytes: u64,
        backward: bool,
    ) -> Result<(), Error> {
        let tail = (bytes % 8) as u32;
        if bytes <= 64 {
            let words = (bytes / 8) as u32;
            for i in 0..words {
                let offset = (if backward { words - 1 - i } else { i }) * 8
                    + if backward { tail } else { 0 };
                self.copy_piece(dst, src, offset, 8)?;
            }
            return self.copy_piece(dst, src, if backward { 0 } else { words * 8 }, tail);
        }
        if backward {
            self.constant(9, bytes)?;
            self.out_.emit(Op::Add, 16, dst, 9, 0)?;
            self.out_.emit(Op::Add, 17, src, 9, 0)?;
        } else {
            self.r#move(16, dst)?;
            if src != 31 {
                self.r#move(17, src)?;
            }
        }
        self.constant(9, bytes / 8)?;
        let r#loop = self.out_.labels.len() as u32;
        vector::push(&mut self.out_.labels, kNoId)?;
        self.out_.bind(r#loop);
        let advance = |this: &mut Self| -> Result<(), Error> {
            let op = if backward { Op::SubI } else { Op::AddI };
            this.out_.emit(op, 16, 16, 0, 8 << 10)?;
            if src != 31 {
                this.out_.emit(op, 17, 17, 0, 8 << 10)?;
            }
            Ok(())
        };
        if backward {
            advance(self)?;
        }
        if src != 31 {
            self.access(false, 15, 17, 0, 8)?;
        }
        self.access(true, if src == 31 { 31 } else { 15 }, 16, 0, 8)?;
        if !backward {
            advance(self)?;
        }
        self.out_.emit(Op::SubI, 9, 9, 0, 1 << 10)?;
        self.out_.reference(Op::Cbnz, Fixup::Block, r#loop, 9, 0)?;
        self.copy_piece(
            if backward { dst } else { 16 },
            if backward || src == 31 { src } else { 17 },
            0,
            tail,
        )
    }

    pub(super) fn copy_run(
        &mut self,
        dst: u32,
        src: u32,
        bytes: u64,
        backward: bool,
    ) -> Result<(), Error> {
        if self.general_regs_only_ {
            return self.copy_integer_run(dst, src, bytes, backward);
        }
        let tail = (bytes % 32) as u32;
        if bytes <= 128 {
            let count = (bytes / 32) as u32;
            if backward {
                self.copy_piece(dst, src, 32 * count, tail)?;
            }
            for i in 0..count {
                self.copy_piece(dst, src, 32 * if backward { count - 1 - i } else { i }, 32)?;
            }
            if !backward {
                self.copy_piece(dst, src, 32 * count, tail)?;
            }
            return Ok(());
        }
        if backward {
            self.constant(9, bytes)?;
            self.out_.emit(Op::Add, 16, dst, 9, 0)?;
            self.out_.emit(Op::Add, 17, src, 9, 0)?;
        } else {
            self.r#move(16, dst)?;
            if src != 31 {
                self.r#move(17, src)?;
            }
        }
        self.constant(9, bytes / 32)?;
        let r#loop = self.out_.labels.len() as u32;
        vector::push(&mut self.out_.labels, kNoId)?;
        self.out_.bind(r#loop);
        let step = (if backward { 126 } else { 2 }) << 15;
        if src != 31 {
            self.out_.emit(
                if backward { Op::LdpQPre } else { Op::LdpQPost },
                16,
                17,
                0,
                step | (17 << 10),
            )?;
        }
        self.out_.emit(
            if backward { Op::StpQPre } else { Op::StpQPost },
            16,
            16,
            0,
            step | (if src == 31 { 16 } else { 17 } << 10),
        )?;
        self.out_.emit(Op::SubI, 9, 9, 0, 1 << 10)?;
        self.out_.reference(Op::Cbnz, Fixup::Block, r#loop, 9, 0)?;
        self.copy_piece(
            if backward { dst } else { 16 },
            if backward || src == 31 { src } else { 17 },
            0,
            tail,
        )
    }

    fn copy_staged(&mut self, dst: u32, src: u32, bytes: u32) -> Result<(), Error> {
        let scratch = [9, 15, 16, 17];
        let words = (bytes - 32).div_ceil(8);
        for store in [false, true] {
            let base = if store { dst } else { src };
            self.out_.emit(
                if store { Op::StpQ } else { Op::LdpQ },
                16,
                base,
                0,
                17 << 10,
            )?;
            let mut i = 0;
            while i < words {
                let offset = (32 + 8 * i).min(bytes - 8);
                if i + 1 < words && offset + 16 <= bytes {
                    self.out_.emit(
                        if store { Op::StpX } else { Op::LdpX },
                        scratch[i as usize],
                        base,
                        0,
                        ((offset / 8) << 15) | (scratch[i as usize + 1] << 10),
                    )?;
                    i += 1;
                } else {
                    self.out_.emit(
                        if store { Op::SturX } else { Op::LdurX },
                        scratch[i as usize],
                        base,
                        0,
                        offset << 12,
                    )?;
                }
                i += 1;
            }
        }
        Ok(())
    }

    pub(super) fn copy_bytes(&mut self, dst: u32, src: u32, size: u64) -> Result<(), Error> {
        if size == 0 || dst == src {
            return Ok(());
        }
        if self.level_ != 0 && src == 31 && matches!(size, 16 | 24 | 32) {
            self.out_.emit(Op::StpX, 31, dst, 0, 31 << 10)?;
            if size == 24 {
                self.out_.emit(Op::StrX, 31, dst, 0, 2 << 10)?;
            } else if size == 32 {
                self.out_
                    .emit(Op::StpX, 31, dst, 0, (2 << 15) | (31 << 10))?;
            }
            return Ok(());
        }
        if !self.general_regs_only_ && src == 31 && size >= 16 {
            self.out_.emit(Op::VEor, 16, 16, 16, 0)?;
        }
        if size <= if self.general_regs_only_ { 16 } else { 32 } {
            return self.copy_piece(dst, src, 0, size as u32);
        }
        if src == 31 {
            return self.copy_run(dst, src, size, false);
        }
        if !self.general_regs_only_ && self.level_ != 0 && size <= 64 {
            return self.copy_staged(dst, src, size as u32);
        }
        let forward = self.out_.labels.len() as u32;
        let done = forward.wrapping_add(1);
        vector::resize(&mut self.out_.labels, done.wrapping_add(1) as usize, kNoId)?;
        self.out_.emit(Op::Subs, 31, dst, src, 0)?;
        self.out_
            .reference(Op::BCond, Fixup::Block, forward, 9, 0)?;
        self.copy_run(dst, src, size, true)?;
        self.out_.reference(Op::B, Fixup::Block, done, 0, 0)?;
        self.out_.bind(forward);
        self.copy_run(dst, src, size, false)?;
        self.out_.bind(done);
        Ok(())
    }

    pub(super) fn register_objects(&mut self) -> Result<(), Error> {
        if self.level_ < 2
            || !self.calls_.is_empty()
            || !self.out_.exceptions.is_null()
            || self.dynamic_stack_
            || self.named_.darwin
            || self.body_.slots.is_empty()
            || self.body_.slots.len() > 32
            || !self.body_.code_labels.is_empty()
        {
            return Ok(());
        }
        let mut free = 0xfcu32 | (7 << 12);
        for &reg in &self.registers_ {
            if reg < 32 {
                free &= !(1 << reg);
            }
        }
        let unallocated = free;
        let mut args = Arguments::new(false);
        for i in 0..self.body_.parameter_count as usize {
            let p = &self.program_.parameters[self.signature_.first_parameter as usize + i];
            if p.metadata.pass == PPM_INDIRECT_RESULT {
                continue;
            }
            let arg = args.next(p.r#type, p.metadata.shape, false)?;
            if arg.bank == Bank::General {
                free &= !(((1 << arg.pieces) - 1) << arg.first);
            }
        }
        if unallocated & (unallocated >> 1) == 0 {
            return Ok(());
        }
        let mut live = 0u32;
        for i in 0..self.slots_.len() {
            let r#type = self.body_.slots[i].r#type;
            if r#type.is_object()
                && storage_bytes(r#type) == 16
                && i as u32 != self.result_slot_
                && self
                    .slots_
                    .iter()
                    .filter(|&&offset| offset == self.slots_[i])
                    .count()
                    == 1
            {
                live |= 1 << i;
            }
        }
        if live == 0 {
            return Ok(());
        }
        struct Use {
            at: InstId,
            slot: SlotId,
            word: u32,
        }
        let mut uses = Vec::new();
        let mut parameters = Vec::new();
        vector::resize(&mut parameters, self.slots_.len(), kNoId)?;
        let mut incoming_pairs = Vec::new();
        vector::resize(&mut incoming_pairs, self.slots_.len(), kNoId)?;
        for &block in &self.body_.layout {
            let mut at = self.body_.blocks[block as usize].first;
            while at != kNoId && live != 0 {
                let inst = &self.body_.instructions[at as usize];
                for k in 0..3 + inst.extra_count {
                    let v = if k < 3 {
                        inst.ops[k as usize]
                    } else {
                        self.body_.operands[(inst.extra_first + k - 3) as usize]
                    };
                    if !v.is(ValueKind::Slot) && !v.is(ValueKind::Temp) {
                        continue;
                    }
                    let a = locate(self.body_, v);
                    if !a.root.is(ValueKind::Slot) || live & (1 << a.root.index) == 0 {
                        continue;
                    }
                    let slot = a.root.index;
                    let mut ok = false;
                    if inst.op == Opcode::Addr && k == 0 && v.is(ValueKind::Slot) {
                        ok = true;
                    }
                    if inst.op == Opcode::Index
                        && k == 0
                        && inst.ops[1].is(ValueKind::Integer)
                        && (v.is(ValueKind::Slot)
                            || (v.is(ValueKind::Temp)
                                && self.body_.temps[v.index as usize].def != kNoId
                                && self.body_.instructions
                                    [self.body_.temps[v.index as usize].def as usize]
                                    .op
                                    == Opcode::Addr))
                    {
                        ok = true;
                    }
                    if ((inst.op == Opcode::Load && k == 0) || (inst.op == Opcode::Store && k == 1))
                        && (inst.r#type.is_integer() || inst.r#type.is_pointer())
                        && storage_bytes(inst.r#type) == 8
                        && inst.flags & IF_VOLATILE.0 == 0
                        && a.known
                        && (a.offset == 0 || a.offset == 8)
                    {
                        ok = true;
                    }
                    if ok {
                        vector::push(
                            &mut uses,
                            Use {
                                at,
                                slot,
                                word: u32::from(a.offset == 8),
                            },
                        )?;
                        continue;
                    }
                    if inst.op == Opcode::Return
                        && k == 0
                        && v.is(ValueKind::Slot)
                        && self.result_.bank == Bank::General
                        && !self.result_.indirect
                        && self.result_.pieces == 2
                    {
                        continue;
                    }
                    if inst.op == Opcode::CopyObject && k == 1 && self.entry_elided_.contains(&at) {
                        let id = inst.ops[0].index as usize;
                        let param = &self.program_.parameters
                            [self.signature_.first_parameter as usize + id];
                        let mut incoming = Arguments::new(false);
                        let mut arg = super::aarch64_abi_h::Argument {
                            bank: Bank::General,
                            first: 0,
                            pieces: 0,
                            piece_bytes: 0,
                            indirect: false,
                        };
                        for i in 0..=id {
                            let p = &self.program_.parameters
                                [self.signature_.first_parameter as usize + i];
                            if p.metadata.pass != PPM_INDIRECT_RESULT {
                                arg = incoming.next(p.r#type, p.metadata.shape, false)?;
                            }
                        }
                        if param.r#type == self.body_.slots[slot as usize].r#type
                            && arg.bank == Bank::General
                            && arg.pieces == 2
                            && !arg.indirect
                        {
                            parameters[slot as usize] = id as u32;
                            incoming_pairs[slot as usize] = arg.first;
                            continue;
                        }
                    }
                    live &= !(1 << slot);
                }
                at = inst.next;
            }
        }
        if live == 0 {
            return Ok(());
        }
        vector::resize(&mut self.object_words_, self.slots_.len(), 0)?;
        while live != 0 {
            let slot = live.trailing_zeros() as usize;
            let preferred = incoming_pairs[slot];
            let pairs = free & (free >> 1);
            let incoming = preferred < 7 && ((unallocated >> preferred) & 3) == 3;
            if incoming || pairs != 0 {
                let reg = if incoming {
                    preferred
                } else {
                    pairs.trailing_zeros()
                };
                self.object_words_[slot] = reg as u8;
                free &= !(3 << reg);
                if parameters[slot] != kNoId {
                    if self.parameter_words_.is_empty() {
                        vector::resize(
                            &mut self.parameter_words_,
                            self.body_.parameter_count as usize,
                            0,
                        )?;
                    }
                    self.parameter_words_[parameters[slot] as usize] = reg as u8;
                }
            }
            live &= live - 1;
        }
        vector::resize(&mut self.word_accesses_, self.body_.instructions.len(), 0)?;
        for used in uses.iter() {
            if self.object_words_[used.slot as usize] != 0 {
                self.word_accesses_[used.at as usize] =
                    (u32::from(self.object_words_[used.slot as usize]) + used.word) as u8;
            }
        }
        Ok(())
    }

    pub(super) fn register_access(&mut self, inst: &Instruction) -> Result<bool, Error> {
        // inst refers to a member of this body's live instruction vector.
        let index = std::ptr::from_ref(inst)
            .addr()
            .wrapping_sub(self.body_.instructions.as_ptr().addr())
            / std::mem::size_of::<Instruction>();
        let reg = u32::from(self.word_accesses_[index]);
        if inst.op == Opcode::Load {
            self.save(reg, inst.result, true)?;
        } else if inst.op == Opcode::Store {
            let src = self.zero_or_register(inst.ops[0], inst.r#type, 10)?;
            self.r#move(reg, src)?;
        }
        Ok(true)
    }
}
